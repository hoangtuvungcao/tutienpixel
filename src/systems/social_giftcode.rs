//! Redeem the admin catalogue only after the account snapshot is committed.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{add_bag_item, push_player_state};
use serde_json::{json, Value};

fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}

fn used(player: &OnlinePlayer, code: &str) -> bool {
    player.save["usedGiftcodes"]
        .as_array()
        .is_some_and(|list| list.iter().any(|value| value.as_str() == Some(code)))
}

pub(super) fn redeem(state: &AppState, player: &mut OnlinePlayer, payload: &Value) -> Value {
    let code = payload["ma"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    let raw = match std::fs::read_to_string(state.data_dir.join("giftcodes.json")) {
        Ok(raw) => raw,
        Err(error) => {
            tracing::error!(%error,"Cannot read giftcode catalogue");
            return fail("Không thể đọc danh mục Gift Code. Vui lòng thử lại.");
        }
    };
    let codes: Value = match serde_json::from_str(&raw) {
        Ok(codes) => codes,
        Err(_) => return fail("Danh mục Gift Code chưa hợp lệ."),
    };
    let Some(reward) = codes.get(&code).filter(|_| !code.starts_with('_')) else {
        return fail("Gift Code không tồn tại.");
    };
    if reward["active"].as_bool() == Some(false)
        || reward["expiresAt"]
            .as_i64()
            .is_some_and(|until| until > 0 && until <= AppState::now_ms())
    {
        return fail("Gift Code đã hết hạn hoặc đã ngừng sử dụng.");
    }
    let amount = |key| {
        reward
            .get(key)
            .map_or(Some(0), Value::as_i64)
            .filter(|n| (0..=1_000_000_000).contains(n))
    };
    let (Some(stones), Some(exp)) = (amount("stones"), amount("exp")) else {
        return fail("Phần thưởng Gift Code chưa hợp lệ.");
    };
    let empty_items = json!({});
    let Some(items) = reward.get("items").unwrap_or(&empty_items).as_object() else {
        return fail("Vật phẩm Gift Code chưa hợp lệ.");
    };
    if !reward.is_object()
        || items.len() > 100
        || items.iter().any(|(id, qty)| {
            state.game_data["ITEMS"].get(id).is_none()
                || !qty
                    .as_u64()
                    .is_some_and(|qty| (1..=1_000_000).contains(&qty))
        })
        || (stones == 0 && exp == 0 && items.is_empty())
    {
        return fail("Phần thưởng Gift Code chưa hợp lệ.");
    }
    let result = state.transact_player_account(player, |player| {
        if used(player, &code) {
            return (fail("Đạo hữu đã dùng mã này rồi."), false);
        }
        let Some(next_stones) = player.save["stones"].as_i64().unwrap_or(0).checked_add(stones) else {
            return (fail("Linh thạch đã tới giới hạn."), false);
        };
        let Some(next_exp) = player.save["exp"].as_i64().unwrap_or(0).checked_add(exp) else {
            return (fail("Đạo hạnh đã tới giới hạn."), false);
        };
        if items.iter().any(|(id, qty)| {
            player.save["bag"][id]
                .as_u64()
                .unwrap_or(0)
                .checked_add(qty.as_u64().unwrap())
                .is_none_or(|next| next > u32::MAX as u64)
        }) {
            return (fail("Vật phẩm đã tới giới hạn cộng dồn."), false);
        }
        let mut codes = player.save["usedGiftcodes"].as_array().cloned().unwrap_or_default();
        codes.push(json!(code));
        player.save["usedGiftcodes"] = json!(codes);
        player.save["stones"] = json!(next_stones);
        player.save["exp"] = json!(next_exp);
        for (id, qty) in items {
            add_bag_item(&mut player.save, id, qty.as_u64().unwrap() as u32);
        }
        (json!({"ok":true,"toast":format!("Nhập Gift Code [{}] thành công! Nhận +{} Linh Thạch.",code,stones)}), true)
    });
    match result {
        Ok(result) => {
            if result["ok"] == true {
                push_player_state(player, "giftcode", None);
            }
            result
        }
        Err(error) => {
            tracing::error!(%error,"Giftcode account persistence failed");
            let applied = error.published || used(player, &code);
            if applied {
                push_player_state(player, "giftcode.pending", None);
            }
            json!({"ok":false,"retryable":true,"pending":applied,"applied":applied,
                "why":if applied {"Phần thưởng đã được ghi nhận; máy chủ đang xác nhận lưu dữ liệu. Hãy thử lại để kiểm tra."}
                    else {"Chưa thể lưu phần thưởng. Gift Code chưa bị dùng; vui lòng thử lại."}})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::ServerConfig, state::test_support};
    use std::sync::Arc;
    use tokio::sync::mpsc;

    fn fixture() -> (Arc<AppState>, OnlinePlayer, mpsc::UnboundedReceiver<String>) {
        let state = test_support::state();
        let mut account = state.create_or_get_guest("gift-fixture", &ServerConfig::default());
        account.has_char = true;
        account.appearance = json!({"name":"GiftFixture","gender":"male"});
        state
            .accounts
            .insert(account.user_id.clone(), account.clone());
        let mut player = test_support::player(&state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id;
        player.save = account.save;
        let (tx, rx) = mpsc::unbounded_channel();
        player.tx = tx;
        std::fs::write(
            state.data_dir.join("giftcodes.json"),
            json!({
                "FIXTURE":{"stones":200,"exp":75,"items":{"tu_khi_dan":1_000_000}}
            })
            .to_string(),
        )
        .unwrap();
        (state, player, rx)
    }

    #[test]
    fn giftcode_failure_rolls_back_then_retry_credits_exactly_once_and_survives_restart() {
        let (state, mut player, mut packets) = fixture();
        let before = player.save.clone();
        let path = state.data_dir.join("accounts.json");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let failed = redeem(&state, &mut player, &json!({"ma":"FIXTURE"}));
        assert_eq!(failed["ok"], false);
        assert_eq!(failed["applied"], false);
        assert_eq!(player.save, before);
        assert_eq!(state.accounts.get(&player.user_id).unwrap().save, before);
        assert!(
            packets.try_recv().is_err(),
            "No success state before commit"
        );
        std::fs::remove_dir(&path).unwrap();
        assert_eq!(
            redeem(&state, &mut player, &json!({"ma":" fixture "}))["ok"],
            true
        );
        assert_eq!(
            player.save["stones"],
            before["stones"].as_i64().unwrap() + 200
        );
        assert_eq!(player.save["exp"], before["exp"].as_i64().unwrap() + 75);
        assert_eq!(player.save["bag"]["tu_khi_dan"], 1_000_000);
        let packet: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
        assert_eq!(packet["reason"], "giftcode");
        let committed = player.save.clone();
        assert_eq!(
            redeem(&state, &mut player, &json!({"ma":"FIXTURE"}))["ok"],
            false
        );
        assert_eq!(player.save, committed);
        std::fs::write(
            state.data_dir.join("game_data.json"),
            include_str!("../../data/game_data.json"),
        )
        .unwrap();
        std::fs::write(
            state.data_dir.join("world_data.json"),
            include_str!("../../data/world_data.json"),
        )
        .unwrap();
        let restarted = AppState::new(state.base_dir.clone(), None).unwrap();
        let saved = restarted
            .accounts
            .get(&player.user_id)
            .unwrap()
            .save
            .clone();
        assert_eq!(saved["bag"]["tu_khi_dan"], 1_000_000);
        assert_eq!(saved["stones"], committed["stones"]);
        player.save = saved;
        assert_eq!(
            redeem(&restarted, &mut player, &json!({"ma":"FIXTURE"}))["ok"],
            false
        );
        assert_eq!(player.save["stones"], committed["stones"]);
    }

    #[test]
    fn invalid_expired_and_overflow_rewards_never_consume_a_code() {
        let (state, mut player, mut packets) = fixture();
        for reward in [
            json!({"stones":20,"active":false}),
            json!({"stones":20,"expiresAt":AppState::now_ms()-1}),
            json!({"stones":-1}),
            json!({"items":{"tu_khi_dan":4_294_967_296_u64}}),
            json!({"items":{"missing_item":1}}),
            json!({"stones":"20"}),
        ] {
            std::fs::write(
                state.data_dir.join("giftcodes.json"),
                json!({"FIXTURE":reward}).to_string(),
            )
            .unwrap();
            let before = player.save.clone();
            assert_eq!(
                redeem(&state, &mut player, &json!({"ma":"FIXTURE"}))["ok"],
                false
            );
            assert_eq!(player.save, before);
        }
        std::fs::write(
            state.data_dir.join("giftcodes.json"),
            json!({"FIXTURE":{"stones":1}}).to_string(),
        )
        .unwrap();
        player.save["stones"] = json!(i64::MAX);
        let before = player.save.clone();
        assert_eq!(
            redeem(&state, &mut player, &json!({"ma":"FIXTURE"}))["ok"],
            false
        );
        assert_eq!(player.save, before);
        assert!(packets.try_recv().is_err());
    }
}
