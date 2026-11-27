//! Public Formations.buyDaoGia exchange with a durable account receipt.
//! The caller holds the room write lock; this changes no formation runtime or
//! shared escrow. Prices, materials, factions and realms are server catalogues.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{push_player_state, remove_bag_item};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const ID: &str = "dao_gia";
const BOOK: &str = "dao_gia_exchange_requests";
const MAX_RECEIPTS: usize = 128;
const MAX_SAFE: u64 = 9_007_199_254_740_991;

struct Offer<'a> {
    item: &'a str,
    realm: &'a str,
    faction: &'a str,
    stones: u64,
    materials: Vec<(&'a str, u32)>,
}

fn offer(state: &AppState) -> Result<Offer<'_>, &'static str> {
    let invalid = "Danh mục đổi trận bàn Đạo Gia chưa hợp lệ.";
    let forms = &state.game_data["Formations"];
    let def = &forms["DEFS"][ID];
    let item = def["item"].as_str().ok_or(invalid)?;
    let item_def = &state.game_data["ITEMS"][item];
    if def["id"] != ID
        || def["reusable"] != true
        || item_def["id"] != item
        || item_def["formationId"] != ID
        || item_def["type"] != "tran_ban"
    {
        return Err(invalid);
    }
    let realm = def
        .get("minRealm")
        .unwrap_or(&forms["MIN_REALM"])
        .as_str()
        .filter(|r| !r.is_empty())
        .ok_or(invalid)?;
    if !state.game_data["REALMS"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|r| r["id"] == realm))
    {
        return Err(invalid);
    }
    let dao = def["dao"].as_str().ok_or(invalid)?;
    let rules = &state.world_data["ChinhDao"];
    if !rules["DAO"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|r| r.as_str() == Some(dao)))
    {
        return Err(invalid);
    }
    let faction = rules["PHE"][dao]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(invalid)?;
    let price = &forms["DAO_GIA_GIA"];
    let stones = price["stones"]
        .as_u64()
        .filter(|n| (1..=MAX_SAFE).contains(n))
        .ok_or(invalid)?;
    let rows = price["items"]
        .as_array()
        .filter(|rows| !rows.is_empty() && rows.len() <= 16)
        .ok_or(invalid)?;
    let mut materials = Vec::new();
    for row in rows {
        let row = row.as_array().filter(|r| r.len() == 2).ok_or(invalid)?;
        let id = row[0]
            .as_str()
            .filter(|id| {
                !id.is_empty()
                    && id.len() <= 128
                    && *id != item
                    && state.game_data["ITEMS"].get(*id).is_some()
            })
            .ok_or(invalid)?;
        let qty = row[1]
            .as_u64()
            .filter(|n| (1..=9999).contains(n))
            .ok_or(invalid)? as u32;
        if materials.iter().any(|(old, _)| *old == id) {
            return Err(invalid);
        }
        materials.push((id, qty));
    }
    Ok(Offer {
        item,
        realm,
        faction,
        stones,
        materials,
    })
}

fn count(save: &Value, item: &str) -> Result<u64, &'static str> {
    match save["bag"].get(item) {
        None => Ok(0),
        Some(value) => value
            .as_u64()
            .filter(|n| *n <= 9999)
            .ok_or("Số vật phẩm trong túi chưa hợp lệ."),
    }
}

/// ChinhDao.dao/phe selects the first carried DAO token. flags.dao and client
/// equipment claims cannot override this source of eligibility.
fn faction<'a>(state: &'a AppState, save: &Value) -> Result<&'a str, &'static str> {
    let invalid = "Luật Chính Ma chưa hợp lệ.";
    let rules = &state.world_data["ChinhDao"];
    let rows = rules["DAO"].as_array().ok_or(invalid)?;
    for row in rows {
        let dao = row.as_str().ok_or(invalid)?;
        let token = rules["VAT"][dao].as_str().ok_or(invalid)?;
        if state.game_data["ITEMS"].get(token).is_none() {
            return Err(invalid);
        }
        if count(save, token)? > 0 {
            return rules["PHE"][dao]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or(invalid);
        }
    }
    Ok("")
}

fn target(payload: &Value, item: &str) -> Result<(), &'static str> {
    for (name, expected) in [("id", ID), ("itemId", item)] {
        if payload
            .get(name)
            .is_some_and(|v| v.as_str() != Some(expected))
        {
            return Err("Lệnh này chỉ đổi trận bàn Đạo Gia.");
        }
    }
    Ok(())
}

fn key(user: &str, request: &str) -> String {
    format!(
        "{:x}",
        Sha256::digest(format!("{}:{user}:{request}", user.len()))
    )
}

fn receipt<'a>(p: &'a OnlinePlayer, request: &str) -> Result<Option<&'a Value>, &'static str> {
    let invalid = "Sổ đổi trận bàn Đạo Gia chưa hợp lệ.";
    let Some(book) = p.save["flags"].get(BOOK) else {
        return Ok(None);
    };
    if book["version"] != 1 {
        return Err(invalid);
    }
    let entries = book["receipts"].as_object().ok_or(invalid)?;
    let Some(result) = entries.get(&key(&p.user_id, request)) else {
        return Ok(None);
    };
    if result["ok"] != true || result["id"] != ID || result["requestId"] != request {
        return Err(invalid);
    }
    Ok(Some(result))
}

fn exchange(
    state: &AppState,
    p: &mut OnlinePlayer,
    payload: &Value,
    request: &str,
) -> Result<Value, &'static str> {
    if let Some(old) = receipt(p, request)? {
        target(
            payload,
            old["itemId"].as_str().ok_or("Biên nhận chưa hợp lệ.")?,
        )?;
        return Ok(old.clone());
    }
    let offer = offer(state)?;
    target(payload, offer.item)?;
    if !p.save["bag"].is_object()
        || !p.save["flags"].is_object()
        || !p.save["bound"].is_null() && !p.save["bound"].is_object()
    {
        return Err("Hành trang chưa hợp lệ.");
    }
    // Never evict successes: discarding a reusable board cannot make an old
    // request a new paid exchange after reconnect or restart.
    if p.save["flags"][BOOK]["receipts"]
        .as_object()
        .is_some_and(|entries| entries.len() >= MAX_RECEIPTS)
    {
        return Err("Sổ đổi trận bàn đã đầy; vui lòng liên hệ quản trị viên.");
    }
    if faction(state, &p.save)? != offer.faction {
        return Err("Cần mang tín vật thuộc Chính phái để đổi trận bàn Đạo Gia.");
    }
    let realms = state.game_data["REALMS"].as_array().unwrap();
    let current = realms.iter().position(|r| r["id"] == p.save["realm"]);
    let required = realms.iter().position(|r| r["id"] == offer.realm);
    if !current.zip(required).is_some_and(|(a, b)| a >= b) {
        return Err("Cần đủ cảnh giới để đổi trận bàn Đạo Gia.");
    }
    if count(&p.save, offer.item)? > 0 {
        return Err("Đã có Trận bàn này — dựng bao nhiêu lần cũng không mất.");
    }
    let wallet = p.save["stones"]
        .as_u64()
        .filter(|n| *n <= MAX_SAFE)
        .ok_or("Số Linh Thạch chưa hợp lệ.")?;
    if wallet < offer.stones {
        return Err("Không đủ Linh Thạch.");
    }
    for (id, qty) in &offer.materials {
        let held = count(&p.save, id)?;
        if held < u64::from(*qty) {
            return Err("Không đủ nguyên liệu đổi trận bàn Đạo Gia.");
        }
        if let Some(bound) = p.save["bound"].get(*id) {
            if !bound.as_u64().is_some_and(|n| n <= held) {
                return Err("Số nguyên liệu khoá chưa hợp lệ.");
            }
        }
    }
    let mut candidate = p.save.clone();
    for (id, qty) in &offer.materials {
        if !remove_bag_item(&mut candidate, id, *qty) {
            return Err("Không đủ nguyên liệu đổi trận bàn Đạo Gia.");
        }
    }
    if !super::public_rules::can_add(state, &candidate, offer.item, 1) {
        return Err("Túi đồ đã đầy.");
    }
    candidate["stones"] = json!(wallet - offer.stones);
    // The public board is in ChinhDao.KHOA_CHO. Binding it also preserves that
    // restriction on generic server item-transfer paths.
    super::public_rules::add_bound(&mut candidate, offer.item, 1);
    let result = json!({"ok":true,"id":ID,"itemId":offer.item,"n":1,"khoa":true,
        "cost":offer.stones,"stones":wallet-offer.stones,"requestId":request});
    if candidate["flags"].get(BOOK).is_none() {
        candidate["flags"][BOOK] = json!({"version":1,"receipts":{}});
    }
    candidate["flags"][BOOK]["receipts"][key(&p.user_id, request)] = result.clone();
    p.save = candidate;
    Ok(result)
}

fn execute(
    state: &AppState,
    p: &mut OnlinePlayer,
    payload: &Value,
    request: &str,
) -> (Value, bool) {
    let before = p.save.clone();
    match exchange(state, p, payload, request) {
        Ok(result) => (result, p.save != before),
        Err(why) => (json!({"ok":false,"why":why,"requestId":request}), false),
    }
}

pub(super) fn handle(state: &AppState, p: &mut OnlinePlayer, payload: &Value) -> Value {
    let Some(request) = payload["requestId"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 128 && !s.chars().any(char::is_control))
    else {
        return json!({"ok":false,"why":"Mã yêu cầu đổi trận bàn chưa hợp lệ."});
    };
    if !state.transaction_storage_ready() {
        return json!({"ok":false,"requestId":request,
            "why":"Đổi trận bàn Đạo Gia chưa mở khi dùng PostgreSQL."});
    }
    // Recovery precedes receipt lookup; no packet precedes the commit.
    match state.transact_player_state(p, |p| execute(state, p, payload, request)) {
        Ok(result) => {
            if result["ok"] == true {
                push_player_state(p, "daogia.buy", None);
            }
            result
        }
        Err(error) => {
            tracing::error!(%error, "Cannot commit Dao Gia board exchange");
            let applied = error.published || receipt(p, request).ok().flatten().is_some();
            if applied {
                push_player_state(p, "daogia.persistencePending", None);
            }
            json!({"ok":false,"applied":applied,"pending":applied,"retryable":true,
            "requestId":request,"why":if applied {
                "Trận bàn đã được ghi nhận; máy chủ đang hoàn tất lưu. Hãy gửi lại đúng yêu cầu này để xác nhận."
            } else {
                "Chưa lưu được giao dịch. Hãy thử lại với cùng mã yêu cầu."
            }})
        }
    }
}

#[cfg(test)]
#[path = "social_dao_gia_tests.rs"]
mod tests;
