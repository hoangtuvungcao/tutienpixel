use super::*;
use crate::state::test_support;
use crate::systems::combat::bag_item_count;
fn now() -> i64 {
    1_795_800_000_000
}
fn player(state: &std::sync::Arc<AppState>) -> OnlinePlayer {
    let mut p = test_support::player(state);
    p.save["realm"] = json!("truc_co_2");
    p.save["stage"] = json!(38);
    p.save["exp"] = json!(1000);
    p.save["bag"] = json!({"dinh_co_dan":1,"bao_menh_phu":10,"hu_khong_lenh":1});
    p.atk = 40.0;
    p.hp_max = 200.0;
    p.hp = 200.0;
    p
}

#[tokio::test]
async fn hau_ky_brew_normal_command_rolls_back_storage_failure_and_survives_restart() {
    let state = test_support::state();
    let mut p = player(&state);
    p.x = 528.0;
    p.y = 368.0;
    p.save["stage"] = json!(37);
    p.save["bag"] = json!({"dinh_co_dan_phuong":1,"toai_khong_linh_chi":1,"van_hoang_huyet_lan":1,
        "yeu_dan_cap_6":31,"huyet_ngoc_chi":1,"pha_canh_dan":10});
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    p.tx = tx;
    super::super::transactions::enroll(&state, &p);
    let before = p.save.clone();
    let id = p.id.clone();
    let user = p.user_id.clone();
    let room = state.get_or_create_room(&p.map_id, p.khu);
    room.write().await.players.insert(id.clone(), p);
    test_support::fail_writes(&state, true);
    let result = crate::systems::inventory::handle_inventory_cmd(
        &state,
        &room,
        &id,
        "brew",
        &json!({"recipeId":"dinh_co_dan"}),
    )
    .await
    .unwrap();
    assert_eq!(result["ok"], false, "{result}");
    assert_eq!(room.read().await.players[&id].save, before);
    assert!(
        rx.try_recv().is_err(),
        "no success packet before durable write"
    );
    test_support::fail_writes(&state, false);
    let result = crate::systems::inventory::handle_inventory_cmd(
        &state,
        &room,
        &id,
        "brew",
        &json!({"recipeId":"dinh_co_dan"}),
    )
    .await
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    let saved = room.read().await.players[&id].save.clone();
    assert_eq!(bag_item_count(&saved, "dinh_co_dan"), 1);
    assert_eq!(bag_item_count(&saved, "dinh_co_dan_phuong"), 0);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get(&user)
            .unwrap()
            .save["bag"],
        saved["bag"]
    );
}

#[tokio::test]
async fn tam_kiep_real_kill_advances_once_and_recovers_after_failed_settlement() {
    let state = test_support::state();
    let p = player(&state);
    super::super::transactions::enroll(&state, &p);
    let source = state.get_or_create_room(&p.map_id, p.khu);
    let mut room = source.write().await;
    room.players.insert(p.id.clone(), p.clone());
    let result = handle(
        &state,
        &mut room,
        &p.id,
        "hacthi.tamKiep",
        &json!({"phu":true,"won":true,"roll":0}),
        now(),
    )
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    let mut p = room.players.remove(&p.id).unwrap();
    drop(room);
    assert_eq!(p.save["realm"], "truc_co_2", "payload win must not count");
    assert_eq!(p.save[SAVE]["mobs"][0]["max"], 180.0);
    assert_eq!(p.save[SAVE]["mobs"][0]["atk"], 36.0);
    assert_eq!(p.save[SAVE]["lives"], 1);
    let session = p.save[SAVE].clone();
    let enemy = session["mobs"][0]["id"].as_str().unwrap().to_owned();
    p.map_id = "tam_canh".into();
    p.khu = session["khu"].as_u64().unwrap() as u32;
    let dest = state.get_or_create_room(&p.map_id, p.khu);
    let mut room = dest.write().await;
    room.players.insert(p.id.clone(), p.clone());
    load_stage(&state, &mut room, &session);
    hit(&state, &mut room, &p.id, &enemy, 1e9, now() + 7999);
    assert_ne!(
        room.players[&p.id].save[SAVE]["done"], true,
        "countdown is authoritative"
    );
    hit(&state, &mut room, &p.id, &enemy, 1e9, now() + 8000);
    assert_eq!(room.players[&p.id].save[SAVE]["won"], true);
    let before = room.players[&p.id].clone();
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, now() + 8001);
    assert_eq!(room.players[&p.id].save, before.save);
    assert_eq!(room.players[&p.id].hp, before.hp);
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, now() + 8002);
    let saved = room.players[&p.id].save.clone();
    assert_eq!(saved["realm"], "truc_co_3");
    assert_eq!(saved["flags"]["thang_tam_kiep_hau_ky"], true);
    assert_eq!(bag_item_count(&saved, "dinh_co_dan"), 0);
    assert_eq!(bag_item_count(&saved, "bao_menh_phu"), 0);
    tick(&state, &mut room, now() + 9000);
    assert_eq!(room.players[&p.id].save, saved);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get(&p.user_id)
            .unwrap()
            .save["realm"],
        "truc_co_3"
    );
}

#[tokio::test]
async fn tam_kiep_surrender_retains_pill_cooldown_survives_restart_and_client_flags_fail() {
    let state = test_support::state();
    let p = player(&state);
    super::super::transactions::enroll(&state, &p);
    let arc = state.get_or_create_room(&p.map_id, p.khu);
    let mut room = arc.write().await;
    room.players.insert(p.id.clone(), p.clone());
    assert_eq!(
        handle(
            &state,
            &mut room,
            &p.id,
            "hacthi.tamKiep",
            &json!({}),
            now()
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(
        handle(
            &state,
            &mut room,
            &p.id,
            "activity.nhanThuong",
            &json!({"kind":"tamkiep","won":true,"done":true}),
            now() + 9000
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(
        handle(
            &state,
            &mut room,
            &p.id,
            "activity.roi",
            &json!({"kind":"tamkiep"}),
            now() + 9001
        )
        .unwrap()["ok"],
        true
    );
    let p = &room.players[&p.id];
    assert_eq!(bag_item_count(&p.save, "dinh_co_dan"), 1);
    assert_ne!(p.save["flags"]["thang_tam_kiep_hau_ky"], true);
    let saved = test_support::restart(&state)
        .accounts
        .get(&p.user_id)
        .unwrap()
        .save
        .clone();
    assert_eq!(saved["flags"]["tam_kiep_hau_ky_thua"], now() + 9001);
    assert_eq!(
        handle(
            &state,
            &mut room,
            "test-player",
            "hacthi.tamKiep",
            &json!({"won":true}),
            now() + 9002
        )
        .unwrap()["ok"],
        false
    );
}

#[tokio::test]
async fn tam_kiep_middle_public_substitute_cores_only_pay_after_real_win_and_atomic_settlement() {
    let state = test_support::state();
    let mut p = player(&state);
    p.save["realm"] = json!("truc_co_1");
    p.save["stage"] = json!(35);
    p.save["bag"] = json!({"ngung_nguyen_dan":1,"yeu_dan_cap_2":8,"yeu_dan_cap_3":5,
        "yeu_dan_cap_4":3,"yeu_dan_cap_5":2,"yeu_dan_cap_6":2,"truc_co_thao":30,"bao_menh_phu":10,"quy_dien":1});
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    p.tx = tx;
    super::super::transactions::enroll(&state, &p);
    let source = state.get_or_create_room(&p.map_id, p.khu);
    let mut source_room = source.write().await;
    source_room.players.insert(p.id.clone(), p.clone());
    let result = handle(
        &state,
        &mut source_room,
        &p.id,
        "hacthi.tamKiep",
        &json!({"won":true,"pay":"quy_dien"}),
        now(),
    )
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    let mut p = source_room.players.remove(&p.id).unwrap();
    drop(source_room);
    let original_bag = p.save["bag"].clone();
    assert_eq!(p.save["realm"], "truc_co_1");
    assert_ne!(p.save["flags"]["thang_tam_kiep"], true);
    let session = p.save[SAVE].clone();
    let enemy = session["mobs"][0]["id"].as_str().unwrap().to_owned();
    p.map_id = "tam_canh".into();
    p.khu = session["khu"].as_u64().unwrap() as u32;
    let destination = state.get_or_create_room(&p.map_id, p.khu);
    let mut room = destination.write().await;
    room.players.insert(p.id.clone(), p.clone());
    load_stage(&state, &mut room, &session);
    hit(&state, &mut room, &p.id, &enemy, 1e9, now() + 8000);
    assert_eq!(room.players[&p.id].save[SAVE]["won"], true);
    assert_eq!(room.players[&p.id].save["bag"], original_bag);
    while rx.try_recv().is_ok() {}
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, now() + 8001);
    assert_eq!(room.players[&p.id].save["realm"], "truc_co_1");
    assert_eq!(room.players[&p.id].save["bag"], original_bag);
    while let Ok(packet) = rx.try_recv() {
        let packet: Value = serde_json::from_str(&packet).unwrap();
        assert_ne!(
            packet["act"], "tam_kiep_len",
            "failed writes cannot trigger breakthrough animation"
        );
    }
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, now() + 8002);
    let mut animations = 0;
    while let Ok(packet) = rx.try_recv() {
        let packet: Value = serde_json::from_str(&packet).unwrap();
        if packet["act"] == "tam_kiep_len" {
            animations += 1;
            assert_eq!(packet["op"], "state");
            assert_eq!(packet["save"]["realm"], "truc_co_2");
        }
    }
    assert_eq!(animations, 1);
    let saved = room.players[&p.id].save.clone();
    assert_eq!(saved["realm"], "truc_co_2");
    assert_eq!(saved["flags"]["thang_tam_kiep"], true);
    for id in [
        "ngung_nguyen_dan",
        "yeu_dan_cap_2",
        "yeu_dan_cap_3",
        "yeu_dan_cap_4",
        "yeu_dan_cap_5",
        "yeu_dan_cap_6",
        "truc_co_thao",
        "bao_menh_phu",
    ] {
        assert_eq!(bag_item_count(&saved, id), 0, "{id}");
    }
    assert_eq!(
        bag_item_count(&saved, "quy_dien"),
        1,
        "the public choice uses a mask icon; it is not currency"
    );
    tick(&state, &mut room, now() + 9000);
    assert_eq!(room.players[&p.id].save, saved);
    while let Ok(packet) = rx.try_recv() {
        let packet: Value = serde_json::from_str(&packet).unwrap();
        assert_ne!(packet["act"], "tam_kiep_len");
    }
    let restarted = test_support::restart(&state);
    let persisted = &restarted.accounts.get(&p.user_id).unwrap().save;
    assert_eq!(persisted["realm"], "truc_co_2");
    assert_eq!(persisted["bag"], saved["bag"]);
}

#[test]
fn hau_ky_material_nodes_require_real_channel_clearance_capacity_and_only_grant_once() {
    let state = test_support::state();
    let mut p = player(&state);
    for (kind, stage, item) in [
        ("chientruong", 1, "van_hoang_huyet_lan"),
        ("vetnut", 5, "toai_khong_linh_chi"),
    ] {
        let mut s = json!({"id":kind,"active":true,"kind":kind,"khu":1000010,"power":40,"vitality":200,"members":[{"id":p.id}],"end":now()+60000,"done":false});
        create_stage(&state, &mut s, stage);
        p.map_id = s["map"].as_str().unwrap().into();
        p.khu = 1000010;
        p.save[SAVE] = s;
        let node = p.save[SAVE]["objectives"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["item"] == item)
            .unwrap()
            .clone();
        p.x = node["x"].as_f64().unwrap();
        p.y = node["y"].as_f64().unwrap();
        let open = json!({"id":node["id"]});
        let finish = json!({"id":node["id"],"phase":"finish"});
        assert_eq!(interact(&state, &mut p, &finish, now())["ok"], false);
        if kind == "vetnut" {
            assert_eq!(interact(&state, &mut p, &open, now())["ok"], false);
            for m in p.save[SAVE]["mobs"].as_array_mut().unwrap() {
                m["dead"] = json!(true);
            }
        }
        assert_eq!(interact(&state, &mut p, &open, now())["channel"], 2000);
        assert_eq!(interact(&state, &mut p, &finish, now() + 1999)["ok"], false);
        p.x += 26.0;
        assert_eq!(interact(&state, &mut p, &finish, now() + 2000)["ok"], false);
        p.x -= 26.0;
        p.save["bag"][item] = json!(9999);
        assert_eq!(interact(&state, &mut p, &finish, now() + 2000)["ok"], false);
        p.save["bag"][item] = json!(0);
        assert_eq!(interact(&state, &mut p, &finish, now() + 2000)["ok"], true);
        assert_eq!(bag_item_count(&p.save, item), 1);
        assert_eq!(interact(&state, &mut p, &finish, now() + 3000)["ok"], false);
        assert_eq!(bag_item_count(&p.save, item), 1);
    }
}

#[test]
fn hau_ky_ten_optional_blood_lan_nodes_do_not_block_rounds_and_formula_costs_twenty_points() {
    let state = test_support::state();
    let mut total = 0;
    for stage in 1..=6 {
        let mut s = json!({"id":"nodes","kind":"chientruong","power":40,"vitality":200,"members":[],"done":false});
        create_stage(&state, &mut s, stage);
        total += s["objectives"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| n["item"] == "van_hoang_huyet_lan")
            .count();
        for m in s["mobs"].as_array_mut().unwrap() {
            m["dead"] = json!(true);
        }
        for n in s["objectives"].as_array_mut().unwrap() {
            if n["optional"] != true {
                n["done"] = json!(true);
            }
        }
        complete_stage(&state, &mut s, now());
        if stage < 6 {
            assert_eq!(s["stage"], stage + 1);
        } else {
            assert_eq!(s["won"], true);
        }
    }
    assert_eq!(total, 10);
    let offer = state.world_data["TamLo"]["QUAY_DOI"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "dinh_co_dan_phuong")
        .unwrap();
    assert_eq!(offer["gia"], 20);
}
