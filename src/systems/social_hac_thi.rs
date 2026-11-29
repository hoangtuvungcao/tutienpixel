//! Hắc Thị rules from public modules #70/#494. Prices and event outcomes must
//! come from the server catalog; client payloads never supply either.
use super::public_rules::{add_bound, can_add, fail, flags, near_npc};
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, push_player_state, remove_bag_item,
};
use serde_json::{json, Value};

#[path = "social_hac_thi_escort.rs"]
mod escort;
pub(super) use escort::handle_sale;
#[path = "social_hac_thi_raid.rs"]
mod raid;
#[path = "social_hac_thi_robbery.rs"]
mod robbery;
pub(super) use raid::tick_player;
pub(super) use robbery::{knockout, pick_loot, pvp};
#[path = "social_hac_thi_demand.rs"]
mod demand;

pub(super) fn glow(p: &OnlinePlayer) -> u8 {
    u8::from(
        matches!(p.map_id.as_str(), "hac_phong_linh" | "hac_thi")
            && p.save["hacThi"]["tayNai"]
                .as_object()
                .into_iter()
                .flatten()
                .any(|(_, n)| n.as_u64().unwrap_or(0) > 0),
    )
}

/// Socket and map reentry must resend native state even when the durable raid
/// phase is unchanged. The original value-to-glow thresholds are not public.
pub(super) fn sync_packets(state: &AppState, p: &OnlinePlayer, now: i64) {
    crate::systems::combat::send_to_player(
        p,
        &json!({"op":"hacthi","act":"kham","kham":raid::snapshot(state,now)}),
    );
    crate::systems::combat::send_to_player(p, &json!({"op":"hacthi","act":"sang","bac":glow(p)}));
}

fn cfg(state: &AppState) -> &Value {
    &state.world_data["HacThi"]
}
fn text<'a>(state: &'a AppState, key: &str) -> &'a str {
    cfg(state)[key].as_str().unwrap_or("")
}
fn flag<'a>(state: &'a AppState, key: &str) -> &'a str {
    cfg(state)["CO"][key].as_str().unwrap_or("")
}
fn flag_set(state: &AppState, save: &Value, key: &str) -> bool {
    match &save["flags"][flag(state, key)] {
        Value::Bool(v) => *v,
        Value::Number(v) => v.as_f64().unwrap_or(0.0) != 0.0,
        Value::String(v) => !v.is_empty(),
        _ => false,
    }
}
fn set_flag(state: &AppState, save: &mut Value, key: &str, value: Value) {
    let key = flag(state, key);
    if !key.is_empty() {
        flags(save)[key] = value;
    }
}
fn stage_is(state: &AppState, save: &Value, stage: &str) -> bool {
    save["stage"].as_u64() == cfg(state)["GD"][stage].as_u64()
}
fn normalize(save: &mut Value) {
    if !save["hacThi"].is_object() {
        save["hacThi"] = json!({});
    }
    for key in ["tayNai", "tayNaiKhoa", "ho"] {
        if !save["hacThi"][key].is_object() {
            save["hacThi"][key] = json!({});
        }
    }
}
fn count(save: &Value, id: &str) -> u32 {
    save["hacThi"]["tayNai"][id]
        .as_u64()
        .unwrap_or(0)
        .min(u32::MAX as u64) as u32
}
fn bound_count(save: &Value, id: &str) -> u32 {
    save["hacThi"]["tayNaiKhoa"][id]
        .as_u64()
        .unwrap_or(0)
        .min(count(save, id) as u64) as u32
}
fn take_bundle(save: &mut Value, id: &str, n: u32) {
    let left = count(save, id).saturating_sub(n);
    let locked = bound_count(save, id).saturating_sub(n);
    for (key, n) in [("tayNai", left), ("tayNaiKhoa", locked)] {
        if n == 0 {
            save["hacThi"][key].as_object_mut().unwrap().remove(id);
        } else {
            save["hacThi"][key][id] = json!(n);
        }
    }
}
fn reputation(state: &AppState, save: &Value) -> usize {
    let points = save["hacThi"]["danh"].as_f64().unwrap_or(0.0).max(0.0);
    cfg(state)["BAC_DANH"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter(|(_, d)| points >= d["tu"].as_f64().unwrap_or(f64::MAX))
        .map(|(i, _)| i)
        .last()
        .unwrap_or(0)
}

// Local prices fill the server-only table absent from the captured client.
// Rolling demand and its disclosed local curve live in `demand`.
fn sale_price(id: &str) -> Option<i64> {
    Some(match id {
        "linh_ngu" => 100,
        "linh_ke_can" => 80,
        "tran_than_thach" => 500,
        "co_bich_moc" => 120,
        "pha_canh_dan" => 250,
        "ngu_hanh_thao" => 180,
        "nguu_sung" => 100,
        "nanh_ho" => 100,
        "yeu_dan_cap_1" => 200,
        _ => return None,
    })
}

fn sale_board(state: &AppState, save: &Value, now: i64) -> Vec<Value> {
    cfg(state)["THU_MUA"].as_array().into_iter().flatten().filter_map(|row| {
        let id = row["id"].as_str()?;
        let base = sale_price(id)?;
        let jar = demand::jar(save,id,now);
        let quotes: Vec<_> = (0..=jar.available()).map(|n| if n == 0 {0} else {jar.quote(base,n).unwrap_or(0)}).collect();
        Some(json!({"id":id,"gia":jar.price(base),"giaLo":quotes,"bac":row["bac"],"khoa":reputation(state,save)<row["bac"].as_u64().unwrap_or(0) as usize,
            "co":count(save,id),"con":jar.available(),"cc":demand::CAPACITY.saturating_sub(demand::contributed(save,id,now))}))
    }).collect()
}

fn sell_bundle(
    state: &AppState,
    p: &mut OnlinePlayer,
    payload: &Value,
    donate: bool,
    now: i64,
) -> Value {
    if p.map_id != text(state, "MAP_CHO") || !near_npc(state, p, text(state, "NPC_QUY_NHA")) {
        return fail("Hãy tới quầy Quỷ Nha trong Hắc Thị.");
    }
    let hour = (now + 25_200_000).rem_euclid(86_400_000) / 3_600_000;
    if !(11..24).contains(&hour) {
        return fail("Quầy nhận hàng từ 11h đến 24h Việt Nam.");
    }
    let id = payload["itemId"].as_str().unwrap_or("");
    let Some(row) = sale_board(state, &p.save, now)
        .into_iter()
        .find(|r| r["id"] == id)
    else {
        return fail("Quỷ Nha không thu món này.");
    };
    if row["khoa"] == true {
        return fail("Chưa đủ Hắc Danh.");
    }
    let Some(qty) = payload["qty"].as_u64().filter(|n| *n > 0 && *n <= 20) else {
        return fail("Số lượng phải từ 1 đến 20.");
    };
    let jar = demand::jar(&p.save, id, now);
    if donate && jar.available() > 0 {
        return fail("Quỷ Nha vẫn nhận hàng; hãy bán trước khi cống.");
    }
    if count(&p.save, id) < qty as u32
        || row[if donate { "cc" } else { "con" }].as_u64().unwrap_or(0) < qty
    {
        return fail("Không đủ hàng trong tay nải hoặc nhu cầu chưa hồi đủ.");
    }
    let today = (now + 25_200_000).div_euclid(86_400_000);
    if p.save["hacThi"]["thuMua"]["ngay"].as_i64() != Some(today) {
        p.save["hacThi"]["thuMua"] = json!({"ngay":today,"ban":{},"cong":{}});
    }
    let base = sale_price(id).unwrap_or(0);
    let total = if donate {
        base.saturating_mul(qty as i64)
    } else {
        jar.quote(base, qty as u32).unwrap_or(0)
    };
    let tickets_cents = total.saturating_mul(4); // 80% / 20 LT per ticket, in hundredths.
    let already = if p.save["hacThi"]["phieuNgay"]["ngay"].as_i64() == Some(today) {
        p.save["hacThi"]["phieuNgay"]["n"].as_f64().unwrap_or(0.0)
    } else {
        0.0
    };
    if !donate
        && already + tickets_cents as f64 / 100.0
            > cfg(state)["TRAN_PHIEU_NGAY"].as_f64().unwrap_or(600.0)
    {
        return fail("Đã đủ Hắc Phiếu kiếm được hôm nay.");
    }
    let cents = p.save["hacThi"]["le"].as_u64().unwrap_or(0).min(99) + tickets_cents as u64;
    let tickets = if donate { 0 } else { (cents / 100) as u32 };
    if tickets > 0 && !can_add(state, &p.save, text(state, "HAC_PHIEU"), tickets) {
        return fail("Túi đã đầy.");
    }
    take_bundle(&mut p.save, id, qty as u32);
    // Read the legacy quota before incrementing it. The native counter imports
    // that quota on first use; importing afterward would count this gift twice.
    if donate {
        demand::contribute(&mut p.save, id, qty as u32, now);
    }
    let field = if donate { "cong" } else { "ban" };
    let used = p.save["hacThi"]["thuMua"][field][id].as_u64().unwrap_or(0);
    p.save["hacThi"]["thuMua"][field][id] = json!(used + qty);
    let points = total / 20;
    p.save["hacThi"]["duaTop"] = json!(p.save["hacThi"]["duaTop"]
        .as_i64()
        .unwrap_or(0)
        .saturating_add(points));
    if !donate {
        jar.consume(&mut p.save, id, qty as u32);
        let fame = p.save["hacThi"]["danh"].as_f64().unwrap_or(0.0).max(0.0);
        p.save["hacThi"]["danh"] = json!(((fame * 100.0).round() + tickets_cents as f64) / 100.0);
        add_stones(&mut p.save, total / 5);
        add_bag_item(&mut p.save, text(state, "HAC_PHIEU"), tickets);
        p.save["hacThi"]["le"] = json!(cents % 100);
        p.save["hacThi"]["phieuNgay"] =
            json!({"ngay":today,"n":already+tickets_cents as f64/100.0});
    }
    let mut result = snapshot(state, &p.save, now);
    result["sale"] = json!({"n":qty,"total":total,"phieu":if donate {0.0} else {tickets_cents as f64/100.0},"lt":if donate {0} else {total/5},"donated":donate});
    result
}
fn snapshot(state: &AppState, save: &Value, now: i64) -> Value {
    let rank = reputation(state, save);
    let day = (now + 25_200_000).div_euclid(86_400_000);
    let today = if save["hacThi"]["phieuNgay"]["ngay"].as_i64() == Some(day) {
        save["hacThi"]["phieuNgay"]["n"]
            .as_f64()
            .unwrap_or(0.0)
            .max(0.0)
    } else {
        0.0
    };
    json!({"ok":true,"bac":rank,"tenBac":cfg(state)["BAC_DANH"][rank]["ten"],
        "danh":save["hacThi"]["danh"].as_f64().unwrap_or(0.0).max(0.0),
        "mocKe":cfg(state)["BAC_DANH"][rank+1]["tu"],
        "phieu":bag_item_count(save,text(state,"HAC_PHIEU")) as f64 + save["hacThi"]["le"].as_u64().unwrap_or(0).min(99) as f64/100.0,
        "phieuNgay":today,"tranNgay":cfg(state)["TRAN_PHIEU_NGAY"],
        "tayNai":save["hacThi"]["tayNai"],"bang":sale_board(state,save,now),
        "duaTop":save["hacThi"]["duaTop"].as_i64().unwrap_or(0),"kham":raid::snapshot(state,now),"cho":escort::pending(save)})
}

pub(super) fn map_entry_error(
    state: &AppState,
    save: &Value,
    map: &str,
    now: i64,
) -> Option<String> {
    if map == text(state, "MAP_CHO") && raid::closed(state, now) {
        return Some("Chấp Pháp đang khám chợ; hãy chờ Hắc Thị mở lại.".into());
    }
    if save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now {
        return Some("Đang bị giam.".into());
    }
    if map == text(state, "MAP_HPL")
        && !crate::systems::inventory::realm_at_least(
            save["realm"].as_str().unwrap_or("pham_nhan"),
            "truc_co_1",
        )
    {
        return Some("Cần Trúc Cơ mới vào được.".into());
    }
    if map == text(state, "MAP_CHO") && bag_item_count(save, text(state, "QUY_DIEN")) == 0 {
        return Some("Cần Quỷ Diện mới vào được.".into());
    }
    None
}
pub(super) fn movement_allowed(
    state: &AppState,
    save: &Value,
    map: &str,
    x: f64,
    y: f64,
    now: i64,
) -> bool {
    if save["hacThi"]["giamDen"].as_i64().unwrap_or(0) <= now {
        return true;
    }
    let tile = state.game_data["CONFIG"]["TILE"].as_f64().unwrap_or(32.0);
    let prison = &cfg(state)["LAO"];
    map == text(state, "MAP_LAO")
        && x > prison["x0"].as_f64().unwrap_or(49.0) * tile
        && x < prison["x1"].as_f64().unwrap_or(54.0) * tile
        && y > prison["y0"].as_f64().unwrap_or(10.0) * tile
        && y < prison["y1"].as_f64().unwrap_or(12.0) * tile
}

pub(super) fn release_prison(state: &AppState, p: &mut OnlinePlayer, now: i64) -> bool {
    if p.save["hacThi"]["phatTu"].as_u64().unwrap_or(0) == 0
        || p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
    {
        return false;
    }
    p.save["hacThi"]["phatTu"] = json!(0);
    set_flag(state, &mut p.save, "MAN_HAN", json!(true));
    if p.map_id == text(state, "MAP_LAO") {
        p.x = cfg(state)["TRUOC_LAO"]["tx"].as_f64().unwrap_or(51.0) * 32.0 + 16.0;
        p.y = cfg(state)["TRUOC_LAO"]["ty"].as_f64().unwrap_or(13.0) * 32.0 + 16.0;
        crate::systems::combat::send_to_player(
            p,
            &json!({"op":"you","fix":true,"x":p.x,"y":p.y,"ep":p.map_epoch}),
        );
    }
    push_player_state(p, "hacthi.manHan", None);
    true
}

fn package(
    state: &AppState,
    p: &mut OnlinePlayer,
    payload: &Value,
    unpack: bool,
    now: i64,
) -> Value {
    let Some(id) = payload["itemId"].as_str() else {
        return fail("Vật phẩm không hợp lệ.");
    };
    let Some(qty) = payload["qty"].as_u64().filter(|n| (1..=9999).contains(n)) else {
        return fail("Số lượng không hợp lệ.");
    };
    let qty = qty as u32;
    if [
        text(state, "MAP_HPL"),
        text(state, "MAP_CHO"),
        text(state, "MAP_TAM"),
    ]
    .contains(&p.map_id.as_str())
    {
        return fail(if unpack {
            "Không gỡ hàng trong đèo hay trong chợ."
        } else {
            "Chỉ đóng hàng ở ngoài đèo."
        });
    }
    if unpack {
        if count(&p.save, id) < qty {
            return fail("Trong tay nải không có đủ món này.");
        }
        if !can_add(state, &p.save, id, qty) {
            return fail("Túi không chứa thêm được.");
        }
        let locked = bound_count(&p.save, id).min(qty);
        take_bundle(&mut p.save, id, qty);
        if qty > locked {
            add_bag_item(&mut p.save, id, qty - locked);
        }
        if locked > 0 {
            add_bound(&mut p.save, id, locked);
        }
    } else {
        let hour = (now + 25_200_000).rem_euclid(86_400_000) / 3_600_000;
        let first_trip = id == text(state, "CHUYEN_DAU_HANG")
            && stage_is(state, &p.save, "CHUYEN_DAU")
            && !flag_set(state, &p.save, "GIAO_CHUYEN");
        if !first_trip
            && !(cfg(state)["GIAO_TU"].as_i64().unwrap_or(11)
                ..cfg(state)["GIAO_DEN"].as_i64().unwrap_or(24))
                .contains(&hour)
        {
            return fail("Chỉ đóng hàng từ 11 giờ đến 24 giờ Việt Nam.");
        }
        let Some(item) = state.game_data["ITEMS"].get(id) else {
            return fail("Vật phẩm không có thật.");
        };
        let kind = item["type"].as_str().unwrap_or("");
        if kind == "tien_te"
            || kind.contains("nhiem_vu")
            || kind == "bi_tich"
            || item["slot"].as_str().is_some_and(|s| !s.is_empty())
            || state.world_data["Market"]["KHOA_TIEN_TRINH"][id] == true
        {
            return fail("Vật phẩm này không đóng vào tay nải được.");
        }
        let entries = p.save["hacThi"]["tayNai"].as_object().unwrap();
        let types = entries
            .values()
            .filter(|v| v.as_u64().unwrap_or(0) > 0)
            .count();
        let total: u64 = entries.values().map(|v| v.as_u64().unwrap_or(0)).sum();
        if (count(&p.save, id) == 0
            && types >= cfg(state)["TAY_NAI_O"].as_u64().unwrap_or(6) as usize)
            || total.saturating_add(qty as u64) > cfg(state)["TAY_NAI_MON"].as_u64().unwrap_or(40)
        {
            return fail("Tay nải không chứa thêm được.");
        }
        let bound_before = p.save["bound"][id]
            .as_u64()
            .unwrap_or(0)
            .min(bag_item_count(&p.save, id) as u64);
        let bundle_bound = bound_count(&p.save, id);
        if !remove_bag_item(&mut p.save, id, qty) {
            return fail("Không có đủ món này trong túi.");
        }
        let left_bound = p.save["bound"][id].as_u64().unwrap_or(0);
        let old = count(&p.save, id);
        p.save["hacThi"]["tayNai"][id] = json!(old + qty);
        if bound_before > left_bound {
            p.save["hacThi"]["tayNaiKhoa"][id] =
                json!(bundle_bound as u64 + bound_before - left_bound);
        }
    }
    let mut result = snapshot(state, &p.save, now);
    result["n"] = json!(qty);
    result
}

fn exchange(state: &AppState, p: &mut OnlinePlayer, payload: &Value, now: i64) -> Value {
    if !near_npc(state, p, text(state, "NPC_QUY_NHA")) {
        return fail("Lại gần Quỷ Nha Lão Nhân.");
    }
    let key = payload["ma"].as_str().unwrap_or("");
    let Some(row) = cfg(state)["DOI"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|v| v["ma"] == key)
    else {
        return fail("Quầy không có món ấy.");
    };
    if reputation(state, &p.save) < row["bac"].as_u64().unwrap_or(0) as usize {
        return fail("Chưa đủ Hắc Danh.");
    }
    let Some(id) = row["id"].as_str() else {
        return fail("Quầy không có món ấy.");
    };
    let n = row["n"].as_u64().unwrap_or(1).min(9999) as u32;
    let cost = row["gia"]
        .as_u64()
        .unwrap_or(u32::MAX as u64)
        .min(u32::MAX as u64) as u32;
    if !can_add(state, &p.save, id, n) {
        return fail("Túi không chứa thêm được.");
    }
    if !remove_bag_item(&mut p.save, text(state, "HAC_PHIEU"), cost) {
        return fail("Không đủ Hắc Phiếu.");
    }
    add_bag_item(&mut p.save, id, n);
    if id == text(state, "HUYET_NGOC_CHI") {
        set_flag(state, &mut p.save, "DOI_CHI", json!(true));
    }
    let mut result = snapshot(state, &p.save, now);
    result["item"] = json!(id);
    result["n"] = json!(n);
    result["gia"] = json!(cost);
    result
}

fn narrative(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let mut warp = None;
    match cmd {
        "hacthi.noi" => match payload["buoc"].as_str().unwrap_or("") {
            "hoi_trung_ky" => {
                if !near_npc(state, p, "dai_phu")
                    || !stage_is(state, &p.save, "NUT_THAT")
                    || !crate::systems::inventory::realm_at_least(
                        p.save["realm"].as_str().unwrap_or("pham_nhan"),
                        "truc_co_1",
                    )
                {
                    return fail("Chưa đến lúc hỏi việc phá quan Trung Kỳ.");
                }
                if flag_set(state, &p.save, "HOI_TRUNG_KY") {
                    return fail("Đã ghi nhớ lời Đại Phu.");
                }
                set_flag(state, &mut p.save, "HOI_TRUNG_KY", json!(true));
            }
            "gap_an_may" => {
                if !near_npc(state, p, text(state, "NPC_AN_MAY"))
                    || !stage_is(state, &p.save, "AM_HIEU")
                    || flag_set(state, &p.save, "AM_HIEU")
                    || flag_set(state, &p.save, "GAP_AN_MAY")
                {
                    return fail("Chưa thể nhận việc này.");
                }
                set_flag(state, &mut p.save, "GAP_AN_MAY", json!(true));
            }
            "nhan_so_sach" => {
                if !near_npc(state, p, text(state, "NPC_QUY_NHA"))
                    || !crate::systems::inventory::realm_at_least(
                        p.save["realm"].as_str().unwrap_or("pham_nhan"),
                        "truc_co_2",
                    )
                    || flag_set(state, &p.save, "NHAN_SO")
                {
                    return fail("Chưa thể nhận sổ sách.");
                }
                let book = text(state, "SO_SACH");
                if !can_add(state, &p.save, book, 1) {
                    return fail("Túi đã đầy.");
                }
                add_bag_item(&mut p.save, book, 1);
                set_flag(state, &mut p.save, "NHAN_SO", json!(true));
            }
            _ => return fail("Không có cuộc đối thoại này."),
        },
        "hacthi.amHieu" => {
            if !near_npc(state, p, text(state, "NPC_AN_MAY"))
                || !stage_is(state, &p.save, "AM_HIEU")
                || !flag_set(state, &p.save, "GAP_AN_MAY")
                || flag_set(state, &p.save, "AM_HIEU")
            {
                return fail("Chưa thể đọc ám hiệu.");
            }
            let papers: Vec<&str> = cfg(state)["MANH_GIAY"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            if papers.len() != 3 || papers.iter().any(|id| bag_item_count(&p.save, id) == 0) {
                return fail("Cần đủ ba mảnh giấy ám hiệu.");
            }
            let mask = text(state, "QUY_DIEN");
            let mut next = p.save.clone();
            for id in papers {
                remove_bag_item(&mut next, id, 1);
            }
            if !can_add(state, &next, mask, 1) {
                return fail("Túi đã đầy.");
            }
            add_bag_item(&mut next, mask, 1);
            set_flag(state, &mut next, "AM_HIEU", json!(true));
            p.save = next;
        }
        "hacthi.giaoChuyen" => {
            if !near_npc(state, p, text(state, "NPC_QUY_NHA"))
                || !stage_is(state, &p.save, "CHUYEN_DAU")
                || flag_set(state, &p.save, "GIAO_CHUYEN")
            {
                return fail("Chưa thể giao chuyến đầu.");
            }
            let item = text(state, "CHUYEN_DAU_HANG");
            let n = cfg(state)["CHUYEN_DAU_SO"].as_u64().unwrap_or(5) as u32;
            if count(&p.save, item) < n
                || p.save["flags"][flag(state, "PHUC_KICH")]
                    .as_u64()
                    .unwrap_or(0)
                    < cfg(state)["PHUC_KICH_CAN"].as_u64().unwrap_or(3)
            {
                return fail("Cần đủ hàng và hạ ba kẻ phục kích.");
            }
            if !can_add(state, &p.save, text(state, "HAC_PHIEU"), 12) {
                return fail("Túi không chứa thêm Hắc Phiếu.");
            }
            take_bundle(&mut p.save, item, n);
            add_bag_item(&mut p.save, text(state, "HAC_PHIEU"), 12);
            let threshold = cfg(state)["BAC_DANH"][1]["tu"].as_f64().unwrap_or(100.0);
            p.save["hacThi"]["danh"] = json!(p.save["hacThi"]["danh"]
                .as_f64()
                .unwrap_or(0.0)
                .max(threshold));
            set_flag(state, &mut p.save, "GAP_QUY_NHA", json!(true));
            set_flag(state, &mut p.save, "GIAO_CHUYEN", json!(true));
        }
        "hacthi.giaoSo" => {
            if !flag_set(state, &p.save, "NHAN_SO")
                || flag_set(state, &p.save, "NHANH")
                || bag_item_count(&p.save, text(state, "SO_SACH")) == 0
            {
                return fail("Không còn sổ sách để giao.");
            }
            let branch = payload["nhanh"].as_str().unwrap_or("");
            if branch == "A" {
                if !near_npc(state, p, text(state, "NPC_AN_MAY"))
                    || p.save["flags"][flag(state, "TUAN_VE")]
                        .as_u64()
                        .unwrap_or(0)
                        < cfg(state)["TUAN_VE_CAN"].as_u64().unwrap_or(3)
                {
                    return fail("Cần hạ đủ Tuần Vệ và gặp Lão Ăn Mày Gù.");
                }
                set_flag(state, &mut p.save, "DANH_HIEU_A", json!(true));
            } else if branch == "B" {
                if !near_npc(state, p, text(state, "NPC_CHAP_PHAP")) {
                    return fail("Lại gần Chấp Pháp Sứ.");
                }
                set_flag(state, &mut p.save, "DANH_HIEU_B", json!(true));
                add_stones(
                    &mut p.save,
                    cfg(state)["TO_GIAC_LINH_THACH"].as_i64().unwrap_or(1500),
                );
                p.save["hacThi"]["giamDen"] =
                    json!(now + cfg(state)["GIAM_PHUT"].as_i64().unwrap_or(10) * 60_000);
                p.save["hacThi"]["phatTu"] = json!(1);
                warp = Some(
                    json!({"map":text(state,"MAP_LAO"),"tx":cfg(state)["O_LAO"]["tx"],"ty":cfg(state)["O_LAO"]["ty"]}),
                );
            } else {
                return fail("Cách giao sổ không hợp lệ.");
            }
            remove_bag_item(&mut p.save, text(state, "SO_SACH"), 1);
            set_flag(state, &mut p.save, "NHANH", json!(branch));
        }
        _ => return fail("Không có việc này."),
    }
    let mut result = snapshot(state, &p.save, now);
    if let Some(warp) = warp {
        result["_serverWarp"] = warp;
    }
    result
}

pub(super) fn record_enemy_kill(state: &AppState, save: &mut Value, kind: &str) {
    let pair = if stage_is(state, save, "CHUYEN_DAU") && kind == text(state, "PHUC_KICH_LOAI") {
        Some(("PHUC_KICH", "PHUC_KICH_CAN"))
    } else if kind == text(state, "TUAN_VE_LOAI")
        && flag_set(state, save, "NHAN_SO")
        && !flag_set(state, save, "NHANH")
        && bag_item_count(save, text(state, "SO_SACH")) > 0
    {
        Some(("TUAN_VE", "TUAN_VE_CAN"))
    } else {
        None
    };
    if let Some((key, cap)) = pair {
        let n = save["flags"][flag(state, key)].as_u64().unwrap_or(0);
        set_flag(
            state,
            save,
            key,
            json!(n
                .saturating_add(1)
                .min(cfg(state)[cap].as_u64().unwrap_or(3))),
        );
    }
}

fn handle_uncommitted(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if !cmd.starts_with("hacthi.") {
        return None;
    }
    normalize(&mut p.save);
    if cmd == "hacthi.tayNai" {
        return Some(snapshot(state, &p.save, now));
    }
    if p.downed {
        return Some(fail("Đang trọng thương."));
    }
    if p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now {
        return Some(fail("Đang bị giam."));
    }
    if cmd == "hacthi.xem" {
        if !near_npc(state, p, text(state, "NPC_QUY_NHA")) {
            return Some(fail("Lại gần Quỷ Nha Lão Nhân."));
        }
        return Some(snapshot(state, &p.save, now));
    }
    let request = payload["requestId"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 96);
    let fingerprint = json!({"cmd":cmd,"ma":payload["ma"],"nhanh":payload["nhanh"],"itemId":payload["itemId"],"qty":payload["qty"]});
    if matches!(
        cmd,
        "hacthi.doi" | "hacthi.giaoSo" | "hacthi.ban" | "hacthi.cong" | "hacthi.nhan"
    ) {
        if let Some(request) = request {
            if let Some(old) = p.save["svHacThiReceipts"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|v| v["id"] == request)
            {
                return Some(if old["fingerprint"] == fingerprint {
                    old["reply"].clone()
                } else {
                    fail("Mã giao dịch đã dùng cho yêu cầu khác.")
                });
            }
        }
    }
    if matches!(cmd, "hacthi.ban" | "hacthi.cong") && !raid::snapshot(state, now).is_null() {
        return Some(fail(
            "Chấp Pháp sắp khám chợ hoặc đang khám chợ; Quỷ Nha tạm ngừng thu mua.",
        ));
    }
    let result = match cmd {
        "hacthi.dongGoi" => package(state, p, payload, false, now),
        "hacthi.goRa" => package(state, p, payload, true, now),
        "hacthi.doi" => exchange(state, p, payload, now),
        "hacthi.nhan" => escort::claim(state, p, now),
        "hacthi.noi" | "hacthi.amHieu" | "hacthi.giaoChuyen" | "hacthi.giaoSo" => {
            narrative(state, p, cmd, payload, now)
        }
        // Hắc Thị shares the durable public-auction engine. Its entry point
        // describes the route; bids and claims stay on canonical daugia.*
        // commands, with the same Linh Thạch escrow and settlement rules.
        "hacthi.dauGia" => json!({
            "ok":true,
            "dauGia":{
                "mo":true,
                "route":"daugia",
                "mode":"open",
                "currency":"stones",
                "currencyName":"Linh Thạch"
            },
            "bayGio":now
        }),
        "hacthi.ban" | "hacthi.cong" => sell_bundle(state, p, payload, cmd == "hacthi.cong", now),
        _ => return None,
    };
    if result["ok"] == true && cmd != "hacthi.dauGia" {
        if let Some(request) = request.filter(|_| {
            matches!(
                cmd,
                "hacthi.doi" | "hacthi.giaoSo" | "hacthi.ban" | "hacthi.cong" | "hacthi.nhan"
            )
        }) {
            let mut receipts = p.save["svHacThiReceipts"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            // A retry must never replay the private transport instruction.
            let mut reply = result.clone();
            reply.as_object_mut().unwrap().remove("_serverWarp");
            receipts.push(json!({"id":request,"fingerprint":fingerprint,"reply":reply}));
            if receipts.len() > 64 {
                receipts.drain(..receipts.len() - 64);
            }
            p.save["svHacThiReceipts"] = json!(receipts);
        }
    }
    Some(result)
}

pub(super) fn handle(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if !cmd.starts_with("hacthi.") {
        return None;
    }
    if matches!(cmd, "hacthi.xem" | "hacthi.tayNai" | "hacthi.dauGia") {
        return handle_uncommitted(state, p, cmd, payload, now);
    }
    let mut result = super::commit_gameplay(state, p, cmd, payload, |p| {
        // The durable sentence is also a pending prison admission. A failed
        // location write may be retried with a new socket RID/request ID,
        // without handing in the book or awarding its money again.
        let mut result = if cmd == "hacthi.giaoSo"
            && payload["nhanh"] == "B"
            && p.save["flags"][flag(state, "NHANH")] == "B"
            && p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
        {
            snapshot(state, &p.save, now)
        } else {
            handle_uncommitted(state, p, cmd, payload, now)
                .unwrap_or_else(|| fail("Thao tác chợ không hợp lệ."))
        };
        // Receipts describe the committed reward, not a stale instruction to
        // teleport again. Derive any outstanding admission after the commit.
        if let Some(object) = result.as_object_mut() {
            object.remove("_serverWarp");
        }
        result
    });
    // Old durable receipts may predate the private-instruction policy.
    if let Some(object) = result.as_object_mut() {
        object.remove("_serverWarp");
    }
    if result["ok"] == true
        && cmd == "hacthi.giaoSo"
        && p.save["flags"][flag(state, "NHANH")] == "B"
        && p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
        && !movement_allowed(state, &p.save, &p.map_id, p.x, p.y, now)
    {
        // The same durable jail state is enforced by reconnect initialization.
        result["_serverWarp"] = json!({"map":text(state,"MAP_LAO"),
            "tx":cfg(state)["O_LAO"]["tx"],"ty":cfg(state)["O_LAO"]["ty"]});
    }
    if result["ok"] == true || result["applied"] == true {
        sync_packets(state, p, now);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    fn handle(
        state: &AppState,
        p: &mut OnlinePlayer,
        cmd: &str,
        payload: &Value,
        now: i64,
    ) -> Option<Value> {
        if !state.accounts.contains_key(&p.user_id) {
            super::super::transactions::enroll(state, p);
        }
        super::handle(state, p, cmd, payload, now)
    }
    fn at_npc(state: &AppState, p: &mut OnlinePlayer, id: &str) {
        for map in state.world_data["MapData"].as_object().unwrap().values() {
            if let Some(npc) = map["props"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|v| v["id"] == id)
            {
                p.map_id = map["id"].as_str().unwrap().into();
                p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
                p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
                return;
            }
        }
        panic!("missing NPC {id}");
    }
    #[test]
    fn auction_entry_routes_to_public_escrow_and_never_accepts_legacy_ballots() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        normalize(&mut p.save);
        add_bag_item(&mut p.save, "hac_phieu", 10);
        let before = p.save.clone();
        let preview = handle(&s, &mut p, "hacthi.dauGia", &json!({}), 1000).unwrap();
        assert_eq!(preview["ok"], true);
        assert_eq!(preview["dauGia"]["mo"], true);
        assert_eq!(preview["dauGia"]["route"], "daugia");
        assert_eq!(preview["dauGia"]["currency"], "stones");
        assert_eq!(preview["dauGia"]["mode"], "open");
        assert_eq!(p.save, before);
        for command in ["hacthi.boPhieu", "hacthi.traGia"] {
            let rejected = handle(
                &s,
                &mut p,
                command,
                &json!({"gia":1,"requestId":"legacy"}),
                1000,
            )
            .unwrap();
            assert_eq!(rejected["ok"], false, "{rejected}");
            assert_eq!(p.save, before);
        }
        p.downed = true;
        assert_eq!(
            handle(&s, &mut p, "hacthi.dauGia", &json!({}), 1000).unwrap()["ok"],
            false
        );
        p.downed = false;
        p.save["hacThi"]["giamDen"] = json!(2000);
        assert_eq!(
            handle(&s, &mut p, "hacthi.dauGia", &json!({}), 1000).unwrap()["ok"],
            false
        );
    }
    #[test]
    fn bundle_round_trip_preserves_bound_goods_and_is_atomic_at_limits() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        normalize(&mut p.save);
        add_bag_item(&mut p.save, "yeu_dan_cap_1", 8);
        p.save["bound"]["yeu_dan_cap_1"] = json!(3);
        let noon = 18_000_000;
        assert_eq!(
            handle(
                &s,
                &mut p,
                "hacthi.dongGoi",
                &json!({"itemId":"yeu_dan_cap_1","qty":5}),
                noon
            )
            .unwrap()["ok"],
            true
        );
        assert_eq!(count(&p.save, "yeu_dan_cap_1"), 5);
        assert_eq!(bound_count(&p.save, "yeu_dan_cap_1"), 3);
        assert_eq!(
            handle(
                &s,
                &mut p,
                "hacthi.goRa",
                &json!({"itemId":"yeu_dan_cap_1","qty":2}),
                noon
            )
            .unwrap()["ok"],
            true
        );
        assert_eq!(p.save["bound"]["yeu_dan_cap_1"], 2);
        assert_eq!(bound_count(&p.save, "yeu_dan_cap_1"), 1);
        let before = p.save.clone();
        assert_eq!(
            handle(
                &s,
                &mut p,
                "hacthi.dongGoi",
                &json!({"itemId":"yeu_dan_cap_1","qty":9999}),
                noon
            )
            .unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
        p.map_id = "hac_thi".into();
        assert_eq!(
            handle(
                &s,
                &mut p,
                "hacthi.goRa",
                &json!({"itemId":"yeu_dan_cap_1","qty":1}),
                noon
            )
            .unwrap()["ok"],
            false
        );
    }
    #[test]
    fn first_trip_can_pack_outside_hours_and_kill_counters_are_gated_and_capped() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        normalize(&mut p.save);
        add_bag_item(&mut p.save, "yeu_dan_cap_1", 5);
        assert_eq!(
            handle(
                &s,
                &mut p,
                "hacthi.dongGoi",
                &json!({"itemId":"yeu_dan_cap_1","qty":5}),
                0
            )
            .unwrap()["ok"],
            false
        );
        p.save["stage"] = json!(33);
        assert_eq!(
            handle(
                &s,
                &mut p,
                "hacthi.dongGoi",
                &json!({"itemId":"yeu_dan_cap_1","qty":5}),
                0
            )
            .unwrap()["ok"],
            true
        );
        for _ in 0..5 {
            record_enemy_kill(&s, &mut p.save, "phuc_kich_ta_tu");
        }
        assert_eq!(p.save["flags"]["hac_phuc_kich"], 3);
        at_npc(&s, &mut p, "quy_nha_lao_nhan");
        assert_eq!(
            handle(&s, &mut p, "hacthi.giaoChuyen", &json!({}), 0).unwrap()["ok"],
            true
        );
        assert_eq!(bag_item_count(&p.save, "hac_phieu"), 12);
        assert_eq!(reputation(&s, &p.save), 1);
        assert_eq!(
            handle(&s, &mut p, "hacthi.giaoChuyen", &json!({}), 0).unwrap()["ok"],
            false
        );
        assert_eq!(bag_item_count(&p.save, "hac_phieu"), 12);
    }
    #[test]
    fn exchange_ignores_injected_price_and_retries_do_not_repeat_items() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        p.save["hacThi"]["danh"] = json!(100);
        add_bag_item(&mut p.save, "hac_phieu", 400);
        at_npc(&s, &mut p, "quy_nha_lao_nhan");
        let request = json!({"ma":"huyet_ngoc_chi","requestId":"same","price":0,"qty":9999});
        let first = handle(&s, &mut p, "hacthi.doi", &request, 0).unwrap();
        assert_eq!(first["ok"], true);
        assert_eq!(bag_item_count(&p.save, "hac_phieu"), 200);
        assert_eq!(bag_item_count(&p.save, "huyet_ngoc_chi"), 1);
        assert_eq!(
            handle(&s, &mut p, "hacthi.doi", &request, 1).unwrap(),
            first
        );
        assert_eq!(bag_item_count(&p.save, "huyet_ngoc_chi"), 1);
        assert_eq!(
            handle(
                &s,
                &mut p,
                "hacthi.doi",
                &json!({"ma":"bao_menh_phu","requestId":"same"}),
                2
            )
            .unwrap()["ok"],
            false
        );
        assert_eq!(bag_item_count(&p.save, "hac_phieu"), 200);
    }
    #[test]
    fn passwords_require_actual_papers_and_prison_branch_locks_movement() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        p.save["stage"] = json!(32);
        at_npc(&s, &mut p, "lao_an_may_gu");
        assert_eq!(
            handle(&s, &mut p, "hacthi.noi", &json!({"buoc":"gap_an_may"}), 0).unwrap()["ok"],
            true
        );
        assert_eq!(
            handle(&s, &mut p, "hacthi.amHieu", &json!({}), 0).unwrap()["ok"],
            false
        );
        for id in [
            "manh_giay_am_hieu_1",
            "manh_giay_am_hieu_2",
            "manh_giay_am_hieu_3",
        ] {
            add_bag_item(&mut p.save, id, 1);
        }
        assert_eq!(
            handle(&s, &mut p, "hacthi.amHieu", &json!({}), 0).unwrap()["ok"],
            true
        );
        assert_eq!(bag_item_count(&p.save, "quy_dien"), 1);
        set_flag(&s, &mut p.save, "NHAN_SO", json!(true));
        add_bag_item(&mut p.save, "so_sach_quy_nha", 1);
        at_npc(&s, &mut p, "chap_phap_su");
        let stones = p.save["stones"].as_i64().unwrap_or(0);
        let result = handle(&s, &mut p, "hacthi.giaoSo", &json!({"nhanh":"B"}), 1000).unwrap();
        assert_eq!(result["ok"], true);
        assert_eq!(result["_serverWarp"]["map"], "bat_quai_thach_phan");
        assert_eq!(p.save["stones"], stones + 1500);
        assert_eq!(bag_item_count(&p.save, "so_sach_quy_nha"), 0);
        assert!(movement_allowed(
            &s,
            &p.save,
            "bat_quai_thach_phan",
            51.5 * 32.0,
            11.5 * 32.0,
            2000
        ));
        assert!(!movement_allowed(
            &s,
            &p.save,
            "bat_quai_thach_phan",
            47.5 * 32.0,
            11.5 * 32.0,
            2000
        ));
        assert!(map_entry_error(&s, &p.save, "tan_vien", 2000).is_some());
        assert!(movement_allowed(&s, &p.save, "tan_vien", 1.0, 1.0, 601_000));
        p.map_id = "bat_quai_thach_phan".into();
        p.x = 51.5 * 32.0;
        p.y = 11.5 * 32.0;
        assert!(!release_prison(&s, &mut p, 600_999));
        assert!(release_prison(&s, &mut p, 601_000));
        assert_eq!(p.save["hacThi"]["phatTu"], 0);
        assert_eq!(p.save["flags"]["man_han_giam"], true);
        assert_eq!(p.y, 13.5 * 32.0);
        assert!(!release_prison(&s, &mut p, 601_001));
    }
}
