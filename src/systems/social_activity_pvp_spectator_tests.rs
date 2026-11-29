use super::*;
use crate::state::test_support;
use std::sync::Arc;
use tokio::sync::mpsc;

const AT: i64 = 1_800_000_000_000;

async fn fixture() -> (Arc<AppState>, MapRoom, Vec<String>, i64) {
    let state = test_support::state();
    let mut room = state.get_or_create_room("tan_vien", 1).read().await.clone();
    let mut ids = Vec::new();
    for i in 0..4 {
        let mut p = test_support::player(&state);
        p.id = format!("ct-ghost-{i}");
        p.user_id = p.id.clone();
        p.name = format!("Tu sĩ {i}");
        p.save["realm"] = json!("luyen_khi_13");
        p.save["stones"] = json!(10_000);
        p.save[SAVE] = Value::Null;
        p.hp = 100.0;
        p.hp_max = 100.0;
        p.bp = 0.0;
        p.bp_max = 0.0;
        p.atk = 40.0;
        p.invuln_until_ms = 0;
        super::super::super::transactions::enroll(&state, &p);
        ids.push(p.id.clone());
        room.players.insert(p.id.clone(), p);
    }
    for (i, id) in ids.iter().enumerate() {
        assert_eq!(
            command(&state, &mut room, id, "ghiDanh", json!({}), AT + i as i64)["ok"],
            true
        );
    }
    super::tick(&state, &mut room, AT + GATHER_MS + 1);
    let session = room.players[&ids[0]].save[SAVE].clone();
    room.map_id = session["map"].as_str().unwrap().into();
    room.khu = session["khu"].as_u64().unwrap() as u32;
    room.enemies.clear();
    room.social_runtime.clear();
    let mut players: Vec<_> = room.players.values().cloned().collect();
    for (i, p) in players.iter_mut().enumerate() {
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        p.x = 2048.0 + i as f64;
        p.y = 2048.0;
        super::super::super::ack_activity_warp(p);
    }
    state
        .transact_players_state(&mut players, |_| (json!({"ok":true}), true))
        .unwrap();
    for p in players {
        room.players.insert(p.id.clone(), p);
    }
    (state, room, ids, session["readyAt"].as_i64().unwrap())
}

fn command(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    act: &str,
    payload: Value,
    now: i64,
) -> Value {
    super::handle(state, room, id, "chientruong", act, &payload, now).unwrap()
}

fn eliminate(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    mut now: i64,
) -> i64 {
    for death in 0..3 {
        assert!(
            crate::systems::combat::damage_player_with_passives(
                state, room, attacker, target, 10_000.0, now, false
            ) > 0.0
        );
        if death < 2 {
            super::tick(state, room, now + 5_000);
            now += 8_000;
        }
    }
    now
}

fn messages(rx: &mut mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut result = Vec::new();
    while let Ok(text) = rx.try_recv() {
        if let Ok(packet) = serde_json::from_str::<Value>(&text) {
            result.push(packet);
        }
    }
    result
}

#[tokio::test]
async fn ct_ghost_elimination_enters_native_camera_and_cannot_fight_or_interact() {
    let (state, mut room, ids, ready) = fixture().await;
    let (tx, mut rx) = mpsc::unbounded_channel();
    room.players.get_mut(&ids[1]).unwrap().tx = tx;
    let at = eliminate(&state, &mut room, &ids[0], &ids[1], ready);
    let ghost = &room.players[&ids[1]];
    assert_eq!(ghost.save[SAVE]["lives"], 0);
    assert_eq!(ghost.save[SAVE]["spectator"], true);
    assert_eq!(ghost.save[SAVE]["watch"]["id"], ids[0]);
    assert_eq!(ghost.save[SAVE]["rewarded"], false);
    assert_eq!(ghost.save["stones"], 10_000);
    assert_eq!(ghost.x, room.players[&ids[0]].x);
    assert!(crate::systems::tournament::is_spectator(ghost));
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["watch"],
        ghost.save[SAVE]["watch"]
    );
    let packets = messages(&mut rx);
    assert!(packets
        .iter()
        .any(|p| p["op"] == "chientruong" && p["act"] == "loai" && p["hang"] == 4));
    assert!(packets
        .iter()
        .any(|p| p["op"] == "chientruong" && p["act"] == "bong"));
    assert!(packets
        .iter()
        .any(|p| p["op"] == "chientruong" && p["act"] == "xem" && p["id"] == ids[0]));
    assert_eq!(activity_pvp(&room, &ids[1], &ids[0], at), Some(false));
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], at), Some(false));
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "moRuong",
            json!({"id":"huyet_lan_0"}),
            at
        )["ok"],
        false
    );
    assert_eq!(
        command(&state, &mut room, &ids[1], "nhanThuong", json!({}), at)["ok"],
        false
    );
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[0],
            "theoDoi",
            json!({"huong":1}),
            at
        )["ok"],
        false
    );
}

#[tokio::test]
async fn ct_ghost_rotation_wraps_valid_targets_and_rollback_publishes_nothing() {
    let (state, mut room, ids, ready) = fixture().await;
    let at = eliminate(&state, &mut room, &ids[0], &ids[1], ready);
    let (tx, mut rx) = mpsc::unbounded_channel();
    room.players.get_mut(&ids[1]).unwrap().tx = tx;
    let before = room.players[&ids[1]].save.clone();
    let before_runtime = room.players[&ids[1]].clone();
    // Durable saves also contain the server-owned combat checkpoint. Capture
    // that representation independently of the public live save projection.
    let before_account = state.accounts.get(&ids[1]).unwrap().save.clone();
    let x = room.players[&ids[1]].x;
    test_support::fail_writes(&state, true);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "theoDoi",
            json!({"huong":1}),
            at + 1
        )["ok"],
        false
    );
    assert_eq!(room.players[&ids[1]].save, before);
    assert!(room.players[&ids[1]].same_persisted_runtime(&before_runtime));
    assert_eq!(room.players[&ids[1]].x, x);
    assert_eq!(state.accounts.get(&ids[1]).unwrap().save, before_account);
    assert!(messages(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "theoDoi",
            json!({"huong":1}),
            at + 2
        )["watch"]["id"],
        ids[2]
    );
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "theoDoi",
            json!({"huong":-1}),
            at + 3
        )["watch"]["id"],
        ids[0]
    );
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "theoDoi",
            json!({"huong":-1}),
            at + 4
        )["watch"]["id"],
        ids[3]
    );
    assert_eq!(room.players[&ids[1]].save["stones"], before["stones"]);
    assert_eq!(usage(&room.players[&ids[1]], "chientruong", at), 1);
}

#[tokio::test]
async fn ct_ghost_reconnect_restores_persisted_target_without_reentry_or_rewards() {
    let (state, mut room, ids, ready) = fixture().await;
    let at = eliminate(&state, &mut room, &ids[0], &ids[1], ready);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "theoDoi",
            json!({"huong":1}),
            at + 1
        )["watch"]["id"],
        ids[2]
    );
    let restarted = test_support::restart(&state);
    for id in &ids {
        room.players.get_mut(id).unwrap().save = restarted.accounts.get(id).unwrap().save.clone();
    }
    let (tx, mut rx) = mpsc::unbounded_channel();
    room.players.get_mut(&ids[1]).unwrap().tx = tx;
    assert_eq!(
        command(&restarted, &mut room, &ids[1], "vao", json!({}), at + 1000)["ok"],
        true
    );
    let ghost = &room.players[&ids[1]];
    assert_eq!(ghost.save[SAVE]["watch"]["id"], ids[2]);
    assert_eq!(ghost.save[SAVE]["lives"], 0);
    assert_eq!(ghost.save[SAVE]["rewarded"], false);
    assert_eq!(usage(ghost, "chientruong", at), 1);
    let packets = messages(&mut rx);
    assert!(packets.iter().any(|p| p["act"] == "tha"));
    assert!(packets.iter().any(|p| p["act"] == "bong"));
    assert!(packets
        .iter()
        .any(|p| p["act"] == "xem" && p["id"] == ids[2]));
    assert!(ghost.save[SAVE]["pendingWarp"].is_object());
}

#[tokio::test]
async fn ct_ghost_target_loss_selects_another_survivor_and_early_exit_does_not_reward() {
    let (state, mut room, ids, ready) = fixture().await;
    let at = eliminate(&state, &mut room, &ids[0], &ids[1], ready);
    let at = eliminate(&state, &mut room, &ids[2], &ids[0], at + 1);
    assert_eq!(room.players[&ids[1]].save[SAVE]["watch"]["id"], ids[2]);
    assert_ne!(room.players[&ids[1]].save[SAVE]["watch"]["id"], ids[0]);
    let old = room.players[&ids[1]].save["stones"].clone();
    assert_eq!(
        command(&state, &mut room, &ids[1], "roi", json!({}), at + 1)["ok"],
        true
    );
    let ghost = &room.players[&ids[1]];
    assert_eq!(ghost.save[SAVE]["active"], false);
    assert_eq!(ghost.save[SAVE]["abandoned"], true);
    assert_eq!(ghost.save["stones"], old);
    assert!(ghost.save[SAVE]["rewards"].as_array().unwrap().is_empty());
    assert_eq!(ghost.save[SAVE]["pendingWarp"]["mapId"], "tan_vien");
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "theoDoi",
            json!({"huong":1}),
            at + 2
        )["ok"],
        false
    );
}

#[tokio::test]
async fn ct_ghost_waiting_for_match_end_keeps_legitimate_placement_reward_exactly_once() {
    let (state, mut room, ids, ready) = fixture().await;
    let at = eliminate(&state, &mut room, &ids[0], &ids[1], ready);
    let at = eliminate(&state, &mut room, &ids[0], &ids[2], at + 1);
    let at = eliminate(&state, &mut room, &ids[0], &ids[3], at + 1);
    super::tick(&state, &mut room, at + 1);
    let ghost = &room.players[&ids[1]];
    assert_eq!(ghost.save[SAVE]["active"], false);
    assert_eq!(ghost.save[SAVE]["rewarded"], true);
    assert!(ghost.save[SAVE]["rewards"]
        .as_array()
        .is_some_and(|r| !r.is_empty()));
    let save = ghost.save.clone();
    assert_eq!(
        command(&state, &mut room, &ids[1], "nhanThuong", json!({}), at + 2)["ok"],
        true
    );
    assert_eq!(room.players[&ids[1]].save, save);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[1],
            "theoDoi",
            json!({"huong":1}),
            at + 3
        )["ok"],
        false
    );
}
