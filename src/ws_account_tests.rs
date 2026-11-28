use super::*;
use crate::state::test_support;
use tokio_tungstenite::{connect_async, tungstenite::Message as ClientMessage};

async fn survey_packet_where(
    client: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    mut matches: impl FnMut(&Value) -> bool,
) -> Value {
    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        while let Some(message) = client.next().await {
            if let ClientMessage::Text(raw) = message.unwrap() {
                let value: Value = serde_json::from_str(&raw).unwrap();
                assert_ne!(value["op"], "err", "unexpected websocket error: {value}");
                if matches(&value) {
                    return value;
                }
            }
        }
        panic!("websocket closed before the survey packet arrived")
    })
    .await
    .expect("survey websocket packet timed out")
}

#[tokio::test]
async fn live_survey_push_submission_persists_before_ack_and_reconnect_denies_duplicate() {
    let state = test_support::state();
    let mut account = state.create_or_get_guest("live-survey", &Default::default());
    account.has_char = true;
    account.appearance =
        json!({"name":"SurveyLive","gender":"male","outfit":"nam_luyen_khi_thanh_van"});
    account.save["stones"] = json!(123);
    let id = account.user_id.clone();
    state.accounts.insert(id.clone(), account.clone());
    state.try_save_accounts().unwrap();
    let now = AppState::now_ms();
    state
        .save_runtime_document(
            "surveys",
            &json!({"forms":[{"id":"live-form","tieuDe":"Khảo sát thử nghiệm",
                "moTa":"Gửi câu trả lời cho ban quản trị.","batDau":now-60_000,"den":now+60_000,
                "cau":[{"id":"choice","hoi":"Chọn một","loai":"mot","chon":["Ổn","Cần sửa"]},
                    {"id":"text","hoi":"Góp ý","loai":"chu","toiDa":12}]}]}),
        )
        .unwrap();
    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let url = format!("ws://{address}/");
    let (mut client, _) = connect_async(&url).await.unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
    let offered = survey_packet_where(&mut client, |packet| {
        packet["op"] == "sect" && packet["act"] == "khaosat"
    })
    .await;
    assert_eq!(offered["id"], "live-form");
    assert_eq!(offered["tieuDe"], "Khảo sát thử nghiệm");
    assert_eq!(offered["cau"][0]["chon"], json!(["Ổn", "Cần sửa"]));
    assert_eq!(offered["daLam"], false);
    assert_eq!(offered["tt"], "");
    assert!(offered.get("tl").is_none());
    survey_packet_where(&mut client, |packet| packet["op"] == "status").await;

    let before = state.accounts.get(&id).unwrap().save.clone();
    let request = json!({"op":"cmd","cmd":"khaosat.gui","rid":41,"id":"live-form",
        "tl":json!({"choice":1,"text":"  😀 Góp ý  "}).to_string(),
        "reporterId":"spoofed","reward":{"stones":99999}});
    client
        .send(ClientMessage::Text(request.to_string()))
        .await
        .unwrap();
    let mut saw_committed_state = false;
    let accepted = survey_packet_where(&mut client, |packet| {
        if packet["op"] == "state" && packet["reason"] == "khaosat.gui" {
            assert_eq!(packet["save"]["svSurveys"]["live-form"]["tt"], "cho");
            saw_committed_state = true;
        }
        packet["op"] == "ack" && packet["rid"] == 41
    })
    .await;
    assert!(saw_committed_state);
    assert_eq!(accepted["ok"], true);
    assert_eq!(accepted["id"], "live-form");
    assert_eq!(accepted["tt"], "cho");
    let saved = test_support::saved_accounts(&state);
    let saved = &saved.iter().find(|saved| saved.user_id == id).unwrap().save;
    let submissions = saved["svSurveys"].clone();
    assert_eq!(submissions.as_object().unwrap().len(), 1);
    assert_eq!(
        submissions["live-form"]["tl"],
        json!({"choice":1,"text":"😀 Góp ý"})
    );
    assert_eq!(submissions["live-form"]["phieu"]["id"], "live-form");
    assert_eq!(saved["bag"], before["bag"]);
    assert_eq!(saved["stones"], before["stones"]);
    assert!(saved["svSurveys"].get("spoofed").is_none());

    client
        .send(ClientMessage::Text(request.to_string()))
        .await
        .unwrap();
    let replayed = survey_packet_where(&mut client, |packet| {
        packet["op"] == "ack" && packet["rid"] == 41
    })
    .await;
    assert_eq!(replayed, accepted);
    assert_eq!(
        state.accounts.get(&id).unwrap().save["svSurveys"],
        submissions
    );
    client.close(None).await.unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        while state.active_sessions.contains_key(&id) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();

    let (mut reconnected, _) = connect_async(&url).await.unwrap();
    reconnected
        .send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
    let received = survey_packet_where(&mut reconnected, |packet| {
        packet["op"] == "sect" && packet["act"] == "khaosat"
    })
    .await;
    assert_eq!(received["id"], "live-form");
    assert_eq!(received["daLam"], true);
    assert_eq!(received["tt"], "cho");
    assert!(received.get("tl").is_none());
    survey_packet_where(&mut reconnected, |packet| packet["op"] == "status").await;
    reconnected
        .send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"khaosat.gui","rid":1,"id":"live-form",
                "tl":json!({"choice":0,"text":"Khác"}).to_string(),"reward":{"stones":99999}})
            .to_string(),
        ))
        .await
        .unwrap();
    let duplicate = survey_packet_where(&mut reconnected, |packet| {
        packet["op"] == "ack" && packet["rid"] == 1
    })
    .await;
    assert_eq!(duplicate["ok"], false);
    assert_eq!(duplicate["daLam"], true);
    assert_eq!(duplicate["tt"], "cho");
    let saved = test_support::saved_accounts(&state);
    let saved = &saved.iter().find(|saved| saved.user_id == id).unwrap().save;
    assert_eq!(saved["svSurveys"], submissions);
    assert_eq!(saved["bag"], before["bag"]);
    assert_eq!(saved["stones"], before["stones"]);
    reconnected.close(None).await.unwrap();
    state.begin_shutdown();
    tokio::time::timeout(std::time::Duration::from_secs(3), state.wait_for_sessions())
        .await
        .unwrap();
    server.abort();
}

#[tokio::test]
async fn administrator_warp_retries_after_storage_recovery_without_losing_the_instruction() {
    let state = test_support::state();
    let mut account = state.create_or_get_guest("admin-warp-retry", &Default::default());
    account.has_char = true;
    account.appearance =
        json!({"name":"WarpRetry","gender":"male","outfit":"nam_luyen_khi_thanh_van"});
    let id = account.user_id.clone();
    state.accounts.insert(id.clone(), account.clone());
    state.try_save_accounts().unwrap();
    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let (mut client, _) = connect_async(format!("ws://{address}/")).await.unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            if value["op"] == "status" {
                break;
            }
        }
    }
    crate::state::test_support::fail_writes(&state, true);
    state.admin_warps.insert(
        id.clone(),
        json!({"map":"duoc_vien","khu":1,"tx":8,"ty":10}),
    );
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            assert_ne!(value["op"], "map", "failed GM warp changed rooms");
            if value["op"] == "err" {
                assert_eq!(value["code"], "persistence_unavailable");
                break;
            }
        }
    }
    assert!(state.admin_warps.contains_key(&id));
    assert!(state
        .get_or_create_room("tan_vien", 1)
        .read()
        .await
        .players
        .contains_key(&id));
    crate::state::test_support::fail_writes(&state, false);
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            if value["op"] == "map" {
                assert_eq!(value["mapId"], "duoc_vien");
                break;
            }
        }
    }
    assert!(!state.admin_warps.contains_key(&id));
    let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
    assert_eq!(
        saved
            .iter()
            .find(|saved| saved.user_id == id)
            .unwrap()
            .map_id,
        "duoc_vien"
    );
    client.close(None).await.unwrap();
    state.begin_shutdown();
    tokio::time::timeout(std::time::Duration::from_secs(3), state.wait_for_sessions())
        .await
        .unwrap();
    server.abort();
}

#[tokio::test]
async fn direct_paid_warp_storage_failure_refunds_and_never_announces_a_destination() {
    let state = test_support::state();
    let mut account = state.create_or_get_guest("paid-warp-storage", &Default::default());
    account.has_char = true;
    account.appearance =
        json!({"name":"PaidWarp","gender":"male","outfit":"nam_luyen_khi_thanh_van"});
    account.save["realm"] = json!("luyen_khi_1");
    account.save["stones"] = json!(100);
    account.x = 31.5 * 32.0;
    account.y = 12.5 * 32.0;
    let id = account.user_id.clone();
    state.accounts.insert(id.clone(), account.clone());
    state.try_save_accounts().unwrap();
    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let (mut client, _) = connect_async(format!("ws://{address}/")).await.unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            if value["op"] == "status" {
                break;
            }
        }
    }
    crate::state::test_support::fail_writes(&state, true);
    client
        .send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"truyentong.di","rid":41}).to_string(),
        ))
        .await
        .unwrap();
    let mut saw_refund_state = false;
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            assert_ne!(value["op"], "map", "uncommitted transfer announced a map");
            if value["op"] == "state" {
                assert_eq!(
                    value["save"]["stones"], 100,
                    "uncommitted transfer published a fee debit"
                );
                saw_refund_state = true;
            }
            if value["op"] == "ack" && value["rid"] == 41 {
                assert_eq!(value["ok"], false);
                assert_eq!(value["code"], "persistence_unavailable");
                break;
            }
        }
    }
    assert!(
        saw_refund_state,
        "failed transfer did not publish restored state"
    );
    let source = state.get_or_create_room("tan_vien", 1);
    assert_eq!(source.read().await.players[&id].save["stones"], 100);
    assert_eq!(state.accounts.get(&id).unwrap().map_id, "tan_vien");
    assert_eq!(state.accounts.get(&id).unwrap().save["stones"], 100);
    crate::state::test_support::fail_writes(&state, false);
    client
        .send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"truyentong.di","rid":42}).to_string(),
        ))
        .await
        .unwrap();
    let mut saw_map = false;
    let mut saw_committed_state = false;
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            if value["op"] == "state" {
                assert_eq!(value["save"]["stones"], 90);
                if value["reason"] == "init" {
                    saw_committed_state = true;
                }
            }
            if value["op"] == "map" {
                assert_eq!(value["mapId"], "bat_quai_thach_phan");
                saw_map = true;
            }
            if value["op"] == "ack" && value["rid"] == 42 {
                assert_eq!(value["ok"], true);
                assert_eq!(value["cost"], 10);
                assert_eq!(value["stones"], 90);
                break;
            }
        }
    }
    assert!(saw_map);
    assert!(
        saw_committed_state,
        "committed transfer did not publish canonical state"
    );
    let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
    let saved = saved.iter().find(|saved| saved.user_id == id).unwrap();
    assert_eq!(saved.save["stones"], 90);
    assert_eq!(saved.map_id, "bat_quai_thach_phan");
    assert!(!source.read().await.players.contains_key(&id));
    client.close(None).await.unwrap();
    state.begin_shutdown();
    tokio::time::timeout(std::time::Duration::from_secs(3), state.wait_for_sessions())
        .await
        .unwrap();
    let restarted = crate::state::test_support::restart(&state);
    assert_eq!(restarted.accounts.get(&id).unwrap().save["stones"], 90);
    assert_eq!(
        restarted.accounts.get(&id).unwrap().map_id,
        "bat_quai_thach_phan"
    );
    server.abort();
}

async fn command_transfer_fixture(
    state: &Arc<AppState>,
    label: &str,
    mut player: OnlinePlayer,
) -> (
    String,
    Arc<RwLock<MapRoom>>,
    mpsc::UnboundedReceiver<String>,
) {
    let mut account = state.create_or_get_guest(label, &Default::default());
    let id = account.user_id.clone();
    player.id = id.clone();
    player.user_id = id.clone();
    player.save["realm"] = json!("luyen_khi_1");
    player.save["stones"] = json!(100);
    player.save["exp"] = json!(10);
    player.meditating = true;
    let (tx, rx) = mpsc::unbounded_channel();
    player.tx = tx;
    account.has_char = true;
    account.appearance = player.appearance.clone();
    account.save = player.persisted_save();
    account.map_id = player.map_id.clone();
    account.khu = player.khu;
    account.x = player.x;
    account.y = player.y;
    state.accounts.insert(id.clone(), account);
    state.try_save_accounts().unwrap();
    state
        .active_sessions
        .insert(id.clone(), "transfer-session".into());
    state
        .online_users
        .insert(id.clone(), (player.map_id.clone(), player.khu));
    let source = state.get_or_create_room(&player.map_id, player.khu);
    {
        let mut room = source.write().await;
        room.enemies.clear();
        room.snap_sq = 20;
        room.players.insert(id.clone(), player);
    }
    (id, source, rx)
}

fn command_transfer_packets(rx: &mut mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut packets = Vec::new();
    while let Ok(raw) = rx.try_recv() {
        packets.push(serde_json::from_str(&raw).unwrap());
    }
    packets
}

#[tokio::test]
async fn paid_warp_dispatch_tick_and_failed_transfer_preserve_progress_until_one_atomic_charge() {
    let state = test_support::state();
    let mut player = test_support::player(&state);
    player.x = 31.5 * 32.0;
    player.y = 12.5 * 32.0;
    let (id, source, mut rx) = command_transfer_fixture(&state, "paid-warp-tick", player).await;
    let before = source.read().await.players[&id].save.clone();
    let request = json!({"rid":1,"cost":0,"map":"duoc_vien","_paidTransport":{"cost":0}});
    let dispatched =
        social_activities::handle_social_cmd(&state, &source, &id, "truyentong.di", &request)
            .await
            .unwrap();
    assert_eq!(dispatched["ok"], true);
    assert_eq!(dispatched["cost"], 10);
    assert_eq!(source.read().await.players[&id].save, before);
    assert_eq!(state.accounts.get(&id).unwrap().save["stones"], 100);
    assert!(
        rx.try_recv().is_err(),
        "dispatch cannot announce a staged debit"
    );

    combat::tick_world(&state).await;
    let progressed = source.read().await.players[&id].save.clone();
    assert!(progressed["exp"].as_i64().unwrap() > 10);
    assert_eq!(progressed["stones"], 100);
    assert_eq!(
        state.accounts.get(&id).unwrap().save["exp"],
        progressed["exp"]
    );
    for packet in command_transfer_packets(&mut rx) {
        assert_ne!(packet["op"], "map");
        if packet["op"] == "state" {
            assert_eq!(packet["save"]["stones"], 100);
        }
    }

    let tx = source.read().await.players[&id].tx.clone();
    test_support::fail_writes(&state, true);
    assert!(transfer_after_command(
        &state,
        &source,
        &id,
        &id,
        &dispatched["_serverWarp"],
        tx.clone(),
    )
    .await
    .is_err());
    publish_failed_command_transfer(&source, &id, "truyentong.di").await;
    assert_eq!(source.read().await.players[&id].save, progressed);
    assert_eq!(state.accounts.get(&id).unwrap().save["stones"], 100);
    assert_eq!(
        state.accounts.get(&id).unwrap().save["exp"],
        progressed["exp"]
    );
    for packet in command_transfer_packets(&mut rx) {
        assert_ne!(packet["op"], "map");
        if packet["op"] == "state" {
            assert_eq!(packet["save"]["stones"], 100);
            assert_eq!(packet["save"]["exp"], progressed["exp"]);
        }
    }

    test_support::fail_writes(&state, false);
    let retry = social_activities::handle_social_cmd(
        &state,
        &source,
        &id,
        "truyentong.di",
        &json!({"rid":2}),
    )
    .await
    .unwrap();
    let destination =
        transfer_after_command(&state, &source, &id, &id, &retry["_serverWarp"], tx.clone())
            .await
            .unwrap()
            .unwrap()
            .room;
    assert_eq!(destination.read().await.players[&id].save["stones"], 90);
    assert_eq!(
        destination.read().await.players[&id].save["exp"],
        progressed["exp"]
    );
    assert!(command_transfer_packets(&mut rx)
        .iter()
        .any(|packet| packet["op"] == "state"
            && packet["reason"] == "init"
            && packet["save"]["stones"] == 90));
    assert!(
        transfer_after_command(&state, &destination, &id, &id, &retry["_serverWarp"], tx,)
            .await
            .is_err(),
        "a completed source admission cannot charge again at its destination"
    );
    let restarted = test_support::restart(&state);
    let saved = restarted.accounts.get(&id).unwrap();
    assert_eq!(saved.map_id, "bat_quai_thach_phan");
    assert_eq!(saved.save["stones"], 90);
    assert_eq!(saved.save["exp"], progressed["exp"]);
}

#[tokio::test]
async fn paid_warp_transfer_rechecks_source_session_fee_destination_and_current_pad() {
    let state = test_support::state();
    let mut player = test_support::player(&state);
    player.x = 31.5 * 32.0;
    player.y = 12.5 * 32.0;
    let (id, source, mut rx) =
        command_transfer_fixture(&state, "paid-warp-admission", player).await;
    let dispatched = social_activities::handle_social_cmd(
        &state,
        &source,
        &id,
        "truyentong.di",
        &json!({"rid":1}),
    )
    .await
    .unwrap();
    let tx = source.read().await.players[&id].tx.clone();
    let original = dispatched["_serverWarp"].clone();
    let mut invalid = Vec::new();
    for (key, value) in [
        ("cost", json!(0)),
        ("sourceMap", json!("duoc_vien")),
        ("sourceKhu", json!(2)),
        ("sourceEpoch", json!(999)),
        ("session", json!("other-session")),
    ] {
        let mut warp = original.clone();
        warp["_paidTransport"][key] = value;
        invalid.push(warp);
    }
    let mut wrong_destination = original.clone();
    wrong_destination["map"] = json!("duoc_vien");
    invalid.push(wrong_destination);
    for warp in invalid {
        assert!(!matches!(
            transfer_after_command(&state, &source, &id, &id, &warp, tx.clone()).await,
            Ok(Some(_))
        ));
        assert_eq!(source.read().await.players[&id].save["stones"], 100);
        assert_eq!(state.accounts.get(&id).unwrap().save["stones"], 100);
    }
    source.write().await.players.get_mut(&id).unwrap().x += 200.0;
    assert!(
        transfer_after_command(&state, &source, &id, &id, &original, tx)
            .await
            .is_err()
    );
    assert_eq!(state.accounts.get(&id).unwrap().map_id, "tan_vien");
    assert_eq!(source.read().await.players[&id].save["stones"], 100);
    assert!(rx.try_recv().is_err());
}

#[tokio::test]
async fn hac_thi_prison_transfer_failure_keeps_committed_reward_and_retries_with_a_new_rid() {
    let state = test_support::state();
    let mut player = test_support::player(&state);
    player.map_id = "bat_quai_thach_phan".into();
    let map = state.find_map_def(&player.map_id).unwrap();
    let npc = map["props"]
        .as_array()
        .unwrap()
        .iter()
        .find(|npc| npc["id"] == "chap_phap_su")
        .unwrap();
    player.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
    player.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
    player.save["flags"]["nhan_so_sach"] = json!(true);
    player.save["bag"]["so_sach_quy_nha"] = json!(1);
    let (id, source, mut rx) = command_transfer_fixture(&state, "prison-warp-retry", player).await;
    let request = json!({"rid":1,"requestId":"prison-book","nhanh":"B"});
    let accepted =
        social_activities::handle_social_cmd(&state, &source, &id, "hacthi.giaoSo", &request)
            .await
            .unwrap();
    assert_eq!(accepted["ok"], true);
    assert_eq!(accepted["_serverWarp"]["map"], "bat_quai_thach_phan");
    assert_eq!(state.accounts.get(&id).unwrap().save["stones"], 1600);
    assert!(
        state.accounts.get(&id).unwrap().save["flags"]["activity_receipts"]["receipts"]["1"]
            ["result"]
            .get("_serverWarp")
            .is_none()
    );
    command_transfer_packets(&mut rx);
    combat::tick_world(&state).await;
    let progressed = source.read().await.players[&id].save.clone();
    assert!(progressed["exp"].as_i64().unwrap() > 10);
    assert_eq!(progressed["stones"], 1600);
    command_transfer_packets(&mut rx);

    let tx = source.read().await.players[&id].tx.clone();
    test_support::fail_writes(&state, true);
    assert!(transfer_after_command(
        &state,
        &source,
        &id,
        &id,
        &accepted["_serverWarp"],
        tx.clone(),
    )
    .await
    .is_err());
    publish_failed_command_transfer(&source, &id, "hacthi.giaoSo").await;
    assert_eq!(source.read().await.players[&id].save, progressed);
    assert_eq!(state.accounts.get(&id).unwrap().save["stones"], 1600);
    assert_eq!(
        combat::bag_item_count(&state.accounts.get(&id).unwrap().save, "so_sach_quy_nha"),
        0
    );
    for packet in command_transfer_packets(&mut rx) {
        assert_ne!(packet["op"], "map");
        if packet["op"] == "state" {
            assert_eq!(packet["save"]["stones"], 1600);
            assert_eq!(packet["save"]["exp"], progressed["exp"]);
        }
    }

    test_support::fail_writes(&state, false);
    let retry = social_activities::handle_social_cmd(
        &state,
        &source,
        &id,
        "hacthi.giaoSo",
        &json!({"rid":2,"requestId":"prison-book","nhanh":"B"}),
    )
    .await
    .unwrap();
    assert_eq!(retry["ok"], true);
    assert_eq!(retry["_serverWarp"], accepted["_serverWarp"]);
    let destination = transfer_after_command(&state, &source, &id, &id, &retry["_serverWarp"], tx)
        .await
        .unwrap()
        .unwrap()
        .room;
    let retry_after_arrival = social_activities::handle_social_cmd(
        &state,
        &destination,
        &id,
        "hacthi.giaoSo",
        &json!({"rid":3,"requestId":"prison-book","nhanh":"B"}),
    )
    .await
    .unwrap();
    assert_eq!(retry_after_arrival["ok"], true);
    assert!(retry_after_arrival.get("_serverWarp").is_none());
    let restarted = test_support::restart(&state);
    let saved = restarted.accounts.get(&id).unwrap();
    assert_eq!((saved.x, saved.y), (51.5 * 32.0, 11.5 * 32.0));
    assert_eq!(saved.save["stones"], 1600);
    assert_eq!(saved.save["exp"], progressed["exp"]);
    assert_eq!(combat::bag_item_count(&saved.save, "so_sach_quy_nha"), 0);
    assert!(saved.save["hacThi"]["giamDen"].as_i64().unwrap() > AppState::now_ms());
}

#[tokio::test]
async fn character_creation_storage_failure_has_no_spawn_and_retry_is_durable() {
    let state = test_support::state();
    let account = state.create_or_get_guest("char-durable", &Default::default());
    let id = account.user_id.clone();
    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let (mut client, _) = connect_async(format!("ws://{address}/")).await.unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
    // A ping acts as a fence so unexpected map/spawn packets cannot be hidden
    // by a helper that skips unrelated messages.
    client
        .send(ClientMessage::Text(json!({"op":"ping","t":1}).to_string()))
        .await
        .unwrap();
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            assert_ne!(value["op"], "map");
            if value["op"] == "pong" {
                break;
            }
        }
    }
    crate::state::test_support::fail_writes(&state, true);
    let create = json!({"op":"create_char","appearance":{"name":"DurableChar","gender":"male","outfit":"nam_luyen_khi_thanh_van"}}).to_string();
    client
        .send(ClientMessage::Text(create.clone()))
        .await
        .unwrap();
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            assert_ne!(value["op"], "map", "failed creation spawned a player");
            if value["op"] == "err" {
                assert_eq!(value["code"], "persistence_unavailable");
                assert!(!raw.contains(&state.data_dir.display().to_string()));
                break;
            }
        }
    }
    assert!(!state.accounts.get(&id).unwrap().has_char);
    assert!(!state.online_users.contains_key(&id));
    crate::state::test_support::fail_writes(&state, false);
    client
        .send(ClientMessage::Text(create.clone()))
        .await
        .unwrap();
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            assert_ne!(value["op"], "err", "retry failed: {raw}");
            if value["op"] == "status" {
                break;
            }
        }
    }
    let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
    let persisted = saved.iter().find(|saved| saved.user_id == id).unwrap();
    assert!(persisted.has_char);
    assert_eq!(persisted.appearance["name"], "DurableChar");
    assert!(state.online_users.contains_key(&id));
    let before = persisted.save.clone();
    client.send(ClientMessage::Text(create)).await.unwrap();
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            if value["op"] == "err" {
                assert_eq!(value["code"], "character_exists");
                break;
            }
        }
    }
    assert_eq!(state.accounts.get(&id).unwrap().save, before);
    client.close(None).await.unwrap();
    state.begin_shutdown();
    tokio::time::timeout(std::time::Duration::from_secs(3), state.wait_for_sessions())
        .await
        .unwrap();
    server.abort();
}

#[tokio::test]
async fn map_transfer_cannot_restore_credentials_rotated_while_waiting_for_the_room() {
    let state = test_support::state();
    let account = state.create_or_get_guest("warp-auth", &Default::default());
    let id = account.user_id.clone();
    let source = state.get_or_create_room("tan_vien", 1);
    let mut player = test_support::player(&state);
    player.id = id.clone();
    player.user_id = id.clone();
    player.save["stones"] = json!(321);
    let mut locked = source.write().await;
    locked.players.insert(id.clone(), player);
    let (tx, _rx) = mpsc::unbounded_channel();
    let warp = json!({"map":"dai_hoi_dau","khu":124,"tx":8,"ty":10});
    let transfer = transfer_after_command(&state, &source, &id, &id, &warp, tx);
    tokio::pin!(transfer);
    assert!(futures::poll!(&mut transfer).is_pending());
    state
        .update_account_durable(&id, |candidate| {
            candidate.token = "rotated-during-warp".into();
            candidate.password_hash = "upgraded-during-warp".into();
            Ok(())
        })
        .unwrap();
    drop(locked);
    let destination = transfer.await.unwrap().unwrap().room;
    assert_eq!(destination.read().await.map_id, "dai_hoi_dau");
    let current = state.accounts.get(&id).unwrap();
    assert_eq!(current.token, "rotated-during-warp");
    assert_eq!(current.password_hash, "upgraded-during-warp");
    assert_eq!(current.save["stones"], 321);
    drop(current);
    assert!(!state.token_index.contains_key(&account.token));
    assert_eq!(
        state
            .token_index
            .get("rotated-during-warp")
            .unwrap()
            .value(),
        &id
    );
    let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
    let saved = saved.iter().find(|saved| saved.user_id == id).unwrap();
    assert_eq!(saved.token, "rotated-during-warp");
    assert_eq!(saved.password_hash, "upgraded-during-warp");
    assert_eq!(saved.map_id, "dai_hoi_dau");
}

#[test]
fn failed_transfer_refund_preserves_formation_end_and_pending_state() {
    let state = test_support::state();
    let mut player = test_support::player(&state);
    player.save = json!({
        "stones": 100,
        "flags": {
            "active_formation": {"formation": {"formationId": "formation-1"}},
            "formation_upkeep": {"formation-1": {"budgetSpent": 2}},
            "unrelated": true
        }
    });
    let before_transfer = player.save.clone();

    // This is the in-memory state after an ambiguous end commit: its journal
    // has removed the durable formation, even though travel itself failed.
    player.save["stones"] = json!(90);
    player.save["flags"]
        .as_object_mut()
        .unwrap()
        .remove("active_formation");
    player.save["flags"]["formation_upkeep"] = json!({});
    player
        .skill_ready_at
        .insert("_formation_tu_linh".into(), 1234);
    formation::restore_save_after_failed_transfer(&mut player, before_transfer);

    assert_eq!(player.save["stones"], 100);
    assert!(player.save["flags"]["active_formation"].is_null());
    assert_eq!(player.save["flags"]["formation_upkeep"], json!({}));
    assert_eq!(player.save["flags"]["unrelated"], true);
    assert_eq!(
        player.persisted_save()["_serverRuntime"]["skillReadyAt"]["_formation_tu_linh"],
        1234
    );

    // If the end did not publish, the current durable snapshot remains and is
    // restored alongside the command refund for a later retry.
    player.save["flags"]["active_formation"] = json!({
        "formation": {"formationId": "formation-1"}
    });
    player.save["flags"]["formation_upkeep"] = json!({
        "formation-1": {"budgetSpent": 2}
    });
    player.save["stones"] = json!(90);
    let before_pending_transfer = json!({"stones": 100, "flags": {"unrelated": true}});
    formation::restore_save_after_failed_transfer(&mut player, before_pending_transfer);
    assert_eq!(player.save["stones"], 100);
    assert_eq!(
        player.save["flags"]["active_formation"]["formation"]["formationId"],
        "formation-1"
    );
    assert_eq!(
        player.save["flags"]["formation_upkeep"]["formation-1"]["budgetSpent"],
        2
    );
}
