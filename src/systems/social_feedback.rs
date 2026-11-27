//! The shipped Góp Ý form has no rewards or player-controlled identity.
//! Store its actual text in the existing, durable administrative report queue.
use crate::state::{AppState, OnlinePlayer};
use serde_json::{json, Value};

pub(super) fn handle(state: &AppState, player: &OnlinePlayer, payload: &Value) -> Value {
    if player.id != player.user_id
        || player.tx.is_closed()
        || !state.accounts.contains_key(&player.user_id)
        || !state.active_sessions.contains_key(&player.user_id)
        || crate::admin::is_banned(state, &player.user_id)
    {
        return json!({"ok":false,"code":"auth","why":"Vui lòng đăng nhập để gửi góp ý."});
    }
    let rules = &state.game_data["CONFIG"]["GOP_Y"];
    let minimum = rules["TOI_THIEU"].as_u64().unwrap_or(5);
    let maximum = rules["TOI_DA"].as_u64().unwrap_or(500);
    let cooldown_ms = rules["NGHI_SEC"]
        .as_i64()
        .filter(|seconds| (1..=86_400).contains(seconds))
        .unwrap_or(60)
        * 1_000;
    let Some(text) = payload.get("noiDung").and_then(Value::as_str) else {
        return json!({"ok":false,"code":"invalid","why":"Nội dung góp ý phải là văn bản."});
    };
    let text = text.trim();
    // JavaScript's textarea maxlength and .length count UTF-16 code units.
    let length = text.encode_utf16().count() as u64;
    if length < minimum
        || length > maximum
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return json!({"ok":false,"code":"invalid","why":format!("Góp ý cần từ {minimum} đến {maximum} ký tự, không chứa ký tự điều khiển.")});
    }
    crate::admin::store_player_feedback(
        state,
        &player.user_id,
        &player.name,
        text,
        AppState::now_ms(),
        cooldown_ms,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    #[test]
    fn feedback_validates_authoritative_identity_text_and_utf16_bounds() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        assert_eq!(
            handle(&state, &player, &json!({"noiDung":"Góp ý hợp lệ"}))["code"],
            "auth"
        );
        let account = state.create_or_get_guest("feedback-validation", &Default::default());
        player.id = account.user_id.clone();
        player.user_id = account.user_id.clone();
        player.name = "Đạo Hữu Thật".into();
        assert_eq!(
            handle(&state, &player, &json!({"noiDung":"Góp ý hợp lệ"}))["code"],
            "auth"
        );
        state
            .active_sessions
            .insert(player.user_id.clone(), "fixture-session".into());
        for payload in [
            json!({}),
            json!({"noiDung":null}),
            json!({"noiDung":42}),
            json!({"noiDung":"    "}),
            json!({"noiDung":"bốn!"}),
            json!({"noiDung":"x".repeat(501)}),
            json!({"noiDung":"😀".repeat(251)}),
            json!({"noiDung":"Nội\u{0000}dung"}),
        ] {
            let response = handle(&state, &player, &payload);
            assert_eq!(response["ok"], false, "{payload}");
            assert_eq!(response["code"], "invalid", "{payload}");
        }
        assert!(!state.data_dir.join("admin_state.json").exists());
        let text = "😀".repeat(250);
        let response = handle(
            &state,
            &player,
            &json!({"noiDung":format!("  {text}  "),"reporterId":"spoof","name":"Spoofed"}),
        );
        assert_eq!(response["ok"], true);
        let stored: Value = serde_json::from_str(
            &std::fs::read_to_string(state.data_dir.join("admin_state.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(stored["reports"][0]["message"], text);
        assert_eq!(stored["reports"][0]["reporterId"], player.user_id);
        assert_eq!(stored["reports"][0]["reporterName"], player.name);
        assert!(stored["reports"][0].get("token").is_none());
        assert_eq!(
            handle(&state, &player, &json!({"noiDung":"Góp ý khác hợp lệ"}))["code"],
            "rate_limited"
        );
    }
}
