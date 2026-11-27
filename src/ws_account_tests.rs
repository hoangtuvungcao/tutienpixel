use super::*;
use crate::state::test_support;
use tokio_tungstenite::{connect_async, tungstenite::Message as ClientMessage};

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
    let path = state.data_dir.join("accounts.json");
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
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
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, original).unwrap();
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
    let saved: Vec<AccountRecord> =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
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
    let path = state.data_dir.join("accounts.json");
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"truyentong.di","rid":41}).to_string(),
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
            assert_ne!(value["op"], "map", "uncommitted transfer announced a map");
            if value["op"] == "ack" && value["rid"] == 41 {
                assert_eq!(value["ok"], false);
                assert_eq!(value["code"], "persistence_unavailable");
                break;
            }
        }
    }
    let source = state.get_or_create_room("tan_vien", 1);
    assert_eq!(source.read().await.players[&id].save["stones"], 100);
    assert_eq!(state.accounts.get(&id).unwrap().map_id, "tan_vien");
    assert_eq!(state.accounts.get(&id).unwrap().save["stones"], 100);
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, original).unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"truyentong.di","rid":42}).to_string(),
        ))
        .await
        .unwrap();
    let mut saw_map = false;
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(3), client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let ClientMessage::Text(raw) = message {
            let value: Value = serde_json::from_str(&raw).unwrap();
            if value["op"] == "map" {
                assert_eq!(value["mapId"], "bat_quai_thach_phan");
                saw_map = true;
            }
            if value["op"] == "ack" && value["rid"] == 42 {
                assert_eq!(value["ok"], true);
                break;
            }
        }
    }
    assert!(saw_map);
    let saved: Vec<AccountRecord> =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let saved = saved.iter().find(|saved| saved.user_id == id).unwrap();
    assert_eq!(saved.save["stones"], 90);
    assert_eq!(saved.map_id, "bat_quai_thach_phan");
    assert!(!source.read().await.players.contains_key(&id));
    client.close(None).await.unwrap();
    state.begin_shutdown();
    tokio::time::timeout(std::time::Duration::from_secs(3), state.wait_for_sessions())
        .await
        .unwrap();
    // test_support keeps catalogs in memory; materialize only these immutable
    // catalogs in its temporary directory for the actual startup loader.
    for catalog in ["game_data.json", "world_data.json", "giftcodes.json"] {
        std::fs::copy(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("data")
                .join(catalog),
            state.data_dir.join(catalog),
        )
        .unwrap();
    }
    let restarted = AppState::new(state.base_dir.clone(), None).unwrap();
    assert_eq!(restarted.accounts.get(&id).unwrap().save["stones"], 90);
    assert_eq!(
        restarted.accounts.get(&id).unwrap().map_id,
        "bat_quai_thach_phan"
    );
    server.abort();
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
    let path = state.data_dir.join("accounts.json");
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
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
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, original).unwrap();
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
    let saved: Vec<AccountRecord> =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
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
    let saved: Vec<AccountRecord> = serde_json::from_str(
        &std::fs::read_to_string(state.data_dir.join("accounts.json")).unwrap(),
    )
    .unwrap();
    let saved = saved.iter().find(|saved| saved.user_id == id).unwrap();
    assert_eq!(saved.token, "rotated-during-warp");
    assert_eq!(saved.password_hash, "upgraded-during-warp");
    assert_eq!(saved.map_id, "dai_hoi_dau");
}
