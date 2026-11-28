use super::*;
use crate::state::test_support;

fn at(value: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(value)
        .unwrap()
        .timestamp_millis()
}

fn competitor(state: &Arc<AppState>, label: &str, kind: &str, points: f64, time: i64) -> String {
    let account = state.create_or_get_guest(label, &Default::default());
    let mut player = test_support::player(state);
    player.id = account.user_id.clone();
    player.user_id = player.id.clone();
    player.name = label.into();
    player.appearance = json!({"name":label,"gender":"female"});
    player.save["bag"] = json!({});
    player.save["bound"] = json!({});
    player.save["stones"] = json!(0);
    player.save["realm"] = json!("truc_co_1");
    let bucket = bucket_mut(&mut player.save, kind, time).unwrap();
    add_score(bucket, points);
    let mut stored = state.accounts.get_mut(&player.id).unwrap();
    stored.has_char = true;
    stored.appearance = player.appearance.clone();
    stored.save = player.persisted_save();
    player.id
}

fn saved(state: &AppState, id: &str) -> Value {
    state.accounts.get(id).unwrap().save.clone()
}

#[test]
fn calendar_cutoffs_match_public_vietnam_rules_and_inverse_period_ids() {
    for (kind, before, end) in [
        (
            "boss",
            "2026-11-29T21:59:59+07:00",
            "2026-11-29T22:00:00+07:00",
        ),
        (
            "hasat",
            "2026-11-26T22:59:59+07:00",
            "2026-11-26T23:00:00+07:00",
        ),
        (
            "dinh",
            "2026-11-26T22:59:59+07:00",
            "2026-11-26T23:00:00+07:00",
        ),
        (
            "vetnut",
            "2026-11-29T22:59:59+07:00",
            "2026-11-29T23:00:00+07:00",
        ),
        (
            "daihoi",
            "2026-11-29T22:59:59+07:00",
            "2026-11-29T23:00:00+07:00",
        ),
        (
            "chientruong",
            "2026-11-08T22:59:59+07:00",
            "2026-11-08T23:00:00+07:00",
        ),
        (
            "tmc",
            "2026-11-03T22:59:59+07:00",
            "2026-11-03T23:00:00+07:00",
        ),
        (
            "tmc",
            "2026-11-17T22:59:59+07:00",
            "2026-11-17T23:00:00+07:00",
        ),
    ] {
        let clock = period(kind, at(before)).unwrap();
        assert_eq!(clock.ends, at(end), "{kind}");
        assert_eq!(period_end(kind, clock.id), at(end), "{kind}");
        assert_eq!(period(kind, at(end)).unwrap().id, clock.id + 1, "{kind}");
    }
    assert_eq!(
        period("tmc", at("2026-10-24T22:59:59+07:00"))
            .unwrap()
            .completed,
        0
    );
    assert_eq!(
        period("tmc", at("2026-10-24T23:00:00+07:00"))
            .unwrap()
            .completed,
        1
    );
    for kind in KINDS {
        let start = period(kind, at("2026-11-29T12:00:00+07:00")).unwrap().id;
        for id in start..start + 80 {
            let end = period_end(kind, id);
            assert_eq!(period(kind, end - 1).unwrap().id, id, "{kind} {id}");
            assert_eq!(period(kind, end).unwrap().id, id + 1, "{kind} {id}");
        }
    }
}

#[tokio::test]
async fn freeze_and_prize_failures_hide_history_then_retry_and_restart_award_exactly_once() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let id = competitor(&state, "ranking-fail-retry", "boss", 25.0, time);
    state.try_save_accounts().unwrap();
    let before = saved(&state, &id);
    test_support::fail_document(&state, DOCUMENT, true);
    tick(&state, now).await;
    assert_eq!(saved(&state, &id), before);
    assert!(state.runtime_document(DOCUMENT).is_none());
    test_support::fail_document(&state, DOCUMENT, false);
    test_support::fail_writes(&state, true);
    tick(&state, now + 1).await;
    assert_eq!(saved(&state, &id), before);
    assert!(state.runtime_document(DOCUMENT).is_some());
    assert!(awarded_rows(&state, "boss", target, &id).is_empty());
    test_support::fail_writes(&state, false);
    // Freeze already exists: reject only the paid-history publication after
    // the account prize has committed successfully.
    test_support::fail_document(&state, DOCUMENT, true);
    tick(&state, now + 2).await;
    let received = saved(&state, &id);
    assert_eq!(received["stones"], 1000);
    assert_eq!(bag_item_count(&received, "tong_ngoc_y"), 1);
    assert_eq!(bag_item_count(&received, "than_kiem_y"), 0);
    assert_eq!(received["bound"]["bi_tich_tu_anh_phuoc_tien"], 1);
    assert!(paid(&received, "boss", target));
    assert!(awarded_rows(&state, "boss", target, &id).is_empty());
    assert_eq!(
        received["flags"]["top_boss_ngoi"]["han"],
        period("boss", now).unwrap().ends
    );
    test_support::fail_document(&state, DOCUMENT, false);
    let restarted = test_support::restart(&state);
    tick(&restarted, now + 3).await;
    assert_eq!(saved(&restarted, &id), received);
    assert_eq!(awarded_rows(&restarted, "boss", target, &id).len(), 1);
    tick(&restarted, now + 4).await;
    assert_eq!(saved(&restarted, &id), received);
}

#[tokio::test]
async fn deleted_frozen_winner_is_forfeited_without_promoting_runner_up() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let first = competitor(&state, "ranking-deleted-first", "boss", 20.0, time);
    let second = competitor(&state, "ranking-retained-second", "boss", 19.0, time);
    state.try_save_accounts().unwrap();
    // The production deletion hook commits this same immutable document in
    // the account-deletion transaction before removing the winning account.
    let (key, value) = deletion_document(&state, now).unwrap().unwrap();
    state.save_runtime_document(&key, &value).unwrap();
    let first_account = state.accounts.get(&first).unwrap().clone();
    state
        .delete_verified_account_durable(&first_account)
        .unwrap();
    let restarted = test_support::restart(&state);
    tick(&restarted, now + 1).await;
    let received = saved(&restarted, &second);
    assert_eq!(received["stones"], 700);
    assert_eq!(
        received["flags"]["svRankingPaid"]["boss"][target.to_string()]["rank"],
        2
    );
    assert_eq!(bag_item_count(&received, "tong_ngoc_y"), 0);
    let book = parse(restarted.runtime_document(DOCUMENT)).unwrap();
    assert!(book.boards["boss"][&target].forfeited.contains(&first));
    let rows = awarded_rows(&restarted, "boss", target, &second);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["ten"], "ranking-deleted-first");
    assert_eq!(rows[1]["la"], true);
}

#[tokio::test]
async fn pending_tournament_queue_prevents_early_freeze_and_current_views_remain_pure() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("daihoi", time).unwrap().ends + GRACE;
    let target = period("daihoi", time).unwrap().id;
    let id = competitor(&state, "ranking-pending-tournament", "daihoi", 10.0, time);
    state
        .save_runtime_document(
            "tournaments",
            &json!({"rewards":[{"bracket":"truc_co","ranking_at":time}]}),
        )
        .unwrap();
    tick(&state, now).await;
    let book = parse(state.runtime_document(DOCUMENT)).unwrap();
    assert!(!book.boards["daihoi"].contains_key(&target));
    assert!(!paid(&saved(&state, &id), "daihoi", target));
    state
        .save_runtime_document("tournaments", &json!({"rewards":[]}))
        .unwrap();
    tick(&state, now + 1).await;
    assert!(paid(&saved(&state, &id), "daihoi", target));
    assert_eq!(awarded_rows(&state, "daihoi", target, &id).len(), 1);
}

#[test]
fn all_public_prizes_are_valid_and_bound_rules_do_not_bind_unrelated_items() {
    let state = test_support::state();
    let now = at("2026-11-29T22:01:00+07:00");
    for kind in KINDS.into_iter().filter(|k| !matches!(*k, "tusi" | "tong")) {
        for rank in 1..=prize_count(kind) {
            let rows = rewards(&state, kind, rank, false);
            assert!(!rows.is_empty(), "{kind} {rank}");
            for row in rows {
                let id = row["id"].as_str().unwrap();
                assert!(
                    id == "linh_thach" || state.game_data["ITEMS"][id].is_object(),
                    "{kind} {rank}: {id}"
                );
            }
        }
    }
    let target = period("vetnut", now).unwrap().id - 1;
    let table = Closed {
        ends: period_end("vetnut", target),
        rows: vec![],
        paid: false,
        forfeited: BTreeSet::new(),
    };
    let mut save = json!({"stones":0,"bag":{},"bound":{},"flags":{}});
    deliver(
        &state,
        &mut save,
        "vetnut",
        target,
        &table,
        1,
        false,
        table.ends + GRACE,
        &BTreeSet::from([target]),
    )
    .unwrap();
    assert_eq!(save["bound"]["hu_khong_lenh"], 5);
    assert!(save["bound"]["hop_bi_tich_hau_ky"].is_null());
    let before = save.clone();
    assert!(!deliver(
        &state,
        &mut save,
        "vetnut",
        target,
        &table,
        1,
        false,
        table.ends + GRACE,
        &BTreeSet::from([target]),
    )
    .unwrap());
    assert_eq!(save, before);
}

#[tokio::test]
async fn weekly_tusi_title_requires_an_observed_rollover_and_is_a_real_durable_award() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let id = competitor(&state, "ranking-observed-leader", "boss", 1.0, time);
    let sect = crate::state::SectRecord {
        id: "ranking-observed-sect".into(),
        ten: "Tông Quan Sát".into(),
        phe: "chinh_dao".into(),
        chu_id: id.clone(),
        chu_ten: "ranking-observed-leader".into(),
        cap: 1,
        quy: 0,
        thong_bao: String::new(),
        co: json!({"kinhNghiem":1000}),
        thanh_vien: vec![],
        don_xin: vec![],
    };
    state.sects.insert(sect.id.clone(), sect);
    state.try_save_accounts().unwrap();
    tick(&state, time).await;
    assert!(honor(&state, "tusi", &id)["nguoi"].is_null());
    assert!(honor(&state, "tong", &id)["nguoi"].is_null());
    assert!(saved(&state, &id)["flags"]["danhHieuHan"].is_null());
    let now = period("tusi", time).unwrap().ends + GRACE;
    tick(&state, now).await;
    let received = saved(&state, &id);
    assert!(received["flags"]["danhHieuHan"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["id"] == "van_dao_chan_quan" && v["han"] == period("tusi", now).unwrap().ends));
    assert_eq!(
        honor(&state, "tusi", &id)["nguoi"],
        "ranking-observed-leader"
    );
    assert_eq!(honor(&state, "tong", &id)["nguoi"], "Tông Quan Sát");
    assert!(received["flags"]["danhHieuHan"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["id"] == "van_tong_chi_chu"));
    let restarted = test_support::restart(&state);
    tick(&restarted, now + 1).await;
    assert_eq!(saved(&restarted, &id), received);
}

#[tokio::test]
async fn full_inventory_reserves_its_prize_and_online_delivery_is_atomic() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let first = competitor(&state, "ranking-full-bag", "boss", 20.0, time);
    let second = competitor(&state, "ranking-online-runner", "boss", 19.0, time);
    let full: serde_json::Map<_, _> = state.game_data["ITEMS"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|id| id.as_str() != "tong_ngoc_y")
        .take(90)
        .map(|id| (id.clone(), json!(1)))
        .collect();
    state.accounts.get_mut(&first).unwrap().save["bag"] = Value::Object(full);
    let mut p = test_support::player(&state);
    p.id = second.clone();
    p.user_id = second.clone();
    p.save = saved(&state, &second);
    p.appearance = state.accounts.get(&second).unwrap().appearance.clone();
    let room = state.get_or_create_room("tan_vien", 1);
    room.write().await.players.insert(second.clone(), p);
    state.try_save_accounts().unwrap();
    tick(&state, now).await;
    assert_eq!(saved(&state, &first)["stones"], 1000);
    assert!(paid(&saved(&state, &first), "boss", target));
    assert_eq!(
        saved(&state, &first)["flags"][escrow::KEY]["items"]["tong_ngoc_y"]["quantity"],
        1
    );
    assert_eq!(saved(&state, &second)["stones"], 700);
    assert_eq!(room.read().await.players[&second].save["stones"], 700);
    assert_eq!(awarded_rows(&state, "boss", target, &second).len(), 2);
    state.accounts.get_mut(&first).unwrap().save["bag"] = json!({});
    tick(&state, now + 1).await;
    assert_eq!(saved(&state, &first)["stones"], 1000);
    assert_eq!(bag_item_count(&saved(&state, &first), "tong_ngoc_y"), 1);
    assert_eq!(saved(&state, &second)["stones"], 700);
    assert_eq!(awarded_rows(&state, "boss", target, &second).len(), 2);
}

#[test]
fn only_reserved_closed_tables_expire_and_expired_history_cannot_be_reconstructed() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let id = competitor(&state, "ranking-retention", "boss", 1.0, time);
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let value = prepare(&state, None, now, false).unwrap();
    let later = now + (RETAIN + 1) * WEEK;
    let value = prepare(&state, Some(value), later, false).unwrap();
    let mut book = parse(Some(value)).unwrap();
    assert!(book.boards["boss"].contains_key(&target));
    assert!(book.floors["boss"] > target);
    assert!(!paid(&saved(&state, &id), "boss", target));
    book.boards
        .get_mut("boss")
        .unwrap()
        .get_mut(&target)
        .unwrap()
        .paid = true;
    let value = prepare(
        &state,
        Some(serde_json::to_value(book).unwrap()),
        later,
        false,
    )
    .unwrap();
    assert!(!parse(Some(value.clone())).unwrap().boards["boss"].contains_key(&target));
    let rebuilt = prepare(&state, Some(value), later - 2 * WEEK, false).unwrap();
    let book = parse(Some(rebuilt)).unwrap();
    assert!(!book.boards["boss"].contains_key(&target));
    assert!(!paid(&saved(&state, &id), "boss", target));
}

#[test]
fn deletion_waits_for_other_tournament_rewards_before_freezing_placements() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("daihoi", time).unwrap().ends + GRACE;
    let id = competitor(&state, "ranking-delete-pending-other", "daihoi", 12.0, time);
    state
        .save_runtime_document(
            "tournaments",
            &json!({"rewards":[{
                "user_id":"another-account","bracket":"truc_co","ranking_at":time
            }]}),
        )
        .unwrap();
    assert!(deletion_document(&state, now).is_err());
    assert!(state.runtime_document(DOCUMENT).is_none());
    assert!(state.accounts.contains_key(&id));
    state
        .save_runtime_document("tournaments", &json!({"rewards":[]}))
        .unwrap();
    let (_, value) = deletion_document(&state, now).unwrap().unwrap();
    let book = parse(Some(value)).unwrap();
    assert_eq!(
        book.boards["daihoi"][&period("daihoi", time).unwrap().id].rows[0].id,
        id
    );
}

fn full_bag_without_prizes(state: &AppState) -> Value {
    let excluded: BTreeSet<_> = rewards(state, "boss", 1, true)
        .into_iter()
        .filter_map(|r| r["id"].as_str().map(str::to_owned))
        .collect();
    let bag: serde_json::Map<_, _> = state.game_data["ITEMS"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|id| !excluded.contains(*id))
        .take(90)
        .map(|id| (id.clone(), json!(1)))
        .collect();
    assert_eq!(bag.len(), 90);
    Value::Object(bag)
}

#[tokio::test]
async fn escrow_survives_more_than_eight_periods_restart_and_failed_partial_delivery() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let id = competitor(&state, "ranking-long-full-bag", "boss", 1.0, time);
    state.accounts.get_mut(&id).unwrap().save["bag"] = full_bag_without_prizes(&state);
    for week in 0..12 {
        let scored_at = time + week * WEEK;
        if week > 0 {
            let mut account = state.accounts.get_mut(&id).unwrap();
            add_score(
                bucket_mut(&mut account.save, "boss", scored_at).unwrap(),
                1.0,
            );
        }
        state.try_save_accounts().unwrap();
        tick(&state, period("boss", scored_at).unwrap().ends + GRACE).await;
    }
    let now = period("boss", time + 11 * WEEK).unwrap().ends + GRACE;
    let reserved = saved(&state, &id);
    assert_eq!(reserved["stones"], 12_000);
    assert_eq!(bag_item_count(&reserved, "tong_ngoc_y"), 0);
    assert_eq!(
        reserved["flags"][escrow::KEY]["items"]["tong_ngoc_y"]["quantity"],
        12
    );
    assert_eq!(
        reserved["flags"][escrow::KEY]["items"]["bi_tich_tu_anh_phuoc_tien"]["bound"],
        12
    );
    assert!(
        reserved["flags"][escrow::KEY]["items"]
            .as_object()
            .unwrap()
            .len()
            <= escrow::MAX_ITEMS
    );
    assert!(
        reserved["flags"]["svRankingPaid"]["boss"]
            .as_object()
            .unwrap()
            .len()
            <= RETAIN as usize
    );
    assert!(
        parse(state.runtime_document(DOCUMENT)).unwrap().boards["boss"].len() <= RETAIN as usize
    );
    let restarted = test_support::restart(&state);
    restarted.accounts.get_mut(&id).unwrap().save["bag"] = json!({});
    restarted.try_save_accounts().unwrap();
    test_support::fail_writes(&restarted, true);
    tick(&restarted, now + 1).await;
    assert_eq!(
        saved(&restarted, &id)["flags"][escrow::KEY],
        reserved["flags"][escrow::KEY]
    );
    assert_eq!(bag_item_count(&saved(&restarted, &id), "tong_ngoc_y"), 0);
    test_support::fail_writes(&restarted, false);
    tick(&restarted, now + 2).await;
    let received = saved(&restarted, &id);
    assert_eq!(received["stones"], 12_000);
    assert_eq!(bag_item_count(&received, "tong_ngoc_y"), 12);
    assert_eq!(received["bound"]["bi_tich_tu_anh_phuoc_tien"], 12);
    assert!(received["flags"][escrow::KEY].is_null());
    let again = test_support::restart(&restarted);
    tick(&again, now + 3).await;
    assert_eq!(saved(&again, &id), received);
}

#[tokio::test]
async fn reserved_inventory_full_prize_is_not_repeated_after_history_publication_failure() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let id = competitor(&state, "ranking-escrow-publish", "boss", 1.0, time);
    state.accounts.get_mut(&id).unwrap().save["bag"] = full_bag_without_prizes(&state);
    state.try_save_accounts().unwrap();
    state
        .save_runtime_document(DOCUMENT, &prepare(&state, None, now, false).unwrap())
        .unwrap();
    test_support::fail_document(&state, DOCUMENT, true);
    tick(&state, now).await;
    let received = saved(&state, &id);
    assert!(paid(&received, "boss", target));
    assert!(escrow::pending(&received));
    assert!(awarded_rows(&state, "boss", target, &id).is_empty());
    test_support::fail_document(&state, DOCUMENT, false);
    let restarted = test_support::restart(&state);
    tick(&restarted, now + 1).await;
    assert_eq!(saved(&restarted, &id), received);
    assert_eq!(awarded_rows(&restarted, "boss", target, &id).len(), 1);
}

#[test]
fn escrow_keys_quantities_and_bound_partial_drains_are_checked() {
    let state = test_support::state();
    let mut save = json!({"stones":i64::MAX,"bag":{"hu_khong_lenh":9998},"bound":{"hu_khong_lenh":3},"flags":{}});
    escrow::reserve(
        &state,
        &mut save,
        &[
            json!({"id":"hu_khong_lenh","n":10001,"khoa":true}),
            json!({"id":"linh_thach","n":2}),
        ],
    )
    .unwrap();
    assert!(escrow::drain(&state, &mut save).unwrap());
    assert_eq!(save["bag"]["hu_khong_lenh"], 9999);
    assert_eq!(save["bound"]["hu_khong_lenh"], 4);
    assert_eq!(
        save["flags"][escrow::KEY]["items"]["hu_khong_lenh"]["quantity"],
        10000
    );
    assert_eq!(
        save["flags"][escrow::KEY]["items"]["hu_khong_lenh"]["bound"],
        10000
    );
    assert_eq!(save["flags"][escrow::KEY]["stones"], 2);
    save["bag"] = json!({});
    save["bound"] = json!({});
    save["stones"] = json!(i64::MAX - 1);
    assert!(escrow::drain(&state, &mut save).unwrap());
    assert_eq!(save["bag"]["hu_khong_lenh"], 9999);
    assert_eq!(save["bound"]["hu_khong_lenh"], 9999);
    assert_eq!(
        save["flags"][escrow::KEY]["items"]["hu_khong_lenh"]["quantity"],
        1
    );
    assert_eq!(save["flags"][escrow::KEY]["stones"], 1);
    save["flags"][escrow::KEY]["items"]["hu_khong_lenh"]["quantity"] = json!(escrow::MAX_AMOUNT);
    let before = save.clone();
    assert!(escrow::reserve(&state, &mut save, &[json!({"id":"hu_khong_lenh","n":1})]).is_err());
    assert_eq!(save, before);
    save["flags"][escrow::KEY]["items"]["invented-item"] = json!({"quantity":1,"bound":0});
    let before = save.clone();
    assert!(escrow::drain(&state, &mut save).is_err());
    assert_eq!(save, before);
    let mut currency = json!({"flags":{}});
    currency["flags"][escrow::KEY] = json!({"version":1,"stones":escrow::MAX_AMOUNT,"items":{}});
    let before = currency.clone();
    assert!(escrow::reserve(&state, &mut currency, &[json!({"id":"linh_thach","n":1})]).is_err());
    assert_eq!(currency, before);
    let mut oversized = json!({"flags":{}});
    let items: serde_json::Map<_, _> = (0..=escrow::MAX_ITEMS)
        .map(|n| (format!("invalid-{n}"), json!({"quantity":1,"bound":0})))
        .collect();
    oversized["flags"][escrow::KEY] = json!({"version":1,"stones":0,"items":items});
    let before = oversized.clone();
    assert!(escrow::drain(&state, &mut oversized).is_err());
    assert_eq!(oversized, before);
    let mut invalid_balance = json!({"stones":"invalid","flags":{}});
    escrow::reserve(
        &state,
        &mut invalid_balance,
        &[json!({"id":"linh_thach","n":1})],
    )
    .unwrap();
    let before = invalid_balance.clone();
    assert!(escrow::drain(&state, &mut invalid_balance).is_err());
    assert_eq!(invalid_balance, before);
}

#[test]
fn old_unpublished_tables_keep_their_receipts_when_a_new_award_prunes_history() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let old = target - RETAIN - 1;
    let protected = BTreeSet::from([old, target]);
    let table = |id| Closed {
        ends: period_end("boss", id),
        rows: vec![],
        paid: false,
        forfeited: BTreeSet::new(),
    };
    let mut save = json!({"stones":0,"bag":{},"bound":{},"flags":{}});
    assert!(deliver(
        &state,
        &mut save,
        "boss",
        old,
        &table(old),
        1,
        true,
        now,
        &protected
    )
    .unwrap());
    assert!(deliver(
        &state,
        &mut save,
        "boss",
        target,
        &table(target),
        1,
        true,
        now,
        &protected
    )
    .unwrap());
    assert!(paid(&save, "boss", old));
    assert!(paid(&save, "boss", target));
    let before = save.clone();
    assert!(!deliver(
        &state,
        &mut save,
        "boss",
        old,
        &table(old),
        1,
        true,
        now,
        &protected
    )
    .unwrap());
    assert_eq!(save, before);
}

#[tokio::test]
async fn bounded_unpaid_backlog_retries_existing_tables_when_new_freeze_is_blocked() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let id = competitor(&state, "ranking-bounded-retry", "boss", 1.0, time);
    state.try_save_accounts().unwrap();
    let mut book = Book::default();
    for old in target - 16..target - 8 {
        book.boards.entry("boss".into()).or_default().insert(
            old,
            Closed {
                ends: period_end("boss", old),
                rows: vec![Standing {
                    id: id.clone(),
                    name: "ranking-bounded-retry".into(),
                    score: 1.0,
                    wins: 0,
                    champions: 0,
                }],
                paid: false,
                forfeited: BTreeSet::new(),
            },
        );
    }
    state
        .save_runtime_document(DOCUMENT, &serde_json::to_value(book).unwrap())
        .unwrap();
    assert!(prepare(&state, state.runtime_document(DOCUMENT), now, false).is_err());
    tick(&state, now).await;
    assert_eq!(saved(&state, &id)["stones"], 8000);
    tick(&state, now + 1).await;
    let received = saved(&state, &id);
    assert_eq!(received["stones"], 9000);
    assert!(paid(&received, "boss", target));
    assert!(
        received["flags"]["svRankingPaid"]["boss"]
            .as_object()
            .unwrap()
            .len()
            <= RETAIN as usize + MAX_PENDING_TABLES
    );
    tick(&state, now + 2).await;
    assert_eq!(saved(&state, &id), received);
}

#[tokio::test]
async fn deferred_disconnect_owns_its_save_until_both_award_and_escrow_drain_can_run() {
    let state = test_support::state();
    let time = at("2026-11-29T21:00:00+07:00");
    let now = period("boss", time).unwrap().ends + GRACE;
    let target = period("boss", time).unwrap().id;
    let id = competitor(&state, "ranking-deferred-owner", "boss", 1.0, time);
    state.accounts.get_mut(&id).unwrap().save["bag"] = full_bag_without_prizes(&state);
    state.try_save_accounts().unwrap();
    let mut retained = test_support::player(&state);
    retained.id = id.clone();
    retained.user_id = id.clone();
    retained.save = saved(&state, &id);
    retained.appearance = state.accounts.get(&id).unwrap().appearance.clone();
    let room = state.get_or_create_room("tan_vien", 1);
    {
        let mut room = room.write().await;
        room.formation_disconnects.insert(id.clone(), retained);
        room.social_runtime
            .insert("__combat_commit_pending".into(), json!(true));
    }
    assert!(!state.active_sessions.contains_key(&id));
    assert!(!state.online_users.contains_key(&id));
    tick(&state, now).await;
    assert!(!paid(&saved(&state, &id), "boss", target));
    {
        let mut room = room.write().await;
        room.social_runtime.remove("__combat_commit_pending");
        let mut player = room.formation_disconnects.remove(&id).unwrap();
        state
            .transact_player_state(&mut player, |_| (json!({"ok":true}), true))
            .unwrap();
    }
    tick(&state, now + 1).await;
    assert!(paid(&saved(&state, &id), "boss", target));
    assert!(escrow::pending(&saved(&state, &id)));
    let mut retained = test_support::player(&state);
    retained.id = id.clone();
    retained.user_id = id.clone();
    retained.appearance = state.accounts.get(&id).unwrap().appearance.clone();
    retained.save = saved(&state, &id);
    retained.save["bag"] = json!({});
    state
        .transact_player_state(&mut retained, |_| (json!({"ok":true}), true))
        .unwrap();
    room.write()
        .await
        .formation_disconnects
        .insert(id.clone(), retained);
    tick(&state, now + 2).await;
    assert_eq!(bag_item_count(&saved(&state, &id), "tong_ngoc_y"), 0);
    assert!(escrow::pending(&saved(&state, &id)));
    {
        let mut room = room.write().await;
        let mut player = room.formation_disconnects.remove(&id).unwrap();
        state
            .transact_player_state(&mut player, |_| (json!({"ok":true}), true))
            .unwrap();
    }
    tick(&state, now + 3).await;
    let received = saved(&state, &id);
    assert_eq!(bag_item_count(&received, "tong_ngoc_y"), 1);
    assert_eq!(received["stones"], 1000);
    assert!(!escrow::pending(&received));
    tick(&state, now + 4).await;
    assert_eq!(saved(&state, &id), received);
}
