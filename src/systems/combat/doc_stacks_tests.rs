use super::*;
use crate::state::test_support;

async fn fixture() -> (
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
        let mut e = room.enemies.values().next().unwrap().clone();
        e.x = 400.0;
        e.y = 400.0;
        e.hp = 1000.0;
        e.hp_max = 1000.0;
        e.dead = false;
        e.exp = 19;
        enemy_id = e.id.clone();
        room.enemies.clear();
        room.enemies.insert(enemy_id.clone(), e);
        let mut p = test_support::player(&state);
        p.x = 400.0;
        p.y = 400.0;
        p.map_id = room.map_id.clone();
        p.save["realm"] = json!("truc_co_1");
        p.save["bag"] = json!({"van_doc_ho_lo":1});
        p.skill_power = 100.0;
        p.tx = tx;
        enroll_combat_player(&state, &p);
        room.players.insert(p.id.clone(), p);
    }
    (state, arc, enemy_id, rx)
}

async fn phase(
    state: &Arc<AppState>,
    arc: &Arc<tokio::sync::RwLock<MapRoom>>,
    target: &str,
    now: i64,
    n: u32,
) -> bool {
    let mut room = arc.write().await;
    let mut draft = CombatDraft::new(&room);
    if n > 0 {
        attach(state, &mut draft.room, "test-player", target, n, 100.0, now);
    }
    tick(state, &mut draft.room, now).await;
    draft.publish(state, &mut room, "doc.test")
}

fn packets(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut out = Vec::new();
    while let Ok(p) = rx.try_recv() {
        out.push(serde_json::from_str(&p).unwrap());
    }
    out
}

#[tokio::test]
async fn doc_stacks_real_poison_ticks_caps_refreshes_and_keeps_strongest_source_power() {
    let (state, arc, e, mut rx) = fixture().await;
    assert!(phase(&state, &arc, &e, 10000, 3).await);
    assert_eq!(arc.read().await.enemies[&e].hp, 1000.0);
    assert!(phase(&state, &arc, &e, 11000, 0).await);
    assert_eq!(arc.read().await.enemies[&e].hp, 982.0);
    {
        let mut room = arc.write().await;
        let mut draft = CombatDraft::new(&room);
        attach(&state, &mut draft.room, "test-player", &e, 20, 50.0, 11500);
        let r = read(&draft.room.players["test-player"]);
        let s = &r.targets[&e];
        assert_eq!(s.n, 10);
        assert_eq!(s.unit, 6.0);
        assert_eq!(s.until, 17500);
        assert_eq!(s.next, 12000);
        assert!(draft.publish(&state, &mut room, "doc.refresh"));
    }
    assert!(phase(&state, &arc, &e, 12000, 0).await);
    let room = arc.read().await;
    assert_eq!(room.enemies[&e].hp, 922.0);
    let snap = snapshots(&state, &room, "test-player", 12000);
    assert_eq!(snap[0]["k"], "doc");
    assert_eq!(snap[0]["n"], 10);
    assert_eq!(snap[0]["t"], "e");
    assert_eq!(
        world_enemies_for(&state, &room, "test-player", 12000)[0]["dk"],
        true
    );
    assert!(packets(&mut rx)
        .iter()
        .any(|p| p["k"] == "doc" && p["n"] == 3));
}

#[tokio::test]
async fn doc_stacks_public_one_second_cadence_last_tick_and_no_overdue_burst() {
    let (state, arc, e, _) = fixture().await;
    assert!(phase(&state, &arc, &e, 10000, 1).await);
    assert!(phase(&state, &arc, &e, 14000, 0).await);
    assert_eq!(arc.read().await.enemies[&e].hp, 994.0);
    assert!(phase(&state, &arc, &e, 14001, 0).await);
    assert_eq!(arc.read().await.enemies[&e].hp, 994.0);
    assert!(phase(&state, &arc, &e, 15000, 0).await);
    assert!(phase(&state, &arc, &e, 16000, 0).await);
    let room = arc.read().await;
    assert_eq!(room.enemies[&e].hp, 982.0);
    assert_eq!(highest(&room, &e, 16000), 0);
    assert!(read(&room.players["test-player"]).targets.is_empty());
    assert!(snapshots(&state, &room, "test-player", 16000).is_empty());
}

#[tokio::test]
async fn doc_stacks_failed_commit_rolls_back_stack_native_damage_schedule_and_kill_reward() {
    let (state, arc, e, mut rx) = fixture().await;
    let before = arc.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    assert!(!phase(&state, &arc, &e, 10000, 3).await);
    assert_eq!(
        arc.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(packets(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    assert!(phase(&state, &arc, &e, 10000, 3).await);
    packets(&mut rx);
    arc.write().await.enemies.get_mut(&e).unwrap().hp = 10.0;
    let before = arc.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    assert!(!phase(&state, &arc, &e, 11000, 0).await);
    assert_eq!(
        arc.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(!arc.read().await.enemies[&e].dead);
    assert!(packets(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    assert!(phase(&state, &arc, &e, 11000, 0).await);
    let room = arc.read().await;
    assert!(room.enemies[&e].dead);
    assert!(
        room.players["test-player"].save["exp"]
            .as_i64()
            .unwrap_or(0)
            >= 19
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
        packets(&mut rx)
            .iter()
            .filter(|p| p["op"] == "kill")
            .count(),
        1
    );
}

#[tokio::test]
async fn doc_stacks_owner_epoch_death_spectator_and_map_departure_cancel_future_damage() {
    for reason in ["epoch", "death", "spectator", "map"] {
        let (state, arc, e, _) = fixture().await;
        assert!(phase(&state, &arc, &e, 10000, 2).await);
        {
            let mut room = arc.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            match reason {
                "epoch" => p.map_epoch += 1,
                "death" => p.downed = true,
                "map" => p.map_id = "duoc_vien".into(),
                _ => p.save["svActivity"] = json!({"kind":"tamlo","active":true,"spectator":true}),
            }
        }
        assert!(phase(&state, &arc, &e, 11000, 0).await);
        let room = arc.read().await;
        assert_eq!(room.enemies[&e].hp, 1000.0, "{reason}");
        assert!(read(&room.players["test-player"]).targets.is_empty());
    }
}

#[tokio::test]
async fn doc_stacks_hu_kim_uses_highest_source_and_public_sword_vulnerability() {
    let (state, arc, e, _) = fixture().await;
    let mut room = arc.write().await;
    attach(&state, &mut room, "test-player", &e, 10, 100.0, 10000);
    assert!((outgoing_multiplier(&state, &room, &e, 10000) - 0.9).abs() < 0.00001);
    let mut target = test_support::player(&state);
    target.id = "target".into();
    target.user_id = target.id.clone();
    target.map_id = room.map_id.clone();
    target.save["bag"] = json!({"kiem_hap":1});
    target.invuln_until_ms = 0;
    room.players.get_mut("test-player").unwrap().do_sat = true;
    room.players.get_mut("test-player").unwrap().do_sat_until_ms = 20000;
    room.players.insert(target.id.clone(), target);
    attach(&state, &mut room, "test-player", "target", 10, 100.0, 10000);
    assert!((outgoing_multiplier(&state, &room, "target", 10000) - 0.85).abs() < 0.00001);
    assert_eq!(
        control_multiplier(&state, &room.players["test-player"]),
        0.75
    );
    assert_eq!(control_multiplier(&state, &room.players["target"]), 1.0);
    assert_eq!(outgoing_multiplier(&state, &room, "target", 16000), 1.0);
}

#[tokio::test]
async fn doc_stacks_catalog_skill_metadata_and_real_status_hit_apply_stacks_and_doc_the() {
    let (state, arc, e, _) = fixture().await;
    let mut room = arc.write().await;
    let effect = skill_effect(&state.game_data["Skills_DEFS"]["thuc_kim_trung_trieu"]);
    assert_eq!(effect[0], json!({"kind":"doc","n":3}));
    assert!(
        hit_target(
            &state,
            &mut room,
            "test-player",
            &e,
            10.0,
            &effect,
            100.0,
            10000
        )
        .await
    );
    assert_eq!(highest(&room, &e, 10000), 3);
    assert_eq!(room.enemies[&e].hp, 990.0);
    let source = "test-player";
    apply_status_with_passives(
        &state,
        &mut room,
        source,
        source,
        &json!({"kind":"stun","time":4}),
        100.0,
        10000,
    );
    assert_eq!(
        room.players[source].save[COMBAT_STATUS]["stun"]["until"],
        13000
    );
    apply_status_with_passives(
        &state,
        &mut room,
        source,
        source,
        &json!({"kind":"root","time":4}),
        100.0,
        10000,
    );
    assert_eq!(
        room.players[source].save[COMBAT_STATUS]["root"]["until"],
        13000
    );
    cleanse(&state, &mut room, &e, 10500);
    assert_eq!(highest(&room, &e, 10500), 0);
    assert!(snapshots(&state, &room, "test-player", 10500).is_empty());
}

#[tokio::test]
async fn doc_stacks_independent_casters_are_bounded_to_eight_and_oldest_source_is_evicted() {
    let (state, arc, e, _) = fixture().await;
    let mut room = arc.write().await;
    let original = room.players["test-player"].clone();
    room.players.clear();
    for i in 0..9 {
        let mut p = original.clone();
        p.id = format!("doc-{i}");
        p.user_id = p.id.clone();
        room.players.insert(p.id.clone(), p);
    }
    for i in 0..9 {
        attach(
            &state,
            &mut room,
            &format!("doc-{i}"),
            &e,
            1,
            100.0,
            10000 + i,
        );
    }
    assert!(read(&room.players["doc-0"]).targets.is_empty());
    assert_eq!(snapshots(&state, &room, "doc-1", 10010).len(), 8);
    assert_eq!(
        highest(&room, &e, 10010),
        1,
        "Hủ Kim uses the highest owner's stack, never all owners' sum"
    );
}
