//! Public-auction protocol and price rules from DauGia/DauGiaUI. The offer
//! rotation, escrow schema and settlement policy are explicit local rules;
//! see the local-rule boundary in workspace PROJECT_STATUS.md. No client
//! controls reward identity.
use super::public_rules::{add_bound, can_add, fail};
use crate::state::{all_realm_stats, AppState, MarketListing, OnlinePlayer};
use crate::systems::combat::{add_bag_item, push_player_state};
use anyhow::{ensure, Context};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const PREFIX: &str = "auction:public:";
const OWNER: &str = "system:public-auction";
const MAX_PRICE: i64 = 100_000_000;
const MAX_SAFE: i64 = 9_007_199_254_740_991;
const WINDOW: i64 = 30 * 60_000;
const EXTENSION: i64 = 60_000;
const HISTORY: i64 = 86_400_000;
const MAX_BIDS: u32 = 1024;
const MAX_UNSETTLED_LOTS: usize = 128;
const MAX_ACCOUNT_UNSETTLED_LOTS: usize = 32;

fn unsettled(lot: &Lot) -> bool {
    !lot.refunds.is_empty() || (lot.top.is_some() && !lot.winner_claimed)
}

fn account_unsettled(lot: &Lot, uid: &str) -> bool {
    lot.refunds.contains_key(uid)
        || (lot.top.as_ref().is_some_and(|bid| bid.uid == uid) && !lot.winner_claimed)
}
// Local server offers: catalog identities, quantities and opening prices are
// fixed here, never accepted from a packet or inferred from a client reward.
const OFFERS: [(&str, u32, i64); 6] = [
    ("linh_ngu", 10, 1000),
    ("luc_tinh_thach", 1, 2000),
    ("tu_khi_dan", 5, 750),
    ("tran_than_thach", 3, 1200),
    ("ngu_hanh_thao", 5, 1500),
    ("bao_menh_phu", 1, 2000),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bid {
    uid: String,
    name: String,
    price: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    price: i64,
    result: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lot {
    version: u8,
    start: i64,
    end: i64,
    opening: i64,
    step: i64,
    realm: Option<String>,
    bound: bool,
    top: Option<Bid>,
    bids: u32,
    recent: Vec<Bid>,
    refunds: BTreeMap<String, i64>,
    receipts: BTreeMap<String, Receipt>,
    closed: Option<i64>,
    winner_claimed: bool,
}

#[derive(Clone)]
struct Entry {
    listing: MarketListing,
    lot: Lot,
}
type Book = BTreeMap<String, Entry>;
type Items = BTreeMap<(String, bool), u32>;

pub(super) fn handles(cmd: &str) -> bool {
    matches!(cmd, "daugia.xem" | "daugia.tra" | "daugia.nhan")
}

fn wallet(save: &Value) -> anyhow::Result<i64> {
    match save.get("stones") {
        None => Ok(0),
        Some(value) => value
            .as_i64()
            .filter(|n| (0..=MAX_SAFE).contains(n))
            .context("Số Linh Thạch không hợp lệ."),
    }
}

fn next_price(lot: &Lot) -> i64 {
    lot.top.as_ref().map_or(lot.opening, |top| {
        top.price + lot.step.max((top.price * 3 + 99) / 100)
    })
}

fn validate(state: &AppState, entry: &Entry) -> anyhow::Result<()> {
    let m = &entry.listing;
    let lot = &entry.lot;
    ensure!(
        m.id.starts_with(PREFIX)
            && m.seller_id == OWNER
            && !m.sold
            && !m.claimed
            && state.game_data["ITEMS"].get(&m.item_id).is_some()
            && (1..=9999).contains(&m.qty)
            && lot.version == 1
            && lot.start >= 0
            && lot.end > lot.start
            && lot.end <= MAX_SAFE
            && m.created_at == lot.start
            && m.price == lot.opening
            && (10..=MAX_PRICE).contains(&lot.opening)
            && (1..=MAX_PRICE).contains(&lot.step)
            && lot.bids <= MAX_BIDS
            && lot.receipts.len() <= MAX_BIDS as usize
            && lot.recent.len() <= 4,
        "Dữ liệu phiên đấu giá không hợp lệ."
    );
    ensure!(
        lot.closed.is_none_or(|closed| closed == lot.end)
            && (!lot.winner_claimed || (lot.top.is_some() && lot.closed.is_some())),
        "Dữ liệu kết phiên không hợp lệ."
    );
    ensure!(
        lot.realm
            .as_ref()
            .is_none_or(|id| all_realm_stats().iter().any(|r| r.id == *id)),
        "Cảnh giới phiên không hợp lệ."
    );
    let valid_bid = |b: &Bid| {
        !b.uid.is_empty() && b.uid.len() <= 128 && (lot.opening..=MAX_PRICE).contains(&b.price)
    };
    ensure!(
        lot.top.as_ref().is_none_or(valid_bid)
            && lot.recent.iter().all(valid_bid)
            && (lot.top.is_some() == (lot.bids > 0)),
        "Dữ liệu giá đấu không hợp lệ."
    );
    ensure!(
        lot.refunds
            .iter()
            .all(|(uid, n)| !uid.is_empty() && uid.len() <= 128 && (1..=MAX_SAFE).contains(n))
            && lot
                .receipts
                .values()
                .all(|r| (10..=MAX_PRICE).contains(&r.price) && r.result["ok"] == true),
        "Dữ liệu tiền chờ nhận không hợp lệ."
    );
    Ok(())
}

fn load(state: &AppState) -> anyhow::Result<Book> {
    let mut book = Book::new();
    for row in state.market.iter() {
        let Some(metadata) = &row.auction else {
            continue;
        };
        let entry = Entry {
            listing: row.value().clone(),
            lot: serde_json::from_value(metadata.clone())
                .context("Không đọc được phiên đấu giá.")?,
        };
        validate(state, &entry)?;
        book.insert(entry.listing.id.clone(), entry);
    }
    Ok(book)
}

fn prepare(state: &AppState, book: &mut Book, now: i64) -> anyhow::Result<bool> {
    ensure!(
        (0..=MAX_SAFE - 3 * WINDOW).contains(&now),
        "Thời gian đấu giá không hợp lệ."
    );
    let mut changed = false;
    for entry in book.values_mut() {
        if entry.lot.closed.is_none() && now >= entry.lot.end {
            entry.lot.closed = Some(entry.lot.end);
            changed = true;
        }
    }
    let slot = now / WINDOW;
    let ordinary_rows = state
        .market
        .iter()
        .filter(|row| row.auction.is_none() && !row.claimed)
        .count();
    for offset in 0..3 {
        let index = slot + offset;
        let id = format!("{PREFIX}{index}");
        if book.contains_key(&id) {
            continue;
        }
        // Existing escrow is never discarded to make room. Claims and views
        // must remain available while the shared market is at its ceiling.
        if ordinary_rows.saturating_add(book.len()) >= super::market::MAX_MARKET_ROWS {
            continue;
        }
        ensure!(!state.market.contains_key(&id), "Mã phiên đã bị sử dụng.");
        let (item, qty, opening) = OFFERS[index as usize % OFFERS.len()];
        ensure!(
            state.game_data["ITEMS"].get(item).is_some(),
            "Vật phẩm đấu giá chưa được cấu hình."
        );
        let start = index * WINDOW;
        let entry = Entry {
            listing: MarketListing {
                id: id.clone(),
                seller_id: OWNER.into(),
                seller_name: "Đấu Giá Các".into(),
                item_id: item.into(),
                qty,
                price: opening,
                created_at: start,
                sold: false,
                claimed: false,
                auction: None,
            },
            lot: Lot {
                version: 1,
                start,
                end: start + WINDOW,
                opening,
                step: ((opening + 10) / 20).max(1),
                realm: None,
                bound: true,
                top: None,
                bids: 0,
                recent: Vec::new(),
                refunds: BTreeMap::new(),
                receipts: BTreeMap::new(),
                closed: None,
                winner_claimed: false,
            },
        };
        validate(state, &entry)?;
        book.insert(id, entry);
        changed = true;
    }
    ensure!(
        book.values().filter(|e| e.lot.closed.is_none()).count() <= 20,
        "Đang có quá nhiều phiên đấu giá."
    );
    Ok(changed)
}

fn packet(entry: &Entry, uid: &str, now: i64) -> Value {
    let lot = &entry.lot;
    let top = lot
        .top
        .as_ref()
        .map(|b| json!({"ten":b.name,"gia":b.price}));
    json!({"ma":entry.listing.id,"itemId":entry.listing.item_id,"n":entry.listing.qty,
        "giaKhoi":lot.opening,"buoc":lot.step,"toiThieu":next_price(lot).min(MAX_PRICE),
        "batDau":lot.start,"ketThuc":lot.end,"canhGioi":lot.realm,"khoa":lot.bound,
        "trangThai":if lot.closed.is_some() || now>=lot.end {"het"} else if now<lot.start {"sap"} else {"mo"},
        "dan":top,"cuaToi":lot.top.as_ref().is_some_and(|b|b.uid==uid),"soLan":lot.bids,
        "luotGan":lot.recent.iter().rev().map(|b|json!({"ten":b.name,"gia":b.price})).collect::<Vec<_>>(),
        "xong":if lot.closed.is_some(){Some("xong")}else{None}})
}

fn pending(book: &Book, uid: &str) -> anyhow::Result<(i64, Items)> {
    let mut stones = 0_i64;
    let mut items = Items::new();
    for entry in book.values() {
        let lot = &entry.lot;
        stones = stones
            .checked_add(lot.refunds.get(uid).copied().unwrap_or(0))
            .filter(|n| *n <= MAX_SAFE)
            .context("Số tiền chờ nhận vượt giới hạn.")?;
        if lot.closed.is_some()
            && !lot.winner_claimed
            && lot.top.as_ref().is_some_and(|b| b.uid == uid)
        {
            let n = items
                .entry((entry.listing.item_id.clone(), lot.bound))
                .or_default();
            *n = n
                .checked_add(entry.listing.qty)
                .context("Số vật phẩm chờ nhận quá lớn.")?;
        }
    }
    Ok((stones, items))
}

fn snapshot(book: &Book, uid: &str, now: i64) -> anyhow::Result<Value> {
    let (stones, items) = pending(book, uid)?;
    let mut totals = BTreeMap::<String, u32>::new();
    for ((id, _), n) in items {
        let total = totals.entry(id).or_default();
        *total = total
            .checked_add(n)
            .context("Số vật phẩm chờ nhận quá lớn.")?;
    }
    let mut active: Vec<_> = book.values().filter(|e| e.lot.closed.is_none()).collect();
    active.sort_by_key(|e| (e.lot.start, e.listing.id.clone()));
    let mut closed: Vec<_> = book.values().filter(|e| e.lot.closed.is_some()).collect();
    closed.sort_by_key(|e| std::cmp::Reverse((e.lot.end, e.listing.id.clone())));
    Ok(json!({"ok":true,"bayGio":now,
        "mo":active.iter().filter(|e|e.lot.start<=now).map(|e|e.listing.id.clone()).collect::<Vec<_>>(),
        "phien":active.iter().map(|e|packet(e,uid,now)).collect::<Vec<_>>(),
        "daChot":closed.iter().take(6).map(|e|packet(e,uid,now)).collect::<Vec<_>>(),
        "cho":if stones>0 || !totals.is_empty(){Some(json!({"stones":stones,"items":totals.into_iter().map(|(id,n)|json!([id,n])).collect::<Vec<_>>()}))}else{None}}))
}

fn realm_met(save: &Value, required: &str) -> bool {
    let realms = all_realm_stats();
    let current = save["realm"]
        .as_str()
        .and_then(|id| realms.iter().position(|r| r.id == id));
    let required = realms.iter().position(|r| r.id == required);
    matches!((current,required),(Some(a),Some(b)) if a>=b)
}

fn bid(
    p: &OnlinePlayer,
    save: &mut Value,
    book: &mut Book,
    data: &Value,
    now: i64,
) -> anyhow::Result<(Value, bool)> {
    let id = data["ma"]
        .as_str()
        .filter(|id| id.len() <= 128)
        .context("Thiếu mã phiên đấu giá.")?;
    let price = data["gia"]
        .as_i64()
        .filter(|n| (10..=MAX_PRICE).contains(n))
        .context("Giá phải từ 10 tới 100.000.000 Linh Thạch.")?;
    let request = data["requestId"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .context("Thiếu mã yêu cầu đấu giá hợp lệ.")?;
    let key = hex::encode(Sha256::digest(
        format!("{}:{}:{}", p.user_id.len(), p.user_id, request).as_bytes(),
    ));
    let unsettled_count = book.values().filter(|entry| unsettled(&entry.lot)).count();
    let account_count = book
        .values()
        .filter(|entry| account_unsettled(&entry.lot, &p.user_id))
        .count();
    let entry = book.get_mut(id).context("Phiên đấu giá không còn.")?;
    let lot = &mut entry.lot;
    if let Some(receipt) = lot.receipts.get(&key) {
        ensure!(
            receipt.price == price,
            "Mã yêu cầu đã dùng cho mức giá khác."
        );
        return Ok((receipt.result.clone(), false));
    }
    ensure!(
        unsettled(lot) || unsettled_count < MAX_UNSETTLED_LOTS,
        "Đang có quá nhiều phiên chờ nhận. Hãy nhận tiền và vật phẩm đấu giá trước."
    );
    ensure!(
        account_unsettled(lot, &p.user_id) || account_count < MAX_ACCOUNT_UNSETTLED_LOTS,
        "Hãy nhận tiền và vật phẩm đấu giá trước khi tham gia thêm phiên."
    );
    ensure!(!p.downed, "Đang trọng thương.");
    ensure!(
        entry.listing.seller_id != p.user_id && entry.listing.seller_id != p.id,
        "Không thể trả giá hàng của chính mình."
    );
    ensure!(now >= lot.start, "Phiên chưa mở.");
    ensure!(lot.closed.is_none() && now < lot.end, "Phiên đã chốt.");
    ensure!(
        !lot.top.as_ref().is_some_and(|b| b.uid == p.user_id),
        "Ngươi đang trả cao nhất."
    );
    if let Some(realm) = &lot.realm {
        ensure!(realm_met(save, realm), "Chưa đủ cảnh giới tham gia.");
    }
    let minimum = next_price(lot);
    ensure!(
        minimum <= MAX_PRICE,
        "Giá đã chạm trần, phiên thôi nhận giá."
    );
    ensure!(price >= minimum, "Trả ít nhất {minimum} Linh Thạch.");
    ensure!(lot.bids < MAX_BIDS, "Phiên đã đủ lượt trả giá.");
    let balance = wallet(save)?;
    ensure!(balance >= price, "Không đủ Linh Thạch.");
    if let Some(old) = &lot.top {
        let refund = lot.refunds.entry(old.uid.clone()).or_default();
        *refund = refund
            .checked_add(old.price)
            .filter(|n| *n <= MAX_SAFE)
            .context("Tiền hoàn vượt giới hạn.")?;
    }
    save["stones"] = json!(balance - price);
    let top = Bid {
        uid: p.user_id.clone(),
        name: p.name.clone(),
        price,
    };
    lot.top = Some(top.clone());
    lot.recent.push(top);
    if lot.recent.len() > 4 {
        lot.recent.remove(0);
    }
    lot.bids += 1;
    // Explicit local anti-sniping rule: leave at least one minute to respond.
    lot.end = lot.end.max(now + EXTENSION);
    let result = json!({"ok":true,"ma":id,"gia":price,"phien":packet(entry,&p.user_id,now),"toast":"Đã trả giá."});
    entry.lot.receipts.insert(
        key,
        Receipt {
            price,
            result: result.clone(),
        },
    );
    Ok((result, true))
}

fn claim(
    state: &AppState,
    uid: &str,
    save: &mut Value,
    book: &mut Book,
) -> anyhow::Result<(Value, bool)> {
    let (stones, items) = pending(book, uid)?;
    let balance = wallet(save)?
        .checked_add(stones)
        .filter(|n| *n <= MAX_SAFE)
        .context("Số Linh Thạch vượt giới hạn.")?;
    // Work only on the staged save. Sequential checks account for every new
    // item type in a multi-lot claim, including a bag with just one free slot.
    for ((id, bound), qty) in &items {
        ensure!(
            can_add(state, save, id, *qty),
            "Túi không đủ chỗ nhận toàn bộ vật phẩm."
        );
        if *bound {
            add_bound(save, id, *qty);
        } else {
            add_bag_item(save, id, *qty);
        }
    }
    save["stones"] = json!(balance);
    for entry in book.values_mut() {
        entry.lot.refunds.remove(uid);
        if entry.lot.closed.is_some() && entry.lot.top.as_ref().is_some_and(|b| b.uid == uid) {
            entry.lot.winner_claimed = true;
        }
    }
    let changed = stones > 0 || !items.is_empty();
    Ok((
        json!({"ok":true,"stones":stones,"items":items.into_iter().map(|((id,bound),n)|json!({"itemId":id,"n":n,"khoa":bound})).collect::<Vec<_>>(),
        "toast":if changed {"Đã nhận tiền và vật phẩm đấu giá."}else{"Không có khoản chờ nhận."}}),
        changed,
    ))
}

struct Plan {
    result: Value,
    save: Value,
    entries: Vec<MarketListing>,
    removed: Vec<String>,
    changed: bool,
}

fn execute(
    state: &AppState,
    p: &OnlinePlayer,
    cmd: &str,
    data: &Value,
    now: i64,
) -> anyhow::Result<Plan> {
    let mut book = load(state)?;
    let mut changed = prepare(state, &mut book, now)?;
    let mut save = p.save.clone();
    let result = match cmd {
        "daugia.xem" => snapshot(&book, &p.user_id, now)?,
        "daugia.tra" => {
            let (r, c) = bid(p, &mut save, &mut book, data, now)?;
            changed |= c;
            r
        }
        "daugia.nhan" => {
            let (r, c) = claim(state, &p.user_id, &mut save, &mut book)?;
            changed |= c;
            r
        }
        _ => anyhow::bail!("Lệnh đấu giá không hợp lệ."),
    };
    let removed: Vec<String> = book
        .iter()
        .filter(|(_, e)| {
            e.lot.closed.is_some()
                && e.lot.end.saturating_add(HISTORY) < now
                && e.lot.refunds.is_empty()
                && (e.lot.top.is_none() || e.lot.winner_claimed)
        })
        .map(|(id, _)| id.clone())
        .collect();
    for id in &removed {
        book.remove(id);
    }
    changed |= !removed.is_empty();
    let mut entries = Vec::new();
    if changed {
        for (_, mut entry) in book {
            validate(state, &entry)?;
            entry.listing.auction = Some(serde_json::to_value(entry.lot)?);
            entries.push(entry.listing);
        }
    }
    Ok(Plan {
        result,
        save,
        entries,
        removed,
        changed,
    })
}

/// The caller holds market_lock before taking the player's room lock.
pub(super) fn handle(state: &AppState, p: &mut OnlinePlayer, cmd: &str, data: &Value) -> Value {
    handle_at(state, p, cmd, data, AppState::now_ms())
}

fn handle_at(state: &AppState, p: &mut OnlinePlayer, cmd: &str, data: &Value, now: i64) -> Value {
    let committed = state.transact_market(p, |p| match execute(state, p, cmd, data, now) {
        Err(error) => (fail(&error.to_string()), false),
        Ok(plan) => apply(state, p, plan),
    });
    match committed {
        Ok(result) => {
            if result["ok"] == true && cmd != "daugia.xem" {
                push_player_state(p, cmd, None);
            }
            result
        }
        Err(error) => {
            tracing::error!(%error,"Cannot durably confirm public auction");
            json!({"ok":false,"retryable":true,"why":"Chưa xác nhận được giao dịch đấu giá. Thử lại cùng mã yêu cầu."})
        }
    }
}

#[cfg(test)]
pub(crate) fn handle_at_for_postgres_test(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    data: &Value,
    now: i64,
) -> Value {
    handle_at(state, p, cmd, data, now)
}

fn apply(state: &AppState, p: &mut OnlinePlayer, plan: Plan) -> (Value, bool) {
    if plan.changed {
        p.save = plan.save;
        for id in plan.removed {
            state.market.remove(&id);
        }
        for entry in plan.entries {
            state.market.insert(entry.id.clone(), entry);
        }
    }
    (plan.result, plan.changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{test_support, AccountRecord};
    use crate::systems::combat::bag_item_count;
    use std::sync::Arc;
    use uuid::Uuid;

    fn now() -> i64 {
        chrono::NaiveDate::from_ymd_opt(2026, 11, 27)
            .unwrap()
            .and_hms_opt(0, 1, 0)
            .unwrap()
            .and_utc()
            .timestamp_millis()
    }
    fn player(state: &Arc<AppState>) -> OnlinePlayer {
        let account = state.create_or_get_guest(
            &format!("auction{}", Uuid::new_v4().simple()),
            &crate::config::ServerConfig::default(),
        );
        let mut p = test_support::player(state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id;
        p.save = account.save;
        p.save["stones"] = json!(1_000_000);
        p.save["bag"] = json!({});
        p.save["bound"] = json!({});
        state
            .transact_player_account(&mut p, |_| (json!({"ok":true}), true))
            .unwrap();
        p
    }
    fn view(state: &AppState, p: &mut OnlinePlayer, time: i64) -> Value {
        let result = handle_at(state, p, "daugia.xem", &json!({}), time);
        assert_eq!(result["ok"], true, "{result}");
        result
    }
    fn current(state: &AppState, p: &mut OnlinePlayer, time: i64) -> Value {
        view(state, p, time)["phien"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["trangThai"] == "mo")
            .unwrap()
            .clone()
    }
    fn offer(
        state: &AppState,
        p: &mut OnlinePlayer,
        lot: &Value,
        price: i64,
        request: &str,
        time: i64,
    ) -> Value {
        handle_at(
            state,
            p,
            "daugia.tra",
            &json!({"ma":lot["ma"],"gia":price,"requestId":request}),
            time,
        )
    }
    fn saved_market(state: &AppState) -> BTreeMap<String, Value> {
        state
            .market
            .iter()
            .map(|e| (e.key().clone(), serde_json::to_value(e.value()).unwrap()))
            .collect()
    }
    fn save_entry(state: &AppState, entry: &Entry) {
        let mut row = entry.listing.clone();
        row.auction = Some(serde_json::to_value(&entry.lot).unwrap());
        state.market.insert(row.id.clone(), row);
    }
    fn restart(state: &AppState) -> Arc<AppState> {
        // Only the fresh temporary fixture directory is ever written here.
        crate::state::test_support::restart(&state)
    }

    #[test]
    fn auction_view_has_real_durable_sessions_and_old_market_rows_remain_compatible() {
        let state = test_support::state();
        let mut p = player(&state);
        let data = view(&state, &mut p, now());
        assert_eq!(data["phien"].as_array().unwrap().len(), 3);
        assert_eq!(data["mo"].as_array().unwrap().len(), 1);
        assert_eq!(data["phien"][0]["trangThai"], "mo");
        assert_eq!(data["phien"][1]["trangThai"], "sap");
        assert_eq!(data["phien"][0]["toiThieu"], data["phien"][0]["giaKhoi"]);
        assert_eq!(state.market.len(), 3);
        let first = saved_market(&state);
        assert_eq!(view(&state, &mut p, now()), data);
        assert_eq!(saved_market(&state), first);
        let on_disk: Vec<MarketListing> = crate::state::test_support::saved_market(&state);
        assert_eq!(on_disk.len(), 3);
        assert!(on_disk.iter().all(|m| m.auction.is_some()));
        let old:MarketListing=serde_json::from_value(json!({"id":"old","seller_id":"s","seller_name":"S","item_id":"linh_ngu","qty":1,"price":10,"created_at":1})).unwrap();
        assert!(old.auction.is_none());
    }

    #[test]
    fn auction_bid_receipts_minimum_step_and_self_bid_are_authoritative() {
        let state = test_support::state();
        let mut a = player(&state);
        let mut b = player(&state);
        let lot = current(&state, &mut a, now());
        let opening = lot["giaKhoi"].as_i64().unwrap();
        let result = offer(&state, &mut a, &lot, opening, "first", now());
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(a.save["stones"], 1_000_000 - opening);
        let before = a.save.clone();
        let ledger = saved_market(&state);
        assert_eq!(offer(&state, &mut a, &lot, opening, "first", now()), result);
        assert_eq!(
            offer(&state, &mut a, &lot, opening + 1, "first", now())["ok"],
            false
        );
        assert_eq!(
            offer(&state, &mut a, &lot, opening + 1000, "other", now())["ok"],
            false
        );
        assert_eq!(a.save, before);
        assert_eq!(saved_market(&state), ledger);
        let minimum = result["phien"]["toiThieu"].as_i64().unwrap();
        assert_eq!(minimum, opening + lot["buoc"].as_i64().unwrap());
        assert_eq!(
            offer(&state, &mut b, &lot, minimum - 1, "low", now())["ok"],
            false
        );
        let high = offer(&state, &mut b, &lot, 100_000, "first", now());
        assert_eq!(high["ok"], true);
        assert_eq!(high["phien"]["toiThieu"], 103_000);
        assert_eq!(a.save, before); // The offline bidder's money is escrowed, not credited indirectly.
        assert_eq!(view(&state, &mut a, now())["cho"]["stones"], opening);
        let claimed = handle_at(&state, &mut a, "daugia.nhan", &json!({}), now());
        assert_eq!(claimed["stones"], opening);
        assert_eq!(a.save["stones"], 1_000_000);
        assert_eq!(
            handle_at(&state, &mut a, "daugia.nhan", &json!({}), now())["stones"],
            0
        );
        assert_eq!(a.save["stones"], 1_000_000);
    }

    #[test]
    fn auction_expiry_restart_offline_refund_and_winner_claim_are_exactly_once() {
        let state = test_support::state();
        let mut a = player(&state);
        let mut b = player(&state);
        let lot = current(&state, &mut a, now());
        let opening = lot["giaKhoi"].as_i64().unwrap();
        let first = offer(&state, &mut a, &lot, opening, "offline-first", now());
        assert_eq!(first["ok"], true);
        let price = first["phien"]["toiThieu"].as_i64().unwrap();
        let second = offer(&state, &mut b, &lot, price, "winner", now());
        assert_eq!(second["ok"], true);
        let state = restart(&state);
        a.save = state.accounts.get(&a.user_id).unwrap().save.clone();
        b.save = state.accounts.get(&b.user_id).unwrap().save.clone();
        assert_eq!(offer(&state, &mut b, &lot, price, "winner", now()), second);
        assert_eq!(b.save["stones"], 1_000_000 - price);
        let end = second["phien"]["ketThuc"].as_i64().unwrap();
        let after = view(&state, &mut b, end);
        assert!(after["daChot"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["ma"] == lot["ma"]));
        let item = lot["itemId"].as_str().unwrap();
        let n = lot["n"].as_u64().unwrap() as u32;
        assert_eq!(after["cho"]["items"], json!([[item, n]]));
        assert_eq!(
            offer(&state, &mut a, &lot, price + 10000, "too-late", end)["ok"],
            false
        );
        assert_eq!(
            handle_at(
                &state,
                &mut b,
                "daugia.nhan",
                &json!({"itemId":"forged","qty":99999}),
                end
            )["ok"],
            true
        );
        assert_eq!(bag_item_count(&b.save, item), n);
        assert_eq!(b.save["bound"][item], n);
        assert_eq!(
            handle_at(&state, &mut b, "daugia.nhan", &json!({}), end)["items"],
            json!([])
        );
        assert_eq!(bag_item_count(&b.save, item), n);
        assert_eq!(b.save["stones"], 1_000_000 - price);
        assert_eq!(
            handle_at(&state, &mut a, "daugia.nhan", &json!({}), end)["stones"],
            opening
        );
        assert_eq!(a.save["stones"], 1_000_000);
        let state = restart(&state);
        b.save = state.accounts.get(&b.user_id).unwrap().save.clone();
        assert_eq!(
            handle_at(&state, &mut b, "daugia.nhan", &json!({}), end)["items"],
            json!([])
        );
        assert_eq!(bag_item_count(&b.save, item), n);
    }

    #[test]
    fn auction_validates_packets_clock_realm_money_ceiling_and_catalog() {
        let state = test_support::state();
        let mut p = player(&state);
        let lot = current(&state, &mut p, now());
        let opening = lot["giaKhoi"].as_i64().unwrap();
        let before = p.save.clone();
        let rows = saved_market(&state);
        for data in [
            json!({}),
            json!({"ma":lot["ma"],"gia":opening}),
            json!({"ma":lot["ma"],"gia":opening,"requestId":""}),
            json!({"ma":lot["ma"],"gia":-1,"requestId":"x"}),
            json!({"ma":lot["ma"],"gia":10.5,"requestId":"x"}),
            json!({"ma":lot["ma"],"gia":"1000","requestId":"x"}),
            json!({"ma":lot["ma"],"gia":MAX_PRICE+1,"requestId":"x"}),
            json!({"ma":"missing","gia":opening,"requestId":"x"}),
            json!({"ma":lot["ma"],"gia":opening,"requestId":"x".repeat(129)}),
        ] {
            assert_eq!(
                handle_at(&state, &mut p, "daugia.tra", &data, now())["ok"],
                false
            );
            assert_eq!(p.save, before);
            assert_eq!(saved_market(&state), rows);
        }
        let upcoming = view(&state, &mut p, now())["phien"][1].clone();
        assert_eq!(
            offer(
                &state,
                &mut p,
                &upcoming,
                upcoming["giaKhoi"].as_i64().unwrap(),
                "early",
                now()
            )["ok"],
            false
        );
        for money in [
            json!(-1),
            json!(1.5),
            json!("10000"),
            json!(i64::MAX),
            json!(opening - 1),
        ] {
            p.save["stones"] = money;
            let before = p.save.clone();
            assert_eq!(
                offer(&state, &mut p, &lot, opening, "money", now())["ok"],
                false
            );
            assert_eq!(p.save, before);
        }
        p.save["stones"] = json!(1_000_000);
        let mut entry = load(&state)
            .unwrap()
            .remove(lot["ma"].as_str().unwrap())
            .unwrap();
        entry.lot.realm = Some("truc_co_1".into());
        save_entry(&state, &entry);
        assert_eq!(
            offer(&state, &mut p, &lot, opening, "realm", now())["ok"],
            false
        );
        p.save["realm"] = json!("truc_co_1");
        assert_eq!(
            offer(&state, &mut p, &lot, opening, "realm", now())["ok"],
            true
        );
        let mut other = player(&state);
        other.save["stones"] = json!(MAX_PRICE);
        other.save["realm"] = json!("truc_co_1");
        let max = offer(&state, &mut other, &lot, MAX_PRICE, "ceiling", now());
        assert_eq!(max["ok"], true);
        p.save["stones"] = json!(MAX_PRICE);
        assert_eq!(
            offer(&state, &mut p, &lot, MAX_PRICE, "over-ceiling", now())["ok"],
            false
        );
        assert_eq!(
            handle_at(&state, &mut p, "daugia.xem", &json!({}), i64::MAX)["ok"],
            false
        );
        let mut bad = load(&state)
            .unwrap()
            .remove(lot["ma"].as_str().unwrap())
            .unwrap();
        bad.listing.item_id = "forged".into();
        save_entry(&state, &bad);
        assert_eq!(
            handle_at(&state, &mut p, "daugia.xem", &json!({}), now())["ok"],
            false
        );
    }

    #[test]
    fn auction_late_bid_extends_authoritative_deadline_and_does_not_reopen() {
        let state = test_support::state();
        let mut a = player(&state);
        let mut b = player(&state);
        let lot = current(&state, &mut a, now());
        let end = lot["ketThuc"].as_i64().unwrap();
        let last = end - 1;
        let first = offer(
            &state,
            &mut a,
            &lot,
            lot["giaKhoi"].as_i64().unwrap(),
            "last-second",
            last,
        );
        assert_eq!(first["ok"], true);
        assert_eq!(first["phien"]["ketThuc"], last + EXTENSION);
        let second = offer(
            &state,
            &mut b,
            &lot,
            first["phien"]["toiThieu"].as_i64().unwrap(),
            "reply",
            end,
        );
        assert_eq!(second["ok"], true);
        assert_eq!(second["phien"]["ketThuc"], end + EXTENSION);
        let final_end = second["phien"]["ketThuc"].as_i64().unwrap();
        assert_eq!(
            offer(&state, &mut a, &lot, 100000, "expired", final_end)["ok"],
            false
        );
        assert!(view(&state, &mut a, final_end)["daChot"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["ma"] == lot["ma"]));
        assert_eq!(
            offer(&state, &mut a, &lot, 100000, "rewind", now())["ok"],
            false
        );
    }

    #[test]
    fn auction_pending_claim_preserves_all_escrow_on_capacity_and_overflow_failure() {
        let state = test_support::state();
        let mut p = player(&state);
        let _ = view(&state, &mut p, now());
        let book = load(&state).unwrap();
        let end = book.values().map(|e| e.lot.end).max().unwrap();
        for (_, mut e) in book {
            e.lot.top = Some(Bid {
                uid: p.user_id.clone(),
                name: p.name.clone(),
                price: e.lot.opening,
            });
            e.lot.bids = 1;
            e.lot.refunds.insert(p.user_id.clone(), 10);
            save_entry(&state, &e);
        }
        let reward_ids: Vec<String> = load(&state)
            .unwrap()
            .values()
            .map(|e| e.listing.item_id.clone())
            .collect();
        let bag: serde_json::Map<String, Value> = state.game_data["ITEMS"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|id| !reward_ids.contains(id))
            .take(89)
            .map(|id| (id.clone(), json!(1)))
            .collect();
        p.save["bag"] = json!(bag);
        let _ = view(&state, &mut p, end);
        let before = p.save.clone();
        let rows = saved_market(&state);
        assert_eq!(
            handle_at(&state, &mut p, "daugia.nhan", &json!({}), end)["ok"],
            false
        );
        assert_eq!(p.save, before);
        assert_eq!(saved_market(&state), rows);
        p.save["bag"] = json!({});
        p.save["stones"] = json!(MAX_SAFE);
        let before = p.save.clone();
        assert_eq!(
            handle_at(&state, &mut p, "daugia.nhan", &json!({}), end)["ok"],
            false
        );
        assert_eq!(p.save, before);
        assert_eq!(saved_market(&state), rows);
        p.save["stones"] = json!(0);
        assert_eq!(
            handle_at(&state, &mut p, "daugia.nhan", &json!({}), end)["stones"],
            30
        );
        for id in reward_ids {
            assert!(bag_item_count(&p.save, &id) > 0);
        }
    }

    #[test]
    fn auction_rows_cannot_be_bought_withdrawn_or_claimed_through_regular_market() {
        let state = test_support::state();
        let mut p = player(&state);
        let lot = current(&state, &mut p, now());
        let before = p.save.clone();
        for cmd in ["market.mua", "market.rut"] {
            assert_eq!(
                super::super::market::handle(
                    &state,
                    &mut p,
                    cmd,
                    &json!({"listingId":lot["ma"],"requestId":cmd,"requestSeq":1})
                )["ok"],
                false
            );
            assert_eq!(p.save, before);
        }
        let market = super::super::market::handle(&state, &mut p, "market.xem", &json!({}));
        assert_eq!(market["hang"], json!([]));
        assert_eq!(market["cho"], Value::Null);
        assert_eq!(
            super::super::market::handle(
                &state,
                &mut p,
                "market.nhan",
                &json!({"requestId":"claim","requestSeq":1})
            )["ok"],
            false
        );
        assert_eq!(p.save, before);
    }

    #[test]
    fn auction_unpublished_journal_failure_restores_bid_balance_receipt_and_all_lots() {
        let state = test_support::state();
        let mut p = player(&state);
        let lot = current(&state, &mut p, now());
        let before = p.save.clone();
        let rows = saved_market(&state);
        let disk = serde_json::to_vec(&crate::state::test_support::saved_accounts(&state)).unwrap();
        let result = state.transact_market(&mut p, |p| {
            let plan = execute(
                &state,
                p,
                "daugia.tra",
                &json!({"ma":lot["ma"],"gia":lot["giaKhoi"],"requestId":"rollback"}),
                now(),
            )
            .unwrap();
            let result = apply(&state, p, plan);
            crate::state::test_support::fail_writes(&state, true); // Fail the SQL commit after staging a valid debit.
            result
        });
        assert!(result.is_err());
        assert_eq!(p.save, before);
        assert_eq!(saved_market(&state), rows);
        assert_eq!(
            serde_json::to_vec(&crate::state::test_support::saved_accounts(&state)).unwrap(),
            disk
        );
        crate::state::test_support::fail_writes(&state, false);
        assert_eq!(
            offer(
                &state,
                &mut p,
                &lot,
                lot["giaKhoi"].as_i64().unwrap(),
                "rollback",
                now()
            )["ok"],
            true
        );
    }

    #[tokio::test]
    async fn auction_concurrent_equal_bids_across_rooms_have_one_leader_and_one_debit() {
        let state = test_support::state();
        let mut a = player(&state);
        let mut b = player(&state);
        let time = AppState::now_ms();
        let lot = current(&state, &mut a, time);
        // Stay clear of a natural session boundary for this transport-lock test.
        let mut e = load(&state)
            .unwrap()
            .remove(lot["ma"].as_str().unwrap())
            .unwrap();
        e.lot.end = time + WINDOW;
        save_entry(&state, &e);
        let a_id = a.id.clone();
        let b_id = b.id.clone();
        a.save["stones"] = json!(1_000_000);
        b.save["stones"] = json!(1_000_000);
        let room_a = state.get_or_create_room("tan_vien", 1);
        let room_b = state.get_or_create_room("thanh_truc_lam", 1);
        room_a.write().await.players.insert(a_id.clone(), a);
        room_b.write().await.players.insert(b_id.clone(), b);
        let data = json!({"ma":lot["ma"],"gia":lot["giaKhoi"],"requestId":"race"});
        let (a, b) = tokio::join!(
            super::super::handle_social_cmd(&state, &room_a, &a_id, "daugia.tra", &data),
            super::super::handle_social_cmd(&state, &room_b, &b_id, "daugia.tra", &data)
        );
        assert_eq!(
            [a.unwrap(), b.unwrap()]
                .iter()
                .filter(|r| r["ok"] == true)
                .count(),
            1
        );
        let ra = room_a.read().await;
        let rb = room_b.read().await;
        let remaining = ra.players[&a_id].save["stones"].as_i64().unwrap()
            + rb.players[&b_id].save["stones"].as_i64().unwrap();
        assert_eq!(remaining, 2_000_000 - lot["giaKhoi"].as_i64().unwrap());
        let e = load(&state)
            .unwrap()
            .remove(lot["ma"].as_str().unwrap())
            .unwrap();
        assert_eq!(e.lot.bids, 1);
        assert!(e.lot.refunds.is_empty());
    }

    #[test]
    fn auction_conserves_wallets_bid_escrow_and_offline_refunds_across_restart() {
        let state = test_support::state();
        let mut players = vec![player(&state), player(&state), player(&state)];
        // Publish all three independent starting balances before measuring.
        for p in &mut players {
            view(&state, p, now());
        }
        let lot = current(&state, &mut players[0], now());
        let total = |state: &AppState| {
            let wallets: i64 = state
                .accounts
                .iter()
                .map(|a| a.save["stones"].as_i64().unwrap())
                .sum();
            let escrow: i64 = load(state)
                .unwrap()
                .values()
                .map(|e| {
                    e.lot.top.as_ref().map_or(0, |b| b.price) + e.lot.refunds.values().sum::<i64>()
                })
                .sum();
            wallets + escrow
        };
        assert_eq!(total(&state), 3_000_000);
        for (turn, who) in [0, 1, 2, 0, 2, 1, 0].into_iter().enumerate() {
            let latest = current(&state, &mut players[who], now());
            let price = latest["toiThieu"].as_i64().unwrap();
            assert_eq!(
                offer(
                    &state,
                    &mut players[who],
                    &lot,
                    price,
                    &format!("conserve-{turn}"),
                    now()
                )["ok"],
                true
            );
            assert_eq!(total(&state), 3_000_000);
        }
        let state = restart(&state);
        for p in &mut players {
            p.save = state.accounts.get(&p.user_id).unwrap().save.clone();
        }
        assert_eq!(total(&state), 3_000_000);
        for p in &mut players {
            assert_eq!(
                handle_at(&state, p, "daugia.nhan", &json!({}), now())["ok"],
                true
            );
            assert_eq!(total(&state), 3_000_000);
        }
        let end = load(&state).unwrap()[lot["ma"].as_str().unwrap()].lot.end;
        assert_eq!(
            handle_at(&state, &mut players[0], "daugia.nhan", &json!({}), end)["ok"],
            true
        );
        // The winning payment remains the system-sale proceeds in its settled
        // lot; refunds and every player wallet still reconcile exactly.
        assert_eq!(total(&state), 3_000_000);
    }

    #[test]
    fn auction_rotation_retains_old_unclaimed_refunds_and_awards_until_settled() {
        let state = test_support::state();
        let mut a = player(&state);
        let mut b = player(&state);
        let lot = current(&state, &mut a, now());
        let first = offer(
            &state,
            &mut a,
            &lot,
            lot["giaKhoi"].as_i64().unwrap(),
            "old-a",
            now(),
        );
        let second = offer(
            &state,
            &mut b,
            &lot,
            first["phien"]["toiThieu"].as_i64().unwrap(),
            "old-b",
            now(),
        );
        let later = second["phien"]["ketThuc"].as_i64().unwrap() + 2 * HISTORY;
        view(&state, &mut a, later);
        let id = lot["ma"].as_str().unwrap();
        assert!(state.market.contains_key(id));
        assert_eq!(
            handle_at(&state, &mut a, "daugia.nhan", &json!({}), later)["stones"],
            lot["giaKhoi"]
        );
        assert!(
            state.market.contains_key(id),
            "An old winner's unclaimed item must survive rotation."
        );
        let state = restart(&state);
        b.save = state.accounts.get(&b.user_id).unwrap().save.clone();
        assert!(state.market.contains_key(id));
        assert_eq!(
            handle_at(&state, &mut b, "daugia.nhan", &json!({}), later)["ok"],
            true
        );
        assert_eq!(
            bag_item_count(&b.save, lot["itemId"].as_str().unwrap()),
            lot["n"].as_u64().unwrap() as u32
        );
        assert!(!state.market.contains_key(id));
        let before = b.save.clone();
        assert_eq!(
            offer(
                &state,
                &mut b,
                &lot,
                second["gia"].as_i64().unwrap(),
                "old-b",
                later
            )["ok"],
            false
        );
        assert_eq!(b.save, before);
    }

    fn held_lots(state: &AppState, uid: &str, count: usize, time: i64) {
        let template = load(state).unwrap().into_values().next().unwrap();
        for index in 0..count {
            let mut entry = template.clone();
            entry.listing.id = format!("{PREFIX}held-{index}");
            entry.lot.closed = Some(entry.lot.end);
            entry.lot.top = Some(Bid {
                uid: uid.into(),
                name: "Pending winner".into(),
                price: entry.lot.opening,
            });
            entry.lot.bids = 1;
            // Backdate closed escrow past the history retention. It must
            // survive indefinitely until its award/refund is acknowledged.
            let shift = time - entry.lot.end + HISTORY * 2;
            entry.lot.start -= shift;
            entry.lot.end -= shift;
            entry.lot.closed = Some(entry.lot.end);
            entry.listing.created_at = entry.lot.start;
            entry.listing.auction = Some(serde_json::to_value(&entry.lot).unwrap());
            validate(state, &entry).unwrap();
            state.market.insert(entry.listing.id.clone(), entry.listing);
        }
    }

    #[test]
    fn auction_global_pending_ceiling_rejects_new_escrow_and_claims_release_capacity() {
        let state = test_support::state();
        let mut owner = player(&state);
        let mut bidder = player(&state);
        let lot = current(&state, &mut bidder, now());
        held_lots(&state, &owner.user_id, MAX_UNSETTLED_LOTS, now());
        let before = bidder.save.clone();
        let reply = offer(
            &state,
            &mut bidder,
            &lot,
            lot["giaKhoi"].as_i64().unwrap(),
            "at-cap",
            now(),
        );
        assert_eq!(reply["ok"], false);
        assert_eq!(bidder.save, before);
        assert_eq!(
            load(&state)
                .unwrap()
                .values()
                .filter(|entry| unsettled(&entry.lot))
                .count(),
            MAX_UNSETTLED_LOTS
        );
        let claim = handle_at(&state, &mut owner, "daugia.nhan", &json!({}), now());
        assert_eq!(claim["ok"], true, "{claim}");
        assert_eq!(
            load(&state)
                .unwrap()
                .values()
                .filter(|entry| unsettled(&entry.lot))
                .count(),
            0
        );
        assert_eq!(
            offer(
                &state,
                &mut bidder,
                &lot,
                lot["giaKhoi"].as_i64().unwrap(),
                "after-claim",
                now()
            )["ok"],
            true
        );
    }

    #[test]
    fn auction_account_pending_ceiling_keeps_old_awards_and_refuses_new_participation() {
        let state = test_support::state();
        let mut bidder = player(&state);
        let lot = current(&state, &mut bidder, now());
        held_lots(&state, &bidder.user_id, MAX_ACCOUNT_UNSETTLED_LOTS, now());
        let before = bidder.save.clone();
        assert_eq!(
            offer(
                &state,
                &mut bidder,
                &lot,
                lot["giaKhoi"].as_i64().unwrap(),
                "account-cap",
                now()
            )["ok"],
            false
        );
        assert_eq!(bidder.save, before);
        assert_eq!(
            load(&state)
                .unwrap()
                .values()
                .filter(|entry| account_unsettled(&entry.lot, &bidder.user_id))
                .count(),
            MAX_ACCOUNT_UNSETTLED_LOTS
        );
        let claimed = handle_at(&state, &mut bidder, "daugia.nhan", &json!({}), now());
        assert_eq!(claimed["ok"], true, "{claimed}");
        assert_eq!(
            offer(
                &state,
                &mut bidder,
                &lot,
                lot["giaKhoi"].as_i64().unwrap(),
                "account-after-claim",
                now()
            )["ok"],
            true
        );
    }

    #[test]
    fn auction_commit_keeps_credentials_rotated_during_the_gameplay_transaction() {
        let state = test_support::state();
        let mut p = player(&state);
        let lot = current(&state, &mut p, now());
        state
            .transact_market(&mut p, |p| {
                let plan = execute(
                    &state,
                    p,
                    "daugia.tra",
                    &json!({"ma":lot["ma"],"gia":lot["giaKhoi"],"requestId":"rotate-auth"}),
                    now(),
                )
                .unwrap();
                state.accounts.get_mut(&p.user_id).unwrap().token =
                    "rotated-token-during-auction".into();
                apply(&state, p, plan)
            })
            .unwrap();
        assert_eq!(
            state.accounts.get(&p.user_id).unwrap().token,
            "rotated-token-during-auction"
        );
        let accounts: Vec<AccountRecord> = crate::state::test_support::saved_accounts(&state);
        let account = accounts.iter().find(|a| a.user_id == p.user_id).unwrap();
        assert_eq!(account.token, "rotated-token-during-auction");
        assert_eq!(
            account.save["stones"],
            1_000_000 - lot["giaKhoi"].as_i64().unwrap()
        );
    }

    #[test]
    fn auction_refund_overflow_is_rejected_before_any_new_debit_or_top_change() {
        let state = test_support::state();
        let mut a = player(&state);
        let mut b = player(&state);
        let lot = current(&state, &mut a, now());
        let first = offer(
            &state,
            &mut a,
            &lot,
            lot["giaKhoi"].as_i64().unwrap(),
            "overflow-first",
            now(),
        );
        assert_eq!(first["ok"], true);
        let mut entry = load(&state)
            .unwrap()
            .remove(lot["ma"].as_str().unwrap())
            .unwrap();
        entry.lot.refunds.insert(a.user_id.clone(), MAX_SAFE);
        save_entry(&state, &entry);
        let before = b.save.clone();
        let rows = saved_market(&state);
        assert_eq!(
            offer(
                &state,
                &mut b,
                &lot,
                first["phien"]["toiThieu"].as_i64().unwrap(),
                "overflow-next",
                now()
            )["ok"],
            false
        );
        assert_eq!(b.save, before);
        assert_eq!(saved_market(&state), rows);
    }
}
