//! The deterministic LamLang.TIEM shop from the archived public client.
//! The dungeon itself is deliberately not implemented by this module.
//! Caller holds market_lock and the player's room write lock.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{bag_item_count, push_player_state, remove_bag_item};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const BOOK: &str = "lamlang_shop_requests";
const MAX_RECEIPTS: usize = 128;
const MAX_STACK: u64 = 9999;

fn currency(state: &AppState) -> &str {
    state.world_data["LamLang"]["CHIEN_HUAN"]
        .as_str()
        .unwrap_or("")
}

fn fail(state: &AppState, save: &Value, why: &str) -> Value {
    json!({"ok":false,"why":why,"chienHuan":bag_item_count(save,currency(state))})
}

fn capacity(save: &Value) -> u64 {
    save["bagSlots"]
        .as_u64()
        .map(|n| n.clamp(90, 300))
        .unwrap_or_else(|| {
            90 + save["flags"]["oTuiThem"]
                .as_u64()
                .unwrap_or(0)
                .saturating_add(save["flags"]["oTuiVatPham"].as_u64().unwrap_or(0))
                .min(210)
        })
}

/// Exactly one catalogue row is bought; payload quantities/prices/rewards are
/// never consulted. All mutation is staged, including consuming bound medals.
fn exchange(state: &AppState, p: &mut OnlinePlayer, code: &str) -> Value {
    let Some(rows) = state.world_data["LamLang"]["TIEM"].as_array() else {
        return fail(state, &p.save, "Tiệm Chiến Huân chưa có danh mục.");
    };
    let mut matching = rows.iter().filter(|row| row["ma"].as_str() == Some(code));
    let Some(row) = matching.next() else {
        return fail(state, &p.save, "Không có món ấy trong Tiệm Chiến Huân.");
    };
    if matching.next().is_some() {
        return fail(state, &p.save, "Danh mục Tiệm Chiến Huân chưa hợp lệ.");
    }
    let token = currency(state);
    let Some(item) = row["id"].as_str().filter(|item| {
        !item.is_empty() && *item != token && state.game_data["ITEMS"].get(*item).is_some()
    }) else {
        return fail(state, &p.save, "Vật phẩm trong tiệm chưa hợp lệ.");
    };
    let Some(qty) = row["n"].as_u64().filter(|n| (1..=MAX_STACK).contains(n)) else {
        return fail(state, &p.save, "Số lượng trong tiệm chưa hợp lệ.");
    };
    let Some(price) = row["gia"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= u32::MAX as u64)
    else {
        return fail(state, &p.save, "Giá trong tiệm chưa hợp lệ.");
    };
    if token.is_empty() || state.game_data["ITEMS"].get(token).is_none() {
        return fail(state, &p.save, "Chiến Huân chưa có trên máy chủ.");
    }
    let Some(medals) = p.save["bag"][token]
        .as_u64()
        .filter(|n| *n <= u32::MAX as u64)
    else {
        return fail(state, &p.save, "Không đủ Chiến Huân.");
    };
    if medals < price {
        return fail(state, &p.save, "Không đủ Chiến Huân.");
    }
    let old = match p.save["bag"].get(item) {
        Some(value) => match value.as_u64() {
            Some(n) => n,
            None => return fail(state, &p.save, "Số vật phẩm trong túi chưa hợp lệ."),
        },
        None => 0,
    };
    let Some(next) = old.checked_add(qty).filter(|n| *n <= MAX_STACK) else {
        return fail(state, &p.save, "Vật phẩm đã tới giới hạn cộng dồn.");
    };
    let mut candidate = p.save.clone();
    if !remove_bag_item(&mut candidate, token, price as u32) {
        return fail(state, &p.save, "Không đủ Chiến Huân.");
    }
    // Spending the last medal can free a slot for the purchased item.
    let used = candidate["bag"]
        .as_object()
        .map(|bag| {
            bag.iter()
                .filter(|(id, n)| {
                    n.as_u64().unwrap_or(0) > 0 && state.game_data["ITEMS"].get(*id).is_some()
                })
                .count() as u64
        })
        .unwrap_or(0);
    if old == 0 && used >= capacity(&candidate) {
        return fail(state, &p.save, "Túi đồ đã đầy.");
    }
    let locked = candidate["bound"][item].as_u64().unwrap_or(0).min(old);
    candidate["bag"][item] = json!(next);
    if row["khoa"].as_bool() == Some(true) {
        if !candidate["bound"].is_object() {
            candidate["bound"] = json!({});
        }
        candidate["bound"][item] = json!(locked + qty);
    }
    p.save = candidate;
    json!({"ok":true,"ma":code,"itemId":item,"n":qty,"gia":price,
        "khoa":row["khoa"].as_bool().unwrap_or(false),"chienHuan":medals-price,
        "toast":"Đã đổi Chiến Huân."})
}

struct Request<'a> {
    id: &'a str,
    code: &'a str,
    transport: Option<(String, u64)>,
}

fn request<'a>(
    state: &AppState,
    p: &OnlinePlayer,
    payload: &'a Value,
) -> Result<Request<'a>, &'static str> {
    let id = payload["requestId"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .ok_or("Mã yêu cầu đổi Chiến Huân chưa hợp lệ.")?;
    let code = payload["ma"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .ok_or("Món cần đổi chưa hợp lệ.")?;
    // Gateway owns rid and the server owns the socket session. A payload
    // session cannot reset the high-water mark or make an old command new.
    let transport = if let Some(session) = state.active_sessions.get(&p.user_id) {
        let rid = payload["rid"]
            .as_u64()
            .filter(|rid| *rid > 0 && *rid <= 9_007_199_254_740_991)
            .ok_or("Mã lệnh đổi Chiến Huân chưa hợp lệ.")?;
        Some((format!("{:x}", Sha256::digest(session.as_bytes())), rid))
    } else {
        None
    };
    Ok(Request {
        id,
        code,
        transport,
    })
}

fn cached(state: &AppState, p: &OnlinePlayer, request: &Request<'_>) -> Option<Value> {
    let book = &p.save["flags"][BOOK];
    if let Some(old) = book["receipts"].get(request.id) {
        return Some(
            if old["ma"].as_str() == Some(request.code) && old["result"]["ok"] == true {
                let mut result = old["result"].clone();
                result["chienHuan"] = json!(bag_item_count(&p.save, currency(state)));
                result
            } else {
                fail(state, &p.save, "Mã yêu cầu đã được dùng cho món khác.")
            },
        );
    }
    if let Some((session, rid)) = &request.transport {
        if book["session"].as_str() == Some(session.as_str())
            && *rid <= book["lastRid"].as_u64().unwrap_or(0)
        {
            return Some(fail(
                state,
                &p.save,
                "Mã lệnh đã được xử lý; hãy mở lại tiệm.",
            ));
        }
    }
    None
}

fn remember(save: &mut Value, request: &Request<'_>, result: &Value, sequence: u64) {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if !save["flags"][BOOK].is_object() {
        save["flags"][BOOK] = json!({});
    }
    let book = &mut save["flags"][BOOK];
    book["sequence"] = json!(sequence);
    if let Some((session, rid)) = &request.transport {
        book["session"] = json!(session);
        book["lastRid"] = json!(rid);
    }
    if !book["receipts"].is_object() {
        book["receipts"] = json!({});
    }
    let receipts = book["receipts"].as_object_mut().unwrap();
    receipts.insert(
        request.id.into(),
        json!({"ma":request.code,"result":result,"sequence":sequence}),
    );
    while receipts.len() > MAX_RECEIPTS {
        let oldest = receipts
            .iter()
            .min_by_key(|(_, entry)| entry["sequence"].as_u64().unwrap_or(0))
            .map(|(id, _)| id.clone());
        if let Some(oldest) = oldest {
            receipts.remove(&oldest);
        }
    }
}

/// Public command is `lamlang.doi`, not `lamlang.mua`. No packets or success
/// acknowledgement leave this function before the durable transaction ends.
pub(super) fn handle(state: &AppState, p: &mut OnlinePlayer, payload: &Value) -> Value {
    if !state.transaction_storage_ready() {
        return fail(
            state,
            &p.save,
            "Đổi Chiến Huân chưa mở khi dùng PostgreSQL.",
        );
    }
    let request = match request(state, p, payload) {
        Ok(request) => request,
        Err(why) => return fail(state, &p.save, why),
    };
    let before = p.save.clone();
    match state.transact_market(p, |p| {
        // Recovery must run before looking up even a successful receipt.
        if let Some(result) = cached(state, p, &request) {
            return (result, false);
        }
        let Some(sequence) = p.save["flags"][BOOK]["sequence"]
            .as_u64()
            .unwrap_or(0)
            .checked_add(1)
        else {
            return (
                fail(state, &p.save, "Sổ đổi Chiến Huân đã tới giới hạn."),
                false,
            );
        };
        let result = exchange(state, p, request.code);
        let changed = result["ok"] == true;
        if changed {
            remember(&mut p.save, &request, &result, sequence);
        }
        (result, changed)
    }) {
        Ok(result) => {
            if result["ok"] == true {
                push_player_state(p, "lamlang.doi", None);
            }
            result
        }
        Err(error) => {
            tracing::error!(%error, "Cannot commit Lam Lang medal exchange");
            let applied = p.save != before
                || cached(state, p, &request).is_some_and(|receipt| receipt["ok"] == true);
            if applied {
                push_player_state(p, "lamlang.persistencePending", None);
                json!({"ok":false,"applied":true,"pending":true,"retryable":true,
                    "chienHuan":bag_item_count(&p.save,currency(state)),
                    "why":"Hành trang đã thay đổi; máy chủ đang hoàn tất lưu. Chỉ gửi lại đúng mã yêu cầu này để kiểm tra, không tạo yêu cầu mới."})
            } else {
                json!({"ok":false,"applied":false,"retryable":true,
                    "chienHuan":bag_item_count(&p.save,currency(state)),
                    "why":"Chưa lưu được giao dịch; Chiến Huân chưa bị tiêu. Hãy thử lại cùng mã yêu cầu."})
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use std::sync::Arc;

    fn player(state: &Arc<AppState>) -> OnlinePlayer {
        let account = state.create_or_get_guest(
            &format!("lamlang-{}", uuid::Uuid::new_v4().simple()),
            &crate::config::ServerConfig::default(),
        );
        let mut p = test_support::player(state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id;
        p.save["bag"] = json!({"chien_huan":1000});
        p.save["bound"] = json!({});
        p
    }

    fn buy(state: &AppState, p: &mut OnlinePlayer, code: &str, id: &str) -> Value {
        handle(state, p, &json!({"ma":code,"requestId":id}))
    }

    #[test]
    fn all_twenty_public_rows_charge_exact_price_and_grant_exact_binding() {
        let state = test_support::state();
        let expected: [(&str, u64, u64, bool); 20] = [
            ("hoang_cuu_bao_y", 650, 1, false),
            ("ta_tu_y", 420, 1, false),
            ("ta_tu_y_xanh", 420, 1, false),
            ("phu_thanh_tam", 3, 1, false),
            ("phu_toc_hanh", 3, 1, false),
            ("phu_han_bang", 6, 1, false),
            ("phu_tho_don", 9, 1, false),
            ("phu_kim_giap", 12, 1, false),
            ("phu_hoa", 12, 1, false),
            ("phu_loi_dong", 18, 1, false),
            ("phu_kim_o", 36, 1, false),
            ("bao_menh_phu", 45, 1, false),
            ("tran_ban_liet_hoa", 60, 1, false),
            ("tran_ban_tu_linh", 60, 1, false),
            ("tran_ban_loan_loi_hoa", 720, 1, false),
            ("tu_khi_dan", 8, 1, false),
            ("huyen_thiet_khoang", 8, 5, false),
            ("nguu_sung", 250, 1, true),
            ("nanh_ho", 250, 1, true),
            ("yeu_dan_cap_1", 200, 1, true),
        ];
        assert_eq!(
            state.world_data["LamLang"]["TIEM"]
                .as_array()
                .unwrap()
                .len(),
            expected.len()
        );
        for (code, price, qty, bound) in expected {
            let mut p = player(&state);
            let result = buy(&state, &mut p, code, "one");
            assert_eq!(result["ok"], true, "{code}: {result}");
            assert_eq!(result["gia"], price, "{code}");
            assert_eq!(result["n"], qty, "{code}");
            assert_eq!(result["chienHuan"], 1000 - price, "{code}");
            assert_eq!(p.save["bag"][code], qty, "{code}");
            assert_eq!(
                p.save["bound"][code].as_u64().unwrap_or(0),
                if bound { qty } else { 0 },
                "{code}"
            );
            assert_eq!(
                state.accounts.get(&p.user_id).unwrap().save,
                p.persisted_save()
            );
        }
    }

    #[test]
    fn forged_output_quantity_price_and_gender_do_not_change_public_offer() {
        let state = test_support::state();
        let mut p = player(&state);
        p.sect_id = None;
        p.save["realm"] = json!("pham_nhan");
        p.appearance["gender"] = json!("female");
        let result = handle(
            &state,
            &mut p,
            &json!({"ma":"hoang_cuu_bao_y","requestId":"offer","n":9999,"qty":9999,"gia":0,"itemId":"linh_thach","khoa":true}),
        );
        assert_eq!(result["ok"], true);
        assert_eq!(p.save["bag"]["hoang_cuu_bao_y"], 1);
        assert_eq!(p.save["bag"]["chien_huan"], 350);
        assert!(p.save["bound"]["hoang_cuu_bao_y"].is_null());
    }

    #[test]
    fn invalid_offer_currency_and_payload_leave_save_unchanged() {
        let state = test_support::state();
        let mut p = player(&state);
        for payload in [
            json!({}),
            json!({"ma":"missing","requestId":"one"}),
            json!({"ma":"tu_khi_dan","requestId":1}),
            json!({"ma":"tu_khi_dan","requestId":"x".repeat(129)}),
            json!({"ma":[],"requestId":"one"}),
        ] {
            let before = p.save.clone();
            assert_eq!(handle(&state, &mut p, &payload)["ok"], false);
            assert_eq!(p.save, before);
        }
        for medals in [json!(7), json!(-1), json!("1000"), json!(u64::MAX)] {
            p.save["bag"]["chien_huan"] = medals;
            let before = p.save.clone();
            assert_eq!(buy(&state, &mut p, "tu_khi_dan", "one")["ok"], false);
            assert_eq!(p.save, before);
        }
    }

    fn fill_bag(state: &AppState, p: &mut OnlinePlayer, count: usize) {
        let bag = p.save["bag"].as_object_mut().unwrap();
        for id in state.game_data["ITEMS"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|id| !["chien_huan", "tu_khi_dan", "huyen_thiet_khoang"].contains(&id.as_str()))
            .take(count)
        {
            bag.insert(id.clone(), json!(1));
        }
    }

    #[test]
    fn capacity_preflight_uses_slot_freed_by_currency_and_preserves_full_bag() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bagSlots"] = json!(90);
        fill_bag(&state, &mut p, 89);
        let before = p.save.clone();
        assert_eq!(buy(&state, &mut p, "tu_khi_dan", "full")["ok"], false);
        assert_eq!(p.save, before);
        p.save["bag"]["chien_huan"] = json!(8);
        assert_eq!(buy(&state, &mut p, "tu_khi_dan", "last-medal")["ok"], true);
        assert_eq!(bag_item_count(&p.save, "chien_huan"), 0);
        assert_eq!(p.save["bag"]["tu_khi_dan"], 1);
    }

    #[test]
    fn canonical_and_legacy_expansion_and_existing_stack_have_room() {
        let state = test_support::state();
        for legacy in [false, true] {
            let mut p = player(&state);
            if legacy {
                p.save.as_object_mut().unwrap().remove("bagSlots");
                p.save["flags"]["oTuiThem"] = json!(1);
            } else {
                p.save["bagSlots"] = json!(91);
            }
            fill_bag(&state, &mut p, 89);
            assert_eq!(buy(&state, &mut p, "tu_khi_dan", "expanded")["ok"], true);
        }
        let mut p = player(&state);
        p.save["bagSlots"] = json!(90);
        p.save["bag"]["tu_khi_dan"] = json!(1);
        fill_bag(&state, &mut p, 88);
        assert_eq!(buy(&state, &mut p, "tu_khi_dan", "stack")["ok"], true);
        assert_eq!(p.save["bag"]["tu_khi_dan"], 2);
    }

    #[test]
    fn stack_overflow_and_malformed_stack_cannot_consume_medals() {
        let state = test_support::state();
        let mut p = player(&state);
        for count in [json!(9995), json!(u64::MAX), json!(-1), json!("1")] {
            p.save["bag"]["huyen_thiet_khoang"] = count;
            let before = p.save.clone();
            assert_eq!(
                buy(&state, &mut p, "huyen_thiet_khoang", "overflow")["ok"],
                false
            );
            assert_eq!(p.save, before);
        }
        p.save["bag"]["huyen_thiet_khoang"] = json!(9994);
        assert_eq!(
            buy(&state, &mut p, "huyen_thiet_khoang", "limit")["ok"],
            true
        );
        assert_eq!(p.save["bag"]["huyen_thiet_khoang"], 9999);
    }

    #[test]
    fn currency_binding_is_spent_first_and_does_not_bind_unbound_offers() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bound"] = json!({"chien_huan":10,"huyen_thiet_khoang":2,"nguu_sung":1});
        p.save["bag"]["huyen_thiet_khoang"] = json!(3);
        p.save["bag"]["nguu_sung"] = json!(2);
        assert_eq!(
            buy(&state, &mut p, "huyen_thiet_khoang", "unbound")["ok"],
            true
        );
        assert_eq!(p.save["bound"]["chien_huan"], 2);
        assert_eq!(p.save["bound"]["huyen_thiet_khoang"], 2);
        assert_eq!(buy(&state, &mut p, "nguu_sung", "bound")["ok"], true);
        assert_eq!(p.save["bound"]["chien_huan"].as_u64().unwrap_or(0), 0);
        assert_eq!(p.save["bag"]["nguu_sung"], 3);
        assert_eq!(p.save["bound"]["nguu_sung"], 2);
    }

    #[test]
    fn request_receipt_replays_without_spending_and_rejects_other_offer() {
        let state = test_support::state();
        let mut p = player(&state);
        let first = buy(&state, &mut p, "tu_khi_dan", "once");
        let before = p.save.clone();
        assert_eq!(buy(&state, &mut p, "tu_khi_dan", "once"), first);
        assert_eq!(p.save, before);
        assert_eq!(buy(&state, &mut p, "phu_thanh_tam", "once")["ok"], false);
        assert_eq!(p.save, before);
        assert_eq!(buy(&state, &mut p, "phu_thanh_tam", "two")["ok"], true);
        let balance = p.save["bag"]["chien_huan"].clone();
        assert_eq!(
            buy(&state, &mut p, "tu_khi_dan", "once")["chienHuan"],
            balance
        );
        assert_eq!(p.save["bag"]["tu_khi_dan"], 1);
    }

    #[test]
    fn gateway_session_and_high_water_mark_fence_reused_and_evicted_rids() {
        let state = test_support::state();
        let mut p = player(&state);
        state
            .active_sessions
            .insert(p.user_id.clone(), "socket-one".into());
        let before = p.save.clone();
        assert_eq!(
            buy(&state, &mut p, "tu_khi_dan", "missing-rid")["ok"],
            false
        );
        assert_eq!(p.save, before);
        for rid in 1..=130 {
            let payload = json!({"ma":"phu_thanh_tam","requestId":format!("buy-{rid}"),"rid":rid});
            assert_eq!(handle(&state, &mut p, &payload)["ok"], true);
        }
        assert_eq!(
            p.save["flags"][BOOK]["receipts"].as_object().unwrap().len(),
            MAX_RECEIPTS
        );
        let before = p.save.clone();
        for payload in [
            json!({"ma":"phu_thanh_tam","requestId":"buy-1","rid":1}),
            json!({"ma":"tu_khi_dan","requestId":"forged","rid":130,"session":"socket-two"}),
        ] {
            assert_eq!(handle(&state, &mut p, &payload)["ok"], false);
            assert_eq!(p.save, before);
        }
        state
            .active_sessions
            .insert(p.user_id.clone(), "socket-two".into());
        assert_eq!(
            handle(
                &state,
                &mut p,
                &json!({"ma":"tu_khi_dan","requestId":"new-session","rid":1})
            )["ok"],
            true
        );
    }

    #[test]
    fn unavailable_journal_blocks_exchange_until_recovery_is_possible() {
        let state = test_support::state();
        let mut p = player(&state);
        let before = p.save.clone();
        crate::state::test_support::fail_writes(&state, true);
        let result = buy(&state, &mut p, "tu_khi_dan", "retry");
        assert_eq!(result["ok"], false);
        assert_eq!(result["applied"], false);
        assert_eq!(p.save, before);
        crate::state::test_support::fail_writes(&state, false);
        assert_eq!(buy(&state, &mut p, "tu_khi_dan", "retry")["ok"], true);
        assert_eq!(p.save["bag"]["tu_khi_dan"], 1);
    }

    #[test]
    fn committed_receipt_replays_without_spending_when_new_sql_writes_fail() {
        let state = test_support::state();
        let mut p = player(&state);
        assert_eq!(buy(&state, &mut p, "tu_khi_dan", "same")["ok"], true);
        let before = p.save.clone();
        crate::state::test_support::fail_writes(&state, true);
        let result = buy(&state, &mut p, "tu_khi_dan", "same");
        // A confirmed SQL transaction has no pending file journal to recover.
        // Replaying its receipt needs no write and must not debit again.
        assert_eq!(result["ok"], true);
        assert_eq!(result["chienHuan"], before["bag"]["chien_huan"]);
        assert_eq!(p.save, before);
        crate::state::test_support::fail_writes(&state, false);
        assert_eq!(buy(&state, &mut p, "tu_khi_dan", "same")["ok"], true);
        assert_eq!(p.save, before);
    }
}
