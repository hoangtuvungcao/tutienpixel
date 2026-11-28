//! Player market. Listings hold the item in escrow; sold listings hold the
//! seller's proceeds until claimed. Never credit another online save indirectly.
use crate::state::{AppState, MarketListing, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, push_player_state, remove_bag_item,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use uuid::Uuid;

const TTL_MS: i64 = 172_800_000;
const MAX_LISTINGS: usize = 10;
const PAGE_SIZE: usize = 30;
const MAX_PENDING_LISTINGS: usize = 40;
pub(super) const MAX_MARKET_ROWS: usize = 4096;
const MAX_REQUESTS: usize = 128;
const MAX_SEQUENCE: u64 = 9_007_199_254_740_990;

fn next_sequence(player: &OnlinePlayer) -> u64 {
    player.save["flags"]["market_sequence"]
        .as_u64()
        .unwrap_or(0)
        .saturating_add(1)
}

fn sequence_valid(player: &OnlinePlayer) -> bool {
    let sequence = &player.save["flags"]["market_sequence"];
    sequence.is_null()
        || sequence
            .as_u64()
            .is_some_and(|sequence| sequence <= MAX_SEQUENCE)
}

fn request_error(player: &OnlinePlayer, code: &str, why: &str) -> Value {
    json!({"ok":false,"code":code,"why":why,"nextRequestSeq":next_sequence(player)})
}

/// Validate the whole incoming bundle against the same slot/stack policy as
/// ordinary inventory. Stage additions so two new item kinds cannot both
/// consume the last free slot; escrow is untouched until the bundle fits.
fn can_receive_items<'a>(
    state: &AppState,
    save: &Value,
    items: impl IntoIterator<Item = (&'a str, u32)>,
) -> bool {
    let mut staged = json!({"bag":save["bag"],"bagSlots":save["bagSlots"]});
    for (id, quantity) in items {
        if !super::public_rules::can_add(state, &staged, id, quantity) {
            return false;
        }
        add_bag_item(&mut staged, id, quantity);
    }
    true
}

/// Only consumed ordinary escrow is removable. The durable sequence watermark
/// rejects old packets even after both their listing and response age out.
/// Legacy requests without a sequence are rejected, including after migration.
pub(super) fn prune_settled(state: &AppState) {
    state
        .market
        .retain(|_, row| row.auction.is_some() || !row.claimed);
}

fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}

fn available(listing: &MarketListing, now: i64) -> bool {
    listing.auction.is_none()
        && !listing.sold
        && !listing.claimed
        && listing.created_at.saturating_add(TTL_MS) > now
}

fn group(def: &Value) -> &'static str {
    if def.get("slot").and_then(Value::as_str).is_some() {
        "trang-bi"
    } else if matches!(
        def.get("type").and_then(Value::as_str),
        Some("bi_tich" | "phu_chu")
    ) {
        "dao-thuat"
    } else {
        "vat-pham"
    }
}

fn subgroup(def: &Value) -> &str {
    if group(def) == "trang-bi" {
        return def.get("slot").and_then(Value::as_str).unwrap_or("khac");
    }
    match def.get("type").and_then(Value::as_str).unwrap_or("") {
        "dan_duoc" => "dan_duoc",
        "duoc_lieu" => "duoc_lieu",
        "hat_giong" => "hat_giong",
        "nguyen_lieu" => "nguyen_lieu",
        "nguyen_lieu_ren_khi" => "ren_khi",
        "thuc_pham" | "thuc_an_linh_thu" => "thuc_pham",
        "tran_ban" => "tran_ban",
        "bi_tich" => "bi_tich",
        "phu_chu" => "phu_chu",
        _ => "khac",
    }
}

pub(super) fn searchable(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ' | 'ắ'
            | 'ặ' | 'ẳ' | 'ẵ' => 'a',
            'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' => {
                'e'
            }
            'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' => 'i',
            'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ' | 'ớ'
            | 'ợ' | 'ở' | 'ỡ' => 'o',
            'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' => {
                'u'
            }
            'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
            'đ' => 'd',
            _ => c,
        })
        .collect()
}

pub(super) fn tradable(state: &AppState, item: &str) -> Result<(), &'static str> {
    let def = state
        .game_data
        .get("ITEMS")
        .and_then(|d| d.get(item))
        .ok_or("Vật phẩm không tồn tại.")?;
    let kind = def.get("type").and_then(Value::as_str).unwrap_or("");
    if kind == "tien_te" || kind.contains("nhiem_vu") {
        return Err("Vật phẩm này không được bày bán.");
    }
    // Use the complete hydrated progression-lock catalog and its MO_CHO exceptions.
    if state.world_data["Market"]["KHOA_TIEN_TRINH"][item].as_bool() == Some(true)
        && state.world_data["Market"]["MO_CHO"][item].as_bool() != Some(true)
    {
        return Err("Vật dẫn đường tu luyện không được bày bán.");
    }
    Ok(())
}

fn listing_packet(listing: &MarketListing, player_id: &str) -> Value {
    json!({"id":listing.id,"sellerId":listing.seller_id,"sellerName":listing.seller_name,
        "itemId":listing.item_id,"qty":listing.qty,"price":listing.price,
        "createdAt":listing.created_at,"expiresAt":listing.created_at.saturating_add(TTL_MS),
        "hetHan":listing.created_at.saturating_add(TTL_MS),"mine":listing.seller_id==player_id})
}

fn pending(state: &AppState, player_id: &str, now: i64) -> Option<Value> {
    let mut stones = 0_i64;
    let mut items = BTreeMap::<String, u64>::new();
    for entry in state.market.iter() {
        let m = entry.value();
        if m.auction.is_some() || m.seller_id != player_id || m.claimed {
            continue;
        }
        if m.sold {
            stones = stones.saturating_add(m.price - (m.price / 10).max(1));
        } else if !available(m, now) {
            *items.entry(m.item_id.clone()).or_default() += u64::from(m.qty);
        }
    }
    if stones == 0 && items.is_empty() {
        return None;
    }
    Some(
        json!({"stones":stones,"items":items.into_iter().map(|(id,n)| json!([id,n])).collect::<Vec<_>>()}),
    )
}

fn fingerprint(cmd: &str, payload: &Value) -> Value {
    json!({"cmd":cmd,"itemId":payload.get("itemId"),"qty":payload.get("qty"),
        "price":payload.get("price"),"listingId":payload.get("listingId"),
        "requestSeq":payload.get("requestSeq")})
}

/// Caller must hold AppState.market_lock and the player's room write lock.
pub(super) fn handle(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value) -> Value {
    let mutating = matches!(
        cmd,
        "market.dang" | "market.mua" | "market.rut" | "market.nhan"
    );
    if mutating && !state.transaction_storage_ready() {
        return fail("Giao dịch chợ chưa mở khi dùng PostgreSQL.");
    }
    let request = payload
        .get("requestId")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    if request.map(|s| s.len() > 128).unwrap_or(false) {
        return fail("Mã yêu cầu quá dài.");
    }
    if !mutating {
        let mut reply = execute(state, p, cmd, payload, AppState::now_ms());
        reply["nextRequestSeq"] = if sequence_valid(p) && next_sequence(p) <= MAX_SEQUENCE {
            json!(next_sequence(p))
        } else {
            Value::Null
        };
        return reply;
    }
    if !sequence_valid(p) {
        return json!({"ok":false,"code":"market_sequence_unavailable","nextRequestSeq":null,
            "why":"Mã giao dịch chợ cần được quản trị viên kiểm tra. Tiền và vật phẩm đang được giữ nguyên."});
    }
    let Some(sequence) = payload
        .get("requestSeq")
        .and_then(Value::as_u64)
        .filter(|sequence| (1..=MAX_SEQUENCE).contains(sequence))
    else {
        return request_error(
            p,
            "market_sequence_required",
            "Hãy mở lại bảng chợ để đồng bộ mã giao dịch.",
        );
    };
    let Some(request) = request else {
        return request_error(
            p,
            "market_sequence_required",
            "Hãy mở lại bảng chợ để đồng bộ mã giao dịch.",
        );
    };
    let key = fingerprint(cmd, payload);
    let transaction = state.transact_market(p, |p| {
        {
            let id = request;
            if let Some(old) = p
                .save
                .get("flags")
                .and_then(|f| f.get("market_requests"))
                .and_then(|r| r.get(id))
            {
                let result = if old.get("request") == Some(&key) {
                    old.get("result")
                        .cloned()
                        .unwrap_or_else(|| fail("Yêu cầu không hợp lệ."))
                } else {
                    fail("Mã yêu cầu đã được sử dụng.")
                };
                return (result, false);
            }
        }
        if sequence < next_sequence(p) {
            return (
                request_error(
                    p,
                    "market_request_expired",
                    "Giao dịch này đã được xử lý. Hãy kiểm tra túi và mở lại bảng chợ.",
                ),
                false,
            );
        }
        if sequence != next_sequence(p) {
            return (
                request_error(
                    p,
                    "market_sequence_conflict",
                    "Hãy đồng bộ bảng chợ trước khi thực hiện giao dịch tiếp theo.",
                ),
                false,
            );
        }
        let mut result = execute(state, p, cmd, payload, AppState::now_ms());
        if result.get("ok").and_then(Value::as_bool) != Some(true) {
            result["nextRequestSeq"] = json!(next_sequence(p));
            return (result, false);
        }
        {
            let id = request;
            if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
                p.save["flags"] = json!({});
            }
            p.save["flags"]["market_sequence"] = json!(sequence);
            result["nextRequestSeq"] = json!(next_sequence(p));
            if !p.save["flags"]
                .get("market_requests")
                .map(Value::is_object)
                .unwrap_or(false)
            {
                p.save["flags"]["market_requests"] = json!({});
            }
            let cache = p.save["flags"]["market_requests"].as_object_mut().unwrap();
            cache.insert(
                id.into(),
                json!({"request":key,"result":result,"sequence":sequence}),
            );
            while cache.len() > MAX_REQUESTS {
                if let Some(first) = cache
                    .iter()
                    .min_by_key(|(_, row)| row["sequence"].as_u64().unwrap_or(0))
                    .map(|(id, _)| id.clone())
                {
                    cache.remove(&first);
                } else {
                    break;
                }
            }
        }
        prune_settled(state);
        (result, true)
    });
    match transaction {
        Ok(result) => {
            if result.get("ok").and_then(Value::as_bool) == Some(true) {
                push_player_state(p, cmd, None);
            }
            result
        }
        Err(error) => {
            tracing::error!(error = %format!("{error:#}"), "Cannot durably confirm market request");
            json!({"ok":false,"retryable":true,"why":"Chưa xác nhận được giao dịch. Vui lòng thử lại cùng mã yêu cầu."})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    // Existing escrow-rule cases use the same sequencing contract as the UI.
    // Explicit protocol/replay tests below call super::handle with raw packets.
    fn handle(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value) -> Value {
        let mut payload = payload.clone();
        if matches!(
            cmd,
            "market.dang" | "market.mua" | "market.rut" | "market.nhan"
        ) {
            let id = payload["requestId"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            let sequence = p.save["flags"]["market_requests"][&id]["request"]["requestSeq"]
                .as_u64()
                .unwrap_or_else(|| next_sequence(p));
            payload["requestId"] = json!(id);
            payload["requestSeq"] = json!(sequence);
        }
        super::handle(state, p, cmd, &payload)
    }

    fn player(state: &std::sync::Arc<AppState>) -> OnlinePlayer {
        let account = state.create_or_get_guest(
            &format!("market-{}", Uuid::new_v4().simple()),
            &crate::config::ServerConfig::default(),
        );
        let mut player = test_support::player(state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id;
        player
    }

    fn post(state: &AppState, seller: &mut OnlinePlayer, request: &str) -> Value {
        handle(
            state,
            seller,
            "market.dang",
            &json!({"itemId":"linh_ngu","qty":2,"price":101,"requestId":request}),
        )
    }

    #[test]
    fn escrow_sale_and_claim_are_exactly_once_and_charge_public_fee() {
        let state = test_support::state();
        let mut seller = player(&state);
        seller.save["bag"] = json!({"linh_ngu":4});
        seller.save["stones"] = json!(0);
        let posted = post(&state, &mut seller, "one");
        assert_eq!(posted["ok"], true);
        assert_eq!(bag_item_count(&seller.save, "linh_ngu"), 2);
        assert_eq!(post(&state, &mut seller, "one"), posted);
        assert_eq!(bag_item_count(&seller.save, "linh_ngu"), 2);
        let id = posted["listingId"].as_str().unwrap();
        let mut buyer = player(&state);
        buyer.save["bag"] = json!({});
        buyer.save["stones"] = json!(1000);
        let request = json!({"listingId":id,"requestId":"buy-one"});
        let bought = handle(&state, &mut buyer, "market.mua", &request);
        assert_eq!(bought["ok"], true);
        assert_eq!(buyer.save["stones"], 899);
        assert_eq!(bag_item_count(&buyer.save, "linh_ngu"), 2);
        assert_eq!(handle(&state, &mut buyer, "market.mua", &request), bought);
        assert_eq!(
            handle(&state, &mut buyer, "market.mua", &json!({"listingId":id}))["ok"],
            false
        );
        assert_eq!(
            handle(&state, &mut seller, "market.cuatoi", &json!({}))["cho"]["stones"],
            91
        );
        assert_eq!(
            handle(&state, &mut seller, "market.nhan", &json!({}))["stones"],
            91
        );
        assert_eq!(seller.save["stones"], 91);
        assert_eq!(
            handle(&state, &mut seller, "market.nhan", &json!({}))["ok"],
            false
        );
        assert_eq!(seller.save["stones"], 91);
    }

    #[test]
    fn locked_and_impossible_orders_leave_save_and_escrow_unchanged() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"] = json!({"linh_ngu":4,"truc_tam":3});
        p.save["bound"] = json!({"linh_ngu":3});
        let before = p.save.clone();
        for request in [
            json!({"itemId":"linh_ngu","qty":2,"price":100}),
            json!({"itemId":"linh_ngu","qty":1,"price":0}),
            json!({"itemId":"linh_ngu","qty":0,"price":100}),
            json!({"itemId":"truc_tam","qty":1,"price":100}),
            json!({"itemId":"not_real","qty":1,"price":100}),
        ] {
            assert_eq!(handle(&state, &mut p, "market.dang", &request)["ok"], false);
            assert_eq!(p.save, before);
            assert!(state.market.is_empty());
        }
    }

    #[test]
    fn expired_items_and_withdrawal_return_only_to_the_seller_once() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"] = json!({"linh_ngu":4});
        let first = post(&state, &mut p, "first");
        let id = first["listingId"].as_str().unwrap();
        assert_eq!(
            handle(&state, &mut p, "market.mua", &json!({"listingId":id}))["ok"],
            false
        );
        state.market.get_mut(id).unwrap().created_at = AppState::now_ms() - TTL_MS - 1;
        let own = handle(&state, &mut p, "market.cuatoi", &json!({}));
        assert_eq!(own["hang"].as_array().unwrap().len(), 1);
        assert_eq!(own["hang"][0]["id"], id);
        assert_eq!(own["hang"][0]["mine"], true);
        assert_eq!(own["dangTreo"], 0);
        assert!(own["hang"][0]["expiresAt"].as_i64().unwrap() <= own["bayGio"].as_i64().unwrap());
        assert_eq!(
            handle(&state, &mut p, "market.xem", &json!({}))["hang"],
            json!([])
        );
        assert_eq!(own["cho"]["items"], json!([["linh_ngu", 2]]));
        assert_eq!(
            handle(&state, &mut p, "market.nhan", &json!({}))["ok"],
            true
        );
        assert_eq!(bag_item_count(&p.save, "linh_ngu"), 4);
        assert_eq!(
            handle(&state, &mut p, "market.nhan", &json!({}))["ok"],
            false
        );
        let second = post(&state, &mut p, "second");
        let id = second["listingId"].as_str().unwrap();
        let mut other = player(&state);
        assert_eq!(
            handle(&state, &mut other, "market.rut", &json!({"listingId":id}))["ok"],
            false
        );
        assert_eq!(
            handle(&state, &mut p, "market.rut", &json!({"listingId":id}))["ok"],
            true
        );
        assert_eq!(
            handle(&state, &mut p, "market.rut", &json!({"listingId":id}))["ok"],
            false
        );
        assert_eq!(bag_item_count(&p.save, "linh_ngu"), 4);
    }

    #[test]
    fn market_filters_and_search_return_the_ui_contract() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"] = json!({"linh_ngu":4});
        post(&state, &mut p, "filter");
        let found = handle(
            &state,
            &mut p,
            "market.xem",
            &json!({"nhom":"vat-pham","tim":"LINH NGU","phu":"duoc_lieu"}),
        );
        assert_eq!(found["hang"].as_array().unwrap().len(), 1);
        assert_eq!(found["dem"]["duoc_lieu"], 1);
        assert_eq!(found["dangTreo"], 1);
        assert_eq!(found["soTrang"], 1);
        assert_eq!(found["hang"][0]["mine"], true);
        assert_eq!(
            handle(&state, &mut p, "market.xem", &json!({"nhom":"trang-bi"}))["hang"],
            json!([])
        );
        assert_eq!(
            handle(
                &state,
                &mut p,
                "market.dang",
                &json!({"itemId":"linh_ngu","qty":1,"price":100,"requestId":"filter"})
            )["ok"],
            false
        );
    }

    #[test]
    fn listing_consumes_only_unbound_copies_and_old_request_cannot_post_twice() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"] = json!({"linh_ngu":5});
        p.save["bound"] = json!({"linh_ngu":3});
        let first = post(&state, &mut p, "unbound");
        let old_sequence = p.save["flags"]["market_sequence"].clone();
        assert_eq!(first["ok"], true);
        assert_eq!(p.save["bound"]["linh_ngu"], 3);
        assert_eq!(bag_item_count(&p.save, "linh_ngu"), 3);
        handle(
            &state,
            &mut p,
            "market.rut",
            &json!({"listingId":first["listingId"]}),
        );
        assert_eq!(bag_item_count(&p.save, "linh_ngu"), 5);
        assert_eq!(p.save["bound"]["linh_ngu"], 3);
        p.save["flags"]["market_requests"] = json!({});
        assert_eq!(
            super::handle(
                &state,
                &mut p,
                "market.dang",
                &json!({"itemId":"linh_ngu", "qty":2,
            "price":101,"requestId":"unbound","requestSeq":old_sequence})
            )["ok"],
            false
        );
        assert_eq!(bag_item_count(&p.save, "linh_ngu"), 5);
    }

    #[test]
    fn ordinary_reload_retains_escrow_and_prunes_consumed_rows() {
        let state = test_support::state();
        let mut seller = player(&state);
        seller.save["bag"] = json!({"linh_ngu":2});
        let posted = post(&state, &mut seller, "reload");
        let id = posted["listingId"].as_str().unwrap();
        let listings = crate::state::test_support::saved_market(&state);
        assert_eq!(listings.len(), 1);
        assert!(!listings[0].claimed);
        let restored = test_support::state();
        let account = state.accounts.get(&seller.user_id).unwrap().value().clone();
        restored.accounts.insert(account.user_id.clone(), account);
        for listing in listings {
            restored.market.insert(listing.id.clone(), listing);
        }
        assert_eq!(
            handle(
                &restored,
                &mut seller,
                "market.rut",
                &json!({"listingId":id})
            )["ok"],
            true
        );
        let listings = crate::state::test_support::saved_market(&restored);
        assert!(listings.is_empty());
        assert_eq!(
            handle(
                &restored,
                &mut seller,
                "market.rut",
                &json!({"listingId":id})
            )["ok"],
            false
        );
    }

    #[tokio::test]
    async fn competing_buyers_in_different_rooms_cannot_buy_the_same_escrow() {
        let state = test_support::state();
        let mut seller = player(&state);
        seller.save["bag"] = json!({"linh_ngu":2});
        let posted = post(&state, &mut seller, "race");
        let id = posted["listingId"].as_str().unwrap();
        let a = state.get_or_create_room("thanh_truc_lam", 1);
        let b = state.get_or_create_room("tan_vien", 1);
        for (room, name) in [(&a, "buyer-a"), (&b, "buyer-b")] {
            let mut p = player(&state);
            p.id = name.into();
            p.save["bag"] = json!({});
            p.save["stones"] = json!(1000);
            room.write().await.players.insert(name.into(), p);
        }
        let payload = json!({"listingId":id,"requestId":"competing-buy","requestSeq":1});
        let (x, y) = tokio::join!(
            super::super::handle_social_cmd(&state, &a, "buyer-a", "market.mua", &payload),
            super::super::handle_social_cmd(&state, &b, "buyer-b", "market.mua", &payload)
        );
        let wins = [x.unwrap(), y.unwrap()]
            .into_iter()
            .filter(|r| r["ok"] == true)
            .count();
        assert_eq!(wins, 1);
        let aa = a.read().await;
        let bb = b.read().await;
        assert_eq!(
            bag_item_count(&aa.players["buyer-a"].save, "linh_ngu")
                + bag_item_count(&bb.players["buyer-b"].save, "linh_ngu"),
            2
        );
    }

    #[test]
    fn market_sequence_prunes_settled_rows_and_rejects_evicted_replay_after_reload() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"] = json!({"linh_ngu":2});
        let first = json!({"itemId":"linh_ngu","qty":2,"price":100,
            "requestId":"first-post","requestSeq":1});
        for turn in 0..(MAX_REQUESTS + 2) {
            let post = if turn == 0 {
                first.clone()
            } else {
                json!({"itemId":"linh_ngu","qty":2,"price":100,
                    "requestId":format!("post-{turn}"),"requestSeq":next_sequence(&p)})
            };
            let posted = super::handle(&state, &mut p, "market.dang", &post);
            assert_eq!(posted["ok"], true, "{posted}");
            let withdraw = json!({"listingId":posted["listingId"],
                "requestId":format!("withdraw-{turn}"),"requestSeq":next_sequence(&p)});
            let withdrawn = super::handle(&state, &mut p, "market.rut", &withdraw);
            assert_eq!(withdrawn["ok"], true, "{withdrawn}");
            assert_eq!(
                super::handle(&state, &mut p, "market.rut", &withdraw),
                withdrawn
            );
            assert_eq!(bag_item_count(&p.save, "linh_ngu"), 2);
            assert!(
                state.market.is_empty(),
                "consumed escrow must not accumulate tombstones"
            );
        }
        assert_eq!(
            p.save["flags"]["market_requests"]
                .as_object()
                .unwrap()
                .len(),
            MAX_REQUESTS
        );
        assert!(p.save["flags"]["market_requests"]
            .get("first-post")
            .is_none());
        let restored = test_support::state();
        let account = crate::state::test_support::saved_accounts(&state)
            .into_iter()
            .find(|account| account.user_id == p.user_id)
            .unwrap();
        p.save = account.save.clone();
        restored.accounts.insert(account.user_id.clone(), account);
        let before = p.save.clone();
        let reply = super::handle(&restored, &mut p, "market.dang", &first);
        assert_eq!(reply["code"], "market_request_expired");
        assert_eq!(p.save, before);
        assert!(restored.market.is_empty());
    }

    #[test]
    fn market_protocol_rejects_legacy_invalid_and_out_of_order_sequences_without_mutation() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"] = json!({"linh_ngu":4});
        let before = p.save.clone();
        for sequence in [
            Value::Null,
            json!(0),
            json!(-1),
            json!(1.5),
            json!(MAX_SEQUENCE + 1),
            json!(2),
        ] {
            let result = super::handle(
                &state,
                &mut p,
                "market.dang",
                &json!({
                "itemId":"linh_ngu","qty":2,"price":100,"requestId":"invalid","requestSeq":sequence}),
            );
            assert_eq!(result["ok"], false, "{result}");
            assert_eq!(result["nextRequestSeq"], 1);
            assert_eq!(p.save, before);
            assert!(state.market.is_empty());
        }
        let result = super::handle(
            &state,
            &mut p,
            "market.dang",
            &json!({
            "itemId":"linh_ngu","qty":2,"price":100,"requestSeq":1}),
        );
        assert_eq!(result["code"], "market_sequence_required");
        assert_eq!(p.save, before);
        assert_eq!(
            super::handle(&state, &mut p, "market.cuatoi", &json!({}))["nextRequestSeq"],
            1
        );
        for watermark in [
            json!(MAX_SEQUENCE),
            json!(MAX_SEQUENCE + 1),
            json!(u64::MAX),
            json!(-1),
            json!("bad"),
        ] {
            p.save["flags"]["market_sequence"] = watermark;
            let before = p.save.clone();
            assert!(
                super::handle(&state, &mut p, "market.cuatoi", &json!({}))["nextRequestSeq"]
                    .is_null()
            );
            let result = super::handle(
                &state,
                &mut p,
                "market.dang",
                &json!({
                "itemId":"linh_ngu","qty":2,"price":100,"requestId":"invalid-state","requestSeq":1}),
            );
            assert_eq!(result["ok"], false);
            assert_eq!(p.save, before);
            assert!(state.market.is_empty());
        }
    }

    #[test]
    fn pending_and_global_market_ceilings_preserve_expired_items_and_sold_proceeds() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"] = json!({"linh_ngu":4});
        for index in 0..MAX_PENDING_LISTINGS {
            state.market.insert(
                format!("pending-{index}"),
                MarketListing {
                    id: format!("pending-{index}"),
                    seller_id: p.id.clone(),
                    seller_name: p.name.clone(),
                    item_id: "linh_ngu".into(),
                    qty: 1,
                    price: 100,
                    created_at: 0,
                    sold: index % 2 == 0,
                    claimed: false,
                    auction: None,
                },
            );
        }
        assert_eq!(post(&state, &mut p, "pending-limit")["ok"], false);
        assert_eq!(state.market.len(), MAX_PENDING_LISTINGS);
        let claim = handle(&state, &mut p, "market.nhan", &json!({}));
        assert_eq!(claim["ok"], true, "{claim}");
        assert_eq!(claim["stones"], (MAX_PENDING_LISTINGS / 2) as i64 * 90);
        assert_eq!(
            bag_item_count(&p.save, "linh_ngu"),
            4 + MAX_PENDING_LISTINGS as u32 / 2
        );
        assert!(state.market.is_empty());
        for index in 0..MAX_MARKET_ROWS {
            state.market.insert(
                format!("global-{index}"),
                MarketListing {
                    id: format!("global-{index}"),
                    seller_id: "other".into(),
                    seller_name: "Other".into(),
                    item_id: "linh_ngu".into(),
                    qty: 1,
                    price: 100,
                    created_at: 0,
                    sold: false,
                    claimed: false,
                    auction: None,
                },
            );
        }
        let before = p.save.clone();
        assert_eq!(post(&state, &mut p, "global-limit")["ok"], false);
        assert_eq!(p.save, before);
        assert_eq!(state.market.len(), MAX_MARKET_ROWS);
    }

    fn inventory_with_slots(state: &AppState, slots: usize, excluded: &[&str]) -> Value {
        let bag: serde_json::Map<String, Value> = state.game_data["ITEMS"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|id| !excluded.contains(&id.as_str()))
            .take(slots)
            .map(|id| (id.clone(), json!(1)))
            .collect();
        assert_eq!(
            bag.len(),
            slots,
            "use real catalog entries for every occupied slot"
        );
        Value::Object(bag)
    }

    fn escrow_snapshot(state: &AppState) -> BTreeMap<String, Value> {
        state
            .market
            .iter()
            .map(|row| (row.id.clone(), serde_json::to_value(row.value()).unwrap()))
            .collect()
    }

    fn persist_fixture(state: &AppState, player: &mut OnlinePlayer) {
        state
            .transact_market(player, |_| (json!({"ok":true}), true))
            .unwrap();
    }

    #[test]
    fn own_market_shows_expired_ordinary_escrow_without_using_active_listing_slots() {
        let state = test_support::state();
        let mut seller = player(&state);
        let now = AppState::now_ms();
        for (id, owner, sold, claimed, auction, created_at) in [
            ("active", true, false, false, false, now),
            ("expired-a", true, false, false, false, 0),
            ("expired-b", true, false, false, false, 0),
            ("sold", true, true, false, false, 0),
            ("claimed", true, false, true, false, 0),
            ("auction", true, false, false, true, now),
            ("other-owner", false, false, false, false, now),
        ] {
            state.market.insert(
                id.into(),
                MarketListing {
                    id: id.into(),
                    seller_id: if owner {
                        seller.id.clone()
                    } else {
                        "other".into()
                    },
                    seller_name: seller.name.clone(),
                    item_id: "linh_ngu".into(),
                    qty: 1,
                    price: 101,
                    created_at,
                    sold,
                    claimed,
                    auction: auction.then(|| json!({"version":1})),
                },
            );
        }
        let own = super::handle(&state, &mut seller, "market.cuatoi", &json!({}));
        let ids: Vec<_> = own["hang"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["active", "expired-a", "expired-b"]);
        assert!(own["hang"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["mine"] == true));
        assert_eq!(own["dangTreo"], 1);
        assert_eq!(own["tong"], 3);
        let public = super::handle(&state, &mut seller, "market.xem", &json!({}));
        assert_eq!(public["hang"].as_array().unwrap().len(), 2);
        assert!(public["hang"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| { row["id"] == "active" || row["id"] == "other-owner" }));
        assert_eq!(public["dangTreo"], 1);
    }

    #[test]
    fn expired_same_item_stacks_remain_individually_withdrawable_across_failures_and_restart() {
        let state = test_support::state();
        let mut seller = player(&state);
        seller.save["bag"] = json!({});
        seller.save["bagSlots"] = json!(90);
        seller.save["stones"] = json!(777);
        for id in ["expired-a", "expired-b"] {
            state.market.insert(
                id.into(),
                MarketListing {
                    id: id.into(),
                    seller_id: seller.id.clone(),
                    seller_name: seller.name.clone(),
                    item_id: "linh_ngu".into(),
                    qty: 6000,
                    price: 101,
                    created_at: 0,
                    sold: false,
                    claimed: false,
                    auction: None,
                },
            );
        }
        persist_fixture(&state, &mut seller);
        let own = super::handle(&state, &mut seller, "market.cuatoi", &json!({}));
        assert_eq!(own["hang"].as_array().unwrap().len(), 2);
        assert_eq!(own["dangTreo"], 0);
        assert_eq!(own["cho"]["items"], json!([["linh_ngu", 12000]]));
        let escrow = escrow_snapshot(&state);
        let before = seller.save.clone();
        let aggregate = json!({"requestId":"aggregate-overflow","requestSeq":1});
        assert_eq!(
            super::handle(&state, &mut seller, "market.nhan", &aggregate)["ok"],
            false
        );
        assert_eq!(
            seller.save, before,
            "an empty bag still cannot hold a 12000 stack"
        );
        assert_eq!(escrow_snapshot(&state), escrow);

        seller.save["bag"] = inventory_with_slots(&state, 90, &["linh_ngu"]);
        persist_fixture(&state, &mut seller);
        let first =
            json!({"listingId":"expired-a","requestId":"withdraw-expired-a","requestSeq":1});
        let before = seller.save.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        seller.tx = tx;
        assert_eq!(
            super::handle(&state, &mut seller, "market.rut", &first)["ok"],
            false
        );
        assert_eq!(seller.save, before);
        assert_eq!(escrow_snapshot(&state), escrow);
        assert!(
            rx.try_recv().is_err(),
            "full bag cannot publish a withdrawal"
        );

        let occupied = seller.save["bag"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        seller.save["bag"]
            .as_object_mut()
            .unwrap()
            .remove(&occupied);
        persist_fixture(&state, &mut seller);
        let before = seller.save.clone();
        test_support::fail_writes(&state, true);
        let failed = super::handle(&state, &mut seller, "market.rut", &first);
        assert_eq!(failed["ok"], false, "{failed}");
        assert_eq!(failed["retryable"], true);
        assert_eq!(seller.save, before);
        assert_eq!(escrow_snapshot(&state), escrow);
        assert!(
            rx.try_recv().is_err(),
            "failed save cannot publish a withdrawal"
        );
        test_support::fail_writes(&state, false);

        let restarted = test_support::restart(&state);
        seller.save = restarted
            .accounts
            .get(&seller.user_id)
            .unwrap()
            .save
            .clone();
        let returned = super::handle(&restarted, &mut seller, "market.rut", &first);
        assert_eq!(returned["ok"], true, "{returned}");
        assert_eq!(seller.save["bag"]["linh_ngu"], 6000);
        assert_eq!(seller.save["stones"], 777);
        assert_eq!(
            super::handle(&restarted, &mut seller, "market.rut", &first),
            returned
        );
        assert_eq!(seller.save["bag"]["linh_ngu"], 6000);
        let own = super::handle(&restarted, &mut seller, "market.cuatoi", &json!({}));
        assert_eq!(own["hang"].as_array().unwrap().len(), 1);
        assert_eq!(own["hang"][0]["id"], "expired-b");
        assert_eq!(own["cho"]["items"], json!([["linh_ngu", 6000]]));
        assert_eq!(own["dangTreo"], 0);

        let second =
            json!({"listingId":"expired-b","requestId":"withdraw-expired-b","requestSeq":2});
        let before = seller.save.clone();
        let remaining = escrow_snapshot(&restarted);
        assert_eq!(
            super::handle(&restarted, &mut seller, "market.rut", &second)["ok"],
            false
        );
        assert_eq!(
            seller.save, before,
            "the second row cannot overflow the existing stack"
        );
        assert_eq!(escrow_snapshot(&restarted), remaining);
        assert!(remove_bag_item(&mut seller.save, "linh_ngu", 6000));
        persist_fixture(&restarted, &mut seller);
        let restarted = test_support::restart(&restarted);
        seller.save = restarted
            .accounts
            .get(&seller.user_id)
            .unwrap()
            .save
            .clone();
        assert_eq!(
            super::handle(&restarted, &mut seller, "market.rut", &first),
            returned
        );
        assert_eq!(
            bag_item_count(&seller.save, "linh_ngu"),
            0,
            "old receipt cannot restore spent items"
        );
        let returned = super::handle(&restarted, &mut seller, "market.rut", &second);
        assert_eq!(returned["ok"], true, "{returned}");
        assert_eq!(seller.save["bag"]["linh_ngu"], 6000);
        assert_eq!(seller.save["stones"], 777);
        assert!(restarted.market.is_empty());
        let restarted = test_support::restart(&restarted);
        seller.save = restarted
            .accounts
            .get(&seller.user_id)
            .unwrap()
            .save
            .clone();
        assert_eq!(
            super::handle(&restarted, &mut seller, "market.rut", &second),
            returned
        );
        assert_eq!(seller.save["bag"]["linh_ngu"], 6000);
        let own = super::handle(&restarted, &mut seller, "market.cuatoi", &json!({}));
        assert_eq!(own["hang"], json!([]));
        assert!(own["cho"].is_null());
        assert_eq!(own["dangTreo"], 0);
    }

    #[test]
    fn market_full_bag_buy_preserves_money_and_escrow_then_retries_after_restart() {
        let state = test_support::state();
        let mut seller = player(&state);
        seller.save["bag"] = json!({"linh_ngu":2});
        let posted = post(&state, &mut seller, "capacity-buy");
        assert_eq!(posted["ok"], true);
        let mut buyer = player(&state);
        buyer.save["bagSlots"] = json!(90);
        buyer.save["bag"] = inventory_with_slots(&state, 90, &["linh_ngu"]);
        buyer.save["stones"] = json!(1000);
        persist_fixture(&state, &mut buyer);
        let before = buyer.save.clone();
        let before_account = state.accounts.get(&buyer.user_id).unwrap().save.clone();
        let before_escrow = escrow_snapshot(&state);
        let payload =
            json!({"listingId":posted["listingId"],"requestId":"buy-capacity","requestSeq":1});
        let failed = super::handle(&state, &mut buyer, "market.mua", &payload);
        assert_eq!(failed["ok"], false, "{failed}");
        assert_eq!(buyer.save, before);
        assert_eq!(
            state.accounts.get(&buyer.user_id).unwrap().save,
            before_account
        );
        assert_eq!(escrow_snapshot(&state), before_escrow);

        let first = buyer.save["bag"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        buyer.save["bag"].as_object_mut().unwrap().remove(&first);
        persist_fixture(&state, &mut buyer);
        let restarted = test_support::restart(&state);
        buyer.save = restarted.accounts.get(&buyer.user_id).unwrap().save.clone();
        let bought = super::handle(&restarted, &mut buyer, "market.mua", &payload);
        assert_eq!(bought["ok"], true, "{bought}");
        assert_eq!(buyer.save["stones"], 899);
        assert_eq!(buyer.save["bag"]["linh_ngu"], 2);
        assert_eq!(buyer.save["bag"].as_object().unwrap().len(), 90);
        assert_eq!(
            super::handle(&restarted, &mut buyer, "market.mua", &payload),
            bought
        );
        assert_eq!(buyer.save["stones"], 899);
        assert_eq!(buyer.save["bag"]["linh_ngu"], 2);
        assert!(
            restarted
                .market
                .get(posted["listingId"].as_str().unwrap())
                .unwrap()
                .sold
        );
    }

    #[test]
    fn market_full_bag_withdraw_and_expired_claim_keep_items_until_space_is_freed() {
        for command in ["market.rut", "market.nhan"] {
            let state = test_support::state();
            let mut seller = player(&state);
            seller.save["bag"] = json!({"linh_ngu":2});
            let posted = post(&state, &mut seller, "capacity-return");
            assert_eq!(posted["ok"], true);
            if command == "market.nhan" {
                state
                    .market
                    .get_mut(posted["listingId"].as_str().unwrap())
                    .unwrap()
                    .created_at = 0;
            }
            seller.save["bagSlots"] = json!(90);
            seller.save["bag"] = inventory_with_slots(&state, 90, &["linh_ngu"]);
            seller.save["stones"] = json!(0);
            persist_fixture(&state, &mut seller);
            let before = seller.save.clone();
            let escrow = escrow_snapshot(&state);
            let payload = json!({"listingId":posted["listingId"],"requestId":"return-capacity","requestSeq":2});
            let failed = super::handle(&state, &mut seller, command, &payload);
            assert_eq!(failed["ok"], false, "{command}: {failed}");
            assert_eq!(seller.save, before);
            assert_eq!(escrow_snapshot(&state), escrow);

            let first = seller.save["bag"]
                .as_object()
                .unwrap()
                .keys()
                .next()
                .unwrap()
                .clone();
            seller.save["bag"].as_object_mut().unwrap().remove(&first);
            persist_fixture(&state, &mut seller);
            let restarted = test_support::restart(&state);
            seller.save = restarted
                .accounts
                .get(&seller.user_id)
                .unwrap()
                .save
                .clone();
            let returned = super::handle(&restarted, &mut seller, command, &payload);
            assert_eq!(returned["ok"], true, "{command}: {returned}");
            assert_eq!(seller.save["bag"]["linh_ngu"], 2);
            assert_eq!(seller.save["stones"], 0);
            assert!(restarted.market.is_empty());
            assert_eq!(
                super::handle(&restarted, &mut seller, command, &payload),
                returned
            );
            assert_eq!(seller.save["bag"]["linh_ngu"], 2);
        }
    }

    #[test]
    fn market_incoming_stacks_cap_at_9999_but_can_fill_an_existing_full_bag_slot() {
        for command in ["market.mua", "market.rut", "market.nhan"] {
            let state = test_support::state();
            let mut seller = player(&state);
            seller.save["bag"] = json!({"linh_ngu":2});
            let posted = post(&state, &mut seller, "stack-limit");
            assert_eq!(posted["ok"], true);
            if command == "market.nhan" {
                state
                    .market
                    .get_mut(posted["listingId"].as_str().unwrap())
                    .unwrap()
                    .created_at = 0;
            }
            let mut recipient = if command == "market.mua" {
                player(&state)
            } else {
                seller
            };
            recipient.save["bagSlots"] = json!(90);
            recipient.save["bag"] = inventory_with_slots(&state, 89, &["linh_ngu"]);
            recipient.save["bag"]["linh_ngu"] = json!(9998);
            recipient.save["bound"] = json!({"linh_ngu":10});
            recipient.save["stones"] = json!(1000);
            persist_fixture(&state, &mut recipient);
            let before = recipient.save.clone();
            let escrow = escrow_snapshot(&state);
            let sequence = next_sequence(&recipient);
            let payload = json!({"listingId":posted["listingId"],"requestId":"stack-capacity","requestSeq":sequence});
            let failed = super::handle(&state, &mut recipient, command, &payload);
            assert_eq!(failed["ok"], false, "{command}: {failed}");
            assert_eq!(recipient.save, before);
            assert_eq!(escrow_snapshot(&state), escrow);

            recipient.save["bag"]["linh_ngu"] = json!(9997);
            persist_fixture(&state, &mut recipient);
            let accepted = super::handle(&state, &mut recipient, command, &payload);
            assert_eq!(accepted["ok"], true, "{command}: {accepted}");
            assert_eq!(recipient.save["bag"]["linh_ngu"], 9999);
            assert_eq!(recipient.save["bag"].as_object().unwrap().len(), 90);
            assert_eq!(recipient.save["bound"]["linh_ngu"], 10);
            assert_eq!(
                super::handle(&state, &mut recipient, command, &payload),
                accepted
            );
            assert_eq!(recipient.save["bag"]["linh_ngu"], 9999);
        }
    }

    #[test]
    fn market_batch_claim_preflights_all_slots_and_keeps_money_and_escrow_on_write_failure() {
        let state = test_support::state();
        let mut seller = player(&state);
        seller.save["bagSlots"] = json!(90);
        seller.save["bag"] = inventory_with_slots(&state, 89, &["linh_ngu", "huyen_thiet_khoang"]);
        seller.save["stones"] = json!(777);
        for (id, item, sold) in [
            ("expired-fish", "linh_ngu", false),
            ("expired-ore", "huyen_thiet_khoang", false),
            ("sold-fish", "linh_ngu", true),
        ] {
            state.market.insert(
                id.into(),
                MarketListing {
                    id: id.into(),
                    seller_id: seller.id.clone(),
                    seller_name: seller.name.clone(),
                    item_id: item.into(),
                    qty: 2,
                    price: 101,
                    created_at: 0,
                    sold,
                    claimed: false,
                    auction: None,
                },
            );
        }
        persist_fixture(&state, &mut seller);
        let payload = json!({"requestId":"batch-capacity","requestSeq":1});
        let before = seller.save.clone();
        let escrow = escrow_snapshot(&state);
        let failed = super::handle(&state, &mut seller, "market.nhan", &payload);
        assert_eq!(
            failed["ok"], false,
            "two new kinds need two free slots: {failed}"
        );
        assert_eq!(seller.save, before);
        assert_eq!(escrow_snapshot(&state), escrow);

        let first = seller.save["bag"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        seller.save["bag"].as_object_mut().unwrap().remove(&first);
        persist_fixture(&state, &mut seller);
        let before = seller.save.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        seller.tx = tx;
        test_support::fail_writes(&state, true);
        let failed = super::handle(&state, &mut seller, "market.nhan", &payload);
        assert_eq!(failed["ok"], false, "{failed}");
        assert_eq!(seller.save, before);
        assert_eq!(escrow_snapshot(&state), escrow);
        assert!(
            rx.try_recv().is_err(),
            "failed claim cannot publish rewards"
        );

        test_support::fail_writes(&state, false);
        let restarted = test_support::restart(&state);
        seller.save = restarted
            .accounts
            .get(&seller.user_id)
            .unwrap()
            .save
            .clone();
        let claimed = super::handle(&restarted, &mut seller, "market.nhan", &payload);
        assert_eq!(claimed["ok"], true, "{claimed}");
        assert_eq!(seller.save["stones"], 868);
        assert_eq!(seller.save["bag"]["linh_ngu"], 2);
        assert_eq!(seller.save["bag"]["huyen_thiet_khoang"], 2);
        assert_eq!(seller.save["bag"].as_object().unwrap().len(), 90);
        assert!(restarted.market.is_empty());
        assert_eq!(
            super::handle(&restarted, &mut seller, "market.nhan", &payload),
            claimed
        );
        assert_eq!(seller.save["stones"], 868);
        assert_eq!(seller.save["bag"]["linh_ngu"], 2);
        assert_eq!(seller.save["bag"]["huyen_thiet_khoang"], 2);
    }
}

fn execute(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value, now: i64) -> Value {
    match cmd {
        "market.xem" | "market.cuatoi" => {
            let mine = cmd == "market.cuatoi";
            let selected_group = payload.get("nhom").and_then(Value::as_str).unwrap_or("");
            if !selected_group.is_empty()
                && !["trang-bi", "vat-pham", "dao-thuat"].contains(&selected_group)
            {
                return fail("Nhóm vật phẩm không hợp lệ.");
            }
            let query = searchable(
                payload
                    .get("tim")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim(),
            );
            if query.chars().count() > 40 {
                return fail("Từ khoá quá dài.");
            }
            let sub = payload.get("phu").and_then(Value::as_str).unwrap_or("");
            let mut counts = BTreeMap::<String, usize>::new();
            let mut listings = Vec::new();
            let mut own_count = 0;
            for entry in state.market.iter() {
                let m = entry.value();
                let active = available(m, now);
                if active && m.seller_id == p.id {
                    own_count += 1;
                }
                // Owners must be able to reclaim each expired escrow row when
                // the aggregate claim cannot fit in the inventory stack limit.
                if (mine && (m.auction.is_some() || m.sold || m.claimed || m.seller_id != p.id))
                    || (!mine && !active)
                {
                    continue;
                }
                let Some(def) = state.game_data.get("ITEMS").and_then(|i| i.get(&m.item_id)) else {
                    continue;
                };
                if !mine && !selected_group.is_empty() && group(def) != selected_group {
                    continue;
                }
                let name = def
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(&m.item_id);
                if !query.is_empty()
                    && !searchable(name).contains(&query)
                    && !searchable(&m.item_id).contains(&query)
                {
                    continue;
                }
                *counts.entry("tatca".into()).or_default() += 1;
                *counts.entry(subgroup(def).into()).or_default() += 1;
                if !mine && !sub.is_empty() && subgroup(def) != sub {
                    continue;
                }
                listings.push(m.clone());
            }
            let sort = payload.get("sap").and_then(Value::as_str).unwrap_or("moi");
            listings.sort_by(|a, b| {
                let order =
                    match sort {
                        "re" => (a.price as i128 * b.qty as i128)
                            .cmp(&(b.price as i128 * a.qty as i128)),
                        "dat" => (b.price as i128 * a.qty as i128)
                            .cmp(&(a.price as i128 * b.qty as i128)),
                        _ => b.created_at.cmp(&a.created_at),
                    };
                order.then_with(|| a.id.cmp(&b.id))
            });
            let total = listings.len();
            let pages = if mine {
                1
            } else {
                total.div_ceil(PAGE_SIZE).max(1)
            };
            let page = if mine {
                0
            } else {
                (payload.get("trang").and_then(Value::as_u64).unwrap_or(0) as usize).min(pages - 1)
            };
            let items: Vec<Value> = listings
                .iter()
                .skip(page * PAGE_SIZE)
                .take(if mine { usize::MAX } else { PAGE_SIZE })
                .map(|m| listing_packet(m, &p.id))
                .collect();
            json!({"ok":true,"hang":items,"bayGio":now,"trang":page,"soTrang":pages,"tong":total,
                "dangTreo":own_count,"dem":counts,"cho":pending(state,&p.id,now)})
        }
        "market.dang" => {
            let Some(item) = payload.get("itemId").and_then(Value::as_str) else {
                return fail("Thiếu vật phẩm.");
            };
            if let Err(why) = tradable(state, item) {
                return fail(why);
            }
            let Some(qty) = payload
                .get("qty")
                .and_then(Value::as_u64)
                .filter(|q| (1..=9999).contains(q))
            else {
                return fail("Số lượng không hợp lệ.");
            };
            let Some(price) = payload
                .get("price")
                .and_then(Value::as_i64)
                .filter(|n| (10..=100_000_000).contains(n))
            else {
                return fail("Giá phải từ 10 tới 100.000.000 Linh Thạch.");
            };
            if state
                .market
                .iter()
                .filter(|m| m.seller_id == p.id && available(m.value(), now))
                .count()
                >= MAX_LISTINGS
            {
                return fail("Mỗi người chỉ treo tối đa 10 món.");
            }
            if state
                .market
                .iter()
                .filter(|listing| {
                    listing.auction.is_none() && listing.seller_id == p.id && !listing.claimed
                })
                .count()
                >= MAX_PENDING_LISTINGS
            {
                return fail("Hãy nhận tiền và vật phẩm chờ nhận trước khi đăng thêm hàng.");
            }
            if state
                .market
                .iter()
                .filter(|listing| !listing.claimed || listing.auction.is_some())
                .count()
                >= MAX_MARKET_ROWS
            {
                return fail("Chợ đang đầy. Hãy nhận hàng chờ hoặc thử lại sau.");
            }
            let bound = p
                .save
                .get("bound")
                .and_then(|b| b.get(item))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            if u64::from(bag_item_count(&p.save, item)).saturating_sub(bound) < qty {
                return fail("Không đủ vật phẩm giao dịch được trong túi.");
            }
            let listing_id = if let Some(request) = payload
                .get("requestId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                let digest =
                    Sha256::digest(format!("{}:{}:{}", p.id.len(), p.id, request).as_bytes());
                format!("cho_{}", hex::encode(digest))
            } else {
                format!("cho_{}", Uuid::new_v4().simple())
            };
            if state.market.contains_key(&listing_id) {
                return fail("Mã đăng bán này đã được sử dụng.");
            }
            let listing = MarketListing {
                id: listing_id,
                seller_id: p.id.clone(),
                seller_name: p.name.clone(),
                item_id: item.into(),
                qty: qty as u32,
                price,
                created_at: now,
                sold: false,
                claimed: false,
                auction: None,
            };
            if !remove_bag_item(&mut p.save, item, qty as u32) {
                return fail("Không đủ vật phẩm.");
            }
            // Inventory.remove normally consumes bound copies first. Escrow
            // accepts only the unbound copies validated above, so retain every
            // binding on the copies that stayed in the seller's bag.
            if bound > 0 {
                if !p.save.get("bound").map(Value::is_object).unwrap_or(false) {
                    p.save["bound"] = json!({});
                }
                p.save["bound"][item] = json!(bound.min(u64::from(bag_item_count(&p.save, item))));
            }
            let packet = listing_packet(&listing, &p.id);
            state.market.insert(listing.id.clone(), listing);
            json!({"ok":true,"hang":packet,"listingId":packet["id"],"fee":(price/10).max(1),"payout":price-(price/10).max(1)})
        }
        "market.mua" | "market.rut" => {
            let Some(id) = payload.get("listingId").and_then(Value::as_str) else {
                return fail("Thiếu mã hàng.");
            };
            let Some(mut m) = state.market.get_mut(id) else {
                return fail("Món hàng không còn.");
            };
            if m.auction.is_some() {
                return fail("Phiên đấu giá chỉ được xử lý tại Đấu Giá Các.");
            }
            if m.claimed || m.sold {
                return fail("Món hàng đã được xử lý.");
            }
            if cmd == "market.rut" {
                if m.seller_id != p.id {
                    return fail("Đây không phải hàng của ngươi.");
                }
                if !can_receive_items(state, &p.save, [(m.item_id.as_str(), m.qty)]) {
                    return fail("Túi đã đầy.");
                }
                add_bag_item(&mut p.save, &m.item_id, m.qty);
                m.claimed = true;
            } else {
                if m.seller_id == p.id {
                    return fail("Không thể mua hàng của chính mình.");
                }
                if !available(&m, now) {
                    return fail("Món hàng đã hết hạn.");
                }
                if p.save.get("stones").and_then(Value::as_i64).unwrap_or(0) < m.price {
                    return fail("Không đủ Linh Thạch.");
                }
                if !can_receive_items(state, &p.save, [(m.item_id.as_str(), m.qty)]) {
                    return fail("Túi đã đầy.");
                }
                add_stones(&mut p.save, -m.price);
                add_bag_item(&mut p.save, &m.item_id, m.qty);
                m.sold = true;
            }
            json!({"ok":true,"listingId":id,"itemId":m.item_id,"qty":m.qty,"stones":p.save["stones"]})
        }
        "market.nhan" => {
            let claims: Vec<MarketListing> = state
                .market
                .iter()
                .filter(|m| {
                    m.auction.is_none()
                        && m.seller_id == p.id
                        && !m.claimed
                        && (m.sold || !available(m.value(), now))
                })
                .map(|m| m.value().clone())
                .collect();
            if claims.is_empty() {
                return fail("Không có tiền hoặc vật phẩm chờ nhận.");
            }
            let mut stones = 0_i64;
            let mut items = BTreeMap::<String, u32>::new();
            for m in &claims {
                if m.sold {
                    let Some(total) = stones.checked_add(m.price - (m.price / 10).max(1)) else {
                        return fail("Số Linh Thạch vượt giới hạn.");
                    };
                    stones = total;
                } else {
                    let n = items.entry(m.item_id.clone()).or_default();
                    let Some(total) = n.checked_add(m.qty) else {
                        return fail("Số vật phẩm vượt giới hạn.");
                    };
                    *n = total;
                }
            }
            if p.save
                .get("stones")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .checked_add(stones)
                .is_none()
            {
                return fail("Số Linh Thạch vượt giới hạn.");
            }
            if !can_receive_items(
                state,
                &p.save,
                items.iter().map(|(id, n)| (id.as_str(), *n)),
            ) {
                return fail("Túi đã đầy.");
            }
            for m in &claims {
                if let Some(mut listing) = state.market.get_mut(&m.id) {
                    listing.claimed = true;
                }
            }
            add_stones(&mut p.save, stones);
            for (id, n) in &items {
                add_bag_item(&mut p.save, id, *n);
            }
            json!({"ok":true,"stones":stones,"items":items.into_iter().map(|(id,n)|json!([id,n])).collect::<Vec<_>>(),"cho":null})
        }
        _ => fail("Lệnh chợ không hợp lệ."),
    }
}
