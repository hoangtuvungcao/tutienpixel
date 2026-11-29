use crate::state::{
    build_cs_packet, get_realm_stats, AccountCommitError, AccountRecord, AppState, MapRoom,
    OnlinePlayer,
};
use crate::systems::{
    combat::{self, broadcast_room, send_to_player},
    cultivation, formation, inventory, multiplayer, social_activities, social_competitions,
    tournament,
};
use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

/// `ps` is the animation name consumed by the public remote-player renderer.
/// Keep it to the finite client animation vocabulary instead of relaying an
/// arbitrary, potentially very large string in every room snapshot.
fn sanitize_move_pose(value: Option<&Value>) -> Option<String> {
    let pose = value?.as_str()?;
    if pose.len() > 8
        || !matches!(
            pose,
            "idle" | "attack" | "seal" | "palm" | "gather" | "guard" | "cast"
        )
    {
        return None;
    }
    Some(pose.to_owned())
}

#[cfg(test)]
#[path = "ws_account_tests.rs"]
mod account_integration_tests;
#[cfg(test)]
#[path = "ws_native_dungeon_tests.rs"]
mod native_dungeon_integration_tests;
#[cfg(test)]
#[path = "ws_room_admission_tests.rs"]
mod room_admission_integration_tests;
#[cfg(test)]
#[path = "ws_territory_tests.rs"]
mod territory_integration_tests;
use uuid::Uuid;

#[path = "ws_appearance.rs"]
mod appearance;
#[path = "ws_movement.rs"]
mod movement;
#[path = "ws_room_admission.rs"]
mod room_admission;
#[path = "ws_transport.rs"]
mod transport;

pub(crate) fn refresh_public_appearance(state: &AppState, player: &mut OnlinePlayer) {
    appearance::refresh(state, player);
}

/// Animation intent is cosmetic. In particular, only the meditate command can
/// enable resource recovery; a movement packet may only cancel it by moving.
fn apply_move_animation(player: &mut OnlinePlayer, packet: &Value, moved: bool) {
    if moved {
        player.meditating = false;
    }
    if player.meditating {
        player.state = "sit".into();
        player.pose = None;
        return;
    }
    let requested = packet["st"].as_str().unwrap_or("idle");
    player.state = match requested {
        "run" if social_competitions::has_convoy(player) => "walk",
        "idle" | "walk" | "run" | "attack" | "cast" | "pose" => requested,
        _ => "idle",
    }
    .into();
    player.pose = if player.state == "pose" {
        sanitize_move_pose(packet.get("ps"))
    } else {
        None
    };
}

pub async fn handle_ws_socket(
    socket: WebSocket,
    state: Arc<AppState>,
    peer_ip: Option<std::net::IpAddr>,
) {
    let (ws_tx, mut ws_rx) = socket.split();
    let (tx, rx) = mpsc::unbounded_channel::<String>();

    let mut writer_task = tokio::spawn(async move {
        let reason = transport::run_writer(ws_tx, rx, transport::WriterLimits::default()).await;
        if reason != transport::WriterExit::InputClosed {
            tracing::warn!(
                ?reason,
                "WebSocket writer closed a failed or slow connection"
            );
        }
    });

    let mut current_player_id: Option<String> = None;
    let mut current_user_id: Option<String> = None;
    let mut current_room: Option<Arc<RwLock<MapRoom>>> = None;
    let session_id = Uuid::new_v4().to_string();
    let mut authenticated_token = String::new();
    let mut move_at = AppState::now_ms();
    let mut move_credit = 64.0_f64;
    let mut movement_geometry = movement::MovementGeometry::default();
    let mut rate_window = AppState::now_ms();
    let mut rate_count = 0_u32;
    let mut shutdown = state.shutdown_receiver();
    let hello_deadline = tokio::time::Instant::now() + crate::ws_admission::HELLO_TIMEOUT;
    let hello_timeout = tokio::time::sleep_until(hello_deadline);
    tokio::pin!(hello_timeout);
    let mut transport_tick = tokio::time::interval(std::time::Duration::from_millis(100));
    // Travel/storage delays should not replay a backlog of identical warp
    // checks against the same connection when its handler becomes runnable.
    transport_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        if *shutdown.borrow() {
            break;
        }
        // Neither pings, malformed packets nor unsuccessful authentication
        // reset this deadline. Authenticated sessions keep their normal life.
        if current_user_id.is_none() && tokio::time::Instant::now() >= hello_deadline {
            break;
        }
        // Administrative bans and revoked sessions also terminate idle sockets.
        if let Some(uid) = current_user_id.as_ref() {
            if crate::admin::is_banned(&state, uid)
                || !state
                    .accounts
                    .get(uid)
                    .is_some_and(|a| a.token == authenticated_token)
            {
                let _ = tx.send(json!({"op":"err","code":"auth","msg":"Phiên đăng nhập đã kết thúc hoặc tài khoản đã bị khóa."}).to_string());
                break;
            }
        }
        let message = tokio::select! {
            _ = shutdown.changed() => break,
            _ = tx.closed() => break,
            _ = &mut hello_timeout, if current_user_id.is_none() => break,
            _ = transport_tick.tick() => {
                if let (Some(pid), Some(uid), Some(room)) = (&current_player_id, &current_user_id, &current_room) {
                    social_activities::tick_tam_ma(&state, pid).await;
                    let admin_warp = state.admin_warps.remove(uid).map(|(_, warp)| warp);
                    let is_admin_warp = admin_warp.is_some();
                    let (warp, warp_kind) = if admin_warp.is_some() { (admin_warp, 0) } else { match tournament::pending_warp(&state, pid).await {
                        Some(warp) => (Some(warp), 1),
                        None => {
                            match social_competitions::pending_ladder_warp(&state, pid).await {
                                Some(warp) => (Some(warp), 2),
                                None => {
                                    match social_competitions::pending_territory_warp(&state, pid).await {
                                        Some(warp) => (Some(warp), 3),
                                        None => {
                                            let mut locked = room.write().await;
                                            if let Some(warp)=locked.players.get(pid).and_then(social_activities::pending_activity_warp) {
                                                (Some(warp),4)
                                            } else {
                                                (locked.players.get_mut(pid).and_then(|p| social_activities::pending_stuck_warp(p,AppState::now_ms())), 0)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }};
                    if let Some(warp) = warp {
                        let transferred = transfer_after_command(&state,room,pid,uid,&warp,tx.clone()).await;
                        if is_admin_warp && transferred.as_ref().is_err_and(|error| !error.published()) {
                            let mut retry = warp.clone();
                            if !matches!(&transferred, Err(AccountCommitError::RoomFull)) && retry["_storageWarning"] != true {
                                let _ = tx.send(json!({"op":"err","code":"persistence_unavailable","msg":"Chưa lưu được dịch chuyển của quản trị viên. Máy chủ sẽ thử lại khi bộ nhớ phục hồi."}).to_string());
                                retry["_storageWarning"] = json!(true);
                            }
                            // A newer administrator instruction takes priority.
                            state.admin_warps.entry(uid.clone()).or_insert(retry);
                        }
                        if let Ok(Some(next)) = transferred {
                            let pending = next.persistence_pending;
                            current_room=Some(next.room);
                            move_credit=0.0;
                            move_at=AppState::now_ms();
                            // Keep queued activity travel until its destination is durable.
                            // A replay carries current vitals and never repeats rewards.
                            if !pending {
                                match warp_kind {
                                    1 => { tournament::ack_warp(&state, pid, &warp).await; }
                                    2 => { social_competitions::ack_ladder_warp(&state, pid, &warp).await; }
                                    3 => { social_competitions::ack_territory_warp(&state, pid, &warp).await; }
                                    4 => { if let Some(room)=&current_room {
                                        acknowledge_activity_travel(&state,room,pid,&warp).await;
                                    } }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                continue;
            }
            message = ws_rx.next() => message,
        };
        let Some(Ok(msg)) = message else { break };
        if *shutdown.borrow() {
            break;
        }
        let text = match msg {
            Message::Text(t) => t,
            Message::Binary(b) => String::from_utf8_lossy(&b).to_string(),
            Message::Ping(_) | Message::Pong(_) => continue,
            Message::Close(_) => break,
        };
        if tx.is_closed() {
            break;
        }
        if text.len() > 32_768 {
            break;
        }
        let now = AppState::now_ms();
        if now - rate_window >= 1000 {
            rate_window = now;
            rate_count = 0;
        }
        rate_count += 1;
        if rate_count > 100 {
            break;
        }
        if let Some(uid) = current_user_id.as_ref() {
            if !state
                .accounts
                .get(uid)
                .map(|a| a.token == authenticated_token)
                .unwrap_or(false)
            {
                let _ = tx.send(
                    json!({"op":"err","code":"auth","msg":"Phiên đăng nhập đã hết hạn."})
                        .to_string(),
                );
                break;
            }
        }

        let parsed: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let chat_operation = matches!(parsed["op"].as_str(), Some("chat" | "whisper"))
            || parsed["cmd"].as_str() == Some("sect.chat");
        if chat_operation
            && current_user_id
                .as_ref()
                .is_some_and(|uid| crate::admin::muted_until(&state, uid) > 0)
        {
            let _ = tx.send(
                json!({"op":"err","code":"muted","msg":"Tài khoản đang bị cấm chat."}).to_string(),
            );
            continue;
        }

        // The active web client wraps gameplay intents in `{op:"cmd", cmd:...}`.
        // Revive is also handled as a transport-level operation so normalize
        // that one intent before dispatching; otherwise the UI's home/spot
        // buttons were silently routed through the generic command fallback.
        let wrapped_revive = parsed.get("op").and_then(|v| v.as_str()) == Some("cmd")
            && parsed.get("cmd").and_then(|v| v.as_str()) == Some("revive");
        let op = if wrapped_revive {
            "revive"
        } else {
            parsed.get("op").and_then(|v| v.as_str()).unwrap_or("")
        };

        // Admission is durable before travel, and the physical map remains
        // protected until return finishes. Ordinary combat and party protocols
        // must not bypass the match's roles, deaths or private chat channels.
        if matches!(
            op,
            "attack" | "skill" | "dosat" | "duel" | "party" | "formation" | "daihoi"
        ) {
            if let (Some(pid), Some(room)) = (&current_player_id, &current_room) {
                if room
                    .read()
                    .await
                    .players
                    .get(pid)
                    .is_some_and(social_activities::tam_ma_active)
                {
                    let _ = tx.send(
                        json!({"op":"err","code":"activity",
                        "msg":"Trong Cổ Viện, hãy dùng hành động của Tâm Ma hoặc rời ván trước."})
                        .to_string(),
                    );
                    continue;
                }
            }
        }

        match op {
            "ping" => {
                let t = parsed
                    .get("t")
                    .cloned()
                    .unwrap_or_else(|| json!(AppState::now_ms()));
                let _ = tx.send(json!({ "op": "pong", "t": t }).to_string());
            }

            "hello" => {
                if current_user_id.is_some() {
                    continue;
                }
                let token = parsed.get("token").and_then(|v| v.as_str()).unwrap_or("");
                let mut acc = match authenticated_account(&state, token) {
                    Some(acc) => acc,
                    None => {
                        let _ = tx.send(
                            json!({"op":"err","code":"auth","msg":"Token đăng nhập không hợp lệ."})
                                .to_string(),
                        );
                        continue;
                    }
                };
                match tokio::time::timeout_at(
                    hello_deadline,
                    flush_disconnected_player(&state, &acc.user_id),
                )
                .await
                {
                    Ok(true) => {}
                    Ok(false) => {
                        let _ = tx.send(json!({"op":"err","code":"persistence_unavailable","msg":"Trạng thái phiên trước đang chờ lưu. Vui lòng thử kết nối lại."}).to_string());
                        continue;
                    }
                    Err(_) => break,
                }
                if tokio::time::Instant::now() >= hello_deadline {
                    break;
                }
                let Some(current) =
                    state.claim_authenticated_session_snapshot(&acc.user_id, token, &session_id)
                else {
                    let _ = tx.send(json!({"op":"err","code":"session","msg":"Tài khoản đang kết nối ở nơi khác."}).to_string());
                    continue;
                };
                acc = current;
                authenticated_token = token.to_string();

                let pid = acc.user_id.clone();
                current_player_id = Some(pid.clone());
                current_user_id = Some(acc.user_id.clone());
                if let Some(peer_ip) = peer_ip {
                    let protocol = parsed["proto"]
                        .as_u64()
                        .and_then(|value| u32::try_from(value).ok())
                        .unwrap_or(0);
                    state.connection_metadata.insert(
                        pid.clone(),
                        crate::state::ConnectionMetadata {
                            session_id: session_id.clone(),
                            peer_ip,
                            protocol,
                        },
                    );
                }

                let app_shop = state
                    .game_data
                    .get("AppearanceShop")
                    .and_then(|a| a.get("PRICES"))
                    .cloned()
                    .unwrap_or_else(|| json!({ "global": 100 }));

                let mut features = json!({
                    "daiHoi": 3,
                    "bay": 2,
                    "cheDai": 1
                });
                if let Some(version) = formation::protocol(&state) {
                    features["formation"] = json!(version);
                }
                let welcome_pkt = json!({
                    "op": "welcome",
                    "selfId": pid,
                    "serverTime": AppState::now_ms(),
                    "hasChar": acc.has_char,
                    "snap": 2,
                    "ep": 1,
                    "appearance": if acc.has_char { appearance::public(&state, &acc) } else { Value::Null },
                    "appearanceShop": app_shop,
                    "features": features
                });
                let _ = tx.send(welcome_pkt.to_string());
                let _ = tx.send(
                    json!({
                        "op": "mo_khoa",
                        "khucBon": true,
                        "huThien": true
                    })
                    .to_string(),
                );

                if acc.has_char {
                    match spawn_player_into_world(&state, &acc, tx.clone(), 1, None).await {
                        Ok(room) => current_room = Some(room),
                        Err(AccountCommitError::RoomFull) => {
                            let _ = tx.send(room_admission::full_packet().to_string());
                            break;
                        }
                        Err(error) => {
                            tracing::error!(?error, "Cannot durably initialize character");
                            let _ = tx.send(json!({"op":"err","code":"persistence_unavailable","msg":"Chưa khởi tạo được trạng thái đã lưu. Vui lòng kết nối lại."}).to_string());
                            break;
                        }
                    }
                }
            }

            "create_char" => {
                let uid = match &current_user_id {
                    Some(u) => u.clone(),
                    None => continue,
                };
                let raw_appearance = parsed
                    .get("appearance")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let appearance = match appearance::creation(&state, &raw_appearance) {
                    Ok(appearance) => appearance,
                    Err(message) => {
                        let _ = tx.send(
                            json!({"op":"err","code":"character_invalid","msg":message})
                                .to_string(),
                        );
                        continue;
                    }
                };
                let outfit = appearance
                    .get("outfit")
                    .and_then(|v| v.as_str())
                    .unwrap_or("nam_luyen_khi_thanh_van")
                    .to_string();

                let cfg = state.config.read().await.clone();
                let updated_acc = match state.update_account_durable(&uid, |acc_entry| {
                    if acc_entry.token != authenticated_token {
                        return Err(AccountCommitError::Stale);
                    }
                    if acc_entry.has_char {
                        return Err(AccountCommitError::Conflict);
                    }
                    acc_entry.has_char = true;
                    acc_entry.appearance = appearance.clone();
                    if acc_entry.save.get("bag").is_none() {
                        acc_entry.save = AccountRecord::default_save(&cfg, &outfit);
                    } else {
                        acc_entry.save["equipment"]["ao"] = json!(outfit);
                    }
                    acc_entry.map_id = cfg.starter.map_id.clone();
                    acc_entry.khu = 1;
                    acc_entry.x = (cfg.starter.spawn_tx as f64) * 32.0 + 16.0;
                    acc_entry.y = (cfg.starter.spawn_ty as f64) * 32.0 + 16.0;
                    Ok(acc_entry.clone())
                }) {
                    Ok(account) => account,
                    Err(error) => {
                        let (code, msg) = match &error {
                            AccountCommitError::Conflict => ("character_exists", "Tài khoản đã có nhân vật."),
                            AccountCommitError::Stale => ("auth", "Phiên đăng nhập đã hết hạn. Vui lòng đăng nhập lại."),
                            AccountCommitError::DeletionBlocked(message) => ("account_busy", *message),
                            AccountCommitError::AccountOnline => ("account_online", "Hãy ngắt kết nối nhân vật trước khi xóa tài khoản."),
                            AccountCommitError::RoomFull => ("room_full", "Khu vực đã đủ người. Vui lòng chọn khu khác hoặc thử lại sau."),
                            AccountCommitError::Storage { published: true, .. } => ("persistence_pending", "Nhân vật đã được ghi nhưng chưa xác nhận lưu an toàn. Vui lòng kết nối lại để kiểm tra."),
                            AccountCommitError::Storage { published: false, .. } => ("persistence_unavailable", "Chưa lưu được nhân vật. Vui lòng thử lại sau."),
                        };
                        tracing::warn!(
                            ?error,
                            "Character creation did not receive a durable acknowledgement"
                        );
                        let _ = tx.send(json!({"op":"err","code":code,"msg":msg}).to_string());
                        continue;
                    }
                };

                match spawn_player_into_world(&state, &updated_acc, tx.clone(), 1, None).await {
                    Ok(room) => current_room = Some(room),
                    Err(AccountCommitError::RoomFull) => {
                        let _ = tx.send(room_admission::full_packet().to_string());
                        break;
                    }
                    Err(error) => {
                        tracing::error!(?error, "Character created; initialization awaits storage");
                        let _ = tx.send(json!({"op":"err","code":"persistence_pending","msg":"Nhân vật đã được tạo. Vui lòng kết nối lại để đồng bộ trạng thái."}).to_string());
                        break;
                    }
                }
            }

            "so" => {
                let mut d_map = serde_json::Map::new();
                let mut c_map = serde_json::Map::new();
                let mut b_map = serde_json::Map::new();

                if let Some(arr) = parsed.get("x").and_then(|v| v.as_array()) {
                    for pair in arr {
                        if let Some(p_arr) = pair.as_array() {
                            if p_arr.len() >= 2 {
                                let kind = p_arr[0].as_str().unwrap_or("");
                                let id = p_arr[1].as_str().unwrap_or("");
                                match kind {
                                    "d" => {
                                        if let Some(item) =
                                            state.game_data.get("ITEMS").and_then(|m| m.get(id))
                                        {
                                            d_map.insert(id.to_string(), item.clone());
                                        }
                                    }
                                    "c" => {
                                        if let Some(sk) = state
                                            .game_data
                                            .get("Skills_DEFS")
                                            .and_then(|m| m.get(id))
                                        {
                                            c_map.insert(id.to_string(), sk.clone());
                                        }
                                    }
                                    "b" => {
                                        if let Some(ps) = state
                                            .game_data
                                            .get("Skills_PASSIVES")
                                            .and_then(|m| m.get(id))
                                        {
                                            b_map.insert(id.to_string(), ps.clone());
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }

                let _ = tx.send(
                    json!({
                        "op": "so",
                        "v": "vrc18l",
                        "d": d_map,
                        "c": c_map,
                        "b": b_map
                    })
                    .to_string(),
                );
            }

            "resync" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    let mut room = room_arc.write().await;
                    let now = AppState::now_ms();
                    let pf = social_activities::world_players_for(&state, &room, pid, now);
                    let ef = combat::world_enemies_for(&state, &room, pid, now);
                    let ep = room.players.get(pid).map(|p| p.map_epoch).unwrap_or(1);
                    let _ = tx.send(combat::puppet_snapshot(&state, &room, pid, now).to_string());
                    let _ =
                        tx.send(combat::hon_swarm_snapshot(&state, &room, pid, now).to_string());
                    for frame in combat::doc_stack_snapshots(&state, &room, pid, now) {
                        let _ = tx.send(frame.to_string());
                    }
                    for frame in combat::doc_skill_snapshots(&state, &room, pid, now) {
                        let _ = tx.send(frame.to_string());
                    }
                    if let Some(player) = room.players.get(pid) {
                        let _ =
                            tx.send(combat::puppet_state_packet(&state, player, now).to_string());
                        let _ = tx.send(cultivation::hon::snapshot(&state, player).to_string());
                    }
                    let _ = tx.send(
                        json!({
                            "op": "snap2",
                            "full": true,
                            "sq": room.snap_sq,
                            "ep": ep,
                            "t": AppState::now_ms(),
                            "pf": pf,
                            "ef": ef
                        })
                        .to_string(),
                    );
                    // This out-of-band state may be newer than the tick cache.
                    // Rebase every recipient on the next tick before deltas.
                    room.snapshot_cache.force_full();
                }
            }

            "move" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    let mut room = room_arc.write().await;
                    let cut_tiles = social_activities::tam_ma_cut_tiles(&room, pid);
                    let transport_locked = social_activities::tam_ma_transport_locked(&room, pid);
                    if let Some(p) = room.players.get_mut(pid) {
                        // Ferry positions belong to the match tick. Do not let
                        // passengers walk off the boat or bank movement credit.
                        if transport_locked {
                            move_credit = 0.0;
                            move_at = AppState::now_ms();
                            send_to_player(
                                p,
                                &json!({"op":"you","fix":true,"x":p.x,"y":p.y,"ep":p.map_epoch}),
                            );
                            continue;
                        }
                        if parsed
                            .get("ep")
                            .is_some_and(|epoch| epoch.as_u64() != Some(u64::from(p.map_epoch)))
                        {
                            send_to_player(
                                p,
                                &json!({"op":"you","fix":true,"x":p.x,"y":p.y,"ep":p.map_epoch}),
                            );
                            continue;
                        }
                        let now = AppState::now_ms();
                        let authorized_fly = movement::allowed_fly(
                            &state,
                            p,
                            parsed
                                .get("fly")
                                .and_then(Value::as_i64)
                                .unwrap_or(i64::from(p.fly)),
                        );
                        // Haste/passive allowance uses this move's authorized
                        // mode, including takeoff/landing, without publishing
                        // any state before the complete intent is accepted.
                        let previous_fly = std::mem::replace(&mut p.fly, authorized_fly);
                        let multiplier = if p.map_id == "tam_ma" {
                            combat::movement_slow_multiplier(p, now)
                        } else {
                            combat::movement_multiplier_with_passives(&state, p, now)
                        };
                        p.fly = previous_fly;
                        let (speed_per_ms, burst) =
                            match social_competitions::convoy_speed(&state, p) {
                                Some(rank_speed) => {
                                    let walking = state.game_data["CONFIG"]["PLAYER"]["SPEED"]
                                        .as_f64()
                                        .unwrap_or(68.0)
                                        * state.game_data["CONFIG"]["PLAYER"]["WALK_MULT"]
                                            .as_f64()
                                            .unwrap_or(1.485);
                                    let speed =
                                        rank_speed * combat::movement_slow_multiplier(p, now);
                                    (
                                        walking * speed / 1000.0,
                                        if speed > 0.0 {
                                            (walking * speed * 0.35).max(4.0)
                                        } else {
                                            0.0
                                        },
                                    )
                                }
                                None => {
                                    let speed =
                                        movement::speed_per_second(&state, p, authorized_fly)
                                            * multiplier;
                                    (
                                        speed / 1000.0,
                                        if speed > 0.0 {
                                            (speed * 0.35).max(4.0)
                                        } else {
                                            0.0
                                        },
                                    )
                                }
                            };
                        move_credit = (move_credit
                            + (now - move_at).clamp(0, 1000) as f64 * speed_per_ms)
                            .min(burst);
                        move_at = now;
                        let coordinates_valid = ["x", "y"].iter().all(|key| {
                            parsed
                                .get(*key)
                                .is_none_or(|value| value.as_f64().is_some_and(f64::is_finite))
                        });
                        let x = parsed.get("x").and_then(Value::as_f64).unwrap_or(p.x);
                        let y = parsed.get("y").and_then(Value::as_f64).unwrap_or(p.y);
                        let distance = movement_geometry.checked_distance_with_blocked(
                            &state,
                            p,
                            x,
                            y,
                            authorized_fly,
                            move_credit,
                            &cut_tiles,
                        );
                        if p.downed
                            || !coordinates_valid
                            || !movement::control_heading_allowed(p, x, y, now)
                            || !social_activities::movement_allowed(
                                &state, &p.save, &p.map_id, x, y, now,
                            )
                            || distance.is_none()
                        {
                            send_to_player(
                                p,
                                &json!({"op":"you","fix":true,"x":p.x,"y":p.y,"ep":p.map_epoch}),
                            );
                            continue;
                        }
                        let distance = distance.expect("accepted geometry has a distance");
                        move_credit -= distance;
                        p.x = x;
                        p.y = y;
                        if let Some(dir) = parsed.get("dir").and_then(|v| v.as_i64()) {
                            if (0..=3).contains(&dir) {
                                p.dir = dir as i32;
                            }
                        }
                        apply_move_animation(p, &parsed, distance > 0.0);
                        p.fly = authorized_fly;
                    }
                }
            }

            "attack" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    combat::handle_attack(&state, room_arc, pid, &parsed).await;
                }
            }

            "skill" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    combat::handle_skill(&state, room_arc, pid, &parsed).await;
                }
            }

            "enter" => {
                let dest_map = parsed
                    .get("mapId")
                    .or_else(|| parsed.get("to"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("tan_vien")
                    .to_string();
                let mut dest_khu = parsed
                    .get("khu")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(1)
                    .clamp(1, u32::MAX as u64) as u32;

                if let (Some(pid), Some(uid), Some(old_room_arc)) =
                    (&current_player_id, &current_user_id, &current_room)
                {
                    let player = old_room_arc.read().await.players.get(pid).cloned();
                    if player
                        .as_ref()
                        .is_some_and(social_activities::native_huyet_xich)
                    {
                        let _market = state.market_lock.lock().await;
                        let mut room = old_room_arc.write().await;
                        let result = social_activities::huyet_xich_portal(
                            &state,
                            &mut room,
                            pid,
                            &dest_map,
                            AppState::now_ms(),
                        );
                        if result["ok"] != true {
                            if let Some(p) = room.players.get(pid) {
                                send_to_player(p, &json!({"op":"err","msg":result["why"]}));
                            }
                        }
                        continue;
                    }
                    if parsed.get("khu").and_then(Value::as_u64).unwrap_or(0) == 0
                        && social_competitions::territory_khu_count(&dest_map) == 40
                    {
                        if let Some(p) = &player {
                            dest_khu = social_competitions::territory_suggested_khu(
                                &state,
                                p,
                                AppState::now_ms(),
                            )
                            .await
                            .unwrap_or(1);
                        }
                    }
                    if !(1..=social_competitions::territory_khu_count(&dest_map))
                        .contains(&dest_khu)
                        || state.find_map_def(&dest_map).is_none()
                    {
                        let _ = tx.send(
                            json!({"op":"err","msg":"Bản đồ hoặc khu không hợp lệ."}).to_string(),
                        );
                        continue;
                    }
                    if let Some(p) = player {
                        if let Some(why) = social_competitions::territory_entry_error(
                            &state,
                            &p,
                            &dest_map,
                            dest_khu,
                            AppState::now_ms(),
                        )
                        .await
                        {
                            send_to_player(&p, &json!({"op":"err","msg":why}));
                            continue;
                        }
                    }
                    {
                        let room = old_room_arc.read().await;
                        let Some(p) = room.players.get(pid) else {
                            continue;
                        };
                        if tournament::active(p)
                            || social_competitions::ladder_active(p)
                            || social_activities::activity_active(p)
                        {
                            send_to_player(
                                p,
                                &json!({"op":"err","msg":"Đang trong trận Đại Hội."}),
                            );
                            continue;
                        }
                        if let Some(error) = social_competitions::convoy_travel_error(
                            &state, &room, p, &dest_map, dest_khu,
                        ) {
                            send_to_player(p, &json!({"op":"err","msg":error["why"]}));
                            continue;
                        }
                        if let Some(why) = social_activities::map_entry_error(
                            &state,
                            &p.save,
                            &dest_map,
                            AppState::now_ms(),
                        ) {
                            send_to_player(p, &json!({"op":"err","msg":why}));
                            continue;
                        }
                        if let Some(why) = social_activities::activity_entry_error(
                            &p.save,
                            &dest_map,
                            dest_khu,
                            AppState::now_ms(),
                        ) {
                            send_to_player(p, &json!({"op":"err","msg":why}));
                            continue;
                        }
                        if p.downed || !portal_allowed(&state, &p.map_id, &dest_map, p.x, p.y) {
                            send_to_player(
                                p,
                                &json!({"op":"err","msg":"Phải đứng gần cổng nối với bản đồ đích."}),
                            );
                            continue;
                        }
                    }
                    let old_map = old_room_arc.read().await.map_id.clone();

                    // Determine target spawn coordinates from portal or destination map spawn
                    let (mut spawn_tx, mut spawn_ty) = (10.0, 10.0);
                    let mut found_portal_spawn = false;
                    if let Some(old_mdef) = state.find_map_def(&old_map) {
                        if let Some(portals) = old_mdef.get("portals").and_then(|v| v.as_array()) {
                            for pt in portals {
                                if pt.get("toMap").and_then(|v| v.as_str()) == Some(&dest_map) {
                                    if let Some(ts) = pt.get("targetSpawn") {
                                        spawn_tx =
                                            ts.get("tx").and_then(|v| v.as_f64()).unwrap_or(10.0);
                                        spawn_ty =
                                            ts.get("ty").and_then(|v| v.as_f64()).unwrap_or(10.0);
                                        found_portal_spawn = true;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    if !found_portal_spawn {
                        if let Some(dest_mdef) = state.find_map_def(&dest_map) {
                            if let Some(sp) = dest_mdef.get("spawn") {
                                spawn_tx = sp.get("tx").and_then(|v| v.as_f64()).unwrap_or(10.0);
                                spawn_ty = sp.get("ty").and_then(|v| v.as_f64()).unwrap_or(10.0);
                            }
                        }
                    }
                    match transfer_after_command(
                        &state,
                        old_room_arc,
                        pid,
                        uid,
                        &json!({"map":dest_map,"khu":dest_khu,"tx":spawn_tx,"ty":spawn_ty}),
                        tx.clone(),
                    )
                    .await
                    {
                        Ok(Some(next)) => {
                            current_room = Some(next.room);
                            move_credit = 0.0;
                            move_at = AppState::now_ms();
                            if next.persistence_pending {
                                let _ = tx.send(json!({"op":"err","code":"persistence_pending","msg":"Di chuyển đã ghi nhận; hãy kết nối lại để đồng bộ."}).to_string());
                            }
                        }
                        Err(AccountCommitError::RoomFull) => {
                            let _ = tx.send(room_admission::full_packet().to_string());
                        }
                        _ => {
                            let _ = tx.send(json!({"op":"err","code":"persistence_unavailable","msg":"Chưa lưu được di chuyển. Vui lòng thử lại."}).to_string());
                        }
                    }
                }
            }

            // Trọng thương: client gửi {op:"revive", mode:"home"|"spot"} (DownedUI: "Về làng" / "Hồi sinh tại chỗ").
            "revive" => {
                let rid = parsed.get("rid").cloned().unwrap_or(json!(0));
                let acknowledge = |mut response: Value| {
                    if wrapped_revive {
                        response["op"] = json!("ack");
                        response["rid"] = rid.clone();
                        let _ = tx.send(response.to_string());
                    }
                };
                let mode = match parsed.get("mode") {
                    None => "home",
                    Some(Value::String(mode)) if mode == "home" || mode == "spot" => mode.as_str(),
                    _ => {
                        acknowledge(
                            json!({"ok":false,"code":"revive_mode","why":"Cách hồi sinh không hợp lệ."}),
                        );
                        if !wrapped_revive {
                            let _ = tx.send(json!({"op":"err","code":"revive_mode","msg":"Cách hồi sinh không hợp lệ."}).to_string());
                        }
                        continue;
                    }
                };
                let (Some(pid), Some(uid), Some(room_arc)) = (
                    current_player_id.clone(),
                    current_user_id.clone(),
                    current_room.clone(),
                ) else {
                    acknowledge(
                        json!({"ok":false,"code":"no_character","why":"Nhân vật chưa vào thế giới."}),
                    );
                    continue;
                };
                let persistence_failure = |published: bool| {
                    let code = if published {
                        "persistence_pending"
                    } else {
                        "persistence_unavailable"
                    };
                    let why = if published {
                        "Hồi sinh đã ghi nhận; hãy kết nối lại để đồng bộ."
                    } else {
                        "Chưa lưu được hồi sinh. Vui lòng thử lại."
                    };
                    acknowledge(json!({"ok":false,"code":code,"why":why}));
                    if !wrapped_revive {
                        let _ = tx.send(json!({"op":"err","code":code,"msg":why}).to_string());
                    }
                };
                let (is_downed, cur_map) = {
                    let room = room_arc.read().await;
                    match room.players.get(&pid) {
                        Some(p) => {
                            if tournament::active(p) || social_competitions::ladder_active(p) {
                                acknowledge(
                                    json!({"ok":false,"code":"tournament","why":"Chờ kết quả trận Đại Hội."}),
                                );
                                continue;
                            }
                            (p.downed, p.map_id.clone())
                        }
                        None => {
                            acknowledge(
                                json!({"ok":false,"code":"no_character","why":"Nhân vật không còn trong khu vực."}),
                            );
                            continue;
                        }
                    }
                };
                if !is_downed {
                    acknowledge(
                        json!({"ok":false,"code":"not_downed","why":"Nhân vật chưa bị trọng thương."}),
                    );
                    continue;
                }

                if mode == "spot" {
                    let mut room = room_arc.write().await;
                    if let Some(p) = room.players.get_mut(&pid) {
                        if !p.downed {
                            acknowledge(
                                json!({"ok":false,"code":"not_downed","why":"Nhân vật chưa bị trọng thương."}),
                            );
                            continue;
                        }
                        if p.revives_used >= combat::DOWNED_MAX_REVIVES {
                            acknowledge(
                                json!({"ok":false,"code":"het_luot","why":"Hết lượt hồi sinh tại chỗ."}),
                            );
                            if !wrapped_revive {
                                send_to_player(
                                    p,
                                    &json!({ "op": "err", "code": "het_luot", "msg": "Hết lượt hồi sinh tại chỗ." }),
                                );
                            }
                            continue;
                        }
                        match state.transact_player_state(p, |p| {
                            p.revives_used += 1;
                            combat::apply_revive(p, combat::DOWNED_ONSPOT_HP);
                            (json!({"ok":true,"mode":mode}), true)
                        }) {
                            Ok(result) => {
                                combat::send_revived(p);
                                acknowledge(result);
                            }
                            Err(error) => {
                                if error.published {
                                    combat::send_revived(p);
                                }
                                persistence_failure(error.published);
                            }
                        }
                    } else {
                        acknowledge(
                            json!({"ok":false,"code":"no_character","why":"Nhân vật không còn trong khu vực."}),
                        );
                    }
                    continue;
                }

                // Về làng (tan_vien). Đang ở làng thì chỉ dịch về điểm sinh.
                let home_map = combat::DOWNED_HOME_MAP;
                let (spawn_x, spawn_y) = state
                    .find_map_def(home_map)
                    .and_then(|m| m.get("spawn").cloned())
                    .map(|sp| {
                        (
                            sp.get("tx").and_then(|v| v.as_f64()).unwrap_or(8.0) * 32.0 + 16.0,
                            sp.get("ty").and_then(|v| v.as_f64()).unwrap_or(26.0) * 32.0 + 16.0,
                        )
                    })
                    .unwrap_or((8.0 * 32.0 + 16.0, 26.0 * 32.0 + 16.0));

                if cur_map.eq_ignore_ascii_case(home_map) {
                    let mut room = room_arc.write().await;
                    if let Some(p) = room.players.get_mut(&pid) {
                        if !p.downed {
                            acknowledge(
                                json!({"ok":false,"code":"not_downed","why":"Nhân vật chưa bị trọng thương."}),
                            );
                            continue;
                        }
                        match state.transact_player_state(p, |p| {
                            p.x = spawn_x;
                            p.y = spawn_y;
                            combat::apply_revive(p, combat::DOWNED_HOME_HP);
                            (json!({"ok":true,"mode":mode}), true)
                        }) {
                            Ok(result) => {
                                combat::send_revived(p);
                                acknowledge(result);
                            }
                            Err(error) => {
                                if error.published {
                                    combat::send_revived(p);
                                }
                                persistence_failure(error.published);
                            }
                        }
                    } else {
                        acknowledge(
                            json!({"ok":false,"code":"no_character","why":"Nhân vật không còn trong khu vực."}),
                        );
                    }
                    continue;
                }

                match transfer_player(
                    &state, &room_arc, &pid, &uid,
                    &json!({"map":home_map,"khu":1,"tx":(spawn_x-16.0)/32.0,"ty":(spawn_y-16.0)/32.0}),
                    tx.clone(), Some(combat::DOWNED_HOME_HP),
                ).await {
                    Ok(Some(next)) => {
                        if let Some(p) = next.room.read().await.players.get(&pid) {
                            combat::send_revived(p);
                        }
                        let pending = next.persistence_pending;
                        current_room = Some(next.room);
                        move_credit = 0.0;
                        move_at = AppState::now_ms();
                        if pending { persistence_failure(true); }
                        else { acknowledge(json!({"ok":true,"mode":mode})); }
                    }
                    Err(AccountCommitError::RoomFull) => {
                        acknowledge(json!({"ok":false,"code":"room_full","why":room_admission::FULL_MESSAGE}));
                        if !wrapped_revive {
                            let _ = tx.send(room_admission::full_packet().to_string());
                        }
                    }
                    Err(error) => persistence_failure(error.published()),
                    Ok(None) => persistence_failure(false),
                }
            }

            "khu" => {
                let act = parsed.get("act").and_then(|v| v.as_str()).unwrap_or("xem");
                if let (Some(pid), Some(uid), Some(old_room_arc)) =
                    (&current_player_id, &current_user_id, &current_room)
                {
                    let (map_id, cur_khu) = {
                        let r = old_room_arc.read().await;
                        (r.map_id.clone(), r.khu)
                    };
                    if act == "chon" || act == "join" {
                        let target_khu = parsed
                            .get("khu")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(cur_khu as u64)
                            .min(u32::MAX as u64) as u32;
                        if !(1..=social_competitions::territory_khu_count(&map_id))
                            .contains(&target_khu)
                            || target_khu == cur_khu
                        {
                            continue;
                        }
                        let player = old_room_arc.read().await.players.get(pid).cloned();
                        if let Some(p) = player {
                            if let Some(why) = social_competitions::territory_entry_error(
                                &state,
                                &p,
                                &map_id,
                                target_khu,
                                AppState::now_ms(),
                            )
                            .await
                            {
                                send_to_player(&p, &json!({"op":"err","msg":why}));
                                continue;
                            }
                        }
                        let warp = {
                            let old_r = old_room_arc.read().await;
                            if old_r.players.get(pid).map(|p| p.downed).unwrap_or(true) {
                                continue;
                            }
                            if old_r.players.get(pid).is_some_and(|p| {
                                tournament::active(p)
                                    || social_competitions::ladder_active(p)
                                    || social_activities::activity_active(p)
                            }) {
                                continue;
                            }
                            if let Some(p) = old_r.players.get(pid) {
                                if let Some(error) = social_competitions::convoy_travel_error(
                                    &state, &old_r, p, &map_id, target_khu,
                                ) {
                                    send_to_player(p, &json!({"op":"err","msg":error["why"]}));
                                    continue;
                                }
                            }
                            let p = &old_r.players[pid];
                            json!({"map":map_id,"khu":target_khu,"tx":(p.x/32.0).floor(),"ty":(p.y/32.0).floor(),"_preservePosition":true})
                        };
                        match transfer_after_command(
                            &state,
                            old_room_arc,
                            pid,
                            uid,
                            &warp,
                            tx.clone(),
                        )
                        .await
                        {
                            Ok(Some(next)) => {
                                current_room = Some(next.room);
                                move_credit = 0.0;
                                move_at = AppState::now_ms();
                                if next.persistence_pending {
                                    let _ = tx.send(json!({"op":"err","code":"persistence_pending","msg":"Đổi khu đã ghi nhận; hãy kết nối lại để đồng bộ."}).to_string());
                                }
                            }
                            Err(AccountCommitError::RoomFull) => {
                                let _ = tx.send(room_admission::full_packet().to_string());
                            }
                            _ => {
                                let _ = tx.send(json!({"op":"err","code":"persistence_unavailable","msg":"Chưa lưu được đổi khu. Vui lòng thử lại."}).to_string());
                            }
                        }
                    } else {
                        let mut ds = Vec::new();
                        let max_players = state.config.read().await.server.max_players_per_khu;
                        let khu_count = social_competitions::territory_khu_count(&map_id);
                        for k in 1..=khu_count {
                            let key = format!("{}:{}", map_id, k);
                            let n = if let Some(r_arc) = state.rooms.get(&key) {
                                r_arc.read().await.players.len()
                            } else {
                                0
                            };
                            ds.push(json!({ "khu": k, "n": n, "max": max_players }));
                        }
                        let _ = tx.send(
                            json!({
                                "op": "khu",
                                "mapId": map_id,
                                "khu": cur_khu,
                                "soKhu": khu_count,
                                "ds": ds
                            })
                            .to_string(),
                        );
                    }
                }
            }

            "chat" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    let text_msg = parsed
                        .get("text")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if text_msg.is_empty() {
                        continue;
                    }
                    if text_msg.chars().count() > 300 {
                        continue;
                    }
                    let in_tam_ma = room_arc
                        .read()
                        .await
                        .players
                        .get(pid)
                        .is_some_and(social_activities::tam_ma_active);
                    if in_tam_ma && social_activities::tam_ma_chat(&state, pid, &text_msg).await {
                        continue;
                    }
                    let ch = parsed
                        .get("channel")
                        .or_else(|| parsed.get("ch"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("map");
                    if ch == "party" {
                        if !multiplayer::party_chat(&state, pid, &text_msg).await {
                            let _ = tx.send(
                                json!({"op":"party","act":"deny","why":"Ngươi chưa có tổ đội."})
                                    .to_string(),
                            );
                        }
                        continue;
                    }
                    let room = room_arc.read().await;
                    let pname = room
                        .players
                        .get(pid)
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| "Đạo hữu".to_string());

                    if ch == "world" {
                        // Release our room read lock before acquiring other room locks.
                        drop(room);
                        let pkt = json!({
                            "op": "world_chat",
                            "id": pid,
                            "name": pname,
                            "text": text_msg
                        });
                        let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
                        for r_entry in rooms {
                            let r = r_entry.read().await;
                            broadcast_room(&r, &pkt);
                        }
                    } else {
                        broadcast_room(
                            &room,
                            &json!({
                                "op": "chat",
                                "id": pid,
                                "name": pname,
                                "text": text_msg
                            }),
                        );
                    }
                }
            }

            "whisper" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    handle_whisper(&state, room_arc, pid, &parsed, &tx).await;
                }
            }

            "dosat" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    let mut room = room_arc.write().await;
                    multiplayer::handle_dosat(&state, &mut room, pid);
                }
            }

            "duel" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    let act = parsed.get("act").and_then(|v| v.as_str()).unwrap_or("");
                    let target_id = parsed
                        .get("id")
                        .or_else(|| parsed.get("targetId"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let mut room = room_arc.write().await;
                    if room.players.get(pid).is_some_and(|p| {
                        tournament::active(p) || social_competitions::ladder_active(p)
                    }) || room.players.get(&target_id).is_some_and(|p| {
                        tournament::active(p) || social_competitions::ladder_active(p)
                    }) {
                        let _ = tx.send(
                            json!({"op":"duel","act":"deny","why":"Đang trong trận Đại Hội."})
                                .to_string(),
                        );
                        continue;
                    }
                    let my_name = room
                        .players
                        .get(pid)
                        .map(|p| p.name.clone())
                        .unwrap_or_default();

                    if matches!(act, "yield" | "decline") {
                        multiplayer::handle_duel(&mut room, pid, &parsed);
                        continue;
                    }
                    match act {
                        "challenge" | "invite" => {
                            if target_id == *pid || !room.players.contains_key(&target_id) {
                                continue;
                            }
                            let ready = room
                                .players
                                .get(pid)
                                .zip(room.players.get(&target_id))
                                .is_some_and(|(a, b)| {
                                    !a.downed
                                        && !b.downed
                                        && a.duel_target_id.is_none()
                                        && b.duel_target_id.is_none()
                                        && (a.x - b.x).hypot(a.y - b.y) <= 160.0
                                });
                            if !ready {
                                let _ = tx.send(json!({"op":"duel","act":"deny","why":"Cần đứng gần và cả hai chưa có trận tỉ thí."}).to_string());
                                continue;
                            }
                            room.duel_invites
                                .retain(|_, expiry| *expiry > AppState::now_ms());
                            room.duel_invites.insert(
                                (pid.clone(), target_id.clone()),
                                AppState::now_ms() + 20_000,
                            );
                            if let Some(tp) = room.players.get(&target_id) {
                                let t_name = tp.name.clone();
                                send_to_player(
                                    tp,
                                    &json!({
                                        "op": "duel",
                                        "act": "invite",
                                        "id": pid,
                                        "name": my_name,
                                        "expiresAt": AppState::now_ms() + 20_000
                                    }),
                                );
                                if let Some(mp) = room.players.get(pid) {
                                    send_to_player(
                                        mp,
                                        &json!({
                                            "op": "duel",
                                            "act": "sent",
                                            "id": target_id,
                                            "name": t_name
                                        }),
                                    );
                                }
                            }
                        }
                        "accept" => {
                            if target_id == *pid
                                || !room
                                    .players
                                    .get(pid)
                                    .zip(room.players.get(&target_id))
                                    .is_some_and(|(a, b)| {
                                        !a.downed
                                            && !b.downed
                                            && a.duel_target_id.is_none()
                                            && b.duel_target_id.is_none()
                                            && (a.x - b.x).hypot(a.y - b.y) <= 160.0
                                    })
                                || room
                                    .duel_invites
                                    .remove(&(target_id.clone(), pid.clone()))
                                    .filter(|expiry| *expiry > AppState::now_ms())
                                    .is_none()
                            {
                                continue;
                            }
                            let ends_at = AppState::now_ms() + 90_000;
                            if let Some(tp) = room.players.get_mut(&target_id) {
                                tp.duel_target_id = Some(pid.clone());
                                tp.skill_ready_at.insert("_duel".into(), ends_at);
                                tp.skill_ready_at.insert("_duel_damage".into(), 0);
                                send_to_player(
                                    tp,
                                    &json!({
                                        "op": "duel",
                                        "act": "start",
                                        "id": pid,
                                        "name": my_name,
                                        "endsAt": ends_at
                                    }),
                                );
                            }
                            let t_name = room
                                .players
                                .get(&target_id)
                                .map(|p| p.name.clone())
                                .unwrap_or_default();
                            if let Some(mp) = room.players.get_mut(pid) {
                                mp.duel_target_id = Some(target_id.clone());
                                mp.skill_ready_at.insert("_duel".into(), ends_at);
                                mp.skill_ready_at.insert("_duel_damage".into(), 0);
                                send_to_player(
                                    mp,
                                    &json!({
                                        "op": "duel",
                                        "act": "start",
                                        "id": target_id,
                                        "name": t_name,
                                        "endsAt": ends_at
                                    }),
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }

            "party" => {
                if let Some(pid) = &current_player_id {
                    multiplayer::handle_party(&state, pid, &parsed).await;
                }
            }

            "formation" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    if room_arc.read().await.players.get(pid).is_some_and(|p| {
                        social_competitions::ladder_active(p) || tournament::is_spectator(p)
                    }) {
                        let _ = tx.send(
                            json!({"op":"err","msg":"Không thể lập trận pháp lúc này."})
                                .to_string(),
                        );
                        continue;
                    }
                    formation::handle(&state, room_arc, pid, &parsed).await;
                }
            }

            "daihoi" => {
                if let (Some(pid), Some(room_arc)) = (&current_player_id, &current_room) {
                    let response =
                        tournament::handle(&state, room_arc, pid, &parsed, AppState::now_ms())
                            .await;
                    let _ = tx.send(response.to_string());
                }
            }

            "kn" => {
                let _ = tx.send(json!({ "op": "kn", "act":"xong", "ok": false, "why":"Không có khảo nghiệm đang chờ." }).to_string());
            }

            "cmd" | "act" => {
                if let (Some(pid), Some(uid), Some(room_arc)) =
                    (&current_player_id, &current_user_id, &current_room)
                {
                    // Check if it's a visual animation broadcast { op: "act", k: "ascend" }
                    if parsed.get("cmd").is_none() {
                        if let Some(k) = parsed.get("k").and_then(|v| v.as_str()) {
                            let room = room_arc.read().await;
                            broadcast_room(
                                &room,
                                &json!({
                                    "op": "act",
                                    "id": pid,
                                    "k": k
                                }),
                            );
                        }
                        continue;
                    }

                    let cmd = parsed.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
                    let rid = parsed.get("rid").cloned().unwrap_or(json!(0));
                    // Dispatch to cultivation, inventory, or social_activities
                    let mut reply: Option<Value> = {
                        let mut room = room_arc.write().await;
                        if let Some(p) = room.players.get_mut(pid) {
                            cultivation::handle_cultivation_cmd(&state, p, cmd, &parsed)
                        } else {
                            None
                        }
                    };

                    if reply.is_none() {
                        reply =
                            inventory::handle_inventory_cmd(&state, room_arc, pid, cmd, &parsed)
                                .await;
                    }
                    if reply.is_none() {
                        reply =
                            social_competitions::handle(&state, room_arc, pid, cmd, &parsed).await;
                    }
                    if reply.is_none() {
                        if cmd == "daihoi.doi" {
                            let mut room = room_arc.write().await;
                            reply = room
                                .players
                                .get_mut(pid)
                                .map(|p| tournament::exchange(&state, p, &parsed));
                        }
                    }
                    if reply.is_none() {
                        // Admission metadata comes only from this authenticated
                        // socket; similarly named client/save fields have no effect.
                        {
                            let mut room = room_arc.write().await;
                            let connections = room
                                .social_runtime
                                .entry("__vetnut_connections".to_string())
                                .or_insert_with(|| json!({}));
                            if let Some((ip, protocol)) = state.vetnut_connection(pid) {
                                connections[pid] = json!({"ip":ip,"protocol":protocol});
                            } else if let Some(connections) = connections.as_object_mut() {
                                connections.remove(pid);
                            }
                        }
                        reply = social_activities::handle_social_cmd(
                            &state, room_arc, pid, cmd, &parsed,
                        )
                        .await;
                    }

                    // Only server-authored command results can request a map
                    // transfer. Never read this instruction from client input.
                    let warp = reply
                        .as_mut()
                        .and_then(Value::as_object_mut)
                        .and_then(|response| response.remove("_serverWarp"));
                    let mut next_room = None;
                    if let Some(warp) = warp {
                        match transfer_after_command(&state, room_arc, pid, uid, &warp, tx.clone())
                            .await
                        {
                            Ok(Some(transfer)) => {
                                if cmd == "truyentong.di" {
                                    if let Some(account) = state.accounts.get(uid) {
                                        if let Some(response) =
                                            reply.as_mut().and_then(Value::as_object_mut)
                                        {
                                            response.insert(
                                                "stones".into(),
                                                account.save["stones"].clone(),
                                            );
                                        }
                                    }
                                }
                                if !transfer.persistence_pending {
                                    acknowledge_activity_travel(&state, &transfer.room, pid, &warp)
                                        .await;
                                }
                                next_room = Some(transfer.room);
                                move_credit = 0.0;
                                move_at = AppState::now_ms();
                                if transfer.persistence_pending {
                                    reply = Some(
                                        json!({"ok":false,"code":"persistence_pending","why":"Di chuyển đã được ghi nhưng chưa xác nhận lưu an toàn. Vui lòng kết nối lại để kiểm tra."}),
                                    );
                                }
                            }
                            Err(AccountCommitError::RoomFull) => {
                                publish_failed_command_transfer(room_arc, pid, cmd).await;
                                reply = Some(
                                    json!({"ok":false,"code":"room_full","why":room_admission::FULL_MESSAGE}),
                                );
                            }
                            failure => {
                                tracing::warn!(
                                    failed = failure.is_err(),
                                    "Command transfer was not committed"
                                );
                                publish_failed_command_transfer(room_arc, pid, cmd).await;
                                reply = Some(
                                    json!({"ok":false,"code":"persistence_unavailable","why":"Chưa lưu được di chuyển. Nhân vật vẫn ở khu vực cũ; vui lòng thử lại."}),
                                );
                            }
                        }
                    }

                    if let Some(next_room) = next_room {
                        current_room = Some(next_room);
                    }

                    let mut ack_obj = reply.unwrap_or_else(
                        || json!({ "ok": false, "why": "Máy chủ chưa hỗ trợ lệnh này." }),
                    );
                    if let Some(map_obj) = ack_obj.as_object_mut() {
                        map_obj.insert("op".to_string(), json!("ack"));
                        map_obj.insert("rid".to_string(), rid);
                        if !map_obj.contains_key("ok") {
                            map_obj.insert("ok".to_string(), json!(true));
                        }
                    }
                    let _ = tx.send(ack_obj.to_string());
                }
            }

            _ => {}
        }
    }

    // Admission refusals have no world-owned sender; let their final error
    // drain before closing the writer, with a bounded wait for slow sockets.
    let drain_admission_error = current_room.is_none();
    // Cleanup on disconnect
    if let (Some(pid), Some(room_arc)) = (current_player_id, current_room) {
        multiplayer::disconnect(&state, &pid).await;
        state.online_users.remove(&pid);
        let mut room = room_arc.write().await;
        multiplayer::finish_duel(&mut room, &pid, "left");
        formation::remove_owner_formations(&state, &mut room, &pid, "left", AppState::now_ms());
        if let Some(mut p) = formation::detach_disconnected_owner(&mut room, &pid) {
            match state.transact_player_state(&mut p, |_| (json!({"ok":true}), true)) {
                Ok(_) => {
                    if !room
                        .formations
                        .values()
                        .any(|formation| formation["ownerId"] == pid)
                    {
                        room.formation_disconnects.remove(&pid);
                    }
                }
                Err(error) => {
                    tracing::error!(%error, player=%pid,"Disconnect save retained for retry");
                }
            }
        }
        broadcast_room(&room, &json!({ "op": "leave", "id": pid }));
    }

    drop(tx);
    let drained = drain_admission_error
        && tokio::time::timeout(std::time::Duration::from_secs(1), &mut writer_task)
            .await
            .is_ok();
    if !drained {
        writer_task.abort();
        let _ = writer_task.await;
    }
    if let Some(uid) = current_user_id {
        state.admin_warps.remove(&uid);
        state
            .connection_metadata
            .remove_if(&uid, |_, metadata| metadata.session_id == session_id);
        state
            .active_sessions
            .remove_if(&uid, |_, owner| owner == &session_id);
    }
}

async fn handle_whisper(
    state: &AppState,
    source_room: &RwLock<MapRoom>,
    player_id: &str,
    payload: &Value,
    sender: &mpsc::UnboundedSender<String>,
) {
    let to_name = payload["to"].as_str().unwrap_or("").trim();
    let text = payload["text"].as_str().unwrap_or("").trim();
    let failure = |code: &str| {
        let _ = sender.send(json!({"op":"whisper","err":code,"toName":to_name}).to_string());
    };
    if source_room.read().await.map_id == "tam_ma" {
        failure("busy");
        return;
    }
    if text.is_empty() {
        failure("empty");
        return;
    }
    if to_name.is_empty()
        || to_name.chars().count() > 64
        || text.chars().count() > 300
        || to_name.chars().any(char::is_control)
        || text.chars().any(char::is_control)
    {
        failure("invalid");
        return;
    }
    // Release the sender's room before looking in other rooms so delivery
    // never overlaps room guards with concurrent map transfers.
    let Some(from_name) = source_room
        .read()
        .await
        .players
        .get(player_id)
        .map(|p| p.name.clone())
    else {
        return;
    };
    let wanted = to_name.to_lowercase();
    let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    let mut recipient = None;
    for room in rooms {
        let room = room.read().await;
        for player in room.players.values() {
            if player.name.to_lowercase() != wanted
                || !state.active_sessions.contains_key(&player.user_id)
                || !state
                    .online_users
                    .get(&player.id)
                    .is_some_and(|location| location.0 == room.map_id && location.1 == room.khu)
                || crate::admin::is_banned(state, &player.user_id)
            {
                continue;
            }
            if room.map_id == "tam_ma" {
                failure("busy");
                return;
            }
            // Legacy saves can contain duplicate character names. Never send
            // private content to an arbitrary account in that case.
            if recipient.is_some() {
                failure("ambiguous");
                return;
            }
            recipient = Some((player.id.clone(), player.name.clone(), player.tx.clone()));
        }
    }
    let Some((recipient_id, recipient_name, recipient_tx)) = recipient else {
        failure("offline");
        return;
    };
    if recipient_id == player_id {
        failure("self");
        return;
    }
    let mut packet = json!({"op":"whisper","from":player_id,"fromId":player_id,
        "fromName":from_name,"to":recipient_name,"toName":recipient_name,"toId":recipient_id,
        "text":text,"mine":false,"self":false});
    if recipient_tx.send(packet.to_string()).is_err() {
        failure("offline");
        return;
    }
    packet["mine"] = json!(true);
    packet["self"] = json!(true);
    let _ = sender.send(packet.to_string());
}

pub(crate) struct CompletedTransfer {
    room: Arc<RwLock<MapRoom>>,
    persistence_pending: bool,
}

async fn publish_failed_command_transfer(
    room: &Arc<RwLock<MapRoom>>,
    player_id: &str,
    command: &str,
) {
    if matches!(command, "truyentong.di" | "hacthi.giaoSo") {
        if let Some(player) = room.write().await.players.get_mut(player_id) {
            // Paid transport only stages private metadata; Hac Thi has
            // already committed its reward. Keep all intervening tick work.
            combat::push_player_state(player, command, None);
        }
    }
}

async fn acknowledge_activity_travel(
    state: &AppState,
    room: &Arc<RwLock<MapRoom>>,
    player_id: &str,
    warp: &Value,
) {
    let mut room = room.write().await;
    if let Some(player) = room.players.get_mut(player_id) {
        if social_activities::pending_activity_warp(player).as_ref() == Some(warp) {
            if let Err(error) = state.transact_player_state(player, |player| {
                social_activities::ack_activity_warp(player);
                (json!({"ok":true}), true)
            }) {
                tracing::warn!(%error,"Activity destination saved; travel acknowledgement will retry");
            }
        }
    }
}

pub(crate) async fn transfer_after_command(
    state: &Arc<AppState>,
    room_arc: &Arc<RwLock<MapRoom>>,
    player_id: &str,
    user_id: &str,
    warp: &Value,
    tx: mpsc::UnboundedSender<String>,
) -> Result<Option<CompletedTransfer>, AccountCommitError> {
    transfer_player(state, room_arc, player_id, user_id, warp, tx, None).await
}

async fn transfer_player(
    state: &Arc<AppState>,
    room_arc: &Arc<RwLock<MapRoom>>,
    player_id: &str,
    user_id: &str,
    warp: &Value,
    tx: mpsc::UnboundedSender<String>,
    revive: Option<f64>,
) -> Result<Option<CompletedTransfer>, AccountCommitError> {
    let destination = (|| {
        let map_id = warp["map"].as_str().or_else(|| warp["mapId"].as_str())?;
        let def = state.find_map_def(map_id)?;
        let (tile_x, tile_y) = (warp["tx"].as_f64()?, warp["ty"].as_f64()?);
        if !tile_x.is_finite()
            || !tile_y.is_finite()
            || tile_x < 0.0
            || tile_y < 0.0
            || tile_x >= def["width"].as_f64()?
            || tile_y >= def["height"].as_f64()?
        {
            return None;
        }
        Some((map_id, tile_x, tile_y))
    })();
    let Some((map_id, tile_x, tile_y)) = destination else {
        return Ok(None);
    };
    // Resolve the account before removing an online player from their room.
    let Some(account_khu) = state.accounts.get(user_id).map(|account| account.khu) else {
        return Ok(None);
    };
    let requested_khu = warp
        .get("khu")
        .and_then(Value::as_u64)
        .filter(|khu| *khu > 0 && *khu <= u32::MAX as u64)
        .map(|khu| khu as u32)
        .unwrap_or(account_khu);
    // Recovery (expired activities, jail and territory ownership) can select a
    // different room. Resolve that destination before charging or publishing
    // travel. Registry checks run without any source/destination room guard.
    let source_snapshot = {
        let room = room_arc.read().await;
        let Some(player) = room.players.get(player_id) else {
            return Ok(None);
        };
        player.clone()
    };
    let mut entry = source_snapshot.clone();
    entry.map_id = map_id.into();
    entry.khu = requested_khu;
    if warp["_preservePosition"] != true || source_snapshot.map_id != map_id {
        entry.x = tile_x * 32.0 + 16.0;
        entry.y = tile_y * 32.0 + 16.0;
    }
    resolve_world_entry(state, &mut entry).await;
    let map_id = entry.map_id.as_str();
    let target_khu = entry.khu;
    // Hold a destination slot before touching formations, duels, fees, vitals
    // or durable location. Competing logins/transfers count this reservation.
    let destination_room = state.get_or_create_room(map_id, target_khu);
    let admission = room_admission::reserve(state, &destination_room, player_id).await?;
    let (previous, account, persistence_pending) = {
        let mut room = room_arc.write().await;
        if !room.players.contains_key(player_id) {
            return Ok(None);
        }
        let now = AppState::now_ms();
        let current = &room.players[player_id];
        if current.user_id != user_id
            || !current.same_persisted_save(&source_snapshot)
            || current.map_id != source_snapshot.map_id
            || current.khu != source_snapshot.khu
            || current.map_epoch != source_snapshot.map_epoch
            || current.x != source_snapshot.x
            || current.y != source_snapshot.y
            || current.dir != source_snapshot.dir
            || current.appearance != source_snapshot.appearance
            || current.party_id != source_snapshot.party_id
            || current.duel_target_id != source_snapshot.duel_target_id
            || (revive.is_some() && !current.downed)
            || (warp.get("_paidTransport").is_some() && target_khu != current.khu)
            || social_activities::validate_paid_transport(state, current, warp, now).is_err()
        {
            return Err(AccountCommitError::Stale);
        }
        // Waiting for a reservation/source lock can outlast an activity's
        // deadline without changing its source snapshot. Recheck the approved
        // private entry at commit time before any formations, duels or fees.
        let mut recovered_save = current.save.clone();
        social_activities::recover_activity_save(state, &mut recovered_save, player_id, now);
        if social_activities::activity_entry_error(&recovered_save, map_id, target_khu, now)
            .is_some()
        {
            return Err(AccountCommitError::Stale);
        }
        if formation::remove_owner_formations(
            state,
            &mut room,
            player_id,
            "map",
            AppState::now_ms(),
        ) {
            return Err(AccountCommitError::Storage {
                published: false,
                error: "Formation end persistence is pending".into(),
            });
        }
        multiplayer::finish_duel(&mut room, player_id, "left");
        let mut player = room.players[player_id].clone();
        if player.user_id != user_id || (revive.is_some() && !player.downed) {
            return Err(AccountCommitError::Stale);
        }
        if social_activities::apply_paid_transport(state, &mut player, warp, now).is_err() {
            return Err(AccountCommitError::Stale);
        }
        if let Some(fraction) = revive {
            combat::apply_revive(&mut player, fraction);
        }
        social_activities::recover_activity_save(state, &mut player.save, player_id, now);
        let save = social_competitions::departure_save(&room, &player, map_id, target_khu, now);
        let committed = state.update_account_durable(user_id, |account| {
            account.map_id = map_id.into();
            account.khu = target_khu;
            account.x = entry.x;
            account.y = entry.y;
            account.save = save;
            account.appearance = player.appearance.clone();
            Ok(account.clone())
        });
        let (account, pending) = match committed {
            Ok(account) => (account, false),
            Err(error) if error.published() => (
                state
                    .accounts
                    .get(user_id)
                    .ok_or(AccountCommitError::Stale)?
                    .clone(),
                true,
            ),
            Err(error) => return Err(error),
        };
        room.players
            .remove(player_id)
            .expect("player held under room lock");
        social_competitions::depart(&mut room, &mut player, map_id, target_khu, now);
        broadcast_room(&room, &json!({"op":"leave","id":player_id}));
        (player, account, pending)
    };
    let epoch = previous.map_epoch.saturating_add(1);
    let spawn = spawn_player_into_world_reserved(
        state,
        &account,
        tx.clone(),
        epoch,
        Some(previous.clone()),
        Some(admission),
    )
    .await;
    let (room, initialization_pending) = match spawn {
        Ok(room) => (room, false),
        Err(error) => {
            // Location already committed. Keep a retryable offline player at
            // that canonical destination; do not admit gameplay with rejected
            // entry corrections or refund a fee whose transfer was committed.
            tracing::error!(
                ?error,
                "Transfer committed; destination initialization awaits storage"
            );
            let canonical = state
                .accounts
                .get(user_id)
                .map(|saved| saved.clone())
                .unwrap_or(account);
            let room = state.get_or_create_room(&canonical.map_id, canonical.khu);
            let mut retained = previous;
            if retained.map_id != canonical.map_id {
                retained.revives_used = 0;
            }
            retained.map_id = canonical.map_id;
            retained.khu = canonical.khu;
            retained.x = canonical.x;
            retained.y = canonical.y;
            retained.dir = canonical.dir;
            retained.save = canonical.save;
            retained.map_epoch = epoch;
            retained.tx = tx;
            state.online_users.remove(player_id);
            room.write()
                .await
                .formation_disconnects
                .insert(player_id.into(), retained);
            (room, true)
        }
    };
    Ok(Some(CompletedTransfer {
        room,
        persistence_pending: persistence_pending || initialization_pending,
    }))
}

async fn flush_disconnected_player(state: &AppState, user_id: &str) -> bool {
    let rooms: Vec<_> = state
        .rooms
        .iter()
        .map(|entry| entry.value().clone())
        .collect();
    for room in rooms {
        let mut room = room.write().await;
        let Some(id) = room
            .formation_disconnects
            .values()
            .find(|player| player.user_id == user_id)
            .map(|player| player.id.clone())
        else {
            continue;
        };
        if room
            .formations
            .values()
            .any(|formation| formation["ownerId"] == id)
        {
            return false;
        }
        let player = room.formation_disconnects.get_mut(&id).unwrap();
        if let Err(error) = state.transact_player_state(player, |_| (json!({"ok":true}), true)) {
            tracing::warn!(%error,player=%id,"Previous session save awaits storage");
            return false;
        }
        room.formation_disconnects.remove(&id);
    }
    true
}

fn authenticated_account(state: &AppState, token: &str) -> Option<AccountRecord> {
    if token.is_empty() {
        return None;
    }
    let uid = state.token_index.get(token)?.value().clone();
    if crate::admin::is_banned(state, &uid) {
        return None;
    }
    let acc = state.accounts.get(&uid)?;
    (acc.token == token).then(|| acc.clone())
}

#[cfg(test)]
fn claim_session(state: &AppState, user_id: &str, session_id: &str) -> bool {
    match state.active_sessions.entry(user_id.to_string()) {
        dashmap::mapref::entry::Entry::Vacant(entry) => {
            entry.insert(session_id.to_string());
            true
        }
        dashmap::mapref::entry::Entry::Occupied(_) => false,
    }
}

fn portal_allowed(state: &AppState, from: &str, to: &str, x: f64, y: f64) -> bool {
    state
        .find_map_def(from)
        .and_then(|m| m.get("portals").and_then(Value::as_array).cloned())
        .map(|portals| {
            portals.iter().any(|p| {
                p.get("toMap").and_then(Value::as_str) == Some(to)
                    && p.get("tx")
                        .and_then(Value::as_f64)
                        .zip(p.get("ty").and_then(Value::as_f64))
                        .map(|(tx, ty)| {
                            (x - tx * 32.0 - 16.0).powi(2) + (y - ty * 32.0 - 16.0).powi(2)
                                <= 128.0_f64.powi(2)
                        })
                        .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod audit_tests {
    use super::*;
    use crate::state::{test_support, AccountRecord};
    use tokio_tungstenite::{
        connect_async, tungstenite::Message as ClientMessage, MaybeTlsStream, WebSocketStream,
    };
    type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

    #[test]
    fn movement_pose_only_relays_public_animation_names() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        for pose in ["attack", "seal", "palm", "gather", "guard", "cast"] {
            player.pose = sanitize_move_pose(Some(&json!(pose)));
            assert_eq!(player.to_snap_json()["ps"], pose);
        }

        for invalid in [
            json!("ma"),
            json!("down"),
            json!("hurt"),
            json!("sit"),
            json!("internal-role-or-arbitrary-name"),
            json!("x".repeat(4_096)),
            json!(42),
            Value::Null,
        ] {
            player.pose = sanitize_move_pose(Some(&invalid));
            assert!(player.to_snap_json()["ps"].is_null());
        }
    }

    #[test]
    fn movement_visuals_cannot_enable_meditation_or_report_fake_death() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        apply_move_animation(&mut player, &json!({"st":"sit","ps":"down"}), false);
        assert!(!player.meditating);
        assert_eq!(player.state, "idle");
        assert!(player.pose.is_none());
        apply_move_animation(&mut player, &json!({"st":"pose","ps":"palm"}), false);
        assert_eq!(player.state, "pose");
        assert_eq!(player.pose.as_deref(), Some("palm"));
        apply_move_animation(&mut player, &json!({"st":"pose","ps":"down"}), false);
        assert!(player.pose.is_none());
        assert!(!player.downed);

        player.meditating = true;
        apply_move_animation(&mut player, &json!({"st":"idle"}), false);
        assert!(player.meditating);
        assert_eq!(player.state, "sit");
        apply_move_animation(&mut player, &json!({"st":"walk"}), true);
        assert!(!player.meditating);
        assert_eq!(player.state, "walk");
    }

    async fn network() -> (Arc<AppState>, String, tokio::task::JoinHandle<()>) {
        let state = test_support::state();
        let app = axum::Router::new()
            .route("/", axum::routing::get(crate::root_or_ws_handler))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        (state, format!("ws://{}/", address), task)
    }

    async fn packet(client: &mut Client, op: &str) -> Value {
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            loop {
                let message = client.next().await.expect("WebSocket response").unwrap();
                if let ClientMessage::Text(text) = message {
                    let value: Value = serde_json::from_str(&text).unwrap();
                    if value.get("op").and_then(Value::as_str) == Some(op) {
                        return value;
                    }
                }
            }
        })
        .await
        .unwrap_or_else(|_| panic!("WebSocket response timeout waiting for {op}"))
    }

    async fn ping_fence(client: &mut Client, id: u64) {
        client
            .send(ClientMessage::Text(json!({"op":"ping","t":id}).to_string()))
            .await
            .unwrap();
        assert_eq!(packet(client, "pong").await["t"], id);
    }

    #[tokio::test]
    async fn live_moves_bound_animation_flight_epoch_coordinates_and_speed() {
        let (state, url, task) = network().await;
        let (mut client, id) = whisper_client(&state, &url, "MoveBounds", "tan_vien").await;
        let room = state.get_or_create_room("tan_vien", 1);
        let (x, y, epoch) = {
            let locked = room.read().await;
            let player = &locked.players[&id];
            (player.x, player.y, player.map_epoch)
        };
        client.send(ClientMessage::Text(json!({"op":"move","x":x,"y":y,"st":"sit","ps":"down","fly":2147483649i64,"ep":epoch}).to_string())).await.unwrap();
        ping_fence(&mut client, 1).await;
        {
            let locked = room.read().await;
            let player = &locked.players[&id];
            assert_eq!((player.x, player.y), (x, y));
            assert_eq!(player.state, "idle");
            assert!(!player.meditating);
            assert!(player.pose.is_none());
            assert_eq!(player.fly, 0);
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"move","x":x+1.0,"y":y,"st":"pose","ps":"palm","ep":epoch}).to_string(),
            ))
            .await
            .unwrap();
        ping_fence(&mut client, 2).await;
        {
            let locked = room.read().await;
            let player = &locked.players[&id];
            assert_eq!((player.x, player.y), (x + 1.0, y));
            assert_eq!(player.state, "pose");
            assert_eq!(player.pose.as_deref(), Some("palm"));
        }
        for (fence, payload) in [
            (
                3,
                json!({"op":"move","x":x+2.0,"y":y,"st":"run","ep":epoch+1}),
            ),
            (
                4,
                json!({"op":"move","x":"NaN","y":y,"st":"run","ep":epoch}),
            ),
            (
                5,
                json!({"op":"move","x":x+900.0,"y":y,"st":"run","ep":epoch}),
            ),
            (6, json!({"op":"move","x":-1.0,"y":y,"st":"run","ep":epoch})),
        ] {
            client
                .send(ClientMessage::Text(payload.to_string()))
                .await
                .unwrap();
            let correction = packet(&mut client, "you").await;
            assert_eq!(correction["fix"], true);
            assert_eq!(correction["x"], x + 1.0);
            ping_fence(&mut client, fence).await;
        }
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_charm_moves_use_fixed_server_anchor_and_stop_inside_public_radius() {
        let (state, url, task) = network().await;
        let (mut client, id) = whisper_client(&state, &url, "CharmHeading", "tan_vien").await;
        let room = state.get_or_create_room("tan_vien", 1);
        let (x, y, epoch) = {
            let mut locked = room.write().await;
            let p = locked.players.get_mut(&id).unwrap();
            p.save["svCombatStatus"] = json!({"me":{"until":AppState::now_ms()+60_000,"ep":p.map_epoch,"mx":p.x+100.0,"my":p.y}});
            (p.x, p.y, p.map_epoch)
        };
        client
            .send(ClientMessage::Text(
                json!({"op":"move","x":x-1.0,"y":y,"ep":epoch,"mx":x-100.0,"my":y}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "you").await["x"], x);
        ping_fence(&mut client, 101).await;
        client
            .send(ClientMessage::Text(
                json!({"op":"move","x":x+1.0,"y":y,"ep":epoch}).to_string(),
            ))
            .await
            .unwrap();
        ping_fence(&mut client, 102).await;
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut(&id).unwrap();
            assert_eq!(p.x, x + 1.0);
            p.save["svCombatStatus"]["me"]["mx"] = json!(p.x + 18.0);
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"move","x":x+2.0,"y":y,"ep":epoch}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "you").await["x"], x + 1.0);
        ping_fence(&mut client, 103).await;
        {
            let mut locked = room.write().await;
            locked.players.get_mut(&id).unwrap().save["svCombatStatus"]["me"]["until"] = json!(0);
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"move","x":x,"y":y,"ep":epoch}).to_string(),
            ))
            .await
            .unwrap();
        ping_fence(&mut client, 104).await;
        assert_eq!(room.read().await.players[&id].x, x);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_ordinary_world_heartbeat_and_chat_skip_busy_tam_ma_registry() {
        let (state, url, task) = network().await;
        let (mut client, _) = whisper_client(&state, &url, "FreeChat", "tan_vien").await;
        let registry = state.tam_ma.lock().await;
        client
            .send(ClientMessage::Text(
                json!({"op":"chat","text":"ordinary chat","ch":"map"}).to_string(),
            ))
            .await
            .unwrap();
        tokio::time::timeout(
            std::time::Duration::from_millis(500),
            ping_fence(&mut client, 99),
        )
        .await
        .expect("ordinary sockets must not wait behind the Tâm Ma activity mutex");
        drop(registry);
        client.close(None).await.unwrap();
        task.abort();
    }

    async fn rejected_revive(client: &mut Client, rid: u64, code: &str) {
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            loop {
                if let ClientMessage::Text(text) = client.next().await.unwrap().unwrap() {
                    let value: Value = serde_json::from_str(&text).unwrap();
                    assert_ne!(value["op"], "revived", "Rejected revive emitted a revival");
                    assert_ne!(value["op"], "map", "Rejected revive changed maps");
                    if value["op"] == "ack" {
                        assert_eq!(value["rid"], rid);
                        assert_eq!(value["ok"], false);
                        assert_eq!(value["code"], code);
                        assert!(!value["why"].as_str().unwrap().is_empty());
                        break;
                    }
                }
            }
        })
        .await
        .expect("Rejected revive must acknowledge without mutation");
    }

    async fn raw_revive_has_no_ack(client: &mut Client, fence: u64) -> Vec<Value> {
        client
            .send(ClientMessage::Text(
                json!({"op":"ping","t":fence}).to_string(),
            ))
            .await
            .unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            let mut events = Vec::new();
            loop {
                if let ClientMessage::Text(text) = client.next().await.unwrap().unwrap() {
                    let value: Value = serde_json::from_str(&text).unwrap();
                    assert_ne!(value["op"], "ack", "Raw revive gained a command ACK");
                    if value["op"] == "pong" {
                        assert_eq!(value["t"], fence);
                        break events;
                    }
                    events.push(value);
                }
            }
        })
        .await
        .expect("Raw revive ping fence")
    }

    #[tokio::test]
    async fn trusted_match_warp_keeps_isolated_khu_vitals_and_tournament_state() {
        let state = test_support::state();
        let mut account =
            state.create_or_get_guest("match-warp", &crate::config::ServerConfig::default());
        account.appearance =
            json!({"name":"MatchWarp","gender":"male","outfit":"nam_luyen_khi_thanh_van"});
        let id = account.user_id.clone();
        let (tx, _rx) = mpsc::unbounded_channel();
        let mut p = test_support::player(&state);
        p.id = id.clone();
        p.user_id = id.clone();
        p.name = "MatchWarp".into();
        p.hp = 37.0;
        p.bp = 11.0;
        p.save["svTournament"] =
            json!({"match":"fixture","starts":2000,"ends":92000,"opponent":"foe","damage":7.0});
        p.skill_ready_at.insert("_tournament".into(), 92000);
        p.duel_target_id = Some("foe".into());
        account.save = p.persisted_save();
        state.accounts.insert(id.clone(), account);
        let source = state.get_or_create_room("tan_vien", 1);
        source.write().await.players.insert(id.clone(), p);
        let destination = transfer_after_command(
            &state,
            &source,
            &id,
            &id,
            &json!({"map":"dai_hoi_dau","khu":123,"tx":8,"ty":10}),
            tx,
        )
        .await
        .unwrap()
        .unwrap()
        .room;
        assert!(!source.read().await.players.contains_key(&id));
        let mut room = destination.write().await;
        assert_eq!(room.map_id, "dai_hoi_dau");
        assert_eq!(room.khu, 123);
        assert_eq!(state.accounts.get(&id).unwrap().khu, 123);
        let p = &room.players[&id];
        assert_eq!((p.hp, p.bp), (37.0, 11.0));
        assert_eq!(p.duel_target_id.as_deref(), Some("foe"));
        assert_eq!(p.save["svTournament"]["damage"], 7.0);
        assert!(tournament::active(p));
        multiplayer::tick_duels(&mut room, 5000);
        assert_eq!(room.players[&id].duel_target_id.as_deref(), Some("foe"));
    }

    #[tokio::test]
    async fn live_command_warps_change_rooms_preserve_vitals_and_ignore_injected_destinations() {
        let (state, url, task) = network().await;
        let account =
            state.create_or_get_guest("transport-fixture", &crate::config::ServerConfig::default());
        let id = account.user_id.clone();
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "welcome").await;
        client.send(ClientMessage::Text(json!({"op":"create_char","appearance":{"name":"Transport","gender":"male","outfit":"nam_luyen_khi_thanh_van"}}).to_string())).await.unwrap();
        packet(&mut client, "status").await;
        let origin = state.get_or_create_room("tan_vien", 1);
        {
            let mut room = origin.write().await;
            let p = room.players.get_mut(&id).unwrap();
            p.save["realm"] = json!("luyen_khi_1");
            p.recompute_vitals(&state.game_data["ITEMS"]);
            p.x = 31.5 * 32.0;
            p.y = 12.5 * 32.0;
            p.hp = 27.0;
            p.mp = 3.0;
            p.skill_ready_at
                .insert("loi_chuong".into(), AppState::now_ms() + 90_000);
        }
        client.send(ClientMessage::Text(json!({"op":"cmd","cmd":"ui.mo","rid":1,"_serverWarp":{"map":"duoc_vien","tx":1,"ty":1}}).to_string())).await.unwrap();
        assert_eq!(packet(&mut client, "ack").await["ok"], true);
        assert!(origin.read().await.players.contains_key(&id));
        let money = origin.read().await.players[&id].save["stones"]
            .as_i64()
            .unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"truyentong.di","rid":2,"map":"duoc_vien","cost":0})
                    .to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(
            packet(&mut client, "map").await["mapId"],
            "bat_quai_thach_phan"
        );
        let you = packet(&mut client, "you").await;
        assert_eq!(you["hp"], 27);
        assert_eq!(you["mp"], 3);
        packet(&mut client, "status").await;
        assert_eq!(packet(&mut client, "ack").await["ok"], true);
        assert!(!origin.read().await.players.contains_key(&id));
        let city = state.get_or_create_room("bat_quai_thach_phan", 1);
        {
            let mut room = city.write().await;
            let p = room.players.get_mut(&id).unwrap();
            assert_eq!(p.save["stones"], money - 10);
            assert!(p.skill_ready_at["loi_chuong"] > AppState::now_ms());
            p.save["flags"]["nhan_so_sach"] = json!(true);
            combat::add_bag_item(&mut p.save, "so_sach_quy_nha", 1);
            let map = state.find_map_def("bat_quai_thach_phan").unwrap();
            let npc = map["props"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == "chap_phap_su")
                .unwrap();
            p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
            p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
        }
        // This also proves subsequent commands use the new room, including
        // a same-map transfer with a new epoch and the actual prison spawn.
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"hacthi.giaoSo","rid":3,"nhanh":"B"}).to_string(),
            ))
            .await
            .unwrap();
        let prison = packet(&mut client, "map").await;
        assert_eq!(prison["mapId"], "bat_quai_thach_phan");
        assert_eq!(prison["x"], 51 * 32 + 16);
        assert_eq!(prison["y"], 11 * 32 + 16);
        packet(&mut client, "status").await;
        assert_eq!(packet(&mut client, "ack").await["ok"], true);
        let room = city.read().await;
        let p = &room.players[&id];
        assert_eq!(p.save["stones"], money - 10 + 1500);
        assert_eq!(p.hp, 27.0);
        assert_eq!(p.mp, 3.0);
        assert!(p.save["hacThi"]["giamDen"].as_i64().unwrap() > AppState::now_ms());
        assert_eq!(combat::bag_item_count(&p.save, "so_sach_quy_nha"), 0);
        drop(room);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_two_player_party_chat_and_duel_use_the_actual_client_actions() {
        let (state, url, task) = network().await;
        let mut clients = Vec::new();
        let mut ids = Vec::new();
        for (login, name) in [("network-a", "NetworkA"), ("network-b", "NetworkB")] {
            let acc = state.create_or_get_guest(login, &crate::config::ServerConfig::default());
            let (mut client, _) = connect_async(&url).await.unwrap();
            client
                .send(ClientMessage::Text(
                    json!({"op":"hello","token":acc.token}).to_string(),
                ))
                .await
                .unwrap();
            packet(&mut client, "welcome").await;
            client.send(ClientMessage::Text(json!({"op":"create_char","appearance":{"name":name,"gender":"male","outfit":"nam_luyen_khi_thanh_van"}}).to_string())).await.unwrap();
            packet(&mut client, "snap2").await;
            clients.push(client);
            ids.push(acc.user_id);
        }
        let mut b = clients.pop().unwrap();
        let mut a = clients.pop().unwrap();
        a.send(ClientMessage::Text(
            json!({"op":"party","act":"invite","targetId":ids[1]}).to_string(),
        ))
        .await
        .unwrap();
        let invite = packet(&mut b, "party").await;
        assert_eq!(invite["act"], "invite");
        b.send(ClientMessage::Text(
            json!({"op":"party","act":"accept","inviteId":invite["inviteId"]}).to_string(),
        ))
        .await
        .unwrap();
        loop {
            let response = packet(&mut b, "party").await;
            if response["act"] == "state" {
                assert_eq!(response["members"].as_array().unwrap().len(), 2);
                break;
            }
        }
        a.send(ClientMessage::Text(
            json!({"op":"chat","channel":"party","text":"party only"}).to_string(),
        ))
        .await
        .unwrap();
        loop {
            let response = packet(&mut b, "party").await;
            if response["act"] == "chat" {
                assert_eq!(response["text"], "party only");
                break;
            }
        }
        a.send(ClientMessage::Text(
            json!({"op":"duel","act":"challenge","id":ids[1]}).to_string(),
        ))
        .await
        .unwrap();
        assert_eq!(packet(&mut b, "duel").await["act"], "invite");
        b.send(ClientMessage::Text(
            json!({"op":"duel","act":"accept","id":ids[0]}).to_string(),
        ))
        .await
        .unwrap();
        assert_eq!(packet(&mut b, "duel").await["act"], "start");
        b.send(ClientMessage::Text(
            json!({"op":"duel","act":"yield"}).to_string(),
        ))
        .await
        .unwrap();
        packet(&mut b, "down").await;
        let end = packet(&mut b, "duel").await;
        assert_eq!(end["act"], "end");
        assert_eq!(end["why"], "yield");
        assert_eq!(end["win"], false);
        a.close(None).await.unwrap();
        b.close(None).await.unwrap();
        task.abort();
    }

    async fn whisper_client(
        state: &Arc<AppState>,
        url: &str,
        name: &str,
        map: &str,
    ) -> (Client, String) {
        let mut account = state.create_or_get_guest(name, &crate::config::ServerConfig::default());
        account.has_char = true;
        account.appearance = json!({"name":name,"gender":"male"});
        account.map_id = map.into();
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "welcome").await;
        packet(&mut client, "snap2").await;
        (client, account.user_id)
    }

    #[tokio::test]
    async fn live_stone_dialogue_uses_actual_interactable_and_reusable_boards_buy_once() {
        let (state, url, task) = network().await;
        let (mut client, id) = whisper_client(&state, &url, "BasicRules", "tan_vien").await;
        let room = state.get_or_create_room("tan_vien", 1);
        let map = state.find_map_def("tan_vien").unwrap();
        let teacher = map["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|prop| prop["id"] == "su_phu")
            .unwrap();
        let stone = map["interactables"]
            .as_array()
            .unwrap()
            .iter()
            .find(|object| object["id"] == "bia_da")
            .unwrap();
        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&id).unwrap();
            player.save["stage"] = json!(1);
            player.x = teacher["tx"].as_f64().unwrap() * 32.0 + 16.0;
            player.y = teacher["ty"].as_f64().unwrap() * 32.0 + 16.0;
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"talk","flag":"doc_bia_da","rid":7940}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "ack").await["ok"], false);
        assert_ne!(
            room.read().await.players[&id].save["flags"]["doc_bia_da"],
            true
        );
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"talk","flag":"hoi_dao_dong","rid":7941}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "ack").await["ok"], true);
        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&id).unwrap();
            player.x = stone["tx"].as_f64().unwrap() * 32.0 + 16.0;
            player.y = stone["ty"].as_f64().unwrap() * 32.0 + 16.0;
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"talk","flag":"doc_bia_da","rid":7942}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "ack").await["ok"], true);
        assert_eq!(
            room.read().await.players[&id].save["flags"]["doc_bia_da"],
            true
        );
        let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        assert_eq!(
            saved.iter().find(|a| a.user_id == id).unwrap().save["flags"]["doc_bia_da"],
            true
        );
        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&id).unwrap();
            player.save["realm"] = json!("truc_co_1");
            player.save["stones"] = json!(10_000);
            player.save["bag"] = json!({});
        }
        for (rid, item, quantity, expected_ok, stones, count) in [
            (7943, "liet_hoa", 5, false, 10_000, 0),
            (7944, "liet_hoa", 1, true, 8_000, 1),
            (7945, "liet_hoa", 1, false, 8_000, 1),
            (7946, "tran_ban_liet_hoa", 1, false, 8_000, 1),
        ] {
            client
                .send(ClientMessage::Text(
                    json!({"op":"cmd","cmd":"formation.buy","id":item,"n":quantity,"rid":rid,"cost":0})
                        .to_string(),
                ))
                .await
                .unwrap();
            assert_eq!(packet(&mut client, "ack").await["ok"], expected_ok);
            let locked = room.read().await;
            assert_eq!(locked.players[&id].save["stones"], stones);
            assert_eq!(
                crate::systems::combat::bag_item_count(
                    &locked.players[&id].save,
                    "tran_ban_liet_hoa"
                ),
                count
            );
        }
        let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        let saved = &saved.iter().find(|a| a.user_id == id).unwrap().save;
        assert_eq!(saved["stones"], 8_000);
        assert_eq!(saved["bag"]["tran_ban_liet_hoa"], 1);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_feedback_uses_authenticated_identity_and_survives_replay_and_reconnect() {
        let (state, url, task) = network().await;
        let (mut unauthenticated, _) = connect_async(&url).await.unwrap();
        unauthenticated.send(ClientMessage::Text(json!({"op":"cmd","cmd":"gopy","noiDung":"Giả mạo chưa đăng nhập","rid":7900,"reporterId":"spoofed"}).to_string())).await.unwrap();
        unauthenticated
            .send(ClientMessage::Text(
                json!({"op":"ping","t":7900}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut unauthenticated, "pong").await;
        assert!(state.runtime_document("admin_state").is_none());
        unauthenticated.close(None).await.unwrap();

        let (mut client, id) = whisper_client(&state, &url, "FeedbackPlayer", "tan_vien").await;
        let before = state.accounts.get(&id).unwrap().save.clone();
        for (index, value) in [
            Value::Null,
            json!(1),
            json!("    "),
            json!("abcd"),
            json!("x".repeat(501)),
            json!("Nội\u{0001}dung"),
        ]
        .into_iter()
        .enumerate()
        {
            client
                .send(ClientMessage::Text(
                    json!({"op":"cmd","cmd":"gopy","noiDung":value,"rid":7910+index}).to_string(),
                ))
                .await
                .unwrap();
            let reply = packet(&mut client, "ack").await;
            assert_eq!(reply["ok"], false);
            assert_eq!(reply["code"], "invalid");
        }
        assert!(state.runtime_document("admin_state").is_none());
        let text = "Bảng giờ boss cần kiểm tra.\nXin hỗ trợ đạo hữu.";
        client.send(ClientMessage::Text(json!({"op":"cmd","cmd":"gopy","noiDung":format!("  {text}  "),"rid":7920,"reporterId":"spoofed","name":"Spoofed","targetId":"innocent"}).to_string())).await.unwrap();
        let accepted = packet(&mut client, "ack").await;
        assert_eq!(accepted["ok"], true);
        assert_eq!(accepted["rid"], 7920);
        let receipt = accepted["id"].clone();
        assert!(receipt.as_str().is_some_and(|id| !id.is_empty()));
        let stored = state.runtime_document("admin_state").unwrap();
        assert_eq!(stored["reports"].as_array().unwrap().len(), 1);
        assert_eq!(stored["reports"][0]["reporterId"], id);
        assert_eq!(stored["reports"][0]["reporterName"], "FeedbackPlayer");
        assert_eq!(stored["reports"][0]["targetId"], "server");
        assert_eq!(stored["reports"][0]["message"], text);
        assert_eq!(state.accounts.get(&id).unwrap().save, before);
        for rid in [7920, 7921] {
            client
                .send(ClientMessage::Text(
                    json!({"op":"cmd","cmd":"gopy","noiDung":text,"rid":rid}).to_string(),
                ))
                .await
                .unwrap();
            let reply = packet(&mut client, "ack").await;
            assert_eq!(reply["ok"], true);
            assert_eq!(reply["id"], receipt);
            assert_eq!(reply["duplicate"], true);
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"gopy","noiDung":"Nội dung góp ý khác","rid":7922})
                    .to_string(),
            ))
            .await
            .unwrap();
        let limited = packet(&mut client, "ack").await;
        assert_eq!(limited["ok"], false);
        assert_eq!(limited["code"], "rate_limited");
        assert!(limited["retryAfterMs"]
            .as_i64()
            .is_some_and(|n| n > 0 && n <= 60_000));
        let token = state.accounts.get(&id).unwrap().token.clone();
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
                json!({"op":"hello","token":token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut reconnected, "welcome").await;
        packet(&mut reconnected, "snap2").await;
        reconnected
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"gopy","noiDung":text,"rid":7923}).to_string(),
            ))
            .await
            .unwrap();
        let retried = packet(&mut reconnected, "ack").await;
        assert_eq!(retried["ok"], true);
        assert_eq!(retried["id"], receipt);
        let stored = state.runtime_document("admin_state").unwrap();
        assert_eq!(stored["reports"].as_array().unwrap().len(), 1);
        reconnected.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_feedback_storage_error_is_honest_and_immediately_retryable() {
        let (state, url, task) = network().await;
        let (mut client, id) = whisper_client(&state, &url, "FeedbackRetry", "tan_vien").await;
        let before = state.accounts.get(&id).unwrap().save.clone();
        crate::state::test_support::fail_document(&state, "admin_state", true);
        let request = json!({"op":"cmd","cmd":"gopy","noiDung":"Góp ý cần lưu bền","rid":7930});
        client
            .send(ClientMessage::Text(request.to_string()))
            .await
            .unwrap();
        let failure = packet(&mut client, "ack").await;
        assert_eq!(failure["ok"], false);
        assert_eq!(failure["code"], "storage");
        assert_eq!(failure["applied"], false);
        assert_eq!(state.accounts.get(&id).unwrap().save, before);
        crate::state::test_support::fail_document(&state, "admin_state", false);
        client
            .send(ClientMessage::Text(request.to_string()))
            .await
            .unwrap();
        let accepted = packet(&mut client, "ack").await;
        assert_eq!(accepted["ok"], true);
        let stored = state.runtime_document("admin_state").unwrap();
        assert_eq!(stored["reports"].as_array().unwrap().len(), 1);
        assert_eq!(stored["reports"][0]["id"], accepted["id"]);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_whispers_use_client_fields_and_deliver_privately_across_maps() {
        let (state, url, task) = network().await;
        let (mut a, alice) = whisper_client(&state, &url, "WhisperA", "tan_vien").await;
        let (mut b, bob) = whisper_client(&state, &url, "WhisperB", "thanh_truc_lam").await;
        let (mut observer, _) = whisper_client(&state, &url, "Observer", "tan_vien").await;
        assert_ne!(
            state.online_users.get(&alice).unwrap().0,
            state.online_users.get(&bob).unwrap().0
        );
        a.send(ClientMessage::Text(
            json!({"op":"whisper","to":" whisperb ",
            "text":" private message ","from":"spoofed","fromName":"Spoofed"})
            .to_string(),
        ))
        .await
        .unwrap();
        let received = packet(&mut b, "whisper").await;
        assert_eq!(received["from"], alice);
        assert_eq!(received["fromId"], alice);
        assert_eq!(received["fromName"], "WhisperA");
        assert_eq!(received["toId"], bob);
        assert_eq!(received["toName"], "WhisperB");
        assert_eq!(received["text"], "private message");
        assert_eq!(received["mine"], false);
        assert_eq!(received["self"], false);
        let echo = packet(&mut a, "whisper").await;
        assert_eq!(echo["from"], alice);
        assert_eq!(echo["fromName"], "WhisperA");
        assert_eq!(echo["toName"], "WhisperB");
        assert_eq!(echo["mine"], true);
        assert_eq!(echo["self"], true);
        assert!(raw_revive_has_no_ack(&mut observer, 8101)
            .await
            .iter()
            .all(|event| event["op"] != "whisper"));

        b.send(ClientMessage::Text(
            json!({"op":"whisper","to":"WhisperA","text":"reply"}).to_string(),
        ))
        .await
        .unwrap();
        let reply = packet(&mut a, "whisper").await;
        assert_eq!(reply["from"], bob);
        assert_eq!(reply["fromName"], "WhisperB");
        assert_eq!(reply["mine"], false);
        assert_eq!(packet(&mut b, "whisper").await["mine"], true);
        assert!(raw_revive_has_no_ack(&mut observer, 8102)
            .await
            .iter()
            .all(|event| event["op"] != "whisper"));

        for (target, text, error) in [
            ("MissingPlayer", "no recipient".into(), "offline"),
            ("WhisperA", "self message".into(), "self"),
            ("WhisperB", "   ".into(), "empty"),
            ("WhisperB", "x".repeat(301), "invalid"),
            ("WhisperB", "hidden\u{0001}control".into(), "invalid"),
        ] {
            a.send(ClientMessage::Text(
                json!({"op":"whisper","to":target,"text":text}).to_string(),
            ))
            .await
            .unwrap();
            let failure = packet(&mut a, "whisper").await;
            assert_eq!(failure["err"], error);
            assert_eq!(failure["toName"], target);
            assert!(failure.get("text").is_none());
            assert!(failure.get("mine").is_none());
        }
        assert!(raw_revive_has_no_ack(&mut b, 8103)
            .await
            .iter()
            .all(|event| event["op"] != "whisper"));
        b.close(None).await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            while state.online_users.contains_key(&bob) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        a.send(ClientMessage::Text(
            json!({"op":"whisper","to":"WhisperB","text":"after disconnect"}).to_string(),
        ))
        .await
        .unwrap();
        assert_eq!(packet(&mut a, "whisper").await["err"], "offline");
        a.close(None).await.unwrap();
        observer.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_whispers_reject_ambiguous_names_and_enforce_admin_mute() {
        let (state, url, task) = network().await;
        let (mut a, alice) = whisper_client(&state, &url, "WhisperA", "tan_vien").await;
        let (mut b, _) = whisper_client(&state, &url, "Duplicate", "thanh_truc_lam").await;
        let (mut c, _) = whisper_client(&state, &url, "Duplicate", "tan_vien").await;
        a.send(ClientMessage::Text(
            json!({"op":"whisper","to":"Duplicate","text":"must stay private"}).to_string(),
        ))
        .await
        .unwrap();
        assert_eq!(packet(&mut a, "whisper").await["err"], "ambiguous");
        assert!(raw_revive_has_no_ack(&mut b, 8201)
            .await
            .iter()
            .all(|event| event["op"] != "whisper"));
        assert!(raw_revive_has_no_ack(&mut c, 8202)
            .await
            .iter()
            .all(|event| event["op"] != "whisper"));
        *state.admin.lock().unwrap() = serde_json::from_value(json!({"mutes":{
            alice:{"until":AppState::now_ms()+60_000,"reason":"fixture"}
        }}))
        .unwrap();
        a.send(ClientMessage::Text(
            json!({"op":"whisper","to":"Duplicate","text":"muted"}).to_string(),
        ))
        .await
        .unwrap();
        assert_eq!(packet(&mut a, "err").await["code"], "muted");
        assert!(raw_revive_has_no_ack(&mut b, 8203)
            .await
            .iter()
            .all(|event| event["op"] != "whisper"));
        assert!(raw_revive_has_no_ack(&mut c, 8204)
            .await
            .iter()
            .all(|event| event["op"] != "whisper"));
        a.close(None).await.unwrap();
        b.close(None).await.unwrap();
        c.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_player_inspection_matches_ui_charges_configured_sp_and_keeps_private_data_out() {
        let (state, url, task) = network().await;
        let (mut a, alice) = whisper_client(&state, &url, "InspectA", "tan_vien").await;
        let (mut b, bob) = whisper_client(&state, &url, "InspectB", "tan_vien").await;
        let (mut far, remote) = whisper_client(&state, &url, "InspectFar", "thanh_truc_lam").await;
        let room = state.rooms.get("tan_vien:1").unwrap().value().clone();
        {
            let mut room = room.write().await;
            let target = room.players.get_mut(&bob).unwrap();
            target.save["bag"]["tu_khi_dan"] = json!(777);
            target.save["flags"]["private_marker"] = json!("do-not-expose-save");
            target.appearance["private_marker"] = json!("do-not-expose-appearance");
            target.save["equipment"]["vu_khi"] = json!("truc_kiem");
            target.recompute_vitals(&state.game_data["ITEMS"]);
        }
        let initial = room.read().await.players[&alice].sp;
        let cost = state.game_data["CONFIG"]["INSPECT"]["SP_COST"]
            .as_f64()
            .unwrap();
        a.send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"player.inspect","targetId":bob,
            "rid":8301,"cost":0,"sp":99999})
            .to_string(),
        ))
        .await
        .unwrap();
        let response = packet(&mut a, "ack").await;
        assert_eq!(response["ok"], true);
        assert_eq!(response["rid"], 8301);
        assert_eq!(response["inspect"]["id"], bob);
        assert_eq!(response["inspect"]["name"], "InspectB");
        assert_eq!(response["inspect"]["cfg"]["name"], "InspectB");
        assert_eq!(response["inspect"]["equipment"]["vu_khi"], "truc_kiem");
        assert!(response["inspect"]["stats"]["hpMax"].as_f64().unwrap() > 0.0);
        assert_eq!(response["sp"], initial - cost);
        let serialized = response.to_string();
        for secret in [
            "do-not-expose-save",
            "do-not-expose-appearance",
            "password_hash",
            "access_token",
            "usedGiftcodes",
            "_serverRuntime",
            "recovery_code",
        ] {
            assert!(!serialized.contains(secret));
        }
        assert!(response["inspect"].get("bag").is_none());
        assert!(response["inspect"].get("flags").is_none());
        assert_eq!(room.read().await.players[&alice].sp, initial - cost);
        let before_target = room.read().await.players[&bob].sp;
        for (rid, target) in [
            (8302, &alice),
            (8303, &remote),
            (8304, &"missing-player".into()),
        ] {
            a.send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"player.inspect","targetId":target,"rid":rid}).to_string(),
            ))
            .await
            .unwrap();
            let response = packet(&mut a, "ack").await;
            assert_eq!(response["ok"], false);
            assert!(response.get("inspect").is_none());
            assert_eq!(room.read().await.players[&alice].sp, initial - cost);
        }
        room.write().await.players.get_mut(&alice).unwrap().sp = cost - 1.0;
        a.send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"player.inspect","targetId":bob,"rid":8305}).to_string(),
        ))
        .await
        .unwrap();
        assert_eq!(packet(&mut a, "ack").await["ok"], false);
        assert_eq!(room.read().await.players[&alice].sp, cost - 1.0);
        assert_eq!(room.read().await.players[&bob].sp, before_target);
        a.close(None).await.unwrap();
        b.close(None).await.unwrap();
        far.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_giftcode_failure_ack_is_truthful_and_retry_redeems_once() {
        let (state, url, task) = network().await;
        let (mut client, id) = whisper_client(&state, &url, "GiftWire", "tan_vien").await;
        state
            .save_runtime_document(
                "giftcodes",
                &json!({"GIFTWIRE":{
                    "stones":123,"exp":45,"items":{"tu_khi_dan":3}
                }}),
            )
            .unwrap();
        let room = state.rooms.get("tan_vien:1").unwrap().value().clone();
        let before = room.read().await.players[&id].save.clone();
        crate::state::test_support::fail_writes(&state, true);
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"giftcode","ma":"GIFTWIRE","rid":8401}).to_string(),
            ))
            .await
            .unwrap();
        let failure = packet(&mut client, "ack").await;
        assert_eq!(failure["ok"], false);
        assert_eq!(failure["applied"], false);
        assert_eq!(room.read().await.players[&id].save, before);
        assert_eq!(
            state.accounts.get(&id).unwrap().save["stones"],
            before["stones"]
        );
        crate::state::test_support::fail_writes(&state, false);
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"giftcode","ma":"GIFTWIRE","rid":8402}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "ack").await["ok"], true);
        let committed = room.read().await.players[&id].save.clone();
        assert_eq!(
            committed["stones"],
            before["stones"].as_i64().unwrap() + 123
        );
        assert_eq!(committed["bag"]["tu_khi_dan"], 3);
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"giftcode","ma":"GIFTWIRE","rid":8403}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "ack").await["ok"], false);
        assert_eq!(room.read().await.players[&id].save, committed);
        let disk: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        assert_eq!(
            disk.iter().find(|a| a.user_id == id).unwrap().save["stones"],
            committed["stones"]
        );
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_formation_charges_once_rejects_stale_epoch_and_restores_cooldown_on_reconnect() {
        async fn formation_event(client: &mut Client, act: &str) -> Value {
            loop {
                let event = packet(client, "formation").await;
                if event["act"] == act {
                    return event;
                }
            }
        }

        let (state, url, task) = network().await;
        let mut account = state.create_or_get_guest("formation-wire", &Default::default());
        account.has_char = true;
        account.appearance = json!({"name":"FormationWire","gender":"male"});
        account.save["realm"] = json!("truc_co_1");
        account.save["stones"] = json!(100);
        account.save["bag"]["tran_ban_tu_linh"] = json!(1);
        account.x = 272.0;
        account.y = 848.0;
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(
            packet(&mut client, "welcome").await["features"]["formation"],
            1
        );
        packet(&mut client, "snap2").await;
        let room = state.get_or_create_room("tan_vien", 1);
        let before_mp = room.read().await.players[&account.user_id].mp;
        let mut request = json!({"op":"formation","act":"begin","protocol":1,"ep":2,
            "requestId":"formation-live-1","defId":"tu_linh","upkeepBudget":15});
        client
            .send(ClientMessage::Text(request.to_string()))
            .await
            .unwrap();
        assert_eq!(
            formation_event(&mut client, "deny").await["why"],
            "commit_failed"
        );
        {
            let room = room.read().await;
            assert!(room.formations.is_empty());
            assert_eq!(room.players[&account.user_id].save["stones"], 100);
            assert_eq!(room.players[&account.user_id].mp, before_mp);
        }
        request["ep"] = json!(1);
        client
            .send(ClientMessage::Text(request.to_string()))
            .await
            .unwrap();
        let active = formation_event(&mut client, "active").await;
        assert_eq!(active["ownerId"], account.user_id);
        assert_eq!(active["defId"], "tu_linh");
        assert_eq!(active["ep"], 1);
        let formation_id = active["formationId"].clone();
        client
            .send(ClientMessage::Text(request.to_string()))
            .await
            .unwrap();
        assert_eq!(
            formation_event(&mut client, "active").await["formationId"],
            formation_id
        );
        {
            let room = room.read().await;
            let player = &room.players[&account.user_id];
            assert_eq!(room.formations.len(), 1);
            assert_eq!(player.save["stones"], 97);
            assert_eq!(player.mp, before_mp - 10.0);
            assert_eq!(player.save["bag"]["tran_ban_tu_linh"], 1);
        }
        let disk: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        let saved = &disk
            .iter()
            .find(|a| a.user_id == account.user_id)
            .unwrap()
            .save;
        assert_eq!(saved["stones"], 97);
        assert_eq!(saved["_serverRuntime"]["mp"], before_mp - 10.0);
        client.close(None).await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            while state.active_sessions.contains_key(&account.user_id) {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        assert!(room.read().await.formations.is_empty());
        let (mut next, _) = connect_async(&url).await.unwrap();
        next.send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
        packet(&mut next, "snap2").await;
        {
            let room = room.read().await;
            let player = &room.players[&account.user_id];
            assert_eq!(player.save["stones"], 97);
            assert_eq!(player.mp, before_mp - 10.0);
            assert!(player.skill_ready_at["_formation_tu_linh"] > AppState::now_ms());
            assert!(room.formations.is_empty());
        }
        next.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_medal_shop_preserves_request_id_across_new_rids_and_persists_exact_exchange() {
        let (state, url, task) = network().await;
        let mut account = state.create_or_get_guest("medal-shop", &Default::default());
        account.has_char = true;
        account.appearance = json!({"name":"MedalShop","gender":"male"});
        account.save["bag"] = json!({"chien_huan":6});
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "snap2").await;
        let row = state.world_data["LamLang"]["TIEM"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == "phu_thanh_tam")
            .unwrap();
        for (rid, request_id, expected_medals, expected_items) in [
            (1, "shop-once", 3, 1),
            (2, "shop-once", 3, 1),
            (3, "shop-twice", 0, 2),
        ] {
            client.send(ClientMessage::Text(json!({"op":"cmd","cmd":"lamlang.doi",
                "ma":row["ma"],"requestId":request_id,"rid":rid,"gia":0,"n":999,"itemId":"linh_thach"}).to_string())).await.unwrap();
            let ack = packet(&mut client, "ack").await;
            assert_eq!(ack["rid"], rid);
            assert_eq!(ack["ok"], true, "{ack}");
            assert_eq!(ack["chienHuan"], expected_medals);
            let disk: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
            let saved = &disk
                .iter()
                .find(|a| a.user_id == account.user_id)
                .unwrap()
                .save;
            assert_eq!(combat::bag_item_count(saved, "chien_huan"), expected_medals);
            assert_eq!(
                combat::bag_item_count(saved, "phu_thanh_tam"),
                expected_items
            );
        }
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_login_backfills_known_legacy_book_markers_before_initial_state() {
        let (state, url, task) = network().await;
        let mut account = state.create_or_get_guest("legacy-books", &Default::default());
        account.has_char = true;
        account.appearance = json!({"name":"LegacyBooks","gender":"male"});
        account.save["flags"]["learned_bi_tich_loi_chuong"] = json!(true);
        account.save["flags"]["learned_not_a_book"] = json!(true);
        let before_bag = account.save["bag"].clone();
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "welcome").await;
        let initial = packet(&mut client, "state").await;
        assert_eq!(initial["reason"], "init");
        assert_eq!(initial["save"]["flags"]["linhNgo"]["bi_tich_loi_chuong"], 1);
        assert!(initial["save"]["flags"]["linhNgo"]
            .get("not_a_book")
            .is_none());
        assert_eq!(initial["save"]["bag"], before_bag);
        let disk: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        let saved = &disk
            .iter()
            .find(|a| a.user_id == account.user_id)
            .unwrap()
            .save;
        assert_eq!(saved["flags"]["linhNgo"]["bi_tich_loi_chuong"], 1);
        assert_eq!(saved["bag"], before_bag);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_inventory_receipts_replay_once_and_reset_only_on_new_server_session() {
        let (state, url, task) = network().await;
        let mut account = state.create_or_get_guest("inventory-replay", &Default::default());
        account.has_char = true;
        account.appearance = json!({"name":"InventoryReplay","gender":"male"});
        account.save["realm"] = json!("luyen_khi_1");
        account.save["bag"] = json!({"thiet_kiem":3,"tay_niem_phu":3,"hop_qua_tan_thu":3});
        account.save["bound"] = json!({"thiet_kiem":3});
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "snap2").await;
        for (rid, cmd, item) in [
            (11, "item.tayNiem", "thiet_kiem"),
            (12, "hop.mo", "hop_qua_tan_thu"),
        ] {
            let request = json!({"op":"cmd","cmd":cmd,"itemId":item,"rid":rid});
            client
                .send(ClientMessage::Text(request.to_string()))
                .await
                .unwrap();
            let response = packet(&mut client, "ack").await;
            assert_eq!(response["rid"], rid);
            assert_eq!(response["ok"], true, "{response}");
            let after = state.accounts.get(&account.user_id).unwrap().save.clone();
            let mut replay = request;
            replay["_serverSession"] = json!("forged-session");
            client
                .send(ClientMessage::Text(replay.to_string()))
                .await
                .unwrap();
            assert_eq!(packet(&mut client, "ack").await, response);
            assert_eq!(
                state.accounts.get(&account.user_id).unwrap().save["bag"],
                after["bag"]
            );
            assert_eq!(
                state.accounts.get(&account.user_id).unwrap().save["bound"],
                after["bound"]
            );
            let disk: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
            let saved = &disk
                .iter()
                .find(|a| a.user_id == account.user_id)
                .unwrap()
                .save;
            assert_eq!(saved["bag"], after["bag"]);
        }
        assert_eq!(
            state.accounts.get(&account.user_id).unwrap().save["bag"]["tay_niem_phu"],
            2
        );
        assert_eq!(
            state.accounts.get(&account.user_id).unwrap().save["bag"]["hop_qua_tan_thu"],
            2
        );
        assert_eq!(
            state.accounts.get(&account.user_id).unwrap().save["bag"]["manh_yeu_dan_cap_3"],
            1
        );
        client.close(None).await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            while state.active_sessions.contains_key(&account.user_id) {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        let (mut next, _) = connect_async(&url).await.unwrap();
        next.send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
        packet(&mut next, "snap2").await;
        next.send(ClientMessage::Text(
            json!({"op":"cmd","cmd":"item.tayNiem","itemId":"thiet_kiem","rid":11}).to_string(),
        ))
        .await
        .unwrap();
        assert_eq!(packet(&mut next, "ack").await["ok"], true);
        assert_eq!(
            state.accounts.get(&account.user_id).unwrap().save["bag"]["tay_niem_phu"],
            1
        );
        next.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_login_clears_stale_sect_task_tracker_without_membership() {
        let (state, url, task) = network().await;
        let mut account =
            state.create_or_get_guest("former-member", &crate::config::ServerConfig::default());
        account.has_char = true;
        account.appearance =
            json!({"name":"FormerMember","gender":"male","outfit":"nam_luyen_khi_thanh_van"});
        account.save["flags"]["sect_nv"] = json!({
            "ngay":"2026-11-27","xong":{},
            "dang":{"id":"don_cui_linh_moc","sectId":"former-sect","co":5}
        });
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "welcome").await["hasChar"], true);
        let membership = packet(&mut client, "sect").await;
        assert_eq!(membership["act"], "state");
        assert!(membership["tong"].is_null());
        let tracker = packet(&mut client, "sect").await;
        assert_eq!(tracker["act"], "nv");
        assert_eq!(tracker["nv"]["coTong"], false);
        assert!(tracker["nv"]["dang"].is_null());
        packet(&mut client, "snap2").await;
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_socket_rejects_username_spoof_and_duplicate_account_session() {
        let (state, url, task) = network().await;
        let acc = state.create_or_get_guest("victim", &crate::config::ServerConfig::default());
        let (mut first, _) = connect_async(&url).await.unwrap();
        first
            .send(ClientMessage::Text(
                json!({"op":"hello","token":"guest","name":acc.username}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut first, "err").await["code"], "auth");
        assert!(state.active_sessions.is_empty());
        first
            .send(ClientMessage::Text(
                json!({"op":"hello","token":acc.token}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut first, "welcome").await["selfId"], acc.user_id);
        let (mut second, _) = connect_async(&url).await.unwrap();
        second
            .send(ClientMessage::Text(
                json!({"op":"hello","token":acc.token}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut second, "err").await["code"], "session");
        first.close(None).await.unwrap();
        second.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn live_socket_character_and_reward_replays_cannot_mutate_progress() {
        let (state, url, task) = network().await;
        let acc = state.create_or_get_guest("player", &crate::config::ServerConfig::default());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":acc.token}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "welcome").await["hasChar"], false);
        client.send(ClientMessage::Text(json!({"op":"create_char","appearance":{"name":"TestChar","gender":"male","outfit":"nam_luyen_khi_thanh_van"}}).to_string())).await.unwrap();
        packet(&mut client, "snap2").await;
        let before = state.accounts.get(&acc.user_id).unwrap().save.clone();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":acc.token}).to_string(),
            ))
            .await
            .unwrap();
        client.send(ClientMessage::Text(json!({"op":"create_char","appearance":{"name":"Changed","gender":"male","outfit":"nam_luyen_khi_thanh_van"}}).to_string())).await.unwrap();
        packet(&mut client, "err").await;
        for (rid, cmd) in ["quest.turnIn", "cave.chest", "seed.complete"]
            .iter()
            .enumerate()
        {
            client
                .send(ClientMessage::Text(
                    json!({"op":"cmd","rid":rid,"cmd":cmd}).to_string(),
                ))
                .await
                .unwrap();
            let reply = packet(&mut client, "ack").await;
            assert_eq!(reply["ok"], false, "{}", cmd);
        }
        let locked = state.accounts.get(&acc.user_id).unwrap();
        assert_eq!(locked.appearance["name"], "TestChar");
        assert_eq!(locked.save["stones"], before["stones"]);
        assert_eq!(locked.save["bag"], before["bag"]);
        assert_eq!(locked.save["stage"], before["stage"]);
        drop(locked);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn shutdown_drains_idle_sockets_and_persists_latest_live_progress() {
        let (state, url, task) = network().await;
        let acc = state.create_or_get_guest("shutdown", &crate::config::ServerConfig::default());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":acc.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "welcome").await;
        client.send(ClientMessage::Text(json!({"op":"create_char","appearance":{"name":"TestQuit","gender":"male","outfit":"nam_luyen_khi_thanh_van"}}).to_string())).await.unwrap();
        packet(&mut client, "snap2").await;
        let room = state.get_or_create_room("tan_vien", 1);
        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&acc.user_id).unwrap();
            player.save["exp"] = json!(4321);
            player.hp = 13.0;
            player.x = 350.0;
        }
        state.begin_shutdown();
        tokio::time::timeout(std::time::Duration::from_secs(3), state.wait_for_sessions())
            .await
            .unwrap();
        assert!(state.online_users.is_empty());
        assert!(room.read().await.players.is_empty());
        let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        assert_eq!(saved[0].save["exp"], 4321);
        assert_eq!(saved[0].save["_serverRuntime"]["hp"], 13.0);
        assert_eq!(saved[0].x, 350.0);
        task.abort();
    }

    #[tokio::test]
    async fn home_revive_keeps_current_progress_mana_and_skill_cooldowns() {
        let (state, url, task) = network().await;
        let mut acc = state.create_or_get_guest("revive", &crate::config::ServerConfig::default());
        acc.has_char = true;
        acc.map_id = "thanh_truc_lam".into();
        acc.save["realm"] = json!("luyen_khi_1");
        state.accounts.insert(acc.user_id.clone(), acc.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":acc.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "snap2").await;
        let room = state.get_or_create_room("thanh_truc_lam", 1);
        let ready_at = AppState::now_ms() + 30_000;
        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&acc.user_id).unwrap();
            player.save["exp"] = json!(6789);
            player.save["bag"]["tu_khi_dan"] = json!(8);
            player.hp = 0.0;
            player.mp = 7.0;
            player.downed = true;
            player.downed_until_ms = AppState::now_ms() + 60_000;
            player.skill_ready_at.insert("loi_chuong".into(), ready_at);
        }
        client
            .send(ClientMessage::Text(
                // This is the packet emitted by the active UI command adapter.
                json!({"op":"cmd","cmd":"revive","mode":"home","rid":151}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "map").await["mapId"], "tan_vien");
        packet(&mut client, "revived").await;
        assert_eq!(
            packet(&mut client, "ack").await,
            json!({"op":"ack","ok":true,"mode":"home","rid":151})
        );
        let home = state.get_or_create_room("tan_vien", 1);
        {
            let home = home.read().await;
            let player = &home.players[&acc.user_id];
            assert_eq!(player.save["exp"], 6789);
            assert_eq!(player.save["bag"]["tu_khi_dan"], 8);
            assert_eq!(player.mp, 7.0);
            assert_eq!(player.skill_ready_at["loi_chuong"], ready_at);
            assert!(!player.downed);
            assert_eq!(player.hp, player.hp_max * combat::DOWNED_HOME_HP);
        }
        assert!(room.read().await.players.is_empty());
        let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        assert_eq!(saved[0].map_id, "tan_vien");
        assert_eq!(saved[0].save["_serverRuntime"]["downed"], false);
        assert_eq!(saved[0].save["_serverRuntime"]["downedUntil"], 0);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn wrapped_revive_rejects_alive_invalid_mode_and_exhausted_spot_without_mutation() {
        let (state, url, task) = network().await;
        let mut account =
            state.create_or_get_guest("revive-fail", &crate::config::ServerConfig::default());
        account.has_char = true;
        account.map_id = "thanh_truc_lam".into();
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "snap2").await;
        let room = state.get_or_create_room("thanh_truc_lam", 1);
        let before = {
            let mut room = room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            player.hp = 17.0;
            player.mp = 3.0;
            player.x = 400.0;
            player.y = 500.0;
            player.save["exp"] = json!(123);
            player.persisted_save()
        };
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"revive","mode":"home","rid":101}).to_string(),
            ))
            .await
            .unwrap();
        rejected_revive(&mut client, 101, "not_downed").await;
        assert_eq!(
            room.read().await.players[&account.user_id].persisted_save(),
            before
        );

        let before = {
            let mut room = room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            player.hp = 0.0;
            player.downed = true;
            player.downed_until_ms = AppState::now_ms() + 60_000;
            player.persisted_save()
        };
        for (index, mode) in [json!("bogus"), json!(42), Value::Null]
            .into_iter()
            .enumerate()
        {
            let rid = 102 + index as u64;
            client
                .send(ClientMessage::Text(
                    json!({"op":"cmd","cmd":"revive","mode":mode,"rid":rid}).to_string(),
                ))
                .await
                .unwrap();
            rejected_revive(&mut client, rid, "revive_mode").await;
            assert_eq!(
                room.read().await.players[&account.user_id].persisted_save(),
                before
            );
        }
        let before = {
            let mut room = room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            player.revives_used = combat::DOWNED_MAX_REVIVES;
            player.persisted_save()
        };
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"revive","mode":"spot","rid":105}).to_string(),
            ))
            .await
            .unwrap();
        rejected_revive(&mut client, 105, "het_luot").await;
        {
            let room = room.read().await;
            let player = &room.players[&account.user_id];
            assert_eq!(player.persisted_save(), before);
            assert_eq!((player.x, player.y, player.map_epoch), (400.0, 500.0, 1));
            assert_eq!(player.map_id, "thanh_truc_lam");
        }
        client.close(None).await.unwrap();
        task.abort();
    }

    #[tokio::test]
    async fn spot_revive_acknowledges_once_and_raw_revive_keeps_existing_events() {
        let (state, url, task) = network().await;
        let mut account =
            state.create_or_get_guest("revive-spot", &crate::config::ServerConfig::default());
        account.has_char = true;
        account.map_id = "tan_vien".into();
        account.save["realm"] = json!("luyen_khi_1");
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (mut client, _) = connect_async(&url).await.unwrap();
        client
            .send(ClientMessage::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "snap2").await;
        let room = state.get_or_create_room("tan_vien", 1);
        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            player.hp = 0.0;
            player.mp = 7.0;
            player.x = 400.0;
            player.y = 500.0;
            player.downed = true;
            player.downed_until_ms = AppState::now_ms() + 60_000;
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"revive","mode":"spot","rid":201}).to_string(),
            ))
            .await
            .unwrap();
        let revived = packet(&mut client, "revived").await;
        assert_eq!(revived["x"], 400);
        assert_eq!(revived["y"], 500);
        assert_eq!(revived["ep"], 1);
        assert_eq!(
            packet(&mut client, "ack").await,
            json!({"op":"ack","ok":true,"mode":"spot","rid":201})
        );
        let before = {
            let room = room.read().await;
            let player = &room.players[&account.user_id];
            assert!(!player.downed);
            assert_eq!(player.revives_used, 1);
            assert_eq!(player.hp, player.hp_max * combat::DOWNED_ONSPOT_HP);
            assert_eq!(player.mp, 7.0);
            player.persisted_save()
        };
        let saved: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        assert_eq!(saved[0].save["_serverRuntime"]["downed"], false);
        assert_eq!(saved[0].save["_serverRuntime"]["revivesUsed"], 1);
        client
            .send(ClientMessage::Text(
                json!({"op":"cmd","cmd":"revive","mode":"spot","rid":201}).to_string(),
            ))
            .await
            .unwrap();
        rejected_revive(&mut client, 201, "not_downed").await;
        assert_eq!(
            room.read().await.players[&account.user_id].persisted_save(),
            before
        );

        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            player.hp = 0.0;
            player.downed = true;
            player.downed_until_ms = AppState::now_ms() + 60_000;
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"revive","mode":"home","rid":202}).to_string(),
            ))
            .await
            .unwrap();
        let events = raw_revive_has_no_ack(&mut client, 202).await;
        assert_eq!(
            events
                .iter()
                .filter(|event| event["op"] == "revived")
                .count(),
            1
        );
        assert!(!events.iter().any(|event| event["op"] == "map"));
        {
            let mut room = room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            assert!(!player.downed);
            assert_eq!(player.hp, player.hp_max * combat::DOWNED_HOME_HP);
            assert_eq!(player.map_epoch, 1);
            assert_eq!(player.mp, 7.0);
            player.hp = 0.0;
            player.downed = true;
            player.downed_until_ms = AppState::now_ms() + 60_000;
            player.revives_used = combat::DOWNED_MAX_REVIVES;
        }
        client
            .send(ClientMessage::Text(
                json!({"op":"revive","mode":"spot","rid":203}).to_string(),
            ))
            .await
            .unwrap();
        let events = raw_revive_has_no_ack(&mut client, 203).await;
        assert_eq!(
            events.iter().find(|event| event["op"] == "err").unwrap()["code"],
            "het_luot"
        );
        assert!(!events.iter().any(|event| event["op"] == "revived"));
        assert!(room.read().await.players[&account.user_id].downed);
        client.close(None).await.unwrap();
        task.abort();
    }

    #[test]
    fn websocket_identity_requires_current_token_not_username() {
        let state = test_support::state();
        let acc = state.create_or_get_guest("Victim", &crate::config::ServerConfig::default());
        assert!(authenticated_account(&state, "").is_none());
        assert!(authenticated_account(&state, "Victim").is_none());
        assert_eq!(
            authenticated_account(&state, &acc.token).unwrap().user_id,
            acc.user_id
        );
        state.accounts.get_mut(&acc.user_id).unwrap().token = "rotated".into();
        assert!(authenticated_account(&state, &acc.token).is_none());
    }

    #[test]
    fn duplicate_sessions_and_username_guest_takeover_are_rejected() {
        let state = test_support::state();
        assert!(claim_session(&state, "account", "first"));
        assert!(!claim_session(&state, "account", "second"));
        let a = state.create_or_get_guest("same_name", &crate::config::ServerConfig::default());
        let b = state.create_or_get_guest("same_name", &crate::config::ServerConfig::default());
        assert_ne!(a.user_id, b.user_id);
    }

    #[test]
    fn map_transition_requires_adjacent_portal_and_proximity() {
        let state = test_support::state();
        assert!(portal_allowed(
            &state,
            "tan_vien",
            "thanh_truc_lam",
            240.0,
            944.0
        ));
        assert!(!portal_allowed(
            &state,
            "tan_vien",
            "thanh_truc_lam",
            272.0,
            100.0
        ));
        assert!(!portal_allowed(&state, "tan_vien", "tam_lo", 240.0, 944.0));
        assert!(!portal_allowed(&state, "tan_vien", "made_up", 240.0, 944.0));
    }

    #[tokio::test]
    async fn login_projects_owned_relics_and_clears_stale_companion_frames() {
        let state = test_support::state();
        let mut account = state.create_or_get_guest("companion-bootstrap", &Default::default());
        account.has_char = true;
        account.map_id = "tan_vien".into();
        account.save["realm"] = json!("truc_co_1");
        account.save["flags"]["dao"] = json!("ma");
        account.save["flags"]["honTuDong"] = json!(true);
        account.save["bag"]["hon_phien"] = json!(1);
        account.save["bag"]["am_hon"] = json!(3);
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (tx, mut rx) = mpsc::unbounded_channel();
        spawn_player_into_world(&state, &account, tx, 1, None)
            .await
            .unwrap();
        let mut packets = Vec::new();
        while let Ok(packet) = rx.try_recv() {
            packets.push(serde_json::from_str::<Value>(&packet).unwrap());
        }
        let relic = packets
            .iter()
            .find(|p| p["op"] == "hon" && p["act"] == "phien")
            .unwrap();
        assert_eq!(relic["dao"], "ma");
        assert_eq!(relic["phien"], 1);
        assert_eq!(relic["am"], 3);
        assert_eq!(relic["tuDong"], true);
        assert!(packets
            .iter()
            .any(|p| p["op"] == "hon" && p["act"] == "bay"));
        assert!(packets
            .iter()
            .any(|p| p["op"] == "khoiloi" && p["act"] == "bay" && p["l"] == json!([])));
        assert!(packets
            .iter()
            .any(|p| p["op"] == "khoiloi" && p["act"] == "phien" && p["tran"] == 2));
    }

    #[tokio::test]
    async fn reconnect_restores_vitals_and_cooldown_instead_of_refilling() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.hp = 15.0;
        p.mp = 0.0;
        p.skill_ready_at
            .insert("loi_chuong".into(), AppState::now_ms() + 5000);
        let acc = AccountRecord {
            user_id: p.id.clone(),
            username: p.name.clone(),
            email: String::new(),
            linked_email: None,
            linked_email_verified: false,
            recovery_code: None,
            password_hash: String::new(),
            token: "token".into(),
            guest: true,
            has_char: true,
            appearance: p.appearance.clone(),
            save: p.persisted_save(),
            map_id: p.map_id.clone(),
            khu: 1,
            x: p.x,
            y: p.y,
            dir: 0,
        };
        state.accounts.insert(acc.user_id.clone(), acc.clone());
        let (tx, _) = mpsc::unbounded_channel();
        let room = spawn_player_into_world(&state, &acc, tx, 1, None)
            .await
            .unwrap();
        let locked = room.read().await;
        assert_eq!(locked.players[&acc.user_id].hp, 15.0);
        assert_eq!(locked.players[&acc.user_id].mp, 0.0);
        assert!(locked.players[&acc.user_id].skill_ready_at["loi_chuong"] > AppState::now_ms());
    }

    #[tokio::test]
    async fn session_snapshot_keeps_offline_rewards_committed_after_initial_authentication() {
        let state = test_support::state();
        let mut account =
            state.create_or_get_guest("offline-reward-admission", &Default::default());
        account.has_char = true;
        account.map_id = "tan_vien".into();
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        state.try_save_accounts().unwrap();
        let stale = authenticated_account(&state, &account.token).unwrap();
        state
            .update_account_durable(&account.user_id, |stored| {
                stored.save["stones"] = json!(1234);
                stored.save["flags"]["svRankingPaid"] = json!({"boss":{"1":{"rank":1}}});
                stored.save["flags"]["svRankingEscrow"] =
                    json!({"version":1,"stones":0,"items":{"phu_kim_o":{"quantity":2,"bound":0}}});
                Ok(())
            })
            .unwrap();
        let admitted = state
            .claim_authenticated_session_snapshot(&stale.user_id, &stale.token, "fresh-session")
            .unwrap();
        assert_ne!(stale.save, admitted.save);
        assert_eq!(admitted.save["stones"], 1234);
        let (tx, _) = mpsc::unbounded_channel();
        let room = spawn_player_into_world(&state, &admitted, tx, 1, None)
            .await
            .unwrap();
        let online = room.read().await.players[&account.user_id].save.clone();
        assert_eq!(online["stones"], 1234);
        assert_eq!(
            online["flags"]["svRankingPaid"],
            admitted.save["flags"]["svRankingPaid"]
        );
        assert_eq!(
            online["flags"]["svRankingEscrow"],
            admitted.save["flags"]["svRankingEscrow"]
        );
        let restarted = test_support::restart(&state);
        let stored = restarted.accounts.get(&account.user_id).unwrap();
        assert_eq!(stored.save["stones"], 1234);
        assert_eq!(
            stored.save["flags"]["svRankingPaid"],
            online["flags"]["svRankingPaid"]
        );
        assert_eq!(
            stored.save["flags"]["svRankingEscrow"],
            online["flags"]["svRankingEscrow"]
        );
    }

    #[tokio::test]
    async fn spawn_storage_failure_emits_no_character_state_and_retry_commits() {
        let state = test_support::state();
        let account = state.create_or_get_guest("spawn-storage", &Default::default());
        let before = account.save.clone();
        let (tx, mut rx) = mpsc::unbounded_channel();
        test_support::fail_writes(&state, true);
        let failure = spawn_player_into_world(&state, &account, tx.clone(), 1, None).await;
        assert!(matches!(
            failure,
            Err(AccountCommitError::Storage {
                published: false,
                ..
            })
        ));
        assert!(rx.try_recv().is_err());
        assert!(!state.online_users.contains_key(&account.user_id));
        assert_eq!(state.accounts.get(&account.user_id).unwrap().save, before);
        test_support::fail_writes(&state, false);
        let room = spawn_player_into_world(&state, &account, tx, 1, None)
            .await
            .unwrap();
        assert!(room.read().await.players.contains_key(&account.user_id));
        assert!(rx.try_recv().is_ok());
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.accounts.get(&account.user_id).unwrap().save,
            room.read().await.players[&account.user_id].persisted_save()
        );
    }

    #[tokio::test]
    async fn disconnected_progress_is_retained_until_durable_before_next_session() {
        let state = test_support::state();
        let account = state.create_or_get_guest("disconnect-storage", &Default::default());
        let mut p = test_support::player(&state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id.clone();
        p.save = account.save.clone();
        p.save["stones"] = json!(1234);
        let room = state.get_or_create_room("tan_vien", 1);
        room.write().await.players.insert(p.id.clone(), p);
        formation::detach_disconnected_owner(&mut *room.write().await, &account.user_id).unwrap();
        test_support::fail_writes(&state, true);
        assert!(!flush_disconnected_player(&state, &account.user_id).await);
        assert!(room
            .read()
            .await
            .formation_disconnects
            .contains_key(&account.user_id));
        assert_eq!(
            state.accounts.get(&account.user_id).unwrap().save["stones"],
            account.save["stones"]
        );
        test_support::fail_writes(&state, false);
        assert!(flush_disconnected_player(&state, &account.user_id).await);
        assert!(room.read().await.formation_disconnects.is_empty());
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&account.user_id)
                .unwrap()
                .save["stones"],
            1234
        );
    }

    #[tokio::test]
    async fn khu_transfer_preserves_valid_positions_before_first_tile_center() {
        let state = test_support::state();
        let account = state.create_or_get_guest("edge-khu", &Default::default());
        let mut p = test_support::player(&state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id.clone();
        p.save = account.save.clone();
        p.x = 4.0;
        p.y = 5.0;
        p.revives_used = 2;
        let room = state.get_or_create_room("tan_vien", 1);
        room.write().await.players.insert(p.id.clone(), p);
        let (tx, _) = mpsc::unbounded_channel();
        let next = transfer_after_command(
            &state,
            &room,
            &account.user_id,
            &account.user_id,
            &json!({"map":"tan_vien","khu":2,"tx":0,"ty":0,"_preservePosition":true}),
            tx,
        )
        .await
        .unwrap()
        .unwrap();
        let next = next.room.read().await;
        let p = &next.players[&account.user_id];
        assert_eq!((p.x, p.y, p.khu), (4.0, 5.0, 2));
        assert_eq!(p.revives_used, 2, "same-map khu change keeps map quota");
        let saved = state.accounts.get(&account.user_id).unwrap();
        assert_eq!((saved.x, saved.y, saved.khu), (4.0, 5.0, 2));
    }

    #[tokio::test]
    async fn map_transfer_resets_spot_revive_quota() {
        let state = test_support::state();
        let mut account = state.create_or_get_guest("revive-map-transfer", &Default::default());
        account.has_char = true;
        account.map_id = "tan_vien".into();
        let id = account.user_id.clone();
        let mut p = test_support::player(&state);
        p.id = id.clone();
        p.user_id = id.clone();
        p.map_id = "tan_vien".into();
        p.save = account.save.clone();
        p.revives_used = 2;
        account.save = p.persisted_save();
        state.accounts.insert(id.clone(), account);
        let source = state.get_or_create_room("tan_vien", 1);
        source.write().await.players.insert(id.clone(), p);
        let (tx, _) = mpsc::unbounded_channel();

        let destination = transfer_after_command(
            &state,
            &source,
            &id,
            &id,
            &json!({"map":"duoc_vien","khu":1,"tx":4,"ty":4}),
            tx,
        )
        .await
        .unwrap()
        .unwrap()
        .room;

        let room = destination.read().await;
        assert_eq!(room.map_id, "duoc_vien");
        assert_eq!(room.players[&id].revives_used, 0);
        assert_eq!(
            state.accounts.get(&id).unwrap().save["_serverRuntime"]["revivesUsed"],
            0
        );
    }

    #[tokio::test]
    async fn reconnect_upgrades_legacy_weapon_flag_before_authoritative_state() {
        let state = test_support::state();
        let mut account = state.create_or_get_guest("weapon-flag-migration", &Default::default());
        account.has_char = true;
        account.map_id = "tan_vien".into();
        account.save["flags"]["sv_binh_khi"] = json!("thiet_dao");
        let bag = account.save["bag"].clone();
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (tx, mut rx) = mpsc::unbounded_channel();
        let room = spawn_player_into_world(&state, &account, tx, 1, None)
            .await
            .unwrap();
        assert_eq!(
            room.read().await.players[&account.user_id].save["flags"]["dai_phu_binh_khi"],
            "thiet_dao"
        );
        let stored = test_support::restart(&state);
        let durable = stored.accounts.get(&account.user_id).unwrap();
        let saved = &durable.save;
        assert_eq!(saved["flags"]["dai_phu_binh_khi"], "thiet_dao");
        assert_eq!(saved["bag"], bag);
        let mut saw_initial = false;
        while let Ok(packet) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&packet).unwrap();
            if packet["op"] == "state" && packet["reason"] == "init" {
                assert_eq!(packet["save"]["flags"]["dai_phu_binh_khi"], "thiet_dao");
                saw_initial = true;
            }
        }
        assert!(saw_initial);
    }

    #[tokio::test]
    async fn reconnect_restores_spot_revive_quota_without_resetting_it() {
        let state = test_support::state();
        let mut account = state.create_or_get_guest("revive-reconnect", &Default::default());
        account.has_char = true;
        account.map_id = "tan_vien".into();
        account.save["_serverRuntime"] = json!({"revivesUsed":2});
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let (tx, _) = mpsc::unbounded_channel();

        let room = spawn_player_into_world(&state, &account, tx, 1, None)
            .await
            .unwrap();
        assert_eq!(room.read().await.players[&account.user_id].revives_used, 2);
    }
}

/// Resolve permission recovery once, before a transfer's durable boundary.
/// Registry locks precede room locks, including during login recovery.
async fn resolve_world_entry(state: &Arc<AppState>, player: &mut OnlinePlayer) {
    let now = AppState::now_ms();
    if player.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now {
        player.map_id = state.world_data["HacThi"]["MAP_LAO"]
            .as_str()
            .unwrap_or("bat_quai_thach_phan")
            .into();
        player.x = state.world_data["HacThi"]["O_LAO"]["tx"]
            .as_f64()
            .unwrap_or(51.0)
            * 32.0
            + 16.0;
        player.y = state.world_data["HacThi"]["O_LAO"]["ty"]
            .as_f64()
            .unwrap_or(11.0)
            * 32.0
            + 16.0;
    }
    if social_competitions::territory_khu_count(&player.map_id) == 40
        && social_competitions::territory_entry_error(
            state,
            player,
            &player.map_id,
            player.khu,
            now,
        )
        .await
        .is_some()
    {
        if let Some(suggested) =
            social_competitions::territory_suggested_khu(state, player, now).await
        {
            player.khu = suggested;
        } else {
            player.map_id = "tan_vien".into();
            player.khu = 1;
        }
        if let Some(spawn) = state
            .find_map_def(&player.map_id)
            .and_then(|map| map.get("spawn").cloned())
        {
            player.x = spawn["tx"].as_f64().unwrap_or(8.0) * 32.0 + 16.0;
            player.y = spawn["ty"].as_f64().unwrap_or(26.0) * 32.0 + 16.0;
        }
    }
    social_activities::recover_activity_save(state, &mut player.save, &player.id, now);
    if social_activities::activity_entry_error(&player.save, &player.map_id, player.khu, now)
        .is_some()
    {
        player.map_id = "tan_vien".into();
        player.khu = 1;
        let spawn = state
            .find_map_def(&player.map_id)
            .and_then(|map| map.get("spawn").cloned())
            .unwrap_or(json!({"tx":8,"ty":26}));
        player.x = spawn["tx"].as_f64().unwrap_or(8.0) * 32.0 + 16.0;
        player.y = spawn["ty"].as_f64().unwrap_or(26.0) * 32.0 + 16.0;
    }
}

async fn spawn_player_into_world(
    state: &Arc<AppState>,
    acc: &AccountRecord,
    tx: mpsc::UnboundedSender<String>,
    map_epoch: u32,
    previous: Option<OnlinePlayer>,
) -> Result<Arc<RwLock<MapRoom>>, AccountCommitError> {
    spawn_player_into_world_reserved(state, acc, tx, map_epoch, previous, None).await
}

async fn spawn_player_into_world_reserved(
    state: &Arc<AppState>,
    acc: &AccountRecord,
    tx: mpsc::UnboundedSender<String>,
    map_epoch: u32,
    previous: Option<OnlinePlayer>,
    admission: Option<room_admission::Reservation>,
) -> Result<Arc<RwLock<MapRoom>>, AccountCommitError> {
    let source_map_id = previous.as_ref().map(|player| player.map_id.clone());
    let (initialization_tx, mut initialization_packets) = mpsc::unbounded_channel();
    let jailed = admission.is_none()
        && acc.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > AppState::now_ms();
    let mut map_id = if jailed {
        state.world_data["HacThi"]["MAP_LAO"]
            .as_str()
            .unwrap_or("bat_quai_thach_phan")
            .to_owned()
    } else if acc.map_id.is_empty() {
        "tan_vien".to_string()
    } else {
        acc.map_id.clone()
    };
    let mut khu = acc.khu.max(1);

    let realm_id = acc
        .save
        .get("realm")
        .and_then(|v| v.as_str())
        .unwrap_or("pham_nhan")
        .to_string();
    let rs = get_realm_stats(&realm_id);
    let char_name = acc
        .appearance
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&acc.username)
        .to_string();

    let mut online_p = OnlinePlayer {
        id: acc.user_id.clone(),
        user_id: acc.user_id.clone(),
        name: char_name,
        map_id: map_id.clone(),
        khu,
        map_epoch,
        x: if jailed {
            state.world_data["HacThi"]["O_LAO"]["tx"]
                .as_f64()
                .unwrap_or(51.0)
                * 32.0
                + 16.0
        } else {
            acc.x
        },
        y: if jailed {
            state.world_data["HacThi"]["O_LAO"]["ty"]
                .as_f64()
                .unwrap_or(11.0)
                * 32.0
                + 16.0
        } else {
            acc.y
        },
        dir: acc.dir,
        state: "idle".to_string(),
        pose: None,
        fly: 0,
        hp: rs.hp_max,
        hp_max: rs.hp_max,
        mp: rs.mp_max,
        mp_max: rs.mp_max,
        sp: rs.sp_max,
        sp_max: rs.sp_max,
        bp: rs.bp_max,
        bp_max: rs.bp_max,
        atk: rs.base_atk,
        skill_power: rs.skill_power,
        downed: false,
        downed_until_ms: 0,
        revives_used: 0,
        invuln_until_ms: 0,
        skill_ready_at: std::collections::HashMap::new(),
        meditating: false,
        do_sat: false,
        do_sat_until_ms: 0,
        co_chien: String::new(),
        sect_id: None,
        sect_name: None,
        danh_hieu: None,
        party_id: None,
        duel_target_id: None,
        appearance: appearance::public(state, acc),
        save: acc.save.clone(),
        state_q: 1,
        last_combat_ms: 0,
        tx: initialization_tx,
    };

    inventory::normalize_quest_flags(&mut online_p.save);
    online_p.recompute_vitals(state.game_data.get("ITEMS").unwrap_or(&json!({})));
    online_p.hp = online_p.hp_max;
    online_p.mp = online_p.mp_max;
    online_p.sp = online_p.sp_max;
    online_p.bp = online_p.bp_max;
    if previous.is_none() {
        if let Some(runtime) = acc.save.get("_serverRuntime") {
            online_p.hp = runtime
                .get("hp")
                .and_then(Value::as_f64)
                .unwrap_or(online_p.hp_max)
                .clamp(0.0, online_p.hp_max);
            online_p.mp = runtime
                .get("mp")
                .and_then(Value::as_f64)
                .unwrap_or(online_p.mp_max)
                .clamp(0.0, online_p.mp_max);
            online_p.sp = runtime
                .get("sp")
                .and_then(Value::as_f64)
                .unwrap_or(online_p.sp_max)
                .clamp(0.0, online_p.sp_max);
            online_p.bp = runtime
                .get("bp")
                .and_then(Value::as_f64)
                .unwrap_or(online_p.bp_max)
                .clamp(0.0, online_p.bp_max);
            online_p.downed = runtime
                .get("downed")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            online_p.downed_until_ms = runtime
                .get("downedUntil")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            online_p.revives_used = runtime
                .get("revivesUsed")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(u32::MAX as u64) as u32;
            online_p.last_combat_ms = runtime
                .get("lastCombat")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            online_p.invuln_until_ms = runtime
                .get("invulnUntil")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            online_p.do_sat_until_ms = runtime
                .get("doSatUntil")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            online_p.do_sat = runtime.get("doSat").and_then(Value::as_bool) == Some(true)
                && online_p.do_sat_until_ms > AppState::now_ms();
            online_p.co_chien = runtime
                .get("coChien")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if let Some(cooldowns) = runtime.get("skillReadyAt").and_then(Value::as_object) {
                for (id, ready) in cooldowns {
                    if let Some(ready) = ready.as_i64() {
                        online_p.skill_ready_at.insert(id.clone(), ready);
                    }
                }
            }
        }
    }
    if let Some(previous) = previous {
        online_p.hp = previous.hp.min(online_p.hp_max);
        online_p.mp = previous.mp.min(online_p.mp_max);
        online_p.sp = previous.sp.min(online_p.sp_max);
        online_p.bp = previous.bp.min(online_p.bp_max);
        online_p.skill_ready_at = previous.skill_ready_at;
        online_p.revives_used = previous.revives_used;
        online_p.invuln_until_ms = previous.invuln_until_ms;
        online_p.last_combat_ms = previous.last_combat_ms;
        online_p.downed = previous.downed;
        online_p.downed_until_ms = previous.downed_until_ms;
        online_p.do_sat = previous.do_sat;
        online_p.do_sat_until_ms = previous.do_sat_until_ms;
        online_p.co_chien = previous.co_chien;
        online_p.sect_id = previous.sect_id;
        online_p.sect_name = previous.sect_name;
        online_p.state_q = previous.state_q;
        online_p.party_id = previous.party_id;
        online_p.duel_target_id = previous.duel_target_id;
    }
    cultivation::normalize_learned_books(state, &mut online_p.save);
    // Membership is persisted in the authoritative sect roster, not client appearance/save flags.
    online_p.danh_hieu = social_activities::active_title(state, &online_p.save, AppState::now_ms());
    social_activities::tick_player(state, &mut online_p, AppState::now_ms());
    online_p
        .save
        .as_object_mut()
        .map(|s| s.remove("svStuckRecovery"));
    if let Some((sid, name)) = state
        .sects
        .iter()
        .find(|sect| {
            sect.thanh_vien
                .iter()
                .any(|m| m.get("id").and_then(Value::as_str) == Some(acc.user_id.as_str()))
        })
        .map(|sect| (sect.id.clone(), sect.ten.clone()))
    {
        online_p.sect_id = Some(sid);
        online_p.sect_name = Some(name);
    }

    if admission.is_none() {
        resolve_world_entry(state, &mut online_p).await;
        map_id = online_p.map_id.clone();
        khu = online_p.khu;
    }
    // Spot-revive quotas are map-local: keep them across reconnects and khu
    // changes, but start a fresh quota after an actual map change.
    if source_map_id
        .as_deref()
        .is_some_and(|source| source != map_id.as_str())
    {
        online_p.revives_used = 0;
    }
    let room_arc = state.get_or_create_room(&map_id, khu);
    // A transfer carries its precommit approval; login resolves admission here.
    // Do not reroute an approved transfer after its location/fee has committed.
    // The guard is cancellation-safe even across storage I/O.
    let _admission = match admission {
        Some(admission) if admission.matches(&room_arc) => admission,
        _ => room_admission::reserve(state, &room_arc, &online_p.id).await?,
    };
    state
        .transact_player_state(&mut online_p, |_| (json!({"ok":true}), true))
        .map_err(|error| AccountCommitError::Storage {
            published: error.published,
            error: error.to_string(),
        })?;
    online_p.tx = tx.clone();
    while let Ok(packet) = initialization_packets.try_recv() {
        let _ = tx.send(packet);
    }
    // 1. Send cs (realm & combat numbers)
    let lc = online_p.save.get("linhCan").and_then(|v| v.as_str());
    let cs_pkt = build_cs_packet(&realm_id, lc);
    let _ = tx.send(cs_pkt.to_string());

    // 2. Send state (full progress save)
    let _ = tx.send(
        json!({
            "op": "state",
            "save": social_activities::save_for_client(&online_p.save),
            "reason": "init",
            "q": online_p.state_q
        })
        .to_string(),
    );

    let sect_view = online_p
        .sect_id
        .as_ref()
        .and_then(|id| state.sects.get(id))
        .map(|sect| crate::systems::social_activities::sect_packet(state, &sect, &online_p.id))
        .unwrap_or(Value::Null);
    let _ = tx.send(json!({"op":"sect","act":"state","tong":sect_view}).to_string());
    for invite in crate::systems::social_activities::sect_invites(state, &online_p.id) {
        let _ = tx.send(invite.to_string());
    }
    let nv = crate::systems::social_activities::sect_task_state(state, &online_p);
    let _ = tx.send(json!({"op":"sect","act":"nv","nv":nv}).to_string());
    for packet in social_activities::survey_packets(state, &online_p, AppState::now_ms()) {
        let _ = tx.send(packet.to_string());
    }

    // 3. Insert into room & send map + you + hon + snap2
    {
        let mut room = room_arc.write().await;
        let world_player = social_activities::tam_ma_world_player(&room, &online_p);
        let join_pkt = json!({
            "op": "join",
            "id": online_p.id,
            "name": world_player["name"],
            "cfg": world_player["cfg"],
            "pos": {
                "x": online_p.x.round() as i32,
                "y": online_p.y.round() as i32,
                "dir": online_p.dir,
                "st": online_p.state
            }
        });
        let join_wire = join_pkt.to_string();
        let join_now = AppState::now_ms();
        for viewer in room.players.values().filter(|viewer| {
            social_activities::tam_ma_visible_to(state, &room, &viewer.id, &online_p, join_now)
        }) {
            let _ = viewer.tx.send(join_wire.clone());
        }

        room.formation_disconnects.remove(&online_p.id);
        room.players.insert(online_p.id.clone(), online_p.clone());
        room.snapshot_cache.force_full();
        formation::restore_owner(&state, &mut room, &online_p.id, AppState::now_ms());
        social_competitions::arrive(state, &mut room, &online_p.id, AppState::now_ms());
        state
            .online_users
            .insert(online_p.id.clone(), (map_id.clone(), khu));

        let initial_players: Vec<Value> = room
            .players
            .values()
            .filter(|p| p.id != online_p.id)
            .filter(|p| {
                social_activities::tam_ma_visible_to(
                    state,
                    &room,
                    &online_p.id,
                    p,
                    AppState::now_ms(),
                )
            })
            .map(|p| {
                let snapshot = social_activities::tam_ma_world_player(&room, p);
                json!({
                    "id": p.id,
                    "name": snapshot["name"],
                    "cfg": snapshot["cfg"],
                    "pos": {
                        "x": p.x.round() as i32,
                        "y": p.y.round() as i32,
                        "dir": p.dir,
                        "st": p.state
                    }
                })
            })
            .collect();
        let initial_enemies =
            combat::world_enemies_for(state, &room, &online_p.id, AppState::now_ms());
        let initial_loot: Vec<Value> = room.loot.values().map(|l| l.to_json()).collect();

        let _ = tx.send(
            json!({
                "op": "map",
                "mapId": map_id,
                "khu": khu,
                "soKhu": social_competitions::territory_khu_count(&map_id),
                "ep": map_epoch,
                "hat": 1,
                "x": online_p.x.round() as i32,
                "y": online_p.y.round() as i32,
                "dir": online_p.dir,
                "p": initial_players,
                "e": initial_enemies,
                "l": initial_loot,
                "loot": initial_loot
            })
            .to_string(),
        );

        formation::send_initial_state(&state, &room, &online_p, AppState::now_ms());
        social_activities::hac_thi_sync(state, &online_p, join_now);
        let _ = tx.send(combat::puppet_snapshot(state, &room, &online_p.id, join_now).to_string());
        let _ = tx.send(combat::puppet_state_packet(state, &online_p, join_now).to_string());
        let _ =
            tx.send(combat::hon_swarm_snapshot(state, &room, &online_p.id, join_now).to_string());
        for frame in combat::doc_stack_snapshots(state, &room, &online_p.id, join_now) {
            let _ = tx.send(frame.to_string());
        }
        for frame in combat::doc_skill_snapshots(state, &room, &online_p.id, join_now) {
            let _ = tx.send(frame.to_string());
        }

        let _ = tx.send(
            json!({
                "op": "you",
                "x": online_p.x.round() as i32,
                "y": online_p.y.round() as i32,
                "hp": online_p.hp.round() as i32,
                "mp": online_p.mp.round() as i32,
                "sp": online_p.sp.round() as i32,
                "bp": online_p.bp.round() as i32,
                "dn": if online_p.downed { 1 } else { 0 },
                "ep": map_epoch
            })
            .to_string(),
        );

        let _ = tx.send(cultivation::hon::snapshot(state, &online_p).to_string());

        let pf =
            social_activities::world_players_for(state, &room, &online_p.id, AppState::now_ms());
        let ef = combat::world_enemies_for(state, &room, &online_p.id, AppState::now_ms());
        let _ = tx.send(
            json!({
                "op": "snap2",
                "full": true,
                "sq": room.snap_sq,
                "ep": map_epoch,
                "t": AppState::now_ms(),
                "pf": pf,
                "ef": ef
            })
            .to_string(),
        );
    }

    multiplayer::record_sect_huyet_entry(state, &room_arc, &online_p.id).await;
    let _ = tx.send(combat::status_packet(&online_p, AppState::now_ms()).to_string());
    Ok(room_arc)
}
