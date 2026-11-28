use super::*;
use crate::state::test_support;
use std::sync::Arc;

const AT: i64 = 1_800_000_000_000;

async fn fixture(n: usize) -> (Arc<AppState>, MapRoom, Vec<String>, i64) {
    let state = test_support::state();
    let ky = calendar(AT);
    let start = ky["start"].as_i64().unwrap();
    let nut = entrance(&state, &ky);
    let map = nut["map"].as_str().unwrap();
    let mut room = state.get_or_create_room(map, 1).read().await.clone();
    let mut ids = Vec::new();
    for i in 0..n {
        let mut p = test_support::player(&state);
        p.id = format!("native-rift-human-{i}");
        p.user_id = p.id.clone();
        p.name = format!("Đạo hữu {i}");
        p.map_id = map.into();
        p.khu = 1;
        p.x = nut["x"].as_f64().unwrap();
        p.y = nut["y"].as_f64().unwrap();
        p.save[SAVE] = Value::Null;
        p.save["realm"] = json!("luyen_khi_13");
        p.hp = 100.0;
        p.hp_max = 100.0;
        p.invuln_until_ms = 0;
        p.last_combat_ms = 0;
        p.state = "idle".into();
        add_bag_item(&mut p.save, "hu_khong_lenh", 1);
        crate::systems::social_activities::transactions::enroll(&state, &p);
        ids.push(p.id.clone());
        room.social_runtime
            .entry("__vetnut_connections".into())
            .or_insert_with(|| json!({}))[&p.id] =
            json!({"ip":format!("192.0.2.{}",i+1),"protocol":28});
        room.players.insert(p.id.clone(), p);
    }
    (state, room, ids, start)
}
fn enter_all(state: &AppState, room: &mut MapRoom, ids: &[String], start: i64) {
    for id in ids {
        let r = super::super::handle(state, room, id, "vetnut.vao", &json!({}), start + 1).unwrap();
        assert_eq!(r["ok"], true, "{r}");
    }
}
fn into_map(room: &mut MapRoom, ids: &[String]) {
    let s = room.players[&ids[0]].save[SAVE].clone();
    room.map_id = s["map"].as_str().unwrap().into();
    room.khu = s["khu"].as_u64().unwrap() as u32;
    let (x, y) = spawn_point(&s);
    room.enemies.clear();
    room.social_runtime.remove("activity_loaded");
    for id in ids {
        let p = room.players.get_mut(id).unwrap();
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        p.x = x;
        p.y = y;
        p.save[SAVE]["pendingWarp"] = Value::Null;
        p.invuln_until_ms = 0;
    }
}

#[test]
fn five_public_layouts_have_exact_native_dynamic_cells() {
    assert_eq!(data()["maps"].as_array().unwrap().len(), 5);
    let walls = [24, 17, 32, 32, 28];
    let cracks = [72, 26, 36, 53, 53];
    for (k, id) in MAPS.iter().enumerate() {
        let m = map_definition(id).unwrap();
        assert_eq!(m["ground"].as_array().unwrap().len(), 128);
        assert!(m["ground"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r.as_str().unwrap().len() == 128));
        assert_eq!(m["vn"]["lo"].as_array().unwrap().len(), 5);
        assert_eq!(m["vn"]["vung"].as_array().unwrap().len(), 16384);
        assert_eq!(m["vn"]["bien"].as_array().unwrap().len(), walls[k]);
        assert_eq!(m["vn"]["khe"].as_array().unwrap().len(), cracks[k]);
    }
    assert!(map_definition("long_uyen").is_none());
}
#[tokio::test]
async fn admission_is_calendar_native_identity_ip_ticket_and_storage_gated() {
    let (state, mut room, ids, start) = fixture(4).await;
    let id = &ids[0];
    let before = room.players[id].save.clone();
    assert_eq!(
        handle(
            &state,
            &mut room,
            id,
            "vetnut",
            "vao",
            &json!({}),
            start - 1
        )
        .unwrap()["ok"],
        false
    );
    room.social_runtime.get_mut("__vetnut_connections").unwrap()[id]["protocol"] = json!(17);
    assert_eq!(
        handle(
            &state,
            &mut room,
            id,
            "vetnut",
            "vao",
            &json!({"protocol":28}),
            start + 1
        )
        .unwrap()["ok"],
        false
    );
    room.social_runtime.get_mut("__vetnut_connections").unwrap()[id]["protocol"] = json!(28);
    test_support::fail_writes(&state, true);
    assert_eq!(
        handle(
            &state,
            &mut room,
            id,
            "vetnut",
            "vao",
            &json!({}),
            start + 1
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(room.players[id].save, before);
    test_support::fail_writes(&state, false);
    for id in &ids {
        room.social_runtime.get_mut("__vetnut_connections").unwrap()[id]["ip"] = json!("192.0.2.1");
    }
    enter_all(&state, &mut room, &ids[..3], start);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[3],
            "vetnut",
            "vao",
            &json!({}),
            start + 1
        )
        .unwrap()["ok"],
        false
    );
    let s = room.players[id].save[SAVE].clone();
    assert_eq!(s["roster"].as_array().unwrap().len(), 3);
    assert_eq!(
        s["mobs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["role"] == "guard")
            .count(),
        5
    );
    assert_eq!(
        s["mobs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["role"] == "boss")
            .count(),
        5
    );
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[id].save, "hu_khong_lenh"),
        0
    );
    assert_eq!(
        handle(
            &state,
            &mut room,
            id,
            "vetnut",
            "vao",
            &json!({}),
            start + 2
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[id].save, "hu_khong_lenh"),
        0
    );
}
#[tokio::test]
async fn dynamic_doors_walls_and_carry_are_actual_server_collision() {
    let (state, mut room, ids, start) = fixture(3).await;
    enter_all(&state, &mut room, &ids, start);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let m = geometry(&s);
    let cell = m["vn"]["cuaSanh"][0][0].as_u64().unwrap();
    let (x, y) = (
        ((cell % 128) as f64 + 0.5) * 32.0,
        ((cell / 128) as f64 + 0.5) * 32.0,
    );
    let map = s["map"].as_str().unwrap().to_owned();
    let mut save = room.players[&ids[0]].save.clone();
    assert_eq!(
        movement_allowed(&save, &map, x, y, start + 610_001),
        Some(false)
    );
    s["doors"]["sanh"][0] = json!(1);
    project_save(&mut save, &ids[0], &s);
    assert_eq!(
        movement_allowed(&save, &map, x, y, start + 610_001),
        Some(true)
    );
    let w = &m["vn"]["bien"][0];
    let c = w["cells"][0].as_u64().unwrap();
    let (wx, wy) = (
        ((c % 128) as f64 + 0.5) * 32.0,
        ((c / 128) as f64 + 0.5) * 32.0,
    );
    s["walls"][w["id"].as_str().unwrap()] = json!(false);
    project_save(&mut save, &ids[0], &s);
    assert_eq!(
        movement_allowed(&save, &map, wx, wy, start + 610_001),
        Some(false)
    );
    s["walls"][w["id"].as_str().unwrap()] = json!(true);
    project_save(&mut save, &ids[0], &s);
    assert_eq!(
        movement_allowed(&save, &map, wx, wy, start + 610_001),
        Some(true)
    );
    add_loot(&mut s, "bao_menh_phu", 1, false, 2512.0, 340.0, start);
    s["riftLoot"][0]["carrier"] = json!(ids[0]);
    project_save(&mut save, &ids[0], &s);
    assert_eq!(
        movement_allowed(&save, &map, x, y, start + 610_001),
        Some(false)
    );
}
#[tokio::test]
async fn seals_require_three_real_simultaneous_idle_holders_then_chest_is_contested() {
    let (state, mut room, ids, start) = fixture(3).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    s["phase"] = json!("DANG");
    let k = s["trueLane"].as_u64().unwrap() as usize;
    s["doors"]["sanh"][k] = json!(1);
    for m in s["mobs"].as_array_mut().unwrap() {
        if m["lane"] == k && m["role"] == "boss" {
            m["dead"] = json!(true);
        }
    }
    let map = geometry(&s);
    let now = start + 620_000;
    for (i, id) in ids.iter().enumerate() {
        let p = room.players.get_mut(id).unwrap();
        p.x = map["vn"]["lo"][k]["tru"][i]["x"].as_f64().unwrap();
        p.y = map["vn"]["lo"][k]["tru"][i]["y"].as_f64().unwrap();
    }
    sync(&mut room, &s);
    seals_and_chest(&mut room, &mut s, now);
    seals_and_chest(&mut room, &mut s, now + 2999);
    assert_eq!(s["doors"]["an"][k], 0);
    seals_and_chest(&mut room, &mut s, now + 3000);
    assert_eq!(s["doors"]["an"][k], 1);
    let x = map["vn"]["ruong"]["x"].as_f64().unwrap();
    let y = map["vn"]["ruong"]["y"].as_f64().unwrap();
    for id in &ids {
        let i = mi(&s, id).unwrap();
        s["roster"][i]["contribution"] = json!(10.0);
        let p = room.players.get_mut(id).unwrap();
        p.x = x;
        p.y = y;
    }
    sync(&mut room, &s);
    seals_and_chest(&mut room, &mut s, now + 4000);
    let opener = s["chestChannel"]["id"].as_str().unwrap().to_owned();
    room.players.get_mut(&opener).unwrap().x += 7.0;
    seals_and_chest(&mut room, &mut s, now + 12000);
    assert!(s["chestChannel"].is_null());
    seals_and_chest(&mut room, &mut s, now + 13000);
    seals_and_chest(&mut room, &mut s, now + 21000);
    assert_eq!(s["phase"], "HOM");
    assert_ne!(s["done"], true);
    assert!(!s["riftLoot"].as_array().unwrap().is_empty());
    assert!(s["riftLoot"]
        .as_array()
        .unwrap()
        .iter()
        .all(|l| l["owner"].is_null()));
}
#[tokio::test]
async fn pvp_is_only_live_opposing_players_in_open_chest_region() {
    let (state, mut room, ids, start) = fixture(2).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let map = geometry(&s);
    for id in &ids {
        let p = room.players.get_mut(id).unwrap();
        p.x = map["vn"]["ruong"]["x"].as_f64().unwrap();
        p.y = map["vn"]["ruong"]["y"].as_f64().unwrap();
        p.sect_id = None;
        p.party_id = None;
    }
    s["phase"] = json!("DANG");
    sync(&mut room, &s);
    assert_eq!(
        activity_pvp(&room, &ids[0], &ids[1], start + 620_000),
        Some(false)
    );
    s["phase"] = json!("HOM");
    sync(&mut room, &s);
    assert_eq!(
        activity_pvp(&room, &ids[0], &ids[1], start + 620_000),
        Some(true)
    );
    for id in &ids {
        room.players.get_mut(id).unwrap().sect_id = Some("same".into());
    }
    assert_eq!(
        activity_pvp(&room, &ids[0], &ids[1], start + 620_000),
        Some(false)
    );
}
#[tokio::test]
async fn hot_pickup_currency_channel_carry_death_and_owned_grants_are_exactly_once() {
    let (state, mut room, ids, start) = fixture(2).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    s["phase"] = json!("HOM");
    let pi = mi(&s, &ids[0]).unwrap();
    s["roster"][pi]["contribution"] = json!(100.0);
    let map = geometry(&s);
    let (x, y) = (
        map["vn"]["ruong"]["x"].as_f64().unwrap(),
        map["vn"]["ruong"]["y"].as_f64().unwrap(),
    );
    let now = start + 620_000;
    add_loot(&mut s, "bao_menh_phu", 1, false, x, y, now);
    s["riftLoot"][0]["x"] = json!(x);
    s["riftLoot"][0]["y"] = json!(y);
    let lid = s["riftLoot"][0]["id"].as_str().unwrap().to_owned();
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.x = x;
    p.y = y;
    sync(&mut room, &s);
    assert_eq!(
        loot_action(&mut room, &ids[0], &lid, now + 1199)["ok"],
        false
    );
    assert_eq!(
        loot_action(&mut room, &ids[0], &lid, now + 1200)["ok"],
        true
    );
    s = room.players[&ids[0]].save[SAVE].clone();
    loot_tick(&mut room, &mut s, now + 21_199);
    assert!(s["riftLoot"][0]["owner"].is_null());
    loot_tick(&mut room, &mut s, now + 21_200);
    assert_eq!(s["riftLoot"][0]["owner"], ids[0]);
    sync(&mut room, &s);
    let p = room.players.get_mut(&ids[0]).unwrap();
    let before = crate::systems::combat::bag_item_count(&p.save, "bao_menh_phu");
    grant_owned(&state, p);
    grant_owned(&state, p);
    assert_eq!(
        crate::systems::combat::bag_item_count(&p.save, "bao_menh_phu"),
        before + 1
    );
    add_loot(&mut s, "bao_menh_phu", 1, false, x, y, now);
    s["riftLoot"][1]["carrier"] = json!(ids[0]);
    s["riftLoot"][1]["heldAt"] = json!(now);
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.hp = 0.0;
    p.downed = true;
    assert!(record_down(&mut s, p, now + 10));
    assert_eq!(s["roster"][pi]["lives"], 2);
    assert!(!record_down(&mut s, p, now + 11));
    assert!(s["riftLoot"][1]["carrier"].is_null());
    assert!(s["riftLoot"][1]["owner"].is_null());
}
#[tokio::test]
async fn one_daily_global_pool_is_public_complete_finite_and_replay_stable() {
    let (state, _, _, _) = fixture(0).await;
    let mut s = new_session(&state, &calendar(AT));
    chest_loot(&mut s, AT);
    let before = s["riftLoot"].clone();
    chest_loot(&mut s, AT + 1);
    assert_eq!(s["riftLoot"], before);
    for item in data()["constants"]["HOM_CONG_BO"]["moiKy"]
        .as_array()
        .unwrap()
    {
        assert!(s["riftLoot"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["item"] == *item));
    }
    let herb = s["riftLoot"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["item"] == "toai_khong_linh_chi")
        .count();
    assert!((5..=10).contains(&herb));
    assert_eq!(reward_rows(&state, &s), Some(vec![]));
}

fn checkpoint(state: &AppState, room: &mut MapRoom, s: &mut Value) {
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    revision(&mut draft.room, s);
    assert!(draft.publish(state, room, "vetnut.test_fixture"));
}

#[tokio::test]
async fn canonical_recover_extends_chest_deadline_and_retains_admission_after_replacement() {
    let (state, mut room, ids, start) = fixture(1).await;
    enter_all(&state, &mut room, &ids, start);
    let mut stale = room.players[&ids[0]].save.clone();
    let mut s = stale[SAVE].clone();
    s["phase"] = json!("HOM");
    s["homDen"] = json!(start + 2_400_000);
    s["end"] = s["homDen"].clone();
    checkpoint(&state, &mut room, &mut s);
    let bag = stale["bag"].clone();
    let back = stale[SAVE]["return"].clone();
    recover_save(&state, &mut stale, &ids[0], start + 1_900_000);
    assert_eq!(stale[SAVE]["end"], start + 2_400_000);
    assert_eq!(stale["bag"], bag);
    assert_eq!(stale[SAVE]["return"], back);
    stale[SAVE] = Value::Null;
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.save = stale;
    add_bag_item(&mut p.save, "hu_khong_lenh", 1);
    assert_eq!(usage(p, "vetnut", start + 2), 1);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "vao",
            &json!({}),
            start + 2
        )
        .unwrap()["ok"],
        false
    );
}
#[tokio::test]
async fn real_guard_damage_is_capped_and_failed_storage_cannot_open_a_door() {
    let (state, mut room, ids, start) = fixture(1).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let now = start + 610_001;
    tick(&state, &mut room, now);
    let s = room.players[&ids[0]].save[SAVE].clone();
    let guard = s["mobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["role"] == "guard")
        .unwrap();
    let enemy = guard["id"].as_str().unwrap().to_owned();
    let hp = guard["hp"].as_f64().unwrap();
    let lane = guard["lane"].as_u64().unwrap() as usize;
    assert_eq!(room.enemies[&enemy].aggro_range, 190.0);
    assert_eq!(room.enemies[&enemy].leash_range, 170.0);
    let boss = s["mobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["role"] == "boss")
        .unwrap();
    assert_eq!(
        room.enemies[boss["id"].as_str().unwrap()].aggro_range,
        260.0
    );
    assert_eq!(
        room.enemies[boss["id"].as_str().unwrap()].leash_range,
        1200.0
    );
    test_support::fail_writes(&state, true);
    assert_eq!(
        hit(&state, &mut room, &ids[0], &enemy, 1e12, now + 1),
        Some(true)
    );
    assert_eq!(room.enemies[&enemy].hp, hp);
    assert_eq!(room.players[&ids[0]].save[SAVE]["doors"]["sanh"][lane], 0);
    test_support::fail_writes(&state, false);
    hit(&state, &mut room, &ids[0], &enemy, f64::NAN, now + 2);
    assert_eq!(room.enemies[&enemy].hp, hp);
    hit(&state, &mut room, &ids[0], &enemy, 1e12, now + 3);
    assert!(room.enemies[&enemy].dead);
    let s = room.players[&ids[0]].save[SAVE].clone();
    assert_eq!(s["doors"]["sanh"][lane], 1);
    assert!(s["bossRewards"].as_array().unwrap().is_empty());
    assert_eq!(
        member(&s, &ids[0]).unwrap()["contribution"].as_f64(),
        Some(hp)
    );
    hit(&state, &mut room, &ids[0], &enemy, 1e12, now + 4);
    assert_eq!(
        member(&room.players[&ids[0]].save[SAVE], &ids[0]).unwrap()["contribution"].as_f64(),
        Some(hp)
    );
}
#[tokio::test]
async fn sealed_draw_requires_continuous_contribution_and_restart_drops_unowned_carry() {
    let (state, mut room, ids, start) = fixture(2).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let now = start + 620_000;
    s["phase"] = json!("HOM");
    let map = geometry(&s);
    let (x, y) = (
        map["vn"]["ruong"]["x"].as_f64().unwrap(),
        map["vn"]["ruong"]["y"].as_f64().unwrap(),
    );
    let i = mi(&s, &ids[0]).unwrap();
    s["roster"][i]["contribution"] = json!(100.0);
    add_loot(&mut s, "bao_menh_phu", 1, true, x, y, now);
    s["riftLoot"][0]["x"] = json!(x);
    s["riftLoot"][0]["y"] = json!(y);
    for id in &ids {
        let p = room.players.get_mut(id).unwrap();
        p.x = x;
        p.y = y;
    }
    sync(&mut room, &s);
    loot_tick(&mut room, &mut s, now + 1);
    assert!(s["riftLoot"][0]["entries"].get(&ids[1]).is_none());
    loot_tick(&mut room, &mut s, now + 9000);
    assert_eq!(s["riftLoot"][0]["carrier"], ids[0]);
    assert!(s["riftLoot"][0]["owner"].is_null());
    add_loot(&mut s, "linh_thach", 123, false, x, y, now + 7000);
    let currency = s["riftLoot"][1]["id"].clone();
    s["roster"][i]["channel"] = json!({"id":currency,"since":now+8500,"x":x,"y":y});
    s["heartbeat"] = json!(now + 9000);
    for m in s["roster"].as_array_mut().unwrap() {
        m["lastSeen"] = json!(now + 9000);
        m["x"] = json!(x);
        m["y"] = json!(y);
    }
    checkpoint(&state, &mut room, &mut s);
    tick(&state, &mut room, now + 40_000);
    let s = &room.players[&ids[0]].save[SAVE];
    assert!(s["riftLoot"][0]["owner"].is_null());
    assert!(s["riftLoot"][0]["carrier"].is_null());
    assert!(s["riftLoot"][1]["owner"].is_null());
    assert!(s["roster"][i]["channel"].is_null());
}
#[tokio::test]
async fn full_bag_retains_owned_bound_inbox_and_currency_needs_idle_channel() {
    let (state, mut room, ids, start) = fixture(1).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let now = start + 620_000;
    s["phase"] = json!("HOM");
    let i = mi(&s, &ids[0]).unwrap();
    s["roster"][i]["contribution"] = json!(100.0);
    let map = geometry(&s);
    let (x, y) = (
        map["vn"]["ruong"]["x"].as_f64().unwrap(),
        map["vn"]["ruong"]["y"].as_f64().unwrap(),
    );
    add_loot(&mut s, "linh_thach", 123, false, x, y, now);
    s["riftLoot"][0]["x"] = json!(x);
    s["riftLoot"][0]["y"] = json!(y);
    let lid = s["riftLoot"][0]["id"].as_str().unwrap().to_owned();
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.x = x;
    p.y = y;
    sync(&mut room, &s);
    assert_eq!(
        loot_action(&mut room, &ids[0], &lid, now + 1200)["ok"],
        true
    );
    s = room.players[&ids[0]].save[SAVE].clone();
    loot_tick(&mut room, &mut s, now + 2199);
    assert!(s["riftLoot"][0]["owner"].is_null());
    loot_tick(&mut room, &mut s, now + 2200);
    assert_eq!(s["riftLoot"][0]["owner"], ids[0]);
    add_loot(&mut s, "bao_menh_phu", 1, true, x, y, now);
    s["riftLoot"][1]["owner"] = json!(ids[0]);
    sync(&mut room, &s);
    let fillers: Vec<_> = state.game_data["ITEMS"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|id| id.as_str() != "bao_menh_phu")
        .take(90)
        .cloned()
        .collect();
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.save["bag"] = json!({});
    p.save["bagSlots"] = json!(90);
    for item in &fillers {
        p.save["bag"][item] = json!(1);
    }
    grant_owned(&state, p);
    assert_eq!(
        crate::systems::combat::bag_item_count(&p.save, "bao_menh_phu"),
        0
    );
    let owned = s["riftLoot"][1]["id"].as_str().unwrap();
    assert!(p.save["flags"]["vetnutOwned"][owned].is_object());
    assert_ne!(p.save["flags"]["vetnutClaimed"][owned], true);
    p.save["bag"].as_object_mut().unwrap().remove(&fillers[0]);
    grant_owned(&state, p);
    grant_owned(&state, p);
    assert_eq!(
        crate::systems::combat::bag_item_count(&p.save, "bao_menh_phu"),
        1
    );
    assert_eq!(p.save["bound"]["bao_menh_phu"], 1);
}
#[tokio::test]
async fn source_vision_hides_distant_players_and_respects_closed_dynamic_doors() {
    let (state, mut room, ids, start) = fixture(2).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let now = start + 620_000;
    let (x, y) = spawn_point(&s);
    room.players.get_mut(&ids[0]).unwrap().x = x;
    room.players.get_mut(&ids[0]).unwrap().y = y;
    room.players.get_mut(&ids[1]).unwrap().x = x + 40.0;
    room.players.get_mut(&ids[1]).unwrap().y = y;
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[1]], now),
        Some(true)
    );
    room.players.get_mut(&ids[1]).unwrap().x = x + 300.0;
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[1]], now),
        Some(false)
    );
    let m = geometry(&s);
    let cell = m["vn"]["cuaSanh"][0][1].as_u64().unwrap();
    let (dx, dy) = (
        ((cell % 128) as f64 + 0.5) * 32.0,
        ((cell / 128) as f64 + 0.5) * 32.0,
    );
    room.players.get_mut(&ids[0]).unwrap().x = dx;
    room.players.get_mut(&ids[0]).unwrap().y = dy + 36.0;
    room.players.get_mut(&ids[1]).unwrap().x = dx;
    room.players.get_mut(&ids[1]).unwrap().y = dy - 36.0;
    sync(&mut room, &s);
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[1]], now),
        Some(false)
    );
    s["doors"]["sanh"][0] = json!(1);
    sync(&mut room, &s);
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[1]], now),
        Some(true)
    );
    let overrides = terrain_overrides(&room.players[&ids[0]].save, &room.map_id, now).unwrap();
    assert!(overrides.contains(&((cell % 128) as usize, (cell / 128) as usize, false)));
    assert_eq!(
        visible(
            &state,
            &room,
            "absent-observer",
            &room.players[&ids[1]],
            now
        ),
        Some(false)
    );
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[0]], now),
        Some(true)
    );
    room.players.get_mut(&ids[1]).unwrap().save[SAVE]["id"] = json!("vn:other-event");
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[1]], now),
        Some(false)
    );
    room.map_id = "long_uyen".into();
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[1]], now),
        None
    );
}

#[tokio::test]
async fn source_enemy_vision_matches_fog_doors_eclipse_and_admission() {
    let (state, mut room, ids, start) = fixture(1).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let now = start + 620_000;
    tick(&state, &mut room, now);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let mut enemy = room.enemies.values().next().unwrap().clone();
    let (x, y) = spawn_point(&s);
    enemy.x = x + 40.0;
    enemy.y = y;
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(true)
    );
    enemy.x = x + 300.0;
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(false)
    );
    let m = geometry(&s);
    let cell = m["vn"]["cuaSanh"][0][1].as_u64().unwrap();
    let (dx, dy) = (
        ((cell % 128) as f64 + 0.5) * 32.0,
        ((cell / 128) as f64 + 0.5) * 32.0,
    );
    room.players.get_mut(&ids[0]).unwrap().x = dx;
    room.players.get_mut(&ids[0]).unwrap().y = dy + 36.0;
    enemy.x = dx;
    enemy.y = dy - 36.0;
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(false)
    );
    s["doors"]["sanh"][0] = json!(1);
    sync(&mut room, &s);
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(true)
    );

    // Pick a public straight maze corridor to isolate eclipse radius from walls.
    let clear = (1usize..127)
        .flat_map(|ty| (1usize..124).map(move |tx| (tx, ty)))
        .find(|(tx, ty)| {
            let cell = ty * 128 + tx;
            (1..=5).contains(&m["vn"]["vung"][cell].as_u64().unwrap_or(0))
                && (0..=3).all(|d| m["vn"]["nhin"][cell + d] == 0)
        })
        .expect("public straight maze corridor");
    let (x, y) = (
        (clear.0 as f64 + 0.5) * 32.0,
        (clear.1 as f64 + 0.75) * 32.0,
    );
    room.players.get_mut(&ids[0]).unwrap().x = x;
    room.players.get_mut(&ids[0]).unwrap().y = y;
    enemy.x = x + 96.0;
    enemy.y = y;
    s["eclipses"] = json!([]);
    sync(&mut room, &s);
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(true)
    );
    s["eclipses"] = json!([now - s["readyAt"].as_i64().unwrap()]);
    sync(&mut room, &s);
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(false)
    );
    enemy.x = x + 32.0;
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(true)
    );
    assert_eq!(
        enemy_visible(&state, &room, "absent-observer", &enemy, now),
        Some(false)
    );
    let i = mi(&s, &ids[0]).unwrap();
    s["roster"][i]["left"] = json!(true);
    sync(&mut room, &s);
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(false)
    );
    s["roster"][i]["left"] = json!(false);
    sync(&mut room, &s);
    room.players.get_mut(&ids[0]).unwrap().khu += 1;
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &enemy, now),
        Some(false)
    );
    room.map_id = "long_uyen".into();
    assert_eq!(enemy_visible(&state, &room, &ids[0], &enemy, now), None);
}

#[tokio::test]
async fn entrance_status_is_due_only_and_rolls_back_with_world_commit() {
    let (state, mut room, ids, start) = fixture(1).await;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut(&ids[0]).unwrap().tx = tx;
    let before = room.social_runtime.clone();
    tick(&state, &mut room, start);
    assert_eq!(room.social_runtime, before);
    assert!(rx.try_recv().is_err());
    for fail in [true, false] {
        test_support::fail_writes(&state, fail);
        let mut draft = crate::systems::combat::CombatDraft::new(&room);
        draft.room.players.get_mut(&ids[0]).unwrap().hp -= 1.0;
        tick_status(&state, &mut draft.room, start);
        assert!(rx.try_recv().is_err());
        assert_eq!(draft.room.social_runtime["vetnut_status_at"], start);
        assert_eq!(
            draft.publish(&state, &mut room, "vetnut.test_status"),
            !fail
        );
        if fail {
            assert_eq!(room.players[&ids[0]].hp, 100.0);
            assert!(!room.social_runtime.contains_key("vetnut_status_at"));
            assert!(rx.try_recv().is_err());
        }
    }
    let packet: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
    assert_eq!(packet["op"], "vetnut");
    assert_eq!(packet["act"], "st");
    assert_eq!(packet["serverNow"], start);
    assert_eq!(room.social_runtime["vetnut_status_at"], start);
    assert!(rx.try_recv().is_err());
    let before = room.social_runtime.clone();
    tick_status(&state, &mut room, start + 4999);
    tick_status(&state, &mut room, start - 1);
    assert_eq!(room.social_runtime, before);
    assert!(rx.try_recv().is_err());
    room.players.clear();
    tick_status(&state, &mut room, start + 5000);
    assert_eq!(room.social_runtime, before);
}

async fn boss_fixture(n: usize) -> (Arc<AppState>, MapRoom, Vec<String>, i64, String) {
    let (state, mut room, ids, start) = fixture(n).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let now = start + 610_001;
    s["phase"] = json!("DANG");
    s["doors"]["sanh"] = json!([1, 1, 1, 1, 1]);
    let i = s["mobs"]
        .as_array()
        .unwrap()
        .iter()
        .position(|m| m["role"] == "boss")
        .unwrap();
    s["mobs"][i]["hp"] = json!(100.0);
    s["mobs"][i]["max"] = json!(100.0);
    let enemy = s["mobs"][i]["id"].as_str().unwrap().to_owned();
    checkpoint(&state, &mut room, &mut s);
    tick(&state, &mut room, now);
    (state, room, ids, now, enemy)
}

#[tokio::test]
async fn boss_currency_uses_real_capped_per_boss_top_three_with_stable_ties() {
    let (state, mut room, ids, now, enemy) = boss_fixture(6).await;
    let before: Vec<_> = ids
        .iter()
        .map(|id| room.players[id].save["stones"].as_i64().unwrap_or(0))
        .collect();
    // Global bossDamage must not give a noncontributor a place for this boss.
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    s["roster"][5]["bossDamage"] = json!(1e15);
    checkpoint(&state, &mut room, &mut s);
    for (i, amount) in [40.0, 20.0, 20.0, 10.0, 1e12].into_iter().enumerate() {
        hit(
            &state,
            &mut room,
            &ids[i],
            &enemy,
            amount,
            now + i as i64 + 1,
        );
    }
    let s = room.players[&ids[0]].save[SAVE].clone();
    let rewards = s["bossRewards"].as_array().unwrap();
    assert_eq!(rewards.len(), 3);
    for (rank, n) in BOSS_STONES.into_iter().enumerate() {
        assert_eq!(rewards[rank]["owner"], ids[rank]);
        assert_eq!(rewards[rank]["n"], n);
        assert_eq!(
            room.players[&ids[rank]].save["stones"],
            before[rank] + n as i64
        );
    }
    for i in 3..ids.len() {
        assert_eq!(room.players[&ids[i]].save["stones"], before[i]);
    }
    let mob = s["mobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == enemy)
        .unwrap();
    assert_eq!(mob["damage"][&ids[4]], 10.0);
    assert_eq!(mob["bossSettled"], true);
    assert!(s["riftLoot"].as_array().unwrap().is_empty());
    hit(&state, &mut room, &ids[0], &enemy, 1e12, now + 10);
    assert_eq!(
        room.players[&ids[0]].save[SAVE]["bossRewards"],
        s["bossRewards"]
    );
    assert_eq!(room.players[&ids[0]].save["stones"], before[0] + 300);
    let mut pool = s.clone();
    chest_loot(&mut pool, now + 11);
    assert_eq!(pool["bossRewards"], s["bossRewards"]);
    assert_eq!(
        pool["riftLoot"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["item"] == "linh_thach")
            .count(),
        12
    );
}

#[tokio::test]
async fn boss_currency_offline_inbox_and_claim_rollback_survive_restart_with_full_bag() {
    let (state, mut room, ids, now, enemy) = boss_fixture(4).await;
    let fillers: Vec<_> = state.game_data["ITEMS"]
        .as_object()
        .unwrap()
        .keys()
        .take(90)
        .cloned()
        .collect();
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.save["bag"] = json!({});
    p.save["bagSlots"] = json!(90);
    for item in fillers {
        p.save["bag"][&item] = json!(1);
    }
    let bag = p.save["bag"].clone();
    let initial_stones = p.save["stones"].as_i64().unwrap_or(0);
    for (i, amount) in [40.0, 30.0, 20.0].into_iter().enumerate() {
        hit(
            &state,
            &mut room,
            &ids[i],
            &enemy,
            amount,
            now + i as i64 + 1,
        );
    }
    let mut returning = room.players.remove(&ids[0]).unwrap();
    room.players.remove(&ids[2]);
    state.accounts.get_mut(&ids[0]).unwrap().save["flags"]["unrelatedOffline"] = json!(77);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut(&ids[3]).unwrap().tx = tx;
    test_support::fail_writes(&state, true);
    hit(&state, &mut room, &ids[3], &enemy, 1e12, now + 10);
    assert!(!room.enemies[&enemy].dead);
    assert!(room.players[&ids[3]].save[SAVE]["bossRewards"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(
        state.accounts.get(&ids[0]).unwrap().save["flags"]["vetnutOwned"]
            .as_object()
            .is_none_or(|m| m.is_empty())
    );
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    hit(&state, &mut room, &ids[3], &enemy, 1e12, now + 11);
    let s = room.players[&ids[3]].save[SAVE].clone();
    let receipt = s["bossRewards"][0]["id"].as_str().unwrap().to_owned();
    assert_eq!(s["bossRewards"][0]["owner"], ids[0]);
    let account = state.accounts.get(&ids[0]).unwrap();
    assert_eq!(account.save["flags"]["vetnutOwned"][&receipt]["n"], 300);
    assert_ne!(account.save["flags"]["vetnutClaimed"][&receipt], true);
    assert_eq!(account.save["flags"]["unrelatedOffline"], 77);
    assert_eq!(account.save["stones"], initial_stones);
    assert_eq!(account.save["bag"], bag);
    drop(account);
    let state = test_support::restart(&state);
    returning.save = state.accounts.get(&ids[0]).unwrap().save.clone();
    assert_eq!(returning.save["flags"]["vetnutOwned"][&receipt]["n"], 300);
    recover_save(&state, &mut returning.save, &ids[0], now + 12);
    assert_eq!(returning.save[SAVE]["bossRewards"], s["bossRewards"]);
    room.players.insert(ids[0].clone(), returning);
    test_support::fail_writes(&state, true);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "xem",
            &json!({}),
            now + 13
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save["stones"], initial_stones);
    assert_ne!(
        room.players[&ids[0]].save["flags"]["vetnutClaimed"][&receipt],
        true
    );
    test_support::fail_writes(&state, false);
    for at in [now + 14, now + 15] {
        assert_eq!(
            handle(&state, &mut room, &ids[0], "vetnut", "xem", &json!({}), at).unwrap()["ok"],
            true
        );
    }
    assert_eq!(room.players[&ids[0]].save["stones"], initial_stones + 300);
    assert_eq!(room.players[&ids[0]].save["bag"], bag);
    assert_eq!(
        room.players[&ids[0]].save["flags"]["vetnutClaimed"][&receipt],
        true
    );
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get(&ids[0]).unwrap().save["stones"],
        initial_stones + 300
    );
    hit(&restarted, &mut room, &ids[3], &enemy, 1e12, now + 16);
    assert_eq!(
        room.players[&ids[3]].save[SAVE]["bossRewards"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(room.players[&ids[0]].save["stones"], initial_stones + 300);
}

#[tokio::test]
async fn online_other_room_recovers_canonical_boss_currency_after_event_end() {
    let (state, mut room, ids, now, enemy) = boss_fixture(2).await;
    hit(&state, &mut room, &ids[0], &enemy, 80.0, now + 1);
    let mut elsewhere = room.players.remove(&ids[0]).unwrap();
    let before = elsewhere.save["stones"].as_i64().unwrap_or(0);
    elsewhere.map_id = "tan_vien".into();
    elsewhere.khu = 1;
    state
        .online_users
        .insert(ids[0].clone(), (elsewhere.map_id.clone(), elsewhere.khu));
    hit(&state, &mut room, &ids[1], &enemy, 1e12, now + 2);
    let receipt = room.players[&ids[1]].save[SAVE]["bossRewards"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(state.accounts.get(&ids[0]).unwrap().save["flags"]["vetnutOwned"][&receipt].is_null());
    let mut other = state.get_or_create_room("tan_vien", 1).read().await.clone();
    other.players.insert(ids[0].clone(), elsewhere);
    let late = room.players[&ids[1]].save[SAVE]["end"].as_i64().unwrap() + 1;
    for at in [late, late + 1] {
        assert_eq!(
            handle(&state, &mut other, &ids[0], "vetnut", "xem", &json!({}), at).unwrap()["ok"],
            true
        );
    }
    assert_eq!(
        other.players[&ids[0]].save["flags"]["vetnutOwned"][&receipt]["n"],
        300
    );
    assert_eq!(
        other.players[&ids[0]].save["flags"]["vetnutClaimed"][&receipt],
        true
    );
    assert_eq!(other.players[&ids[0]].save["stones"], before + 300);
}

#[tokio::test]
async fn legacy_replacement_retains_unseen_online_boss_inbox_only_after_successful_commit() {
    let (state, mut room, ids, now, enemy) = boss_fixture(2).await;
    hit(&state, &mut room, &ids[0], &enemy, 80.0, now + 1);
    let mut elsewhere = room.players.remove(&ids[0]).unwrap();
    let old_event = elsewhere.save[SAVE]["id"].clone();
    let before_stones = elsewhere.save["stones"].as_i64().unwrap_or(0);
    elsewhere.map_id = "tan_vien".into();
    elsewhere.khu = 1;
    elsewhere.save[SAVE]["active"] = json!(false);
    elsewhere.save[SAVE]["done"] = json!(true);
    elsewhere.save[SAVE]["phase"] = json!("KET");
    state
        .online_users
        .insert(ids[0].clone(), (elsewhere.map_id.clone(), elsewhere.khu));
    hit(&state, &mut room, &ids[1], &enemy, 1e12, now + 2);
    let mut s = room.players[&ids[1]].save[SAVE].clone();
    let receipt = s["bossRewards"][0]["id"].as_str().unwrap().to_owned();
    s["done"] = json!(true);
    s["active"] = json!(false);
    s["phase"] = json!("KET");
    s["finishedAt"] = json!(now + 3);
    checkpoint(&state, &mut room, &mut s);
    let mut other = state.get_or_create_room("tan_vien", 1).read().await.clone();
    other.players.insert(ids[0].clone(), elsewhere);
    let late = s["end"].as_i64().unwrap() + 1;
    let before = other.players[&ids[0]].save.clone();
    assert!(before["flags"]["vetnutOwned"][&receipt].is_null());
    test_support::fail_writes(&state, true);
    assert_eq!(
        super::super::handle(
            &state,
            &mut other,
            &ids[0],
            "huyetsac.vao",
            &json!({}),
            late
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(other.players[&ids[0]].save, before);
    assert_eq!(other.players[&ids[0]].save[SAVE]["id"], old_event);
    assert!(state.accounts.get(&ids[0]).unwrap().save["flags"]["vetnutOwned"][&receipt].is_null());
    test_support::fail_writes(&state, false);
    let result = super::super::handle(
        &state,
        &mut other,
        &ids[0],
        "huyetsac.vao",
        &json!({}),
        late + 1,
    )
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(other.players[&ids[0]].save[SAVE]["kind"], "huyetsac");
    assert_ne!(other.players[&ids[0]].save[SAVE]["id"], old_event);
    assert_eq!(
        other.players[&ids[0]].save["flags"]["vetnutOwned"][&receipt]["n"],
        300
    );
    assert_ne!(
        other.players[&ids[0]].save["flags"]["vetnutClaimed"][&receipt],
        true
    );
    assert_eq!(other.players[&ids[0]].save["stones"], before_stones - 100);
    for at in [late + 2, late + 3] {
        assert_eq!(
            handle(&state, &mut other, &ids[0], "vetnut", "xem", &json!({}), at).unwrap()["ok"],
            true
        );
    }
    assert_eq!(
        other.players[&ids[0]].save["stones"],
        before_stones - 100 + 300
    );
    assert_eq!(
        other.players[&ids[0]].save["flags"]["vetnutClaimed"][&receipt],
        true
    );
    assert_eq!(other.players[&ids[0]].save[SAVE]["kind"], "huyetsac");
}

#[tokio::test]
async fn exhausted_owner_replaces_activity_before_boss_death_and_recovers_durable_inbox() {
    let (state, mut room, ids, now, enemy) = boss_fixture(2).await;
    hit(&state, &mut room, &ids[0], &enemy, 80.0, now + 1);
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    let i = mi(&s, &ids[0]).unwrap();
    s["roster"][i]["lives"] = json!(0);
    checkpoint(&state, &mut room, &mut s);
    let mut elsewhere = room.players.remove(&ids[0]).unwrap();
    assert_eq!(elsewhere.save[SAVE]["active"], false);
    assert_eq!(elsewhere.save[SAVE]["done"], true);
    elsewhere.map_id = "tan_vien".into();
    elsewhere.khu = 1;
    state
        .online_users
        .insert(ids[0].clone(), (elsewhere.map_id.clone(), elsewhere.khu));
    let mut other = state.get_or_create_room("tan_vien", 1).read().await.clone();
    other.players.insert(ids[0].clone(), elsewhere);
    let started = super::super::handle(
        &state,
        &mut other,
        &ids[0],
        "huyetsac.vao",
        &json!({}),
        now + 2,
    )
    .unwrap();
    assert_eq!(started["ok"], true, "{started}");
    let legacy = other.players[&ids[0]].save[SAVE]["id"].clone();
    assert_eq!(other.players[&ids[0]].save[SAVE]["kind"], "huyetsac");
    let mut old_cache = other.players[&ids[0]].clone();
    let before_stones = old_cache.save["stones"].as_i64().unwrap_or(0);
    let inbox_key = format!("vetnut_inbox_{}", ids[0]);
    assert!(state.runtime_document(&inbox_key).is_none());
    test_support::fail_writes(&state, true);
    hit(&state, &mut room, &ids[1], &enemy, 1e12, now + 3);
    assert!(!room.enemies[&enemy].dead);
    assert!(state.runtime_document(&inbox_key).is_none());
    assert!(room.players[&ids[1]].save[SAVE]["bossRewards"]
        .as_array()
        .unwrap()
        .is_empty());
    test_support::fail_writes(&state, false);
    hit(&state, &mut room, &ids[1], &enemy, 1e12, now + 4);
    assert!(room.enemies[&enemy].dead);
    let receipt = room.players[&ids[1]].save[SAVE]["bossRewards"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let durable = state.runtime_document(&inbox_key).unwrap();
    assert_eq!(durable["owner"], ids[0]);
    assert_eq!(durable["vetnutOwned"][&receipt]["n"], 300);
    assert!(old_cache.save["flags"]["vetnutOwned"][&receipt].is_null());
    // A transport still holding its newer activity may save after settlement.
    // The independent journal remains authoritative across that stale write.
    old_cache.save["flags"]["afterBossLocalProgress"] = json!(91);
    let mut stale_writers = vec![old_cache];
    assert_eq!(
        state
            .transact_players_state(&mut stale_writers, |_| (json!({"ok":true}), true))
            .unwrap()["ok"],
        true
    );
    assert!(state.accounts.get(&ids[0]).unwrap().save["flags"]["vetnutOwned"][&receipt].is_null());
    assert_eq!(state.runtime_document(&inbox_key), Some(durable.clone()));
    let state = test_support::restart(&state);
    let mut returning = stale_writers.remove(0);
    returning.save = state.accounts.get(&ids[0]).unwrap().save.clone();
    assert_eq!(returning.save[SAVE]["id"], legacy);
    assert_eq!(returning.save["flags"]["afterBossLocalProgress"], 91);
    other.players.insert(ids[0].clone(), returning);
    for at in [now + 5, now + 6] {
        assert_eq!(
            handle(&state, &mut other, &ids[0], "vetnut", "xem", &json!({}), at).unwrap()["ok"],
            true
        );
    }
    assert_eq!(other.players[&ids[0]].save["stones"], before_stones + 300);
    assert_eq!(
        other.players[&ids[0]].save["flags"]["vetnutClaimed"][&receipt],
        true
    );
    assert_eq!(
        other.players[&ids[0]].save["flags"]["afterBossLocalProgress"],
        91
    );
    assert_eq!(other.players[&ids[0]].save[SAVE]["id"], legacy);
    assert_eq!(other.players[&ids[0]].save[SAVE]["kind"], "huyetsac");
    hit(&state, &mut room, &ids[1], &enemy, 1e12, now + 7);
    assert_eq!(state.runtime_document(&inbox_key), Some(durable));
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get(&ids[0]).unwrap().save["stones"],
        before_stones + 300
    );
}

async fn replaced_zero_life_boss_fixture() -> (Arc<AppState>, MapRoom, String, String, i64) {
    let (state, mut room, ids, now, enemy) = boss_fixture(2).await;
    let id = ids[0].clone();
    hit(&state, &mut room, &id, &enemy, 80.0, now + 1);
    let mut s = room.players[&id].save[SAVE].clone();
    let member_index = mi(&s, &id).unwrap();
    s["roster"][member_index]["lives"] = json!(1);
    checkpoint(&state, &mut room, &mut s);
    let mut draft = crate::systems::combat::CombatDraft::new(&room);
    let p = draft.room.players.get_mut(&id).unwrap();
    p.hp = 0.0;
    crate::systems::combat::knock_down_player(p, now + 1000);
    assert!(draft.publish(&state, &mut room, "vetnut.test_last_down"));
    tick(&state, &mut room, now + 1000);
    assert_eq!(room.players[&id].save[SAVE]["lives"], 0);
    assert_eq!(room.players[&id].save[SAVE]["active"], false);
    assert_eq!(room.players[&id].save[SAVE]["phase"], "DANG");
    tick(&state, &mut room, now + 9000);
    let mut elsewhere = room.players.remove(&id).unwrap();
    assert!(!elsewhere.downed);
    assert!(elsewhere.hp > 0.0);
    assert!(elsewhere.save[SAVE]["pendingWarp"].is_object());
    crate::systems::social_activities::ack_activity_warp(&mut elsewhere);
    elsewhere.map_id = "tan_vien".into();
    elsewhere.khu = 1;
    elsewhere.last_combat_ms = 0;
    elsewhere.save["exp"] = json!(777);
    elsewhere.save["flags"]["progressAfterRift"] = json!({"quest":19,"step":4});
    state
        .online_users
        .insert(id.clone(), ("tan_vien".into(), 1));
    let mut other = state.get_or_create_room("tan_vien", 1).read().await.clone();
    other.players.insert(id.clone(), elsewhere);
    // Real public queue admission replaces svActivity before the boss dies.
    let result = super::super::handle(
        &state,
        &mut other,
        &id,
        "chientruong.vao",
        &json!({}),
        now + 9001,
    )
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(other.players[&id].save[SAVE]["kind"], "chientruong");
    hit(&state, &mut room, &ids[1], &enemy, 1e12, now + 10_000);
    let mut s = room.players[&ids[1]].save[SAVE].clone();
    let receipt = s["bossRewards"][0]["id"].as_str().unwrap().to_owned();
    assert_eq!(s["bossRewards"][0]["owner"], id);
    assert!(state.accounts.get(&id).unwrap().save["flags"]["vetnutOwned"][&receipt].is_null());
    s["done"] = json!(true);
    s["active"] = json!(false);
    s["phase"] = json!("KET");
    s["finishedAt"] = json!(now + 10_001);
    checkpoint(&state, &mut room, &mut s);
    // Durable inboxes must work beyond a finite calendar recovery window.
    (state, other, id, receipt, now + 90 * DAY)
}

fn commit_world_status(state: &AppState, room: &mut MapRoom, now: i64) -> bool {
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    crate::systems::social_activities::tick_world_status(state, &mut draft.room, now);
    draft.publish(state, room, "vetnut.test_reward_world")
}

#[tokio::test]
async fn zero_life_replacement_receives_later_boss_reward_once_in_owner_world_transaction() {
    let (state, mut other, id, receipt, late) = replaced_zero_life_boss_fixture().await;
    let before = other.players[&id].save.clone();
    let persisted_before = other.players[&id].persisted_save();
    let stones = before["stones"].as_i64().unwrap_or(0);
    let runtime = other.social_runtime.clone();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    other.players.get_mut(&id).unwrap().tx = tx;
    test_support::fail_writes(&state, true);
    assert!(!commit_world_status(&state, &mut other, late));
    assert_eq!(other.players[&id].save, before);
    assert_eq!(other.social_runtime, runtime);
    assert_eq!(state.accounts.get(&id).unwrap().save, persisted_before);
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    assert!(commit_world_status(&state, &mut other, late + 5000));
    let save = &other.players[&id].save;
    assert_eq!(save["stones"], stones + 300);
    assert_eq!(save[SAVE], before[SAVE]);
    assert_eq!(save["exp"], 777);
    assert_eq!(
        save["flags"]["progressAfterRift"],
        before["flags"]["progressAfterRift"]
    );
    assert_eq!(save["flags"]["vetnutOwned"][&receipt]["n"], 300);
    assert_eq!(save["flags"]["vetnutClaimed"][&receipt], true);
    let mut claims = 0;
    while let Ok(packet) = rx.try_recv() {
        let packet: Value = serde_json::from_str(&packet).unwrap();
        claims += usize::from(packet["op"] == "vetnut" && packet["act"] == "nhat");
    }
    assert_eq!(claims, 1);
    for at in [late + 5001, late + 10_000] {
        assert!(commit_world_status(&state, &mut other, at));
    }
    while let Ok(packet) = rx.try_recv() {
        let packet: Value = serde_json::from_str(&packet).unwrap();
        assert!(packet["op"] != "vetnut" || packet["act"] != "nhat");
    }
    let restarted = test_support::restart(&state);
    let mut saved = restarted.accounts.get(&id).unwrap().save.clone();
    crate::systems::social_activities::recover_activity_save(
        &restarted,
        &mut saved,
        &id,
        late + DAY,
    );
    assert_eq!(saved, other.players[&id].persisted_save());
    assert_eq!(saved["stones"], stones + 300);
}

#[tokio::test]
async fn replaced_activity_login_reserves_old_event_receipts_before_durable_claim() {
    let (state, mut other, id, receipt, late) = replaced_zero_life_boss_fixture().await;
    let state = test_support::restart(&state);
    let before = state.accounts.get(&id).unwrap().save.clone();
    let stones = before["stones"].as_i64().unwrap_or(0);
    let mut recovered = before.clone();
    crate::systems::social_activities::recover_activity_save(&state, &mut recovered, &id, late);
    assert_eq!(recovered[SAVE], before[SAVE]);
    assert_eq!(recovered["exp"], before["exp"]);
    assert_eq!(recovered["stones"], stones);
    assert_eq!(recovered["flags"]["vetnutOwned"][&receipt]["n"], 300);
    assert_ne!(recovered["flags"]["vetnutClaimed"][&receipt], true);
    // Recovery does not write or award outside the current owner's transaction.
    assert_eq!(state.accounts.get(&id).unwrap().save, before);
    other.players.get_mut(&id).unwrap().save = recovered;
    assert!(commit_world_status(&state, &mut other, late));
    assert!(commit_world_status(&state, &mut other, late + 1));
    assert_eq!(other.players[&id].save["stones"], stones + 300);
    assert_eq!(other.players[&id].save[SAVE], before[SAVE]);
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get(&id).unwrap().save["stones"],
        stones + 300
    );
}

#[tokio::test]
async fn legacy_current_event_recovers_owned_receipts_without_a_durable_inbox() {
    let (state, mut room, ids, start) = fixture(1).await;
    let id = &ids[0];
    enter_all(&state, &mut room, &ids, start);
    let mut legacy = room.players[id].save.clone();
    let event = legacy[SAVE]["id"].as_str().unwrap().to_owned();
    let mut s = legacy[SAVE].clone();
    let receipt = format!("{event}:fixture:owned");
    s["bossRewards"] = json!([{"id":receipt,"item":"linh_thach","n":300,"owner":id}]);
    s["done"] = json!(true);
    checkpoint(&state, &mut room, &mut s);
    assert!(state
        .runtime_document(&format!("vetnut_inbox_{id}"))
        .is_none());
    let before = legacy.clone();
    recover_save(&state, &mut legacy, id, start + 90 * DAY);
    assert_eq!(legacy["flags"]["vetnutOwned"][&receipt]["n"], 300);
    assert_ne!(legacy["flags"]["vetnutClaimed"][&receipt], true);
    assert_eq!(legacy["stones"], before["stones"]);
    assert_eq!(legacy["bag"], before["bag"]);
    assert_eq!(legacy[SAVE]["return"], before[SAVE]["return"]);
    let stones = before["stones"].as_i64().unwrap_or(0);
    let replacement = json!({"id":"new-activity","kind":"chientruong","active":true});
    legacy[SAVE] = replacement.clone();
    room.players.get_mut(id).unwrap().save = legacy;
    for at in [start + 90 * DAY, start + 90 * DAY + 1] {
        assert!(commit_world_status(&state, &mut room, at));
    }
    assert_eq!(room.players[id].save[SAVE], replacement);
    assert_eq!(room.players[id].save["stones"], stones + 300);
    assert_eq!(
        room.players[id].save["flags"]["vetnutClaimed"][&receipt],
        true
    );
}

async fn currency_fixture(n: usize) -> (Arc<AppState>, MapRoom, Vec<String>, i64, String, String) {
    let (state, mut room, ids, start) = fixture(n).await;
    enter_all(&state, &mut room, &ids, start);
    into_map(&mut room, &ids);
    let now = start + 620_000;
    let mut s = room.players[&ids[0]].save[SAVE].clone();
    s["phase"] = json!("HOM");
    s["heartbeat"] = json!(now + 1200);
    let map = geometry(&s);
    let (x, y) = (
        map["vn"]["ruong"]["x"].as_f64().unwrap(),
        map["vn"]["ruong"]["y"].as_f64().unwrap(),
    );
    for m in s["roster"].as_array_mut().unwrap() {
        m["contribution"] = json!(100.0);
        m["lastSeen"] = json!(now + 1200);
    }
    for p in room.players.values_mut() {
        p.x = x;
        p.y = y;
    }
    for _ in 0..2 {
        add_loot(&mut s, "linh_thach", 123, false, x, y, now);
    }
    for l in s["riftLoot"].as_array_mut().unwrap() {
        l["x"] = json!(x);
        l["y"] = json!(y);
    }
    let first = s["riftLoot"][0]["id"].as_str().unwrap().to_owned();
    let second = s["riftLoot"][1]["id"].as_str().unwrap().to_owned();
    checkpoint(&state, &mut room, &mut s);
    (state, room, ids, now, first, second)
}

fn packets(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut rows = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        rows.push(serde_json::from_str(&packet).unwrap());
    }
    rows
}

#[tokio::test]
async fn currency_channels_are_exclusive_visible_and_cancel_atomically_on_move_or_disconnect() {
    let (state, mut room, ids, now, first, second) = currency_fixture(3).await;
    let x = room.players[&ids[0]].x;
    let far = if x > 2048.0 { x - 1000.0 } else { x + 1000.0 };
    room.players.get_mut(&ids[2]).unwrap().x = far;
    let (tx0, mut rx0) = tokio::sync::mpsc::unbounded_channel();
    let (tx1, mut rx1) = tokio::sync::mpsc::unbounded_channel();
    let (tx2, mut rx2) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut(&ids[0]).unwrap().tx = tx0;
    room.players.get_mut(&ids[1]).unwrap().tx = tx1;
    room.players.get_mut(&ids[2]).unwrap().tx = tx2;
    test_support::fail_writes(&state, true);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "nhat",
            &json!({"id":first}),
            now + 1200
        )
        .unwrap()["ok"],
        false
    );
    assert!(room.players[&ids[0]].save[SAVE]["roster"][0]["channel"].is_null());
    assert!(packets(&mut rx1).is_empty());
    assert!(packets(&mut rx2).is_empty());
    test_support::fail_writes(&state, false);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "nhat",
            &json!({"id":first}),
            now + 1200
        )
        .unwrap()["ok"],
        true
    );
    assert!(packets(&mut rx1)
        .iter()
        .any(|p| p["act"] == "vanNguoi" && p["id"] == ids[0] && p["ms"] == 1000));
    assert!(!packets(&mut rx2).iter().any(|p| p["act"] == "vanNguoi"));
    let blocked = handle(
        &state,
        &mut room,
        &ids[1],
        "vetnut",
        "nhat",
        &json!({"id":first}),
        now + 1201,
    )
    .unwrap();
    assert_eq!(blocked["ok"], false);
    assert_eq!(blocked["why"], "Người khác đang vận đống này.");
    room.players.get_mut(&ids[1]).unwrap().x = far;
    tick(&state, &mut room, now + 1400);
    assert!(packets(&mut rx1)
        .iter()
        .any(|p| p["act"] == "vanNguoi" && p["id"] == ids[0] && p["ms"] == 0));
    room.players.get_mut(&ids[1]).unwrap().x = x;
    tick(&state, &mut room, now + 1650);
    assert!(packets(&mut rx1)
        .iter()
        .any(|p| p["act"] == "vanNguoi" && p["id"] == ids[0] && p["ms"] == 550));
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "nhat",
            &json!({"id":second}),
            now + 1700
        )
        .unwrap()["why"],
        "Đang vận."
    );
    room.players.get_mut(&ids[0]).unwrap().x += 7.0;
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, now + 1900);
    assert!(room.players[&ids[0]].save[SAVE]["roster"][0]["channel"].is_object());
    assert!(packets(&mut rx1).is_empty());
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, now + 2150);
    assert!(room.players[&ids[0]].save[SAVE]["roster"][0]["channel"].is_null());
    assert!(packets(&mut rx1)
        .iter()
        .any(|p| p["act"] == "vanNguoi" && p["id"] == ids[0] && p["ms"] == 0));
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[1],
            "vetnut",
            "nhat",
            &json!({"id":first}),
            now + 2200
        )
        .unwrap()["ok"],
        true
    );
    packets(&mut rx0);
    room.players.remove(&ids[1]);
    tick(&state, &mut room, now + 2500);
    assert!(packets(&mut rx0)
        .iter()
        .any(|p| p["act"] == "vanNguoi" && p["id"] == ids[1] && p["ms"] == 0));
    assert!(room.players[&ids[0]].save[SAVE]["roster"][1]["channel"].is_null());
    assert!(room.players[&ids[0]].save[SAVE]["riftLoot"][0]["owner"].is_null());
    room.players.get_mut(&ids[0]).unwrap().x = x;
    let stones = room.players[&ids[0]].save["stones"].as_i64().unwrap_or(0);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "nhat",
            &json!({"id":first}),
            now + 2600
        )
        .unwrap()["ok"],
        true
    );
    tick(&state, &mut room, now + 3600);
    assert_eq!(
        room.players[&ids[0]].save[SAVE]["riftLoot"][0]["owner"],
        ids[0]
    );
    assert_eq!(room.players[&ids[0]].save["stones"], stones + 123);
    assert!(!packets(&mut rx2).iter().any(|p| p["act"] == "vanNguoi"));
}

#[tokio::test]
async fn currency_reassignment_retires_a_moved_channel_before_the_next_tick() {
    let (state, mut room, ids, now, first, _) = currency_fixture(2).await;
    let x = room.players[&ids[0]].x;
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "vetnut",
            "nhat",
            &json!({"id":first}),
            now + 1200
        )
        .unwrap()["ok"],
        true
    );
    room.players.get_mut(&ids[0]).unwrap().x += 7.0;
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[1],
            "vetnut",
            "nhat",
            &json!({"id":first}),
            now + 1201
        )
        .unwrap()["ok"],
        true
    );
    room.players.get_mut(&ids[0]).unwrap().x = x;
    assert!(room.players[&ids[0]].save[SAVE]["roster"][0]["channel"].is_null());
    let mut s = room.players[&ids[1]].save[SAVE].clone();
    loot_tick(&mut room, &mut s, now + 2201);
    assert_eq!(s["riftLoot"][0]["owner"], ids[1]);
    assert!(s["roster"][0]["channel"].is_null());
    assert!(s["roster"][1]["channel"].is_null());
}
