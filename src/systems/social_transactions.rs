//! Player-only activity mutations are committed before an acknowledgement.
use crate::state::{AppState, OnlinePlayer};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const BOOK: &str = "activity_receipts";

#[cfg(test)]
pub(super) fn enroll(state: &AppState, p: &OnlinePlayer) {
    state.accounts.insert(
        p.user_id.clone(),
        crate::state::AccountRecord {
            user_id: p.user_id.clone(),
            username: p.name.clone(),
            email: String::new(),
            linked_email: None,
            linked_email_verified: false,
            recovery_code: None,
            password_hash: String::new(),
            token: format!("test-{}", p.id),
            guest: true,
            has_char: true,
            appearance: p.appearance.clone(),
            save: p.persisted_save(),
            map_id: p.map_id.clone(),
            khu: p.khu,
            x: p.x,
            y: p.y,
            dir: p.dir,
        },
    );
}

/// Stage the same authenticated receipt inside a larger, caller-owned account
/// transaction. This function neither persists state nor publishes packets.
pub(super) fn stage(
    state: &AppState,
    player: &mut OnlinePlayer,
    command: &str,
    payload: &Value,
    mutate: impl FnOnce(&mut OnlinePlayer) -> Value,
) -> (Value, bool) {
    let transport = if let Some(session) = state.active_sessions.get(&player.user_id) {
        let Some(rid) = payload["rid"]
            .as_u64()
            .filter(|v| *v > 0 && *v <= 9_007_199_254_740_991)
        else {
            return (
                json!({"ok":false,"why":"Mã yêu cầu hoạt động không hợp lệ."}),
                false,
            );
        };
        Some((format!("{:x}", Sha256::digest(session.as_bytes())), rid))
    } else {
        None
    };
    let mut intent = payload.clone();
    if let Some(object) = intent.as_object_mut() {
        for key in ["rid", "requestId", "session", "sessionId"] {
            object.remove(key);
        }
    }
    let intent = json!({"cmd":command,"args":intent});
    {
        if let Some((session, rid)) = &transport {
            let book = &player.save["flags"][BOOK];
            if book["session"] == *session {
                if let Some(old) = book["receipts"].get(rid.to_string()) {
                    return (
                        if old["intent"] == intent {
                            old["result"].clone()
                        } else {
                            json!({"ok":false,"why":"Mã yêu cầu đã dùng cho thao tác khác."})
                        },
                        false,
                    );
                }
                if book["lastRid"].as_u64().unwrap_or(0) >= *rid {
                    return (
                        json!({"ok":false,"why":"Yêu cầu đã cũ; hãy mở lại bảng hoạt động."}),
                        false,
                    );
                }
            }
        }
        let result = mutate(player);
        if result["ok"] != true {
            return (result, false);
        }
        if let Some((session, rid)) = &transport {
            if !player.save["flags"].is_object() {
                player.save["flags"] = json!({});
            }
            if player.save["flags"][BOOK]["session"] != *session {
                player.save["flags"][BOOK] = json!({"session":session,"lastRid":0,"receipts":{}});
            }
            let book = &mut player.save["flags"][BOOK];
            book["lastRid"] = json!(rid);
            book["receipts"][rid.to_string()] = json!({"intent":intent,"result":result});
            let rows = book["receipts"].as_object_mut().unwrap();
            while rows.len() > 64 {
                let Some(key) = rows
                    .keys()
                    .min_by_key(|k| k.parse::<u64>().unwrap_or(0))
                    .cloned()
                else {
                    break;
                };
                rows.remove(&key);
            }
        }
        (result, true)
    }
}

pub(super) fn commit(
    state: &AppState,
    player: &mut OnlinePlayer,
    command: &str,
    payload: &Value,
    mutate: impl FnOnce(&mut OnlinePlayer) -> Value,
) -> Value {
    let result = state.transact_player_state(player, |player| {
        stage(state, player, command, payload, mutate)
    });
    match result {
        Ok(reply) => {
            if reply["ok"] == true {
                crate::systems::combat::push_player_state(player, command, None);
            }
            reply
        }
        Err(error) => {
            tracing::error!(%error, command, published=error.published,"Activity commit failed");
            if error.published {
                crate::systems::combat::push_player_state(player, command, None);
            }
            json!({"ok":false,"applied":error.published,"pending":error.published,
                "why":if error.published {"Thao tác đã ghi nhận; đang đồng bộ lưu trữ. Hãy đồng bộ lại trạng thái."} else {"Chưa ghi nhận được thao tác. Hãy thử lại."}})
        }
    }
}
