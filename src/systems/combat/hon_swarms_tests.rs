use super::*;
use crate::state::test_support;

async fn fixture(
    dao: &str,
) -> (
    Arc<AppState>,
    Arc<tokio::sync::RwLock<MapRoom>>,
    String,
    tokio::sync::mpsc::UnboundedReceiver<String>,
) {
    let state = test_support::state();
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let enemy_id;
    {
        let mut room = arc.write().await;
        let mut enemy = room.enemies.values().next().unwrap().clone();
        enemy_id = enemy.id.clone();
        enemy.x = 400.0;
        enemy.y = 400.0;
        enemy.hp = 1000.0;
        enemy.hp_max = 1000.0;
        enemy.aggro_target = Some("test-player".into());
        enemy.dead = false;
        enemy.exp = 17;
        room.enemies.clear();
        room.enemies.insert(enemy_id.clone(), enemy);
        let mut p = test_support::player(&state);
        p.map_id = "thanh_truc_lam".into();
        p.x = 400.0;
        p.y = 400.0;
        p.atk = 10.0;
        p.tx = tx;
        p.save["realm"] = json!("truc_co_1");
        p.save["flags"]["honTuDong"] = json!(true);
        let relic = state.world_data["ChinhDao"]["VAT"][dao].as_str().unwrap();
        let item = state.world_data["ChinhDao"]["BAY"][dao].as_str().unwrap();
        p.save["bag"] = json!({relic:1,item:1});
        enroll_combat_player(&state, &p);
        room.players.insert(p.id.clone(), p);
    }
    (state, arc, enemy_id, rx)
}

async fn phase(state: &Arc<AppState>, arc: &Arc<tokio::sync::RwLock<MapRoom>>, now: i64) -> bool {
    let mut room = arc.write().await;
    let mut draft = CombatDraft::new(&room);
    tick(state, &mut draft.room, now).await;
    broadcast(state, &mut draft.room, now);
    draft.publish(state, &mut room, "hon.test")
}

fn received(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut result = Vec::new();
    while let Ok(p) = rx.try_recv() {
        result.push(serde_json::from_str(&p).unwrap());
    }
    result
}

#[tokio::test]
async fn hon_swarms_all_eight_paths_attack_after_native_arc_and_keep_permanent_creature() {
    for (dao, style) in [
        ("chinh", "k"),
        ("ma", ""),
        ("the", "q"),
        ("hop", "d"),
        ("nho", "v"),
        ("huyet", "h"),
        ("doc", "t"),
        ("thien", "b"),
    ] {
        let (state, arc, enemy, mut rx) = fixture(dao).await;
        assert!(phase(&state, &arc, 10000).await);
        {
            let room = arc.read().await;
            assert_eq!(room.enemies[&enemy].hp, 1000.0, "{dao}: windup");
            let packet = snapshot(&state, &room, "test-player", 10000);
            assert_eq!(packet["b"][0]["a"], 1, "{dao}");
            assert_eq!(packet["b"][0]["m"], enemy, "{dao}");
            if !style.is_empty() {
                assert_eq!(packet["b"][0][style], true, "{dao}");
            }
        }
        assert!(phase(&state, &arc, 10240).await);
        let room = arc.read().await;
        assert_eq!(room.enemies[&enemy].hp, 985.0, "{dao}");
        let item = state.world_data["ChinhDao"]["BAY"][dao].as_str().unwrap();
        assert_eq!(bag_item_count(&room.players["test-player"].save, item), 1);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            room.players["test-player"].persisted_save()
        );
        assert_eq!(
            received(&mut rx)
                .iter()
                .filter(|p| p["op"] == "hit")
                .count(),
            1,
            "{dao}"
        );
    }
}

#[tokio::test]
async fn hon_swarms_auto_karma_realm_downed_and_relic_gates_stop_hits_without_losing_training() {
    for fault in ["auto", "karma", "realm", "downed", "relic"] {
        let (state, arc, enemy, _) = fixture("chinh").await;
        {
            let mut room = arc.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            match fault {
                "auto" => p.save["flags"]["honTuDong"] = json!(false),
                "karma" => p.save["satNghiep"] = json!(1),
                "realm" => p.save["realm"] = json!("luyen_khi_13"),
                "downed" => p.downed = true,
                _ => {
                    p.save["bag"]["kiem_hap"] = json!(0);
                    p.save["flags"]["dao"] = json!("chinh");
                }
            }
        }
        assert!(phase(&state, &arc, 10000).await);
        assert!(phase(&state, &arc, 11000).await);
        let room = arc.read().await;
        assert_eq!(room.enemies[&enemy].hp, 1000.0, "{fault}");
        assert_eq!(
            bag_item_count(&room.players["test-player"].save, "kiem_linh"),
            1,
            "{fault}"
        );
        assert_eq!(
            snapshot(&state, &room, "test-player", 11000)["b"],
            json!([]),
            "{fault}"
        );
    }
    let (state, arc, enemy, _) = fixture("ma").await;
    arc.write()
        .await
        .players
        .get_mut("test-player")
        .unwrap()
        .save["satNghiep"] = json!(100);
    assert!(phase(&state, &arc, 10000).await);
    assert!(phase(&state, &arc, 10240).await);
    assert_eq!(
        arc.read().await.enemies[&enemy].hp,
        985.0,
        "Ma's public swarm remains active with karma"
    );
}

#[tokio::test]
async fn hon_swarms_cadence_and_budget_prevent_tick_bursts_or_toggle_reset_exploits() {
    let (state, arc, enemy, _) = fixture("chinh").await;
    arc.write()
        .await
        .players
        .get_mut("test-player")
        .unwrap()
        .save["bag"]["kiem_linh"] = json!(5);
    for now in (10000..15000).step_by(100) {
        assert!(phase(&state, &arc, now).await);
    }
    {
        let room = arc.read().await;
        let runtime: Runtime =
            serde_json::from_value(room.players["test-player"].save[SAVE].clone()).unwrap();
        assert_eq!(
            runtime.a, 4,
            "5 creatures respect the public 1.2 ATK/s budget"
        );
        assert_eq!(room.enemies[&enemy].hp, 940.0);
    }
    {
        let mut room = arc.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        p.save["flags"]["honTuDong"] = json!(false);
    }
    assert!(phase(&state, &arc, 14901).await);
    arc.write()
        .await
        .players
        .get_mut("test-player")
        .unwrap()
        .save["flags"]["honTuDong"] = json!(true);
    assert!(phase(&state, &arc, 14902).await);
    let room = arc.read().await;
    assert_eq!(
        room.players["test-player"].save[SAVE]["a"], 4,
        "toggle cannot reset a creature's recovery or shared budget"
    );
}

#[tokio::test]
async fn hon_swarms_failed_storage_defers_attack_animation_damage_loot_and_restart_schedule() {
    let (state, arc, enemy, mut rx) = fixture("chinh").await;
    arc.write().await.enemies.get_mut(&enemy).unwrap().hp = 10.0;
    let before = arc.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    assert!(!phase(&state, &arc, 10000).await);
    assert_eq!(
        arc.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(received(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    assert!(phase(&state, &arc, 10000).await);
    received(&mut rx);
    let pending = arc.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    assert!(!phase(&state, &arc, 10240).await);
    assert_eq!(
        arc.read().await.players["test-player"].persisted_save(),
        pending
    );
    assert!(!arc.read().await.enemies[&enemy].dead);
    assert!(received(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    assert!(phase(&state, &arc, 10240).await);
    let room = arc.read().await;
    assert!(room.enemies[&enemy].dead);
    assert!(
        room.players["test-player"].save["exp"]
            .as_i64()
            .unwrap_or(0)
            >= 17
    );
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save,
        room.players["test-player"].persisted_save()
    );
    assert_eq!(
        received(&mut rx)
            .iter()
            .filter(|p| p["op"] == "kill")
            .count(),
        1
    );
}

#[tokio::test]
async fn hon_swarms_cancel_departed_context_and_out_of_range_hits_without_losing_creatures() {
    for reason in ["epoch", "range", "auto"] {
        let (state, arc, enemy, _) = fixture("chinh").await;
        assert!(phase(&state, &arc, 10000).await);
        {
            let mut room = arc.write().await;
            match reason {
                "epoch" => room.players.get_mut("test-player").unwrap().map_epoch += 1,
                "range" => room.enemies.get_mut(&enemy).unwrap().x += 1000.0,
                _ => {
                    room.players.get_mut("test-player").unwrap().save["flags"]["honTuDong"] =
                        json!(false)
                }
            }
        }
        assert!(phase(&state, &arc, 10240).await);
        let room = arc.read().await;
        assert_eq!(room.enemies[&enemy].hp, 1000.0, "{reason}");
        assert_eq!(
            bag_item_count(&room.players["test-player"].save, "kiem_linh"),
            1,
            "{reason}"
        );
        assert_eq!(
            room.players["test-player"].save[SAVE]["next"][0], 15000,
            "map transitions preserve absolute attack recovery"
        );
    }
}

#[tokio::test]
async fn hon_swarms_pvp_requires_real_permission_and_uses_half_player_damage() {
    let (state, arc, _, _) = fixture("ma").await;
    {
        let mut room = arc.write().await;
        room.enemies.clear();
        let mut target = test_support::player(&state);
        target.id = "target".into();
        target.user_id = "target".into();
        target.map_id = "thanh_truc_lam".into();
        target.x = 400.0;
        target.y = 400.0;
        target.bp = 0.0;
        enroll_combat_player(&state, &target);
        room.players.insert(target.id.clone(), target);
        let p = room.players.get_mut("test-player").unwrap();
        owner_target(&state, p, "target", 10000);
    }
    assert!(phase(&state, &arc, 10000).await);
    assert!(phase(&state, &arc, 10240).await);
    assert_eq!(arc.read().await.players["target"].hp, 100.0);
    {
        let mut room = arc.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        p.do_sat = true;
        p.do_sat_until_ms = 20000;
    }
    assert!(phase(&state, &arc, 11000).await);
    assert!(phase(&state, &arc, 11240).await);
    assert_eq!(
        arc.read().await.players["target"].hp,
        93.0,
        "floor(10 ATK*1.5*0.5)=7 damage"
    );
}

#[tokio::test]
async fn hon_swarms_snapshots_hide_stale_context_and_concealed_owner_per_observer() {
    let (state, arc, _, _) = fixture("chinh").await;
    assert!(phase(&state, &arc, 10000).await);
    let mut room = arc.read().await.clone();
    let original = room.players["test-player"].clone();
    for reason in ["epoch", "map", "khu", "dao"] {
        let p = room.players.get_mut("test-player").unwrap();
        *p = original.clone();
        match reason {
            "epoch" => p.map_epoch += 1,
            "map" => p.map_id = "duoc_vien".into(),
            "khu" => p.khu += 1,
            _ => {
                p.save["bag"] = json!({"hon_phien":1,"am_hon":1});
            }
        }
        assert_eq!(
            snapshot(&state, &room, "test-player", 10000)["b"],
            json!([]),
            "{reason}"
        );
    }
    let mut owner = original.clone();
    room.map_id = "tam_ma".into();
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
        snapshot(&state, &room, "test-player", 10000)["b"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let hidden = snapshot(&state, &room, "observer", 10000);
    assert_eq!(hidden["b"], json!([]));
    assert_eq!(
        hidden["ch"],
        json!([]),
        "concealment must also hide the Dao owner list"
    );
}
