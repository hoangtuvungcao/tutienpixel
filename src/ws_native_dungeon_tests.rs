//! Exercise durable dungeon pointers through the real websocket travel and
//! reconnect paths, rather than stopping at a queued pendingWarp assertion.
use super::*;
use crate::state::test_support;

#[tokio::test]
async fn native_hacthi_raid_executes_durable_expulsion_without_overwriting_activity_journal() {
    let (state, mut players, _receivers) = roster(1);
    let mut p = players.remove(0);
    let id = p.id.clone();
    p.map_id = "hac_thi".into();
    p.save["svActivity"] = json!({"active":false,"audit":"keep-native-journal"});
    p.save["hacThi"]["tayNai"] = json!({"linh_ngu":5});
    p.save["hacThi"]["tayNaiKhoa"] = json!({"linh_ngu":2});
    state
        .online_users
        .insert(id.clone(), (p.map_id.clone(), p.khu));
    let market = state.get_or_create_room("hac_thi", 1);
    market.write().await.players.insert(id.clone(), p);
    let at = 100 * 86_400_000 + 7 * 3_600_000 + 50 * 60_000;
    {
        let mut room = market.write().await;
        let mut draft = crate::systems::combat::CombatDraft::new(&room);
        assert!(social_activities::tick_player(
            &state,
            draft.room.players.get_mut(&id).unwrap(),
            at
        ));
        assert!(draft.publish(&state, &mut room, "hacthi-raid-transport-test"));
        assert_eq!(room.players[&id].save["hacThi"]["tayNai"]["linh_ngu"], 2);
        let warp = social_activities::pending_activity_warp(&room.players[&id]).unwrap();
        assert!(warp["tx"].is_number() && warp["ty"].is_number());
    }
    let (warp, tx) = {
        let room = market.read().await;
        (
            social_activities::pending_activity_warp(&room.players[&id]).unwrap(),
            room.players[&id].tx.clone(),
        )
    };
    test_support::fail_writes(&state, true);
    assert!(transfer_after_command(&state, &market, &id, &id, &warp, tx)
        .await
        .is_err());
    assert!(social_activities::pending_activity_warp(&market.read().await.players[&id]).is_some());
    test_support::fail_writes(&state, false);
    let destination = travel_pending(&state, &market, &id).await;
    let room = destination.read().await;
    assert_eq!(room.map_id, "u_uynh_vuc");
    assert_eq!(room.players[&id].save["hacThi"]["tayNai"]["linh_ngu"], 2);
    assert_eq!(
        room.players[&id].save["svActivity"]["audit"],
        "keep-native-journal"
    );
    assert!(room.players[&id].save["hacThi"]["raidWarp"].is_null());
}

fn roster(
    count: usize,
) -> (
    Arc<AppState>,
    Vec<OnlinePlayer>,
    Vec<mpsc::UnboundedReceiver<String>>,
) {
    let state = test_support::state();
    let map = state.find_map_def("mieu_hoang").unwrap();
    let npc = map["props"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "nu_tu_mieu_hoang")
        .unwrap();
    let mut players = Vec::new();
    let mut receivers = Vec::new();
    for index in 0..count {
        let mut account =
            state.create_or_get_guest(&format!("NativeDungeon{index}"), &Default::default());
        let (tx, rx) = mpsc::unbounded_channel();
        receivers.push(rx);
        let mut p = test_support::player(&state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id.clone();
        p.name = format!("Dungeon {index}");
        p.map_id = "mieu_hoang".into();
        p.khu = 1;
        p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
        p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
        p.save["realm"] = json!("luyen_khi_7");
        p.save["stones"] = json!(5000);
        p.tx = tx;
        account.has_char = true;
        account.map_id = p.map_id.clone();
        account.khu = p.khu;
        account.x = p.x;
        account.y = p.y;
        account.save = p.persisted_save();
        state.accounts.insert(account.user_id.clone(), account);
        state
            .online_users
            .insert(p.id.clone(), (p.map_id.clone(), p.khu));
        players.push(p);
    }
    (state, players, receivers)
}

async fn travel_pending(
    state: &Arc<AppState>,
    source: &Arc<RwLock<MapRoom>>,
    id: &str,
) -> Arc<RwLock<MapRoom>> {
    let (warp, tx, uid) = {
        let room = source.read().await;
        let p = &room.players[id];
        (
            social_activities::pending_activity_warp(p).expect("durable activity warp"),
            p.tx.clone(),
            p.user_id.clone(),
        )
    };
    let expected_map = warp["mapId"]
        .as_str()
        .or_else(|| warp["map"].as_str())
        .unwrap();
    let completed = transfer_after_command(state, source, id, &uid, &warp, tx)
        .await
        .unwrap()
        .expect("native pendingWarp must execute an actual room transfer");
    assert!(!completed.persistence_pending);
    acknowledge_activity_travel(state, &completed.room, id, &warp).await;
    let room = completed.room.read().await;
    assert_eq!(room.map_id, expected_map);
    assert_eq!(room.players[id].map_id, expected_map);
    assert!(social_activities::pending_activity_warp(&room.players[id]).is_none());
    assert_eq!(state.accounts.get(&uid).unwrap().map_id, expected_map);
    drop(room);
    completed.room
}

async fn admitted_huyet(
    state: &Arc<AppState>,
    players: &mut [OnlinePlayer],
    now: i64,
) -> Arc<RwLock<MapRoom>> {
    let source = state.get_or_create_room("mieu_hoang", 1);
    let mut room = source.write().await;
    for p in players.iter() {
        room.players.insert(p.id.clone(), p.clone());
    }
    let result = social_activities::start_party_activity(state, &mut room, players, now);
    assert_eq!(result["ok"], true, "{result}");
    for p in players.iter() {
        room.players.insert(p.id.clone(), p.clone());
    }
    drop(room);
    source
}

#[tokio::test]
async fn native_dungeon_map_id_warps_really_admit_and_return_without_recharging() {
    let (state, mut players, _receivers) = roster(1);
    let now = AppState::now_ms();
    let id = players[0].id.clone();
    let source = admitted_huyet(&state, &mut players, now).await;
    assert!(players[0].save["svActivity"]["pendingWarp"]["map"].is_null());
    let dungeon = travel_pending(&state, &source, &id).await;
    assert!(!source.read().await.players.contains_key(&id));
    {
        let mut room = dungeon.write().await;
        assert_eq!(room.map_id, "rung_mang_xa");
        assert_eq!(room.players[&id].save["stones"], 4900);
        assert_eq!(room.players[&id].save["flags"]["huyetSacCount"], 1);
        let result = social_activities::party_dungeon_action(
            &state,
            &mut room,
            &id,
            "leave_dungeon",
            &json!({}),
            now + 1,
        );
        assert_eq!(result["ok"], true, "{result}");
    }
    let returned = travel_pending(&state, &dungeon, &id).await;
    let room = returned.read().await;
    assert_eq!(room.map_id, "mieu_hoang");
    assert_eq!(room.players[&id].save["svActivity"]["active"], false);
    assert_eq!(room.players[&id].save["stones"], 4900);
    assert_eq!(room.players[&id].save["flags"]["huyetSacCount"], 1);
    let restarted = test_support::restart(&state);
    assert_eq!(restarted.accounts.get(&id).unwrap().map_id, "mieu_hoang");
}

#[tokio::test]
async fn native_dungeon_offline_huyet_member_recovers_teammates_portal_on_reconnect() {
    let (state, mut players, _receivers) = roster(2);
    let now = AppState::now_ms();
    let ids = players.iter().map(|p| p.id.clone()).collect::<Vec<_>>();
    let source = admitted_huyet(&state, &mut players, now).await;
    let dungeon = travel_pending(&state, &source, &ids[0]).await;
    let same_dungeon = travel_pending(&state, &source, &ids[1]).await;
    assert!(Arc::ptr_eq(&dungeon, &same_dungeon));
    let offline_tx = dungeon.read().await.players[&ids[1]].tx.clone();
    {
        let mut room = dungeon.write().await;
        social_activities::tick_encounters(&state, &mut room, now);
        room.players.remove(&ids[1]);
        state.online_users.remove(&ids[1]);
        let enemies = room.enemies.keys().cloned().collect::<Vec<_>>();
        assert!(!enemies.is_empty());
        for enemy in enemies {
            assert!(social_activities::hit_activity_enemy(
                &state,
                &mut room,
                &ids[0],
                &enemy,
                1e12,
                now + 1,
            ));
        }
        let map = state.find_map_def("rung_mang_xa").unwrap();
        let portal = map["portals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["toMap"] == "mach_dat_dong")
            .unwrap();
        let p = room.players.get_mut(&ids[0]).unwrap();
        p.x = (portal["tx"].as_f64().unwrap() + 0.5) * 32.0;
        p.y = (portal["ty"].as_f64().unwrap() + 0.5) * 32.0;
        let result = social_activities::huyet_xich_portal(
            &state,
            &mut room,
            &ids[0],
            "mach_dat_dong",
            now + 2,
        );
        assert_eq!(result["ok"], true, "{result}");
    }
    let current = travel_pending(&state, &dungeon, &ids[0]).await;
    assert_eq!(current.read().await.map_id, "mach_dat_dong");
    let offline = state.accounts.get(&ids[1]).unwrap().clone();
    assert_eq!(offline.save["svActivity"]["stage"], 1);
    let reconnected = spawn_player_into_world(&state, &offline, offline_tx, 3, None)
        .await
        .unwrap();
    let joined = travel_pending(&state, &reconnected, &ids[1]).await;
    assert!(Arc::ptr_eq(&current, &joined));
    let room = joined.read().await;
    let p = &room.players[&ids[1]];
    assert_eq!(p.save["svActivity"]["stage"], 2);
    assert_eq!(
        p.save["svActivity"]["hxStages"]["rung_mang_xa"]["cleared"],
        true
    );
    assert_eq!(p.save["flags"]["huyetSacCount"], 1);
    assert_eq!(p.save["stones"], 4900);
}

#[tokio::test]
async fn native_dungeon_yen_lang_reentry_uses_own_receipt_after_party_disappears() {
    let (state, mut players, _receivers) = roster(2);
    let now = AppState::now_ms();
    let id = players[0].id.clone();
    let source = state.get_or_create_room("mieu_hoang", 1);
    let result = social_activities::start_yen_lang_party(&state, &mut players, &id, &id, now);
    assert_eq!(result["ok"], true, "{result}");
    let receipt = players[0].save["svActivity"]["id"].clone();
    {
        let mut room = source.write().await;
        for p in &players {
            room.players.insert(p.id.clone(), p.clone());
        }
    }
    let dungeon = travel_pending(&state, &source, &id).await;
    {
        let mut room = dungeon.write().await;
        let result = social_activities::party_dungeon_action(
            &state,
            &mut room,
            &id,
            "leave_dungeon",
            &json!({}),
            now + 1,
        );
        assert_eq!(result["ok"], true, "{result}");
    }
    let returned = travel_pending(&state, &dungeon, &id).await;
    multiplayer::disconnect(&state, &id).await;
    let (saved, tx) = {
        let mut room = returned.write().await;
        let p = room.players.remove(&id).unwrap();
        state.online_users.remove(&id);
        (state.accounts.get(&id).unwrap().clone(), p.tx)
    };
    let reconnected = spawn_player_into_world(&state, &saved, tx, 3, None)
        .await
        .unwrap();
    multiplayer::handle_party(
        &state,
        &id,
        &json!({"act":"enter_dungeon","dungeonId":"yen_lang_son"}),
    )
    .await;
    let rejoined = travel_pending(&state, &reconnected, &id).await;
    let room = rejoined.read().await;
    let p = &room.players[&id];
    assert_eq!(room.map_id, "yen_lang_son");
    assert_eq!(p.save["svActivity"]["id"], receipt);
    assert_eq!(p.save["flags"]["yenLangCount"], 1);
    assert_eq!(p.save["stones"], 5000);
}
