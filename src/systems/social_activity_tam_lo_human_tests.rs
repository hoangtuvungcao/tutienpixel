use super::*;
use crate::state::test_support;
use std::sync::Arc;

const AT: i64 = 1_800_000_000_000;
async fn fixture(n: usize) -> (Arc<AppState>, MapRoom, Vec<String>) {
    let state = test_support::state();
    let mut room = state.get_or_create_room("tan_vien", 1).read().await.clone();
    let mut ids = vec![];
    for i in 0..n {
        let mut p = test_support::player(&state);
        p.id = format!("tamlo-human-{i}");
        p.user_id = p.id.clone();
        p.name = format!("Đạo hữu {i}");
        p.appearance["name"] = json!(p.name);
        p.map_id = "tan_vien".into();
        p.khu = 1;
        p.save["realm"] = json!("luyen_khi_7");
        p.save["stones"] = json!(10_000);
        p.save[SAVE] = Value::Null;
        p.hp_max = 1000.0;
        p.hp = 1000.0;
        p.atk = 10.0 + i as f64;
        p.invuln_until_ms = 0;
        p.last_combat_ms = 0;
        super::super::super::transactions::enroll(&state, &p);
        ids.push(p.id.clone());
        room.players.insert(p.id.clone(), p);
    }
    (state, room, ids)
}
fn command(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    args: Value,
    now: i64,
) -> Value {
    handle(state, room, id, "tamlo", action, &args, now).unwrap()
}
fn queue(state: &AppState, room: &mut MapRoom, ids: &[String]) {
    for id in ids {
        let r = command(state, room, id, "ghiDanh", json!({}), AT);
        assert_eq!(r["ok"], true, "{r}");
    }
    tick(state, room, AT + GATHER);
}
fn accept(state: &AppState, room: &mut MapRoom, ids: &[String]) {
    for id in ids {
        let r = command(state, room, id, "chapNhan", json!({}), AT + GATHER + 1);
        assert_eq!(r["ok"], true, "{r}");
    }
}
fn transport(state: &AppState, room: &mut MapRoom) {
    let s = room.players.values().find(|p| managed(p)).unwrap().save[SAVE].clone();
    room.map_id = "tam_lo".into();
    room.khu = s["khu"].as_u64().unwrap() as u32;
    room.enemies.clear();
    room.loot.clear();
    room.social_runtime.clear();
    let mut players: Vec<_> = room.players.values().cloned().collect();
    for p in &mut players {
        if !managed(p) {
            continue;
        }
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        let w = &p.save[SAVE]["pendingWarp"];
        p.x = w["tx"].as_f64().unwrap() * 32.0;
        p.y = w["ty"].as_f64().unwrap() * 32.0;
        super::super::super::ack_activity_warp(p);
    }
    state
        .transact_players_state(&mut players, |_| (json!({"ok":true}), true))
        .unwrap();
    for p in players {
        room.players.insert(p.id.clone(), p);
    }
}
fn begin(state: &AppState, room: &mut MapRoom, ids: &[String]) -> i64 {
    queue(state, room, ids);
    accept(state, room, ids);
    let now = AT + GATHER + 1 + SPLIT;
    tick(state, room, now);
    tick(state, room, now + LOADING);
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "prepare");
    transport(state, room);
    let ready = room.players[&ids[0]].save[SAVE]["readyAt"]
        .as_i64()
        .unwrap();
    tick(state, room, ready);
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "battle");
    ready
}

#[tokio::test]
async fn tam_lo_human_requires_ten_real_accounts_and_confirmation_without_early_debit() {
    let (state, mut room, ids) = fixture(10).await;
    for id in &ids[..9] {
        assert_eq!(
            command(&state, &mut room, id, "ghiDanh", json!({}), AT)["ok"],
            true
        );
    }
    tick(&state, &mut room, AT + GATHER);
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "queue");
    assert_eq!(usage(&room.players[&ids[0]], "tamlo", AT), 0);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[9],
            "ghiDanh",
            json!({}),
            AT + GATHER
        )["ok"],
        true
    );
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "confirm");
    assert_eq!(
        room.players[&ids[0]].save[SAVE]["roster"]
            .as_array()
            .unwrap()
            .len(),
        10
    );
    assert!(room.players.values().all(|p| usage(p, "tamlo", AT) == 0));
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[0],
            "tuChoi",
            json!({}),
            AT + GATHER + 1
        )["ok"],
        true
    );
    assert!(room
        .players
        .values()
        .all(|p| p.save[SAVE]["active"] == false && usage(p, "tamlo", AT) == 0));
}
#[tokio::test]
async fn tam_lo_human_balances_five_per_side_and_native_pvp_is_authoritative() {
    let (state, mut room, ids) = fixture(10).await;
    let ready = begin(&state, &mut room, &ids);
    let s = &room.players[&ids[0]].save[SAVE];
    for team in 0..2 {
        assert_eq!(
            s["roster"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| m["side"] == team)
                .count(),
            5
        );
    }
    assert!(room.players.values().all(|p| usage(p, "tamlo", AT) == 1));
    assert_eq!(
        s["mobs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["kind"] == "tl_tru" || m["kind"] == "tl_nha")
            .count(),
        24
    );
    let same = ids
        .iter()
        .find(|id| **id != ids[0] && side(s, id) == side(s, &ids[0]))
        .unwrap()
        .clone();
    let enemy = ids
        .iter()
        .find(|id| side(s, id) != side(s, &ids[0]))
        .unwrap()
        .clone();
    assert_eq!(pvp(&room, &ids[0], &same, ready + 1), Some(false));
    assert_eq!(pvp(&room, &ids[0], &enemy, ready + 1), Some(true));
    assert_eq!(
        allied(&room.players[&ids[0]], &room.players[&same]),
        Some(true)
    );
    assert_eq!(
        allied(&room.players[&ids[0]], &room.players[&enemy]),
        Some(false)
    );
    assert!(!actions_blocked(&room.players[&ids[0]], ready + 1));
}
#[tokio::test]
async fn tam_lo_human_confirmation_timeout_and_storage_failure_do_not_consume_quota() {
    let (state, mut room, ids) = fixture(10).await;
    queue(&state, &mut room, &ids);
    tick(&state, &mut room, AT + GATHER + CONFIRM);
    assert!(room
        .players
        .values()
        .all(|p| p.save[SAVE]["phase"] == "cancelled" && usage(p, "tamlo", AT) == 0));
    let before = room.players[&ids[0]].save.clone();
    test_support::fail_writes(&state, true);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[0],
            "ghiDanh",
            json!({}),
            AT + GATHER + CONFIRM + 1
        )["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
}
#[tokio::test]
async fn tam_lo_human_recall_and_unlimited_timed_respawn_preserve_team() {
    let (state, mut room, ids) = fixture(10).await;
    let ready = begin(&state, &mut room, &ids);
    let id = &ids[0];
    let team = side(&room.players[id].save[SAVE], id);
    assert_eq!(
        command(&state, &mut room, id, "hoiThanh", json!({}), ready + 8_001)["ok"],
        true
    );
    tick(&state, &mut room, ready + 14_001);
    assert_eq!(room.players[id].save[SAVE]["recall"], Value::Null);
    assert_eq!(
        room.players[id].save[SAVE]["pendingWarp"]["mapId"],
        "tam_lo"
    );
    for n in 0..4 {
        let at = ready + 20_000 + n * 40_000;
        let p = room.players.get_mut(id).unwrap();
        p.downed = true;
        p.hp = 0.0;
        p.downed_until_ms = at + 75_000;
        tick(&state, &mut room, at);
        let until = room.players[id].downed_until_ms;
        assert!(until >= at + 8_000 && until <= at + 36_000);
        tick(&state, &mut room, until);
        assert!(!room.players[id].downed);
        assert_eq!(side(&room.players[id].save[SAVE], id), team);
        assert_eq!(room.players[id].save[SAVE]["lives"], u32::MAX);
    }
}
#[tokio::test]
async fn tam_lo_human_surrender_requires_public_threshold_and_rewards_once() {
    let (state, mut room, ids) = fixture(10).await;
    let ready = begin(&state, &mut room, &ids);
    let id = &ids[0];
    assert_eq!(
        command(&state, &mut room, id, "dauHang", json!({}), ready + 1)["ok"],
        false
    );
    let s = room.players[id].save[SAVE].clone();
    let team = side(&s, id).unwrap();
    let voters: Vec<_> = ids
        .iter()
        .filter(|id| side(&s, id) == Some(team))
        .cloned()
        .collect();
    let at = ready + 600_000;
    for id in voters.iter().take(3) {
        assert_eq!(
            command(&state, &mut room, id, "dauHang", json!({"dong":true}), at)["ok"],
            true
        );
    }
    assert_ne!(room.players[id].save[SAVE]["done"], true);
    assert_eq!(
        command(
            &state,
            &mut room,
            &voters[3],
            "dauHang",
            json!({"dong":true}),
            at
        )["ok"],
        true
    );
    assert_eq!(room.players[id].save[SAVE]["winner"], 1 - team);
    tick(&state, &mut room, at + 1);
    for id in &ids {
        assert_eq!(
            room.players[id].save[SAVE]["rewarded"], true,
            "settled={} item={}",
            room.players[id].save[SAVE]["done"], state.game_data["ITEMS"]["diem_tam_lo"]
        );
        let won = side(&s, id) == Some(1 - team);
        assert_eq!(
            crate::systems::combat::bag_item_count(&room.players[id].save, "diem_tam_lo"),
            if won { 10 } else { 5 }
        );
        assert_eq!(room.players[id].save["flags"]["tamLoPvp"]["tran"], 1);
        assert_eq!(room.players[id].save["flags"]["tamLoLocal"], Value::Null);
    }
    let before = room.players[id].save.clone();
    tick(&state, &mut room, at + 2);
    assert_eq!(room.players[id].save, before);
}
#[tokio::test]
async fn tam_lo_human_spectators_join_actual_match_and_receive_no_daily_or_rewards() {
    let (state, mut room, ids) = fixture(11).await;
    let ready = begin(&state, &mut room, &ids[..10]);
    let spectator = &ids[10];
    let matchid = room.players[&ids[0]].save[SAVE]["id"].clone();
    let list = watch_list(&state, &room.players[spectator], ready);
    assert_eq!(list["xem"]["ds"][0]["toiDa"], 30);
    let r = command(
        &state,
        &mut room,
        spectator,
        "xemTran",
        json!({"id":matchid}),
        ready + 1,
    );
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(room.players[spectator].save[SAVE]["spectator"], true);
    assert_eq!(usage(&room.players[spectator], "tamlo", ready), 0);
    assert_eq!(pvp(&room, spectator, &ids[0], ready + 1), Some(false));
    assert_eq!(
        command(
            &state,
            &mut room,
            spectator,
            "thoiXem",
            json!({}),
            ready + 2
        )["ok"],
        true
    );
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[spectator].save, "diem_tam_lo"),
        0
    );
}

#[tokio::test]
async fn tam_lo_human_real_pvp_credits_kills_assists_buffs_and_rolls_back_rejected_damage() {
    let (state, mut room, ids) = fixture(10).await;
    let ready = begin(&state, &mut room, &ids);
    let s = room.players[&ids[0]].save[SAVE].clone();
    let killer = ids[0].clone();
    let helper = ids
        .iter()
        .find(|id| **id != killer && side(&s, id) == side(&s, &killer))
        .unwrap()
        .clone();
    let victim = ids
        .iter()
        .find(|id| side(&s, id) != side(&s, &killer))
        .unwrap()
        .clone();
    let mut s = s;
    let ki = index(&s, &killer).unwrap();
    s["roster"][ki]["buffs"]["xich"] = json!(ready + 90_000);
    sync(&mut room, &s);
    for p in room.players.values_mut() {
        p.x = 1792.0;
        p.y = 1792.0;
        p.invuln_until_ms = 0;
    }
    room.players.get_mut(&killer).unwrap().hp = 400.0;
    let dealt = crate::systems::combat::damage_player_with_passives(
        &state,
        &mut room,
        &helper,
        &victim,
        10.0,
        ready + 1,
        false,
    );
    assert!(dealt > 0.0);
    let hp = room.players[&killer].hp;
    let dealt = crate::systems::combat::damage_player_with_passives(
        &state,
        &mut room,
        &killer,
        &victim,
        10_000.0,
        ready + 2,
        false,
    );
    assert!(dealt > 0.0);
    assert!(room.players[&victim].downed);
    assert!(room.players[&killer].hp > hp);
    let s = room.players[&killer].save[SAVE].clone();
    assert_eq!(member(&s, &killer).unwrap()["kills"], 1);
    assert_eq!(member(&s, &helper).unwrap()["assists"], 1);
    assert_eq!(member(&s, &victim).unwrap()["deaths"], 1);
    assert_eq!(member(&s, &victim).unwrap()["alive"], false);
    assert_eq!(member(&s, &killer).unwrap()["buffs"]["satKhi"], 1);
    let before = room.players[&killer].save.clone();
    assert_eq!(
        crate::systems::combat::damage_player_with_passives(
            &state,
            &mut room,
            &killer,
            &victim,
            10_000.0,
            ready + 3,
            false
        ),
        0.0
    );
    assert_eq!(room.players[&killer].save, before);
    let other = ids
        .iter()
        .find(|id| **id != victim && side(&s, id) != side(&s, &killer))
        .unwrap()
        .clone();
    let before = room.players[&other].clone();
    test_support::fail_writes(&state, true);
    assert_eq!(
        crate::systems::combat::damage_player_with_passives(
            &state,
            &mut room,
            &killer,
            &other,
            100.0,
            ready + 4,
            false
        ),
        0.0
    );
    assert_eq!(room.players[&other].hp, before.hp);
    assert_eq!(room.players[&other].save, before.save);
}

#[tokio::test]
async fn tam_lo_human_command_receipts_survive_restart_and_reject_conflicting_replay() {
    let (state, mut room, ids) = fixture(1).await;
    let id = &ids[0];
    state
        .active_sessions
        .insert(id.clone(), "human-receipt-session".into());
    let r = command(&state, &mut room, id, "ghiDanh", json!({"rid":1}), AT);
    assert_eq!(r["ok"], true, "{r}");
    let before = room.players[id].save.clone();
    assert_eq!(
        command(&state, &mut room, id, "ghiDanh", json!({"rid":1}), AT + 1),
        r
    );
    assert_eq!(room.players[id].save, before);
    assert_eq!(
        command(&state, &mut room, id, "huy", json!({"rid":1}), AT + 1)["ok"],
        false
    );
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get(id).unwrap().save["flags"]["activity_receipts"],
        before["flags"]["activity_receipts"]
    );
    assert_eq!(usage(&room.players[id], "tamlo", AT), 0);
}

#[tokio::test]
async fn tam_lo_human_finished_spectator_waits_eight_seconds_and_explicit_leave_is_immediate(){
    let(state,mut room,ids)=fixture(11).await;let ready=begin(&state,&mut room,&ids[..10]);let viewer=&ids[10];
    let matchid=room.players[&ids[0]].save[SAVE]["id"].clone();
    assert_eq!(command(&state,&mut room,viewer,"xemTran",json!({"id":matchid}),ready+1)["ok"],true);
    {let p=room.players.get_mut(viewer).unwrap();p.map_id="tam_lo".into();p.khu=room.khu;super::super::super::ack_activity_warp(p);}
    let end=ready+1000;let mut s=room.players[&ids[0]].save[SAVE].clone();finish(&mut s,Some(0),"test",end);s["revision"]=json!(s["revision"].as_u64().unwrap()+1);sync(&mut room,&s);
    tick(&state,&mut room,end);
    assert_eq!(room.players[viewer].save[SAVE]["rewarded"],true);assert_eq!(room.players[viewer].save[SAVE]["active"],true);assert!(room.players[viewer].save[SAVE]["pendingWarp"].is_null());
    tick(&state,&mut room,end+7999);assert!(room.players[viewer].save[SAVE]["pendingWarp"].is_null());
    tick(&state,&mut room,end+8000);assert_eq!(room.players[viewer].save[SAVE]["active"],false);assert!(room.players[viewer].save[SAVE]["pendingWarp"].is_object());assert_eq!(usage(&room.players[viewer],"tamlo",end),0);
}

#[tokio::test]
async fn tam_lo_human_point_cap_is_atomic_and_offline_recovery_preserves_final_rewards(){
    let(state,mut room,ids)=fixture(10).await;let ready=begin(&state,&mut room,&ids);let id=&ids[0];
    {let p=room.players.get_mut(id).unwrap();crate::systems::combat::add_bag_item(&mut p.save,"diem_tam_lo",9999);state.transact_player_state(p,|_|(json!({"ok":true}),true)).unwrap();}
    let mut s=room.players[id].save[SAVE].clone();finish(&mut s,side(&room.players[id].save[SAVE],id),"test",ready+1);s["revision"]=json!(s["revision"].as_u64().unwrap()+1);sync(&mut room,&s);
    let stones=room.players[id].save["stones"].clone();
    let out=command(&state,&mut room,id,"nhan",json!({}),ready+2);assert_eq!(out["ok"],false);assert_eq!(room.players[id].save["stones"],stones);assert_eq!(room.players[id].save[SAVE]["rewarded"],false);assert!(room.players[id].save["flags"]["tamLoPvp"].is_null());
    crate::systems::combat::remove_bag_item(&mut room.players.get_mut(id).unwrap().save,"diem_tam_lo",10);
    let out=command(&state,&mut room,id,"nhan",json!({}),ready+3);assert_eq!(out["ok"],true,"{out}");assert_eq!(crate::systems::combat::bag_item_count(&room.players[id].save,"diem_tam_lo"),9999);
    let mut restored=room.players[&ids[1]].save.clone();recover_save(&state,&mut restored,&ids[1],ready+4);assert_eq!(restored[SAVE]["done"],true);assert_eq!(restored[SAVE]["phase"],"done");assert_eq!(restored[SAVE]["return"],room.players[&ids[1]].save[SAVE]["return"]);
}
