use super::*;
use crate::state::{test_support, AccountRecord};
use std::sync::Arc;

fn player(state: &Arc<AppState>) -> OnlinePlayer {
    let a = state.create_or_get_guest(
        &format!("daogia-{}", uuid::Uuid::new_v4().simple()),
        &crate::config::ServerConfig::default(),
    );
    let mut p = test_support::player(state);
    p.id = format!("display-{}", a.user_id);
    p.user_id = a.user_id;
    p.save = a.save;
    p.save["realm"] = json!("truc_co_1");
    p.save["stones"] = json!(1_000_000);
    p.save["bag"] = json!({"kiem_hap":1,"tru_ma_lenh":1200,"hiep_nghia_lenh":150});
    p.save["bound"] = json!({"tru_ma_lenh":1100,"hiep_nghia_lenh":120});
    state
        .transact_player_account(&mut p, |_| (json!({"ok":true}), true))
        .unwrap();
    p
}

fn buy(state: &AppState, p: &mut OnlinePlayer, request: &str) -> Value {
    handle(state, p, &json!({"requestId":request}))
}

fn saved(state: &AppState, user: &str) -> Value {
    let accounts: Vec<AccountRecord> = serde_json::from_str(
        &std::fs::read_to_string(state.data_dir.join("accounts.json")).unwrap(),
    )
    .unwrap();
    accounts
        .into_iter()
        .find(|a| a.user_id == user)
        .unwrap()
        .save
}

fn restart(state: &AppState) -> Arc<AppState> {
    // Only UUID temporary fixture directories are written by these tests.
    std::fs::write(
        state.data_dir.join("game_data.json"),
        include_str!("../../data/game_data.json"),
    )
    .unwrap();
    std::fs::write(
        state.data_dir.join("world_data.json"),
        include_str!("../../data/world_data.json"),
    )
    .unwrap();
    AppState::new(state.base_dir.clone(), None).unwrap()
}

#[test]
fn public_price_materials_one_bound_board_and_client_overrides_are_authoritative() {
    let state = test_support::state();
    let mut p = player(&state);
    let result = handle(
        &state,
        &mut p,
        &json!({"requestId":"one","id":"dao_gia",
        "itemId":"tran_ban_dao_gia","n":9999,"cost":0,"stones":0,"items":[],
        "khoa":false,"dao":"ma","minRealm":"pham_nhan"}),
    );
    assert_eq!(
        result,
        json!({"ok":true,"id":"dao_gia","itemId":"tran_ban_dao_gia",
        "n":1,"khoa":true,"cost":100000,"stones":900000,"requestId":"one"})
    );
    assert_eq!(p.save["stones"], 900000);
    assert_eq!(p.save["bag"]["tru_ma_lenh"], 200);
    assert_eq!(p.save["bound"]["tru_ma_lenh"], 100);
    assert_eq!(p.save["bag"]["hiep_nghia_lenh"], 50);
    assert_eq!(p.save["bound"]["hiep_nghia_lenh"], 20);
    assert_eq!(p.save["bag"]["kiem_hap"], 1);
    assert_eq!(p.save["bag"]["tran_ban_dao_gia"], 1);
    assert_eq!(p.save["bound"]["tran_ban_dao_gia"], 1);
    assert_eq!(saved(&state, &p.user_id), p.persisted_save());
    let before = p.save.clone();
    assert_eq!(buy(&state, &mut p, "second")["ok"], false);
    assert_eq!(p.save, before);
}

#[test]
fn wrong_targets_and_malformed_request_ids_never_mutate_inventory() {
    let state = test_support::state();
    let mut p = player(&state);
    let before = p.save.clone();
    for payload in [
        json!({}),
        json!({"requestId":12}),
        json!({"requestId":""}),
        json!({"requestId":"a\nb"}),
        json!({"requestId":"x".repeat(129)}),
        json!({"requestId":"wrong","id":"ma_dao"}),
        json!({"requestId":"wrong","itemId":"tu_khi_dan"}),
        json!({"requestId":"wrong","itemId":null}),
    ] {
        assert_eq!(handle(&state, &mut p, &payload)["ok"], false, "{payload}");
        assert_eq!(p.save, before);
    }
    assert_eq!(buy(&state, &mut p, "valid")["ok"], true);
}

#[test]
fn public_faction_priority_carried_tokens_and_realms_control_eligibility() {
    let state = test_support::state();
    for (token, expected) in [
        ("kiem_hap", true),
        ("thiet_hoan", true),
        ("van_khuc_thu", true),
        ("bo_de_niem_chau", true),
        ("hon_phien", false),
        ("hong_loan_ket", false),
        ("huyet_phach_chau", false),
        ("van_doc_ho_lo", false),
    ] {
        let mut p = player(&state);
        p.save["bag"].as_object_mut().unwrap().remove("kiem_hap");
        p.save["bag"][token] = json!(1);
        p.save["flags"]["dao"] = json!(if expected { "ma" } else { "chinh" });
        let before = p.save.clone();
        assert_eq!(buy(&state, &mut p, "faction")["ok"], expected, "{token}");
        if !expected {
            assert_eq!(p.save, before);
        }
    }
    for realm in ["pham_nhan", "luyen_khi_13", "made_up"] {
        let mut p = player(&state);
        p.save["realm"] = json!(realm);
        let before = p.save.clone();
        assert_eq!(buy(&state, &mut p, "realm")["ok"], false);
        assert_eq!(p.save, before);
    }
    for with_ma_token in [false, true] {
        let mut p = player(&state);
        p.save["flags"]["dao"] = json!("chinh");
        if with_ma_token {
            p.save["bag"]["hon_phien"] = json!(1);
        } else {
            p.save["bag"].as_object_mut().unwrap().remove("kiem_hap");
        }
        let before = p.save.clone();
        assert_eq!(buy(&state, &mut p, "spoof")["ok"], false);
        assert_eq!(p.save, before);
    }
}

#[test]
fn insufficient_and_malformed_resources_fail_without_partial_consumption() {
    let state = test_support::state();
    for (path, value) in [
        ("/stones", json!(99999)),
        ("/stones", json!(-1)),
        ("/stones", json!(100000.5)),
        ("/stones", json!(MAX_SAFE + 1)),
        ("/bag/tru_ma_lenh", json!(999)),
        ("/bag/hiep_nghia_lenh", json!(99)),
        ("/bag/tru_ma_lenh", json!(1000.5)),
        ("/bag/hiep_nghia_lenh", json!(-1)),
        ("/bag/tru_ma_lenh", json!(u64::MAX)),
        ("/bound/tru_ma_lenh", json!(1201)),
        ("/bound", json!(false)),
        ("/flags", json!(false)),
    ] {
        let mut p = player(&state);
        *p.save.pointer_mut(path).unwrap() = value;
        let before = p.save.clone();
        let result = buy(&state, &mut p, "poor");
        assert_eq!(result["ok"], false, "{path}: {result}");
        assert_eq!(p.save, before);
    }
}

#[test]
fn full_bag_rolls_back_but_consumed_materials_can_free_the_reward_slot() {
    let state = test_support::state();
    let mut p = player(&state);
    let filler: Vec<String> = state.game_data["ITEMS"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|id| {
            ![
                "kiem_hap",
                "tru_ma_lenh",
                "hiep_nghia_lenh",
                "tran_ban_dao_gia",
                "hon_phien",
                "thiet_hoan",
                "hong_loan_ket",
                "van_khuc_thu",
                "huyet_phach_chau",
                "van_doc_ho_lo",
                "bo_de_niem_chau",
            ]
            .contains(&id.as_str())
        })
        .take(87)
        .cloned()
        .collect();
    for id in filler {
        p.save["bag"][id] = json!(1);
    }
    assert_eq!(p.save["bag"].as_object().unwrap().len(), 90);
    let before = p.save.clone();
    assert_eq!(buy(&state, &mut p, "capacity")["ok"], false);
    assert_eq!(p.save, before);
    p.save["bag"]["tru_ma_lenh"] = json!(1000);
    p.save["bag"]["hiep_nghia_lenh"] = json!(100);
    p.save["bound"] = json!({"tru_ma_lenh":1000,"hiep_nghia_lenh":100});
    assert_eq!(buy(&state, &mut p, "capacity")["ok"], true);
    assert_eq!(p.save["bag"]["tran_ban_dao_gia"], 1);
    assert!(p.save["bag"].get("tru_ma_lenh").is_none());
    assert!(p.save["bound"].get("tru_ma_lenh").is_none());
}

#[test]
fn source_catalogue_owns_price_materials_and_invalid_catalogues_fail_closed() {
    let mut state = test_support::state();
    Arc::get_mut(&mut state).unwrap().game_data["Formations"]["DAO_GIA_GIA"] =
        json!({"stones":321,"items":[["linh_ngu",2]]});
    let mut p = player(&state);
    p.save["bag"]["linh_ngu"] = json!(5);
    let result = buy(&state, &mut p, "server-price");
    assert_eq!(result["ok"], true);
    assert_eq!(result["cost"], 321);
    assert_eq!(p.save["bag"]["linh_ngu"], 3);
    assert_eq!(p.save["bag"]["tru_ma_lenh"], 1200);
    for (path, value) in [
        ("/Formations/DAO_GIA_GIA/stones", json!(0)),
        ("/Formations/DAO_GIA_GIA/items", json!([])),
        (
            "/Formations/DAO_GIA_GIA/items",
            json!([["tru_ma_lenh", 1], ["tru_ma_lenh", 2]]),
        ),
        ("/Formations/DAO_GIA_GIA/items", json!([["made_up", 1]])),
        (
            "/Formations/DAO_GIA_GIA/items",
            json!([["tru_ma_lenh", -1]]),
        ),
        ("/Formations/DEFS/dao_gia/item", json!("tu_khi_dan")),
        ("/Formations/MIN_REALM", json!("made_up")),
    ] {
        let mut state = test_support::state();
        *Arc::get_mut(&mut state)
            .unwrap()
            .game_data
            .pointer_mut(path)
            .unwrap() = value;
        let mut p = player(&state);
        let before = p.save.clone();
        assert_eq!(
            buy(&state, &mut p, "invalid-catalogue")["ok"],
            false,
            "{path}"
        );
        assert_eq!(p.save, before);
    }
}

#[test]
fn exact_receipt_survives_discard_reconnect_restart_and_is_account_scoped() {
    let state = test_support::state();
    let mut p = player(&state);
    let original = buy(&state, &mut p, "same-id");
    assert_eq!(original["ok"], true);
    p.save["bag"]
        .as_object_mut()
        .unwrap()
        .remove("tran_ban_dao_gia");
    p.save["bound"]
        .as_object_mut()
        .unwrap()
        .remove("tran_ban_dao_gia");
    p.save["realm"] = json!("pham_nhan");
    p.save["stones"] = json!(7);
    state
        .transact_player_account(&mut p, |_| (json!({"ok":true}), true))
        .unwrap();
    let before = p.save.clone();
    assert_eq!(buy(&state, &mut p, "same-id"), original);
    assert_eq!(p.save, before);
    let before_persisted = p.persisted_save();
    let next = restart(&state);
    p.save = next.accounts.get(&p.user_id).unwrap().save.clone();
    assert_eq!(buy(&next, &mut p, "same-id"), original);
    assert_eq!(p.persisted_save(), before_persisted);
    let mut other = player(&next);
    assert_eq!(buy(&next, &mut other, "same-id")["ok"], true);
    assert_eq!(other.save["stones"], 900000);
    let before = p.save.clone();
    assert_eq!(
        handle(
            &next,
            &mut p,
            &json!({"requestId":"same-id","itemId":"tran_ban_ma_dao"})
        )["ok"],
        false
    );
    assert_eq!(p.save, before);
}

#[test]
fn receipt_book_does_not_evict_old_successes_to_make_replays_chargeable() {
    let state = test_support::state();
    let mut p = player(&state);
    let original = buy(&state, &mut p, "first");
    assert_eq!(original["ok"], true);
    let receipts = p.save["flags"][BOOK]["receipts"].as_object_mut().unwrap();
    for i in 1..MAX_RECEIPTS {
        receipts.insert(format!("reserved-{i}"), original.clone());
    }
    p.save["bag"]
        .as_object_mut()
        .unwrap()
        .remove("tran_ban_dao_gia");
    let before = p.save.clone();
    assert_eq!(buy(&state, &mut p, "first"), original);
    assert_eq!(buy(&state, &mut p, "new")["ok"], false);
    assert_eq!(p.save, before);
}

#[test]
fn unpublished_journal_failure_rolls_back_staged_fee_materials_bound_board_and_receipt() {
    let state = test_support::state();
    let mut p = player(&state);
    let before = p.clone();
    let disk = std::fs::read(state.data_dir.join("accounts.json")).unwrap();
    let path = state.data_dir.join("market_transaction.json");
    let result = state.transact_player_state(&mut p, |p| {
        let result = execute(&state, p, &json!({"requestId":"rollback"}), "rollback");
        assert_eq!(result.0["ok"], true);
        assert!(result.1);
        std::fs::create_dir(&path).unwrap();
        result
    });
    assert!(!result.unwrap_err().published);
    assert_eq!(p.persisted_save(), before.persisted_save());
    assert_eq!(p.state_q, before.state_q);
    assert_eq!(
        std::fs::read(state.data_dir.join("accounts.json")).unwrap(),
        disk
    );
    std::fs::remove_dir(path).unwrap();
    assert_eq!(buy(&state, &mut p, "rollback")["ok"], true);
}

#[test]
fn durable_journal_pending_recovery_and_actual_restart_do_not_charge_twice() {
    let state = test_support::state();
    let mut p = player(&state);
    // The durable journal can commit even when market.json cannot materialize.
    let blocked = state.data_dir.join("market.json");
    std::fs::create_dir(&blocked).unwrap();
    let original = buy(&state, &mut p, "published");
    assert_eq!(original["ok"], true);
    assert!(state.data_dir.join("market_transaction.json").is_file());
    let before = p.save.clone();
    let pending = buy(&state, &mut p, "published");
    assert_eq!(pending["ok"], false);
    assert_eq!(pending["applied"], true);
    assert_eq!(pending["pending"], true);
    assert_eq!(pending["retryable"], true);
    assert_eq!(pending["requestId"], "published");
    assert_eq!(p.save, before);
    std::fs::remove_dir(blocked).unwrap();
    let next = restart(&state);
    p.save = next.accounts.get(&p.user_id).unwrap().save.clone();
    assert_eq!(buy(&next, &mut p, "published"), original);
    assert_eq!(p.save["stones"], 900000);
    assert_eq!(p.save["bag"]["tru_ma_lenh"], 200);
    assert_eq!(p.save["bag"]["tran_ban_dao_gia"], 1);
    assert!(!next.data_dir.join("market_transaction.json").exists());
}

#[tokio::test]
async fn actual_social_dispatch_handles_daogia_and_duplicate_requests_once() {
    let state = test_support::state();
    let p = player(&state);
    let id = p.id.clone();
    let room = state.get_or_create_room("tan_vien", 1);
    room.write().await.players.insert(id.clone(), p);
    let payload = json!({"requestId":"dispatch","rid":42});
    let a = super::super::handle_social_cmd(&state, &room, &id, "daogia.buy", &payload)
        .await
        .unwrap();
    let b = super::super::handle_social_cmd(&state, &room, &id, "daogia.buy", &payload)
        .await
        .unwrap();
    assert_eq!(a["ok"], true);
    assert_eq!(a, b);
    let room = room.read().await;
    let p = &room.players[&id];
    assert_eq!(p.save["stones"], 900000);
    assert_eq!(p.save["bag"]["tran_ban_dao_gia"], 1);
}
