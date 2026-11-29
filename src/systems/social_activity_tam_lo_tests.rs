use super::*;
use crate::state::test_support;

const AT: i64 = 1_800_000_000_000;

async fn fixture() -> (std::sync::Arc<AppState>, MapRoom, String) {
    let state = test_support::state();
    let mut p = test_support::player(&state);
    p.save["realm"] = json!("luyen_khi_7");
    p.hp_max = 100.0;
    p.hp = 50.0;
    p.mp_max = 100.0;
    p.mp = 10.0;
    p.map_id = "tam_lo".into();
    p.khu = 1_000_042;
    let mut session = json!({"active":true,"id":"tam-lo-real","kind":"tamlo","map":"tam_lo","khu":p.khu,"start":AT,"end":AT+1500000,"power":100,"vitality":100,"members":[{"id":p.id,"name":p.name}],"lives":3,"done":false,"won":false,"rewarded":false,"revision":1,"return":{"mapId":"tan_vien","khu":1,"tx":8,"ty":8}});
    super::super::create_stage(&state, &mut session, 1);
    p.save[SAVE] = session;
    super::super::super::transactions::enroll(&state, &p);
    let id = p.id.clone();
    let mut room = state
        .get_or_create_room("tam_lo", p.khu)
        .read()
        .await
        .clone();
    room.players.insert(id.clone(), p);
    (state, room, id)
}

#[tokio::test]
async fn tam_lo_shop_honors_quantity_and_transport_replay_after_restart() {
    let (state, mut room, id) = fixture().await;
    let offer = state.world_data["TamLo"]["QUAY_DOI"][0].clone();
    let item = offer["id"].as_str().unwrap();
    let price = offer["gia"].as_u64().unwrap();
    let p = room.players.get_mut(&id).unwrap();
    add_bag_item(&mut p.save, "diem_tam_lo", (price * 10) as u32);
    super::super::super::transactions::enroll(&state, p);
    state
        .active_sessions
        .insert(p.user_id.clone(), "tamlo-shop".into());
    let args = json!({"id":item,"n":3,"rid":1});
    let r = handle(&state, &mut room, &id, "tamlo", "doi", &args, AT).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["spent"], price * 3);
    let p = &room.players[&id];
    assert_eq!(bag_item_count(&p.save, item), 3);
    assert_eq!(bag_item_count(&p.save, "diem_tam_lo"), (price * 7) as u32);
    let before = p.save.clone();
    assert_eq!(
        handle(&state, &mut room, &id, "tamlo", "doi", &args, AT + 1).unwrap(),
        r
    );
    assert_eq!(room.players[&id].save, before);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get(&room.players[&id].user_id)
            .unwrap()
            .save["bag"],
        before["bag"]
    );
}

#[tokio::test]
async fn tam_lo_shop_rejects_forged_quantities_shortages_and_storage_failure() {
    let (state, mut room, id) = fixture().await;
    let offer = state.world_data["TamLo"]["QUAY_DOI"][0].clone();
    let item = offer["id"].as_str().unwrap();
    for n in [json!(0), json!(-1), json!(1.5), json!(100), json!("3")] {
        let before = room.players[&id].save.clone();
        assert_eq!(
            handle(
                &state,
                &mut room,
                &id,
                "tamlo",
                "doi",
                &json!({"id":item,"n":n}),
                AT
            )
            .unwrap()["ok"],
            false
        );
        assert_eq!(room.players[&id].save, before);
    }
    assert_eq!(
        handle(
            &state,
            &mut room,
            &id,
            "tamlo",
            "doi",
            &json!({"id":item,"n":3}),
            AT
        )
        .unwrap()["ok"],
        false
    );
    let p = room.players.get_mut(&id).unwrap();
    add_bag_item(&mut p.save, "diem_tam_lo", 10000);
    super::super::super::transactions::enroll(&state, p);
    let before = p.save.clone();
    test_support::fail_writes(&state, true);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &id,
            "tamlo",
            "doi",
            &json!({"id":item,"n":3}),
            AT
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(room.players[&id].save, before);
}

#[tokio::test]
async fn tam_lo_recall_is_timed_durable_interruptible_and_atomic() {
    let (state, mut room, id) = fixture().await;
    assert_eq!(
        handle(&state, &mut room, &id, "tamlo", "hoiThanh", &json!({}), AT).unwrap()["ok"],
        true
    );
    let p = room.players.get_mut(&id).unwrap();
    let began = p.save[SAVE]["recall"].clone();
    assert_eq!(began["den"], AT + 8000);
    assert!(tick_player(&state, p, AT + 7999));
    assert_eq!(p.hp, 50.0);
    test_support::fail_writes(&state, true);
    assert!(!tick_player(&state, p, AT + 8000));
    assert_eq!(p.hp, 50.0);
    assert_eq!(p.save[SAVE]["recall"], began);
    test_support::fail_writes(&state, false);
    assert!(tick_player(&state, p, AT + 8000));
    assert_eq!(p.hp, 100.0);
    assert_eq!(p.mp, 100.0);
    assert_eq!(p.save[SAVE]["pendingWarp"]["mapId"], "tam_lo");
    assert!(p.save[SAVE]["recall"].is_null());
    assert_eq!(
        handle(
            &state,
            &mut room,
            &id,
            "tamlo",
            "hoiThanh",
            &json!({}),
            AT + 9000
        )
        .unwrap()["ok"],
        true
    );
    let p = room.players.get_mut(&id).unwrap();
    p.x += 9.0;
    assert!(tick_player(&state, p, AT + 17000));
    assert!(p.save[SAVE]["recall"].is_null());
    assert_eq!(
        handle(
            &state,
            &mut room,
            &id,
            "tamlo",
            "hoiThanh",
            &json!({}),
            AT + 18000
        )
        .unwrap()["ok"],
        true
    );
    let p = room.players.get_mut(&id).unwrap();
    p.last_combat_ms = AT + 18001;
    assert!(tick_player(&state, p, AT + 18001));
    assert!(p.save[SAVE]["recall"].is_null());
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get(&p.user_id)
            .unwrap()
            .save[SAVE]["recall"],
        Value::Null
    );
}

#[tokio::test]
async fn tam_lo_spectators_watch_real_trial_progress_leave_without_rewards_or_daily_cost() {
    let (state, mut room, actor) = fixture().await;
    let mut viewer = test_support::player(&state);
    viewer.id = "tamlo-viewer".into();
    viewer.user_id = "tamlo-viewer".into();
    viewer.save[SAVE] = Value::Null;
    viewer.map_id = "tan_vien".into();
    viewer.khu = 1;
    let id = viewer.id.clone();
    super::super::super::transactions::enroll(&state, &viewer);
    room.players.insert(id.clone(), viewer);
    let ds = watch_list(&state, &room.players[&id], AT);
    assert_eq!(ds["xem"]["ds"].as_array().unwrap().len(), 1);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &id,
            "tamlo",
            "xemTran",
            &json!({"id":"invented"}),
            AT
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(
        handle(
            &state,
            &mut room,
            &id,
            "tamlo",
            "xemTran",
            &json!({"id":"tam-lo-real"}),
            AT
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(room.players[&id].save[SAVE]["spectator"], true);
    assert!(room.players[&id].save["flags"]["activity_daily"]["tamlo"].is_null());
    let p = room.players.get_mut(&actor).unwrap();
    state
        .transact_player_state(p, |p| {
            p.save[SAVE]["stage"] = json!(2);
            p.save[SAVE]["revision"] = json!(2);
            p.save[SAVE]["tamLoKills"] = json!(9);
            (json!({"ok":true}), true)
        })
        .unwrap();
    sync_spectators(&state, &mut room, AT + 1000);
    assert_eq!(room.players[&id].save[SAVE]["stage"], 2);
    let before = room.players[&id].save["bag"].clone();
    let r = super::super::handle(
        &state,
        &mut room,
        &id,
        "tamlo.thoiXem",
        &json!({}),
        AT + 1001,
    )
    .unwrap();
    assert_eq!(r["ok"], true);
    assert_eq!(room.players[&id].save["bag"], before);
    assert!(room.players[&id].save["flags"]["tamLoLocal"].is_null());
    assert_eq!(room.players[&actor].save[SAVE]["done"], false);
}

#[tokio::test]
async fn tam_lo_real_kills_results_and_local_ranking_are_recorded_once() {
    let (state, mut room, id) = fixture().await;
    for stage in 1..=3 {
        let session = room.players[&id].save[SAVE].clone();
        assert_eq!(session["stage"], stage);
        super::super::load_stage(&state, &mut room, &session);
        let enemies:Vec<String>=session["mobs"].as_array().unwrap().iter().map(|m|m["id"].as_str().unwrap().into()).collect();
        assert_eq!(enemies.len(), match stage {1=>9,2=>3,_=>1});
        for enemy in enemies {
            assert!(super::super::hit(&state,&mut room,&id,&enemy,1e9,AT+1));
        }
    }
    assert_eq!(room.players[&id].save[SAVE]["done"],true);
    let p = room.players.get_mut(&id).unwrap();
    let r = state
        .transact_player_state(p, |p| {
            let r = super::super::settle(&state, p, AT + 2);
            (r, true)
        })
        .unwrap();
    assert_eq!(r["ok"], true,"{r}");
    assert_eq!(p.save["flags"]["tamLoLocal"]["tran"], 1);
    assert_eq!(p.save["flags"]["tamLoLocal"]["ha"], 13);
    assert_eq!(bag_item_count(&p.save, "diem_tam_lo"), 10);
    let before = p.save.clone();
    assert_eq!(super::super::settle(&state, p, AT + 3)["ok"], true);
    assert_eq!(p.save, before);
    let rank = leaderboard(&state, p);
    assert_eq!(rank["me"]["tong"], 10);
    assert_eq!(rank["local"], true);
}

#[tokio::test]
async fn tam_lo_native_status_recall_cancel_death_and_surrender_follow_local_trial() {
    let (state, mut room, id) = fixture().await;
    let st = status(&state, &room.players[&id], AT);
    assert_eq!(st["local"], true);
    assert_eq!(st["trongTran"], true);
    assert!(st["rules"]
        .as_str()
        .unwrap()
        .contains("không phải trận 5v5"));
    assert_eq!(
        handle(&state, &mut room, &id, "tamlo", "hoiThanh", &json!({}), AT).unwrap()["ok"],
        true
    );
    assert_eq!(
        handle(
            &state,
            &mut room,
            &id,
            "tamlo",
            "huyHoiThanh",
            &json!({}),
            AT + 1
        )
        .unwrap()["ok"],
        true
    );
    assert!(room.players[&id].save[SAVE]["recall"].is_null());
    let p = room.players.get_mut(&id).unwrap();
    p.downed = true;
    p.hp = 0.0;
    p.downed_until_ms = AT + 100;
    p.save[SAVE]["lives"] = json!(2);
    assert!(tick_player(&state, p, AT + 99));
    assert!(p.downed);
    assert!(tick_player(&state, p, AT + 100));
    assert!(!p.downed);
    assert_eq!(p.hp, p.hp_max);
    let r = handle(
        &state,
        &mut room,
        &id,
        "tamlo",
        "dauHang",
        &json!({}),
        AT + 1000,
    )
    .unwrap();
    assert_eq!(r["ok"], true,"{r}");
    assert_eq!(room.players[&id].save[SAVE]["active"], false);
    assert_eq!(bag_item_count(&room.players[&id].save, "diem_tam_lo"), 5);
}
