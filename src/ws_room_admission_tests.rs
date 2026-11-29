use super::*;
use crate::state::test_support;

fn account(state: &AppState, name: &str, map: &str, khu: u32) -> AccountRecord {
    let mut account = state.create_or_get_guest(name, &Default::default());
    account.has_char = true;
    account.map_id = map.into();
    account.khu = khu;
    state
        .accounts
        .insert(account.user_id.clone(), account.clone());
    account
}

async fn spawn(state: &Arc<AppState>, account: &AccountRecord) -> Arc<RwLock<MapRoom>> {
    let (tx, _rx) = mpsc::unbounded_channel();
    spawn_player_into_world(state, account, tx, 1, None)
        .await
        .unwrap()
}

#[tokio::test]
async fn room_admission_full_login_is_read_only_and_leaving_allows_refill() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let first = account(&state, "first", "tan_vien", 1);
    let second = account(&state, "second", "tan_vien", 1);
    let room = spawn(&state, &first).await;
    let before = state.accounts.get(&second.user_id).unwrap().clone();
    let (tx, mut rx) = mpsc::unbounded_channel();
    assert!(matches!(
        spawn_player_into_world(&state, &second, tx.clone(), 1, None).await,
        Err(AccountCommitError::RoomFull)
    ));
    assert!(
        rx.try_recv().is_err(),
        "full room must not publish initialized state"
    );
    assert!(!state.online_users.contains_key(&second.user_id));
    assert_eq!(
        state.accounts.get(&second.user_id).unwrap().save,
        before.save
    );
    assert_eq!(room.read().await.players.len(), 1);

    room.write().await.players.remove(&first.user_id);
    state.online_users.remove(&first.user_id);
    spawn_player_into_world(&state, &second, tx, 1, None)
        .await
        .unwrap();
    let locked = room.read().await;
    assert_eq!(locked.players.len(), 1);
    assert!(locked.players.contains_key(&second.user_id));
    assert!(locked.admission_reservations.lock().unwrap().is_empty());
}

#[tokio::test]
async fn room_admission_concurrent_logins_cannot_exceed_configured_capacity() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 3;
    let accounts: Vec<_> = (0..16)
        .map(|index| account(&state, &format!("join-{index}"), "tan_vien", 1))
        .collect();
    let results = futures::future::join_all(accounts.iter().map(|account| {
        let (tx, _rx) = mpsc::unbounded_channel();
        spawn_player_into_world(&state, account, tx, 1, None)
    }))
    .await;
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 3);
    assert_eq!(
        results
            .iter()
            .filter(|result| matches!(result, Err(AccountCommitError::RoomFull)))
            .count(),
        13
    );
    let room = state.get_or_create_room("tan_vien", 1);
    assert_eq!(room.read().await.players.len(), 3);
    assert_eq!(state.online_users.len(), 3);
    assert!(room
        .read()
        .await
        .admission_reservations
        .lock()
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn room_admission_own_reconnect_and_same_room_warp_keep_one_slot() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let first = account(&state, "reconnect", "tan_vien", 1);
    let room = spawn(&state, &first).await;
    let previous = room.read().await.players[&first.user_id].clone();
    let (tx, _rx) = mpsc::unbounded_channel();
    spawn_player_into_world(&state, &first, tx.clone(), 2, Some(previous))
        .await
        .unwrap();
    let moved = transfer_after_command(
        &state,
        &room,
        &first.user_id,
        &first.user_id,
        &json!({"map":"tan_vien","khu":1,"tx":8,"ty":26}),
        tx,
    )
    .await
    .unwrap()
    .unwrap();
    assert!(Arc::ptr_eq(&moved.room, &room));
    assert_eq!(room.read().await.players.len(), 1);
    assert_eq!(state.online_users.len(), 1);
}

#[tokio::test]
async fn room_admission_full_paid_transfer_keeps_location_fee_and_duel() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let first = account(&state, "traveller", "tan_vien", 1);
    let blocker = account(&state, "blocker", "bat_quai_thach_phan", 1);
    let source = spawn(&state, &first).await;
    let destination = spawn(&state, &blocker).await;
    {
        let mut locked = source.write().await;
        let player = locked.players.get_mut(&first.user_id).unwrap();
        player.x = 31.5 * 32.0;
        player.y = 12.5 * 32.0;
    }
    let reply = social_activities::handle_social_cmd(
        &state,
        &source,
        &first.user_id,
        "truyentong.di",
        &json!({}),
    )
    .await
    .expect("transport handler");
    assert_eq!(reply["ok"], true, "{reply}");
    let warp = reply["_serverWarp"].clone();
    assert!(warp.is_object());
    // A full room is rejected before even transient source-room changes.
    source
        .write()
        .await
        .players
        .get_mut(&first.user_id)
        .unwrap()
        .duel_target_id = Some("opponent".into());
    let before = source.read().await.players[&first.user_id].clone();
    let saved_before = state.accounts.get(&first.user_id).unwrap().clone();
    let (tx, mut rx) = mpsc::unbounded_channel();
    assert!(matches!(
        transfer_after_command(&state, &source, &first.user_id, &first.user_id, &warp, tx).await,
        Err(AccountCommitError::RoomFull)
    ));
    assert!(rx.try_recv().is_err());
    let locked = source.read().await;
    let after = &locked.players[&first.user_id];
    assert_eq!(
        (after.x, after.y, after.khu),
        (before.x, before.y, before.khu)
    );
    assert_eq!(after.save, before.save);
    assert_eq!(after.duel_target_id, before.duel_target_id);
    assert_eq!(destination.read().await.players.len(), 1);
    let saved_after = state.accounts.get(&first.user_id).unwrap();
    assert_eq!(saved_after.map_id, saved_before.map_id);
    assert_eq!(saved_after.save, saved_before.save);
}

#[tokio::test]
async fn room_admission_cancelled_transfer_releases_destination_reservation() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let first = account(&state, "cancel", "tan_vien", 1);
    let source = spawn(&state, &first).await;
    let destination = state.get_or_create_room("tan_vien", 2);
    // A shared guard permits the preflight snapshot but stalls the final
    // source mutation after its destination slot has been reserved.
    let locked = source.read().await;
    let transfer_state = state.clone();
    let transfer_source = source.clone();
    let id = first.user_id.clone();
    let task = tokio::spawn(async move {
        let (tx, _rx) = mpsc::unbounded_channel();
        transfer_after_command(
            &transfer_state,
            &transfer_source,
            &id,
            &id,
            &json!({"map":"tan_vien","khu":2,"tx":8,"ty":26}),
            tx,
        )
        .await
    });
    tokio::time::timeout(std::time::Duration::from_secs(2), async {
        loop {
            if !destination
                .read()
                .await
                .admission_reservations
                .lock()
                .unwrap()
                .is_empty()
            {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(matches!(
        room_admission::reserve(&state, &destination, "competitor").await,
        Err(AccountCommitError::RoomFull)
    ));
    task.abort();
    assert!(matches!(task.await, Err(error) if error.is_cancelled()));
    assert!(room_admission::reserve(&state, &destination, "competitor")
        .await
        .is_ok());
    assert!(locked.players.contains_key(&first.user_id));
    assert_eq!(state.accounts.get(&first.user_id).unwrap().khu, 1);
}

#[tokio::test]
async fn room_admission_private_match_limits_are_independent_of_public_cap() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    for (map, khu) in [
        ("dai_hoi_cho", 1),
        ("dai_hoi_dau", 123),
        ("dai_hoi_doi", 124),
        ("chien_bang_dai", 125),
        ("tam_ma", 1),
        ("tan_vien", 1_000_001),
    ] {
        let room = state.get_or_create_room(map, khu);
        let first = room_admission::reserve(&state, &room, "first")
            .await
            .unwrap();
        let second = room_admission::reserve(&state, &room, "second")
            .await
            .unwrap();
        drop((first, second));
    }
    let territory = state.get_or_create_room("phong_dia", 1);
    let first = room_admission::reserve(&state, &territory, "first")
        .await
        .unwrap();
    assert!(matches!(
        room_admission::reserve(&state, &territory, "second").await,
        Err(AccountCommitError::RoomFull)
    ));
    drop(first);
}

#[tokio::test]
async fn room_admission_rejected_storage_releases_slot_for_another_player() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let first = account(&state, "failed-storage", "tan_vien", 1);
    let second = account(&state, "after-storage", "tan_vien", 1);
    let (tx, _rx) = mpsc::unbounded_channel();
    test_support::fail_writes(&state, true);
    assert!(matches!(
        spawn_player_into_world(&state, &first, tx, 1, None).await,
        Err(AccountCommitError::Storage {
            published: false,
            ..
        })
    ));
    test_support::fail_writes(&state, false);
    let room = spawn(&state, &second).await;
    let locked = room.read().await;
    assert_eq!(locked.players.len(), 1);
    assert!(locked.players.contains_key(&second.user_id));
    assert!(locked.admission_reservations.lock().unwrap().is_empty());
}

#[tokio::test]
async fn room_admission_transfer_and_login_compete_for_the_same_last_slot() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let travelling = account(&state, "competing-transfer", "tan_vien", 1);
    let logging_in = account(&state, "competing-login", "tan_vien", 2);
    let source = spawn(&state, &travelling).await;
    let (transfer_tx, _transfer_rx) = mpsc::unbounded_channel();
    let (login_tx, _login_rx) = mpsc::unbounded_channel();
    let warp = json!({"map":"tan_vien","khu":2,"tx":8,"ty":26});
    let (transfer, login) = tokio::join!(
        transfer_after_command(
            &state,
            &source,
            &travelling.user_id,
            &travelling.user_id,
            &warp,
            transfer_tx
        ),
        spawn_player_into_world(&state, &logging_in, login_tx, 1, None),
    );
    assert_eq!(
        usize::from(transfer.is_ok()) + usize::from(login.is_ok()),
        1
    );
    let destination = state.get_or_create_room("tan_vien", 2);
    let locked = destination.read().await;
    assert_eq!(locked.players.len(), 1);
    if matches!(transfer, Err(AccountCommitError::RoomFull)) {
        assert!(source
            .read()
            .await
            .players
            .contains_key(&travelling.user_id));
        assert_eq!(state.accounts.get(&travelling.user_id).unwrap().khu, 1);
    } else {
        assert!(matches!(login, Err(AccountCommitError::RoomFull)));
        assert!(!source
            .read()
            .await
            .players
            .contains_key(&travelling.user_id));
        assert_eq!(state.accounts.get(&travelling.user_id).unwrap().khu, 2);
    }
    assert!(locked.admission_reservations.lock().unwrap().is_empty());
}

#[tokio::test]
async fn room_admission_websocket_refusal_reports_room_full_and_releases_session() {
    use tokio_tungstenite::{connect_async, tungstenite::Message as ClientMessage};

    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let occupying = account(&state, "occupying", "tan_vien", 1);
    let refused = account(&state, "refused", "tan_vien", 1);
    spawn(&state, &occupying).await;
    let app = axum::Router::new()
        .route("/ws", axum::routing::get(crate::ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let (mut client, _) = connect_async(format!("ws://{address}/ws")).await.unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"hello","token":refused.token}).to_string(),
        ))
        .await
        .unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        loop {
            let response = client.next().await.expect("full-room response").unwrap();
            if let ClientMessage::Text(text) = response {
                let packet: Value = serde_json::from_str(&text).unwrap();
                assert_ne!(packet["op"], "map");
                assert_ne!(packet["op"], "state");
                if packet["op"] == "err" {
                    assert_eq!(packet["code"], "room_full");
                    assert_eq!(packet["msg"], room_admission::FULL_MESSAGE);
                    break;
                }
            }
        }
        while state.active_sessions.contains_key(&refused.user_id) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("capacity refusal must be delivered before socket cleanup");
    assert_eq!(state.online_users.len(), 1);
    assert!(!state.online_users.contains_key(&refused.user_id));
    task.abort();
}

#[tokio::test]
async fn room_admission_expired_activity_checks_recovery_room_before_source_commit() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let travelling = account(&state, "expired-travel", "duoc_vien", 1);
    let occupying = account(&state, "occupied-recovery", "tan_vien", 1);
    let source = spawn(&state, &travelling).await;
    spawn(&state, &occupying).await;
    {
        let mut locked = source.write().await;
        locked.players.get_mut(&travelling.user_id).unwrap().save["svActivity"] =
            json!({"kind":"tamma","active":true,"map":"tam_ma","khu":1,"end":0});
    }
    let before = source.read().await.players[&travelling.user_id].clone();
    let saved = state.accounts.get(&travelling.user_id).unwrap().clone();
    let (tx, _rx) = mpsc::unbounded_channel();
    assert!(matches!(
        transfer_after_command(
            &state,
            &source,
            &travelling.user_id,
            &travelling.user_id,
            &json!({"map":"tam_ma","khu":1,"tx":8,"ty":10}),
            tx
        )
        .await,
        Err(AccountCommitError::RoomFull)
    ));
    let locked = source.read().await;
    assert_eq!(locked.players[&travelling.user_id].save, before.save);
    let after = state.accounts.get(&travelling.user_id).unwrap();
    assert_eq!(after.map_id, saved.map_id);
    assert_eq!(after.save, saved.save);
    assert!(state
        .get_or_create_room("tam_ma", 1)
        .read()
        .await
        .players
        .is_empty());
    drop(after);
    drop(locked);
    let recovery = state.get_or_create_room("tan_vien", 1);
    recovery.write().await.players.remove(&occupying.user_id);
    state.online_users.remove(&occupying.user_id);
    let (tx, _rx) = mpsc::unbounded_channel();
    let next = transfer_after_command(
        &state,
        &source,
        &travelling.user_id,
        &travelling.user_id,
        &json!({"map":"tam_ma","khu":1,"tx":8,"ty":10}),
        tx,
    )
    .await
    .unwrap()
    .unwrap();
    assert!(!next.persistence_pending);
    assert!(Arc::ptr_eq(&next.room, &recovery));
    assert!(!source
        .read()
        .await
        .players
        .contains_key(&travelling.user_id));
    assert_eq!(
        state.accounts.get(&travelling.user_id).unwrap().map_id,
        "tan_vien"
    );
}

#[tokio::test]
async fn room_admission_preflight_rejects_source_changes_without_overwriting_progress() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let travelling = account(&state, "changing-source", "tan_vien", 1);
    let source = spawn(&state, &travelling).await;
    let destination = state.get_or_create_room("tan_vien", 2);
    let locked_destination = destination.write().await;
    let (tx, _rx) = mpsc::unbounded_channel();
    let warp = json!({"map":"tan_vien","khu":2,"tx":8,"ty":26});
    let transfer = transfer_after_command(
        &state,
        &source,
        &travelling.user_id,
        &travelling.user_id,
        &warp,
        tx,
    );
    tokio::pin!(transfer);
    assert!(futures::poll!(&mut transfer).is_pending());
    source
        .write()
        .await
        .players
        .get_mut(&travelling.user_id)
        .unwrap()
        .save["exp"] = json!(4321);
    drop(locked_destination);
    assert!(matches!(transfer.await, Err(AccountCommitError::Stale)));
    assert_eq!(
        source.read().await.players[&travelling.user_id].save["exp"],
        4321
    );
    assert!(destination.read().await.players.is_empty());
    assert_eq!(state.accounts.get(&travelling.user_id).unwrap().khu, 1);
    assert!(destination
        .read()
        .await
        .admission_reservations
        .lock()
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn room_admission_activity_expiring_while_source_is_locked_aborts_before_effects() {
    let state = test_support::state();
    state.config.write().await.server.max_players_per_khu = 1;
    let travelling = account(&state, "expiry-race", "duoc_vien", 1);
    let source = spawn(&state, &travelling).await;
    let destination = state.get_or_create_room("tam_ma", 1);
    let expires = AppState::now_ms() + 1_000;
    {
        let mut locked = source.write().await;
        let player = locked.players.get_mut(&travelling.user_id).unwrap();
        player.save["svActivity"] =
            json!({"kind":"tamma","active":true,"map":"tam_ma","khu":1,"end":expires});
        player.duel_target_id = Some("opponent".into());
    }
    let locked_source = source.read().await;
    let before = locked_source.players[&travelling.user_id].clone();
    let account_before = state.accounts.get(&travelling.user_id).unwrap().clone();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let warp = json!({"map":"tam_ma","khu":1,"tx":8,"ty":10});
    let transfer = transfer_after_command(
        &state,
        &source,
        &travelling.user_id,
        &travelling.user_id,
        &warp,
        tx,
    );
    tokio::pin!(transfer);
    assert!(futures::poll!(&mut transfer).is_pending());
    assert!(destination
        .read()
        .await
        .admission_reservations
        .lock()
        .unwrap()
        .contains_key(&travelling.user_id));
    let wait_ms = (expires - AppState::now_ms()).max(0) as u64 + 10;
    tokio::time::sleep(std::time::Duration::from_millis(wait_ms)).await;
    drop(locked_source);
    assert!(matches!(transfer.await, Err(AccountCommitError::Stale)));
    let locked = source.read().await;
    let after = &locked.players[&travelling.user_id];
    assert_eq!(after.save, before.save);
    assert_eq!(after.duel_target_id, before.duel_target_id);
    let saved_after = state.accounts.get(&travelling.user_id).unwrap();
    assert_eq!(saved_after.map_id, account_before.map_id);
    assert_eq!(saved_after.save, account_before.save);
    assert!(destination.read().await.players.is_empty());
    assert!(destination
        .read()
        .await
        .admission_reservations
        .lock()
        .unwrap()
        .is_empty());
    assert!(rx.try_recv().is_err());
}
