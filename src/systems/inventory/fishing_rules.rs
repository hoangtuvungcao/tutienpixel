//! Server-owned fishing rewards and the normal Hồ Tây cast/reel protocol.
//! Public species/packet names are preserved; unpublished odds are local policy.
use super::{near_water, nearby_prop, realm_at_least, seed_rules};
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, bag_item_count, push_player_state, remove_bag_item, send_to_player, CombatDraft,
};
use serde_json::{json, Value};

#[path = "fishing_con.rs"]
mod con;
#[path = "fishing_weekly.rs"]
pub(super) mod weekly;

const CAST_MS: i64 = 3_000;
const BITE_WINDOW_MS: i64 = 10_000;
const REEL_MS: i64 = 3_000;
const REEL_TIMEOUT_MS: i64 = 30_000;
const LAKE: &str = "van_can";
const PHAM: [&str; 4] = ["thanh_lan_ngu", "bach_dieu", "hoang_thich", "hac_ly"];
const LINH: [&str; 4] = [
    "ngan_tuyen",
    "hong_vi_ly",
    "ngoc_boi_quy",
    "thanh_phong_ngu",
];
const YEU: [&str; 3] = ["thiet_tu_niem", "huyet_nha_ngu", "hac_giap_yeu_ngu"];
const GIAO: [&str; 2] = ["xich_giao_ngu", "bich_lan_giao"];
const LA: [&str; 5] = ["ung_rach", "kiem_gay", "tui_thung", "binh_ruou", "thu_tinh"];
const DAY_MS: i64 = 86_400_000;
const WEEK_MS: i64 = 7 * DAY_MS;
const DAILY_CAP: u64 = 100;

fn vn_day(now: i64) -> i64 {
    (now + 25_200_000).div_euclid(DAY_MS)
}
fn week(now: i64) -> i64 {
    (now + 25_200_000 - (3 * DAY_MS + 23 * 3_600_000)).div_euclid(WEEK_MS)
}

fn groups() -> [(&'static str, &'static [&'static str], u32); 5] {
    [
        ("pham", &PHAM, 10),
        ("linh", &LINH, 20),
        ("yeu", &YEU, 40),
        ("giao", &GIAO, 80),
        ("la", &LA, 10),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Catch {
    species: &'static str,
    grade: &'static str,
    item: &'static str,
    weight: u32,
}

fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}

// This same roll owns both the actual inventory reward and its weight record.
// No field of a command payload is consulted for either outcome.
fn roll_catch(mut random: impl FnMut() -> f64) -> Option<Catch> {
    if random() >= 0.8 {
        return None;
    }
    let spirit = random() < 0.05;
    let index = (random() * 4.0) as usize;
    let (species, grade, item, minimum, span) = if spirit {
        (LINH[index.min(3)], "linh", "linh_ngu", 10_000, 10_000)
    } else {
        (PHAM[index.min(3)], "pham", "ca_song", 1, 9_999)
    };
    Some(Catch {
        species,
        grade,
        item,
        weight: minimum + (random() * f64::from(span)) as u32,
    })
}

fn roll_lake_catch(mut random: impl FnMut() -> f64) -> Option<Catch> {
    if random() >= 0.8 {
        return None;
    }
    let grade = random();
    let (species, grade, minimum, span): (&[&str], _, u32, u32) = if grade < 0.70 {
        (&PHAM, "pham", 1, 9_999)
    } else if grade < 0.90 {
        (&LINH, "linh", 10_000, 10_000)
    } else if grade < 0.95 {
        (&YEU, "yeu", 20_000, 130_000)
    } else if grade < 0.96 {
        (&GIAO, "giao", 150_001, 49_999)
    } else {
        (&LA, "la", 1, 99)
    };
    let id = species[((random() * species.len() as f64) as usize).min(species.len() - 1)];
    let item = match grade {
        "pham" => "ca_song",
        "la" if id == "binh_ruou" => "vc_binh_ruou",
        "la" => "ngu_lan",
        _ => "linh_ngu",
    };
    Some(Catch {
        species: id,
        grade,
        item,
        weight: minimum + (random() * f64::from(span)) as u32,
    })
}

fn award(state: &AppState, p: &mut OnlinePlayer, fish: Catch) -> Value {
    if !seed_rules::can_add(state, &p.save, &[(fish.item, 1)]) {
        return fail("Hành trang đã đầy hoặc cá đã đạt giới hạn cộng dồn.");
    }
    add_bag_item(&mut p.save, fish.item, 1);
    if !p.save["flags"].is_object() {
        p.save["flags"] = json!({});
    }
    if fish.item == "linh_ngu" {
        let old = p.save["flags"]["linh_ngu_cau_duoc"].as_u64().unwrap_or(0);
        p.save["flags"]["linh_ngu_cau_duoc"] = json!(old.saturating_add(1));
    }
    if !p.save["flags"]["nguPho"].is_object() {
        p.save["flags"]["nguPho"] = json!({});
    }
    let old = p.save["flags"]["nguPho"][fish.species].as_f64();
    let improved = old.is_none_or(|old| f64::from(fish.weight) > old);
    if improved {
        p.save["flags"]["nguPho"][fish.species] = json!(fish.weight);
    }
    json!({"ok":true,"itemId":fish.item,"ca":fish.species,"can":fish.weight,"bac":fish.grade,
        "pho":{"moi":old.is_none(),"kyLuc":improved,"qua":[]}})
}

fn award_lake(state: &AppState, p: &mut OnlinePlayer, fish: Catch, now: i64) -> Value {
    let mut extras = Vec::new();
    let scales = match fish.grade {
        "linh" => 2,
        "yeu" => 4,
        "giao" => 8,
        _ => 1,
    };
    if fish.item != "ngu_lan" {
        extras.push(("ngu_lan", scales));
    } else if scales > 1 {
        extras.push(("ngu_lan", scales - 1));
    }
    let mut completed = Vec::new();
    for (grade, species, prize) in groups() {
        if p.save["flags"]["svVcPhoRewards"][grade] != true
            && species
                .iter()
                .all(|id| *id == fish.species || p.save["flags"]["nguPho"][*id].is_number())
        {
            extras.push(("ngu_lan", prize));
            completed.push(grade);
        }
    }
    let full_collection = groups().iter().all(|(_, ids, _)| {
        ids.iter()
            .all(|id| *id == fish.species || p.save["flags"]["nguPho"][*id].is_number())
    });
    let title = full_collection && p.save["flags"]["svVcPhoRewards"]["all"] != true;
    let heavy_title = fish.weight > 150_000 && p.save["flags"]["svVcPhoRewards"]["heavy"] != true;
    if title {
        extras.push(("danh_hieu_ngu_tien", 1));
    }
    if heavy_title {
        extras.push(("danh_hieu_con_bang_khach", 1));
    }
    let mut rewards = vec![(fish.item, 1)];
    rewards.extend(extras.iter().copied());
    if !seed_rules::can_add(state, &p.save, &rewards) {
        return fail("Hành trang không đủ chỗ nhận cá và phần thưởng.");
    }
    let mut result = award(state, p, fish);
    if result["ok"] != true {
        return result;
    }
    let mut announced = Vec::new();
    for (item, qty) in extras {
        add_bag_item(&mut p.save, item, qty);
    }
    if !p.save["flags"]["svVcPhoRewards"].is_object() {
        p.save["flags"]["svVcPhoRewards"] = json!({});
    }
    for grade in completed {
        p.save["flags"]["svVcPhoRewards"][grade] = json!(true);
        let prize = groups().iter().find(|(id, _, _)| *id == grade).unwrap().2;
        announced.push(format!("+{prize} Ngư Lân"));
    }
    if title {
        p.save["flags"]["svVcPhoRewards"]["all"] = json!(true);
        announced.push("Thẻ Ngư Tiên".into());
    }
    if heavy_title {
        p.save["flags"]["svVcPhoRewards"]["heavy"] = json!(true);
        announced.push("Thẻ Côn Bằng Khách".into());
    }
    result["pho"]["qua"] = json!(announced);
    result["nl"] = json!(scales);
    let day = vn_day(now);
    let wk = week(now);
    let stats = &mut p.save["flags"]["svVcStats"];
    if !stats.is_object() {
        *stats = json!({});
    }
    if !stats["weeks"].is_object() {
        stats["weeks"] = json!({});
    }
    if let Some(old) = stats["week"].as_i64() {
        if stats["tuan"].is_object() && !stats["weeks"][old.to_string()].is_object() {
            stats["weeks"][old.to_string()] = stats["tuan"].clone();
        }
    }
    if stats["day"].as_i64() != Some(day) {
        stats["day"] = json!(day);
        stats["ngay"] = Value::Null;
        stats["ca"] = json!(0);
    }
    if stats["week"].as_i64() != Some(wk) {
        stats["week"] = json!(wk);
        stats["tuan"] = Value::Null;
    }
    for period in ["ngay", "tuan"] {
        if stats[period]["can"].as_u64().unwrap_or(0) < u64::from(fish.weight) {
            stats[period] = json!({"can":fish.weight,"ca":fish.species,"at":now});
            if period == "ngay" {
                result["kyLuc"] = json!(true);
            }
        }
    }
    stats["ca"] = json!(stats["ca"].as_u64().unwrap_or(0).saturating_add(1));
    stats["weeks"][wk.to_string()] = stats["tuan"].clone();
    result
}

#[derive(Clone, Copy)]
struct Offer {
    id: &'static str,
    qty: u32,
    cost: u32,
    once_owned: bool,
    limit: u32,
    key: &'static str,
}
fn offer(code: &str) -> Option<Offer> {
    let (id, qty, cost, once_owned, limit, key) = match code {
        "ngoc_ha_5" => ("vc_moi_ngoc_ha", 5, 4, false, 0, ""),
        "linh_nhi_3" => ("vc_moi_linh_nhi", 3, 6, false, 0, ""),
        "can_ngoc" => ("vc_can_ngoc", 1, 60, true, 0, ""),
        "can_long_cot" => ("vc_can_long_cot", 1, 160, true, 0, ""),
        "com_linh_me" => ("bat_com_linh_me", 1, 8, false, 7, "com_linh_me"),
        "hu_khong_lenh" => ("hu_khong_lenh", 1, 40, false, 3, "hu_khong_lenh"),
        "phu_thanh_tam" => ("phu_thanh_tam", 1, 12, false, 5, "phu_thanh_tam"),
        "phu_kim_giap" => ("phu_kim_giap", 1, 20, false, 5, "nhom:phu_chien"),
        "phu_toc_hanh" => ("phu_toc_hanh", 1, 20, false, 5, "nhom:phu_chien"),
        "phu_han_bang" => ("phu_han_bang", 1, 20, false, 5, "nhom:phu_chien"),
        "phu_loi_dong" => ("phu_loi_dong", 1, 20, false, 5, "nhom:phu_chien"),
        "phu_hoa" => ("phu_hoa", 1, 20, false, 5, "nhom:phu_chien"),
        "phu_tho_don" => ("phu_tho_don", 1, 20, false, 5, "nhom:phu_chien"),
        "phu_kim_o" => ("phu_kim_o", 1, 100, false, 2, "phu_kim_o"),
        "phu_kim_long" => ("phu_kim_long", 1, 100, false, 2, "phu_kim_long"),
        "pha_canh_dan" => ("pha_canh_dan", 1, 50, false, 3, "pha_canh_dan"),
        "manh_yeu_dan_3" => ("manh_yeu_dan_cap_3", 1, 200, false, 2, "manh_yeu_dan_3"),
        "tay_niem_phu" => ("tay_niem_phu", 1, 300, false, 1, "tay_niem_phu"),
        "vk_quat_phong" => ("quat_phong", 1, 200, true, 0, ""),
        "vk_nha_no" => ("thiet_cot_nha_no", 1, 200, true, 0, ""),
        "vk_luc_doc_cham" => ("luc_doc_cham", 1, 200, true, 0, ""),
        "vk_truc_tieu" => ("truc_tieu", 1, 200, true, 0, ""),
        "vk_song_kich" => ("xich_viem_song_kich", 1, 200, true, 0, ""),
        "vk_nhuyen_tien" => ("nhuyen_tien", 1, 200, true, 0, ""),
        _ => return None,
    };
    Some(Offer {
        id,
        qty,
        cost,
        once_owned,
        limit,
        key,
    })
}

fn exchange(state: &AppState, p: &mut OnlinePlayer, args: &Value, now: i64) -> Value {
    let near_elder = nearby_prop(state, p, "van_can_lao_ngu").is_some_and(|prop| {
        let x = (prop["tx"].as_f64().unwrap_or(-999.0) + 0.5) * 32.0;
        let y = (prop["ty"].as_f64().unwrap_or(-999.0) + 1.0) * 32.0;
        (p.x - x).hypot(p.y - y) <= prop["r"].as_f64().unwrap_or(56.0)
    });
    if p.map_id != LAKE || !near_elder || p.downed || p.hp <= 0.0 {
        return fail("Hãy đến gần Lão Ngư Ông để đổi đồ.");
    }
    let code = args["ma"].as_str().unwrap_or("");
    if code == "tra_ruou" {
        if bag_item_count(&p.save, "vc_binh_ruou") == 0 {
            return fail("Không có Bình Rượu Lão Ngư.");
        }
        let mut candidate = p.save.clone();
        remove_bag_item(&mut candidate, "vc_binh_ruou", 1);
        if !seed_rules::can_add(state, &candidate, &[("ngu_lan", 5)]) {
            return fail("Hành trang không đủ chỗ nhận Ngư Lân.");
        }
        p.save = candidate;
        add_bag_item(&mut p.save, "ngu_lan", 5);
        push_player_state(p, "vc.doi", None);
        return json!({"ok":true,"nguLan":bag_item_count(&p.save,"ngu_lan")});
    }
    let Some(offer) = offer(code) else {
        return fail("Món đổi không hợp lệ.");
    };
    let owned = bag_item_count(&p.save, offer.id) > 0
        || p.save["equipment"]
            .as_object()
            .is_some_and(|items| items.values().any(|id| id.as_str() == Some(offer.id)));
    if offer.once_owned && owned {
        return fail("Đã sở hữu món này.");
    }
    let wk = week(now);
    let old = &p.save["flags"]["vcDoi"];
    let used = if old["t"].as_i64() == Some(wk) {
        old["d"][offer.key].as_u64().unwrap_or(0)
    } else {
        0
    };
    if offer.limit > 0 && used >= u64::from(offer.limit) {
        return fail("Đã hết lượt đổi trong tuần.");
    }
    if bag_item_count(&p.save, "ngu_lan") < offer.cost {
        return fail("Không đủ Ngư Lân.");
    }
    // Check capacity after the exact debit, allowing its slot to become free.
    let mut candidate = p.save.clone();
    remove_bag_item(&mut candidate, "ngu_lan", offer.cost);
    if !seed_rules::can_add(state, &candidate, &[(offer.id, offer.qty)]) {
        return fail("Hành trang đã đầy.");
    }
    p.save = candidate;
    add_bag_item(&mut p.save, offer.id, offer.qty);
    if !p.save["flags"].is_object() {
        p.save["flags"] = json!({});
    }
    if p.save["flags"]["vcDoi"]["t"].as_i64() != Some(wk) {
        p.save["flags"]["vcDoi"] = json!({"t":wk,"d":{}});
    }
    if !p.save["flags"]["vcDoi"]["d"].is_object() {
        p.save["flags"]["vcDoi"]["d"] = json!({});
    }
    if offer.limit > 0 {
        p.save["flags"]["vcDoi"]["d"][offer.key] = json!(used + 1);
    }
    push_player_state(p, "vc.doi", None);
    json!({"ok":true,"itemId":offer.id,"qty":offer.qty,"vcDoi":p.save["flags"]["vcDoi"]})
}

fn standings(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let mut response = json!({"ok":true,"ngay":[],"tuan":[],"truoc":weekly::ranks(state,p,week(now)-1).into_iter().take(10).map(|(_,row)|row).collect::<Vec<_>>(),"hang":0,"can":0,
        "chot":(week(now)+1)*WEEK_MS + (3*DAY_MS +23*3_600_000) -25_200_000});
    for (period, marker, expected) in [("ngay", "day", vn_day(now)), ("tuan", "week", week(now))] {
        let mut rows = Vec::new();
        for account in state.accounts.iter() {
            let stats = &account.save["flags"]["svVcStats"];
            if stats[marker].as_i64() != Some(expected)
                || stats[period]["can"].as_u64().unwrap_or(0) == 0
            {
                continue;
            }
            rows.push((account.user_id.clone(), json!({"ten":account.appearance["name"].as_str().unwrap_or(&account.username),
                "can":stats[period]["can"],"ca":stats[period]["ca"],"at":stats[period]["at"],"la":account.user_id==p.user_id})));
        }
        rows.sort_by(|a, b| {
            b.1["can"]
                .as_u64()
                .cmp(&a.1["can"].as_u64())
                .then_with(|| a.1["at"].as_i64().cmp(&b.1["at"].as_i64()))
                .then_with(|| a.0.cmp(&b.0))
        });
        if period == "tuan" {
            if let Some(index) = rows.iter().position(|(id, _)| *id == p.user_id) {
                response["hang"] = json!(index + 1);
                response["can"] = rows[index].1["can"].clone();
            }
        }
        response[period] = json!(rows
            .into_iter()
            .take(10)
            .map(|(_, row)| row)
            .collect::<Vec<_>>());
    }
    response
}

pub(super) fn catch(state: &AppState, p: &mut OnlinePlayer) -> Value {
    catch_at(state, p, AppState::now_ms(), || {
        roll_catch(rand::random::<f64>)
    })
}

fn catch_at(
    state: &AppState,
    p: &mut OnlinePlayer,
    now: i64,
    roll: impl FnOnce() -> Option<Catch>,
) -> Value {
    if !near_water(state, p) {
        return fail("Phải đứng gần mặt nước để câu cá.");
    }
    if p.save["svVanCan"].is_object() || con::active(p) {
        return fail("Hãy thu cần Hồ Tây trước.");
    }
    let last = p.save["svFishingAt"].as_i64().unwrap_or(0);
    if last == 0 {
        p.save["svFishingAt"] = json!(now);
        return json!({"ok":true,"waiting":true,"toast":"Đang chờ cá cắn câu."});
    }
    if now.saturating_sub(last) < CAST_MS {
        return fail("Chưa tới lúc thu cần.");
    }
    let result = match roll() {
        Some(fish) => award(state, p, fish),
        None => json!({"ok":true,"itemId":null,"missed":true,"toast":"Cá đã chạy mất."}),
    };
    if result["ok"] == true {
        p.save["svFishingAt"] = json!(now);
        push_player_state(p, "fishing.catch", None);
    }
    result
}

fn lake_error(state: &AppState, p: &OnlinePlayer) -> Option<&'static str> {
    if p.map_id != LAKE || p.khu != 1 {
        Some("Chỉ câu cá tại khu 1 Hồ Tây.")
    } else if !realm_at_least(
        p.save["realm"].as_str().unwrap_or("pham_nhan"),
        "luyen_khi_7",
    ) {
        Some("Cần đạt Luyện Khí tầng 7 để câu tại Hồ Tây.")
    } else if p.downed || p.hp <= 0.0 || p.fly != 0 || !p.x.is_finite() || !p.y.is_finite() {
        Some("Không thể câu cá lúc này.")
    } else if !near_water(state, p) {
        Some("Phải đứng gần mặt nước để câu cá.")
    } else {
        None
    }
}

fn bait(id: &str) -> Option<Option<&'static str>> {
    Some(match id {
        "giun" => None,
        "ngoc_ha" => Some("vc_moi_ngoc_ha"),
        "linh_nhi" => Some("vc_moi_linh_nhi"),
        "van_khau" => Some("vc_moi_van_khau"),
        "huyet_tinh" => Some("vc_moi_huyet_tinh"),
        "long_huong" => Some("vc_moi_long_huong"),
        _ => return None,
    })
}

fn packet(p: &OnlinePlayer, mut event: Value) {
    event["op"] = json!("vancan");
    send_to_player(p, &event);
}

fn reel_packet(p: &OnlinePlayer) -> Value {
    let elapsed = p.save["svVanCan"]["reelMs"].as_i64().unwrap_or(0);
    json!({"act":"keo","d":100.0 * (1.0 - elapsed as f64 / REEL_MS as f64).max(0.0),
        "c":35,"b":0,"n":0,"q":[0,0,0]})
}

fn same_cast(p: &OnlinePlayer) -> bool {
    let cast = &p.save["svVanCan"];
    cast["map"].as_str() == Some(p.map_id.as_str())
        && cast["khu"].as_u64() == Some(u64::from(p.khu))
        && (p.x - cast["x"].as_f64().unwrap_or(f64::INFINITY))
            .hypot(p.y - cast["y"].as_f64().unwrap_or(f64::INFINITY))
            <= 48.0
}

fn cancel(p: &mut OnlinePlayer, reason: &str) {
    p.save["svVanCan"] = Value::Null;
    packet(p, json!({"act":"huy","why":reason}));
}

// Pick an actual water tile on the server map, rather than accepting a client
// target position. The cast-strength input only selects the desired distance.
fn float_position(state: &AppState, p: &OnlinePlayer, strength: f64) -> Option<(f64, f64)> {
    let map = state.find_map_def(&p.map_id)?;
    let rows = map["ground"].as_array()?;
    let (dx, dy) = match p.dir {
        1 => (-1.0, 0.0),
        2 => (1.0, 0.0),
        3 => (0.0, -1.0),
        _ => (0.0, 1.0),
    };
    let distance = 56.0 + 194.0 * strength;
    let target = (p.x + dx * distance, p.y + dy * distance);
    let mut best: Option<(f64, f64, f64)> = None;
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.as_str().unwrap_or("").chars().enumerate() {
            if map["legend"][ch.to_string()]["ground"] != "water" {
                continue;
            }
            let (wx, wy) = ((x as f64 + 0.5) * 32.0, (y as f64 + 0.5) * 32.0);
            if (wx - p.x).hypot(wy - p.y) > 282.0 {
                continue;
            }
            let score = (wx - target.0).hypot(wy - target.1);
            if best.is_none_or(|old| score < old.0) {
                best = Some((score, wx, wy));
            }
        }
    }
    best.map(|(_, x, y)| (x, y))
}

pub(super) fn handle(state: &AppState, p: &mut OnlinePlayer, cmd: &str, args: &Value) -> Value {
    handle_at(state, p, cmd, args, AppState::now_ms())
}

fn handle_at(state: &AppState, p: &mut OnlinePlayer, cmd: &str, args: &Value, now: i64) -> Value {
    weekly::claim(state, p, now);
    con::claim(state, p, now);
    if let Some(result) = con::handle(state, p, cmd, args, now) {
        return result;
    }
    if cmd == "vc.bang" {
        return standings(state, p, now);
    }
    if cmd == "vc.doi" {
        return exchange(state, p, args, now);
    }
    if cmd == "vc.thu" {
        con::cancel(p);
        cancel(p, "Đã thu cần.");
        return json!({"ok":true});
    }
    if matches!(cmd, "vc.xem" | "vc.vao") {
        if !realm_at_least(
            p.save["realm"].as_str().unwrap_or("pham_nhan"),
            "luyen_khi_7",
        ) {
            return fail("Cần đạt Luyện Khí tầng 7 để vào Hồ Tây.");
        }
        if cmd == "vc.vao" {
            if p.downed
                || p.hp <= 0.0
                || p.duel_target_id.is_some()
                || crate::systems::tournament::active(p)
                || crate::systems::social_competitions::ladder_active(p)
                || crate::systems::social_competitions::has_convoy(p)
                || crate::systems::combat::actions_blocked(p, now)
                || p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
            {
                return fail("Không thể vào Hồ Tây lúc này.");
            }
            return json!({"ok":true,"_serverWarp":{"map":LAKE,"khu":1,"tx":33,"ty":31}});
        }
        let daily_gift =
            p.map_id == LAKE && p.save["flags"]["svVcGiftDay"].as_i64() != Some(vn_day(now));
        if daily_gift
            && seed_rules::can_add(
                state,
                &p.save,
                &[("vc_moi_ngoc_ha", 5), ("vc_moi_linh_nhi", 2)],
            )
        {
            add_bag_item(&mut p.save, "vc_moi_ngoc_ha", 5);
            add_bag_item(&mut p.save, "vc_moi_linh_nhi", 2);
            if !p.save["flags"].is_object() {
                p.save["flags"] = json!({});
            }
            p.save["flags"]["svVcGiftDay"] = json!(vn_day(now));
            push_player_state(p, "vc.dailyGift", None);
        }
        let day = now.div_euclid(86_400_000) * 86_400_000;
        let count = if p.save["flags"]["svVcStats"]["day"].as_i64() == Some(vn_day(now)) {
            p.save["flags"]["svVcStats"]["ca"].as_u64().unwrap_or(0)
        } else {
            0
        };
        let mut result = json!({"ok":true,"tt":{"hoLuon":true,"pha":"cau","luat":"lang_song","nl":count,"tran":DAILY_CAP,
            "ca":count,
            "ky":{"mo":day - 86_400_000,"vaoToi":day + 86_400_000,"het":day + 172_800_000},
            "nuoc":{"l":[]}}});
        if let Some(status) =
            con::status(state, p, now).and_then(|value| value.as_object().cloned())
        {
            for (key, value) in status {
                result["tt"][key] = value;
            }
        }
        return result;
    }
    if cmd == "vc.ra" {
        if p.map_id != LAKE {
            return fail("Không ở Hồ Tây.");
        }
        con::cancel(p);
        cancel(p, "Đã rời hồ.");
        return json!({"ok":true,"_serverWarp":{"map":"duoc_vien","khu":1,"tx":2,"ty":21}});
    }
    if let Some(why) = lake_error(state, p) {
        return fail(why);
    }
    match cmd {
        "vc.quang" => {
            if con::active(p) {
                return fail("Hãy thu dây Côn Bằng trước khi thả câu.");
            }
            if p.save["svVanCan"].is_object() {
                return fail("Đã thả câu; hãy thu cần trước.");
            }
            if p.save["flags"]["svVcStats"]["day"].as_i64() == Some(vn_day(now))
                && p.save["flags"]["svVcStats"]["ca"].as_u64().unwrap_or(0) >= DAILY_CAP
            {
                return fail("Đã đủ số cá hôm nay; hãy quay lại ngày mai.");
            }
            let Some(strength) = args["luc"]
                .as_f64()
                .filter(|n| n.is_finite() && (0.0..=1.0).contains(n))
            else {
                return fail("Lực quăng cần không hợp lệ.");
            };
            let Some(bait_id) = args["moi"].as_str() else {
                return fail("Mồi câu không hợp lệ.");
            };
            let Some(bait_item) = bait(bait_id) else {
                return fail("Mồi câu không hợp lệ.");
            };
            let last = p.save["svFishingAt"].as_i64().unwrap_or(0);
            if last != 0 && now.saturating_sub(last) < CAST_MS {
                return fail("Chưa tới lúc thả câu tiếp.");
            }
            let Some((px, py)) = float_position(state, p, strength) else {
                return fail("Không tìm thấy mặt nước để thả câu.");
            };
            if let Some(item) = bait_item {
                if bag_item_count(&p.save, item) == 0 || !remove_bag_item(&mut p.save, item, 1) {
                    return fail("Không đủ mồi câu đã chọn.");
                }
            }
            p.save["svFishingAt"] = json!(now);
            p.save["svVanCan"] = json!({"phase":"waiting","at":now,"biteAt":now + CAST_MS,
                "map":p.map_id,"khu":p.khu,"x":p.x,"y":p.y,"px":px,"py":py,"moi":bait_id,
                "lastAt":now,"held":false,"reelMs":0});
            push_player_state(p, cmd, None);
            json!({"ok":true,"px":px,"py":py})
        }
        "vc.giat" => {
            if !same_cast(p) {
                return fail("Không có lượt câu hợp lệ.");
            }
            let cast = &p.save["svVanCan"];
            let bite_at = cast["biteAt"].as_i64().unwrap_or(i64::MAX);
            if !matches!(cast["phase"].as_str(), Some("waiting" | "bite")) || now < bite_at {
                return fail("Cá chưa cắn câu.");
            }
            if now.saturating_sub(bite_at) > BITE_WINDOW_MS {
                cancel(p, "Cá đã nhả mồi.");
                return json!({"ok":true,"missed":true});
            }
            p.save["svVanCan"]["phase"] = json!("reeling");
            p.save["svVanCan"]["reelAt"] = json!(now);
            p.save["svVanCan"]["lastAt"] = json!(now);
            packet(p, reel_packet(p));
            json!({"ok":true})
        }
        "vc.giu" => {
            if p.save["svVanCan"]["phase"] != "reeling" || !same_cast(p) {
                return fail("Chưa móc được cá.");
            }
            let Some(held) = args["g"].as_u64().filter(|n| *n <= 1) else {
                return fail("Nhịp kéo không hợp lệ.");
            };
            // Account the preceding hold interval before switching its state.
            advance_reel(p, now);
            p.save["svVanCan"]["held"] = json!(held == 1);
            packet(p, reel_packet(p));
            json!({"ok":true})
        }
        _ => fail("Lệnh câu cá không được hỗ trợ."),
    }
}

fn advance_reel(p: &mut OnlinePlayer, now: i64) {
    let cast = &mut p.save["svVanCan"];
    let dt = now
        .saturating_sub(cast["lastAt"].as_i64().unwrap_or(now))
        .max(0);
    if cast["held"] == true {
        cast["reelMs"] = json!(cast["reelMs"]
            .as_i64()
            .unwrap_or(0)
            .saturating_add(dt)
            .min(REEL_MS));
    }
    cast["lastAt"] = json!(now);
}

pub(super) fn bootstrap_room(state: &std::sync::Arc<AppState>, now: i64) {
    con::ensure_canonical_room(state, now);
}

pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        return;
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return;
    }
    con::tick(state, room, now);
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return;
    }
    let active: Vec<String> = room
        .players
        .iter()
        .filter(|(_, p)| {
            p.save["svVanCan"].is_object() || weekly::due(p, now) || con::due(state, p)
        })
        .filter(|(_, p)| {
            if weekly::due(p, now) || con::due(state, p) {
                return true;
            }
            let cast = &p.save["svVanCan"];
            let bite_at = cast["biteAt"].as_i64().unwrap_or(0);
            match cast["phase"].as_str() {
                Some("waiting") => now >= bite_at,
                Some("bite") => now.saturating_sub(bite_at) > BITE_WINDOW_MS,
                _ => now.saturating_sub(cast["lastAt"].as_i64().unwrap_or(0)) >= 500,
            }
        })
        .map(|(id, _)| id.clone())
        .collect();
    if active.is_empty() {
        return;
    }
    let mut draft = CombatDraft::new(room);
    for id in active {
        if let Some(p) = draft.room.players.get_mut(&id) {
            weekly::claim(state, p, now);
            con::claim(state, p, now);
            if p.save["svVanCan"].is_object() {
                tick_player(state, p, now, || roll_lake_catch(rand::random::<f64>));
            }
        }
    }
    draft.publish(state, room, "vc.tick");
}

fn tick_player(
    state: &AppState,
    p: &mut OnlinePlayer,
    now: i64,
    roll: impl FnOnce() -> Option<Catch>,
) {
    if lake_error(state, p).is_some() || !same_cast(p) {
        cancel(p, "Lượt câu đã kết thúc vì rời vị trí câu.");
        return;
    }
    let phase = p.save["svVanCan"]["phase"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    let bite_at = p.save["svVanCan"]["biteAt"].as_i64().unwrap_or(0);
    if matches!(phase.as_str(), "waiting" | "bite") {
        if now.saturating_sub(bite_at) > BITE_WINDOW_MS {
            cancel(p, "Cá đã nhả mồi.");
        } else if now >= bite_at && phase == "waiting" {
            p.save["svVanCan"]["phase"] = json!("bite");
            p.save["svVanCan"]["lastAt"] = json!(now);
            packet(p, json!({"act":"can"}));
        }
        return;
    }
    if phase != "reeling" {
        cancel(p, "Lượt câu không hợp lệ.");
        return;
    }
    advance_reel(p, now);
    if now.saturating_sub(p.save["svVanCan"]["reelAt"].as_i64().unwrap_or(0)) > REEL_TIMEOUT_MS {
        cancel(p, "Cá đã thoát.");
    } else if p.save["svVanCan"]["reelMs"].as_i64().unwrap_or(0) >= REEL_MS {
        let fish = roll();
        let mut result = fish
            .map(|fish| award_lake(state, p, fish, now))
            .unwrap_or_else(|| json!({"ok":true,"missed":true}));
        p.save["svVanCan"] = Value::Null;
        if result["ok"] != true {
            packet(p, json!({"act":"huy","why":result["why"]}));
        } else {
            result["act"] = json!("ket");
            result["kq"] = json!(if fish.is_some() { "len" } else { "song" });
            result["nlNgay"] = p.save["flags"]["svVcStats"]["ca"].clone();
            result["tran"] = json!(DAILY_CAP);
            result["qua"] = json!([]);
            packet(p, result);
        }
        push_player_state(p, "vc.catch", None);
    } else {
        packet(p, reel_packet(p));
    }
}

#[cfg(test)]
#[path = "fishing_rules_tests.rs"]
mod tests;
