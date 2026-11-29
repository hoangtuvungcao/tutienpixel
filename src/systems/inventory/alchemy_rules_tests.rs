use super::*;
use crate::state::test_support;
use crate::systems::inventory::tests::{call, fixture};

fn player(state: &std::sync::Arc<AppState>, bag: Value) -> OnlinePlayer {
    let mut player = test_support::player(state);
    player.x = 528.0;
    player.y = 368.0;
    player.save["realm"] = json!("truc_co_1");
    player.save["stage"] = json!(24);
    player.save["bag"] = bag;
    player.save["bound"] = json!({});
    player
}

#[test]
fn foundation_recipe_consumes_higher_core_and_creates_bound_pill() {
    let state = test_support::state();
    let mut player = player(
        &state,
        json!({"truc_co_thao":100,"dia_linh_qua":60,
        "yeu_dan_cap_4":1,"yeu_dan_cap_6":1}),
    );
    let result = brew(&state, &mut player, "truc_co_dan", 2, || {
        panic!("certain recipe must not roll")
    });
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(result["n"], 2);
    assert_eq!(player.save["bag"], json!({"truc_co_dan":2}));
    assert_eq!(player.save["bound"]["truc_co_dan"], 2);
}

#[test]
fn fusion_uses_free_fragments_first_and_ignores_binding_of_catalyst() {
    let state = test_support::state();
    let mut player = player(&state, json!({"manh_yeu_dan_cap_3":6,"bao_menh_phu":3}));
    player.save["bound"] = json!({"manh_yeu_dan_cap_3":3,"bao_menh_phu":3});
    let result = brew(&state, &mut player, "ghep_yeu_dan_phu", 1, || {
        panic!("protected fusion must not roll")
    });
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(
        result["bound"], 0,
        "catalyst binding never binds the output"
    );
    assert_eq!(
        player.save["bag"],
        json!({"manh_yeu_dan_cap_3":3,"yeu_dan_cap_3":1})
    );
    assert_eq!(player.save["bound"]["manh_yeu_dan_cap_3"], 3);
    assert_eq!(
        brew(&state, &mut player, "ghep_yeu_dan", 1, || 0.699999)["success"],
        true
    );
    assert_eq!(player.save["bag"], json!({"yeu_dan_cap_3":2}));
    assert_eq!(player.save["bound"]["yeu_dan_cap_3"], 1);
}

#[test]
fn fusion_failure_consumes_fragments_without_creating_core_or_completion_flag() {
    let state = test_support::state();
    let mut player = player(&state, json!({"manh_yeu_dan_cap_3":3}));
    player.save["bound"] = json!({"manh_yeu_dan_cap_3":2});
    let result = brew(&state, &mut player, "ghep_yeu_dan", 1, || 0.7);
    assert_eq!(result["ok"], true);
    assert_eq!(result["success"], false, "70% is a strict server-side roll");
    assert_eq!(result["n"], 0);
    assert_eq!(player.save["bag"], json!({}));
    assert_ne!(player.save["flags"]["brewed_yeu_dan_cap_3"], true);
}

#[test]
fn beginner_pills_bind_and_late_batches_preserve_free_and_bound_inputs() {
    let state = test_support::state();
    for realm in ["luyen_khi_12", "luyen_khi_13"] {
        let mut player = player(&state, json!({"linh_diep":6,"huyet_thao":6,"linh_thuy":4}));
        player.save["realm"] = json!(realm);
        player.save["bound"] = json!({"linh_diep":3});
        let result = brew(&state, &mut player, "tu_khi_dan", 2, || 0.0);
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(
            player.save["bound"]["tu_khi_dan"],
            if realm == "luyen_khi_12" { 2 } else { 1 }
        );
        assert_eq!(player.save["flags"]["luyen_tu_khi_dan"], true);
    }
    let mut player = player(
        &state,
        json!({"huyet_ngoc_chi":1,"yeu_dan_cap_2":20,
        "tay_tam_dan":1,"truc_co_thao":10}),
    );
    assert_eq!(
        brew(&state, &mut player, "ngung_nguyen_dan", 1, || 0.0)["ok"],
        true
    );
    assert_eq!(player.save["bound"]["ngung_nguyen_dan"], 1);
}

#[test]
fn incomplete_batch_and_full_output_stack_leave_all_inputs_intact() {
    let state = test_support::state();
    for bag in [
        json!({"co_bich_moc":24,"tran_than_thach":23}),
        json!({"co_bich_moc":24,"tran_than_thach":24,"bao_menh_phu":9999}),
    ] {
        let mut player = player(&state, bag);
        let before = player.save.clone();
        assert_eq!(
            brew(&state, &mut player, "bao_menh_phu", 2, || 0.0)["ok"],
            false
        );
        assert_eq!(player.save, before);
    }
}

#[tokio::test]
async fn alchemy_command_checks_location_unlock_and_quantity_without_consuming() {
    let (state, room) = fixture().await;
    let before = {
        let mut room = room.write().await;
        let player = room.players.get_mut("test-player").unwrap();
        player.save["bag"] = json!({"co_bich_moc":24,"tran_than_thach":24});
        player.save.clone()
    };
    assert_eq!(
        call(&state, &room, "brew", json!({"recipeId":"bao_menh_phu"})).await["ok"],
        false
    );
    {
        let mut room = room.write().await;
        let player = room.players.get_mut("test-player").unwrap();
        player.x = 528.0;
        player.y = 368.0;
    }
    for n in [json!(0), json!(-1), json!(100), json!("2"), json!(1.5)] {
        assert_eq!(
            call(
                &state,
                &room,
                "brew",
                json!({"recipeId":"bao_menh_phu","n":n})
            )
            .await["ok"],
            false
        );
    }
    assert_eq!(
        call(&state, &room, "brew", json!({"recipeId":"luyen_khi_dan"})).await["ok"],
        false
    );
    assert_eq!(room.read().await.players["test-player"].save, before);
}

#[tokio::test]
async fn guaranteed_fusion_rolls_back_storage_failure_replays_once_and_survives_restart() {
    let (state, room) = fixture().await;
    state
        .active_sessions
        .insert("test-player".into(), "alchemy-session".into());
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let before = {
        let mut room = room.write().await;
        let player = room.players.get_mut("test-player").unwrap();
        player.x = 528.0;
        player.y = 368.0;
        player.tx = tx;
        player.save["bag"] = json!({"manh_yeu_dan_cap_3":6,"bao_menh_phu":6});
        player.save["bound"] = json!({"manh_yeu_dan_cap_3":6});
        player.save.clone()
    };
    let payload = json!({"recipeId":"ghep_yeu_dan_phu","rid":1,"success":true,"roll":0});
    test_support::fail_writes(&state, true);
    let failed = call(&state, &room, "brew", payload.clone()).await;
    assert_eq!(failed["retryable"], true, "{failed}");
    assert_eq!(room.read().await.players["test-player"].save, before);
    assert!(
        rx.try_recv().is_err(),
        "failed transaction cannot expose success packets"
    );
    test_support::fail_writes(&state, false);
    let result = call(&state, &room, "brew", payload.clone()).await;
    assert_eq!(result["ok"], true, "{result}");
    let saved = room.read().await.players["test-player"].save.clone();
    assert_eq!(
        saved["bag"],
        json!({"manh_yeu_dan_cap_3":3,"bao_menh_phu":3,"yeu_dan_cap_3":1})
    );
    assert_eq!(call(&state, &room, "brew", payload).await, result);
    assert_eq!(room.read().await.players["test-player"].save, saved);
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get("test-player").unwrap().save["bag"],
        saved["bag"]
    );
    assert_eq!(
        restarted.accounts.get("test-player").unwrap().save["bound"],
        saved["bound"]
    );
}

#[tokio::test]
async fn protected_discard_keeps_quest_items_and_allows_completed_foundation_fragments() {
    let (state, room) = fixture().await;
    {
        let mut room = room.write().await;
        let player = room.players.get_mut("test-player").unwrap();
        player.save["bag"] = json!({"quy_dien":1,"htd_ngoc_phu":1,"dinh_co_dan":1,
            "manh_bi_tich_ha":1,"tay_ue_thao":2});
    }
    for item in ["quy_dien", "htd_ngoc_phu", "dinh_co_dan", "manh_bi_tich_ha"] {
        assert_eq!(
            call(&state, &room, "item.discard", json!({"itemId":item})).await["ok"],
            false,
            "{item}"
        );
        assert_eq!(
            bag_item_count(&room.read().await.players["test-player"].save, item),
            1
        );
    }
    assert_eq!(
        call(
            &state,
            &room,
            "item.discard",
            json!({"itemId":"tay_ue_thao"})
        )
        .await["ok"],
        true
    );
    room.write()
        .await
        .players
        .get_mut("test-player")
        .unwrap()
        .save["realm"] = json!("truc_co_1");
    assert_eq!(
        call(
            &state,
            &room,
            "item.discard",
            json!({"itemId":"manh_bi_tich_ha"})
        )
        .await["ok"],
        true
    );
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save["bag"]["quy_dien"],
        1
    );
}
