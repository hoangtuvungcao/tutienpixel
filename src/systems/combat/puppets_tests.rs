use super::*;
use crate::state::test_support;

async fn fixture() -> (
    Arc<AppState>,
    Arc<tokio::sync::RwLock<MapRoom>>,
    tokio::sync::mpsc::UnboundedReceiver<String>,
) {
    let state = test_support::state();
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let mut player = test_support::player(&state);
    player.map_id = "thanh_truc_lam".into();
    player.x = 400.0;
    player.y = 400.0;
    player.save["realm"] = json!("truc_co_1");
    player.save["bag"] = json!({"kiem_hap":1,"khoi_loi_bich_moc":1,"khoi_loi_huyen_thiet":1,"khoi_loi_yeu_cot":1,"thi_khoi_thanh":1});
    player.tx = tx;
    enroll_combat_player(&state, &player);
    arc.write().await.players.insert(player.id.clone(), player);
    (state, arc, rx)
}

async fn call(
    state: &Arc<AppState>,
    arc: &Arc<tokio::sync::RwLock<MapRoom>>,
    cmd: &str,
    id: &str,
    rid: u64,
) -> Value {
    crate::systems::inventory::handle_inventory_cmd(
        state,
        arc,
        "test-player",
        cmd,
        &json!({"id":id,"rid":rid}),
    )
    .await
    .unwrap()
}

fn received(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut result = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        result.push(serde_json::from_str(&packet).unwrap());
    }
    result
}

#[tokio::test]
async fn puppets_validate_real_ownership_dao_realm_map_and_sp_before_summoning() {
    let (state, arc, _) = fixture().await;
    for fault in ["realm", "dao", "map", "sp", "owned", "downed", "spectator"] {
        let original = arc.read().await.players["test-player"].clone();
        {
            let mut room = arc.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            match fault {
                "realm" => p.save["realm"] = json!("luyen_khi_13"),
                "dao" => {
                    p.save["bag"]["kiem_hap"] = json!(0);
                    p.save["flags"]["dao"] = json!("chinh");
                }
                "map" => p.map_id = "hac_thi".into(),
                "sp" => p.sp = 23.0,
                "owned" => p.save["bag"]["khoi_loi_bich_moc"] = json!(0),
                "downed" => p.downed = true,
                _ => p.save["svActivity"] = json!({"active":true,"spectator":true}),
            }
        }
        let before = arc.read().await.players["test-player"].persisted_save();
        assert_eq!(
            call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 0).await["ok"],
            false,
            "{fault}"
        );
        assert_eq!(
            arc.read().await.players["test-player"].persisted_save(),
            before,
            "{fault}"
        );
        arc.write()
            .await
            .players
            .insert("test-player".into(), original);
    }
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "thi_khoi_thanh", 0).await["ok"],
        false
    );
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "unknown", 0).await["ok"],
        false
    );
}

#[tokio::test]
async fn puppets_charge_once_keep_owned_item_enforce_two_actors_and_recall() {
    let (state, arc, mut rx) = fixture().await;
    state
        .active_sessions
        .insert("test-player".into(), "puppet-session".into());
    let first = call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 71).await;
    assert_eq!(first["ok"], true, "{first}");
    assert_eq!(first["kl"]["sp"], 76.0);
    let repeat = call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 71).await;
    assert_eq!(repeat, first);
    assert_eq!(arc.read().await.players["test-player"].sp, 76.0);
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 72).await["ok"],
        false
    );
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_huyen_thiet", 73).await["ok"],
        true
    );
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_yeu_cot", 74).await["ok"],
        false
    );
    {
        let room = arc.read().await;
        let p = &room.players["test-player"];
        assert_eq!(p.sp, 40.0);
        assert_eq!(bag_item_count(&p.save, "khoi_loi_bich_moc"), 1);
        assert_eq!(
            snapshot(&state, &room, "test-player", AppState::now_ms())["l"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            p.persisted_save()
        );
    }
    assert_eq!(
        call(&state, &arc, "khoiloi.thu", "khoi_loi_bich_moc", 75).await["ok"],
        true
    );
    let room = arc.read().await;
    assert_eq!(read(&room.players["test-player"]).l.len(), 1);
    assert_eq!(
        room.players["test-player"].sp, 40.0,
        "recall does not refund the summon cost"
    );
    assert!(received(&mut rx)
        .iter()
        .any(|p| p["op"] == "khoiloi" && p["act"] == "bay"));
}

#[tokio::test]
async fn puppets_failed_storage_rolls_back_sp_runtime_and_all_native_packets() {
    let (state, arc, mut rx) = fixture().await;
    state
        .active_sessions
        .insert("test-player".into(), "puppet-storage".into());
    let before = arc.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 81).await["ok"],
        false
    );
    assert_eq!(
        arc.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(received(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 81).await["ok"],
        true
    );
    let room = arc.read().await;
    assert_eq!(room.players["test-player"].sp, 76.0);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save,
        room.players["test-player"].persisted_save()
    );
}

#[tokio::test]
async fn puppets_real_delayed_combat_tanks_damage_and_credits_owner_kill() {
    let (state, arc, mut rx) = fixture().await;
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 0).await["ok"],
        true
    );
    received(&mut rx);
    let now = AppState::now_ms();
    let enemy_id;
    let puppet_id;
    {
        let mut room = arc.write().await;
        let mut enemy = room
            .enemies
            .values()
            .find(|e| e.speed > 0.0 && e.atk > 0.0)
            .expect("forest combat enemy")
            .clone();
        enemy_id = enemy.id.clone();
        enemy.x = 375.0;
        enemy.y = 405.0;
        enemy.spawn_x = 375.0;
        enemy.spawn_y = 405.0;
        enemy.hp = 8.0;
        enemy.hp_max = 8.0;
        enemy.dead = false;
        enemy.atk = 10.0;
        enemy.exp = 13;
        room.enemies.clear();
        room.enemies.insert(enemy.id.clone(), enemy);
        puppet_id = read(&room.players["test-player"]).l[0].i.clone();
        let mut draft = CombatDraft::new(&room);
        tick(&state, &mut draft.room, now, 0.1).await;
        assert_eq!(
            draft.room.enemies[&enemy_id].hp, 8.0,
            "attack animation winds up before damage"
        );
        assert!(draft.publish(&state, &mut room, "puppet.windup"));
        let mut draft = CombatDraft::new(&room);
        tick(&state, &mut draft.room, now + 250, 0.1).await;
        assert_eq!(draft.room.enemies[&enemy_id].hp, 4.0);
        assert_eq!(
            draft.room.enemies[&enemy_id].aggro_target.as_deref(),
            Some(puppet_id.as_str())
        );
        assert!(draft.publish(&state, &mut room, "puppet.hit"));
        let mut draft = CombatDraft::new(&room);
        assert!(hurt(&state, &mut draft.room, &puppet_id, 10.0, now + 250));
        assert_eq!(read(&draft.room.players["test-player"]).l[0].hp, 290.0);
        assert_eq!(draft.room.players["test-player"].hp, 100.0);
        assert!(draft.publish(&state, &mut room, "puppet.hurt"));
        let mut draft = CombatDraft::new(&room);
        tick(&state, &mut draft.room, now + 1100, 0.1).await;
        tick(&state, &mut draft.room, now + 1350, 0.1).await;
        assert!(draft.room.enemies[&enemy_id].dead);
        assert!(
            draft.room.players["test-player"].save["exp"]
                .as_i64()
                .unwrap_or(0)
                >= 13
        );
        assert!(draft.publish(&state, &mut room, "puppet.kill"));
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            room.players["test-player"].persisted_save()
        );
    }
    let packets = received(&mut rx);
    assert_eq!(packets.iter().filter(|p| p["op"] == "kill").count(), 1);
    assert!(packets
        .iter()
        .any(|p| p["op"] == "hit" && p["by"] == "test-player"));
}

#[tokio::test]
async fn puppets_expiry_death_map_epoch_and_dao_loss_remove_combat_actors() {
    for reason in ["expiry", "downed", "epoch", "dao", "lost", "broken"] {
        let (state, arc, mut rx) = fixture().await;
        assert_eq!(
            call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 0).await["ok"],
            true
        );
        let now = AppState::now_ms();
        let mut room = arc.write().await;
        let id = read(&room.players["test-player"]).l[0].i.clone();
        let p = room.players.get_mut("test-player").unwrap();
        match reason {
            "expiry" => p.save[SAVE]["l"][0]["until"] = json!(now - 1),
            "downed" => p.downed = true,
            "epoch" => p.map_epoch += 1,
            "dao" => p.save["bag"]["kiem_hap"] = json!(0),
            "lost" => p.save["bag"]["khoi_loi_bich_moc"] = json!(0),
            _ => {}
        }
        let mut draft = CombatDraft::new(&room);
        if reason == "broken" {
            assert!(hurt(&state, &mut draft.room, &id, 1000.0, now));
        }
        tick(&state, &mut draft.room, now, 0.1).await;
        assert!(
            target_positions(&state, &draft.room, now).is_empty(),
            "{reason}"
        );
        assert_eq!(
            snapshot(&state, &draft.room, "test-player", now)["l"],
            json!([]),
            "{reason}"
        );
        assert!(draft.publish(&state, &mut room, "puppet.remove"));
        assert!(read(&room.players["test-player"]).l.is_empty(), "{reason}");
        if reason == "broken" {
            assert!(received(&mut rx)
                .iter()
                .any(|p| p["op"] == "khoiloi" && p["act"] == "vo"));
        }
    }
}

#[tokio::test]
async fn puppets_normal_enemy_ai_hits_the_actor_and_failed_tick_cannot_spend_its_hp() {
    let (state, arc, mut rx) = fixture().await;
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 0).await["ok"],
        true
    );
    {
        let mut room = arc.write().await;
        let puppet = read(&room.players["test-player"]).l[0].clone();
        let mut enemy = room
            .enemies
            .values()
            .find(|e| e.speed > 0.0 && e.atk > 0.0)
            .unwrap()
            .clone();
        enemy.x = puppet.x;
        enemy.y = puppet.y;
        enemy.spawn_x = puppet.x;
        enemy.spawn_y = puppet.y;
        enemy.hp = 10000.0;
        enemy.hp_max = 10000.0;
        enemy.atk = 19.0;
        enemy.stun_t = 0.0;
        enemy.last_attack_ms = 0;
        enemy.aggro_target = Some(puppet.i.clone());
        room.enemies.clear();
        room.enemies.insert(enemy.id.clone(), enemy);
        let p = room.players.get_mut("test-player").unwrap();
        p.sp = p.sp_max;
        p.bp = p.bp_max;
        enroll_combat_player(&state, p);
    }
    received(&mut rx);
    let before = arc.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    tick_room(&state, arc.clone(), AppState::now_ms(), 1.0).await;
    assert_eq!(
        arc.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(received(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    tick_room(&state, arc.clone(), AppState::now_ms(), 1.0).await;
    let room = arc.read().await;
    let p = &room.players["test-player"];
    assert_eq!(p.hp, 100.0);
    assert_eq!(read(p).l[0].hp, 281.0);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save,
        p.persisted_save()
    );
    let packets = received(&mut rx);
    let snapshot = packets
        .iter()
        .find(|p| p["op"] == "khoiloi" && p["act"] == "bay")
        .unwrap();
    assert!((snapshot["l"][0]["h"].as_f64().unwrap() - 281.0 / 3.0).abs() < 0.001);
}

#[tokio::test]
async fn puppets_snapshots_hide_stale_context_and_concealed_owner_per_observer() {
    let (mut state, arc, _) = fixture().await;
    assert_eq!(
        call(&state, &arc, "khoiloi.goi", "khoi_loi_bich_moc", 0).await["ok"],
        true
    );
    let now = AppState::now_ms();
    let mut room = arc.read().await.clone();
    let original = room.players["test-player"].clone();
    assert_eq!(
        snapshot(&state, &room, "test-player", now)["l"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    for reason in ["epoch", "map", "khu"] {
        let p = room.players.get_mut("test-player").unwrap();
        *p = original.clone();
        match reason {
            "epoch" => p.map_epoch += 1,
            "map" => p.map_id = "duoc_vien".into(),
            _ => p.khu += 1,
        }
        assert_eq!(
            snapshot(&state, &room, "test-player", now)["l"],
            json!([]),
            "{reason}"
        );
    }
    // Isolate recipient projection from the separate public ban on summoning
    // in match maps. An active actor must never reveal its concealed owner,
    // even if a future activity permits it or a restored frame contains it.
    let config = Arc::get_mut(&mut state).unwrap();
    let map = config.world_data["MapData"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find(|m| m["id"] == "tam_ma")
        .unwrap();
    map["scope"] = json!("world");
    room.map_id = "tam_ma".into();
    let mut owner = original.clone();
    owner.map_id = room.map_id.clone();
    owner.save[SAVE]["map"] = json!(owner.map_id);
    room.players.insert(owner.id.clone(), owner);
    let mut observer = original;
    observer.id = "observer".into();
    observer.user_id = observer.id.clone();
    observer.map_id = room.map_id.clone();
    observer.save["bag"] = json!({});
    room.players.insert(observer.id.clone(), observer);
    room.social_runtime
        .insert("tamma".into(), json!({"dead":["test-player"]}));
    assert_eq!(
        snapshot(&state, &room, "test-player", now)["l"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(snapshot(&state, &room, "observer", now)["l"], json!([]));
}
