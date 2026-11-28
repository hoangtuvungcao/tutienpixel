use super::*;
use crate::state::test_support;
use std::sync::Arc;
use tokio::sync::mpsc;

const NOW: i64 = 1_795_838_400_000;

fn config() -> Value {
    json!({"enabled":true,"id":"season-test","year":2027,
        "begins":NOW,"midnight":NOW+60_000,"ends":NOW+3*86_400_000,
        "minimumRealm":"luyen_khi_7","dailyFireworks":3,"minimumFired":2,
        "cooldownMs":1500,"midnightWindowMs":5000,"thresholds":[2,3],
        "milestoneRewards":[[{"id":"linh_thach","n":50}],[{"id":"pha_canh_dan","n":1}]],
        "midnightRewards":[{"id":"linh_thach","n":100},{"id":"danh_hieu_tan_nien_khach","n":1}]})
}

fn fixture() -> (Arc<AppState>, OnlinePlayer, mpsc::UnboundedReceiver<String>) {
    let state = test_support::state();
    state
        .save_runtime_document("public_events", &json!({"tanNien":config()}))
        .unwrap();
    let mut player = test_support::player(&state);
    player.save["realm"] = json!("luyen_khi_7");
    player.save["stones"] = json!(0);
    player.save["bag"] = json!({});
    let (tx, rx) = mpsc::unbounded_channel();
    player.tx = tx;
    super::super::super::transactions::enroll(&state, &player);
    state
        .active_sessions
        .insert(player.user_id.clone(), "event-session".into());
    (state, player, rx)
}

fn call(
    state: &AppState,
    player: &mut OnlinePlayer,
    command: &str,
    rid: u64,
    now: i64,
) -> (Value, bool) {
    handle(
        state,
        player,
        command,
        &json!({"rid":rid,"qty":99999,"dem":99999,"p":99999,"g":true}),
        now,
    )
}

#[test]
fn new_year_lifecycle_grants_daily_uses_server_counters_and_claims_milestones_once() {
    let (state, mut player, _rx) = fixture();
    let before = player.save.clone();
    let (view, new) = call(&state, &mut player, "tanNien.xem", 1, NOW - 1);
    assert_eq!(view["ok"], true);
    assert!(!new);
    assert_eq!(player.save, before);
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 2, NOW - 1).0["code"],
        "not_open"
    );
    assert_eq!(call(&state, &mut player, "tanNien.xem", 3, NOW).0["con"], 3);
    assert_eq!(player.save["bound"][FIREWORK], 3);
    let daily = player.save.clone();
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 4, NOW + 1).0["con"],
        3
    );
    assert_eq!(player.save, daily);
    let first = call(&state, &mut player, "tanNien.phong", 5, NOW + 10);
    assert!(first.1);
    assert_eq!(first.0["p"], 1);
    assert_eq!(first.0["dem"], 1);
    assert_eq!(first.0["con"], 2);
    let used = player.save.clone();
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 6, NOW + 1509).0["code"],
        "cooldown"
    );
    assert_eq!(player.save, used);
    let replay = call(&state, &mut player, "tanNien.phong", 5, NOW + 2000);
    assert!(!replay.1);
    assert_eq!(replay.0, first.0);
    assert_eq!(player.save, used);
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 7, NOW + 1510).0["dem"],
        2
    );
    assert_eq!(player.save["stones"], 50);
    assert_eq!(player.save[BOOK]["m"], 1);
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 8, NOW + 3010).0["dem"],
        3
    );
    assert_eq!(player.save["bag"]["pha_canh_dan"], 1);
    assert_eq!(player.save["bound"]["pha_canh_dan"], 1);
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 9, NOW + 3011).0["m"],
        2
    );
    assert_eq!(player.save["stones"], 50);
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 10, NOW + 86_400_000).0["con"],
        3
    );
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.runtime_document(LEDGER),
        Some(json!({"id":"season-test","fired":3}))
    );
    let persisted = &restarted.accounts.get(&player.user_id).unwrap().save;
    assert_eq!(persisted[BOOK]["p"], 3);
    assert_eq!(persisted[BOOK]["m"], 2);
    assert_eq!(persisted["bag"]["pha_canh_dan"], 1);
}

#[test]
fn new_year_global_progress_counts_other_players_but_minimum_personal_participation_is_required() {
    let (state, mut first, _rx1) = fixture();
    let mut second = first.clone();
    second.id = "second-player".into();
    second.user_id = second.id.clone();
    let (tx, _rx2) = mpsc::unbounded_channel();
    second.tx = tx;
    super::super::super::transactions::enroll(&state, &second);
    state
        .active_sessions
        .insert(second.id.clone(), "second-session".into());
    for (player, rid, at) in [(&mut first, 1, NOW), (&mut second, 1, NOW + 1500)] {
        assert!(call(&state, player, "tanNien.phong", rid, at).1);
        assert_eq!(player.save["stones"], 0);
    }
    assert_eq!(
        call(&state, &mut first, "tanNien.xem", 2, NOW + 3000).0["dat"],
        1
    );
    assert_eq!(first.save["stones"], 0);
    assert!(call(&state, &mut first, "tanNien.phong", 3, NOW + 3000).1);
    assert_eq!(first.save["stones"], 50);
    assert_eq!(first.save["bag"]["pha_canh_dan"], 1);
    assert_eq!(second.save["stones"], 0);
}

#[test]
fn new_year_boundaries_midnight_presence_and_missed_midnight_are_authoritative() {
    let (state, mut present, _rx) = fixture();
    assert!(!mark_presence(&state, &mut present, NOW + 59_999));
    assert!(mark_presence(&state, &mut present, NOW + 60_000));
    assert_eq!(present.save["stones"], 100);
    assert_eq!(present.save["bag"]["danh_hieu_tan_nien_khach"], 1);
    let once = present.save.clone();
    assert!(!mark_presence(&state, &mut present, NOW + 60_001));
    assert_eq!(present.save, once);
    assert_eq!(
        call(&state, &mut present, "tanNien.xem", 1, NOW + 65_000).0["g"],
        true
    );
    assert_eq!(present.save["stones"], 100);
    let (late_state, mut late, _late_rx) = fixture();
    assert!(!mark_presence(&late_state, &mut late, NOW + 65_000));
    assert_eq!(
        call(&late_state, &mut late, "tanNien.xem", 1, NOW + 65_000).0["g"],
        false
    );
    assert_eq!(late.save["stones"], 0);
    let end = NOW + 3 * 86_400_000;
    let before = late.save.clone();
    assert_eq!(
        call(&late_state, &mut late, "tanNien.phong", 2, end).0["code"],
        "not_open"
    );
    assert_eq!(
        call(&late_state, &mut late, "tanNien.xem", 3, end).0["ok"],
        true
    );
    assert_eq!(late.save, before);
}

#[test]
fn new_year_full_inventory_keeps_attendance_and_defers_atomic_reward_without_partial_stones() {
    let (state, mut player, _rx) = fixture();
    player.save["bag"]["danh_hieu_tan_nien_khach"] = json!(9999);
    assert!(mark_presence(&state, &mut player, NOW + 60_000));
    assert_eq!(player.save["stones"], 0);
    assert_ne!(player.save[BOOK]["g"], true);
    assert_eq!(player.save[BOOK]["presentAt"], NOW + 60_000);
    let before = player.save.clone();
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 1, NOW + 65_000).0["code"],
        "inventory"
    );
    assert_eq!(player.save, before);
    player.save["bag"]["danh_hieu_tan_nien_khach"] = json!(0);
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 2, NOW + 65_000).0["g"],
        true
    );
    assert_eq!(player.save["stones"], 100);
    assert_eq!(player.save["bag"]["danh_hieu_tan_nien_khach"], 1);
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 3, NOW + 65_001).0["g"],
        true
    );
    assert_eq!(player.save["stones"], 100);
}

#[test]
fn new_year_inventory_or_sql_failure_rolls_back_daily_grants_fireworks_progress_and_claims() {
    let (state, mut player, _rx) = fixture();
    player.save["bag"][FIREWORK] = json!(9999);
    let before = player.save.clone();
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 1, NOW).0["code"],
        "inventory"
    );
    assert_eq!(player.save, before);
    assert!(state.runtime_document(LEDGER).is_none());
    // A full firework stack must still be usable even when today's grant does
    // not fit. Its daily entitlement remains available after more are spent.
    assert!(call(&state, &mut player, "tanNien.phong", 2, NOW).1);
    assert_eq!(bag_item_count(&player.save, FIREWORK), 9998);
    assert!(player.save[BOOK]["dailyDay"].is_null());
    player.save["bag"] = json!({});
    player.save.as_object_mut().unwrap().remove(BOOK);
    state
        .save_runtime_document(LEDGER, &json!({"id":"season-test","fired":0}))
        .unwrap();
    for (accounts, document) in [(true, false), (false, true)] {
        test_support::fail_writes(&state, accounts);
        test_support::fail_document(&state, LEDGER, document);
        let before = player.save.clone();
        assert_eq!(
            call(&state, &mut player, "tanNien.phong", 2, NOW).0["code"],
            "storage"
        );
        assert_eq!(player.save, before);
        assert_eq!(state.runtime_document(LEDGER).unwrap()["fired"], 0);
    }
    test_support::fail_writes(&state, false);
    test_support::fail_document(&state, LEDGER, false);
    assert!(call(&state, &mut player, "tanNien.phong", 2, NOW).1);
    player.save["bag"]["pha_canh_dan"] = json!(9999);
    let before = player.save.clone();
    state
        .save_runtime_document(LEDGER, &json!({"id":"season-test","fired":2}))
        .unwrap();
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 3, NOW + 1500).0["code"],
        "inventory"
    );
    assert_eq!(player.save, before);
    assert_eq!(state.runtime_document(LEDGER).unwrap()["fired"], 2);
    assert_eq!(player.save["stones"], 0);
    player.save["bag"]["pha_canh_dan"] = json!(0);
    assert!(call(&state, &mut player, "tanNien.phong", 3, NOW + 1500).1);
    assert_eq!(player.save["stones"], 50);
    assert_eq!(player.save["bag"]["pha_canh_dan"], 1);
}

#[test]
fn new_year_auth_config_eligibility_receipts_and_disabled_event_cannot_be_bypassed() {
    let (state, mut player, _rx) = fixture();
    state.active_sessions.remove(&player.user_id);
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 1, NOW).0["code"],
        "auth"
    );
    state
        .active_sessions
        .insert(player.user_id.clone(), "event-session".into());
    player.save["realm"] = json!("luyen_khi_6");
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 1, NOW).0["duCanhGioi"],
        false
    );
    assert_eq!(bag_item_count(&player.save, FIREWORK), 0);
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 2, NOW).0["code"],
        "not_open"
    );
    player.save["realm"] = json!("luyen_khi_7");
    for bad in [json!({}), json!({"rid":0}), json!({"rid":1.5})] {
        assert_eq!(
            handle(&state, &mut player, "tanNien.phong", &bad, NOW).0["code"],
            "invalid"
        );
    }
    assert!(call(&state, &mut player, "tanNien.phong", 4, NOW).1);
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 3, NOW + 2000).0["code"],
        "stale"
    );
    let mut bad = config();
    bad["thresholds"] = json!([3, 2]);
    state
        .save_runtime_document("public_events", &json!({"tanNien":bad}))
        .unwrap();
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 5, NOW + 2000).0["code"],
        "configuration"
    );
    let mut off = config();
    off["enabled"] = json!(false);
    state
        .save_runtime_document("public_events", &json!({"tanNien":off}))
        .unwrap();
    let before = player.save.clone();
    assert_eq!(
        call(&state, &mut player, "tanNien.xem", 5, NOW + 2000).0["enabled"],
        false
    );
    assert_eq!(
        call(&state, &mut player, "tanNien.phong", 6, NOW + 2000).0["code"],
        "not_open"
    );
    assert_eq!(player.save, before);
}

#[test]
fn new_year_default_calendar_advances_each_year_and_configured_calendar_is_used() {
    let (state, player, _rx) = fixture();
    assert_eq!(preview(&state, &player, NOW)["bd"], NOW);
    state
        .save_runtime_document("public_events", &json!({}))
        .unwrap();
    for (date, year) in [
        ("2026-11-28T00:00:00Z", 2027),
        ("2027-01-01T00:00:00Z", 2027),
        ("2027-11-28T00:00:00Z", 2028),
    ] {
        let now = chrono::DateTime::parse_from_rfc3339(date)
            .unwrap()
            .timestamp_millis();
        let view = preview(&state, &player, now);
        assert_eq!(view["nam"], year);
        assert_eq!(
            view["kt"].as_i64().unwrap() - view["bd"].as_i64().unwrap(),
            36 * 3_600_000
        );
    }
}

#[tokio::test]
async fn new_year_room_observers_receive_one_effect_only_after_a_successful_new_launch() {
    let (state, player, _rx) = fixture();
    let id = player.id.clone();
    let mut observer = test_support::player(&state);
    observer.id = "observer".into();
    observer.user_id = observer.id.clone();
    let (tx, mut observer_rx) = mpsc::unbounded_channel();
    observer.tx = tx;
    let room_arc = state.get_or_create_room(&player.map_id, player.khu);
    let mut room = room_arc.write().await;
    room.players.insert(id.clone(), player);
    room.players.insert(observer.id.clone(), observer);
    test_support::fail_writes(&state, true);
    let failure = super::super::handle_room(
        &state,
        &mut room,
        &id,
        "tanNien.phong",
        &json!({"rid":1}),
        NOW,
    )
    .unwrap();
    assert_eq!(failure["code"], "storage");
    assert!(observer_rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    let first = super::super::handle_room(
        &state,
        &mut room,
        &id,
        "tanNien.phong",
        &json!({"rid":1}),
        NOW,
    )
    .unwrap();
    assert_eq!(first["ok"], true);
    let effect: Value = serde_json::from_str(&observer_rx.try_recv().unwrap()).unwrap();
    assert_eq!(effect["op"], "fx");
    assert_eq!(effect["k"], "phao_hoa");
    assert_eq!(effect["id"], id);
    assert!(observer_rx.try_recv().is_err());
    let replay = super::super::handle_room(
        &state,
        &mut room,
        &id,
        "tanNien.phong",
        &json!({"rid":1}),
        NOW + 3000,
    )
    .unwrap();
    assert_eq!(replay, first);
    assert!(observer_rx.try_recv().is_err());
    assert_eq!(state.runtime_document(LEDGER).unwrap()["fired"], 1);
}
