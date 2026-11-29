use crate::state::{
    all_realm_stats, build_cs_packet, get_realm_stats, AppState, MapRoom, OnlinePlayer,
};
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, broadcast_room, push_player_state, remove_bag_item,
    send_to_player, LOOT_EXPIRE_SECS, LOOT_OWNER_SECS, LOOT_PICK_R,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;

mod alchemy_rules;
#[path = "inventory_boxes.rs"]
mod boxes;
mod disposal_rules;
mod fishing_rules;
mod quest_rules;
mod seed_rules;
mod talisman_rules;
#[path = "inventory_than_binh.rs"]
mod than_binh;
pub use talisman_rules::{talisman_shield_absorb, tick_talisman_status};

pub(crate) fn record_quest_monster_kill(save: &mut Value, kind: &str, mutant: bool, natural: bool) {
    quest_rules::record_monster_kill(save, kind, mutant, natural);
}

pub(crate) fn can_add_bag_items(state: &AppState, save: &Value, items: &[(&str, u32)]) -> bool {
    seed_rules::can_add(state, save, items)
}

/// Public ChinhDao.choRoi gate for source branches that explicitly require it.
pub(crate) fn dao_drop_allowed(state: &AppState, item: &str) -> bool {
    boxes::book_drop_allowed(state, item)
}

pub(crate) fn record_quest_encounter_progress(save: &mut Value) {
    quest_rules::record_encounter_progress(save);
}

pub(crate) fn record_quest_convoy_delivery(save: &mut Value, rank: &str) {
    quest_rules::record_convoy_delivery(save, rank);
}

pub(crate) fn record_tam_ma_completion(save: &mut Value) -> bool {
    quest_rules::record_tam_ma_completion(save)
}

pub(crate) fn tick_fishing(state: &AppState, room: &mut MapRoom, now: i64) {
    fishing_rules::tick(state, room, now);
}

pub(crate) fn bootstrap_fishing_room(state: &Arc<AppState>, now: i64) {
    fishing_rules::bootstrap_room(state, now);
}

/// Called while deletion already owns the exclusive persistence barrier.
pub(crate) fn fishing_weekly_deletion_document(
    state: &AppState,
    save: &Value,
    now: i64,
) -> anyhow::Result<Option<(String, Value)>> {
    fishing_rules::weekly::deletion_document(state, save, now)
}

/// Called by server-owned activity result handlers after a verified win.
pub(crate) fn record_activity_win(
    player: &mut OnlinePlayer,
    kind: &str,
    now: i64,
) -> Option<Value> {
    seed_rules::record_activity_win(player, kind, now)
}

fn fail(why: &str) -> Option<Value> {
    Some(json!({ "ok": false, "why": why }))
}

fn stones_of(save: &Value) -> i64 {
    save.get("stones").and_then(|v| v.as_i64()).unwrap_or(0)
}

/// Materialized original NPC sale prices. Zero/missing prices are not sellable.
fn item_sale_price(state: &AppState, id: &str) -> Option<i64> {
    state
        .game_data
        .get("ITEMS")?
        .get(id)?
        .get("sellPrice")?
        .as_i64()
        .filter(|price| *price > 0)
}

/// Giá trong bảng SHOP của game_data (Talismans / Formations / Food / PhapBao).
fn shop_cost(state: &AppState, table: &str, id: &str) -> Option<i64> {
    state
        .game_data
        .get(table)?
        .get("SHOP")?
        .as_array()?
        .iter()
        .find(|e| e.get("id").and_then(|v| v.as_str()) == Some(id))?
        .get("cost")?
        .as_i64()
}

/// Công thức luyện đan — khớp các hằng *_RECIPE trong client (02_items_skills_and_quests.js).
fn brew_recipe(id: &str) -> Option<&'static [(&'static str, u32)]> {
    Some(match id {
        "tay_tuy_thang" => &[("tay_ue_thao", 3), ("linh_tuyen_thuy", 1)],
        "tu_khi_dan" => &[("linh_diep", 3), ("huyet_thao", 3), ("linh_thuy", 2)],
        "luyen_khi_dan" => &[
            ("linh_ngoc_diep", 3),
            ("xich_duong_thao", 3),
            ("linh_thuy", 4),
        ],
        "pha_canh_dan" => &[
            ("bich_van_diep", 3),
            ("long_huyet_thao", 3),
            ("linh_thuy", 5),
        ],
        "tay_tam_dan" => &[
            ("phong_linh_thao", 20),
            ("thanh_tam_hoa", 3),
            ("ngu_hanh_thao", 1),
            ("nam_linh_chi", 20),
        ],
        "ngung_nguyen_dan" => &[
            ("huyet_ngoc_chi", 1),
            ("yeu_dan_cap_2", 20),
            ("tay_tam_dan", 1),
            ("truc_co_thao", 10),
        ],
        "dan_ngu_hanh" => &[
            ("ngu_hanh_thao", 1),
            ("yeu_dan_cap_1", 5),
            ("yeu_dan_cap_2", 2),
        ],
        "tu_khi_duoc" => &[("linh_diep", 2), ("huyet_thao", 2)],
        "dan_khi_dan" => &[("tay_ue_thao", 2), ("linh_tuyen_thuy", 1)],
        _ => return None,
    })
}

/// Binh khí được chọn ở bước Bí Tịch — Quest.BINH_KHI_CHOICES phía client.
const BINH_KHI_CHOICES: [&str; 3] = ["thiet_kiem", "thiet_dao", "thiet_thuong"];
const BINH_KHI_FLAG: &str = "dai_phu_binh_khi";
const LEGACY_BINH_KHI_FLAG: &str = "sv_binh_khi";
const BAG_EXPAND_COST: i64 = 500;

fn binh_khi_selection(save: &Value) -> Option<&str> {
    [BINH_KHI_FLAG, LEGACY_BINH_KHI_FLAG]
        .iter()
        .find_map(|key| {
            save["flags"][*key]
                .as_str()
                .filter(|id| BINH_KHI_CHOICES.contains(id))
        })
}

/// Upgrade the old server-only flag before publishing an authoritative save.
/// This mirrors an existing claim and never grants another weapon.
pub(crate) fn normalize_quest_flags(save: &mut Value) {
    if let Some(choice) = binh_khi_selection(save).map(str::to_owned) {
        save["flags"][BINH_KHI_FLAG] = json!(choice);
    }
}

const INVENTORY_RECEIPTS: &str = "inventory_requests";
const MAX_INVENTORY_RECEIPTS: usize = 128;

/// Gateway rid values increase within one socket. Use the server's session,
/// never a session marker supplied in the payload, to scope their identity.
struct InventoryRequest {
    session: String,
    rid: u64,
    intent: Value,
}

fn inventory_request(
    state: &AppState,
    player: &OnlinePlayer,
    cmd: &str,
    item: &str,
    payload: &Value,
) -> Result<Option<InventoryRequest>, &'static str> {
    let Some(session) = state.active_sessions.get(&player.user_id) else {
        // Internal callers do not have a WebSocket transport identity.
        return Ok(None);
    };
    let rid = payload["rid"]
        .as_u64()
        .filter(|rid| *rid > 0 && *rid <= 9_007_199_254_740_991)
        .ok_or("Mã yêu cầu vật phẩm không hợp lệ.")?;
    Ok(Some(InventoryRequest {
        session: format!("{:x}", Sha256::digest(session.as_bytes())),
        rid,
        intent: json!({"cmd":cmd,"itemId":item}),
    }))
}

fn inventory_receipt(save: &Value, request: &InventoryRequest) -> Option<Value> {
    let book = &save["flags"][INVENTORY_RECEIPTS];
    if book["session"].as_str() != Some(&request.session) {
        return None;
    }
    if let Some(old) = book["receipts"].get(request.rid.to_string()) {
        return Some(if old["request"] == request.intent {
            old["result"].clone()
        } else {
            json!({"ok":false,"why":"Mã yêu cầu đã được sử dụng cho vật phẩm khác."})
        });
    }
    // Eviction must not turn a very old replay into another consumption.
    (book["lastRid"].as_u64().unwrap_or(0) >= request.rid)
        .then(|| json!({"ok":false,"why":"Yêu cầu vật phẩm đã cũ; hãy đồng bộ lại hành trang."}))
}

fn remember_inventory_receipt(save: &mut Value, request: &InventoryRequest, result: &Value) {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if save["flags"][INVENTORY_RECEIPTS]["session"].as_str() != Some(&request.session) {
        save["flags"][INVENTORY_RECEIPTS] =
            json!({"session":request.session,"lastRid":0,"receipts":{}});
    }
    let book = &mut save["flags"][INVENTORY_RECEIPTS];
    book["lastRid"] = json!(request.rid);
    if !book["receipts"].is_object() {
        book["receipts"] = json!({});
    }
    let receipts = book["receipts"].as_object_mut().unwrap();
    receipts.insert(
        request.rid.to_string(),
        json!({"request":request.intent,"result":result}),
    );
    while receipts.len() > MAX_INVENTORY_RECEIPTS {
        let oldest = receipts
            .keys()
            .filter_map(|key| key.parse::<u64>().ok().map(|rid| (rid, key.clone())))
            .min_by_key(|(rid, _)| *rid)
            .map(|(_, key)| key)
            .or_else(|| receipts.keys().next().cloned());
        if let Some(oldest) = oldest {
            receipts.remove(&oldest);
        }
    }
}

fn requested_qty(payload: &Value, key: &str) -> Option<u32> {
    let qty = payload.get(key).map(Value::as_u64).unwrap_or(Some(1))?;
    (qty > 0 && qty <= u32::MAX as u64).then_some(qty as u32)
}

/// Public Inventory.tayNiem: consume one scroll and unlock one bag copy.
/// Equipped items and permanent Market.whyNot restrictions remain untouched.
fn cleanse_binding(state: &AppState, p: &mut OnlinePlayer, item: &str) -> Value {
    let Some(def) = state.game_data["ITEMS"]
        .get(item)
        .filter(|def| def["slot"].as_str().is_some_and(|slot| !slot.is_empty()))
    else {
        return json!({"ok":false,"why":"Chỉ gỡ được Khóa Thần Niệm của trang bị."});
    };
    let bound = p.save["bound"][item]
        .as_u64()
        .unwrap_or(0)
        .min(u64::from(bag_item_count(&p.save, item)));
    if bound == 0 {
        return json!({"ok":false,"why":"Món này không bị Khóa Thần Niệm trong túi."});
    }
    if let Some(why) = super::social_activities::market_item_error(state, item) {
        return json!({"ok":false,"why":why});
    }
    if !remove_bag_item(&mut p.save, "tay_niem_phu", 1) {
        return json!({"ok":false,"why":"Cần 1 Tẩy Niệm Phù."});
    }
    let bindings = p.save["bound"].as_object_mut().unwrap();
    if bound == 1 {
        bindings.remove(item);
    } else {
        bindings.insert(item.into(), json!(bound - 1));
    }
    json!({"ok":true,"name":def["name"],"con":bound-1})
}

fn return_bound_equipment(save: &mut Value, item: &str) {
    let count = u64::from(bag_item_count(save, item));
    let bound = save["bound"][item].as_u64().unwrap_or(0).min(count);
    add_bag_item(save, item, 1);
    if !save["bound"].is_object() {
        save["bound"] = json!({});
    }
    save["bound"][item] = json!(bound + 1);
}

fn flag(save: &Value, key: &str) -> bool {
    save.get("flags")
        .and_then(|f| f.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn set_flag(save: &mut Value, key: &str) {
    if !save.get("flags").map(Value::is_object).unwrap_or(false) {
        save["flags"] = json!({});
    }
    save["flags"][key] = json!(true);
}

pub fn realm_at_least(realm: &str, required: &str) -> bool {
    let realms = all_realm_stats();
    realms
        .iter()
        .position(|r| r.id == realm)
        .zip(realms.iter().position(|r| r.id == required))
        .map(|(a, b)| a >= b)
        .unwrap_or(false)
}

fn seed_def(seed: &str) -> Option<(&'static str, i64, i64)> {
    Some(match seed {
        "hat_linh_diep" => ("linh_diep", 300, 60),
        "hat_huyet_thao" => ("huyet_thao", 300, 60),
        "hat_thanh_tam" => ("thanh_tam_hoa", 300, 60),
        "hat_linh_ngoc" => ("linh_ngoc_diep", 600, 300),
        "hat_xich_duong" => ("xich_duong_thao", 600, 300),
        "hat_bich_van" => ("bich_van_diep", 900, 480),
        "hat_long_huyet" => ("long_huyet_thao", 900, 480),
        "hat_truc_co_thao" => ("truc_co_thao", 3600, 1800),
        "hat_dia_linh_qua" => ("dia_linh_qua", 3600, 1800),
        "hat_ngu_hanh_thao" => ("ngu_hanh_thao", 10800, 5400),
        _ => return None,
    })
}

fn plot_id(payload: &Value) -> Option<String> {
    let value = payload.get("plot")?;
    let id = value
        .as_str()
        .map(String::from)
        .or_else(|| value.as_u64().map(|n| format!("plot_{}", n)))?;
    let number = id.strip_prefix("plot_")?.parse::<u32>().ok()?;
    (1..=10).contains(&number).then_some(id)
}

pub(crate) fn nearby_prop(state: &AppState, p: &OnlinePlayer, prop_id: &str) -> Option<Value> {
    let map = state.find_map_def(&p.map_id)?;
    map.get("props")?
        .as_array()?
        .iter()
        .find(|prop| {
            prop.get("id").and_then(Value::as_str) == Some(prop_id)
                && prop.get("off").and_then(Value::as_bool) != Some(true)
                && prop.get("hidden").and_then(Value::as_bool) != Some(true)
                && prop
                    .get("tx")
                    .and_then(Value::as_f64)
                    .zip(prop.get("ty").and_then(Value::as_f64))
                    .map(|(tx, ty)| {
                        (p.x - tx * 32.0 - 16.0).powi(2) + (p.y - ty * 32.0 - 16.0).powi(2)
                            <= 112.0_f64.powi(2)
                    })
                    .unwrap_or(false)
        })
        .cloned()
}

fn nearby_interactable(state: &AppState, p: &OnlinePlayer, id: &str) -> bool {
    state
        .find_map_def(&p.map_id)
        .and_then(|map| map.get("interactables").and_then(Value::as_array).cloned())
        .map(|objects| {
            objects.iter().any(|object| {
                object.get("id").and_then(Value::as_str) == Some(id)
                    && object
                        .get("tx")
                        .and_then(Value::as_f64)
                        .zip(object.get("ty").and_then(Value::as_f64))
                        .map(|(x, y)| (p.x - x * 32.0 - 16.0).hypot(p.y - y * 32.0 - 16.0) <= 112.0)
                        .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

fn near_cultivation_place(state: &AppState, p: &OnlinePlayer) -> bool {
    state
        .find_map_def(&p.map_id)
        .and_then(|map| map.get("props").and_then(Value::as_array).cloned())
        .map(|props| {
            props.iter().any(|prop| {
                ["spring", "meditate_stone"]
                    .contains(&prop.get("type").and_then(Value::as_str).unwrap_or(""))
                    && prop
                        .get("id")
                        .and_then(Value::as_str)
                        .and_then(|id| nearby_prop(state, p, id))
                        .is_some()
            })
        })
        .unwrap_or(false)
}

fn appearance_choice_valid(state: &AppState, p: &OnlinePlayer, field: &str, value: &Value) -> bool {
    appearance_choice_valid_for(
        state,
        p.appearance["gender"].as_str().unwrap_or("male"),
        &p.save,
        field,
        value,
    )
}

pub(crate) fn appearance_choice_valid_for(
    state: &AppState,
    gender: &str,
    save: &Value,
    field: &str,
    value: &Value,
) -> bool {
    let key = match field {
        "hair" => "HAIRS",
        "hairColor" => "HAIR_COLORS",
        "beard" => "BEARDS",
        "outfit" => "OUTFITS",
        "eyeColor" | "eyes" => "EYES",
        "shoes" => "SHOES",
        "skin" => "SKINS",
        "hat" => "HATS",
        "bag" => "BAGS",
        "accessory" => "ACCESSORIES",
        _ => return false,
    };
    let Some(id) = value.as_str() else {
        return false;
    };
    if id.len() > 64 {
        return false;
    }
    let Some(choices) = state
        .game_data
        .get("OPTIONS")
        .and_then(|o| o.get(key))
        .and_then(Value::as_array)
    else {
        return false;
    };
    let starter = (field == "outfit")
        .then(|| state.game_data["OPTIONS"]["BO_TAN_THU"].as_array())
        .flatten();
    let Some(choice) = choices
        .iter()
        .chain(starter.into_iter().flatten())
        .find(|c| c.as_str() == Some(id) || c.get("id").and_then(Value::as_str) == Some(id))
    else {
        return false;
    };
    if let Some(required_gender) = choice.get("gender").and_then(Value::as_str) {
        if gender != required_gender {
            return false;
        }
    }
    if let Some(required) = choice.get("requireRealm").and_then(Value::as_str) {
        if !realm_at_least(
            save.get("realm")
                .and_then(Value::as_str)
                .unwrap_or("pham_nhan"),
            required,
        ) {
            return false;
        }
    }
    if let Some(item) = choice.get("requireItem").and_then(Value::as_str) {
        if bag_item_count(save, item) == 0
            && !save
                .get("equipment")
                .and_then(Value::as_object)
                .map(|eq| eq.values().any(|v| v.as_str() == Some(item)))
                .unwrap_or(false)
        {
            return false;
        }
    }
    true
}

fn quest_stage_complete(state: &AppState, p: &OnlinePlayer, stage: i64) -> bool {
    let save = &p.save;
    let realm = save
        .get("realm")
        .and_then(Value::as_str)
        .unwrap_or("pham_nhan");
    let has = |id, n| bag_item_count(save, id) >= n;
    match stage {
        0 | 1 => flag(save, "doc_bia_da") || flag(save, "hoi_dao_dong"),
        2 => has("tay_ue_thao", 3),
        3 => has("tay_tuy_thang", 1),
        4 => flag(save, "tay_tuy_xong"),
        5 => {
            flag(save, "nhan_viec_ly_thanh")
                && save.get("kills").and_then(Value::as_u64).unwrap_or(0) >= 5
                && (bag_item_count(save, "truc_kiem") == 0
                    || save
                        .get("equipment")
                        .and_then(|e| e.get("vu_khi"))
                        .and_then(Value::as_str)
                        == Some("truc_kiem"))
        }
        6 => {
            save.get("patrolKills").and_then(Value::as_u64).unwrap_or(0) >= 5
                && save
                    .get("harvested")
                    .and_then(Value::as_object)
                    .map(|h| h.keys().filter(|id| id.starts_with("clue_")).count() >= 3)
                    .unwrap_or(false)
        }
        7 => flag(save, "bai_kien_dai_phu"),
        8 => has("linh_diep", 5) && has("huyet_thao", 5),
        9 => has("tu_khi_duoc", 1),
        10 => flag(save, "dung_tu_khi_duoc") && realm_at_least(realm, "luyen_khi_2"),
        11 => {
            flag(save, "du_linh_thuy")
                || flag(save, "brewed_tu_khi_dan")
                || has("tu_khi_dan", 1)
                || realm_at_least(realm, "luyen_khi_3")
                || has("linh_thuy", 2)
        }
        12 => {
            has("tu_khi_dan", 1)
                || flag(save, "brewed_tu_khi_dan")
                || realm_at_least(realm, "luyen_khi_3")
        }
        13 => realm_at_least(realm, "luyen_khi_3"),
        14 => binh_khi_selection(save).is_some() && flag(save, "bi_tich_hoan_thanh"),
        15 => has("yeu_cot", 10),
        16 => {
            has("doc_dang_doc_dich", 10)
                && save
                    .get("flags")
                    .and_then(|f| f.get("linh_ngu_cau_duoc"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    >= 1
        }
        17 => {
            save.get("flags")
                .and_then(|f| f.get("bach_khoa_17_1_progress"))
                .and_then(Value::as_u64)
                .unwrap_or(0)
                >= 5
                && (flag(save, "rut_bi_tich_17_2") || gacha_pools_exhausted(state, save))
        }
        18 => realm_at_least(realm, "luyen_khi_6"),
        19..=38 => quest_rules::later_stage_complete(state, p, stage),
        _ => false,
    }
}

fn gacha_pools_exhausted(state: &AppState, save: &Value) -> bool {
    let Some(pools) = state
        .game_data
        .get("Gacha")
        .and_then(|g| g.get("POOLS"))
        .and_then(Value::as_object)
    else {
        return false;
    };
    let mut any = false;
    for pool in pools.values() {
        if pool.get("ngoaiMach").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let Some(rows) = pool.get("pool").and_then(Value::as_array) else {
            return false;
        };
        any = true;
        for id in rows
            .iter()
            .filter_map(|r| r.get("id").and_then(Value::as_str))
        {
            let learned = super::cultivation::book_is_learned(save, id);
            if bag_item_count(save, id) == 0 && !learned {
                return false;
            }
        }
    }
    any
}

fn near_water(state: &AppState, p: &OnlinePlayer) -> bool {
    let Some(map) = state.find_map_def(&p.map_id) else {
        return false;
    };
    let tx = (p.x / 32.0).floor() as i64;
    let ty = (p.y / 32.0).floor() as i64;
    let Some(rows) = map.get("ground").and_then(Value::as_array) else {
        return false;
    };
    for y in (ty - 2).max(0)..=ty + 2 {
        for x in (tx - 2).max(0)..=tx + 2 {
            if let Some(ch) = rows
                .get(y as usize)
                .and_then(Value::as_str)
                .and_then(|row| row.chars().nth(x as usize))
            {
                if map
                    .get("legend")
                    .and_then(|l| l.get(ch.to_string()))
                    .and_then(|d| d.get("ground"))
                    .and_then(Value::as_str)
                    == Some("water")
                {
                    return true;
                }
            }
        }
    }
    false
}

fn recipe_materials(recipe: &Value) -> Vec<(String, u32)> {
    let fields = [
        ("ore", "huyen_thiet_khoang"),
        ("bone", "yeu_cot"),
        ("venom", "doc_dang_doc_dich"),
        ("dragonBlood", "xich_long_huyet"),
        ("yeuHuyet4", "yeu_huyet_cap_4"),
        ("nguuSung", "nguu_sung"),
        ("nanhHo", "nanh_ho"),
        ("phongTinh", "phong_tinh_thach"),
        ("hanTinh", "han_tinh_thach"),
        ("tuTinh", "tu_tinh_thach"),
        ("lucTinh", "luc_tinh_thach"),
        ("songDuc", "phong_song_duc"),
        ("yeuDan6", "yeu_dan_cap_6"),
        ("coBichMoc", "co_bich_moc"),
        ("tranThan", "tran_than_thach"),
        ("xuyenSon", "xuyen_son_giap_phien"),
    ];
    let mut out = HashMap::<String, u32>::new();
    for (field, item) in fields {
        if let Some(n) = recipe.get(field).and_then(Value::as_u64) {
            if n > 0 {
                *out.entry(item.to_string()).or_default() += n.min(u32::MAX as u64) as u32;
            }
        }
    }
    if let Some(vp) = recipe.get("vatPham").and_then(Value::as_object) {
        for (id, n) in vp {
            if let Some(n) = n.as_u64() {
                if n > 0 {
                    *out.entry(id.clone()).or_default() += n.min(u32::MAX as u64) as u32;
                }
            }
        }
    }
    out.into_iter().collect()
}

fn forge_recipe(state: &AppState, p: &mut OnlinePlayer, id: &str) -> Result<Value, String> {
    let recipe = state
        .game_data
        .get("Forge")
        .and_then(|f| f.get("RECIPES"))
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter()
                .find(|r| r.get("id").and_then(Value::as_str) == Some(id))
        })
        .ok_or_else(|| "Công thức rèn không tồn tại.".to_string())?;
    if recipe.get("dropOnly").is_some() || recipe.get("rewardOnly").is_some() {
        return Err("Vật phẩm này không thể rèn.".into());
    }
    if let Some(req) = recipe.get("requireRealm").and_then(Value::as_str) {
        let realm = p
            .save
            .get("realm")
            .and_then(Value::as_str)
            .unwrap_or("pham_nhan");
        if !realm_at_least(realm, req) {
            return Err("Cảnh giới chưa đủ để rèn.".into());
        }
    }
    let mats = recipe_materials(recipe);
    for (item, qty) in &mats {
        if bag_item_count(&p.save, item) < *qty {
            return Err(format!("Thiếu nguyên liệu: {}.", item));
        }
    }
    let stones = recipe
        .get("stones")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0);
    if stones_of(&p.save) < stones {
        return Err("Không đủ Linh Thạch.".into());
    }
    if bag_item_count(&p.save, id) == u32::MAX
        && !mats.iter().any(|(item, qty)| item == id && *qty > 0)
    {
        return Err("Số lượng vật phẩm trong túi đã đầy.".into());
    }
    for (item, qty) in mats {
        if !remove_bag_item(&mut p.save, &item, qty) {
            return Err("Túi đồ thay đổi, hãy thử lại.".into());
        }
    }
    add_stones(&mut p.save, -stones);
    add_bag_item(&mut p.save, id, 1);
    if p.save.get("stage").and_then(Value::as_i64) == Some(20)
        && (recipe.get("slot").and_then(Value::as_str) == Some("vu_khi")
            || state
                .game_data
                .get("ITEMS")
                .and_then(|i| i.get(id))
                .and_then(|d| d.get("slot"))
                .and_then(Value::as_str)
                == Some("vu_khi"))
    {
        set_flag(&mut p.save, "ren_vu_khi_chinh");
    }
    Ok(recipe.clone())
}

fn food_def(state: &AppState, id: &str) -> Option<Value> {
    state
        .game_data
        .get("ITEMS")
        .and_then(|i| i.get(id))
        .filter(|d| d.get("food").is_some())
        .cloned()
}

fn food_active(save: &Value) -> serde_json::Map<String, Value> {
    // Original saves serialize Food.active directly. Read the old local wrapper too.
    save.get("food")
        .and_then(|food| food.get("active").unwrap_or(food).as_object())
        .cloned()
        .unwrap_or_default()
}

/// Apply the public Food.tick rule. `dt` is seconds; expiry and the active food map
/// are persisted in save.food so reconnects cannot create free healing.
pub fn tick_food(p: &mut OnlinePlayer, state: &AppState, dt: f64, now_ms: i64) -> bool {
    if dt <= 0.0 || p.downed {
        return false;
    }
    let active = food_active(&p.save);
    let (mut hp, mut mp, mut sp, mut bp) = (0.0, 0.0, 0.0, 0.0);
    let mut cleaned = serde_json::Map::new();
    for (id, until) in &active {
        let until = until.as_i64().unwrap_or(0);
        if until <= now_ms {
            continue;
        }
        if let Some(def) = food_def(state, id) {
            let f = &def["food"];
            hp += f.get("hpPct").and_then(Value::as_f64).unwrap_or(0.0);
            mp += f.get("mp").and_then(Value::as_f64).unwrap_or(0.0);
            sp += f.get("sp").and_then(Value::as_f64).unwrap_or(0.0);
            bp += f.get("bp").and_then(Value::as_f64).unwrap_or(0.0);
            cleaned.insert(id.clone(), json!(until));
        }
    }
    let changed = cleaned != active || p.save.pointer("/food/active").is_some();
    if changed {
        p.save["food"] = Value::Object(cleaned);
    }
    if p.hp < p.hp_max {
        p.hp = (p.hp
            + p.hp_max * hp / 100.0 * dt * crate::systems::combat::healing_multiplier(p, now_ms))
        .min(p.hp_max);
    }
    if p.mp_max > 0.0 {
        p.mp = (p.mp + mp * dt).min(p.mp_max);
    }
    p.sp = (p.sp + sp * dt).min(p.sp_max);
    p.bp = (p.bp + bp * dt * crate::systems::combat::shield_healing_multiplier(p, now_ms))
        .min(p.bp_max);
    changed || hp > 0.0 || mp > 0.0 || sp > 0.0 || bp > 0.0
}

fn food_power(def: &Value) -> f64 {
    let f = def.get("food").unwrap_or(&Value::Null);
    10.0 * f.get("hpPct").and_then(Value::as_f64).unwrap_or(0.0)
        + f.get("mp").and_then(Value::as_f64).unwrap_or(0.0)
        + f.get("sp").and_then(Value::as_f64).unwrap_or(0.0)
        + f.get("bp").and_then(Value::as_f64).unwrap_or(0.0)
}

fn bach_khoa_answers(tier: usize) -> &'static [&'static str] {
    match tier {
        0 => &[
            "Phá quan khi Đạo Hạnh đã đầy",
            "Yêu Quái Nhất Giai Hạ Phẩm ở Miếu Hoang",
            "Độc Đằng Yêu ở Thảo Dược Cốc",
            "Học pháp quyết mới",
        ],
        1 => &["Hồ Bích Thủy hoặc Suối Dẫn Thủy", "Rừng Trúc"],
        2 => &[
            "Luyện Khí Tầng 7",
            "Lão Đạo Hành Cước ở cửa hang Long Uyên Cốc",
            "Chìa Khoá",
        ],
        3 => &[
            "2 Huyền Thiết Khoáng và 50 Linh Thạch",
            "Thợ Rèn ở làng Tản Viên",
            "Rèn vũ khí",
            "Thử Lửa Đạo Tâm",
        ],
        4 => &[
            "Góp sức hạ Thần Thú Xích Long",
            "Qua rìa phía đông Rừng Trúc",
            "Xem thời gian Xích Long xuất hiện",
            "Thử thân và thử tâm",
        ],
        _ => &[],
    }
}

fn bach_khoa_answer(save: &mut Value, payload: &Value) -> Result<u32, String> {
    let progress = save
        .get("flags")
        .and_then(|f| f.get("bach_khoa_17_1_progress"))
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(5) as usize;
    if progress >= 5 {
        return Err("Đã trả lời đủ Bách Khoa.".into());
    }
    let tier = payload
        .get("tier")
        .and_then(Value::as_u64)
        .ok_or("Thiếu tầng câu hỏi.")? as usize;
    let q = payload
        .get("question")
        .and_then(Value::as_u64)
        .ok_or("Thiếu câu hỏi.")? as usize;
    let choice = payload
        .get("choice")
        .and_then(Value::as_str)
        .ok_or("Thiếu đáp án.")?;
    if tier != progress {
        return Err("Câu hỏi không còn hiệu lực.".into());
    }
    let answers = bach_khoa_answers(tier);
    if answers.get(q).copied() != Some(choice) {
        return Err("Đáp án chưa đúng.".into());
    }
    if save.get("flags").and_then(Value::as_object).is_none() {
        save["flags"] = json!({});
    }
    let next = (progress + 1) as u64;
    save["flags"]["bach_khoa_17_1_progress"] = json!(next);
    if next == 5 && !flag(save, "bao_cong_bach_khoa") {
        set_flag(save, "bao_cong_bach_khoa");
        add_stones(save, 300);
    }
    Ok(next as u32)
}

pub async fn handle_inventory_cmd(
    state: &Arc<AppState>,
    room_arc: &Arc<tokio::sync::RwLock<MapRoom>>,
    player_id: &str,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    let used_item = payload
        .get("itemId")
        .or_else(|| payload.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let cmd = if cmd == "bag.useItem" {
        match used_item {
            "tay_tuy_thang" => "ritual.tayTuy",
            "tu_khi_duoc" => "qi.surge",
            id if food_def(state, id).is_some() => "food.eat",
            _ => cmd,
        }
    } else {
        cmd
    };
    // Keep the shared transaction lock before the room lock, as market/sect
    // writers do. No success state is sent before the journal commits.
    let _transaction = if matches!(cmd, "item.tayNiem" | "hop.mo") {
        Some(state.market_lock.lock().await)
    } else {
        None
    };
    let mut room = room_arc.write().await;
    if !crate::systems::combat::flush_pending_combat(state, &mut room) {
        return Some(json!({"ok":false,"applied":true,"pending":true,
            "code":"inventory_persistence_pending","why":"Trạng thái trước đang chờ xác nhận lưu trữ."}));
    }
    if matches!(cmd, "item.tayNiem" | "hop.mo" | "thanbinh.quay") {
        return execute_inventory_cmd(state, &mut room, player_id, cmd, payload);
    }
    commit_inventory_cmd(state, &mut room, player_id, cmd, payload)
}

fn commit_inventory_cmd(
    state: &AppState,
    room: &mut MapRoom,
    player_id: &str,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    let player = room.players.get(player_id)?;
    let mut request = match inventory_request(state, player, cmd, "", payload) {
        Ok(request) => request,
        Err(why) => return fail(why),
    };
    if let Some(request) = request.as_mut() {
        let mut args = payload.clone();
        if let Some(args) = args.as_object_mut() {
            for key in ["rid", "session", "sessionId"] {
                args.remove(key);
            }
        }
        request.intent = json!({"cmd":cmd,"args":args});
        if let Some(result) = inventory_receipt(&player.save, request) {
            if result["ok"] == true {
                push_player_state(room.players.get_mut(player_id)?, cmd, None);
            }
            return Some(result);
        }
    }

    // Item effects may touch loot, projectiles and other players. Execute on
    // room copies and buffer every outgoing packet until all affected saves
    // commit together, so failed writes cannot consume an item or expose FX.
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let result = execute_inventory_cmd(state, &mut draft.room, player_id, cmd, payload)?;
    if result["ok"] != true {
        return Some(result);
    }
    crate::ws::refresh_public_appearance(state, draft.room.players.get_mut(player_id)?);
    let before = &room.players.get(player_id)?.save;
    let after = &draft.room.players.get(player_id)?.save;
    let known_slots = |save: &Value| {
        save["bag"]
            .as_object()
            .map(|bag| {
                bag.iter()
                    .filter(|(id, qty)| {
                        qty.as_u64().unwrap_or(0) > 0
                            && state.game_data["ITEMS"].get(id.as_str()).is_some()
                    })
                    .count()
            })
            .unwrap_or(0)
    };
    let invalid_reward = after["bag"].as_object().is_some_and(|bag| {
        bag.iter().any(|(id, qty)| {
            let qty = qty.as_u64().unwrap_or(0);
            qty > before["bag"][id].as_u64().unwrap_or(0)
                && (qty > 9999 || state.game_data["ITEMS"].get(id).is_none())
        })
    });
    if invalid_reward
        || (known_slots(after) > known_slots(before) && !seed_rules::can_add(state, after, &[]))
    {
        return fail("Hành trang đã đầy hoặc vật phẩm đạt giới hạn cộng dồn.");
    }
    if let Some(request) = &request {
        remember_inventory_receipt(
            &mut draft.room.players.get_mut(player_id)?.save,
            request,
            &result,
        );
    }
    if draft.publish(state, room, cmd) {
        return Some(result);
    }
    Some(
        if room.social_runtime.contains_key("__combat_commit_pending") {
            json!({"ok":false,"applied":true,"pending":true,"code":"inventory_persistence_pending",
            "why":"Thao tác đã ghi nhận; đang xác nhận lưu trữ. Hãy đồng bộ lại trạng thái."})
        } else {
            json!({"ok":false,"applied":false,"retryable":true,
            "code":"inventory_persistence_unavailable",
            "why":"Chưa lưu được thao tác; vật phẩm và trạng thái chưa thay đổi."})
        },
    )
}

/// Ground loot can outlive a move to another room. Recheck the same quest
/// need at pickup so two rooms cannot each grant the one missing quest item.
/// Ordinary loot keeps its full quantity; oversized quest stacks stay on the
/// ground after the single needed item is claimed.
fn quest_loot_pickup_quantity(state: &AppState, save: &Value, item: &str, available: u32) -> u32 {
    let needed = match item {
        "manh_bi_tich_ha" => {
            save["flags"]["bi_tich_nhan_viec"] == true
                && save["flags"]["bi_tich_hoan_thanh"] != true
        }
        "thach_giap_tinh_hach" => {
            save["flags"]["hang_dong_da_nhan"] == true
                && save["flags"]["hang_dong_da_lay_ruong"] != true
        }
        "manh_giay_am_hieu_1" | "manh_giay_am_hieu_2" | "manh_giay_am_hieu_3" => {
            let market = &state.world_data["HacThi"];
            let has_flag = |key: &str| {
                market["CO"][key]
                    .as_str()
                    .is_some_and(|flag| save["flags"][flag] == true)
            };
            save["stage"]
                .as_i64()
                .zip(market["GD"]["AM_HIEU"].as_i64())
                .is_some_and(|(stage, required)| stage == required)
                && has_flag("GAP_AN_MAY")
                && !has_flag("AM_HIEU")
                && market["MANH_GIAY"]
                    .as_array()
                    .is_some_and(|items| items.iter().any(|id| id.as_str() == Some(item)))
        }
        _ => return available,
    };
    if needed && state.game_data["ITEMS"][item].is_object() && bag_item_count(save, item) == 0 {
        available.min(1)
    } else {
        0
    }
}

fn execute_inventory_cmd(
    state: &AppState,
    room: &mut MapRoom,
    player_id: &str,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    let used_item = payload
        .get("itemId")
        .or_else(|| payload.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if cmd == "talisman.use" {
        return Some(talisman_rules::use_talisman(
            state, room, player_id, payload,
        ));
    }
    if matches!(cmd, "khoiloi.goi" | "khoiloi.thu") {
        return Some(crate::systems::combat::puppet_command(
            state,
            room,
            player_id,
            cmd,
            payload,
            AppState::now_ms(),
        ));
    }
    if cmd == "loot.pick" {
        if let Some(reply) = crate::systems::social_activities::hac_thi_pick_loot(
            state, room, player_id, payload, AppState::now_ms(),
        ) {
            return Some(reply);
        }
    }
    let p = room.players.get_mut(player_id)?;
    if let Some(result) = seed_rules::handle(state, p, cmd, payload, AppState::now_ms()) {
        return Some(result);
    }

    match cmd {
        "forge.make" | "forge" => {
            let id = payload
                .get("itemId")
                .or_else(|| payload.get("id"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if p.map_id != "tan_vien" || nearby_prop(state, p, "tho_ren").is_none() {
                return fail("Phải đứng gần Thợ Rèn để luyện khí.");
            }
            match forge_recipe(state, p, id) {
                Ok(recipe) => {
                    push_player_state(p, "forge.make", None);
                    Some(json!({"ok":true,"recipe":recipe,"item":id}))
                }
                Err(why) => fail(&why),
            }
        }

        "lake.scoop" => {
            if p.save.get("stage").and_then(Value::as_i64).unwrap_or(0) < 8
                || p.map_id != "vuon_ca_nhan"
                || !nearby_interactable(state, p, "ho_bich_thuy")
            {
                return fail("Phải đứng gần Ao Bích Thuỷ trong Vườn Cá Nhân để múc nước.");
            }
            set_flag(&mut p.save, "ho_bich_thuy_da_muc");
            push_player_state(p, "lake.scoop", None);
            Some(json!({"ok":true,"flag":"ho_bich_thuy_da_muc"}))
        }

        "ritual.tayTuy" => {
            if !near_cultivation_place(state, p) {
                return fail("Phải ngồi tại đài đá hoặc Linh Tuyền.");
            }
            if p.save.get("stage").and_then(Value::as_i64) != Some(4)
                || flag(&p.save, "tay_tuy_xong")
            {
                return fail("Chưa đến lúc Tẩy Tuỷ.");
            }
            if p.save.get("ritual").and_then(|r| r.get("tayTuy")).is_some() {
                return fail("Nghi lễ đang tiến hành.");
            }
            if !remove_bag_item(&mut p.save, "tay_tuy_thang", 1) {
                return fail("Không có Tẩy Tuỷ Thang.");
            }
            if !p.save.get("ritual").map(Value::is_object).unwrap_or(false) {
                p.save["ritual"] = json!({});
            }
            p.save["ritual"]["tayTuy"] = json!({"started": AppState::now_ms(), "complete": true});
            set_flag(&mut p.save, "tay_tuy_xong");
            p.save["realm"] = json!("luyen_khi_1");
            p.save["exp"] = json!(0);
            p.save["lenCanhLuc"] = json!(AppState::now_ms());
            p.appearance["realm"] = json!(get_realm_stats("luyen_khi_1").name);
            p.recompute_vitals(state.game_data.get("ITEMS").unwrap_or(&Value::Null));
            p.hp = p.hp_max;
            p.mp = p.mp_max;
            p.sp = p.sp_max;
            p.bp = p.bp_max;
            let packet =
                build_cs_packet("luyen_khi_1", p.save.get("linhCan").and_then(Value::as_str));
            send_to_player(p, &packet);
            push_player_state(p, "ritual.tayTuy", None);
            Some(json!({"ok":true,"started":true}))
        }

        "qi.surge" => {
            if !near_cultivation_place(state, p) {
                return fail("Phải vận công tại đài đá hoặc Linh Tuyền.");
            }
            let realm = p
                .save
                .get("realm")
                .and_then(Value::as_str)
                .unwrap_or("pham_nhan");
            if get_realm_stats(realm).exp_max <= 0.0 {
                return fail("Chưa thể vận công tụ khí.");
            }
            if !remove_bag_item(&mut p.save, "tu_khi_duoc", 1) {
                return fail("Không có Tu Khí Dược.");
            }
            if !p.save.get("ritual").map(Value::is_object).unwrap_or(false) {
                p.save["ritual"] = json!({});
            }
            let realm = p
                .save
                .get("realm")
                .and_then(Value::as_str)
                .unwrap_or("pham_nhan");
            let max = get_realm_stats(realm).exp_max as i64;
            let old_exp = p
                .save
                .get("exp")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .max(0)
                .min(max);
            let new_exp = old_exp.saturating_add(max).min(max);
            let overflow = max.max(0);
            let bank = p
                .save
                .get("flags")
                .and_then(|f| f.get("kho_dao_hanh"))
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                .max(0.0);
            let bank_cap = if realm_at_least(realm, "truc_co_1") {
                max as f64 * 5.0
            } else {
                0.0
            };
            let stored = if bank_cap > bank {
                (bank + overflow as f64 - (max - old_exp) as f64)
                    .max(bank)
                    .min(bank_cap)
            } else {
                bank
            };
            if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
                p.save["flags"] = json!({});
            }
            p.save["flags"]["kho_dao_hanh"] = json!(stored);
            p.save["exp"] = json!(new_exp);
            set_flag(&mut p.save, "dung_tu_khi_duoc");
            p.save["ritual"]["qiSurge"] = json!({"started": AppState::now_ms(), "complete": true});
            push_player_state(p, "qi.surge", None);
            Some(json!({"ok":true,"started":true}))
        }

        "item.equip" => {
            let item_id = payload.get("itemId").and_then(|v| v.as_str()).unwrap_or("");
            if item_id.is_empty() {
                return Some(json!({ "ok": false, "why": "Vật phẩm không hợp lệ." }));
            }
            let slot = match state
                .game_data
                .get("ITEMS")
                .and_then(|items| items.get(item_id))
                .and_then(|def| def.get("slot"))
                .and_then(|v| v.as_str())
            {
                Some(s) => s.to_string(),
                None => return fail("Vật phẩm này không trang bị được."),
            };
            let def = &state.game_data["ITEMS"][item_id];
            if let Some(required) = def.get("requireRealm").and_then(Value::as_str) {
                if !realm_at_least(
                    p.save
                        .get("realm")
                        .and_then(Value::as_str)
                        .unwrap_or("pham_nhan"),
                    required,
                ) {
                    return fail("Chưa đủ cảnh giới trang bị.");
                }
            }
            if let Some(required) = def.get("requireGender").and_then(Value::as_str) {
                if p.appearance
                    .get("gender")
                    .and_then(Value::as_str)
                    .unwrap_or("male")
                    != required
                {
                    return fail("Trang bị không phù hợp giới tính.");
                }
            }
            if !boxes::dao_allowed(state, p, def) {
                return fail("Chưa theo đúng đạo hoặc đạo này chưa mở để dùng trang bị.");
            }
            if bag_item_count(&p.save, item_id) == 0 {
                return fail("Không có vật phẩm này trong túi.");
            }

            if p.save
                .get("equipment")
                .and_then(|v| v.as_object())
                .is_none()
            {
                p.save["equipment"] = json!({});
            }
            let prev = p.save["equipment"]
                .get(&slot)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if prev.as_deref().is_some_and(|old| {
                !old.is_empty() && old != item_id && bag_item_count(&p.save, old) == u32::MAX
            }) {
                return fail("Không còn chỗ trả trang bị đang dùng vào túi.");
            }
            remove_bag_item(&mut p.save, item_id, 1);
            if let Some(old_id) = &prev {
                if !old_id.is_empty() {
                    return_bound_equipment(&mut p.save, &old_id);
                }
            }
            p.save["equipment"][&slot] = json!(item_id);
            crate::systems::cultivation::bi_tich::record_equipment(&mut p.save, item_id);
            if slot == "ao" {
                p.appearance["outfit"] = json!(item_id);
            } else if slot == "vu_khi" {
                p.appearance["weapon"] = json!(item_id);
            }
            p.recompute_vitals(state.game_data.get("ITEMS").unwrap_or(&json!({})));
            push_player_state(p, "item.equip", None);
            Some(json!({ "ok": true,"equipped":item_id,"unequipped":prev,"slot":slot }))
        }

        "item.unequip" => {
            let slot_id = payload
                .get("slotId")
                .or_else(|| payload.get("slot"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(cur) = p
                .save
                .get("equipment")
                .and_then(|eq| eq.get(slot_id))
                .and_then(|v| v.as_str())
                .filter(|id| !id.is_empty())
                .map(|s| s.to_string())
            else {
                return fail("Ô trang bị đang trống.");
            };
            if bag_item_count(&p.save, &cur) == u32::MAX {
                return fail("Không còn chỗ trả trang bị đang dùng vào túi.");
            }
            p.save["equipment"][slot_id] = json!(null);
            return_bound_equipment(&mut p.save, &cur);
            p.recompute_vitals(state.game_data.get("ITEMS").unwrap_or(&json!({})));
            push_player_state(p, "item.unequip", None);
            Some(json!({ "ok": true,"unequipped":cur,"slot":slot_id }))
        }

        "item.sell" => {
            let item_id = payload.get("itemId").and_then(|v| v.as_str()).unwrap_or("");
            let Some(qty) = requested_qty(payload, "qty") else {
                return fail("Số lượng không hợp lệ.");
            };
            let Some(price) = item_sale_price(state, item_id) else {
                return fail("Vật phẩm này không thể bán cho NPC.");
            };
            let Some(total) = price.checked_mul(qty as i64) else {
                return fail("Giá trị giao dịch vượt giới hạn.");
            };
            let Some(stones) = stones_of(&p.save).checked_add(total) else {
                return fail("Linh Thạch đã đạt giới hạn.");
            };
            if remove_bag_item(&mut p.save, item_id, qty) {
                p.save["stones"] = json!(stones);
                push_player_state(p, "item.sell", None);
                Some(json!({
                    "ok": true,
                    "price": price,
                    "qty": qty,
                    "total": total,
                    "toast": "Đã bán vật phẩm."
                }))
            } else {
                Some(json!({ "ok": false, "why": "Không có vật phẩm trong túi." }))
            }
        }

        "item.discard" => {
            let item_id = payload.get("itemId").and_then(|v| v.as_str()).unwrap_or("");
            let Some(qty) = requested_qty(payload, "qty") else {
                return fail("Số lượng không hợp lệ.");
            };
            if !disposal_rules::can_discard(state, &p.save, item_id) {
                return fail("Vật phẩm này cần giữ cho tiến trình, không thể vứt bỏ.");
            }
            if !remove_bag_item(&mut p.save, item_id, qty) {
                return fail("Không có vật phẩm trong túi.");
            }
            push_player_state(p, "item.discard", None);
            Some(json!({ "ok": true }))
        }

        "item.tayNiem" | "hop.mo" | "thanbinh.quay" => {
            if !state.transaction_storage_ready() {
                return fail("Giao dịch vật phẩm này chưa mở khi dùng PostgreSQL.");
            }
            let request = match inventory_request(state, p, cmd, used_item, payload) {
                Ok(request) => request,
                Err(why) => return fail(why),
            };
            let before = p.save.clone();
            match state.transact_market(p, |p| {
                if let Some(cached) = request
                    .as_ref()
                    .and_then(|request| inventory_receipt(&p.save, request))
                {
                    return (cached, false);
                }
                let result = if cmd == "item.tayNiem" {
                    cleanse_binding(state, p, used_item)
                } else if cmd == "thanbinh.quay" {
                    than_binh::roll(state, p)
                } else {
                    boxes::open_box(state, p, used_item)
                };
                let changed = result["ok"] == true;
                if changed {
                    if let Some(request) = &request {
                        remember_inventory_receipt(&mut p.save, request, &result);
                    }
                }
                (result, changed)
            }) {
                Ok(result) => {
                    if result["ok"] == true {
                        push_player_state(p, cmd, None);
                    }
                    Some(result)
                }
                Err(error) => {
                    tracing::error!(%error, command = cmd, "Cannot commit inventory transaction");
                    let applied = p.save != before
                        || request
                            .as_ref()
                            .and_then(|request| inventory_receipt(&p.save, request))
                            .is_some_and(|receipt| receipt["ok"] == true);
                    if applied {
                        // A published journal cannot be undone safely. Reflect
                        // its canonical bag now, but do not acknowledge durable
                        // success until recovery completes on the same request.
                        push_player_state(p, "inventory.persistencePending", None);
                        Some(json!({"ok":false,"code":"inventory_persistence_pending",
                            "applied":true,"pending":true,"retryable":request.is_some(),
                            "why":"Hành trang đã thay đổi; máy chủ đang hoàn tất lưu. Chỉ gửi lại đúng mã yêu cầu này để kiểm tra, không tạo yêu cầu mới."}))
                    } else {
                        Some(json!({"ok":false,"applied":false,"retryable":true,
                            "why":"Chưa lưu được giao dịch; vật phẩm chưa bị tiêu."}))
                    }
                }
            }
        }

        "bag.expand" => {
            let cur_slots = p
                .save
                .get("bagSlots")
                .and_then(Value::as_i64)
                .unwrap_or(90)
                .max(90);
            if cur_slots >= 300 {
                return fail("Hành trang đã đạt giới hạn.");
            }
            let cost =
                (BAG_EXPAND_COST as f64 * 1.1_f64.powi((cur_slots - 90) as i32)).round() as i64;
            if stones_of(&p.save) < cost {
                return fail("Không đủ Linh Thạch.");
            }
            add_stones(&mut p.save, -cost);
            p.save["bagSlots"] = json!(cur_slots + 1);
            push_player_state(p, "bag.expand", None);
            Some(json!({ "ok": true, "toast": "Đã mở thêm ô hành trang!" }))
        }

        "bag.useItem" => fail("Hãy dùng vật phẩm qua chức năng tương ứng."),

        "loot.pick" => {
            let loot_id = payload
                .get("id")
                .or_else(|| payload.get("lootId"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let now_ms = AppState::now_ms();
            let (ppx, ppy) = room
                .players
                .get(player_id)
                .map(|p| (p.x, p.y))
                .unwrap_or((0.0, 0.0));
            let pickup_qty = if let Some(gl) = room.loot.get(&loot_id) {
                if now_ms >= gl.expires_at_ms {
                    return fail("Vật phẩm đã biến mất.");
                }
                // Loot.OWNER_SECS = 45: chỉ người hạ quái nhặt được trong 45s đầu
                let owner_until = gl.expires_at_ms - (LOOT_EXPIRE_SECS - LOOT_OWNER_SECS) * 1000;
                if let Some(owner) = &gl.owner_id {
                    if owner != player_id && now_ms < owner_until {
                        return fail("Vật phẩm của người khác.");
                    }
                }
                // Loot.PICK_R = 40 (cộng sai số đồng bộ vị trí)
                if (gl.x - ppx).powi(2) + (gl.y - ppy).powi(2) > LOOT_PICK_R.powi(2) {
                    return fail("Đứng gần hơn để nhặt.");
                }
                quest_loot_pickup_quantity(
                    state,
                    &room.players.get(player_id)?.save,
                    &gl.item_id,
                    gl.qty,
                )
            } else {
                return Some(json!({ "ok": false, "why": "Vật phẩm đã được nhặt." }));
            };
            if pickup_qty == 0 {
                return fail("Đã đủ vật phẩm hoặc không còn cần cho nhiệm vụ này.");
            }
            if let Some(mut gl) = room.loot.remove(&loot_id) {
                if let Some(p) = room.players.get_mut(player_id) {
                    add_bag_item(&mut p.save, &gl.item_id, pickup_qty);
                    push_player_state(p, "loot.pick", None);
                }
                gl.qty -= pickup_qty;
                if gl.qty > 0 {
                    let remaining = gl.to_json();
                    room.loot.insert(loot_id, gl);
                    broadcast_room(&room, &json!({"op":"loot","l":[remaining]}));
                } else {
                    let by = player_id.to_string();
                    broadcast_room(
                        &room,
                        &json!({ "op": "loot_gone", "id": loot_id, "by": by }),
                    );
                }
                Some(json!({ "ok": true }))
            } else {
                Some(json!({ "ok": false, "why": "Vật phẩm đã được nhặt." }))
            }
        }

        "brew" => {
            let recipe_id = payload
                .get("recipeId")
                .or_else(|| payload.get("id"))
                .or_else(|| payload.get("itemId"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(qty) = requested_qty(payload, "n").filter(|qty| *qty <= 99) else {
                return fail("Số lượng không hợp lệ.");
            };
            if !alchemy_rules::near_cauldron(state, p) {
                return fail("Phải đứng gần Đan Lô để luyện đan hoặc chế phù.");
            }
            if recipe_id == "dinh_co_dan" {
                let result = crate::systems::cultivation::hau_ky::brew(state, p, qty);
                if result["ok"] == true {
                    push_player_state(p, "brew", None);
                }
                return Some(result);
            }
            let result = alchemy_rules::brew(state, p, recipe_id, qty, rand::random::<f64>);
            if result["ok"] == true {
                push_player_state(p, "brew", None);
            }
            Some(result)
        }

        "talisman.buy" | "formation.buy" | "food.buy" => {
            let item_id = payload
                .get("itemId")
                .or_else(|| payload.get("id"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(qty) = requested_qty(payload, "n").filter(|n| *n == 1 || *n == 5) else {
                return fail("Chỉ bán gói 1 hoặc 5.");
            };
            let table = match cmd {
                "talisman.buy" => "Talismans",
                "formation.buy" => "Formations",
                _ => "Food",
            };
            if table == "Formations" && qty != 1 {
                return fail("Trận bàn chỉ mua từng món.");
            }
            let defs = state.game_data.get(table).and_then(|d| d.get("DEFS"));
            let shop_id = defs
                .and_then(Value::as_object)
                .and_then(|d| {
                    d.iter().find(|(id, def)| {
                        id.as_str() == item_id
                            || def.get("item").and_then(Value::as_str) == Some(item_id)
                    })
                })
                .map(|(id, _)| id.as_str())
                .unwrap_or(item_id);
            let actual_item = defs
                .and_then(|d| d.get(shop_id))
                .and_then(|d| d.get("item"))
                .and_then(Value::as_str)
                .unwrap_or(item_id);
            let realm = p
                .save
                .get("realm")
                .and_then(Value::as_str)
                .unwrap_or("pham_nhan");
            if let Some(required) = defs
                .and_then(|d| d.get(shop_id))
                .and_then(|d| d.get("minRealm"))
                .and_then(Value::as_str)
            {
                if !realm_at_least(realm, required) {
                    return fail("Chưa đủ cảnh giới mua vật phẩm này.");
                }
            }
            if table == "Formations" {
                if defs
                    .and_then(|d| d.get(shop_id))
                    .and_then(|d| d.get("reusable"))
                    .and_then(Value::as_bool)
                    == Some(true)
                    && bag_item_count(&p.save, actual_item) > 0
                {
                    return fail("Đã có Trận bàn này — dựng bao nhiêu lần cũng không mất.");
                }
                let required = defs
                    .and_then(|d| d.get(shop_id))
                    .and_then(|d| d.get("minRealm"))
                    .or_else(|| state.game_data.get(table).and_then(|d| d.get("MIN_REALM")))
                    .and_then(Value::as_str)
                    .unwrap_or("truc_co_1");
                if !realm_at_least(realm, required) {
                    return fail("Chưa đủ cảnh giới mua trận bàn này.");
                }
            }
            let unit = match shop_cost(state, table, shop_id) {
                Some(c) => c,
                None => return fail("Cửa hàng không bán món này."),
            };
            if unit < 0 {
                return fail("Giá bán không hợp lệ.");
            }
            let total = unit.saturating_mul(qty as i64);
            let today = (AppState::now_ms() + 25_200_000) / 86_400_000;
            let daily_limit = state
                .game_data
                .get(table)
                .and_then(|t| t.get("SHOP"))
                .and_then(Value::as_array)
                .and_then(|a| {
                    a.iter()
                        .find(|r| r.get("id").and_then(Value::as_str) == Some(shop_id))
                })
                .and_then(|r| r.get("perDay"))
                .and_then(Value::as_u64);
            if let Some(limit) = daily_limit {
                let record = p.save.get("svShopDaily").and_then(|d| d.get(actual_item));
                let mut used = record
                    .filter(|r| r.get("day").and_then(Value::as_i64) == Some(today))
                    .and_then(|r| r.get("qty"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                if table == "Food"
                    && p.save
                        .pointer("/flags/food_mua_ngay/ngay")
                        .and_then(Value::as_i64)
                        == Some(today)
                {
                    used = used.max(
                        p.save
                            .pointer("/flags/food_mua_ngay/da")
                            .and_then(|d| d.get(actual_item))
                            .and_then(Value::as_u64)
                            .unwrap_or(0),
                    );
                }
                if used + qty as u64 > limit {
                    return fail("Đã vượt số lượng mua trong ngày.");
                }
            }
            if stones_of(&p.save) < total {
                return Some(
                    json!({ "ok": false, "why": format!("Không đủ Linh Thạch (cần {}).", total) }),
                );
            }
            add_stones(&mut p.save, -total);
            add_bag_item(&mut p.save, actual_item, qty);
            if daily_limit.is_some() {
                if !p
                    .save
                    .get("svShopDaily")
                    .map(Value::is_object)
                    .unwrap_or(false)
                {
                    p.save["svShopDaily"] = json!({});
                }
                let record = &p.save["svShopDaily"][actual_item];
                let used = if record.get("day").and_then(Value::as_i64) == Some(today) {
                    record.get("qty").and_then(Value::as_u64).unwrap_or(0)
                } else {
                    0
                };
                p.save["svShopDaily"][actual_item] = json!({"day":today,"qty":used + qty as u64});
                if table == "Food" {
                    if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
                        p.save["flags"] = json!({});
                    }
                    if p.save
                        .pointer("/flags/food_mua_ngay/ngay")
                        .and_then(Value::as_i64)
                        != Some(today)
                    {
                        p.save["flags"]["food_mua_ngay"] = json!({"ngay":today,"da":{}});
                    }
                    let used = p
                        .save
                        .pointer("/flags/food_mua_ngay/da")
                        .and_then(|d| d.get(actual_item))
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    p.save["flags"]["food_mua_ngay"]["da"][actual_item] = json!(used + qty as u64);
                }
            }
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true, "itemId": actual_item }))
        }

        "food.eat" => {
            let item_id = payload
                .get("itemId")
                .or_else(|| payload.get("id"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(def) = food_def(state, item_id) else {
                return fail("Món ăn không hợp lệ.");
            };
            let food = def.get("food").unwrap_or(&Value::Null);
            let realm = p
                .save
                .get("realm")
                .and_then(Value::as_str)
                .unwrap_or("pham_nhan");
            if let Some(req) = food.get("minRealm").and_then(Value::as_str) {
                if !realm_at_least(realm, req) {
                    return fail("Cảnh giới chưa đủ dùng món này.");
                }
            }
            if bag_item_count(&p.save, item_id) == 0 {
                return fail("Không có món ăn này.");
            }
            let now = AppState::now_ms();
            let mut active = food_active(&p.save);
            let remaining = active
                .get(item_id)
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .saturating_sub(now)
                .max(0);
            let mut replaced = Vec::new();
            for (id, until) in &active {
                let until = until.as_i64().unwrap_or(0);
                if until > now {
                    if let Some(old) = food_def(state, id) {
                        if food_power(&old) > food_power(&def) {
                            return fail("Món đang dùng mạnh hơn món này.");
                        }
                    }
                    if id != item_id {
                        replaced.push(id.clone());
                    }
                }
            }
            let add_ms =
                (food.get("hours").and_then(Value::as_i64).unwrap_or(0)).saturating_mul(3_600_000);
            let max_ms = state
                .game_data
                .get("Food")
                .and_then(|f| f.get("MAX_STACK_HOURS"))
                .and_then(Value::as_i64)
                .unwrap_or(72)
                .saturating_mul(3_600_000);
            let next = remaining.saturating_add(add_ms).min(max_ms);
            if next <= remaining {
                return fail("Món ăn hiện tại vẫn còn no.");
            }
            if !remove_bag_item(&mut p.save, item_id, 1) {
                return fail("Không có món ăn này.");
            }
            active.clear();
            active.insert(item_id.to_string(), json!(now.saturating_add(next)));
            p.save["food"] = Value::Object(active);
            if item_id == "bat_com_linh_me" {
                set_flag(&mut p.save, "da_an_com_linh_me");
            }
            if item_id == "dan_ngu_hanh" {
                set_flag(&mut p.save, "dung_dan_ngu_hanh");
            }
            send_to_player(
                p,
                &json!({
                    "op": "you",
                    "hp": p.hp.round() as i32,
                    "mp": p.mp.round() as i32,
                    "sp": p.sp.round() as i32,
                    "bp": p.bp.round() as i32
                }),
            );
            push_player_state(p, "food.eat", None);
            Some(
                json!({ "ok": true, "itemId": item_id, "until": now.saturating_add(next), "hours": food.get("hours").and_then(Value::as_i64).unwrap_or(0), "replaced": replaced }),
            )
        }

        "appearance.buy" => {
            // client gửi {field, value} (cũ: {kind, id})
            let field = payload
                .get("field")
                .or_else(|| payload.get("kind"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let value = payload
                .get("value")
                .or_else(|| payload.get("id"))
                .cloned()
                .unwrap_or(Value::Null);
            if field.is_empty() || value.is_null() {
                return fail("Thiếu thông tin ngoại trang.");
            }
            if !appearance_choice_valid(state, p, &field, &value) {
                return fail("Lựa chọn ngoại trang không hợp lệ hoặc chưa được mở khóa.");
            }
            let prices = state
                .game_data
                .get("AppearanceShop")
                .and_then(|a| a.get("PRICES"));
            let cost = prices
                .and_then(|pr| pr.get(&field))
                .and_then(|f| value.as_str().and_then(|v| f.get(v)))
                .and_then(|v| v.as_i64())
                .or_else(|| {
                    prices
                        .and_then(|pr| pr.get("global"))
                        .and_then(|v| v.as_i64())
                })
                .unwrap_or(100);
            let outfit_item = (field == "outfit")
                .then(|| value.as_str())
                .flatten()
                .filter(|id| state.game_data["ITEMS"][*id]["slot"] == "ao");
            // The public wardrobe buys item-backed outfits and equips them.
            // Keep the visual configuration and authoritative inventory in
            // agreement, including duplicate/replayed requests.
            if let Some(id) = outfit_item {
                if bag_item_count(&p.save, id) > 0
                    || p.save["equipment"].as_object().is_some_and(|equipment| {
                        equipment
                            .values()
                            .any(|equipped| equipped.as_str() == Some(id))
                    })
                {
                    return fail("Đã có bộ y phục này trong Hành Trang.");
                }
                if p.save["equipment"]["ao"].as_str().is_some_and(|previous| {
                    !previous.is_empty() && bag_item_count(&p.save, previous) == u32::MAX
                }) {
                    return fail("Không còn chỗ trả y phục đang dùng vào túi.");
                }
            } else if p.appearance.get(&field) == Some(&value) {
                return Some(json!({ "ok": true }));
            }
            if stones_of(&p.save) < cost {
                return Some(
                    json!({ "ok": false, "why": format!("Không đủ Linh Thạch (cần {}).", cost) }),
                );
            }
            add_stones(&mut p.save, -cost);
            if let Some(id) = outfit_item {
                let previous = p.save["equipment"]["ao"].as_str().map(str::to_owned);
                if !p.save["equipment"].is_object() {
                    p.save["equipment"] = json!({});
                }
                p.save["equipment"]["ao"] = json!(id);
                if let Some(previous) = previous.filter(|previous| !previous.is_empty()) {
                    return_bound_equipment(&mut p.save, &previous);
                }
                p.recompute_vitals(state.game_data.get("ITEMS").unwrap_or(&json!({})));
            }
            p.appearance[field.as_str()] = value;
            push_player_state(p, "appearance.buy", None);
            Some(json!({ "ok": true, "toast": "Đã đổi ngoại trang!" }))
        }

        "talk" => {
            if let Some(flag) = payload.get("flag").and_then(|v| v.as_str()) {
                let nearby = match flag {
                    "doc_bia_da" => nearby_interactable(state, p, "bia_da"),
                    "hoi_dao_dong" => nearby_prop(state, p, "su_phu").is_some(),
                    "nhan_viec_ly_thanh" => nearby_prop(state, p, "ly_thanh").is_some(),
                    "bai_kien_dai_phu" => nearby_prop(state, p, "dai_phu").is_some(),
                    _ => return fail("Hội thoại này chưa được máy chủ hỗ trợ."),
                };
                if !nearby {
                    return fail("Phải đứng gần nhân vật để trò chuyện.");
                }
                let stage = p.save.get("stage").and_then(Value::as_i64).unwrap_or(0);
                if (flag == "nhan_viec_ly_thanh" && stage != 5)
                    || (flag == "bai_kien_dai_phu" && stage != 7)
                {
                    return fail("Chưa đến bước hội thoại này.");
                }
                let was_set = p
                    .save
                    .get("flags")
                    .and_then(|f| f.get(flag))
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if !was_set && flag == "nhan_viec_ly_thanh" {
                    add_bag_item(&mut p.save, "truc_kiem", 1);
                    add_bag_item(&mut p.save, "bat_com_linh_me", 1);
                }
                if !was_set && flag == "bai_kien_dai_phu" {
                    add_bag_item(&mut p.save, "hat_linh_diep", 5);
                    add_bag_item(&mut p.save, "hat_huyet_thao", 5);
                }
                if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                    p.save["flags"] = json!({});
                }
                p.save["flags"][flag] = json!(true);
                push_player_state(p, "talk", None);
            }
            Some(json!({ "ok": true }))
        }

        "quest.turnIn" => {
            let cur_stage = p.save.get("stage").and_then(|v| v.as_i64()).unwrap_or(0);
            if !quest_stage_complete(state, p, cur_stage) {
                return fail("Chưa hoàn thành mục tiêu nhiệm vụ hoặc nhiệm vụ chưa mở.");
            }
            if let Some(npc) = quest_rules::turn_in_npc(cur_stage) {
                if nearby_prop(state, p, npc).is_none() {
                    return fail("Phải đứng gần người giao nhiệm vụ để báo công.");
                }
            }
            if let Err(why) = quest_rules::apply_stage_reward(&mut p.save, cur_stage) {
                return fail(&why);
            }
            let next_stage = cur_stage + 1;
            p.save["stage"] = json!(next_stage);
            add_stones(&mut p.save, (10 + 2 * cur_stage).clamp(10, 50));

            // At stage 11 (Tẩy Tuỷ Phạt Mao completed), promote Phàm Nhân -> Luyện Khí Tầng 1
            let cur_realm = p
                .save
                .get("realm")
                .and_then(|v| v.as_str())
                .unwrap_or("pham_nhan")
                .to_string();
            if cur_realm == "pham_nhan" && next_stage >= 11 {
                p.save["realm"] = json!("luyen_khi_1");
                let rs = get_realm_stats("luyen_khi_1");
                p.appearance["realm"] = json!(rs.name);
                p.recompute_vitals(state.game_data.get("ITEMS").unwrap_or(&json!({})));
                p.hp = p.hp_max;
                p.mp = p.mp_max;
                p.sp = p.sp_max;
                p.bp = p.bp_max;
            }

            push_player_state(p, "quest.turnIn", None);
            Some(json!({ "ok": true, "stage": next_stage }))
        }

        "quest.binhKhi" => {
            let item_id = payload.get("itemId").and_then(|v| v.as_str()).unwrap_or("");
            if !BINH_KHI_CHOICES.contains(&item_id) {
                return fail("Binh khí không hợp lệ.");
            }
            if p.save.get("stage").and_then(Value::as_i64) != Some(14)
                || nearby_prop(state, p, "dai_phu").is_none()
            {
                return fail("Chưa đến bước nhận binh khí ở Đại Phu.");
            }
            if [BINH_KHI_FLAG, LEGACY_BINH_KHI_FLAG].iter().any(|key| {
                p.save
                    .get("flags")
                    .and_then(|flags| flags.get(*key))
                    .is_some()
            }) {
                return fail("Đã nhận binh khí rồi.");
            }
            if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                p.save["flags"] = json!({});
            }
            p.save["flags"][BINH_KHI_FLAG] = json!(item_id);
            add_bag_item(&mut p.save, item_id, 1);
            push_player_state(p, "quest.binhKhi", None);
            Some(json!({ "ok": true, "itemId": item_id }))
        }

        "quest.bachKhoaAnswer" => {
            if p.save.get("stage").and_then(Value::as_i64) != Some(17) {
                return fail("Chưa đến giai đoạn Bách Khoa.");
            }
            if p.map_id != "tan_vien" || nearby_prop(state, p, "su_phu").is_none() {
                return fail("Phải đứng gần Thầy Ông Nội để trả lời.");
            }
            match bach_khoa_answer(&mut p.save, payload) {
                Ok(progress) => {
                    push_player_state(p, "quest.bachKhoaAnswer", None);
                    Some(
                        json!({"ok":true,"progress":progress,"reward":if progress == 5 {300} else {0}}),
                    )
                }
                Err(why) => fail(&why),
            }
        }

        "gather" | "resource.harvest" => {
            let prop_id = payload
                .get("propId")
                .or_else(|| payload.get("id"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let Some(prop) = nearby_prop(state, p, prop_id) else {
                return fail("Tài nguyên không tồn tại hoặc ở quá xa.");
            };
            let kind = prop.get("type").and_then(Value::as_str).unwrap_or("");
            let item_id = match kind {
                "herb" => "tay_ue_thao",
                "ling_chi_prop" => "nam_linh_chi",
                "bamboo_shoot_prop" => "mang_truc",
                "mach_han_tinh" => "han_tinh_thach",
                "mach_tu_tinh" => "tu_tinh_thach",
                "mach_luc_tinh" => "luc_tinh_thach",
                "phong_tinh_mach" => "phong_tinh_thach",
                "phong_linh_thao" => "phong_linh_thao",
                "truc_co_thao" => "truc_co_thao",
                "dia_linh_qua" => "dia_linh_qua",
                "spring" => "linh_tuyen_thuy",
                "clue_prop" => "",
                "bi_tich_prop" => "manh_bi_tich_thuong",
                _ => return fail("Tài nguyên này chưa hỗ trợ thu thập."),
            };
            let now = AppState::now_ms();
            let previous = p.save.get("harvested").and_then(|h| h.get(prop_id));
            if previous
                .map(|v| {
                    v.as_bool() == Some(true)
                        || v.as_i64().map(|at| now - at < 90_000).unwrap_or(false)
                })
                .unwrap_or(false)
            {
                return fail("Tài nguyên chưa mọc lại.");
            }
            if kind == "clue_prop" && p.save.get("stage").and_then(Value::as_i64) != Some(6) {
                return fail("Chưa đến bước tìm manh mối.");
            }
            if p.save
                .get("harvested")
                .and_then(|v| v.as_object())
                .is_none()
            {
                p.save["harvested"] = json!({});
            }
            p.save["harvested"][prop_id] = if kind == "clue_prop" {
                json!(true)
            } else {
                json!(now)
            };
            add_bag_item(&mut p.save, item_id, 1);
            push_player_state(p, cmd, None);
            Some(json!({
                "ok": true,
                "itemId": item_id,
                "toast": "Thu thập thành công!"
            }))
        }

        "cave.start" | "cave.chest" => {
            if !realm_at_least(
                p.save
                    .get("realm")
                    .and_then(Value::as_str)
                    .unwrap_or("pham_nhan"),
                "luyen_khi_7",
            ) {
                return fail("Chưa đủ cảnh giới vào Hang Động.");
            }
            if cmd == "cave.chest" {
                if !flag(&p.save, "hang_dong_da_nhan")
                    || flag(&p.save, "hang_dong_da_lay_ruong")
                    || p.map_id != "hang_dong_co"
                {
                    return fail("Chưa thể nhận phần thưởng rương.");
                }
                let near_chest = state
                    .find_map_def(&p.map_id)
                    .and_then(|m| m.get("props").and_then(Value::as_array).cloned())
                    .map(|props| {
                        props.iter().any(|prop| {
                            prop.get("type").and_then(Value::as_str) == Some("cave_chest")
                                && prop
                                    .get("id")
                                    .and_then(Value::as_str)
                                    .and_then(|id| nearby_prop(state, p, id))
                                    .is_some()
                        })
                    })
                    .unwrap_or(false);
                if !near_chest || !remove_bag_item(&mut p.save, "thach_giap_tinh_hach", 1) {
                    return fail("Đứng gần rương và mang chìa khóa Thạch Giáp Tinh Hạch.");
                }
                set_flag(&mut p.save, "hang_dong_da_lay_ruong");
                for (item, qty) in brew_recipe("pha_canh_dan").unwrap() {
                    add_bag_item(&mut p.save, item, *qty);
                }
            } else {
                set_flag(&mut p.save, "hang_dong_da_nhan");
            }
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true }))
        }

        "farm.sow" => {
            let Some(plot) = plot_id(payload) else {
                return fail("Luống thuốc không hợp lệ.");
            };
            if nearby_prop(state, p, &plot).is_none() {
                return fail("Phải đứng gần luống thuốc của mình.");
            }
            let seed = payload.get("seed").and_then(|v| v.as_str()).unwrap_or("");
            let Some((_, grow, _)) = seed_def(seed) else {
                return fail("Hạt giống không hợp lệ.");
            };
            if p.save
                .get("farm")
                .and_then(|f| f.get(&plot))
                .filter(|v| !v.is_null())
                .is_some()
            {
                return fail("Luống thuốc đã có cây.");
            }
            let bound_seed = p.save["bound"][seed].as_u64().unwrap_or(0) > 0;
            if !remove_bag_item(&mut p.save, seed, 1) {
                return fail("Không có hạt giống.");
            }
            if p.save.get("farm").and_then(|v| v.as_object()).is_none() {
                p.save["farm"] = json!({});
            }
            p.save["farm"][&plot] = json!({
                "seed": seed,
                "at": AppState::now_ms(),
                "dur": grow * 1000,
                "wet": false
            });
            if bound_seed {
                p.save["farm"][&plot]["khoa"] = json!(true);
            }
            push_player_state(p, "farm.sow", None);
            Some(json!({ "ok": true }))
        }

        "farm.water" => {
            let Some(plot) = plot_id(payload) else {
                return fail("Luống thuốc không hợp lệ.");
            };
            if nearby_prop(state, p, &plot).is_none() {
                return fail("Phải đứng gần luống thuốc.");
            }
            let Some(crop) = p.save.get("farm").and_then(|f| f.get(&plot)).cloned() else {
                return fail("Luống thuốc chưa gieo hạt.");
            };
            let Some((_, grow, wet)) = crop.get("seed").and_then(Value::as_str).and_then(seed_def)
            else {
                return fail("Cây trồng không hợp lệ.");
            };
            let now = AppState::now_ms();
            let at = crop.get("at").and_then(Value::as_i64).unwrap_or(now);
            let duration = crop
                .get("dur")
                .and_then(Value::as_i64)
                .unwrap_or(grow * 1000);
            if crop.get("wet").and_then(Value::as_bool).unwrap_or(false)
                || now >= at.saturating_add(duration)
            {
                return fail("Không thể tưới thêm.");
            }
            if !flag(&p.save, "ho_bich_thuy_da_muc")
                && !remove_bag_item(&mut p.save, "linh_tuyen_thuy", 1)
            {
                return fail("Không có nước tưới.");
            }
            let elapsed = (now - at).max(0);
            p.save["farm"][&plot]["dur"] = json!(
                elapsed + ((duration - elapsed) as f64 * wet as f64 / grow as f64).round() as i64
            );
            p.save["farm"][&plot]["wet"] = json!(true);
            push_player_state(p, "farm.water", None);
            Some(json!({ "ok": true }))
        }

        "farm.harvest" => {
            let Some(plot) = plot_id(payload) else {
                return fail("Luống thuốc không hợp lệ.");
            };
            if nearby_prop(state, p, &plot).is_none() {
                return fail("Phải đứng gần luống thuốc.");
            }
            let Some(crop) = p.save.get("farm").and_then(|f| f.get(&plot)) else {
                return fail("Luống thuốc trống.");
            };
            let Some((item, _, _)) = crop.get("seed").and_then(Value::as_str).and_then(seed_def)
            else {
                return fail("Cây trồng không hợp lệ.");
            };
            let now = AppState::now_ms();
            let at = crop.get("at").and_then(Value::as_i64).unwrap_or(now);
            let duration = crop.get("dur").and_then(Value::as_i64).unwrap_or(i64::MAX);
            if duration <= 0 || now < at.saturating_add(duration) {
                return fail("Cây chưa chín.");
            }
            if !seed_rules::can_add(state, &p.save, &[(item, 1)]) {
                return fail("Hành trang đã đầy.");
            }
            let bound_crop = crop["khoa"] == true;
            if let Some(farm) = p.save.get_mut("farm").and_then(|f| f.as_object_mut()) {
                farm.remove(&plot);
            }
            add_bag_item(&mut p.save, item, 1);
            if bound_crop {
                if !p.save["bound"].is_object() {
                    p.save["bound"] = json!({});
                }
                p.save["bound"][item] = json!(p.save["bound"][item]
                    .as_u64()
                    .unwrap_or(0)
                    .saturating_add(1));
            }
            push_player_state(p, "farm.harvest", None);
            Some(json!({ "ok": true, "toast": "Thu hoạch linh thảo thành công!" }))
        }

        "fishing.catch" => Some(fishing_rules::catch(state, p)),
        "vc.xem" | "vc.vao" | "vc.ra" | "vc.quang" | "vc.giat" | "vc.giu" | "vc.thu"
        | "vc.bang" | "vc.doi" | "vc.con" => Some(fishing_rules::handle(state, p, cmd, payload)),

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{test_support, GroundLoot};
    use tokio::sync::RwLock;

    pub(super) async fn fixture() -> (Arc<AppState>, Arc<RwLock<MapRoom>>) {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let player = test_support::player(&state);
        state.accounts.insert(
            player.user_id.clone(),
            crate::state::AccountRecord {
                user_id: player.user_id.clone(),
                username: player.name.clone(),
                email: String::new(),
                linked_email: None,
                linked_email_verified: false,
                recovery_code: None,
                password_hash: String::new(),
                token: "inventory-fixture".into(),
                guest: true,
                has_char: true,
                appearance: player.appearance.clone(),
                save: player.persisted_save(),
                map_id: player.map_id.clone(),
                khu: player.khu,
                x: player.x,
                y: player.y,
                dir: player.dir,
            },
        );
        room.write()
            .await
            .players
            .insert("test-player".into(), player);
        (state, room)
    }
    pub(super) async fn call(
        state: &Arc<AppState>,
        room: &Arc<RwLock<MapRoom>>,
        cmd: &str,
        payload: Value,
    ) -> Value {
        handle_inventory_cmd(state, room, "test-player", cmd, &payload)
            .await
            .unwrap()
    }

    async fn binding_fixture() -> (
        Arc<AppState>,
        Arc<RwLock<MapRoom>>,
        tokio::sync::mpsc::UnboundedReceiver<String>,
    ) {
        let (state, room) = fixture().await;
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let save = {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.tx = tx;
            p.save["bag"] = json!({"thiet_kiem":3,"tay_niem_phu":2,"linh_ngu":2});
            p.save["bound"] = json!({"thiet_kiem":2,"tay_niem_phu":1,"linh_ngu":1});
            p.persisted_save()
        };
        let mut account = state.create_or_get_guest("binding", &Default::default());
        state.accounts.remove(&account.user_id);
        account.user_id = "test-player".into();
        account.save = save;
        state.accounts.insert(account.user_id.clone(), account);
        state.try_save_accounts().unwrap();
        (state, room, rx)
    }

    #[tokio::test]
    async fn ordinary_inventory_failure_keeps_bag_loot_and_packets_private() {
        let (state, room, mut rx) = binding_fixture().await;
        let before = room.read().await.players["test-player"].clone();
        room.write().await.loot.insert(
            "durable-loot".into(),
            GroundLoot {
                id: "durable-loot".into(),
                item_id: "linh_ngu".into(),
                qty: 2,
                x: before.x,
                y: before.y,
                owner_id: Some(before.id.clone()),
                expires_at_ms: AppState::now_ms() + 120_000,
            },
        );
        test_support::fail_writes(&state, true);
        for (cmd, payload) in [
            ("bag.expand", json!({})),
            ("item.discard", json!({"itemId":"linh_ngu","qty":1})),
            ("loot.pick", json!({"id":"durable-loot"})),
        ] {
            let rejected = call(&state, &room, cmd, payload).await;
            assert_eq!(rejected["ok"], false, "{cmd}: {rejected}");
            let room = room.read().await;
            assert_eq!(
                room.players["test-player"].persisted_save(),
                before.persisted_save()
            );
            assert!(room.loot.contains_key("durable-loot"));
            assert!(
                rx.try_recv().is_err(),
                "{cmd} must not publish before commit"
            );
        }
        test_support::fail_writes(&state, false);
        assert_eq!(
            call(&state, &room, "loot.pick", json!({"id":"durable-loot"})).await["ok"],
            true
        );
        assert!(!room.read().await.loot.contains_key("durable-loot"));
        let saved = test_support::saved_accounts(&state)
            .into_iter()
            .find(|account| account.user_id == "test-player")
            .unwrap();
        assert_eq!(bag_item_count(&saved.save, "linh_ngu"), 4);
        assert!(rx.try_recv().is_ok());
    }

    #[tokio::test]
    async fn ordinary_inventory_receipt_prevents_repeat_debit_and_intent_substitution() {
        let (state, room, _rx) = binding_fixture().await;
        state
            .active_sessions
            .insert("test-player".into(), "inventory-general-session".into());
        let request = json!({"rid":1,"itemId":"linh_ngu","qty":1});
        let accepted = call(&state, &room, "item.discard", request.clone()).await;
        assert_eq!(accepted["ok"], true);
        let after = room.read().await.players["test-player"].persisted_save();
        assert_eq!(call(&state, &room, "item.discard", request).await, accepted);
        assert_eq!(
            room.read().await.players["test-player"].persisted_save(),
            after
        );
        assert_eq!(
            call(
                &state,
                &room,
                "item.discard",
                json!({"rid":1,"itemId":"linh_ngu","qty":2})
            )
            .await["ok"],
            false
        );
        assert_eq!(
            room.read().await.players["test-player"].persisted_save(),
            after
        );
        let restarted = test_support::restart(&state);
        assert_eq!(restarted.accounts.get("test-player").unwrap().save, after);
    }

    #[test]
    fn exhausted_gacha_quest_gate_accepts_canonical_and_legacy_learned_books() {
        let state = test_support::state();
        let mut save = json!({"bag":{},"flags":{"linhNgo":{}}});
        for pool in state.game_data["Gacha"]["POOLS"]
            .as_object()
            .unwrap()
            .values()
        {
            if pool["ngoaiMach"].as_bool() == Some(true) {
                continue;
            }
            for row in pool["pool"].as_array().unwrap() {
                let id = row["id"].as_str().unwrap();
                save["flags"]["linhNgo"][id] = json!(1);
            }
        }
        assert!(gacha_pools_exhausted(&state, &save));
        let one = save["flags"]["linhNgo"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        save["flags"]["linhNgo"][&one] = json!(true);
        assert!(!gacha_pools_exhausted(&state, &save));
        save["flags"][format!("learned_{one}")] = json!(true);
        assert!(gacha_pools_exhausted(&state, &save));
    }

    #[tokio::test]
    async fn inventory_transport_receipts_scope_replays_to_server_session_and_intent() {
        let (state, room, _rx) = binding_fixture().await;
        state
            .active_sessions
            .insert("test-player".into(), "server-session-one".into());
        let request = json!({"itemId":"thiet_kiem","rid":1,"sessionId":"forged-one"});
        let result = call(&state, &room, "item.tayNiem", request.clone()).await;
        assert_eq!(result["ok"], true);
        let after = room.read().await.players["test-player"].save.clone();
        let replay = call(
            &state,
            &room,
            "item.tayNiem",
            json!({
                "itemId":"thiet_kiem","rid":1,"sessionId":"forged-two","qty":999
            }),
        )
        .await;
        assert_eq!(replay, result);
        assert_eq!(room.read().await.players["test-player"].save, after);
        assert_eq!(
            call(
                &state,
                &room,
                "hop.mo",
                json!({"itemId":"hop_qua_tan_thu","rid":1})
            )
            .await["ok"],
            false
        );
        for rid in [
            json!(null),
            json!(-1),
            json!(0),
            json!(1.5),
            json!("2"),
            json!(9_007_199_254_740_992_u64),
        ] {
            assert_eq!(
                call(
                    &state,
                    &room,
                    "item.tayNiem",
                    json!({"itemId":"thiet_kiem","rid":rid})
                )
                .await["ok"],
                false
            );
            assert_eq!(room.read().await.players["test-player"].save, after);
        }
        // A new connection starts its Gateway counter again. Its server-owned
        // session makes rid=1 a new legitimate action, even for the same item.
        state
            .active_sessions
            .insert("test-player".into(), "server-session-two".into());
        assert_eq!(
            call(&state, &room, "item.tayNiem", request).await["ok"],
            true
        );
        let save = room.read().await.players["test-player"].save.clone();
        assert_eq!(bag_item_count(&save, "tay_niem_phu"), 0);
        assert_eq!(save["bound"]["thiet_kiem"].as_u64().unwrap_or(0), 0);
    }

    #[test]
    fn bounded_inventory_receipts_reject_evicted_replays_without_blocking_new_requests() {
        let mut save = json!({"flags":{}});
        for rid in 1..=(MAX_INVENTORY_RECEIPTS as u64 + 3) {
            remember_inventory_receipt(
                &mut save,
                &InventoryRequest {
                    session: "one".into(),
                    rid,
                    intent: json!({"cmd":"hop.mo","itemId":"box"}),
                },
                &json!({"ok":true,"n":rid}),
            );
        }
        assert_eq!(
            save["flags"][INVENTORY_RECEIPTS]["receipts"]
                .as_object()
                .unwrap()
                .len(),
            MAX_INVENTORY_RECEIPTS
        );
        let request = |session: &str, rid: u64| InventoryRequest {
            session: session.into(),
            rid,
            intent: json!({"cmd":"hop.mo","itemId":"box"}),
        };
        assert_eq!(
            inventory_receipt(&save, &request("one", 1)).unwrap()["ok"],
            false
        );
        assert_eq!(
            inventory_receipt(&save, &request("one", 4)).unwrap()["n"],
            4
        );
        assert!(inventory_receipt(&save, &request("one", 10_000)).is_none());
        assert!(inventory_receipt(&save, &request("two", 1)).is_none());
    }

    #[tokio::test]
    async fn binding_cleanse_spends_one_scroll_unlocks_one_copy_and_persists_before_state() {
        let (state, room, mut rx) = binding_fixture().await;
        let before_stones = room.read().await.players["test-player"].save["stones"].clone();
        for remaining in [1, 0] {
            let result = call(
                &state,
                &room,
                "item.tayNiem",
                json!({"itemId":"thiet_kiem","qty":999,"bound":0}),
            )
            .await;
            assert_eq!(result["ok"], true);
            assert_eq!(result["name"], "Thiết Kiếm");
            assert_eq!(result["con"], remaining);
            let saved: Vec<crate::state::AccountRecord> =
                crate::state::test_support::saved_accounts(&state);
            let saved = &saved
                .iter()
                .find(|a| a.user_id == "test-player")
                .unwrap()
                .save;
            assert_eq!(saved["bag"]["thiet_kiem"], 3);
            assert_eq!(
                saved["bag"]["tay_niem_phu"].as_u64().unwrap_or(0),
                remaining
            );
            assert_eq!(
                saved["bound"]["thiet_kiem"].as_u64().unwrap_or(0),
                remaining
            );
            assert_eq!(saved["bound"]["linh_ngu"], 1);
            assert!(saved["bound"].get("tay_niem_phu").is_none());
            assert_eq!(saved["stones"], before_stones);
            let event: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
            assert_eq!(event["op"], "state");
            assert_eq!(event["reason"], "item.tayNiem");
            assert_eq!(event["save"]["bag"], saved["bag"]);
            assert_eq!(event["save"]["bound"], saved["bound"]);
        }
        let before = room.read().await.players["test-player"].save.clone();
        assert_eq!(
            call(
                &state,
                &room,
                "item.tayNiem",
                json!({"itemId":"thiet_kiem"})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn binding_cleanse_checks_bag_binding_equipment_scroll_and_permanent_market_locks() {
        let mut state = test_support::state();
        let mut p = test_support::player(&state);
        p.save["bag"] = json!({"thiet_kiem":1,"tay_niem_phu":1,"linh_ngu":1});
        p.save["bound"] = json!({"thiet_kiem":1,"linh_ngu":1});
        p.save["equipment"]["vu_khi"] = json!("thiet_dao");
        let original = p.save.clone();
        for id in ["unknown", "linh_ngu", "thiet_dao"] {
            assert_eq!(cleanse_binding(&state, &mut p, id)["ok"], false);
            assert_eq!(p.save, original);
        }
        for field in ["bound", "bag"] {
            p.save = original.clone();
            p.save[field][if field == "bag" {
                "tay_niem_phu"
            } else {
                "thiet_kiem"
            }] = json!(0);
            let before = p.save.clone();
            assert_eq!(cleanse_binding(&state, &mut p, "thiet_kiem")["ok"], false);
            assert_eq!(p.save, before);
        }
        p.save = original.clone();
        Arc::get_mut(&mut state).unwrap().world_data["Market"]["KHOA_TIEN_TRINH"]["thiet_kiem"] =
            json!(true);
        assert_eq!(cleanse_binding(&state, &mut p, "thiet_kiem")["ok"], false);
        assert_eq!(p.save, original);
        Arc::get_mut(&mut state).unwrap().world_data["Market"]["MO_CHO"]["thiet_kiem"] =
            json!(true);
        assert_eq!(cleanse_binding(&state, &mut p, "thiet_kiem")["ok"], true);
    }

    #[tokio::test]
    async fn binding_cleanse_refuses_unresolved_storage_without_consumption_or_success_packet() {
        let (state, room, mut rx) = binding_fixture().await;
        let before = room.read().await.players["test-player"].save.clone();
        let disk = serde_json::to_vec(&crate::state::test_support::saved_accounts(&state)).unwrap();
        crate::state::test_support::fail_writes(&state, true);
        assert_eq!(
            call(
                &state,
                &room,
                "item.tayNiem",
                json!({"itemId":"thiet_kiem"})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
        assert_eq!(
            serde_json::to_vec(&crate::state::test_support::saved_accounts(&state)).unwrap(),
            disk
        );
        assert!(rx.try_recv().is_err());
        crate::state::test_support::fail_writes(&state, false);
        assert_eq!(
            call(
                &state,
                &room,
                "item.tayNiem",
                json!({"itemId":"thiet_kiem"})
            )
            .await["ok"],
            true
        );
    }

    #[tokio::test]
    async fn binding_cleanse_concurrent_requests_cannot_unlock_more_copies_than_scrolls() {
        let (state, room, _rx) = binding_fixture().await;
        room.write()
            .await
            .players
            .get_mut("test-player")
            .unwrap()
            .save["bag"]["tay_niem_phu"] = json!(1);
        let (first, second) = tokio::join!(
            call(
                &state,
                &room,
                "item.tayNiem",
                json!({"itemId":"thiet_kiem"})
            ),
            call(
                &state,
                &room,
                "item.tayNiem",
                json!({"itemId":"thiet_kiem"})
            ),
        );
        assert_eq!(
            usize::from(first["ok"] == true) + usize::from(second["ok"] == true),
            1
        );
        let room = room.read().await;
        assert_eq!(room.players["test-player"].save["bound"]["thiet_kiem"], 1);
        assert_eq!(
            bag_item_count(&room.players["test-player"].save, "tay_niem_phu"),
            0
        );
    }

    #[tokio::test]
    async fn equipment_swap_and_unequip_return_bound_copies_so_they_cannot_launder_bindings() {
        let (state, room) = fixture().await;
        {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["realm"] = json!("luyen_khi_4");
            p.save["equipment"]["vu_khi"] = json!("thiet_dao");
            p.save["bag"] = json!({"thiet_dao":2,"thiet_kiem":1});
            p.save["bound"] = json!({"thiet_dao":1,"thiet_kiem":1});
        }
        assert_eq!(
            call(&state, &room, "item.equip", json!({"itemId":"thiet_kiem"})).await["ok"],
            true
        );
        {
            let room = room.read().await;
            let save = &room.players["test-player"].save;
            assert_eq!(save["equipment"]["vu_khi"], "thiet_kiem");
            assert_eq!(save["bag"]["thiet_dao"], 3);
            assert_eq!(save["bound"]["thiet_dao"], 2);
            assert!(save["bound"].get("thiet_kiem").is_none());
        }
        assert_eq!(
            call(&state, &room, "item.unequip", json!({"slotId":"vu_khi"})).await["ok"],
            true
        );
        {
            let room = room.read().await;
            let save = &room.players["test-player"].save;
            assert_eq!(save["bag"]["thiet_kiem"], 1);
            assert_eq!(save["bound"]["thiet_kiem"], 1);
        }
        assert_eq!(
            call(
                &state,
                &room,
                "item.tayNiem",
                json!({"itemId":"thiet_kiem"})
            )
            .await["ok"],
            false
        );
    }

    #[tokio::test]
    async fn equipment_return_overflow_and_empty_slot_are_rejected_without_item_loss() {
        let (state, room) = fixture().await;
        {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["realm"] = json!("luyen_khi_4");
            p.save["equipment"]["vu_khi"] = json!("thiet_dao");
            p.save["bag"] = json!({"thiet_dao":u32::MAX,"thiet_kiem":1});
            p.save["bound"] = json!({"thiet_dao":1});
        }
        let before = room.read().await.players["test-player"].save.clone();
        for (command, payload) in [
            ("item.equip", json!({"itemId":"thiet_kiem"})),
            ("item.unequip", json!({"slotId":"vu_khi"})),
            ("item.unequip", json!({"slotId":"not-a-slot"})),
        ] {
            assert_eq!(call(&state, &room, command, payload).await["ok"], false);
            assert_eq!(room.read().await.players["test-player"].save, before);
        }
        {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["bag"].as_object_mut().unwrap().remove("thiet_dao");
        }
        let before = room.read().await.players["test-player"].save.clone();
        assert_eq!(
            call(&state, &room, "item.equip", json!({"itemId":"thiet_dao"})).await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
    }

    #[tokio::test]
    async fn box_opening_commits_server_reward_before_state_and_cannot_reopen_spent_box() {
        let (state, room, mut rx) = binding_fixture().await;
        {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["realm"] = json!("luyen_khi_1");
            p.save["bag"]["hop_qua_tan_thu"] = json!(1);
        }
        let before = room.read().await.players["test-player"].save.clone();
        let result = call(&state, &room, "hop.mo", json!({
            "itemId":"hop_qua_tan_thu","n":999,"item":"linh_thach","ket":[{"item":"linh_thach","n":9999999}]
        })).await;
        assert_eq!(result["ok"], true);
        assert_eq!(result["ket"].as_array().unwrap().len(), 1);
        assert_eq!(result["ket"][0]["item"], "manh_yeu_dan_cap_3");
        assert_eq!(result["ket"][0]["n"], 1);
        assert_eq!(result["ket"][0]["khoa"], true);
        let saved: Vec<crate::state::AccountRecord> =
            crate::state::test_support::saved_accounts(&state);
        let saved = &saved
            .iter()
            .find(|a| a.user_id == "test-player")
            .unwrap()
            .save;
        assert_eq!(saved["stones"], before["stones"]);
        assert_eq!(bag_item_count(saved, "hop_qua_tan_thu"), 0);
        assert_eq!(bag_item_count(saved, "manh_yeu_dan_cap_3"), 1);
        assert_eq!(saved["bound"]["manh_yeu_dan_cap_3"], 1);
        let event: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        assert_eq!(event["reason"], "hop.mo");
        assert_eq!(event["save"]["bag"], saved["bag"]);
        assert_eq!(
            call(&state, &room, "hop.mo", json!({"itemId":"hop_qua_tan_thu"})).await["ok"],
            false
        );
        assert!(rx.try_recv().is_err());
        assert_eq!(
            room.read().await.players["test-player"].save["bag"],
            saved["bag"]
        );
    }

    #[tokio::test]
    async fn box_opening_storage_failure_keeps_box_and_emits_no_success_state() {
        let (state, room, mut rx) = binding_fixture().await;
        {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["realm"] = json!("luyen_khi_1");
            p.save["bag"]["hop_qua_tan_thu"] = json!(1);
        }
        let before = room.read().await.players["test-player"].save.clone();
        crate::state::test_support::fail_writes(&state, true);
        assert_eq!(
            call(&state, &room, "hop.mo", json!({"itemId":"hop_qua_tan_thu"})).await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
        assert!(rx.try_recv().is_err());
        crate::state::test_support::fail_writes(&state, false);
        assert_eq!(
            call(&state, &room, "hop.mo", json!({"itemId":"hop_qua_tan_thu"})).await["ok"],
            true
        );
    }

    #[tokio::test]
    async fn equipment_dao_gate_requires_real_relic_not_a_client_or_save_flag() {
        let (state, room) = fixture().await;
        {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["realm"] = json!("truc_co_1");
            p.save["bag"]["luc_tinh_kiem"] = json!(1);
            p.save["flags"]["dao"] = json!("chinh");
        }
        let before = room.read().await.players["test-player"].save.clone();
        assert_eq!(
            call(
                &state,
                &room,
                "item.equip",
                json!({"itemId":"luc_tinh_kiem","dao":"chinh","kiem_hap":1})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
        room.write()
            .await
            .players
            .get_mut("test-player")
            .unwrap()
            .save["bag"]["kiem_hap"] = json!(1);
        assert_eq!(
            call(
                &state,
                &room,
                "item.equip",
                json!({"itemId":"luc_tinh_kiem"})
            )
            .await["ok"],
            true
        );
        assert_eq!(
            room.read().await.players["test-player"].save["equipment"]["vu_khi"],
            "luc_tinh_kiem"
        );
        assert_eq!(
            bag_item_count(&room.read().await.players["test-player"].save, "kiem_hap"),
            1
        );
    }

    #[tokio::test]
    async fn every_later_quest_stage_checks_its_public_objectives() {
        let (state, room) = fixture().await;
        let mut r = room.write().await;
        let p = r.players.get_mut("test-player").unwrap();
        let empty = json!({"realm":"pham_nhan","flags":{},"bag":{}});
        for stage in 19..=38 {
            p.save = empty.clone();
            assert!(
                !quest_stage_complete(&state, p, stage),
                "empty stage {stage}"
            );
        }
        let cases = [
            (
                19,
                "pham_nhan",
                json!({"tan_tu_chien_bang_xong":true}),
                json!({"phong_linh_thao":10,"nam_linh_chi":5}),
            ),
            (
                20,
                "pham_nhan",
                json!({"hang_dong_da_lay_ruong":true,"ren_vu_khi_chinh":true}),
                json!({}),
            ),
            (
                21,
                "pham_nhan",
                json!({"huyet_sac_boss":true,"dai_hoi_tham_gia":3}),
                json!({}),
            ),
            (22, "luyen_khi_10", json!({"thang_dai_phu":true}), json!({})),
            (23, "pham_nhan", json!({"ha_xich_long":true}), json!({})),
            (
                24,
                "truc_co_1",
                json!({"dung_dan_ngu_hanh":true}),
                json!({"tran_ban_liet_hoa":1}),
            ),
            (25, "truc_co_1", json!({"van_tieu_giao":3}), json!({})),
            (
                26,
                "pham_nhan",
                json!({"co_tong_mon":true}),
                json!({"hon_phien":1}),
            ),
            (
                27,
                "pham_nhan",
                json!({"dot_pha_chieu":{"c":{"loi_chuong":{"t":1}}}}),
                json!({"nguu_sung":3,"nanh_ho":3}),
            ),
            (
                28,
                "pham_nhan",
                json!({"ha_xsg_bien_di":5}),
                json!({"xuyen_son_giap_phien":10}),
            ),
            (
                29,
                "pham_nhan",
                json!({"nguPho":{"linh_ngu":10000}}),
                json!({"tay_tam_dan":3}),
            ),
            (30, "pham_nhan", json!({"ha_toc_truong":true}), json!({})),
            (
                31,
                "pham_nhan",
                json!({"ha_hoang_cuu_bao":true,"xong_huyen_khong":true}),
                json!({}),
            ),
            (32, "truc_co_1", json!({}), json!({"quy_dien":1})),
            (33, "pham_nhan", json!({"giao_chuyen_dau":true}), json!({})),
            (
                34,
                "pham_nhan",
                json!({"ha_linh_ho":true,"doi_huyet_ngoc_chi":true}),
                json!({}),
            ),
            (
                35,
                "truc_co_2",
                json!({"dot_pha_chieu":{"c":{"loi_chuong":{"t":3}}}}),
                json!({}),
            ),
            (
                36,
                "pham_nhan",
                json!({"tieu_do_giao":3,"ha_tq_bien_di":100}),
                json!({"tru_ma_lenh":50,"thuy_mach_bi_phien":5,"xich_diem_quy_dan":2}),
            ),
            (37, "pham_nhan", json!({}), json!({"dinh_co_dan":1})),
            (38, "truc_co_3", json!({}), json!({})),
        ];
        for (stage, realm, flags, bag) in cases {
            p.save = json!({"realm":realm,"flags":flags,"bag":bag});
            assert!(
                quest_stage_complete(&state, p, stage),
                "complete stage {stage}"
            );
        }
    }

    #[tokio::test]
    async fn quest_submission_requires_its_npc_and_consumes_cost_once() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.save["stage"] = json!(27);
            p.save["bag"] = json!({"nguu_sung":3,"nanh_ho":3});
            p.save["flags"]["dot_pha_chieu"] = json!({"c":{"loi_chuong":{"t":1}}});
        }
        let before = room.read().await.players["test-player"].save.clone();
        assert_eq!(
            call(&state, &room, "quest.turnIn", json!({})).await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.map_id = "bat_quai_thach_phan".into();
            p.x = 432.0;
            p.y = 592.0;
        }
        assert_eq!(
            call(&state, &room, "quest.turnIn", json!({})).await["stage"],
            28
        );
        let after = room.read().await.players["test-player"].save.clone();
        assert_eq!(bag_item_count(&after, "nguu_sung"), 0);
        assert_eq!(bag_item_count(&after, "nanh_ho"), 0);
        assert!(flag(&after, "bao_cong_nop_tong_mon"));
        assert_eq!(
            call(&state, &room, "quest.turnIn", json!({})).await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, after);
    }

    #[tokio::test]
    async fn food_replacement_does_not_transfer_weaker_food_remaining_time() {
        let (state, room) = fixture().await;
        let now = AppState::now_ms();
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.save["food"] = json!({"bat_com_linh_me":now+60*3_600_000});
            p.save["bag"] = json!({"linh_ke_can":3,"bat_com_linh_me":1});
        }
        let result = call(&state, &room, "food.eat", json!({"itemId":"linh_ke_can"})).await;
        assert_eq!(result["ok"], true);
        let until = result["until"].as_i64().unwrap();
        assert!((now + 36 * 3_600_000..=now + 36 * 3_600_000 + 5000).contains(&until));
        assert_eq!(result["replaced"], json!(["bat_com_linh_me"]));
        let before = room.read().await.players["test-player"].save.clone();
        assert_eq!(
            call(
                &state,
                &room,
                "food.eat",
                json!({"itemId":"bat_com_linh_me"})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
        assert_eq!(
            call(&state, &room, "food.eat", json!({"itemId":"linh_ke_can"})).await["ok"],
            true
        );
        let r = room.read().await;
        let expires = r.players["test-player"].save["food"]["linh_ke_can"]
            .as_i64()
            .unwrap();
        assert!((now + 72 * 3_600_000..=now + 72 * 3_600_000 + 5000).contains(&expires));
    }

    #[tokio::test]
    async fn food_ticks_read_original_saves_and_migrate_old_local_wrapper() {
        let (state, room) = fixture().await;
        let now = AppState::now_ms();
        let mut r = room.write().await;
        let p = r.players.get_mut("test-player").unwrap();
        p.hp = 1.0;
        p.mp = 0.0;
        p.sp = 0.0;
        p.bp = 0.0;
        p.save["food"] =
            json!({"active":{"bat_com_linh_me":now+1000,"unknown":now+1000,"linh_ke_can":now-1}});
        let max = p.hp_max;
        assert!(tick_food(p, &state, 1.0, now));
        assert_eq!(p.hp, (1.0 + max * 0.01).min(max));
        assert_eq!(p.save["food"], json!({"bat_com_linh_me":now+1000}));
        assert!(tick_food(p, &state, 1.0, now + 1001));
        assert_eq!(p.save["food"], json!({}));
    }

    #[tokio::test]
    async fn lake_and_qi_surge_use_the_public_garden_locations() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.map_id = "vuon_ca_nhan".into();
            p.x = 400.0;
            p.y = 144.0;
            p.save["stage"] = json!(8);
        }
        assert_eq!(
            call(&state, &room, "lake.scoop", json!({})).await["ok"],
            true
        );
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.x = 272.0;
            p.y = 240.0;
            p.save["stage"] = json!(10);
            p.save["realm"] = json!("luyen_khi_1");
            p.save["bag"]["tu_khi_duoc"] = json!(1);
        }
        assert_eq!(call(&state, &room, "qi.surge", json!({})).await["ok"], true);
        let save = room.read().await.players["test-player"].save.clone();
        assert!(flag(&save, "dung_tu_khi_duoc"));
        assert_eq!(save["exp"], get_realm_stats("luyen_khi_1").exp_max as i64);
    }

    #[tokio::test]
    async fn item_use_alias_cannot_bypass_ritual_location_or_advance_a_mortal() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.save["stage"] = json!(4);
            p.save["bag"]["tay_tuy_thang"] = json!(1);
        }
        let before = room.read().await.players["test-player"].save.clone();
        assert_eq!(
            call(
                &state,
                &room,
                "bag.useItem",
                json!({"itemId":"tay_tuy_thang"})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
    }

    #[tokio::test]
    async fn bach_khoa_finishes_five_tiers_and_awards_only_once() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.x = 304.0;
            p.y = 336.0;
            p.save["stage"] = json!(17);
        }
        for tier in 0..5 {
            let result = call(
                &state,
                &room,
                "quest.bachKhoaAnswer",
                json!({"tier":tier,"question":0,"choice":bach_khoa_answers(tier)[0]}),
            )
            .await;
            assert_eq!(result["progress"], tier + 1);
            assert_eq!(result["reward"], if tier == 4 { 300 } else { 0 });
        }
        let after = room.read().await.players["test-player"].save.clone();
        assert_eq!(after["stones"], 800);
        assert_eq!(
            call(
                &state,
                &room,
                "quest.bachKhoaAnswer",
                json!({"tier":4,"question":0,"choice":bach_khoa_answers(4)[0]})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, after);
    }

    #[tokio::test]
    async fn incomplete_rewards_cannot_be_farmed() {
        let (state, room) = fixture().await;
        let before = room.read().await.players["test-player"].save.clone();
        for cmd in [
            "quest.turnIn",
            "cave.chest",
            "seed.complete",
            "seed.escortComplete",
            "seed.buyPack",
            "farm.harvest",
        ] {
            assert_eq!(
                call(&state, &room, cmd, json!({})).await["ok"],
                false,
                "{}",
                cmd
            );
        }
        assert_eq!(room.read().await.players["test-player"].save, before);
    }

    #[tokio::test]
    async fn arbitrary_owned_material_cannot_be_converted_to_rewards() {
        let (state, room) = fixture().await;
        let before = room.read().await.players["test-player"].save.clone();
        for cmd in ["bag.useItem", "hop.mo", "food.eat", "talisman.use"] {
            assert_eq!(
                call(&state, &room, cmd, json!({"itemId":"tay_ue_thao"})).await["ok"],
                false
            );
        }
        assert_eq!(room.read().await.players["test-player"].save, before);
    }

    #[tokio::test]
    async fn quantity_overflow_and_zero_are_rejected() {
        let (state, room) = fixture().await;
        for qty in [0_u64, 4_294_967_297, u64::MAX] {
            assert_eq!(
                call(
                    &state,
                    &room,
                    "item.sell",
                    json!({"itemId":"tay_ue_thao","qty":qty})
                )
                .await["ok"],
                false
            );
        }
        assert_eq!(room.read().await.players["test-player"].save["stones"], 500);
        assert_eq!(
            room.read().await.players["test-player"].save["bag"]["tay_ue_thao"],
            3
        );
    }

    #[tokio::test]
    async fn npc_sales_use_catalog_prices_and_return_exact_totals() {
        let (state, room) = fixture().await;
        for (id, price, qty) in [
            ("linh_ngu", 4, 3),
            ("phu_thanh_tam", 2, 2),
            ("thiet_kiem", 6, 1),
            ("luc_tinh_thach", 30, 2),
            ("nam_luyen_khi_huyet_anh", 24, 1),
        ] {
            assert_eq!(state.game_data["ITEMS"][id]["sellPrice"], price);
            {
                let mut r = room.write().await;
                let p = r.players.get_mut("test-player").unwrap();
                p.save["stones"] = json!(100);
                p.save["bag"] = json!({});
                p.save["bag"][id] = json!(qty);
            }
            let response = call(
                &state,
                &room,
                "item.sell",
                json!({"itemId":id,"qty":qty,"price":i64::MAX,"sellPrice":i64::MAX,"total":i64::MAX}),
            )
            .await;
            assert_eq!(response["ok"], true, "{id}");
            assert_eq!(response["price"], price, "{id}");
            assert_eq!(response["qty"], qty, "{id}");
            assert_eq!(response["total"], price * qty, "{id}");
            let r = room.read().await;
            let p = &r.players["test-player"];
            assert_eq!(p.save["stones"], 100 + price * qty, "{id}");
            assert!(p.save["bag"].get(id).is_none(), "{id}");
        }
    }

    #[tokio::test]
    async fn nonsellable_and_unknown_owned_items_cannot_be_sold() {
        let (state, room) = fixture().await;
        let ids = [
            "tay_ue_thao",
            "truc_kiem",
            "tran_ban_dao_gia",
            "bi_tich_hoa_cau",
            "linh_thach",
            "nam_linh_chi",
            "bach_y",
            "unknown_owned_item",
        ];
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            for id in ids {
                p.save["bag"][id] = json!(2);
            }
        }
        let before = room.read().await.players["test-player"].save.clone();
        for id in ids {
            assert_eq!(
                call(&state, &room, "item.sell", json!({"itemId":id,"qty":1})).await["ok"],
                false,
                "{id}"
            );
            assert_eq!(
                room.read().await.players["test-player"].save,
                before,
                "{id}"
            );
        }
    }

    #[tokio::test]
    async fn missing_or_invalid_npc_prices_never_fall_back_to_flat_rewards() {
        for invalid in [
            None,
            Some(Value::Null),
            Some(json!(-1)),
            Some(json!("6")),
            Some(json!(1.5)),
            Some(json!(0)),
        ] {
            let (mut state, room) = fixture().await;
            let def = Arc::get_mut(&mut state).unwrap().game_data["ITEMS"]["thiet_kiem"]
                .as_object_mut()
                .unwrap();
            if let Some(invalid) = invalid {
                def.insert("sellPrice".into(), invalid);
            } else {
                def.remove("sellPrice");
            }
            room.write()
                .await
                .players
                .get_mut("test-player")
                .unwrap()
                .save["bag"]["thiet_kiem"] = json!(2);
            let before = room.read().await.players["test-player"].save.clone();
            assert_eq!(
                call(&state, &room, "item.sell", json!({"itemId":"thiet_kiem"})).await["ok"],
                false
            );
            assert_eq!(room.read().await.players["test-player"].save, before);
        }
    }

    #[tokio::test]
    async fn npc_sales_consume_bound_copies_first_and_preserve_other_bindings() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.save["bag"]["thiet_kiem"] = json!(5);
            p.save["bound"] = json!({"thiet_kiem":3,"linh_ngu":2});
        }
        for (qty, bag, bound) in [(2, 3, Some(1)), (2, 1, None), (1, 0, None)] {
            assert_eq!(
                call(
                    &state,
                    &room,
                    "item.sell",
                    json!({"itemId":"thiet_kiem","qty":qty})
                )
                .await["ok"],
                true
            );
            let r = room.read().await;
            let save = &r.players["test-player"].save;
            assert_eq!(bag_item_count(save, "thiet_kiem"), bag);
            assert_eq!(save["bound"]["thiet_kiem"].as_u64(), bound);
            assert_eq!(save["bound"]["linh_ngu"], 2);
        }
    }

    #[tokio::test]
    async fn rejected_npc_sales_are_atomic_for_overflow_or_insufficient_quantity() {
        for (price, stones, bag, qty) in
            [(i64::MAX, 0, 2, 2), (6, i64::MAX - 5, 1, 1), (6, 100, 1, 2)]
        {
            let (mut state, room) = fixture().await;
            Arc::get_mut(&mut state).unwrap().game_data["ITEMS"]["thiet_kiem"]["sellPrice"] =
                json!(price);
            {
                let mut r = room.write().await;
                let p = r.players.get_mut("test-player").unwrap();
                p.save["stones"] = json!(stones);
                p.save["bag"]["thiet_kiem"] = json!(bag);
                p.save["bound"] = json!({"thiet_kiem":bag});
            }
            let before = room.read().await.players["test-player"].save.clone();
            assert_eq!(
                call(
                    &state,
                    &room,
                    "item.sell",
                    json!({"itemId":"thiet_kiem","qty":qty})
                )
                .await["ok"],
                false
            );
            assert_eq!(room.read().await.players["test-player"].save, before);
        }
    }

    #[tokio::test]
    async fn forge_is_location_gated_and_consumes_exact_catalog_cost() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.x = 15.0 * 32.0 + 16.0;
            p.y = 18.0 * 32.0 + 16.0;
            p.save["bag"]["huyen_thiet_khoang"] = json!(2);
            p.save["stage"] = json!(20);
        }
        let result = call(&state, &room, "forge.make", json!({"itemId":"thiet_kiem"})).await;
        assert_eq!(result["ok"], true);
        let save = &room.read().await.players["test-player"].save;
        assert_eq!(save["stones"], 450);
        assert_eq!(bag_item_count(save, "huyen_thiet_khoang"), 0);
        assert_eq!(bag_item_count(save, "thiet_kiem"), 1);
        assert_eq!(save["flags"]["ren_vu_khi_chinh"], true);
    }

    #[tokio::test]
    async fn forge_and_food_consume_bound_copies_first() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.x = 15.0 * 32.0 + 16.0;
            p.y = 18.0 * 32.0 + 16.0;
            p.save["bag"]["huyen_thiet_khoang"] = json!(3);
            p.save["bag"]["bat_com_linh_me"] = json!(2);
            p.save["bound"] = json!({"huyen_thiet_khoang":3,"bat_com_linh_me":1,"linh_ngu":2});
        }
        assert_eq!(
            call(&state, &room, "forge.make", json!({"itemId":"thiet_kiem"})).await["ok"],
            true
        );
        {
            let r = room.read().await;
            let save = &r.players["test-player"].save;
            assert_eq!(bag_item_count(save, "huyen_thiet_khoang"), 1);
            assert_eq!(save["bound"]["huyen_thiet_khoang"], 1);
        }
        assert_eq!(
            call(
                &state,
                &room,
                "food.eat",
                json!({"itemId":"bat_com_linh_me"})
            )
            .await["ok"],
            true
        );
        let r = room.read().await;
        let save = &r.players["test-player"].save;
        assert_eq!(bag_item_count(save, "bat_com_linh_me"), 1);
        assert!(save["bound"].get("bat_com_linh_me").is_none());
        assert_eq!(save["bound"]["linh_ngu"], 2);
    }

    #[tokio::test]
    async fn forge_rejects_a_full_output_stack_without_consuming_costs() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.x = 15.0 * 32.0 + 16.0;
            p.y = 18.0 * 32.0 + 16.0;
            p.save["bag"]["huyen_thiet_khoang"] = json!(2);
            p.save["bag"]["thiet_kiem"] = json!(u32::MAX);
        }
        let before = room.read().await.players["test-player"].save.clone();
        assert_eq!(
            call(&state, &room, "forge.make", json!({"itemId":"thiet_kiem"})).await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save, before);
    }

    #[tokio::test]
    async fn selected_quest_weapon_uses_public_flag_and_commits_once() {
        let (state, initial) = fixture().await;
        let room = state.get_or_create_room("duoc_vien", 1);
        let mut player = initial.write().await.players.remove("test-player").unwrap();
        let map = state.find_map_def("duoc_vien").unwrap();
        let npc = map["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|prop| prop["id"] == "dai_phu")
            .unwrap();
        player.map_id = "duoc_vien".into();
        player.x = npc["tx"].as_f64().unwrap() * 32.0 + 16.0;
        player.y = npc["ty"].as_f64().unwrap() * 32.0 + 16.0;
        room.write().await.players.insert(player.id.clone(), player);
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.save["stage"] = json!(14);
            p.save["flags"]["bi_tich_hoan_thanh"] = json!(true);
        }
        let before = room.read().await.players["test-player"].persisted_save();
        let quantity = bag_item_count(&before, "thiet_dao");
        test_support::fail_writes(&state, true);
        assert_eq!(
            call(
                &state,
                &room,
                "quest.binhKhi",
                json!({"itemId":"thiet_dao"})
            )
            .await["ok"],
            false
        );
        assert_eq!(
            room.read().await.players["test-player"].persisted_save(),
            before
        );
        test_support::fail_writes(&state, false);
        let result = call(
            &state,
            &room,
            "quest.binhKhi",
            json!({"itemId":"thiet_dao"}),
        )
        .await;
        assert_eq!(result["ok"], true, "{result}");
        let saved = room.read().await.players["test-player"].persisted_save();
        assert_eq!(saved["flags"]["dai_phu_binh_khi"], "thiet_dao");
        assert!(quest_stage_complete(
            &state,
            &room.read().await.players["test-player"],
            14
        ));
        assert_eq!(bag_item_count(&saved, "thiet_dao"), quantity + 1);
        assert_eq!(
            call(
                &state,
                &room,
                "quest.binhKhi",
                json!({"itemId":"thiet_kiem"})
            )
            .await["ok"],
            false
        );
        assert_eq!(
            room.read().await.players["test-player"].persisted_save(),
            saved
        );
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            saved
        );
    }

    #[test]
    fn legacy_quest_weapon_flag_normalizes_without_changing_inventory() {
        let mut save = json!({"stage":14,"flags":{"sv_binh_khi":"thiet_thuong","bi_tich_hoan_thanh":true},"bag":{"thiet_thuong":1}});
        let bag = save["bag"].clone();
        normalize_quest_flags(&mut save);
        assert_eq!(save["flags"]["dai_phu_binh_khi"], "thiet_thuong");
        assert_eq!(save["bag"], bag);
        let once = save.clone();
        normalize_quest_flags(&mut save);
        assert_eq!(save, once);
        let state = test_support::state();
        let mut player = test_support::player(&state);
        player.save = save;
        assert!(quest_stage_complete(&state, &player, 14));
    }

    #[tokio::test]
    async fn bach_khoa_requires_the_real_npc_and_validates_answer() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.x = 9.0 * 32.0 + 16.0;
            p.y = 10.0 * 32.0 + 16.0;
            p.save["stage"] = json!(17);
        }
        let bad = call(
            &state,
            &room,
            "quest.bachKhoaAnswer",
            json!({"tier":0,"question":0,"choice":"Câu trả lời giả"}),
        )
        .await;
        assert_eq!(bad["ok"], false);
        let good = call(
            &state,
            &room,
            "quest.bachKhoaAnswer",
            json!({"tier":0,"question":0,"choice":"Phá quan khi Đạo Hạnh đã đầy"}),
        )
        .await;
        assert_eq!(good["progress"], 1);
        assert_eq!(
            room.read().await.players["test-player"].save["flags"]["bach_khoa_17_1_progress"],
            1
        );
    }

    #[tokio::test]
    async fn food_eat_stores_expiry_and_tick_is_gradual() {
        let (state, room) = fixture().await;
        let now = AppState::now_ms();
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.hp = 10.0;
            p.save["bag"]["bat_com_linh_me"] = json!(1);
        }
        assert_eq!(
            call(
                &state,
                &room,
                "food.eat",
                json!({"itemId":"bat_com_linh_me"})
            )
            .await["ok"],
            true
        );
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            assert!(p.save["food"]["bat_com_linh_me"].as_i64().unwrap() >= now);
            assert!(tick_food(p, &state, 1.0, now));
            assert!(p.hp > 10.0 && p.hp < p.hp_max);
        }
    }

    #[tokio::test]
    async fn ritual_requires_stage_and_completes_once_at_the_spring() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.x = 25.0 * 32.0 + 16.0;
            p.y = 4.0 * 32.0 + 16.0;
            p.save["stage"] = json!(4);
            p.save["bag"]["tay_tuy_thang"] = json!(1);
        }
        let result = call(&state, &room, "ritual.tayTuy", json!({})).await;
        assert_eq!(result["ok"], true);
        let r = room.read().await;
        let p = &r.players["test-player"];
        assert_eq!(p.save["realm"], "luyen_khi_1");
        assert_eq!(p.save["flags"]["tay_tuy_xong"], true);
        assert_eq!(bag_item_count(&p.save, "tay_tuy_thang"), 0);
    }

    #[tokio::test]
    async fn qi_surge_consumes_dose_and_fills_cultivation_without_duplication() {
        let (state, room) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.map_id = "tan_vien".into();
            p.x = 25.0 * 32.0 + 16.0;
            p.y = 4.0 * 32.0 + 16.0;
            p.save["realm"] = json!("luyen_khi_2");
            p.save["exp"] = json!(30);
            p.save["bag"]["tu_khi_duoc"] = json!(1);
        }
        let result = call(&state, &room, "qi.surge", json!({})).await;
        assert_eq!(result["ok"], true);
        let r = room.read().await;
        let p = &r.players["test-player"];
        assert_eq!(p.save["exp"], get_realm_stats("luyen_khi_2").exp_max as i64);
        assert_eq!(p.save["flags"]["dung_tu_khi_duoc"], true);
        assert_eq!(bag_item_count(&p.save, "tu_khi_duoc"), 0);
    }

    #[tokio::test]
    async fn shop_resolves_definition_ids_and_enforces_price_and_daily_limit() {
        let (state, room) = fixture().await;
        assert_eq!(
            call(
                &state,
                &room,
                "talisman.buy",
                json!({"id":"thanh_tam","n":5})
            )
            .await["ok"],
            true
        );
        {
            let locked = room.read().await;
            assert_eq!(locked.players["test-player"].save["stones"], 250);
            assert_eq!(
                locked.players["test-player"].save["bag"]["phu_thanh_tam"],
                5
            );
            assert!(locked.players["test-player"].save["bag"]
                .get("thanh_tam")
                .is_none());
        }
        assert_eq!(
            call(
                &state,
                &room,
                "formation.buy",
                json!({"id":"thanh_minh_kiem"})
            )
            .await["ok"],
            false
        );
        room.write()
            .await
            .players
            .get_mut("test-player")
            .unwrap()
            .save["stones"] = json!(100_000);
        assert_eq!(
            call(&state, &room, "food.buy", json!({"id":"linh_ke_can","n":1})).await["ok"],
            true
        );
        assert_eq!(
            call(&state, &room, "food.buy", json!({"id":"linh_ke_can","n":1})).await["ok"],
            false
        );
    }

    #[tokio::test]
    async fn farm_consumes_seed_waits_and_harvests_matching_crop_once() {
        let (state, room) = fixture().await;
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut("test-player").unwrap();
            p.map_id = "vuon_ca_nhan".into();
            p.x = 112.0;
            p.y = 144.0;
        }
        assert_eq!(
            call(
                &state,
                &room,
                "farm.sow",
                json!({"plot":"plot_1","seed":"hat_linh_diep"})
            )
            .await["ok"],
            false
        );
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut("test-player").unwrap();
            add_bag_item(&mut p.save, "hat_linh_diep", 1);
            p.save["bound"] = json!({"hat_linh_diep":1});
        }
        assert_eq!(
            call(
                &state,
                &room,
                "farm.sow",
                json!({"plot":"plot_1","seed":"hat_linh_diep"})
            )
            .await["ok"],
            true
        );
        assert_eq!(
            call(&state, &room, "farm.harvest", json!({"plot":"plot_1"})).await["ok"],
            false
        );
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut("test-player").unwrap();
            assert_eq!(bag_item_count(&p.save, "hat_linh_diep"), 0);
            assert_eq!(p.save["farm"]["plot_1"]["khoa"], true);
            p.save["farm"]["plot_1"]["at"] = json!(AppState::now_ms() - 300_001);
        }
        assert_eq!(
            call(&state, &room, "farm.harvest", json!({"plot":"plot_1"})).await["ok"],
            true
        );
        assert_eq!(
            call(&state, &room, "farm.harvest", json!({"plot":"plot_1"})).await["ok"],
            false
        );
        assert_eq!(
            bag_item_count(&room.read().await.players["test-player"].save, "linh_diep"),
            1
        );
        assert_eq!(
            room.read().await.players["test-player"].save["bound"]["linh_diep"],
            1
        );
    }

    #[tokio::test]
    async fn gather_requires_real_nearby_prop_and_respawn() {
        let (state, room) = fixture().await;
        assert_eq!(
            call(&state, &room, "gather", json!({"propId":"made_up"})).await["ok"],
            false
        );
        assert_eq!(
            call(&state, &room, "gather", json!({"propId":"thao_1"})).await["ok"],
            false
        );
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut("test-player").unwrap();
            p.x = 464.0;
            p.y = 656.0;
        }
        assert_eq!(
            call(&state, &room, "gather", json!({"propId":"thao_1"})).await["ok"],
            true
        );
        assert_eq!(
            call(&state, &room, "gather", json!({"propId":"thao_1"})).await["ok"],
            false
        );
    }

    #[tokio::test]
    async fn expired_loot_cannot_be_claimed_before_cleanup_tick() {
        let (state, room) = fixture().await;
        room.write().await.loot.insert(
            "expired".into(),
            GroundLoot {
                id: "expired".into(),
                item_id: "tu_khi_dan".into(),
                qty: 1,
                x: 272.0,
                y: 848.0,
                owner_id: None,
                expires_at_ms: AppState::now_ms() - 1,
            },
        );
        assert_eq!(
            call(&state, &room, "loot.pick", json!({"id":"expired"})).await["ok"],
            false
        );
        assert_eq!(
            bag_item_count(&room.read().await.players["test-player"].save, "tu_khi_dan"),
            0
        );
    }

    fn active_unique_quest_save(save: &mut Value) {
        save["stage"] = json!(32);
        save["flags"] = json!({
            "bi_tich_nhan_viec":true,
            "hang_dong_da_nhan":true,
            "gap_an_may_gu":true
        });
        save["bag"] = json!({});
    }

    #[test]
    fn unique_quest_pickup_rechecks_need_and_caps_only_the_five_quest_items() {
        let state = test_support::state();
        let mut save = json!({});
        active_unique_quest_save(&mut save);
        for item in [
            "manh_bi_tich_ha",
            "thach_giap_tinh_hach",
            "manh_giay_am_hieu_1",
            "manh_giay_am_hieu_2",
            "manh_giay_am_hieu_3",
        ] {
            assert_eq!(quest_loot_pickup_quantity(&state, &save, item, 9), 1);
            let mut already_owned = save.clone();
            already_owned["bag"][item] = json!(1);
            assert_eq!(
                quest_loot_pickup_quantity(&state, &already_owned, item, 9),
                0
            );
            assert_eq!(quest_loot_pickup_quantity(&state, &json!({}), item, 9), 0);
            let mut completed = save.clone();
            completed["flags"]["bi_tich_hoan_thanh"] = json!(true);
            completed["flags"]["hang_dong_da_lay_ruong"] = json!(true);
            completed["flags"]["doc_am_hieu"] = json!(true);
            assert_eq!(quest_loot_pickup_quantity(&state, &completed, item, 9), 0);
            assert_eq!(quest_loot_pickup_quantity(&state, &save, item, 0), 0);
        }
        let mut wrong_stage = save.clone();
        wrong_stage["stage"] = json!(33);
        assert_eq!(
            quest_loot_pickup_quantity(&state, &wrong_stage, "manh_giay_am_hieu_1", 1),
            0
        );
        // Fragment/key needs have no extra stage or realm gate.
        assert_eq!(
            quest_loot_pickup_quantity(&state, &wrong_stage, "manh_bi_tich_ha", 9),
            1
        );
        assert_eq!(
            quest_loot_pickup_quantity(&state, &wrong_stage, "thach_giap_tinh_hach", 9),
            1
        );
        assert_eq!(quest_loot_pickup_quantity(&state, &save, "linh_ngu", 9), 9);
    }

    #[tokio::test]
    async fn unique_quest_pickup_cannot_duplicate_owned_loot_across_two_khu() {
        for item in [
            "manh_bi_tich_ha",
            "thach_giap_tinh_hach",
            "manh_giay_am_hieu_1",
            "manh_giay_am_hieu_2",
            "manh_giay_am_hieu_3",
        ] {
            let (state, first) = fixture().await;
            let second = state.get_or_create_room("tan_vien", 2);
            let mut player = first.write().await.players.remove("test-player").unwrap();
            active_unique_quest_save(&mut player.save);
            state
                .transact_player_state(&mut player, |_| (json!({"ok":true}), true))
                .unwrap();
            for (room, id) in [(&first, "quest-khu-1"), (&second, "quest-khu-2")] {
                room.write().await.loot.insert(
                    id.into(),
                    GroundLoot {
                        id: id.into(),
                        item_id: item.into(),
                        qty: 1,
                        x: player.x,
                        y: player.y,
                        owner_id: Some(player.id.clone()),
                        expires_at_ms: AppState::now_ms() + LOOT_EXPIRE_SECS * 1000,
                    },
                );
            }
            // The player leaves khu 1's unpicked loot, then picks in khu 2.
            player.khu = 2;
            state
                .transact_player_state(&mut player, |_| (json!({"ok":true}), true))
                .unwrap();
            second
                .write()
                .await
                .players
                .insert(player.id.clone(), player);
            assert_eq!(
                call(&state, &second, "loot.pick", json!({"id":"quest-khu-2"})).await["ok"],
                true
            );
            assert!(!second.read().await.loot.contains_key("quest-khu-2"));
            // Returning to the first room must use the newly persisted bag.
            let mut player = second.write().await.players.remove("test-player").unwrap();
            player.khu = 1;
            state
                .transact_player_state(&mut player, |_| (json!({"ok":true}), true))
                .unwrap();
            first
                .write()
                .await
                .players
                .insert(player.id.clone(), player);
            assert_eq!(
                call(&state, &first, "loot.pick", json!({"id":"quest-khu-1"})).await["ok"],
                false
            );
            let room = first.read().await;
            assert_eq!(bag_item_count(&room.players["test-player"].save, item), 1);
            assert_eq!(room.loot["quest-khu-1"].qty, 1);
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get("test-player")
                    .unwrap()
                    .save["bag"][item],
                1
            );
        }
    }

    #[tokio::test]
    async fn unique_quest_pickup_partial_stack_is_durable_and_preserves_normal_loot() {
        let (state, room, mut rx) = binding_fixture().await;
        {
            let mut room = room.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            active_unique_quest_save(&mut p.save);
            state
                .transact_player_state(p, |_| (json!({"ok":true}), true))
                .unwrap();
            let (x, y) = (p.x, p.y);
            for (id, item) in [
                ("quest-stack", "thach_giap_tinh_hach"),
                ("normal-stack", "linh_ngu"),
            ] {
                room.loot.insert(
                    id.into(),
                    GroundLoot {
                        id: id.into(),
                        item_id: item.into(),
                        qty: 3,
                        x,
                        y,
                        owner_id: Some("test-player".into()),
                        expires_at_ms: AppState::now_ms() + LOOT_EXPIRE_SECS * 1000,
                    },
                );
            }
        }
        test_support::fail_writes(&state, true);
        assert_eq!(
            call(&state, &room, "loot.pick", json!({"id":"quest-stack"})).await["ok"],
            false
        );
        assert_eq!(room.read().await.loot["quest-stack"].qty, 3);
        assert_eq!(
            bag_item_count(
                &room.read().await.players["test-player"].save,
                "thach_giap_tinh_hach"
            ),
            0
        );
        assert!(rx.try_recv().is_err());
        test_support::fail_writes(&state, false);
        assert_eq!(
            call(&state, &room, "loot.pick", json!({"id":"quest-stack"})).await["ok"],
            true
        );
        assert_eq!(room.read().await.loot["quest-stack"].qty, 2);
        assert_eq!(
            bag_item_count(
                &room.read().await.players["test-player"].save,
                "thach_giap_tinh_hach"
            ),
            1
        );
        let mut saw_remaining = false;
        while let Ok(packet) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&packet).unwrap();
            if packet["op"] == "loot" {
                saw_remaining |= packet["l"][0]["id"] == "quest-stack" && packet["l"][0]["n"] == 2;
            }
        }
        assert!(
            saw_remaining,
            "partial pickup must publish the remaining stack"
        );
        assert_eq!(
            call(&state, &room, "loot.pick", json!({"id":"quest-stack"})).await["ok"],
            false
        );
        assert_eq!(room.read().await.loot["quest-stack"].qty, 2);
        assert_eq!(
            call(&state, &room, "loot.pick", json!({"id":"normal-stack"})).await["ok"],
            true
        );
        assert!(!room.read().await.loot.contains_key("normal-stack"));
        let restarted = test_support::restart(&state);
        let account = restarted.accounts.get("test-player").unwrap();
        assert_eq!(bag_item_count(&account.save, "thach_giap_tinh_hach"), 1);
        assert_eq!(bag_item_count(&account.save, "linh_ngu"), 3);
    }

    #[tokio::test]
    async fn client_cannot_set_quest_flags_or_buy_arbitrary_appearance() {
        let (state, room) = fixture().await;
        assert_eq!(
            call(&state, &room, "talk", json!({"flag":"tam_kiep_thang"})).await["ok"],
            false
        );
        assert_eq!(
            call(
                &state,
                &room,
                "appearance.buy",
                json!({"field":"name","value":"Admin"})
            )
            .await["ok"],
            false
        );
        assert_eq!(
            call(
                &state,
                &room,
                "appearance.buy",
                json!({"field":"outfit","value":"thanh_minh_kiem"})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save["stones"], 500);
    }

    #[tokio::test]
    async fn wardrobe_uses_public_eye_color_field_and_equips_bought_outfits_once() {
        let (state, room) = fixture().await;
        assert_eq!(
            call(
                &state,
                &room,
                "appearance.buy",
                json!({"field":"eyeColor","value":"blue"})
            )
            .await["ok"],
            true
        );
        {
            let locked = room.read().await;
            assert_eq!(locked.players["test-player"].appearance["eyeColor"], "blue");
            assert_eq!(locked.players["test-player"].save["stones"], 400);
        }
        let original = room.read().await.players["test-player"].save["equipment"]["ao"].clone();
        assert_eq!(
            call(
                &state,
                &room,
                "appearance.buy",
                json!({"field":"outfit","value":"bach_y"})
            )
            .await["ok"],
            true
        );
        {
            let locked = room.read().await;
            let player = &locked.players["test-player"];
            assert_eq!(player.appearance["outfit"], "bach_y");
            assert_eq!(player.save["equipment"]["ao"], "bach_y");
            assert_eq!(player.save["stones"], 300);
            if let Some(original) = original.as_str() {
                assert_eq!(bag_item_count(&player.save, original), 1);
            }
        }
        assert_eq!(
            call(
                &state,
                &room,
                "appearance.buy",
                json!({"field":"outfit","value":"bach_y"})
            )
            .await["ok"],
            false
        );
        assert_eq!(room.read().await.players["test-player"].save["stones"], 300);
    }

    #[test]
    fn washing_recipe_requires_water_and_original_five_element_id() {
        assert!(brew_recipe("tay_tuy_thang")
            .unwrap()
            .contains(&("linh_tuyen_thuy", 1)));
        assert!(brew_recipe("dan_ngu_hanh").is_some());
        assert!(brew_recipe("ngu_hanh_dan").is_none());
    }
}
