use super::*;
use crate::state::{test_support, SectRecord};
use std::sync::Arc;

const AT: i64 = 1_800_000_000_000;

async fn fixture(per_guild: usize) -> (Arc<AppState>, MapRoom, Vec<Vec<String>>) {
    let state = test_support::state();
    let mut room = state.get_or_create_room("tan_vien", 1).read().await.clone();
    let mut sides = vec![];
    for side in 0..2 {
        let guild = format!("tmc-real-guild-{side}");
        let mut ids = vec![];
        let mut members = vec![];
        for i in 0..per_guild {
            let mut p = test_support::player(&state);
            p.id = format!("tmc-real-{side}-{i}");
            p.user_id = p.id.clone();
            p.name = format!("Tông {side} · {i}");
            p.map_id = "tan_vien".into();
            p.khu = 1;
            p.sect_id = Some(guild.clone());
            p.save["realm"] = json!("luyen_khi_13");
            p.save["exp"] = json!(i * 100);
            p.save["stones"] = json!(10_000);
            p.save[SAVE] = Value::Null;
            p.hp = 100.0;
            p.hp_max = 100.0;
            p.bp = 0.0;
            p.bp_max = 0.0;
            p.invuln_until_ms = 0;
            members.push(json!({"id":p.id,"ten":p.name,"chuc":if i==0{"tong_chu"}else if i<3{"truong_lao"}else{"truyen_nhan"},"vaoLuc":AT-MEMBER_AGE}));
            super::super::super::transactions::enroll(&state, &p);
            ids.push(p.id.clone());
            room.players.insert(p.id.clone(), p);
        }
        state.sects.insert(
            guild.clone(),
            SectRecord {
                id: guild,
                ten: format!("Tông {side}"),
                phe: "chinh".into(),
                chu_id: ids[0].clone(),
                chu_ten: "Tông Chủ".into(),
                cap: 1,
                quy: 0,
                thong_bao: String::new(),
                co: json!({}),
                thanh_vien: members,
                don_xin: vec![],
            },
        );
        sides.push(ids);
    }
    (state, room, sides)
}

fn enter(state: &AppState, room: &mut MapRoom, id: &str, now: i64) -> Value {
    super::handle(state, room, id, "tmc", "ghiDanh", &json!({}), now).unwrap()
}

fn transport_to_arena(state: &AppState, room: &mut MapRoom) {
    let s = room.players.values().next().unwrap().save[SAVE].clone();
    room.map_id = "san_dau_vip".into();
    room.khu = s["khu"].as_u64().unwrap() as u32;
    room.enemies.clear();
    room.loot.clear();
    room.social_runtime.clear();
    let mut players: Vec<_> = room.players.values().cloned().collect();
    for p in &mut players {
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        let w = p.save[SAVE]["pendingWarp"].clone();
        p.x = w["tx"].as_f64().unwrap_or(10.0) * 32.0 + 16.0;
        p.y = w["ty"].as_f64().unwrap_or(10.0) * 32.0 + 16.0;
        super::super::super::ack_activity_warp(p);
    }
    state
        .transact_players_state(&mut players, |_| (json!({"ok":true}), true))
        .unwrap();
    for p in players {
        room.players.insert(p.id.clone(), p);
    }
}

fn battle(state: &AppState, room: &mut MapRoom, sides: &[Vec<String>]) -> i64 {
    assert_eq!(enter(state, room, &sides[0][0], AT)["ok"], true);
    assert_eq!(enter(state, room, &sides[1][0], AT + 1)["ok"], true);
    super::tick(state, room, AT + GATHER + 1);
    assert_eq!(room.players[&sides[0][0]].save[SAVE]["phase"], "entry");
    transport_to_arena(state, room);
    super::tick(state, room, AT + GATHER + 2);
    let ready = room.players[&sides[0][0]].save[SAVE]["readyAt"]
        .as_i64()
        .unwrap();
    assert_eq!(room.players[&sides[0][0]].save[SAVE]["phase"], "countdown");
    super::tick(state, room, ready);
    assert_eq!(room.players[&sides[0][0]].save[SAVE]["phase"], "battle");
    ready
}

fn kill(state: &AppState, room: &mut MapRoom, a: &str, b: &str, now: i64) -> f64 {
    crate::systems::combat::damage_player_with_passives(state, room, a, b, 10_000.0, now, false)
}

fn next_round(state: &AppState, room: &mut MapRoom, id: &str) -> i64 {
    let next = room.players[id].save[SAVE]["nextAt"].as_i64().unwrap();
    super::tick(state, room, next);
    // The real transport acknowledges the same-instance round spawn as well.
    transport_to_arena(state, room);
    super::tick(state, room, next + 1);
    let ready = room.players[id].save[SAVE]["readyAt"].as_i64().unwrap();
    super::tick(state, room, ready);
    ready
}

#[tokio::test]
async fn human_tmc_requires_two_real_aged_guild_rosters_and_privileged_queue_is_free() {
    let (state, mut room, sides) = fixture(3).await;
    assert_eq!(
        enter(&state, &mut room, &sides[0][2], AT)["ok"],
        false,
        "online leader prevents elder enrollment"
    );
    assert_eq!(enter(&state, &mut room, &sides[0][0], AT)["ok"], true);
    super::tick(&state, &mut room, AT + GATHER + 1);
    for id in &sides[0] {
        assert_eq!(room.players[id].save[SAVE]["phase"], "queue");
        assert_eq!(usage(&room.players[id], "tmc", AT), 0);
    }
    state.sects.get_mut("tmc-real-guild-1").unwrap().thanh_vien[2]["vaoLuc"] = json!(AT);
    assert_eq!(
        enter(&state, &mut room, &sides[1][0], AT + GATHER + 2)["ok"],
        false,
        "a fresh member cannot stand in for the third actual fighter"
    );
    state.sects.get_mut("tmc-real-guild-1").unwrap().thanh_vien[2]["vaoLuc"] =
        json!(AT - MEMBER_AGE);
    room.players.get_mut(&sides[1][2]).unwrap().user_id = sides[1][1].clone();
    assert_eq!(
        enter(&state, &mut room, &sides[1][0], AT + GATHER + 3)["ok"],
        false,
        "copies cannot count as another human"
    );
    let cancelled = super::handle(
        &state,
        &mut room,
        &sides[0][0],
        "tmc",
        "huy",
        &json!({}),
        AT + GATHER + 4,
    )
    .unwrap();
    assert_eq!(cancelled["ok"], true);
    assert!(sides[0]
        .iter()
        .all(|id| room.players[id].save[SAVE]["active"] == false));
    assert!(sides[0]
        .iter()
        .all(|id| usage(&room.players[id], "tmc", AT) == 0));
}

#[tokio::test]
async fn human_tmc_queue_member_can_only_withdraw_self_and_new_day_clears_native_admission() {
    let (state, mut room, sides) = fixture(4).await;
    enter(&state, &mut room, &sides[0][0], AT);
    let denied = super::handle(
        &state,
        &mut room,
        &sides[0][3],
        "tmc",
        "huy",
        &json!({}),
        AT + 1,
    )
    .unwrap();
    assert_eq!(denied["ok"], false);
    assert!(sides[0]
        .iter()
        .all(|id| room.players[id].save[SAVE]["active"] == true));
    let leave = super::handle(
        &state,
        &mut room,
        &sides[0][3],
        "tmc",
        "roi",
        &json!({}),
        AT + 2,
    )
    .unwrap();
    assert_eq!(leave["ok"], true);
    assert_eq!(room.players[&sides[0][3]].save[SAVE]["phase"], "cancelled");
    assert!(sides[0][..3]
        .iter()
        .all(|id| room.players[id].save[SAVE]["active"] == true));
    super::tick(&state, &mut room, AT + QUEUE);
    assert!(sides[0]
        .iter()
        .all(|id| room.players[id].save[SAVE]["active"] == false));
    assert!(sides[0]
        .iter()
        .all(|id| usage(&room.players[id], "tmc", AT + QUEUE) == 0));
    for id in &sides[0] {
        let p = room.players.get_mut(id).unwrap();
        p.save[SAVE]["phase"] = json!("done");
        p.save[SAVE]["active"] = json!(false);
        p.save[SAVE]["done"] = json!(true);
        p.save[SAVE]["rewarded"] = json!(true);
        p.save["flags"]["activity_daily"]["tmc"] = json!({"day":day(AT),"n":1});
    }
    let p = &room.players[&sides[0][0]];
    assert_eq!(
        native_status(&state, &room, p, AT)["lich"]["giaiDoan"],
        "XONG"
    );
    let next = native_status(&state, &room, p, AT + 86_400_000);
    assert_eq!(next["lich"]["giaiDoan"], "DANG_KY");
    assert_eq!(next["toi"]["daGhiDanh"], false);
    assert_eq!(next["toi"]["daDung"], 0);
    assert_eq!(next["duocGhiDanh"], true);
}

#[tokio::test]
async fn human_tmc_admission_and_phase_rosters_are_atomic_and_use_public_role_selection() {
    let (state, mut room, sides) = fixture(4).await;
    enter(&state, &mut room, &sides[0][0], AT);
    enter(&state, &mut room, &sides[1][0], AT + 1);
    let before: Vec<_> = room
        .players
        .values()
        .map(|p| (p.id.clone(), p.save.clone()))
        .collect();
    test_support::fail_writes(&state, true);
    super::tick(&state, &mut room, AT + GATHER + 1);
    for (id, save) in before {
        assert_eq!(room.players[&id].save, save);
    }
    test_support::fail_writes(&state, false);
    super::tick(&state, &mut room, AT + GATHER + 1);
    let s = &room.players[&sides[0][0]].save[SAVE];
    assert_eq!(s["roster"].as_array().unwrap().len(), 8);
    assert_eq!(
        s["lineups"][0][0],
        json!([sides[0][0]]),
        "the leader takes 1v1 even when weaker"
    );
    assert_eq!(
        s["lineups"][0][1],
        json!([sides[0][2], sides[0][1]]),
        "elders precede a stronger ordinary member"
    );
    assert_eq!(
        s["lineups"][0][2],
        json!([sides[0][3], sides[0][2], sides[0][1], sides[0][0]])
    );
    assert_eq!(s["mobs"], json!([]));
    for p in room.players.values() {
        assert_eq!(usage(p, "tmc", AT), 1);
        assert_eq!(p.save[SAVE]["training"], false);
    }
}

#[tokio::test]
async fn human_tmc_native_pvp_reserve_support_and_countdown_follow_actual_selected_sides() {
    let (state, mut room, sides) = fixture(3).await;
    let ready = battle(&state, &mut room, &sides);
    for p in room.players.values_mut() {
        p.party_id = Some("carried-party".into());
        p.co_chien = "lam".into();
    }
    assert_eq!(
        activity_pvp(&room, &sides[0][0], &sides[1][0], ready - 1),
        Some(false)
    );
    assert!(crate::systems::combat::can_pvp(
        &state,
        &room,
        &sides[0][0],
        &sides[1][0],
        ready
    ));
    assert!(!crate::systems::combat::can_pvp(
        &state,
        &room,
        &sides[0][1],
        &sides[1][0],
        ready
    ));
    assert!(
        !crate::systems::combat::allied(&room.players[&sides[0][1]], &room.players[&sides[0][0]]),
        "a reserve cannot heal the active captain"
    );
    assert!(!crate::systems::combat::allied(
        &room.players[&sides[0][0]],
        &room.players[&sides[1][0]]
    ));
    let native = tran(&room.players[&sides[0][0]].save[SAVE], ready);
    assert_eq!(native["trangThai"], "DANG_DAU");
    assert_eq!(native["a"]["ds"][0]["id"], sides[0][0]);
    assert_eq!(native["a"]["ds"].as_array().unwrap().len(), 1);
    assert_eq!(native["b"]["ds"].as_array().unwrap().len(), 1);
    assert!(kill(&state, &mut room, &sides[0][0], &sides[1][0], ready) > 0.0);
    let second = next_round(&state, &mut room, &sides[0][0]);
    assert!(crate::systems::combat::allied(
        &room.players[&sides[0][1]],
        &room.players[&sides[0][2]]
    ));
    assert!(!crate::systems::combat::can_pvp(
        &state,
        &room,
        &sides[0][0],
        &sides[1][1],
        second
    ));
    assert!(crate::systems::combat::can_pvp(
        &state,
        &room,
        &sides[0][1],
        &sides[1][1],
        second
    ));
}

#[tokio::test]
async fn human_tmc_fatal_hp_real_kill_round_and_ranking_roll_back_and_cannot_replay() {
    let (state, mut room, sides) = fixture(3).await;
    let ready = battle(&state, &mut room, &sides);
    let a = &sides[0][0];
    let b = &sides[1][0];
    let before_a = room.players[a].save.clone();
    test_support::fail_writes(&state, true);
    assert_eq!(kill(&state, &mut room, a, b, ready), 0.0);
    assert_eq!(room.players[b].hp, 100.0);
    assert!(!room.players[b].downed);
    assert_eq!(room.players[a].save, before_a);
    test_support::fail_writes(&state, false);
    assert!(kill(&state, &mut room, a, b, ready) > 0.0);
    assert!(room.players[b].downed);
    assert_eq!(room.players[a].save[SAVE]["kills"], 1);
    assert_eq!(room.players[a].save[SAVE]["phase"], "rest");
    assert_eq!(room.players[a].save[SAVE]["results"], json!(["a"]));
    assert_eq!(kill(&state, &mut room, a, b, ready + 1), 0.0);
    assert_eq!(room.players[a].save[SAVE]["kills"], 1);
    let ledger = &room.players[a].save["flags"]["svRankings"]["tmc"]["current"];
    assert_eq!(
        ledger["score"], 1.0,
        "the actual TMC metric receives the native human kill"
    );
    assert_eq!(ledger["sources"].as_object().unwrap().len(), 1);
}

#[tokio::test]
async fn human_tmc_timeout_sums_normalized_hp_and_rounds_reset_without_extra_entry() {
    let (state, mut room, sides) = fixture(3).await;
    let first = battle(&state, &mut room, &sides);
    assert!(kill(&state, &mut room, &sides[0][0], &sides[1][0], first) > 0.0);
    let second = next_round(&state, &mut room, &sides[0][0]);
    // 60/100+60/100 beats 500/1000+50/100. Absolute HP would choose the other side.
    for id in [&sides[0][1], &sides[0][2]] {
        let p = room.players.get_mut(id).unwrap();
        p.hp = 60.0;
        p.hp_max = 100.0;
    }
    {
        let p = room.players.get_mut(&sides[1][1]).unwrap();
        p.hp = 500.0;
        p.hp_max = 1000.0;
    }
    room.players.get_mut(&sides[1][2]).unwrap().hp = 50.0;
    super::tick(&state, &mut room, second + ROUND);
    assert_eq!(
        room.players[&sides[0][0]].save[SAVE]["results"],
        json!(["a", "a"])
    );
    let third = next_round(&state, &mut room, &sides[0][0]);
    assert_eq!(room.players[&sides[1][0]].hp, 100.0);
    assert!(!room.players[&sides[1][0]].downed);
    assert!(sides
        .iter()
        .flatten()
        .all(|id| usage(&room.players[id], "tmc", third) == 1));
    assert_eq!(
        tran(&room.players[&sides[0][0]].save[SAVE], third)["a"]["ds"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

#[tokio::test]
async fn human_tmc_final_player_and_guild_rewards_commit_once_with_result_and_survive_restart() {
    let (state, mut room, sides) = fixture(3).await;
    let first = battle(&state, &mut room, &sides);
    kill(&state, &mut room, &sides[0][0], &sides[1][0], first);
    let second = next_round(&state, &mut room, &sides[0][0]);
    for target in [&sides[1][1], &sides[1][2]] {
        assert!(kill(&state, &mut room, &sides[0][1], target, second) > 0.0);
    }
    let third = next_round(&state, &mut room, &sides[0][0]);
    for target in [&sides[1][0], &sides[1][1]] {
        assert!(kill(&state, &mut room, &sides[0][0], target, third) > 0.0);
    }
    test_support::fail_writes(&state, true);
    assert_eq!(
        kill(&state, &mut room, &sides[0][0], &sides[1][2], third),
        0.0
    );
    assert_eq!(state.sects.get("tmc-real-guild-0").unwrap().quy, 0);
    assert_eq!(room.players[&sides[0][0]].save[SAVE]["done"], false);
    test_support::fail_writes(&state, false);
    assert!(kill(&state, &mut room, &sides[0][0], &sides[1][2], third) > 0.0);
    assert_eq!(state.sects.get("tmc-real-guild-0").unwrap().quy, 10_000);
    assert_eq!(state.sects.get("tmc-real-guild-1").unwrap().quy, 0);
    super::tick(&state, &mut room, third + 1);
    for id in &sides[0] {
        assert_eq!(
            crate::systems::combat::bag_item_count(&room.players[id].save, "chien_huan"),
            10
        );
    }
    for id in &sides[1] {
        assert_eq!(
            crate::systems::combat::bag_item_count(&room.players[id].save, "chien_huan"),
            3
        );
    }
    let after = room.players[&sides[0][0]].save.clone();
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &sides[0][0],
            "tmc",
            "nhanThuong",
            &json!({}),
            third + 2
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(room.players[&sides[0][0]].save, after);
    super::tick(&state, &mut room, third + 3);
    assert_eq!(state.sects.get("tmc-real-guild-0").unwrap().quy, 10_000);
    let restarted = test_support::restart(&state);
    assert_eq!(restarted.sects.get("tmc-real-guild-0").unwrap().quy, 10_000);
    assert_eq!(
        restarted.sects.get("tmc-real-guild-0").unwrap().co["tmc"]["diem"],
        5
    );
    assert_eq!(
        restarted.accounts.get(&sides[0][0]).unwrap().save[SAVE]["rewarded"],
        true
    );
}

#[tokio::test]
async fn human_tmc_rejoin_retains_phase_death_and_absent_guild_cannot_farm_rewards() {
    let (state, mut room, sides) = fixture(3).await;
    let ready = battle(&state, &mut room, &sides);
    kill(&state, &mut room, &sides[0][0], &sides[1][0], ready);
    let offline = room.players.remove(&sides[1][0]).unwrap();
    super::tick(&state, &mut room, ready + 1);
    room.players.insert(offline.id.clone(), offline);
    let reply = super::handle(
        &state,
        &mut room,
        &sides[1][0],
        "tmc",
        "vao",
        &json!({}),
        ready + 2,
    )
    .unwrap();
    assert_eq!(reply["ok"], true);
    assert_eq!(usage(&room.players[&sides[1][0]], "tmc", ready + 2), 1);
    assert!(
        room.players[&sides[1][0]].downed,
        "rejoin does not refill a dead captain"
    );
    for id in &sides[1] {
        room.players.remove(id);
    }
    super::tick(&state, &mut room, ready + ABSENT + 1_001);
    assert_eq!(room.players[&sides[0][0]].save[SAVE]["phase"], "done");
    assert_eq!(room.players[&sides[0][0]].save[SAVE]["won"], true);
    let mut returning = test_support::player(&state);
    returning.id = sides[1][0].clone();
    returning.user_id = returning.id.clone();
    returning.sect_id = Some("tmc-real-guild-1".into());
    returning.save = state.accounts.get(&returning.id).unwrap().save.clone();
    returning.map_id = room.map_id.clone();
    returning.khu = room.khu;
    room.players.insert(returning.id.clone(), returning);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            &sides[1][0],
            "tmc",
            "vao",
            &json!({}),
            ready + ABSENT + 1_002
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&sides[1][0]].save, "chien_huan"),
        0
    );
}

#[tokio::test]
async fn human_tmc_transport_receipt_replays_original_ack_without_cancelling_a_later_queue() {
    let (state, mut room, sides) = fixture(3).await;
    let id = &sides[0][0];
    state
        .active_sessions
        .insert(id.clone(), "tmc-transport".into());
    let enter = super::handle(
        &state,
        &mut room,
        id,
        "tmc",
        "ghiDanh",
        &json!({"rid":1}),
        AT,
    )
    .unwrap();
    assert_eq!(enter["ok"], true);
    let cancel = super::handle(
        &state,
        &mut room,
        id,
        "tmc",
        "huy",
        &json!({"rid":2}),
        AT + 1,
    )
    .unwrap();
    assert_eq!(cancel["ok"], true);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            id,
            "tmc",
            "ghiDanh",
            &json!({"rid":3}),
            AT + 2
        )
        .unwrap()["ok"],
        true
    );
    let save = room.players[id].save.clone();
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            id,
            "tmc",
            "huy",
            &json!({"rid":2}),
            AT + 3
        )
        .unwrap(),
        cancel
    );
    assert_eq!(room.players[id].save, save);
    assert_eq!(
        super::handle(
            &state,
            &mut room,
            id,
            "tmc",
            "ghiDanh",
            &json!({"rid":1}),
            AT + 4
        )
        .unwrap(),
        enter
    );
    assert_eq!(room.players[id].save, save);
}
