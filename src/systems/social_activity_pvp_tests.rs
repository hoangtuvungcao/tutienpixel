use super::*;
use crate::state::test_support;
use std::sync::Arc;

const AT: i64 = 1_800_000_000_000;

async fn fixture(count: usize) -> (Arc<AppState>, MapRoom, Vec<String>) {
    let state = test_support::state();
    let room = state.get_or_create_room("tan_vien", 1).read().await.clone();
    let mut room = room;
    let mut ids = Vec::new();
    for index in 0..count {
        let mut p = test_support::player(&state);
        p.id = format!("human-activity-{index}");
        p.user_id = p.id.clone();
        p.name = format!("Đạo hữu {index}");
        p.map_id = "tan_vien".into();
        p.khu = 1;
        p.save["realm"] = json!("luyen_khi_13");
        p.save["stones"] = json!(10_000);
        p.save[SAVE] = Value::Null;
        p.hp = 100.0;
        p.hp_max = 100.0;
        p.bp = 0.0;
        p.bp_max = 0.0;
        p.atk = 40.0;
        p.invuln_until_ms = 0;
        add_bag_item(&mut p.save, "hu_khong_lenh", 1);
        super::super::super::transactions::enroll(&state, &p);
        ids.push(p.id.clone());
        room.players.insert(p.id.clone(), p);
    }
    (state, room, ids)
}

fn enter_queue(state: &AppState, room: &mut MapRoom, id: &str, kind: &str, now: i64) -> Value {
    super::handle(state, room, id, kind, "ghiDanh", &json!({}), now).unwrap()
}

fn battle(state: &AppState, room: &mut MapRoom, ids: &[String], kind: &str) -> i64 {
    for (index, id) in ids.iter().enumerate() {
        let result = enter_queue(state, room, id, kind, AT + index as i64);
        assert_eq!(result["ok"], true, "{result}");
    }
    super::tick(state, room, AT + GATHER_MS + 1);
    let session = room.players[&ids[0]].save[SAVE].clone();
    assert_eq!(session["phase"], "battle");
    room.map_id = session["map"].as_str().unwrap().into();
    room.khu = session["khu"].as_u64().unwrap() as u32;
    room.enemies.clear();
    room.social_runtime.clear();
    let mut players: Vec<_> = room.players.values().cloned().collect();
    for p in &mut players {
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        p.x = 2048.0;
        p.y = 2048.0;
        super::super::super::ack_activity_warp(p);
    }
    state
        .transact_players_state(&mut players, |_| (json!({"ok":true}), true))
        .unwrap();
    for p in players {
        room.players.insert(p.id.clone(), p);
    }
    session["readyAt"].as_i64().unwrap()
}

async fn completed_with_offline_eliminated(
) -> (Arc<AppState>, MapRoom, Vec<String>, OnlinePlayer, i64) {
    let (state, mut room, ids) = fixture(3).await;
    let mut at = battle(&state, &mut room, &ids, "chientruong");
    let mut offline = None;
    for victim in [1, 2] {
        for death in 0..3 {
            assert!(
                crate::systems::combat::damage_player_with_passives(
                    &state,
                    &mut room,
                    &ids[0],
                    &ids[victim],
                    10_000.0,
                    at,
                    false,
                ) > 0.0
            );
            if death < 2 {
                super::tick(&state, &mut room, at + 5_000);
                at += 8_000;
            }
        }
        if victim == 1 {
            let p = room.players.remove(&ids[1]).unwrap();
            assert_eq!(p.save[SAVE]["done"], false);
            assert_eq!(p.save[SAVE]["lives"], 0);
            offline = Some(p);
            at += 1;
        }
    }
    super::tick(&state, &mut room, at + 1);
    for p in room.players.values_mut() {
        assert_eq!(p.save[SAVE]["rewarded"], true);
        p.map_id = "tan_vien".into();
        p.khu = 1;
        super::super::super::ack_activity_warp(p);
    }
    room.map_id = "tan_vien".into();
    room.khu = 1;
    room.enemies.clear();
    room.social_runtime.clear();
    (state, room, ids, offline.unwrap(), at + 2)
}

#[tokio::test]
async fn human_activity_queue_is_free_durable_and_admission_rolls_back_the_whole_roster() {
    let (state, mut room, ids) = fixture(2).await;
    let before = room.players[&ids[0]].save.clone();
    test_support::fail_writes(&state, true);
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "vetnut", AT)["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
    test_support::fail_writes(&state, false);
    for (i, id) in ids.iter().enumerate() {
        assert_eq!(
            enter_queue(&state, &mut room, id, "vetnut", AT + i as i64)["ok"],
            true
        );
        let p = &room.players[id];
        assert_eq!(p.save[SAVE]["phase"], "queue");
        assert_eq!(usage(p, "vetnut", AT), 0);
        assert_eq!(
            crate::systems::combat::bag_item_count(&p.save, "hu_khong_lenh"),
            1
        );
        assert!(p.save[SAVE]["pendingWarp"].is_null());
        assert_eq!(state.accounts.get(id).unwrap().save[SAVE]["phase"], "queue");
    }
    test_support::fail_writes(&state, true);
    super::tick(&state, &mut room, AT + GATHER_MS + 1);
    assert!(ids
        .iter()
        .all(|id| room.players[id].save[SAVE]["phase"] == "queue"));
    assert!(ids
        .iter()
        .all(|id| usage(&room.players[id], "vetnut", AT) == 0));
    test_support::fail_writes(&state, false);
    super::tick(&state, &mut room, AT + GATHER_MS + 2);
    let session = room.players[&ids[0]].save[SAVE].clone();
    assert_eq!(session["training"], false);
    assert_eq!(session["roster"].as_array().unwrap().len(), 2);
    assert_ne!(session["roster"][0]["side"], session["roster"][1]["side"]);
    for id in &ids {
        let p = &room.players[id];
        assert_eq!(p.save[SAVE]["id"], session["id"]);
        assert_eq!(usage(p, "vetnut", AT), 1);
        assert_eq!(
            crate::systems::combat::bag_item_count(&p.save, "hu_khong_lenh"),
            0
        );
        assert_eq!(
            state.accounts.get(id).unwrap().save[SAVE]["id"],
            session["id"]
        );
    }
    super::tick(&state, &mut room, AT + GATHER_MS + 3);
    assert!(ids
        .iter()
        .all(|id| usage(&room.players[id], "vetnut", AT) == 1));
}

#[tokio::test]
async fn human_activity_queue_requires_distinct_real_accounts_and_matching_brackets_and_cancels_free(
) {
    let (state, mut room, ids) = fixture(3).await;
    room.players.get_mut(&ids[1]).unwrap().save["realm"] = json!("truc_co_1");
    room.players.get_mut(&ids[2]).unwrap().user_id = "npc-copy".into();
    assert_eq!(
        enter_queue(&state, &mut room, &ids[2], "chientruong", AT)["ok"],
        false
    );
    for id in &ids[..2] {
        assert_eq!(
            enter_queue(&state, &mut room, id, "chientruong", AT)["ok"],
            true
        );
    }
    super::tick(&state, &mut room, AT + GATHER_MS + 1);
    assert!(ids[..2]
        .iter()
        .all(|id| room.players[id].save[SAVE]["phase"] == "queue"));
    let result = super::handle(
        &state,
        &mut room,
        &ids[0],
        "chientruong",
        "huy",
        &json!({}),
        AT + GATHER_MS + 2,
    )
    .unwrap();
    assert_eq!(result["ok"], true);
    assert_eq!(room.players[&ids[0]].save[SAVE]["active"], false);
    assert_eq!(usage(&room.players[&ids[0]], "chientruong", AT), 0);
    assert_eq!(room.players[&ids[0]].save["stones"], 10_000);
    super::tick(&state, &mut room, AT + QUEUE_MS);
    assert_eq!(room.players[&ids[1]].save[SAVE]["active"], false);
    assert_eq!(usage(&room.players[&ids[1]], "chientruong", AT), 0);
}

#[tokio::test]
async fn human_activity_pvp_overrides_carried_alliances_but_requires_live_roster_phase_and_window()
{
    let (state, mut room, ids) = fixture(2).await;
    let ready = battle(&state, &mut room, &ids, "chientruong");
    for p in room.players.values_mut() {
        p.party_id = Some("old-party".into());
        p.sect_id = Some("old-sect".into());
    }
    assert_eq!(
        activity_allied(&room.players[&ids[0]], &room.players[&ids[1]]),
        Some(false)
    );
    assert_eq!(
        activity_pvp(&room, &ids[0], &ids[1], ready - 1),
        Some(false)
    );
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], ready), Some(true));
    assert_eq!(activity_pvp(&room, &ids[0], &ids[0], ready), Some(false));
    room.players.get_mut(&ids[1]).unwrap().save[SAVE]["spectator"] = json!(true);
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], ready), Some(false));
    room.players.get_mut(&ids[1]).unwrap().save[SAVE]["spectator"] = json!(false);
    room.players.get_mut(&ids[1]).unwrap().save[SAVE]["roster"] = json!([]);
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], ready), Some(false));
    for p in room.players.values_mut() {
        p.save[SAVE]["active"] = json!(false);
    }
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], ready), None);
    assert_eq!(
        activity_allied(&room.players[&ids[0]], &room.players[&ids[1]]),
        None
    );
}

#[tokio::test]
async fn human_activity_native_fatal_damage_lives_and_contribution_commit_together_and_revive_once()
{
    let (state, mut room, ids) = fixture(2).await;
    let ready = battle(&state, &mut room, &ids, "chientruong");
    let before = room.players[&ids[1]].save.clone();
    test_support::fail_writes(&state, true);
    assert_eq!(
        crate::systems::combat::damage_player_with_passives(
            &state, &mut room, &ids[0], &ids[1], 10_000.0, ready, false
        ),
        0.0
    );
    assert_eq!(room.players[&ids[1]].save, before);
    assert_eq!(room.players[&ids[1]].hp, 100.0);
    test_support::fail_writes(&state, false);
    assert!(
        crate::systems::combat::damage_player_with_passives(
            &state, &mut room, &ids[0], &ids[1], 10_000.0, ready, false
        ) > 0.0
    );
    assert_eq!(room.players[&ids[1]].save[SAVE]["lives"], 2);
    assert_eq!(room.players[&ids[0]].save[SAVE]["kills"], 1);
    assert_eq!(room.players[&ids[0]].save[SAVE]["damage"], 100.0);
    assert_eq!(room.players[&ids[1]].downed_until_ms, ready + 5_000);
    let saved = room.players[&ids[0]].save.clone();
    assert_eq!(
        crate::systems::combat::damage_player_with_passives(
            &state,
            &mut room,
            &ids[0],
            &ids[1],
            10_000.0,
            ready + 1,
            false
        ),
        0.0
    );
    assert_eq!(room.players[&ids[0]].save, saved);
    super::tick(&state, &mut room, ready + 4_999);
    assert!(room.players[&ids[1]].downed);
    super::tick(&state, &mut room, ready + 5_000);
    assert!(!room.players[&ids[1]].downed);
    assert_eq!(room.players[&ids[1]].save[SAVE]["lives"], 2);
    assert_eq!(room.players[&ids[1]].hp, 70.0);
    assert_eq!(
        activity_pvp(&room, &ids[0], &ids[1], ready + 7_999),
        Some(false)
    );
    assert_eq!(
        activity_pvp(&room, &ids[0], &ids[1], ready + 8_000),
        Some(true)
    );
}

#[tokio::test]
async fn human_activity_elimination_finishes_real_survival_and_rewards_exactly_once() {
    let (state, mut room, ids) = fixture(2).await;
    let ready = battle(&state, &mut room, &ids, "chientruong");
    let mut at = ready;
    for death in 0..3 {
        assert!(
            crate::systems::combat::damage_player_with_passives(
                &state, &mut room, &ids[0], &ids[1], 10_000.0, at, false
            ) > 0.0
        );
        if death < 2 {
            super::tick(&state, &mut room, at + 5_000);
            at += 8_000;
        }
    }
    assert_eq!(room.players[&ids[0]].save[SAVE]["done"], true);
    assert_eq!(room.players[&ids[0]].save[SAVE]["won"], true);
    assert_eq!(room.players[&ids[1]].save[SAVE]["won"], false);
    assert_eq!(room.players[&ids[0]].save[SAVE]["kills"], 3);
    super::tick(&state, &mut room, at + 1);
    assert!(ids
        .iter()
        .all(|id| room.players[id].save[SAVE]["rewarded"] == true));
    assert_eq!(room.players[&ids[0]].save["stones"], 12_000);
    assert_eq!(room.players[&ids[1]].save["stones"], 12_000);
    let winner = result_packet(&room.players[&ids[0]], at + 1);
    let runner_up = result_packet(&room.players[&ids[1]], at + 1);
    assert_eq!(winner["act"], "ketqua");
    assert_eq!(winner["hang"], 1);
    assert_eq!(winner["soNguoi"], 2);
    assert_eq!(winner["top"][0]["haSat"], 3);
    assert_eq!(runner_up["hang"], 2);
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "ruong_phi_hanh"),
        1
    );
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[1]].save, "ruong_phi_hanh"),
        0
    );
    let saves: Vec<_> = ids.iter().map(|id| room.players[id].save.clone()).collect();
    super::tick(&state, &mut room, at + 2);
    for (id, save) in ids.iter().zip(saves) {
        assert_eq!(room.players[id].save, save);
        assert_eq!(state.accounts.get(id).unwrap().save[SAVE]["rewarded"], true);
    }
}

#[tokio::test]
async fn human_activity_rift_npc_damage_only_unlocks_chest_contribution_and_claim_is_atomic() {
    let (state, mut room, ids) = fixture(2).await;
    let ready = battle(&state, &mut room, &ids, "vetnut");
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], ready), Some(false));
    for stage in 1..=5 {
        let session = room.players[&ids[0]].save[SAVE].clone();
        assert_eq!(session["stage"], stage);
        load_stage(&state, &mut room, &session);
        let enemy = session["mobs"][0]["id"].as_str().unwrap();
        assert!(super::super::hit(
            &state,
            &mut room,
            &ids[0],
            enemy,
            1e12,
            ready + stage as i64
        ));
    }
    let now = ready + 10;
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "chest");
    assert_eq!(room.players[&ids[0]].save[SAVE]["kills"], 0);
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], now), Some(true));
    let session = room.players[&ids[0]].save[SAVE].clone();
    assert!(
        participant(&session, &ids[0]).unwrap()["bossDamage"]
            .as_f64()
            .unwrap()
            > 0.0
    );
    let node = &session["objectives"][0];
    for p in room.players.values_mut() {
        p.x = node["x"].as_f64().unwrap();
        p.y = node["y"].as_f64().unwrap();
    }
    let payload = json!({"id":"hom_hu_khong"});
    assert_eq!(
        super::handle(&state, &mut room, &ids[1], "vetnut", "interact", &payload, now).unwrap()
            ["ok"],
        false
    );
    assert_eq!(
        super::handle(&state, &mut room, &ids[0], "vetnut", "interact", &payload, now).unwrap()
            ["ok"],
        true
    );
    let finish = json!({"id":"hom_hu_khong","phase":"finish"});
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "interact",
            &finish,
            now + 7_999
        )
        .unwrap()["ok"],
        false
    );
    test_support::fail_writes(&state, true);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "interact",
            &finish,
            now + 8_000
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "toai_khong_linh_chi"),
        0
    );
    assert_eq!(room.players[&ids[1]].save[SAVE]["done"], false);
    test_support::fail_writes(&state, false);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "interact",
            &finish,
            now + 8_000
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(room.players[&ids[1]].save[SAVE]["done"], true);
    assert_eq!(room.players[&ids[0]].save[SAVE]["won"], true);
    super::tick(&state, &mut room, now + 8_001);
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "toai_khong_linh_chi"),
        1
    );
    assert_eq!(room.players[&ids[1]].save["stones"], 10_000);
    assert_eq!(room.players[&ids[0]].save["stones"], 11_500);
    let packet = result_packet(&room.players[&ids[0]], now + 8_001);
    assert_eq!(packet["act"], "ket");
    assert_eq!(packet["hom"], true);
    assert_eq!(packet["moiRuong"], "Đạo hữu 0");
    assert_eq!(packet["nhat"]["linh_thach"], 1500);
    assert!(packet["sat"].as_f64().unwrap() > 0.0);
}

#[tokio::test]
async fn human_activity_catalog_reports_real_queue_and_present_players_survive_delayed_tick() {
    let (state, mut room, ids) = fixture(2).await;
    let catalog = super::super::catalog(&state, &room.players[&ids[0]], AT);
    for kind in ["chientruong", "vetnut"] {
        let row = catalog["activities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == kind)
            .unwrap();
        assert_eq!(row["human"], true);
        assert_eq!(row["training"], false);
        if kind == "vetnut" {
            assert_eq!(row["nativeRift"], true);
            assert_eq!(row["minimum"], 1);
            assert_eq!(row["sealMinimum"], 3);
            assert_eq!(row["maximum"], 169);
            assert!(row["queue"].is_null());
        } else {
            assert_eq!(row["minimum"], 2);
            assert_eq!(row["maximum"], 16);
        }
    }
    let ready = battle(&state, &mut room, &ids, "chientruong");
    super::tick(&state, &mut room, ready + ABSENT_MS + 1);
    for id in &ids {
        assert_eq!(room.players[id].save[SAVE]["abandoned"], false);
        assert_eq!(room.players[id].save[SAVE]["lives"], 3);
        assert_eq!(room.players[id].save[SAVE]["done"], false);
    }
}

#[tokio::test]
async fn human_activity_rejoin_keeps_lives_and_absence_expires_without_reward_or_reentry_farming() {
    let (state, mut room, ids) = fixture(2).await;
    let ready = battle(&state, &mut room, &ids, "chientruong");
    super::tick(&state, &mut room, ready);
    let gone = room.players.remove(&ids[1]).unwrap();
    super::tick(&state, &mut room, ready + 10_000);
    room.players.insert(ids[1].clone(), gone.clone());
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "vao",
            &json!({}),
            ready + 20_000
        )
        .unwrap()["ok"],
        true
    );
    super::tick(&state, &mut room, ready + 20_000);
    assert_eq!(room.players[&ids[1]].save[SAVE]["lives"], 3);
    let departed = room.players.remove(&ids[1]).unwrap();
    for step in 3..=7 {
        super::tick(&state, &mut room, ready + step * 10_000);
    }
    assert_eq!(room.players[&ids[0]].save[SAVE]["won"], true);
    let latest = state.accounts.get(&ids[0]).unwrap().save[SAVE].clone();
    assert_eq!(participant(&latest, &ids[1]).unwrap()["abandoned"], true);
    room.players.insert(ids[1].clone(), departed);
    let result = super::handle(
        &state,
        &mut room,
        &ids[1],
        "chientruong",
        "vao",
        &json!({}),
        ready + 70_001,
    )
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(room.players[&ids[1]].save[SAVE]["active"], false);
    assert_eq!(room.players[&ids[1]].save[SAVE]["abandoned"], true);
    assert_eq!(room.players[&ids[1]].save["stones"], 10_000);
    assert_eq!(usage(&room.players[&ids[1]], "chientruong", AT), 1);
}

#[tokio::test]
async fn human_activity_all_roster_disconnects_cannot_claim_after_the_match_deadline() {
    let (state, mut room, ids) = fixture(2).await;
    let ready = battle(&state, &mut room, &ids, "chientruong");
    super::tick(&state, &mut room, ready);
    let deadline = room.players[&ids[0]].save[SAVE]["end"].as_i64().unwrap();
    let revision = room.players[&ids[0]].save[SAVE]["revision"]
        .as_u64()
        .unwrap();
    let departed: Vec<_> = ids
        .iter()
        .map(|id| room.players.remove(id).unwrap())
        .collect();
    // An empty room cannot publish a heartbeat or mark either absence.
    for (index, player) in departed.into_iter().enumerate() {
        let id = ids[index].clone();
        room.players.insert(id.clone(), player);
        let result = super::handle(
            &state,
            &mut room,
            &id,
            "chientruong",
            "vao",
            &json!({}),
            deadline + index as i64 + 1,
        )
        .unwrap();
        assert_eq!(result["ok"], true, "{result}");
        let p = &room.players[&id];
        assert_eq!(p.save[SAVE]["active"], false);
        assert_eq!(p.save[SAVE]["abandoned"], true);
        assert_eq!(p.save[SAVE]["rewarded"], true);
        assert!(p.save[SAVE]["winner"].is_null());
        assert!(p.save[SAVE]["revision"].as_u64().unwrap() > revision);
        assert!(p.save[SAVE]["roster"]
            .as_array()
            .unwrap()
            .iter()
            .all(|member| member["abandoned"] == true && member["lives"] == 0));
        assert_eq!(p.save["stones"], 10_000);
        assert_eq!(
            crate::systems::combat::bag_item_count(&p.save, "ruong_phi_hanh"),
            0
        );
        assert_eq!(usage(p, "chientruong", AT), 1);
        assert_eq!(
            state.accounts.get(&id).unwrap().save[SAVE]["abandoned"],
            true
        );
    }
}

#[tokio::test]
async fn human_activity_completed_elimination_keeps_its_reward_after_a_late_rejoin() {
    let (state, mut room, ids) = fixture(2).await;
    let ready = battle(&state, &mut room, &ids, "chientruong");
    let mut at = ready;
    for death in 0..3 {
        assert!(
            crate::systems::combat::damage_player_with_passives(
                &state, &mut room, &ids[0], &ids[1], 10_000.0, at, false,
            ) > 0.0
        );
        if death < 2 {
            super::tick(&state, &mut room, at + 5_000);
            at += 8_000;
        }
    }
    let eliminated = room.players.remove(&ids[1]).unwrap();
    assert_eq!(eliminated.save[SAVE]["done"], true);
    assert_eq!(eliminated.save[SAVE]["lives"], 0);
    assert_eq!(eliminated.save[SAVE]["rewarded"], false);
    let now = eliminated.save[SAVE]["end"].as_i64().unwrap() + ABSENT_MS + 1;
    room.players.clear();
    room.players.insert(ids[1].clone(), eliminated);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "vao",
            &json!({}),
            now,
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(room.players[&ids[1]].save[SAVE]["abandoned"], false);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "nhan",
            &json!({}),
            now + 1,
        )
        .unwrap()["ok"],
        true
    );
    let save = room.players[&ids[1]].save.clone();
    assert_eq!(save["stones"], 12_000);
    assert_eq!(save[SAVE]["rewarded"], true);
    assert_eq!(save[SAVE]["won"], false);
    assert_eq!(
        crate::systems::combat::bag_item_count(&save, "ruong_phi_hanh"),
        0
    );
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "nhan",
            &json!({}),
            now + 2,
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(room.players[&ids[1]].save, save);
}

#[tokio::test]
async fn human_activity_final_roster_survives_every_online_witness_requeue_and_rewards_once() {
    let (state, mut room, ids, mut offline, at) = completed_with_offline_eliminated().await;
    let old_id = offline.save[SAVE]["id"].clone();
    let back = offline.save[SAVE]["return"].clone();
    for (offset, index) in [0, 2].into_iter().enumerate() {
        assert_eq!(
            enter_queue(
                &state,
                &mut room,
                &ids[index],
                "chientruong",
                at + offset as i64
            )["ok"],
            true
        );
        assert_eq!(room.players[&ids[index]].save[SAVE]["phase"], "queue");
        assert_ne!(room.players[&ids[index]].save[SAVE]["id"], old_id);
    }
    let retained = state.accounts.get(&ids[1]).unwrap().save[SAVE].clone();
    assert_eq!(retained["done"], true);
    assert_eq!(retained["winner"], ids[0]);
    assert_eq!(retained["won"], false);
    assert_eq!(retained["rewarded"], false);
    assert_eq!(retained["active"], true);
    assert_eq!(retained["return"], back);
    assert_eq!(standings(&retained)[2]["id"], ids[1]);
    let now = retained["end"].as_i64().unwrap() + ABSENT_MS + 1;
    offline.map_id = "tan_vien".into();
    offline.khu = 1;
    room.players.insert(ids[1].clone(), offline);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "vao",
            &json!({}),
            now
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "nhan",
            &json!({}),
            now + 1
        )
        .unwrap()["ok"],
        true
    );
    let save = room.players[&ids[1]].save.clone();
    assert_eq!(save["stones"], 12_000);
    assert_eq!(save[SAVE]["winner"], ids[0]);
    assert_eq!(standings(&save[SAVE])[2]["id"], ids[1]);
    assert_eq!(
        crate::systems::combat::bag_item_count(&save, "ruong_phi_hanh"),
        0
    );
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "nhan",
            &json!({}),
            now + 2
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(room.players[&ids[1]].save, save);
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["rewarded"],
        true
    );
}

#[tokio::test]
async fn human_activity_final_roster_storage_failure_blocks_overwrite_without_partial_state() {
    let (state, mut room, ids, _, at) = completed_with_offline_eliminated().await;
    let before: Vec<_> = [0, 2]
        .into_iter()
        .map(|i| (ids[i].clone(), room.players[&ids[i]].save.clone()))
        .collect();
    let saved: Vec<_> = ids
        .iter()
        .map(|id| (id.clone(), state.accounts.get(id).unwrap().save.clone()))
        .collect();
    test_support::fail_writes(&state, true);
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", at)["ok"],
        false
    );
    for (id, save) in &before {
        assert_eq!(&room.players[id].save, save);
    }
    for (id, save) in &saved {
        assert_eq!(&state.accounts.get(id).unwrap().save, save);
    }
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["done"],
        false
    );
    test_support::fail_writes(&state, false);
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", at + 1)["ok"],
        true
    );
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "queue");
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["done"],
        true
    );
}

#[tokio::test]
async fn human_activity_final_roster_refuses_an_unlocked_online_recipient() {
    let (state, mut room, ids, _, at) = completed_with_offline_eliminated().await;
    let before = room.players[&ids[0]].save.clone();
    state
        .active_sessions
        .insert(ids[1].clone(), "reconnecting".into());
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", at)["ok"],
        false
    );
    state.active_sessions.remove(&ids[1]);
    state
        .online_users
        .insert(ids[1].clone(), ("tan_vien".into(), 2));
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", at + 1)["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["done"],
        false
    );
    state.online_users.remove(&ids[1]);
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", at + 2)["ok"],
        true
    );
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["done"],
        true
    );
}

#[tokio::test]
async fn human_activity_final_roster_survives_every_witness_starting_a_legacy_encounter() {
    let (state, mut room, ids, mut offline, at) = completed_with_offline_eliminated().await;
    let old_id = offline.save[SAVE]["id"].clone();
    for (offset, index) in [0, 2].into_iter().enumerate() {
        let result = super::super::handle(
            &state,
            &mut room,
            &ids[index],
            "huyetsac.vao",
            &json!({}),
            at + offset as i64,
        )
        .unwrap();
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(room.players[&ids[index]].save[SAVE]["kind"], "huyetsac");
        assert_ne!(room.players[&ids[index]].save[SAVE]["id"], old_id);
    }
    let retained = state.accounts.get(&ids[1]).unwrap().save[SAVE].clone();
    assert_eq!(retained["done"], true);
    assert_eq!(retained["winner"], ids[0]);
    assert_eq!(retained["rewarded"], false);
    assert_eq!(standings(&retained)[2]["id"], ids[1]);
    let now = retained["end"].as_i64().unwrap() + ABSENT_MS + 1;
    offline.map_id = "tan_vien".into();
    offline.khu = 1;
    room.players.insert(ids[1].clone(), offline);
    for (offset, action) in ["vao", "nhan"].into_iter().enumerate() {
        let result = super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            action,
            &json!({}),
            now + offset as i64,
        )
        .unwrap();
        assert_eq!(result["ok"], true, "{result}");
    }
    let save = room.players[&ids[1]].save.clone();
    assert_eq!(save["stones"], 12_000);
    assert_eq!(save[SAVE]["winner"], ids[0]);
    assert_eq!(standings(&save[SAVE])[2]["id"], ids[1]);
    assert_eq!(
        crate::systems::combat::bag_item_count(&save, "ruong_phi_hanh"),
        0
    );
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[1],
            "chientruong",
            "nhan",
            &json!({}),
            now + 2,
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(room.players[&ids[1]].save, save);
}

#[tokio::test]
async fn human_activity_final_roster_waits_for_deferred_full_saves_in_any_room() {
    let (state, mut room, ids, offline, at) = completed_with_offline_eliminated().await;
    let before = room.players[&ids[0]].save.clone();
    room.formation_disconnects
        .insert(ids[1].clone(), offline.clone());
    let result =
        super::super::handle(&state, &mut room, &ids[0], "huyetsac.vao", &json!({}), at).unwrap();
    assert_eq!(result["ok"], false, "{result}");
    assert_eq!(room.players[&ids[0]].save, before);
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["done"],
        false
    );
    assert_eq!(room.formation_disconnects[&ids[1]].save, offline.save);
    room.formation_disconnects.remove(&ids[1]);
    let other = state.get_or_create_room("tan_vien", 2);
    other
        .write()
        .await
        .formation_disconnects
        .insert(ids[1].clone(), offline);
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", at + 1)["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["done"],
        false
    );
    other.write().await.formation_disconnects.remove(&ids[1]);
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", at + 2)["ok"],
        true
    );
    assert_eq!(
        state.accounts.get(&ids[1]).unwrap().save[SAVE]["done"],
        true
    );
}

#[tokio::test]
async fn human_activity_explicit_legacy_training_stays_separate_from_human_rosters() {
    let (state, mut room, ids) = fixture(1).await;
    let mut roster = vec![room.players[&ids[0]].clone()];
    assert_eq!(
        super::super::start(&state, &mut room, &mut roster, "chientruong", AT)["ok"],
        true
    );
    let p = roster.remove(0);
    assert_eq!(p.save[SAVE]["training"], true);
    assert!(!managed(&p));
    assert!(!p.save[SAVE]["mobs"].as_array().unwrap().is_empty());
    room.players.insert(ids[0].clone(), p);
    assert!(super::handle(
        &state,
        &mut room,
        &ids[0],
        "chientruong",
        "roi",
        &json!({}),
        AT + 1
    )
    .is_none());
}

#[tokio::test]
async fn human_activity_transport_receipts_rollback_survive_restart_and_reject_stale_session_actions(
) {
    let (state, mut room, ids) = fixture(2).await;
    state
        .active_sessions
        .insert(ids[0].clone(), "human-transport-a".into());
    let before = room.players[&ids[0]].save.clone();
    assert_eq!(
        enter_queue(&state, &mut room, &ids[0], "chientruong", AT)["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
    let enter = json!({"rid":1});
    test_support::fail_writes(&state, true);
    assert_eq!(
        super::handle(&state, &mut room, &ids[0], "chientruong", "vao", &enter, AT).unwrap()["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
    test_support::fail_writes(&state, false);
    let accepted =
        super::handle(&state, &mut room, &ids[0], "chientruong", "vao", &enter, AT).unwrap();
    assert_eq!(accepted["ok"], true);
    let cancel = json!({"rid":2});
    let cancelled = super::handle(
        &state,
        &mut room,
        &ids[0],
        "chientruong",
        "huy",
        &cancel,
        AT + 1,
    )
    .unwrap();
    assert_eq!(cancelled["ok"], true);
    let saved = room.players[&ids[0]].save.clone();
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &ids[0],
            "chientruong",
            "vao",
            &enter,
            AT + 2
        )
        .unwrap(),
        accepted
    );
    assert_eq!(
        room.players[&ids[0]].save, saved,
        "replaying an old enter cannot reopen a cancelled queue"
    );

    let restarted = test_support::restart(&state);
    restarted
        .active_sessions
        .insert(ids[0].clone(), "human-transport-a".into());
    for id in &ids {
        room.players.get_mut(id).unwrap().save = restarted.accounts.get(id).unwrap().save.clone();
    }
    // Rehydration adds the persisted vitals envelope. Compare the replay to
    // that exact restored save, while checking the gameplay and receipt data
    // themselves survived unchanged.
    let restored = room.players[&ids[0]].save.clone();
    let mut restored_gameplay = restored.clone();
    restored_gameplay
        .as_object_mut()
        .unwrap()
        .remove("_serverRuntime");
    let mut saved_gameplay = saved.clone();
    saved_gameplay
        .as_object_mut()
        .unwrap()
        .remove("_serverRuntime");
    assert_eq!(restored_gameplay, saved_gameplay);
    assert_eq!(
        restored["flags"][RECEIPTS]["receipts"]["1"]["result"], accepted,
        "the original command acknowledgement is durable across restart"
    );
    assert_eq!(
        super::handle(
            &restarted,
            &mut room,
            &ids[0],
            "chientruong",
            "vao",
            &enter,
            AT + 3
        )
        .unwrap(),
        accepted
    );
    assert_eq!(room.players[&ids[0]].save, restored);
    assert_eq!(
        super::handle(
            &restarted,
            &mut room,
            &ids[0],
            "chientruong",
            "vao",
            &json!({"rid":3}),
            AT + 4
        )
        .unwrap()["ok"],
        true
    );
    let new_queue = room.players[&ids[0]].save.clone();
    assert_eq!(
        super::handle(
            &restarted,
            &mut room,
            &ids[0],
            "chientruong",
            "huy",
            &cancel,
            AT + 5
        )
        .unwrap(),
        cancelled
    );
    assert_eq!(
        room.players[&ids[0]].save, new_queue,
        "an old cancel cannot cancel a later queue"
    );
    assert_eq!(
        super::handle(
            &restarted,
            &mut room,
            &ids[0],
            "chientruong",
            "huy",
            &json!({"rid":3}),
            AT + 6
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(
        room.players[&ids[0]].save, new_queue,
        "a rid cannot identify a different action"
    );
    assert_eq!(
        enter_queue(&restarted, &mut room, &ids[1], "chientruong", AT + 7)["ok"],
        true
    );
    super::tick(&restarted, &mut room, AT + GATHER_MS + 10);
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "battle");
    let admitted = room.players[&ids[0]].save.clone();
    assert_eq!(
        super::handle(
            &restarted,
            &mut room,
            &ids[0],
            "chientruong",
            "vao",
            &enter,
            AT + GATHER_MS + 11
        )
        .unwrap(),
        accepted
    );
    assert_eq!(
        super::handle(
            &restarted,
            &mut room,
            &ids[0],
            "chientruong",
            "huy",
            &cancel,
            AT + GATHER_MS + 12
        )
        .unwrap(),
        cancelled
    );
    assert_eq!(room.players[&ids[0]].save, admitted);
    assert_eq!(usage(&room.players[&ids[0]], "chientruong", AT), 1);
}

#[tokio::test]
async fn human_activity_receipt_book_bounds_history_and_rejects_evicted_rids() {
    let (state, mut room, ids) = fixture(1).await;
    state
        .active_sessions
        .insert(ids[0].clone(), "human-transport-a".into());
    for rid in 1..=70 {
        let p = room.players.get_mut(&ids[0]).unwrap();
        let receipt = command_receipt(&state, p, "chientruong", "vao", &json!({"rid":rid}))
            .ok()
            .flatten()
            .unwrap();
        remember_command(p, receipt, &json!({"ok":true,"rid":rid}));
    }
    let p = &room.players[&ids[0]];
    assert_eq!(
        p.save["flags"][RECEIPTS]["receipts"]
            .as_object()
            .unwrap()
            .len(),
        64
    );
    assert_eq!(
        command_receipt(&state, p, "chientruong", "vao", &json!({"rid":1}))
            .err()
            .unwrap()["ok"],
        false
    );
    assert_eq!(
        command_receipt(&state, p, "chientruong", "vao", &json!({"rid":70}))
            .err()
            .unwrap(),
        json!({"ok":true,"rid":70})
    );
    state
        .active_sessions
        .insert(ids[0].clone(), "human-transport-b".into());
    assert!(
        command_receipt(&state, p, "chientruong", "vao", &json!({"rid":1}))
            .unwrap()
            .is_some()
    );
}
