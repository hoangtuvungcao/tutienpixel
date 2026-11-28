use super::*;
use crate::state::{test_support, SectRecord};

fn guild() -> SectRecord {
    SectRecord {
        id: "atomic-guild".into(),
        ten: "Atomic guild".into(),
        phe: "chinh_dao".into(),
        chu_id: "test-player".into(),
        chu_ten: "Test".into(),
        cap: 1,
        quy: 100,
        thong_bao: String::new(),
        co: json!({}),
        thanh_vien: vec![],
        don_xin: vec![],
    }
}
fn credits(stones: i64) -> Value {
    json!([{"sectId":"atomic-guild","receipt":"tmc:atomic-match","stones":stones,
        "tmc":{"diem":3,"thang":1,"hoa":0,"thua":0}}])
}

#[test]
fn combat_offline_rift_inbox_merges_before_stale_formation_without_losing_newer_progress() {
    let old = json!({"id":"linh_thach","n":100,"event":"vn:old"});
    let row = json!({"id":"linh_thach","n":300,"event":"vn:new"});
    let mut save = json!({"stones":900,"bag":{"new-loot":7},
        "flags":{"quest":13,"vetnutOwned":{"old":old},"vetnutClaimed":{"old":true},
            "active_formation":{"formation":{"formationId":"new-core"}}}});
    let before = save.clone();
    let patch = json!({"vetnutOwned":{"old":old,"boss-top3":row},
        "formationExpectedId":"old-core"});
    apply_offline_combat_patch(&mut save, &patch).unwrap();
    assert_eq!(save["flags"]["vetnutOwned"]["boss-top3"], row);
    let after = save.clone();
    apply_offline_combat_patch(&mut save, &patch).unwrap();
    assert_eq!(save, after);
    save["flags"]["vetnutOwned"]
        .as_object_mut()
        .unwrap()
        .remove("boss-top3");
    assert_eq!(save, before);
}

#[test]
fn combat_offline_rift_inbox_rejects_conflicts_and_bad_batches_without_partial_merge() {
    let row = json!({"id":"linh_thach","n":100,"event":"vn:old"});
    let original = json!({"stones":900,"flags":{"quest":13,"vetnutOwned":{"old":row},
        "vetnutClaimed":{"old":true}}});
    for bad in [
        json!({"vetnutOwned":null}),
        json!({"vetnutOwned":{"fresh":{"id":"linh_thach","n":300,"event":"vn:new"},
            "old":{"id":"linh_thach","n":200,"event":"vn:old"}}}),
        json!({"vetnutOwned":{"fresh":{"id":"linh_thach","n":0,"event":"vn:new"}}}),
        json!({"vetnutOwned":{"fresh":{"id":"linh_thach","n":1.5,"event":"vn:new"}}}),
        json!({"vetnutOwned":{"fresh":{"id":"linh_thach","n":9_007_199_254_740_992i64,"event":"vn:new"}}}),
        json!({"vetnutOwned":{"fresh":{"id":"","n":1,"event":"vn:new"}}}),
        json!({"vetnutOwned":{"fresh":{"id":"linh_thach","n":1,"event":""}}}),
    ] {
        let mut save = original.clone();
        assert!(apply_offline_combat_patch(&mut save, &bad).is_err());
        assert_eq!(save, original);
    }
    let patch = json!({"vetnutOwned":{"fresh":{"id":"linh_thach","n":300,"event":"vn:new"}}});
    for mut malformed in [json!({"flags":[]}), json!({"flags":{"vetnutOwned":false}})] {
        let before = malformed.clone();
        assert!(apply_offline_combat_patch(&mut malformed, &patch).is_err());
        assert_eq!(malformed, before);
    }
    let mut fresh = json!({"stones":5});
    apply_offline_combat_patch(&mut fresh, &patch).unwrap();
    assert_eq!(fresh["stones"], 5);
    assert_eq!(fresh["flags"]["vetnutOwned"]["fresh"]["n"], 300);
}

#[test]
fn combat_activity_guild_points_accept_three_rounds_plus_match_bonus_only() {
    let mut valid = credits(10_000);
    valid[0]["tmc"]["diem"] = json!(5);
    let mut sects = vec![guild()];
    activity_transaction::apply_sect_credits(&mut sects, Some(&valid)).unwrap();
    assert_eq!(sects[0].co["tmc"]["diem"], 5);
    assert_eq!(sects[0].quy, 10_100);
    let mut invalid = credits(10_000);
    invalid[0]["tmc"]["diem"] = json!(6);
    let mut untouched = vec![guild()];
    assert!(activity_transaction::apply_sect_credits(&mut untouched, Some(&invalid)).is_err());
    assert_eq!(untouched[0].quy, 100);
    assert!(untouched[0].co["combatRewardReceipts"]["tmc:atomic-match"].is_null());
}
fn journal(draft: &mut CombatDraft, expected: u64) {
    let next = expected + 1;
    draft.room.social_runtime.insert(
        "__combat_activity_revision_guard".into(),
        json!({"id":"atomic-match","revision":expected}),
    );
    draft.room.social_runtime.insert(
        "__combat_activity_document".into(),
        json!({"key":"combat_atomic_match","expectedRevision":expected,
            "value":{"id":"atomic-match","revision":next,"loot":[{"owner":"test-player"}]}}),
    );
    draft.room.players.get_mut("test-player").unwrap().save["svActivity"] =
        json!({"id":"atomic-match","revision":next});
}
fn player(
    state: &Arc<AppState>,
    room: &mut MapRoom,
) -> tokio::sync::mpsc::UnboundedReceiver<String> {
    let mut player = test_support::player(state);
    player.map_id = room.map_id.clone();
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    player.tx = tx;
    enroll_combat_player(state, &player);
    room.players.insert(player.id.clone(), player);
    rx
}

#[tokio::test]
async fn combat_rift_owner_index_is_atomic_immutable_and_independent_of_activity_pointer() {
    let state = test_support::state();
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let mut room = arc.write().await;
    let mut rx = player(&state, &mut room);
    let before = room.players["test-player"].persisted_save();
    let key = activity_transaction::vetnut_inbox_key("test-player");
    let row = json!({"id":"linh_thach","n":300,"event":"vn:atomic"});
    let batch = json!({"test-player":{"vetnutOwned":{"boss-top-1":row}}});
    for fail in [true, false] {
        test_support::fail_writes(&state, fail);
        let mut draft = CombatDraft::new(&room);
        journal(&mut draft, 0);
        draft
            .room
            .social_runtime
            .insert("__combat_vetnut_inboxes".into(), batch.clone());
        send_to_player(
            &draft.room.players["test-player"],
            &json!({"op":"inbox-commit"}),
        );
        assert_eq!(draft.publish(&state, &mut room, "test.rift-inbox"), !fail);
        if fail {
            assert!(state.runtime_document(&key).is_none());
            assert!(state.runtime_document("combat_atomic_match").is_none());
            assert_eq!(room.players["test-player"].persisted_save(), before);
            assert!(rx.try_recv().is_err());
        }
    }
    assert_eq!(
        state.runtime_document(&key).unwrap()["vetnutOwned"]["boss-top-1"],
        row
    );
    assert!(rx.try_recv().is_ok());
    assert!(rx.try_recv().is_err());
    let restarted = test_support::restart(&state);
    let mut save = json!({"stones":999,"bag":{"fresh":7},"svActivity":{"id":"new-activity"},
        "flags":{"quest":42,"vetnutClaimed":{"old":true},
            "vetnutOwned":{"old":{"id":"linh_thach","n":100,"event":"vn:old"}}}});
    let original = save.clone();
    recover_vetnut_owned(&restarted, &mut save, "test-player").unwrap();
    assert_eq!(save["flags"]["vetnutOwned"]["boss-top-1"], row);
    let hydrated = save.clone();
    recover_vetnut_owned(&restarted, &mut save, "test-player").unwrap();
    assert_eq!(save, hydrated);
    save["flags"]["vetnutOwned"]
        .as_object_mut()
        .unwrap()
        .remove("boss-top-1");
    assert_eq!(save, original);
    let mut replay = CombatDraft::new(&room);
    replay
        .room
        .social_runtime
        .insert("__combat_vetnut_inboxes".into(), batch);
    assert!(replay.publish(&restarted, &mut room, "test.rift-inbox-replay"));
    for bad in [
        json!({"test-player":{"vetnutOwned":{"fresh":{"id":"linh_thach","n":100,"event":"vn:atomic"},
            "boss-top-1":{"id":"linh_thach","n":301,"event":"vn:atomic"}}}}),
        json!({"missing-owner":{"vetnutOwned":{"fresh":row}}}),
        json!({"test-player":{"vetnutOwned":null}}),
    ] {
        let before = room.players["test-player"].persisted_save();
        let mut draft = CombatDraft::new(&room);
        journal(&mut draft, 1);
        draft
            .room
            .social_runtime
            .insert("__combat_vetnut_inboxes".into(), bad);
        assert!(!draft.publish(&restarted, &mut room, "test.rift-inbox-invalid"));
        assert_eq!(room.players["test-player"].persisted_save(), before);
        assert_eq!(
            restarted.runtime_document("combat_atomic_match").unwrap()["revision"],
            1
        );
        let inbox = restarted.runtime_document(&key).unwrap();
        assert_eq!(inbox["vetnutOwned"]["boss-top-1"], row);
        assert!(inbox["vetnutOwned"]["fresh"].is_null());
    }
    let mut conflicting = hydrated;
    conflicting["flags"]["vetnutOwned"]["boss-top-1"]["n"] = json!(301);
    let before = conflicting.clone();
    assert!(recover_vetnut_owned(&restarted, &mut conflicting, "test-player").is_err());
    assert_eq!(conflicting, before);
}

#[tokio::test]
async fn combat_activity_player_guild_and_journal_rollback_retry_restart_together() {
    let state = test_support::state();
    state.sects.insert("atomic-guild".into(), guild());
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let mut room = arc.write().await;
    let mut rx = player(&state, &mut room);
    let before = room.players["test-player"].persisted_save();
    for fail in [true, false] {
        test_support::fail_writes(&state, fail);
        let mut draft = CombatDraft::new(&room);
        journal(&mut draft, 0);
        draft.room.players.get_mut("test-player").unwrap().save["stones"] = json!(1_234);
        draft
            .room
            .social_runtime
            .insert("__combat_sect_credits".into(), credits(10_000));
        send_to_player(
            &draft.room.players["test-player"],
            &json!({"op":"atomic-reward"}),
        );
        assert_eq!(
            draft.publish(&state, &mut room, "test.atomic-settlement"),
            !fail
        );
        if fail {
            assert_eq!(room.players["test-player"].persisted_save(), before);
            assert_eq!(state.sects.get("atomic-guild").unwrap().quy, 100);
            assert!(state.runtime_document("combat_atomic_match").is_none());
            assert!(rx.try_recv().is_err());
        }
    }
    assert_eq!(
        serde_json::from_str::<Value>(&rx.try_recv().unwrap()).unwrap()["op"],
        "atomic-reward"
    );
    assert!(rx.try_recv().is_err());
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get("test-player").unwrap().save["stones"],
        1_234
    );
    assert_eq!(
        restarted.runtime_document("combat_atomic_match").unwrap()["revision"],
        1
    );
    assert_eq!(restarted.sects.get("atomic-guild").unwrap().quy, 10_100);
    assert_eq!(
        restarted.sects.get("atomic-guild").unwrap().co["tmc"]["thang"],
        1
    );
    let mut replay = CombatDraft::new(&room);
    replay
        .room
        .social_runtime
        .insert("__combat_sect_credits".into(), credits(10_000));
    assert!(replay.publish(&restarted, &mut room, "test.guild-replay"));
    assert_eq!(restarted.sects.get("atomic-guild").unwrap().quy, 10_100);
    assert_eq!(
        restarted.sects.get("atomic-guild").unwrap().co["tmc"]["thang"],
        1
    );
}

#[tokio::test]
async fn combat_activity_canonical_cas_survives_all_account_witnesses_replacement() {
    let state = test_support::state();
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let mut room = arc.write().await;
    let mut rx = player(&state, &mut room);
    let mut first = CombatDraft::new(&room);
    journal(&mut first, 0);
    assert!(first.publish(&state, &mut room, "test.first-revision"));
    state
        .transact_player_state(room.players.get_mut("test-player").unwrap(), |p| {
            p.save["svActivity"] = json!({"id":"new-activity","revision":1});
            (json!({"ok":true}), true)
        })
        .unwrap();
    let before = room.players["test-player"].persisted_save();
    let mut stale = CombatDraft::new(&room);
    journal(&mut stale, 0);
    stale.room.players.get_mut("test-player").unwrap().save["stones"] = json!(9_999);
    send_to_player(
        &stale.room.players["test-player"],
        &json!({"op":"stale-reward"}),
    );
    assert!(!stale.publish(&state, &mut room, "test.stale-no-witness"));
    assert_eq!(room.players["test-player"].persisted_save(), before);
    assert_eq!(
        state.runtime_document("combat_atomic_match").unwrap()["revision"],
        1
    );
    assert!(rx.try_recv().is_err());
    let mut current = CombatDraft::new(&room);
    journal(&mut current, 1);
    assert!(current.publish(&state, &mut room, "test.next-revision"));
    assert_eq!(
        state.runtime_document("combat_atomic_match").unwrap()["revision"],
        2
    );
}

#[tokio::test]
async fn combat_activity_missing_account_or_bad_guild_batch_never_partially_publishes() {
    let state = test_support::state();
    state.sects.insert("atomic-guild".into(), guild());
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let mut room = arc.write().await;
    let mut rx = player(&state, &mut room);
    let before = room.players["test-player"].persisted_save();
    let mut bad = credits(10_000);
    let mut second = credits(-1)[0].clone();
    second["receipt"] = json!("tmc:invalid");
    bad.as_array_mut().unwrap().push(second);
    let mut draft = CombatDraft::new(&room);
    journal(&mut draft, 0);
    draft
        .room
        .social_runtime
        .insert("__combat_sect_credits".into(), bad);
    send_to_player(
        &draft.room.players["test-player"],
        &json!({"op":"must-not-leak"}),
    );
    assert!(!draft.publish(&state, &mut room, "test.bad-guild-batch"));
    assert_eq!(room.players["test-player"].persisted_save(), before);
    assert_eq!(state.sects.get("atomic-guild").unwrap().quy, 100);
    assert!(state.runtime_document("combat_atomic_match").is_none());
    assert!(rx.try_recv().is_err());
    let mut missing = CombatDraft::new(&room);
    missing.room.social_runtime.insert(
        "__combat_offline_saves".into(),
        json!({"deleted-account":{}}),
    );
    assert!(!missing.publish(&state, &mut room, "test.missing-offline-account"));
    assert_eq!(room.players["test-player"].persisted_save(), before);
}

#[tokio::test]
async fn combat_activity_busy_guild_lock_discards_draft_and_later_retry_credits_once() {
    let state = test_support::state();
    state.sects.insert("atomic-guild".into(), guild());
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let mut room = arc.write().await;
    let mut rx = player(&state, &mut room);
    let guard = state.market_lock.lock().await;
    let mut draft = CombatDraft::new(&room);
    draft
        .room
        .social_runtime
        .insert("__combat_sect_credits".into(), credits(10_000));
    send_to_player(&draft.room.players["test-player"], &json!({"op":"busy"}));
    assert!(!draft.publish(&state, &mut room, "test.market-busy"));
    assert_eq!(state.sects.get("atomic-guild").unwrap().quy, 100);
    assert!(rx.try_recv().is_err());
    drop(guard);
    let mut retry = CombatDraft::new(&room);
    retry
        .room
        .social_runtime
        .insert("__combat_sect_credits".into(), credits(10_000));
    assert!(retry.publish(&state, &mut room, "test.market-free"));
    assert_eq!(state.sects.get("atomic-guild").unwrap().quy, 10_100);
}

#[test]
fn combat_activity_revision_guard_rejects_a_fresher_account_and_malformed_journal() {
    let state = test_support::state();
    let saves = HashMap::from([(
        "offline".into(),
        json!({"svActivity":{"id":"m","revision":4}}),
    )]);
    assert!(
        activity_transaction::validate_revision(&saves, Some(&json!({"id":"m","revision":3})))
            .is_err()
    );
    assert!(
        activity_transaction::validate_revision(&saves, Some(&json!({"id":"m","revision":4})))
            .is_ok()
    );
    for staged in [
        json!({"key":"m","expectedRevision":0,"value":{"id":"m","revision":0}}),
        json!({"key":"m","expectedRevision":3,"value":{"id":"m","revision":4}}),
    ] {
        assert!(activity_transaction::prepare_document(&state, Some(&staged), None).is_err());
    }
}
