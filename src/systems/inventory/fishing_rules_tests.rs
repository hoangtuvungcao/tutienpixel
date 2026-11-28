use super::*;
use crate::state::test_support;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

fn lake_player(state: &Arc<AppState>) -> OnlinePlayer {
    let mut p = test_support::player(state);
    p.map_id = LAKE.into();
    p.khu = 1;
    p.x = 18.5 * 32.0;
    p.y = 14.5 * 32.0;
    p.save["realm"] = json!("luyen_khi_7");
    p.save["bag"] = json!({"tay_tam_dan":3,"vc_moi_ngoc_ha":3});
    p.save["flags"] = json!({"unrelated":true});
    p
}

fn spirit(weight: u32) -> Catch {
    Catch {
        species: LINH[0],
        grade: "linh",
        item: "linh_ngu",
        weight,
    }
}

fn controlled(rolls: &[f64]) -> Option<Catch> {
    let mut rolls = rolls.iter().copied();
    roll_catch(|| rolls.next().expect("unexpected random draw"))
}

async fn fixture() -> (
    Arc<AppState>,
    Arc<RwLock<MapRoom>>,
    mpsc::UnboundedReceiver<String>,
) {
    let state = test_support::state();
    let room = state.get_or_create_room(LAKE, 1);
    let mut p = lake_player(&state);
    let (tx, rx) = mpsc::unbounded_channel();
    p.tx = tx;
    let mut account = state.create_or_get_guest("fishing-fixture", &Default::default());
    state.accounts.remove(&account.user_id);
    account.user_id = p.user_id.clone();
    account.save = p.persisted_save();
    account.map_id = p.map_id.clone();
    account.khu = p.khu;
    account.x = p.x;
    account.y = p.y;
    state.accounts.insert(account.user_id.clone(), account);
    state.try_save_accounts().unwrap();
    room.write().await.players.insert(p.id.clone(), p);
    (state, room, rx)
}

async fn call(state: &Arc<AppState>, room: &Arc<RwLock<MapRoom>>, cmd: &str, args: Value) -> Value {
    super::super::handle_inventory_cmd(state, room, "test-player", cmd, &args)
        .await
        .unwrap()
}

fn drain(rx: &mut mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut packets = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        packets.push(serde_json::from_str(&packet).unwrap());
    }
    packets
}

#[test]
fn public_legacy_rates_and_local_weight_band_boundaries_are_explicit() {
    assert!(controlled(&[0.8]).is_none());
    assert!(controlled(&[0.999]).is_none());
    let low = controlled(&[0.0, 0.0, 0.0, 0.0]).unwrap();
    assert_eq!(low, spirit(10_000));
    let high = controlled(&[0.799999, 0.049999, 0.999999, 0.999999]).unwrap();
    assert_eq!(high.species, LINH[3]);
    assert_eq!(high.weight, 19_999);
    let common = controlled(&[0.0, 0.05, 0.999999, 0.999999]).unwrap();
    assert_eq!(
        (common.item, common.species, common.weight),
        ("ca_song", PHAM[3], 9_999)
    );
}

#[test]
fn record_updates_are_monotonic_and_require_the_actual_inventory_reward() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    assert_eq!(award(&state, &mut p, spirit(15_000))["ok"], true);
    assert_eq!(award(&state, &mut p, spirit(10_000))["pho"]["kyLuc"], false);
    assert_eq!(p.save["flags"]["nguPho"][LINH[0]], 15_000);
    assert_eq!(p.save["flags"]["linh_ngu_cau_duoc"], 2);
    assert_eq!(p.save["flags"]["unrelated"], true);
    assert_eq!(bag_item_count(&p.save, "linh_ngu"), 2);
    assert!(super::super::quest_rules::later_stage_complete(
        &state, &p, 29
    ));
    p.save["bag"]["linh_ngu"] = json!(9_999);
    let before = p.save.clone();
    assert_eq!(award(&state, &mut p, spirit(19_999))["ok"], false);
    assert_eq!(
        p.save, before,
        "a rejected bag reward must not raise a record"
    );
}

#[test]
fn basic_cast_keeps_water_cadence_and_miss_validation() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    assert!(near_water(&state, &p));
    assert_eq!(
        catch_at(&state, &mut p, 10_000, || panic!("no first-cast RNG"))["waiting"],
        true
    );
    let before = p.save.clone();
    assert_eq!(
        catch_at(&state, &mut p, 12_999, || panic!("no early RNG"))["ok"],
        false
    );
    assert_eq!(p.save, before);
    assert_eq!(catch_at(&state, &mut p, 13_000, || None)["missed"], true);
    assert!(p.save["flags"]["nguPho"].is_null());
    assert_eq!(
        catch_at(&state, &mut p, 16_000, || Some(spirit(10_000)))["can"],
        10_000
    );
    p.map_id = "not-a-map".into();
    let before = p.save.clone();
    assert_eq!(
        catch_at(&state, &mut p, 20_000, || panic!("no terrain RNG"))["ok"],
        false
    );
    assert_eq!(p.save, before);
}

#[test]
fn lake_cast_validates_bait_location_realm_strength_and_server_cadence() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    for args in [
        json!({"luc":-1,"moi":"giun"}),
        json!({"luc":0.5,"moi":"fake"}),
        json!({"luc":0.5,"moi":"long_huong"}),
    ] {
        let before = p.save.clone();
        assert_eq!(
            handle_at(&state, &mut p, "vc.quang", &args, 10_000)["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
    p.save["realm"] = json!("luyen_khi_6");
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.quang",
            &json!({"luc":0.5,"moi":"giun"}),
            10_000
        )["ok"],
        false
    );
    p.save["realm"] = json!("luyen_khi_7");
    p.khu = 2;
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.quang",
            &json!({"luc":0.5,"moi":"giun"}),
            10_000
        )["ok"],
        false
    );
    p.khu = 1;
    let cast = handle_at(
        &state,
        &mut p,
        "vc.quang",
        &json!({"luc":0.5,"moi":"ngoc_ha","can":999999,"ca":"forged"}),
        10_000,
    );
    assert_eq!(cast["ok"], true);
    assert!(cast["px"].is_number() && cast["py"].is_number());
    assert_eq!(bag_item_count(&p.save, "vc_moi_ngoc_ha"), 2);
    assert!(p.save["flags"]["nguPho"].is_null());
    assert_eq!(
        handle_at(&state, &mut p, "vc.giat", &json!({}), 12_999)["ok"],
        false
    );
    assert_eq!(
        handle_at(&state, &mut p, "vc.thu", &json!({}), 12_999)["ok"],
        true
    );
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.quang",
            &json!({"luc":0.5,"moi":"giun"}),
            12_999
        )["ok"],
        false
    );
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.quang",
            &json!({"luc":0.5,"moi":"giun"}),
            13_000
        )["ok"],
        true
    );
}

#[test]
fn view_and_remote_entry_work_before_shore_and_use_fixed_source_destinations() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    p.map_id = "tan_vien".into();
    p.x = 0.0;
    p.y = 0.0;
    let view = handle_at(&state, &mut p, "vc.xem", &json!({}), 100_000);
    assert_eq!(view["ok"], true);
    assert_eq!(view["tt"]["hoLuon"], true);
    let enter = handle_at(
        &state,
        &mut p,
        "vc.vao",
        &json!({"map":"secret","tx":0}),
        100_000,
    );
    assert_eq!(
        enter["_serverWarp"],
        json!({"map":LAKE,"khu":1,"tx":33,"ty":31})
    );
    assert_eq!(
        handle_at(&state, &mut p, "vc.ra", &json!({}), 100_000)["ok"],
        false
    );
    p.map_id = LAKE.into();
    assert_eq!(
        handle_at(&state, &mut p, "vc.ra", &json!({"tx":0}), 100_000)["_serverWarp"],
        json!({"map":"duoc_vien","khu":1,"tx":2,"ty":21})
    );
}

#[tokio::test]
async fn command_cast_bait_and_events_roll_back_and_durable_receipts_stop_replays() {
    let (state, room, mut rx) = fixture().await;
    state
        .active_sessions
        .insert("test-player".into(), "fishing-session".into());
    let args = json!({"rid":1,"luc":0.5,"moi":"ngoc_ha","can":999999,"flags":{"nguPho":{"forged":999999}}});
    let before = room.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    let failed = call(&state, &room, "vc.quang", args.clone()).await;
    assert_eq!(failed["applied"], false);
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    let accepted = call(&state, &room, "vc.quang", args.clone()).await;
    assert_eq!(accepted["ok"], true);
    let after = room.read().await.players["test-player"].persisted_save();
    assert_eq!(call(&state, &room, "vc.quang", args).await, accepted);
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        after
    );
    assert_eq!(
        call(
            &state,
            &room,
            "vc.quang",
            json!({"rid":1,"luc":0.8,"moi":"giun"})
        )
        .await["ok"],
        false
    );
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        after
    );
    assert_eq!(bag_item_count(&after, "vc_moi_ngoc_ha"), 2);
    assert!(after["flags"]["nguPho"].is_null());
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save,
        after
    );
}

#[tokio::test]
async fn actual_hook_hold_commands_settle_one_durable_reward_and_record_with_rollback() {
    let (state, room, mut rx) = fixture().await;
    state
        .active_sessions
        .insert("test-player".into(), "fishing-catch-session".into());
    assert_eq!(
        call(
            &state,
            &room,
            "vc.quang",
            json!({"rid":1,"luc":0.5,"moi":"giun"})
        )
        .await["ok"],
        true
    );
    // Move the server's deadline rather than sleeping in a gameplay test.
    room.write()
        .await
        .players
        .get_mut("test-player")
        .unwrap()
        .save["svVanCan"]["biteAt"] = json!(AppState::now_ms() - 1);
    {
        let mut room = room.write().await;
        tick(&state, &mut room, AppState::now_ms());
    }
    assert!(drain(&mut rx)
        .iter()
        .any(|p| p["op"] == "vancan" && p["act"] == "can"));
    assert_eq!(
        call(&state, &room, "vc.giat", json!({"rid":2,"can":999999})).await["ok"],
        true
    );
    assert_eq!(
        call(
            &state,
            &room,
            "vc.giu",
            json!({"rid":3,"g":1,"ca":"forged"})
        )
        .await["ok"],
        true
    );
    let before = room.read().await.players["test-player"].persisted_save();
    drain(&mut rx);
    let future = AppState::now_ms() + REEL_MS + 500;
    test_support::fail_writes(&state, true);
    {
        let mut room = room.write().await;
        let mut draft = CombatDraft::new(&room);
        tick_player(
            &state,
            draft.room.players.get_mut("test-player").unwrap(),
            future,
            || Some(spirit(12_345)),
        );
        assert!(!draft.publish(&state, &mut room, "fishing.test"));
    }
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(
        rx.try_recv().is_err(),
        "a failed catch may not publish its result or record"
    );
    test_support::fail_writes(&state, false);
    {
        let mut room = room.write().await;
        let mut draft = CombatDraft::new(&room);
        tick_player(
            &state,
            draft.room.players.get_mut("test-player").unwrap(),
            future,
            || Some(spirit(12_345)),
        );
        assert!(draft.publish(&state, &mut room, "fishing.test"));
    }
    let after = room.read().await.players["test-player"].persisted_save();
    assert_eq!(bag_item_count(&after, "linh_ngu"), 1);
    assert_eq!(bag_item_count(&after, "ngu_lan"), 2);
    assert_eq!(after["flags"]["nguPho"][LINH[0]], 12_345);
    assert!(after["flags"]["nguPho"]["forged"].is_null());
    assert!(after["svVanCan"].is_null());
    assert_eq!(
        call(
            &state,
            &room,
            "vc.giu",
            json!({"rid":3,"g":1,"ca":"forged"})
        )
        .await["ok"],
        true
    );
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        after
    );
    let packets = drain(&mut rx);
    let catches: Vec<_> = packets
        .iter()
        .filter(|p| p["op"] == "vancan" && p["act"] == "ket")
        .collect();
    assert_eq!(catches.len(), 1);
    assert_eq!(catches[0]["can"], 12_345);
    assert_eq!(catches[0]["kq"], "len");
    let restarted = test_support::restart(&state);
    assert_eq!(restarted.accounts.get("test-player").unwrap().save, after);
}

#[test]
fn missed_bites_reels_and_moving_away_cannot_grant_records() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    let args = json!({"luc":0.5,"moi":"giun"});
    assert_eq!(
        handle_at(&state, &mut p, "vc.quang", &args, 10_000)["ok"],
        true
    );
    tick_player(&state, &mut p, 23_001, || {
        panic!("expired bite cannot roll")
    });
    assert!(p.save["svVanCan"].is_null());
    assert!(p.save["flags"]["nguPho"].is_null());
    assert_eq!(
        handle_at(&state, &mut p, "vc.quang", &args, 24_000)["ok"],
        true
    );
    p.x += 49.0;
    tick_player(&state, &mut p, 27_000, || panic!("moving away cannot roll"));
    assert!(p.save["svVanCan"].is_null());
    assert_eq!(bag_item_count(&p.save, "linh_ngu"), 0);
}

#[test]
fn every_public_lake_species_can_be_rolled_with_real_reward_ids() {
    let state = test_support::state();
    let mut all = std::collections::HashSet::new();
    for (grade_roll, ids) in [
        (0.0, PHAM.as_slice()),
        (0.70, LINH.as_slice()),
        (0.90, YEU.as_slice()),
        (0.95, GIAO.as_slice()),
        (0.96, LA.as_slice()),
    ] {
        for (index, id) in ids.iter().enumerate() {
            let rolls = [
                0.0,
                grade_roll,
                (index as f64 + 0.1) / ids.len() as f64,
                0.0,
            ];
            let mut rolls = rolls.into_iter();
            let fish = roll_lake_catch(|| rolls.next().unwrap()).unwrap();
            assert_eq!(fish.species, *id);
            assert!(state.game_data["ITEMS"].get(fish.item).is_some());
            all.insert(fish.species);
        }
    }
    assert_eq!(all.len(), 18);
}

#[test]
fn collection_prizes_and_heavy_title_are_real_once_only_inventory_grants() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    for id in PHAM {
        p.save["flags"]["nguPho"][id] = json!(10);
    }
    p.save["flags"]["nguPho"]
        .as_object_mut()
        .unwrap()
        .remove(PHAM[0]);
    let fish = Catch {
        species: PHAM[0],
        grade: "pham",
        item: "ca_song",
        weight: 100,
    };
    assert_eq!(award_lake(&state, &mut p, fish, 100_000)["ok"], true);
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 11);
    assert_eq!(award_lake(&state, &mut p, fish, 101_000)["ok"], true);
    assert_eq!(
        bag_item_count(&p.save, "ngu_lan"),
        12,
        "one scale remains renewable, grade bonus is not"
    );
    let heavy = Catch {
        species: GIAO[0],
        grade: "giao",
        item: "linh_ngu",
        weight: 150_001,
    };
    award_lake(&state, &mut p, heavy, 102_000);
    award_lake(&state, &mut p, heavy, 103_000);
    assert_eq!(bag_item_count(&p.save, "danh_hieu_con_bang_khach"), 1);
    for (_, ids, _) in groups() {
        for id in ids {
            p.save["flags"]["nguPho"][*id] = json!(10);
        }
    }
    award_lake(&state, &mut p, fish, 104_000);
    award_lake(&state, &mut p, fish, 105_000);
    assert_eq!(bag_item_count(&p.save, "danh_hieu_ngu_tien"), 1);
}

#[test]
fn rapid_hold_commands_cannot_create_elapsed_reel_progress() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.quang",
            &json!({"luc":0.5,"moi":"giun"}),
            10_000
        )["ok"],
        true
    );
    assert_eq!(
        handle_at(&state, &mut p, "vc.giat", &json!({}), 13_000)["ok"],
        true
    );
    for _ in 0..100 {
        assert_eq!(
            handle_at(
                &state,
                &mut p,
                "vc.giu",
                &json!({"g":1,"elapsed":999999,"can":999999}),
                13_000
            )["ok"],
            true
        );
    }
    assert_eq!(p.save["svVanCan"]["reelMs"], 0);
    handle_at(&state, &mut p, "vc.giu", &json!({"g":0}), 14_000);
    assert_eq!(p.save["svVanCan"]["reelMs"], 1_000);
    tick_player(&state, &mut p, 15_000, || {
        panic!("release cannot finish the reel")
    });
    assert_eq!(p.save["svVanCan"]["reelMs"], 1_000);
    assert!(p.save["flags"]["nguPho"].is_null());
}

#[test]
fn source_shop_prices_shared_weekly_caps_and_once_owned_rules_are_enforced() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    p.x = 35.5 * 32.0;
    p.y = 31.0 * 32.0;
    p.save["bag"]["ngu_lan"] = json!(2_000);
    for code in [
        "phu_kim_giap",
        "phu_toc_hanh",
        "phu_han_bang",
        "phu_loi_dong",
        "phu_hoa",
    ] {
        assert_eq!(
            handle_at(
                &state,
                &mut p,
                "vc.doi",
                &json!({"ma":code,"gia":0,"n":999}),
                100_000
            )["ok"],
            true
        );
    }
    let before = p.save.clone();
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.doi",
            &json!({"ma":"phu_tho_don"}),
            100_000
        )["ok"],
        false
    );
    assert_eq!(p.save, before);
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 1_900);
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.doi",
            &json!({"ma":"phu_tho_don"}),
            100_000 + WEEK_MS
        )["ok"],
        true
    );
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.doi",
            &json!({"ma":"can_ngoc"}),
            100_000 + WEEK_MS
        )["ok"],
        true
    );
    let before = p.save.clone();
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.doi",
            &json!({"ma":"can_ngoc"}),
            100_000 + WEEK_MS
        )["ok"],
        false
    );
    assert_eq!(p.save, before);
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.doi",
            &json!({"ma":"forged"}),
            100_000 + WEEK_MS
        )["ok"],
        false
    );
}

#[tokio::test]
async fn actual_shop_and_daily_gifts_commit_once_and_board_uses_saved_catches() {
    let (state, room, mut rx) = fixture().await;
    state
        .active_sessions
        .insert("test-player".into(), "lake-economy-session".into());
    let before = room.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    assert_eq!(
        call(&state, &room, "vc.xem", json!({"rid":1})).await["applied"],
        false
    );
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    assert_eq!(
        call(&state, &room, "vc.xem", json!({"rid":1})).await["ok"],
        true
    );
    assert_eq!(
        call(&state, &room, "vc.xem", json!({"rid":2})).await["ok"],
        true
    );
    assert_eq!(
        bag_item_count(
            &room.read().await.players["test-player"].save,
            "vc_moi_ngoc_ha"
        ),
        8
    );
    {
        let mut room = room.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        p.x = 35.5 * 32.0;
        p.y = 31.0 * 32.0;
        p.save["bag"]["ngu_lan"] = json!(100);
    }
    let request = json!({"rid":3,"ma":"ngoc_ha_5","gia":0,"qty":999});
    let accepted = call(&state, &room, "vc.doi", request.clone()).await;
    assert_eq!(accepted["ok"], true);
    assert_eq!(call(&state, &room, "vc.doi", request).await, accepted);
    let after = room.read().await.players["test-player"].persisted_save();
    assert_eq!(bag_item_count(&after, "ngu_lan"), 96);
    assert_eq!(bag_item_count(&after, "vc_moi_ngoc_ha"), 13);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save,
        after
    );
    let now = AppState::now_ms();
    {
        let mut account = state.accounts.get_mut("test-player").unwrap();
        account.save["flags"]["svVcStats"] = json!({"day":vn_day(now),"week":week(now),"ngay":{"can":12345,"ca":LINH[0],"at":now},"tuan":{"can":12345,"ca":LINH[0],"at":now}});
    }
    let board = call(&state, &room, "vc.bang", json!({"rid":4,"can":999999})).await;
    assert_eq!(board["ngay"][0]["can"], 12345);
    assert_eq!(board["tuan"][0]["ca"], LINH[0]);
    assert_eq!(board["hang"], 1);
}

fn con_start(now: i64) -> i64 {
    vn_day(now) * DAY_MS - 25_200_000 + 45_000_000
}

#[test]
fn con_status_join_hold_cancel_and_ordinary_cast_routes_are_integrated() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    let start = con_start(AppState::now_ms());
    let warning = handle_at(&state, &mut p, "vc.xem", &json!({}), start - 30_000);
    assert_eq!(warning["tt"]["pha"], "bao");
    assert_eq!(warning["tt"]["luat"], "lang_song");
    assert_eq!(warning["tt"]["ky"]["dsCon"].as_array().unwrap().len(), 2);
    assert_eq!(
        handle_at(&state, &mut p, "vc.con", &json!({}), start - 1)["ok"],
        false
    );
    let joined = handle_at(&state, &mut p, "vc.con", &json!({"K":0,"th":999999}), start);
    assert_eq!(joined["ok"], true);
    assert!(joined["x"].is_number() && joined["y"].is_number());
    assert!(con::active(&p));
    assert_eq!(p.save["svVcCon"]["work"], 0.0);
    assert_eq!(
        handle_at(&state, &mut p, "vc.xem", &json!({}), start)["tt"]["pha"],
        "con"
    );
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.quang",
            &json!({"luc":0.5,"moi":"giun"}),
            start
        )["ok"],
        false
    );
    assert_eq!(
        catch_at(&state, &mut p, start, || panic!(
            "Côn attachment must reject ordinary fishing"
        ))["ok"],
        false
    );
    assert_eq!(
        handle_at(&state, &mut p, "vc.giu", &json!({"g":1}), start + 100)["ok"],
        true
    );
    assert_eq!(p.save["svVcCon"]["held"], true);
    assert_eq!(
        handle_at(&state, &mut p, "vc.giu", &json!({"g":0}), start + 100)["ok"],
        true
    );
    assert_eq!(
        p.save["svVcCon"]["work"], 0.0,
        "rapid input does not manufacture contribution"
    );
    assert_eq!(
        handle_at(&state, &mut p, "vc.thu", &json!({}), start + 100)["ok"],
        true
    );
    assert!(!con::active(&p));
    assert_eq!(
        handle_at(
            &state,
            &mut p,
            "vc.quang",
            &json!({"luc":0.5,"moi":"giun"}),
            start + 100
        )["ok"],
        true
    );
    assert_eq!(
        handle_at(&state, &mut p, "vc.con", &json!({}), start + 100)["ok"],
        false
    );
    handle_at(&state, &mut p, "vc.thu", &json!({}), start + 100);
    assert_eq!(
        handle_at(&state, &mut p, "vc.con", &json!({}), start + 500)["ok"],
        true
    );
    let exit = handle_at(&state, &mut p, "vc.ra", &json!({}), start + 500);
    assert_eq!(exit["_serverWarp"]["map"], "duoc_vien");
    assert!(!con::active(&p));
}

#[tokio::test]
async fn con_join_save_and_packets_share_the_inventory_draft_commit_boundary() {
    let (state, room, mut rx) = fixture().await;
    let start = con_start(AppState::now_ms()) + 1_000;
    let mut room = room.write().await;
    let before = room.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    {
        let mut draft = CombatDraft::new(&room);
        let p = draft.room.players.get_mut("test-player").unwrap();
        assert_eq!(
            handle_at(&state, p, "vc.con", &json!({}), start)["ok"],
            true
        );
        assert!(!draft.publish(&state, &mut room, "vc.con.command.test"));
    }
    assert_eq!(room.players["test-player"].persisted_save(), before);
    assert!(rx.try_recv().is_err());
    assert!(
        state.runtime_document("van_can_con").is_none(),
        "commands cannot mutate the encounter outside their account draft"
    );
    test_support::fail_writes(&state, false);
    {
        let mut draft = CombatDraft::new(&room);
        let p = draft.room.players.get_mut("test-player").unwrap();
        assert_eq!(
            handle_at(&state, p, "vc.con", &json!({}), start)["ok"],
            true
        );
        assert!(draft.publish(&state, &mut room, "vc.con.command.test"));
    }
    let after = room.players["test-player"].persisted_save();
    assert_eq!(after["svVcCon"]["attached"], true);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save,
        after
    );
    assert!(drain(&mut rx).iter().any(|event| event["act"] == "con"));
    assert!(state.runtime_document("van_can_con").is_none());
}

#[tokio::test]
async fn con_result_is_delivered_after_leaving_the_lake_and_retries_without_duplicate_items() {
    let (state, room, mut rx) = fixture().await;
    let start = con_start(AppState::now_ms());
    let now = start + 360_000;
    let id = format!("con-{start}");
    {
        let mut room = room.write().await;
        room.map_id = "duoc_vien".into();
        let p = room.players.get_mut("test-player").unwrap();
        p.map_id = "duoc_vien".into();
        p.save["svVcCon"] =
            json!({"id":id,"start":start,"attached":true,"held":true,"at":start+500,"work":5000.0});
        state.accounts.get_mut("test-player").unwrap().save = p.persisted_save();
    }
    state.try_save_accounts().unwrap();
    state.save_runtime_document("van_can_con", &json!({"version":1,"rounds":{
        id.clone():{"id":id,"start":start,"end":now,"x":640,"y":640,"kq":"lan",
            "awards":{"test-player":{"bac":1,"items":[{"id":"ngu_lan","qty":1,"bound":true}]}}}
    }})).unwrap();
    let before = room.read().await.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    tick(&state, &mut *room.write().await, now);
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    tick(&state, &mut *room.write().await, now + 500);
    let after = room.read().await.players["test-player"].persisted_save();
    assert_eq!(bag_item_count(&after, "ngu_lan"), 1);
    assert_eq!(after["bound"]["ngu_lan"], 1);
    assert_eq!(after["flags"]["svVcConPaid"][id.as_str()]["kq"], "lan");
    assert_eq!(after["svVcCon"]["attached"], false);
    assert!(drain(&mut rx)
        .iter()
        .any(|event| event["op"] == "vancan" && event["act"] == "conKet"));
    tick(&state, &mut *room.write().await, now + 1_000);
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        after
    );
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get("test-player")
            .unwrap()
            .save,
        after
    );
}

#[tokio::test]
async fn weekly_prizes_roll_back_and_commit_once_with_source_binding_after_restart() {
    let (state, room, mut rx) = fixture().await;
    let now = AppState::now_ms();
    let old = week(now) - 1;
    {
        let mut room = room.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        p.save["flags"]["svVcStats"] = json!({"week":old,"tuan":{"ca":LINH[0],"can":12345,"at":now-WEEK_MS},"weeks":{old.to_string():{"ca":LINH[0],"can":12345,"at":now-WEEK_MS}}});
        state.accounts.get_mut("test-player").unwrap().save = p.persisted_save();
    }
    state.try_save_accounts().unwrap();
    state
        .active_sessions
        .insert("test-player".into(), "lake-weekly-session".into());
    let before = room.read().await.players["test-player"].persisted_save();
    let stones_before = before["stones"].as_i64().unwrap_or(0);
    test_support::fail_writes(&state, true);
    assert_eq!(
        call(&state, &room, "vc.bang", json!({"rid":1})).await["applied"],
        false
    );
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        before
    );
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    let board = call(&state, &room, "vc.bang", json!({"rid":1})).await;
    assert_eq!(board["ok"], true);
    assert_eq!(board["truoc"][0]["can"], 12345);
    let after = room.read().await.players["test-player"].persisted_save();
    assert_eq!(after["stones"].as_i64(), Some(stones_before + 3000));
    assert_eq!(bag_item_count(&after, "ngu_lan"), 60);
    assert_eq!(bag_item_count(&after, "con_bang_giap"), 1);
    assert!(
        after["bound"]["con_bang_giap"].is_null(),
        "the public mo:1 weekly armor stays tradable"
    );
    assert_eq!(after["bound"]["danh_hieu_van_can_dieu_khach"], 1);
    assert_eq!(after["flags"]["svVcWeeklyPaid"][old.to_string()]["rank"], 1);
    assert_eq!(
        call(&state, &room, "vc.bang", json!({"rid":1})).await,
        board
    );
    assert_eq!(
        room.read().await.players["test-player"].persisted_save(),
        after
    );
    assert_eq!(
        call(&state, &room, "vc.bang", json!({"rid":2})).await["ok"],
        true
    );
    assert_eq!(
        room.read().await.players["test-player"].save["bag"],
        after["bag"]
    );
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get("test-player").unwrap().save["bag"],
        after["bag"]
    );
    let mut restored = room.read().await.players["test-player"].clone();
    restored.save = restarted.accounts.get("test-player").unwrap().save.clone();
    assert!(!weekly::claim(&restarted, &mut restored, now + DAY_MS));
    assert_eq!(restored.save["bag"], after["bag"]);
}

#[test]
fn new_week_catches_preserve_the_previous_closed_week_record_for_settlement() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    let now = AppState::now_ms();
    let old = week(now) - 1;
    let record = json!({"can":12345,"ca":LINH[0],"at":now-WEEK_MS});
    p.save["flags"]["svVcStats"] = json!({"week":old,"tuan":record});
    award_lake(&state, &mut p, spirit(10000), now);
    assert_eq!(weekly::record(&p.save, old), Some(record));
    assert_eq!(weekly::record(&p.save, week(now)).unwrap()["can"], 10000);
}

#[test]
fn later_larger_catches_update_the_current_week_history_without_losing_old_maxima() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    let now = AppState::now_ms();
    assert_eq!(award_lake(&state, &mut p, spirit(10_000), now)["ok"], true);
    assert_eq!(
        award_lake(&state, &mut p, spirit(15_000), now + 1)["ok"],
        true
    );
    assert_eq!(
        award_lake(&state, &mut p, spirit(12_000), now + 2)["ok"],
        true
    );
    let record = weekly::record(&p.save, week(now)).unwrap();
    assert_eq!(record["can"], 15_000);
    assert_eq!(record["at"], now + 1);
}

#[test]
fn a_full_bag_does_not_burn_an_unpaid_weekly_entitlement() {
    let state = test_support::state();
    let mut p = lake_player(&state);
    let now = AppState::now_ms();
    let old = week(now) - 1;
    p.save["flags"]["svVcStats"] =
        json!({"week":old,"tuan":{"can":12000,"ca":LINH[0],"at":now-WEEK_MS}});
    p.save["bag"]["ngu_lan"] = json!(9999);
    let mut account = state.create_or_get_guest("weekly-full", &Default::default());
    state.accounts.remove(&account.user_id);
    account.user_id = p.user_id.clone();
    account.save = p.save.clone();
    state.accounts.insert(account.user_id.clone(), account);
    let before = p.save.clone();
    assert!(!weekly::claim(&state, &mut p, now));
    assert_eq!(p.save, before);
    assert!(weekly::due(&p, now));
    p.save["bag"]["ngu_lan"] = json!(0);
    assert!(weekly::claim(&state, &mut p, now));
    assert_eq!(bag_item_count(&p.save, "ngu_lan"), 60);
    assert!(!weekly::due(&p, now));
}
