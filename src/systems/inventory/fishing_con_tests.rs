use super::*;
use crate::state::test_support;
use std::sync::Arc;
use tokio::sync::mpsc;

const START: i64 = 19_800_000; // 12:30 on the first UTC+7 epoch day.

fn lake_player(state: &Arc<AppState>) -> OnlinePlayer {
    let mut p = test_support::player(state);
    p.map_id = LAKE.into();
    p.khu = 1;
    p.x = 18.5 * 32.;
    p.y = 14.5 * 32.;
    p.save["realm"] = json!("luyen_khi_7");
    p.save["bag"] = json!({});
    p.save["flags"] = json!({"unrelated":true});
    p.bp = 0.;
    p
}

fn join(state: &Arc<AppState>, p: &mut OnlinePlayer, now: i64) {
    assert_eq!(
        handle(state, p, "vc.con", &json!({}), now).unwrap()["ok"],
        true
    );
}

async fn fixture() -> (Arc<AppState>, MapRoom, mpsc::UnboundedReceiver<String>) {
    let state = test_support::state();
    let mut p = lake_player(&state);
    let (tx, rx) = mpsc::unbounded_channel();
    p.tx = tx;
    let mut account = state.create_or_get_guest("con-fixture", &Default::default());
    state.accounts.remove(&account.user_id);
    account.user_id = p.user_id.clone();
    account.save = p.persisted_save();
    account.map_id = p.map_id.clone();
    account.khu = p.khu;
    account.x = p.x;
    account.y = p.y;
    state.accounts.insert(account.user_id.clone(), account);
    state.try_save_accounts().unwrap();
    let room_ref = state.get_or_create_room(LAKE, 1);
    let mut room = room_ref.read().await.clone();
    room.players.insert(p.id.clone(), p);
    (state, room, rx)
}

fn command(
    state: &AppState,
    room: &mut MapRoom,
    cmd: &str,
    args: Value,
    now: i64,
) -> (Value, bool) {
    let mut draft = CombatDraft::new(room);
    let reply = handle(
        state,
        draft.room.players.get_mut("test-player").unwrap(),
        cmd,
        &args,
        now,
    )
    .unwrap();
    let saved = draft.publish(state, room, "test.vc.con");
    (reply, saved)
}

fn drain(rx: &mut mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut packets = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        packets.push(serde_json::from_str(&packet).unwrap());
    }
    packets
}

fn round_for(state: &AppState, p: &OnlinePlayer, contribution: f64) -> Value {
    let mut round = new_round(state, START).unwrap();
    let mut s = p.save["svVcCon"].clone();
    s["work"] = json!(contribution);
    round["members"][p.user_id.as_str()] = json!({"name":p.name,"state":s,"present":true});
    round["work"] = json!(contribution);
    round
}

fn store(state: &AppState, round: &Value) {
    let mut b = json!({"version":1,"rounds":{}});
    b["rounds"][round_id(START)] = round.clone();
    state.save_runtime_document(DOCUMENT, &b).unwrap();
}

#[test]
fn fishing_con_public_schedule_and_warning_boundaries_use_vietnam_time() {
    assert_eq!(starts(0), [START, 45_000_000]);
    assert_eq!(day(-OFFSET), -OFFSET);
    assert_eq!(day(-OFFSET - 1), -OFFSET - DAY);
    assert_eq!(current(START - WARNING - 1), None);
    assert_eq!(current(START - WARNING), Some(START));
    assert_eq!(current(START + DURATION - 1), Some(START));
    assert_eq!(current(START + DURATION), None);
    let state = test_support::state();
    let p = lake_player(&state);
    assert_eq!(status(&state, &p, START - 1).unwrap()["pha"], "bao");
    assert_eq!(status(&state, &p, START).unwrap()["pha"], "con");
    assert_eq!(status(&state, &p, START + DURATION).unwrap()["pha"], "cau");
}

#[test]
fn fishing_con_hidden_policy_is_bounded_and_frozen_per_round() {
    let mut state = test_support::state();
    Arc::get_mut(&mut state).unwrap().game_data["LocalRules"]["vanCanCon"] = json!({
        "attackMs":5000,"attackDamageFraction":99,"attackTargets":99,
        "tierWorkMs":[9000,1000,5000],"requiredWorkMs":1});
    let round = new_round(&state, START).unwrap();
    let rules = Rules::of(&round, &state);
    assert_eq!(round["attackAt"], START + 5000);
    assert_eq!(rules.attack_damage_fraction, 0.5);
    assert_eq!(rules.attack_targets, 12);
    assert_eq!(rules.required_work_ms, 30_000.);
    assert_eq!(rules.tier_work_ms, [1000., 5000., 9000.]);
    Arc::get_mut(&mut state).unwrap().game_data["LocalRules"]["vanCanCon"]["attackMs"] =
        json!(90_000);
    assert_eq!(Rules::of(&round, &state).attack_ms, 5000);
}

#[test]
fn fishing_con_admission_and_forged_client_outcomes_cannot_grant_items() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    for (khu, realm, fly) in [
        (2, "luyen_khi_7", 0),
        (1, "luyen_khi_6", 0),
        (1, "luyen_khi_7", 1),
    ] {
        p.khu = khu;
        p.save["realm"] = json!(realm);
        p.fly = fly;
        let before = p.save.clone();
        assert_eq!(
            handle(&state, &mut p, "vc.con", &json!({}), START).unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
    p.khu = 1;
    p.fly = 0;
    p.save["realm"] = json!("luyen_khi_7");
    assert_eq!(
        handle(
            &state,
            &mut p,
            "vc.con",
            &json!({"work":999999,"kq":"len","qua":["vc_vay_con_bang"]}),
            START
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(work(&p.save["svVcCon"]), 0.);
    assert_eq!(bag_item_count(&p.save, "vc_vay_con_bang"), 0);
    let before = p.save.clone();
    assert_eq!(
        handle(&state, &mut p, "vc.giu", &json!({"g":2}), START).unwrap()["ok"],
        false
    );
    assert_eq!(p.save, before);
}

#[test]
fn fishing_con_repeated_join_does_not_reset_tension_hold_spells_or_work() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    p.save["bag"]["vc_can_long_cot"] = json!(1);
    join(&state, &mut p, START);
    p.save["svVcCon"]["tension"] = json!(70.);
    p.save["svVcCon"]["held"] = json!(true);
    p.save["svVcCon"]["q"] = json!([0, 0, 0]);
    join(&state, &mut p, START + 500);
    assert!((p.save["svVcCon"]["tension"].as_f64().unwrap() - 74.).abs() < 1e-8);
    assert_eq!(p.save["svVcCon"]["held"], true);
    assert_eq!(p.save["svVcCon"]["q"], json!([0, 0, 0]));
    assert_eq!(work(&p.save["svVcCon"]), 500.);
    let before = p.save.clone();
    join(&state, &mut p, START + 500);
    assert_eq!(p.save, before);
}

#[test]
fn fishing_con_cancel_revision_cannot_be_undone_by_newer_tick_timestamp() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    join(&state, &mut p, START);
    let mut round = round_for(&state, &p, 500.);
    round["members"][p.user_id.as_str()]["state"]["at"] = json!(START + 1000);
    cancel(&mut p);
    let mut before = p.save.clone();
    before["svVcCon"]["work"] = json!(500.);
    reconcile(&mut p, &round);
    assert_eq!(p.save, before);
    assert!(!active(&p));
}

#[test]
fn fishing_con_hold_release_and_observation_gap_use_only_server_elapsed_time() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    join(&state, &mut p, START);
    handle(&state, &mut p, "vc.giu", &json!({"g":1,"ms":999999}), START).unwrap();
    let rules = Rules::read(&state);
    for elapsed in [500, 1000, 1500, 2000] {
        assert!(!advance(&state, &mut p, &rules, START + elapsed));
    }
    assert_eq!(work(&p.save["svVcCon"]), 2000.);
    assert!((p.save["svVcCon"]["tension"].as_f64().unwrap() - 36.).abs() < 1e-8);
    handle(&state, &mut p, "vc.giu", &json!({"g":0}), START + 2000).unwrap();
    advance(&state, &mut p, &rules, START + 2500);
    assert!((p.save["svVcCon"]["tension"].as_f64().unwrap() - 26.).abs() < 1e-8);
    handle(&state, &mut p, "vc.giu", &json!({"g":1}), START + 2500).unwrap();
    advance(&state, &mut p, &rules, START + 10_000);
    assert_eq!(work(&p.save["svVcCon"]), 2000.);
    assert_eq!(p.save["svVcCon"]["held"], false);
}

#[test]
fn fishing_con_break_requires_real_reconnect_delay_and_preserves_consumed_spells() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    join(&state, &mut p, START);
    p.save["svVcCon"]["held"] = json!(true);
    p.save["svVcCon"]["tension"] = json!(99.9);
    assert!(advance(&state, &mut p, &Rules::read(&state), START + 500));
    let ready = p.save["svVcCon"]["readyAt"].as_i64().unwrap();
    assert!(!active(&p));
    assert_eq!(
        handle(&state, &mut p, "vc.con", &json!({}), ready - 1).unwrap()["ok"],
        false
    );
    join(&state, &mut p, ready);
    assert_eq!(p.save["svVcCon"]["q"], json!([0, 0, 0]));
    // The break happened within the previous observation interval. Rejoining
    // releases only the real detached time; a little tension may remain.
    assert!(p.save["svVcCon"]["tension"].as_f64().unwrap() <= 20.);
}

#[test]
fn fishing_con_packets_are_personal_and_phase_warning_matches_next_phase() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    join(&state, &mut p, START);
    p.save["svVcCon"]["tension"] = json!(73.);
    p.save["svVcCon"]["work"] = json!(30_000.);
    p.save["svVcCon"]["q"] = json!([1, 0, 0]);
    let round = round_for(&state, &p, 30_000.);
    let mine = con_packet(&state, &p, &round, START + 7000);
    let mut other = lake_player(&state);
    other.user_id = "another-account".into();
    let theirs = con_packet(&state, &other, &round, START + 7000);
    assert_eq!(mine["gan"], 1);
    assert_eq!(mine["c"], 73.);
    assert_eq!(mine["bac"], 2);
    assert_eq!(mine["q"], json!([1, 0, 0]));
    assert_eq!(mine["b"], 1);
    assert_eq!(theirs["gan"], 0);
    assert_eq!(theirs["c"], 0.);
    assert_eq!(theirs["bac"], 0);
    assert_eq!(theirs["q"], json!([0, 0, 0]));
    assert_eq!(mine["K"], theirs["K"]);
}

#[test]
fn fishing_con_settlement_is_immutable_with_separate_unbound_treasure_draws() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    join(&state, &mut p, START);
    let mut round = round_for(&state, &p, 600_000.);
    round["salt"] = json!("fixed-test-salt");
    let mut duplicate = round.clone();
    settle(&state, &mut round, START + 1000);
    settle(&state, &mut duplicate, START + 1000);
    assert_eq!(round, duplicate);
    assert_eq!(round["kq"], "len");
    let items = round["awards"][p.user_id.as_str()]["items"]
        .as_array()
        .unwrap();
    for item in TREASURES {
        let row = items.iter().find(|r| r["id"] == item).unwrap();
        assert_eq!(row["qty"], 1);
        assert_eq!(row["bound"], false);
    }
    assert_eq!(round["awards"][p.user_id.as_str()]["bv"]["n"], 3);
    let before = round.clone();
    settle(&state, &mut round, START + DURATION);
    assert_eq!(round, before);
    let mut failure = round_for(&state, &p, 0.);
    settle(&state, &mut failure, START + DURATION);
    assert_eq!(failure["awards"][p.user_id.as_str()]["items"], json!([]));
    let mut failure = round_for(&state, &p, 1.);
    settle(&state, &mut failure, START + DURATION);
    assert_eq!(
        failure["awards"][p.user_id.as_str()]["items"][0]["id"],
        "ngu_lan"
    );
}

#[test]
fn fishing_con_full_bag_defers_receipt_but_detaches_and_claims_exactly_once() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    join(&state, &mut p, START);
    p.save["svVcCon"]["work"] = json!(600_000.);
    let mut round = round_for(&state, &p, 600_000.);
    settle(&state, &mut round, START + 1000);
    store(&state, &round);
    p.save["bag"]["ngu_lan"] = json!(9999);
    assert!(claim(&state, &mut p, START + 1000));
    assert!(!active(&p));
    assert!(due(&state, &p));
    assert_eq!(bag_item_count(&p.save, "vc_vay_con_bang"), 0);
    assert!(!claim(&state, &mut p, START + 1001));
    assert_eq!(
        handle(&state, &mut p, "vc.con", &json!({}), 45_000_000).unwrap()["ok"],
        false
    );
    p.save["bag"]["ngu_lan"] = json!(0);
    assert!(claim(&state, &mut p, START + 1002));
    assert!(!due(&state, &p));
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 12);
    assert_eq!(p.save["bound"]["ngu_lan"], 12);
    for item in TREASURES {
        assert_eq!(bag_item_count(&p.save, item), 1);
        assert!(p.save["bound"][item].is_null());
    }
    let before = p.save.clone();
    assert!(!claim(&state, &mut p, START + 2000));
    assert_eq!(p.save, before);
    assert_eq!(p.save["flags"]["unrelated"], true);
}

#[tokio::test]
async fn fishing_con_document_failure_publishes_no_work_or_packets() {
    let (state, mut room, mut rx) = fixture().await;
    assert!(command(&state, &mut room, "vc.con", json!({}), START).1);
    assert!(command(&state, &mut room, "vc.giu", json!({"g":1}), START).1);
    drain(&mut rx);
    let before = room.players["test-player"].save.clone();
    test_support::fail_document(&state, DOCUMENT, true);
    tick(&state, &mut room, START + 500);
    assert_eq!(room.players["test-player"].save, before);
    assert!(drain(&mut rx).is_empty());
    assert!(state.runtime_document(DOCUMENT).is_none());
    test_support::fail_document(&state, DOCUMENT, false);
    tick(&state, &mut room, START + 1000);
    assert_eq!(work(&room.players["test-player"].save["svVcCon"]), 1000.);
    assert!(!drain(&mut rx).is_empty());
}

#[tokio::test]
async fn fishing_con_account_failure_recovers_document_cursor_without_double_credit() {
    let (state, mut room, mut rx) = fixture().await;
    command(&state, &mut room, "vc.con", json!({}), START);
    command(&state, &mut room, "vc.giu", json!({"g":1}), START);
    drain(&mut rx);
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, START + 500);
    assert_eq!(work(&room.players["test-player"].save["svVcCon"]), 0.);
    assert!(drain(&mut rx).is_empty());
    assert_eq!(book(&state)["rounds"][round_id(START)]["work"], 500.);
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, START + 1000);
    assert_eq!(work(&room.players["test-player"].save["svVcCon"]), 1000.);
    assert_eq!(book(&state)["rounds"][round_id(START)]["work"], 1000.);
    tick(&state, &mut room, START + 1000);
    assert_eq!(work(&room.players["test-player"].save["svVcCon"]), 1000.);
}

#[tokio::test]
async fn fishing_con_cancel_after_account_rollback_keeps_document_committed_work() {
    let (state, mut room, mut rx) = fixture().await;
    command(&state, &mut room, "vc.con", json!({}), START);
    command(&state, &mut room, "vc.giu", json!({"g":1}), START);
    drain(&mut rx);
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, START + 500);
    assert_eq!(book(&state)["rounds"][round_id(START)]["work"], 500.);
    assert_eq!(work(&room.players["test-player"].save["svVcCon"]), 0.);
    test_support::fail_writes(&state, false);
    let mut draft = CombatDraft::new(&room);
    cancel(draft.room.players.get_mut("test-player").unwrap());
    assert!(draft.publish(&state, &mut room, "test.con.cancel.after.rollback"));
    tick(&state, &mut room, START + 1000);
    assert!(!active(&room.players["test-player"]));
    assert_eq!(work(&room.players["test-player"].save["svVcCon"]), 500.);
    assert_eq!(book(&state)["rounds"][round_id(START)]["work"], 500.);
}

#[tokio::test]
async fn fishing_con_disconnected_committed_member_keeps_work_without_offline_credit() {
    let (state, mut room, mut rx) = fixture().await;
    command(&state, &mut room, "vc.con", json!({}), START);
    command(&state, &mut room, "vc.giu", json!({"g":1}), START);
    command(&state, &mut room, "vc.giu", json!({"g":1}), START + 1000);
    let mut p = room.players.remove("test-player").unwrap();
    drain(&mut rx);
    tick(&state, &mut room, START + 1500);
    let b = book(&state);
    let member = &b["rounds"][round_id(START)]["members"][p.user_id.as_str()];
    assert_eq!(work(&member["state"]), 1000.);
    assert_eq!(member["state"]["attached"], false);
    tick(&state, &mut room, START + DURATION);
    let restarted = test_support::restart(&state);
    p.save = restarted.accounts.get(&p.user_id).unwrap().save.clone();
    assert!(claim(&restarted, &mut p, START + DURATION + 1));
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 1);
    assert!(!claim(&restarted, &mut p, START + DURATION + 2));
}

#[tokio::test]
async fn fishing_con_observer_receives_one_final_result_without_an_inventory_award() {
    let (state, mut room, mut rx) = fixture().await;
    tick(&state, &mut room, START);
    assert!(drain(&mut rx).iter().any(|p| p["act"] == "con"));
    assert_eq!(
        room.players["test-player"].save["svVcConViewed"],
        round_id(START)
    );
    tick(&state, &mut room, START + DURATION);
    let packets = drain(&mut rx);
    let end: Vec<_> = packets.iter().filter(|p| p["act"] == "conKet").collect();
    assert_eq!(end.len(), 1);
    assert_eq!(end[0]["kq"], "lan");
    assert_eq!(end[0]["qua"], json!([]));
    assert_eq!(
        bag_item_count(&room.players["test-player"].save, "ngu_lan"),
        0
    );
    tick(&state, &mut room, START + DURATION + 500);
    assert!(!drain(&mut rx).iter().any(|p| p["act"] == "conKet"));
}

#[tokio::test]
async fn fishing_con_full_bag_ui_closes_before_later_atomic_inventory_delivery() {
    let (state, mut room, mut rx) = fixture().await;
    command(&state, &mut room, "vc.con", json!({}), START);
    let mut draft = CombatDraft::new(&room);
    let p = draft.room.players.get_mut("test-player").unwrap();
    p.save["bag"]["ngu_lan"] = json!(9999);
    let mut round = round_for(&state, p, 600_000.);
    settle(&state, &mut round, START + 500);
    store(&state, &round);
    assert!(draft.publish(&state, &mut room, "test.con.fullbag"));
    drain(&mut rx);
    tick(&state, &mut room, START + 1000);
    let packets = drain(&mut rx);
    let end: Vec<_> = packets.iter().filter(|p| p["act"] == "conKet").collect();
    assert_eq!(end.len(), 1);
    assert_eq!(end[0]["kq"], "len");
    assert_eq!(end[0]["qua"], json!([]));
    assert!(due(&state, &room.players["test-player"]));
    let mut draft = CombatDraft::new(&room);
    draft.room.players.get_mut("test-player").unwrap().save["bag"]["ngu_lan"] = json!(0);
    assert!(draft.publish(&state, &mut room, "test.con.freebag"));
    tick(&state, &mut room, START + 1500);
    let packets = drain(&mut rx);
    let end: Vec<_> = packets.iter().filter(|p| p["act"] == "conKet").collect();
    assert_eq!(end.len(), 1);
    assert!(!end[0]["qua"].as_array().unwrap().is_empty());
    assert!(!due(&state, &room.players["test-player"]));
    assert_eq!(
        bag_item_count(&room.players["test-player"].save, "vc_vay_con_bang"),
        1
    );
}

#[tokio::test]
async fn fishing_con_native_attack_hits_bystander_once_and_respects_dodge_and_save_failure() {
    let (state, mut room, mut rx) = fixture().await;
    let p = &room.players["test-player"];
    let mut round = new_round(&state, START).unwrap();
    round["attacks"] = json!([{"seq":1,"hitAt":START+1200,"targets":[{"id":p.id,"uid":p.user_id,"x":p.x,"y":p.y}]}]);
    let mut draft = CombatDraft::new(&room);
    attacks(&state, &mut draft.room, &round, START);
    assert!(draft.publish(&state, &mut room, "test.con.warn"));
    let warnings = drain(&mut rx);
    assert!(warnings
        .iter()
        .any(|p| p["op"] == "vancan" && p["act"] == "conDon"));
    let old = room.players["test-player"].hp;
    test_support::fail_writes(&state, true);
    let mut draft = CombatDraft::new(&room);
    attacks(&state, &mut draft.room, &round, START + 1200);
    assert!(!draft.publish(&state, &mut room, "test.con.hit.fail"));
    assert_eq!(room.players["test-player"].hp, old);
    assert!(drain(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    let mut draft = CombatDraft::new(&room);
    attacks(&state, &mut draft.room, &round, START + 1500);
    assert!(draft.publish(&state, &mut room, "test.con.hit"));
    let hp = room.players["test-player"].hp;
    assert!(hp < old);
    assert_eq!(
        hit_receipt(&room.players["test-player"], &round_id(START)),
        1
    );
    let mut draft = CombatDraft::new(&room);
    attacks(&state, &mut draft.room, &round, START + 1600);
    assert!(draft.publish(&state, &mut room, "test.con.hit.retry"));
    assert_eq!(room.players["test-player"].hp, hp);
    round["attacks"][0]["seq"] = json!(2);
    round["attacks"][0]["hitAt"] = json!(START + 3000);
    room.players.get_mut("test-player").unwrap().x += 100.;
    let mut draft = CombatDraft::new(&room);
    attacks(&state, &mut draft.room, &round, START + 3000);
    assert!(draft.publish(&state, &mut room, "test.con.dodge"));
    assert_eq!(room.players["test-player"].hp, hp);
    assert_eq!(
        hit_receipt(&room.players["test-player"], &round_id(START)),
        2
    );
}

#[tokio::test]
async fn fishing_con_paid_closed_history_prunes_without_reimporting_the_personal_cursor() {
    let (state, mut room, _rx) = fixture().await;
    let mut p = room.players.remove("test-player").unwrap();
    join(&state, &mut p, START);
    p.save["svVcCon"]["work"] = json!(600_000.);
    let mut round = round_for(&state, &p, 600_000.);
    settle(&state, &mut round, START + 1000);
    store(&state, &round);
    assert!(claim(&state, &mut p, START + 1001));
    state.accounts.get_mut(&p.user_id).unwrap().save = p.persisted_save();
    state.try_save_accounts().unwrap();

    let now = START + 8 * DAY;
    let id = round_id(START);
    let receipt = p.save["flags"]["svVcConPaid"][id.as_str()].clone();
    let mut history = book(&state);
    assert!(prune_history(&state, &mut history, now));
    assert!(history["rounds"][id.as_str()].is_null());
    prune_player_history(&mut p, &history, now);
    assert_eq!(p.save["flags"]["svVcConPaid"][id.as_str()], receipt);
    state.save_runtime_document(DOCUMENT, &history).unwrap();
    state.accounts.get_mut(&p.user_id).unwrap().save = p.persisted_save();
    state.try_save_accounts().unwrap();

    let restarted = test_support::restart(&state);
    p.save = restarted.accounts.get(&p.user_id).unwrap().save.clone();
    let before = p.save.clone();
    let mut restored_history = book(&restarted);
    import_members(&restarted, &room, &mut restored_history, now);
    assert!(restored_history["rounds"].as_object().unwrap().is_empty());
    assert!(!claim(&restarted, &mut p, now));
    assert_eq!(p.save, before);
}

#[tokio::test]
async fn fishing_con_retention_preserves_unpaid_full_bag_rewards_until_they_are_claimed_once() {
    let (state, mut room, _rx) = fixture().await;
    let mut p = room.players.remove("test-player").unwrap();
    join(&state, &mut p, START);
    p.save["svVcCon"]["work"] = json!(600_000.);
    p.save["bag"]["ngu_lan"] = json!(9999);
    let mut round = round_for(&state, &p, 600_000.);
    settle(&state, &mut round, START + 1000);
    store(&state, &round);
    state.accounts.get_mut(&p.user_id).unwrap().save = p.persisted_save();

    let now = START + 8 * DAY;
    let id = round_id(START);
    let mut history = book(&state);
    let before = history.clone();
    assert!(!prune_history(&state, &mut history, now));
    assert_eq!(history, before);
    assert!(claim(&state, &mut p, now));
    assert!(p.save["flags"]["svVcConPaid"][id.as_str()].is_null());
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 9999);
    state.accounts.get_mut(&p.user_id).unwrap().save = p.persisted_save();
    assert!(!prune_history(&state, &mut history, now + 1));

    p.save["bag"]["ngu_lan"] = json!(0);
    assert!(claim(&state, &mut p, now + 2));
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 12);
    for item in TREASURES {
        assert_eq!(bag_item_count(&p.save, item), 1);
    }
    let received = p.save.clone();
    assert!(!claim(&state, &mut p, now + 3));
    assert_eq!(p.save, received);
    state.accounts.get_mut(&p.user_id).unwrap().save = p.persisted_save();
    assert!(prune_history(&state, &mut history, now + 4));
    assert!(history["rounds"][id.as_str()].is_null());
}

#[tokio::test]
async fn fishing_con_empty_unpaid_awards_keep_existing_account_cursors_until_receipted() {
    let (state, mut room, _rx) = fixture().await;
    let mut p = room.players.remove("test-player").unwrap();
    join(&state, &mut p, START);
    let mut round = round_for(&state, &p, 0.);
    settle(&state, &mut round, START + DURATION);
    assert_eq!(round["awards"][p.user_id.as_str()]["items"], json!([]));
    store(&state, &round);
    state.accounts.get_mut(&p.user_id).unwrap().save = p.persisted_save();
    let now = START + 8 * DAY;
    let mut history = book(&state);
    assert!(!prune_history(&state, &mut history, now));
    assert!(history["rounds"][round_id(START)].is_object());

    state.accounts.remove(&p.user_id);
    assert!(prune_history(&state, &mut history, now));
    assert!(history["rounds"].as_object().unwrap().is_empty());
}

#[test]
fn fishing_con_player_history_keeps_live_recent_and_legacy_receipts_but_drops_old_pruned_keys() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    let now = START + 8 * DAY;
    let current_id = round_id(START);
    let old_pruned_id = round_id(START - DAY);
    let retained_id = round_id(START - 2 * DAY);
    let recent_id = round_id(now - DAY);
    let legacy_id = "legacy-unparseable-round";
    p.save["svVcCon"] = json!({"id":current_id});
    let mut history = json!({"version":1,"rounds":{}});
    history["rounds"][retained_id.as_str()] = json!({"kq":"thoat"});
    for flag in ["svVcConPaid", "svVcConHits"] {
        p.save["flags"][flag] = json!({});
        for id in [
            current_id.as_str(),
            old_pruned_id.as_str(),
            retained_id.as_str(),
            recent_id.as_str(),
            legacy_id,
        ] {
            p.save["flags"][flag][id] = if flag == "svVcConPaid" {
                json!({"at":START})
            } else {
                json!(3)
            };
        }
    }
    let before = p.save.clone();
    assert!(prune_player_history(&mut p, &history, now));
    for flag in ["svVcConPaid", "svVcConHits"] {
        assert!(p.save["flags"][flag][old_pruned_id.as_str()].is_null());
        for id in [
            current_id.as_str(),
            retained_id.as_str(),
            recent_id.as_str(),
            legacy_id,
        ] {
            assert_eq!(p.save["flags"][flag][id], before["flags"][flag][id]);
        }
    }
    assert_eq!(p.save["flags"]["unrelated"], true);
    assert!(!prune_player_history(&mut p, &history, now));
}

#[tokio::test]
async fn fishing_con_restart_bootstraps_unresolved_rounds_without_anyone_joining_the_lake() {
    for with_document in [false, true] {
        let (state, mut room, _rx) = fixture().await;
        let mut p = room.players.remove("test-player").unwrap();
        join(&state, &mut p, START);
        p.save["svVcCon"]["work"] = json!(1000.);
        if with_document {
            store(&state, &round_for(&state, &p, 1000.));
        }
        state.accounts.get_mut(&p.user_id).unwrap().save = p.persisted_save();
        state.try_save_accounts().unwrap();
        let restarted = test_support::restart(&state);
        assert!(restarted.rooms.is_empty());
        let now = START + DURATION + 1;
        assert!(current(now).is_none());
        ensure_canonical_room(&restarted, now);
        let canonical = restarted
            .rooms
            .get(&format!("{LAKE}:1"))
            .map(|entry| entry.value().clone())
            .expect("a persisted unresolved event must wake its canonical room after restart");
        {
            let mut empty_lake = canonical.write().await;
            assert!(empty_lake.players.is_empty());
            tick(&restarted, &mut empty_lake, now);
        }
        let settled = book(&restarted);
        let round = &settled["rounds"][round_id(START)];
        assert!(!round["kq"].is_null(), "with_document={with_document}");
        assert!(round["awards"][p.user_id.as_str()].is_object());
        p.save = restarted.accounts.get(&p.user_id).unwrap().save.clone();
        assert!(claim(&restarted, &mut p, now + 1));
        assert_eq!(bag_item_count(&p.save, "ngu_lan"), 1);
        assert!(!claim(&restarted, &mut p, now + 2));
    }
}

#[tokio::test]
async fn fishing_con_new_admission_caps_unclaimed_awards_without_discarding_existing_rewards() {
    let (state, mut room, _rx) = fixture().await;
    let mut p = room.players.remove("test-player").unwrap();
    p.save["svVcCon"] = Value::Null;
    let mut history = json!({"version":1,"rounds":{}});
    for index in 0..32 {
        let start = START + index * DAY;
        let mut round = new_round(&state, start).unwrap();
        round["kq"] = json!("thoat");
        round["awards"][p.user_id.as_str()] = json!({"bac":0,"items":[]});
        history["rounds"][round_id(start)] = round;
    }
    state.save_runtime_document(DOCUMENT, &history).unwrap();
    let now = START + 33 * DAY;
    let before = p.save.clone();
    assert_eq!(
        handle(&state, &mut p, "vc.con", &json!({}), now).unwrap()["ok"],
        false
    );
    assert_eq!(p.save, before);
    assert_eq!(book(&state), history);

    p.save["flags"]["svVcConPaid"] = json!({});
    p.save["flags"]["svVcConPaid"][round_id(START)] = json!({"at":now});
    join(&state, &mut p, now);
    assert_eq!(p.save["svVcCon"]["id"], round_id(now));
    assert_eq!(book(&state), history);
}

async fn failed_account_save_leaves_closed_ledger_reward(
) -> (Arc<AppState>, MapRoom, mpsc::UnboundedReceiver<String>) {
    let (state, mut room, mut rx) = fixture().await;
    for (cmd, args) in [("vc.con", json!({})), ("vc.giu", json!({"g":1}))] {
        let (reply, saved) = command(&state, &mut room, cmd, args, START);
        assert_eq!(reply["ok"], true);
        assert!(saved);
    }
    let mut draft = CombatDraft::new(&room);
    draft.room.players.get_mut("test-player").unwrap().save["bag"]["ngu_lan"] = json!(9999);
    assert!(draft.publish(&state, &mut room, "test.con.full.bag"));
    drain(&mut rx);

    let uid = room.players["test-player"].user_id.clone();
    let id = round_id(START);
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, START + 500);
    assert_eq!(work(&room.players["test-player"].save["svVcCon"]), 0.);
    assert_eq!(work(&state.accounts.get(&uid).unwrap().save["svVcCon"]), 0.);
    assert_eq!(book(&state)["rounds"][id.as_str()]["work"], 500.);
    assert!(drain(&mut rx).is_empty());

    tick(&state, &mut room, START + DURATION);
    let history = book(&state);
    let round = &history["rounds"][id.as_str()];
    assert!(!round["kq"].is_null());
    assert!(work(&round["members"][uid.as_str()]["state"]) > 0.);
    assert_eq!(
        round["awards"][uid.as_str()]["items"],
        json!([{"id":"ngu_lan","qty":1,"bound":true}])
    );
    let p = &room.players["test-player"];
    assert_eq!(work(&p.save["svVcCon"]), 0.);
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 9999);
    assert!(p.save["flags"]["svVcConPaid"][id.as_str()].is_null());
    assert_eq!(work(&state.accounts.get(&uid).unwrap().save["svVcCon"]), 0.);
    assert!(drain(&mut rx).is_empty());
    test_support::fail_writes(&state, false);
    (state, room, rx)
}

#[tokio::test]
async fn fishing_con_ledger_work_blocks_new_join_after_account_save_rolls_back_personal_work() {
    let (state, mut room, _rx) = failed_account_save_leaves_closed_ledger_reward().await;
    let id = round_id(START);
    let before = book(&state);
    let (reply, saved) = command(&state, &mut room, "vc.con", json!({}), 45_000_000);
    assert_eq!(reply["ok"], false);
    assert!(saved);
    let p = &room.players["test-player"];
    assert_eq!(p.save["svVcCon"]["id"], id);
    assert_eq!(work(&p.save["svVcCon"]), 0.);
    assert!(p.save["flags"]["svVcConPaid"][id.as_str()].is_null());
    assert_eq!(book(&state), before);

    let mut draft = CombatDraft::new(&room);
    assert!(claim(
        &state,
        draft.room.players.get_mut("test-player").unwrap(),
        45_000_001
    ));
    assert!(draft.publish(&state, &mut room, "test.con.full.bag.deferred"));
    let p = &room.players["test-player"];
    assert!(!active(p));
    assert!(due(&state, p));
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 9999);
    assert!(p.save["flags"]["svVcConPaid"][id.as_str()].is_null());
    assert!(
        state.accounts.get(&p.user_id).unwrap().save["flags"]["svVcConPaid"][id.as_str()].is_null()
    );
    assert_eq!(book(&state), before);
}

#[tokio::test]
async fn fishing_con_restart_finds_old_ledger_reward_behind_a_newer_paid_personal_marker() {
    let (state, mut room, _rx) = failed_account_save_leaves_closed_ledger_reward().await;
    let uid = room.players["test-player"].user_id.clone();
    let old_id = round_id(START);
    let next = 45_000_000;
    let next_id = round_id(next);
    let personal = json!({"id":next_id,"start":next,"joinedAt":next,"at":next,
        "revision":0,"work":0.,"attached":false,"held":false,"readyAt":0,
        "tension":20.,"q":[0,0,0]});
    let next_receipt = json!({"at":next+DURATION,"kq":"lan","bac":0});

    // Reproduce a save written by the older admission guard: the empty newer
    // round is paid, while the account's only valuable award remains older.
    let mut round = new_round(&state, next).unwrap();
    round["members"][uid.as_str()] = json!({"name":room.players["test-player"].name,
        "state":personal,"present":false});
    settle(&state, &mut round, next + DURATION);
    assert_eq!(round["awards"][uid.as_str()]["items"], json!([]));
    let mut history = book(&state);
    history["rounds"][next_id.as_str()] = round;
    state.save_runtime_document(DOCUMENT, &history).unwrap();
    let mut draft = CombatDraft::new(&room);
    let p = draft.room.players.get_mut("test-player").unwrap();
    p.save["svVcCon"] = personal.clone();
    p.save["flags"]["svVcConPaid"] = json!({});
    p.save["flags"]["svVcConPaid"][next_id.as_str()] = next_receipt.clone();
    assert!(draft.publish(&state, &mut room, "test.con.legacy.newer.paid"));

    let restarted = test_support::restart(&state);
    room.players.get_mut("test-player").unwrap().save =
        restarted.accounts.get(&uid).unwrap().save.clone();
    let p = &room.players["test-player"];
    assert_eq!(p.save["svVcCon"], personal);
    assert_eq!(
        p.save["flags"]["svVcConPaid"][next_id.as_str()],
        next_receipt
    );
    assert!(p.save["flags"]["svVcConPaid"][old_id.as_str()].is_null());
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 9999);
    assert!(due(&restarted, p));

    let mut draft = CombatDraft::new(&room);
    draft.room.players.get_mut("test-player").unwrap().save["bag"]["ngu_lan"] = json!(0);
    assert!(draft.publish(&restarted, &mut room, "test.con.legacy.free.bag"));
    let mut draft = CombatDraft::new(&room);
    assert!(claim(
        &restarted,
        draft.room.players.get_mut("test-player").unwrap(),
        next + DURATION + 1
    ));
    assert!(draft.publish(&restarted, &mut room, "test.con.legacy.claim"));
    let p = &room.players["test-player"];
    assert_eq!(p.save["svVcCon"], personal);
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 1);
    assert_eq!(p.save["bound"]["ngu_lan"], 1);
    assert!(p.save["flags"]["svVcConPaid"][old_id.as_str()].is_object());
    assert_eq!(
        p.save["flags"]["svVcConPaid"][next_id.as_str()],
        next_receipt
    );
    assert!(!due(&restarted, p));

    let restarted_again = test_support::restart(&restarted);
    room.players.get_mut("test-player").unwrap().save =
        restarted_again.accounts.get(&uid).unwrap().save.clone();
    let mut draft = CombatDraft::new(&room);
    let p = draft.room.players.get_mut("test-player").unwrap();
    assert!(!due(&restarted_again, p));
    assert!(!claim(&restarted_again, p, next + DURATION + 2));
    assert!(draft.publish(&restarted_again, &mut room, "test.con.legacy.no.replay"));
    let p = &room.players["test-player"];
    assert_eq!(p.save["svVcCon"], personal);
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 1);
    assert_eq!(p.save["bound"]["ngu_lan"], 1);
    assert!(p.save["flags"]["svVcConPaid"][old_id.as_str()].is_object());
    assert_eq!(
        p.save["flags"]["svVcConPaid"][next_id.as_str()],
        next_receipt
    );
}
