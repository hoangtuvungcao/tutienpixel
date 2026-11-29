//! Server-owned relics, permanent swarms and HonPhienUI projections.
//!
//! Recipes are the public LuyenQuy.congThucCon table. Righteous paths replace
//! its first three resources with ChinhDao materials; beast souls stay shared.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, push_player_state, remove_bag_item, send_to_player,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const CAPACITY: u32 = 5;
const RECEIPTS: &str = "hon_requests";

#[derive(Clone, Copy)]
struct Path {
    dao: &'static str,
    relic: &'static str,
    swarm: &'static str,
    name: &'static str,
    righteous: bool,
}

const PATHS: [Path; 8] = [
    Path {
        dao: "ma",
        relic: "hon_phien",
        swarm: "am_hon",
        name: "Âm Hồn",
        righteous: false,
    },
    Path {
        dao: "chinh",
        relic: "kiem_hap",
        swarm: "kiem_linh",
        name: "Kiếm Linh",
        righteous: true,
    },
    Path {
        dao: "the",
        relic: "thiet_hoan",
        swarm: "quyen_anh",
        name: "Quyền Ảnh",
        righteous: true,
    },
    Path {
        dao: "hop",
        relic: "hong_loan_ket",
        swarm: "mi_diep",
        name: "Mị Điệp",
        righteous: false,
    },
    Path {
        dao: "nho",
        relic: "van_khuc_thu",
        swarm: "mac_tu",
        name: "Mặc Tự",
        righteous: true,
    },
    Path {
        dao: "huyet",
        relic: "huyet_phach_chau",
        swarm: "huyet_hon",
        name: "Huyết Hồn",
        righteous: false,
    },
    Path {
        dao: "doc",
        relic: "van_doc_ho_lo",
        swarm: "thuc_kim_trung",
        name: "Thực Kim Trùng",
        righteous: false,
    },
    Path {
        dao: "thien",
        relic: "bo_de_niem_chau",
        swarm: "bo_de_diep",
        name: "Bồ Đề Diệp",
        righteous: true,
    },
];

fn path(dao: &str) -> Option<Path> {
    PATHS.iter().copied().find(|p| p.dao == dao)
}

/// Mirror ChinhDao.dao: possession, never a caller-supplied or legacy flag.
pub(crate) fn active_dao(save: &Value) -> Option<&'static str> {
    PATHS
        .iter()
        .find(|p| bag_item_count(save, p.relic) > 0)
        .map(|p| p.dao)
}

pub(crate) fn swarm_item(dao: &str) -> Option<&'static str> {
    path(dao).map(|p| p.swarm)
}

fn flag(save: &mut Value, key: &str, value: Value) {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    save["flags"][key] = value;
}

fn fail(why: impl Into<String>) -> Value {
    json!({"ok":false,"why":why.into()})
}

/// Includes every field used by HonPhienUI, both on login and after mutations.
pub(crate) fn snapshot(state: &AppState, p: &OnlinePlayer) -> Value {
    let count = |id| bag_item_count(&p.save, id);
    let has = |id| u32::from(count(id) > 0);
    let ma_sect = p
        .sect_id
        .as_ref()
        .and_then(|id| state.sects.get(id))
        .is_some_and(|s| s.phe == "ma_dao");
    let extra = if ma_sect { 10 } else { 0 };
    let active = active_dao(&p.save).and_then(path);
    let auto = p.save["flags"]["honTuDong"].as_bool().unwrap_or(false);
    let debt = p.save["satNghiep"].as_i64().unwrap_or(0).max(0);
    let can_release = auto
        && !p.downed
        && !crate::systems::tournament::is_spectator(p)
        && crate::systems::inventory::realm_at_least(
            p.save["realm"].as_str().unwrap_or("pham_nhan"),
            "truc_co_1",
        );
    let out = active
        .filter(|kind| can_release && !(kind.dao == "chinh" && debt > 0))
        .map(|kind| count(kind.swarm).min(CAPACITY))
        .unwrap_or(0);
    let mut result = json!({
        "op":"hon","act":"phien","dao":active_dao(&p.save).unwrap_or(""),
        "ttMo":true,"hhMo":true,"nhMo":true,"htMo":true,"dcMo":true,"tnMo":true,
        "phien":has("hon_phien"),"am":count("am_hon"),"dang":out,"tran":CAPACITY,
        "pham":count("pham_hon"),"oan":count("oan_hon"),"tuSi":count("tu_si_hon"),
        "thu3":count("thu_hon_3"),"thu4":count("thu_hon_4"),"thu6":count("thu_hon_6"),
        "nghiep":debt,"maDao":u32::from(ma_sect),
        "moc":{"tenDo":20+extra,"tamMa":40+extra,"phanPhe":60+extra},
        "hap":has("kiem_hap"),"kl":count("kiem_linh"),"tranKl":CAPACITY,
        "ck":count("chinh_khi"),"hn":count("hiep_nghia_lenh"),"tm":count("tru_ma_lenh")
    });
    let other = json!({
        "hoan":has("thiet_hoan"),"qa":count("quyen_anh"),"tranQa":CAPACITY,
        "ket":has("hong_loan_ket"),"md":count("mi_diep"),"tranMd":CAPACITY,
        "thu":has("van_khuc_thu"),"mc":count("mac_tu"),"tranMc":CAPACITY,
        "chau":has("huyet_phach_chau"),"hy":count("huyet_hon"),"tranHy":CAPACITY,
        "hoLo":has("van_doc_ho_lo"),"tk":count("thuc_kim_trung"),"tranTk":CAPACITY,
        "niemChau":has("bo_de_niem_chau"),"bd":count("bo_de_diep"),"tranBd":CAPACITY,
        "tuDong":auto
    });
    result
        .as_object_mut()
        .unwrap()
        .extend(other.as_object().unwrap().clone());
    result
}

pub(crate) fn send_snapshot(state: &AppState, p: &OnlinePlayer) {
    send_to_player(p, &snapshot(state, p));
}

fn recipe(p: Path, next: u32) -> Vec<(&'static str, u32)> {
    let (first, second, third) = if p.righteous {
        ("chinh_khi", "hiep_nghia_lenh", "tru_ma_lenh")
    } else {
        ("pham_hon", "oan_hon", "tu_si_hon")
    };
    match next {
        1 => vec![(first, 80)],
        2 => vec![(first, 90), (second, 20)],
        3 => vec![(first, 100), (second, 30), (third, 1), ("thu_hon_3", 1)],
        4 => vec![(first, 100), (second, 40), (third, 4), ("thu_hon_4", 1)],
        5 => vec![(first, 1000), (second, 100), (third, 10), ("thu_hon_6", 5)],
        _ => vec![],
    }
}

fn item_name(id: &str) -> &str {
    match id {
        "pham_hon" => "Phàm Hồn",
        "oan_hon" => "Oán Hồn",
        "tu_si_hon" => "Tu Sĩ Hồn",
        "chinh_khi" => "Chính Khí",
        "hiep_nghia_lenh" => "Hiệp Nghĩa Lệnh",
        "tru_ma_lenh" => "Trừ Ma Lệnh",
        "thu_hon_3" => "Thú Hồn Cấp 3",
        "thu_hon_4" => "Thú Hồn Cấp 4",
        "thu_hon_6" => "Thú Hồn Cấp 6",
        _ => id,
    }
}

fn finish(state: &AppState, p: &mut OnlinePlayer, cmd: &str, mut result: Value) -> Value {
    push_player_state(p, cmd, None);
    let hon = snapshot(state, p);
    send_to_player(p, &hon);
    result["hon"] = hon;
    result
}

fn train(state: &AppState, p: &mut OnlinePlayer, payload: &Value) -> Value {
    if payload
        .get("congThuc")
        .is_some_and(|v| v.as_str() != Some("tiep"))
    {
        return fail("Công thức luyện hồn không hợp lệ.");
    }
    let Some(kind) = active_dao(&p.save).and_then(path) else {
        return fail("Chưa mang tín vật đạo.");
    };
    let count = bag_item_count(&p.save, kind.swarm);
    if count >= CAPACITY {
        return fail("Bầy đã đủ 5 con — không luyện thêm được.");
    }
    let next = count + 1;
    let materials = recipe(kind, next);
    for (id, needed) in &materials {
        let have = bag_item_count(&p.save, id);
        if have < *needed {
            return fail(format!("Thiếu {} {}", needed - have, item_name(id)));
        }
    }
    // Preflight the resulting inventory, since consuming a full resource stack
    // may create the slot that the trained member needs.
    let mut save = p.save.clone();
    for (id, qty) in materials {
        remove_bag_item(&mut save, id, qty);
    }
    if !super::super::inventory::can_add_bag_items(state, &save, &[(kind.swarm, 1)]) {
        return fail("Hành trang đã đầy, không thể luyện thêm.");
    }
    add_bag_item(&mut save, kind.swarm, 1);
    p.save = save;
    finish(
        state,
        p,
        "hon.luyen",
        json!({"ok":true,"conThu":next,"con":next,
        "itemId":kind.swarm,"toast":format!("Luyện thành một {}",kind.name)}),
    )
}

/// Strip equipment whose public requireDao gate is no longer satisfied.
fn remove_locked_equipment(state: &AppState, save: &mut Value) -> Result<(), &'static str> {
    let active = active_dao(save);
    let to_remove: Vec<(String, String)> = save["equipment"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(slot, id)| {
            let id = id.as_str()?;
            let required = state.game_data["ITEMS"][id]["requireDao"].as_str()?;
            let allowed = if required == "chinh_ma" {
                active.is_some()
            } else {
                path(required).is_none() || active == Some(required)
            };
            (!allowed).then(|| (slot.clone(), id.to_string()))
        })
        .collect();
    for (slot, id) in to_remove {
        if !super::super::inventory::can_add_bag_items(state, save, &[(&id, 1)]) {
            return Err("Hành trang đã đầy, cần chỗ cho trang bị bị khóa đạo.");
        }
        add_bag_item(save, &id, 1);
        if !save["bound"].is_object() {
            save["bound"] = json!({});
        }
        save["bound"][&id] = json!(save["bound"][&id].as_u64().unwrap_or(0) + 1);
        save["equipment"][&slot] = Value::Null;
    }
    Ok(())
}

fn return_relic(state: &AppState, p: &mut OnlinePlayer) -> Value {
    let Some(kind) = active_dao(&p.save).and_then(path) else {
        return fail("Chưa theo đạo nào.");
    };
    let mut save = p.save.clone();
    let lost = bag_item_count(&save, kind.swarm);
    let relics = bag_item_count(&save, kind.relic);
    remove_bag_item(&mut save, kind.relic, relics);
    if lost > 0 {
        remove_bag_item(&mut save, kind.swarm, lost);
    }
    if let Some(flags) = save["flags"].as_object_mut() {
        flags.remove("dao");
    }
    if let Err(why) = remove_locked_equipment(state, &mut save) {
        return fail(why);
    }
    p.save = save;
    p.recompute_vitals(&state.game_data["ITEMS"]);
    finish(
        state,
        p,
        "hon.traVat",
        json!({"ok":true,"dao":kind.dao,"mat":lost}),
    )
}

/// Preserve the public split between learned books, bag books and bound copies.
fn transfer_all(
    state: &AppState,
    save: &mut Value,
    from: &str,
    to: &str,
) -> Result<u32, &'static str> {
    if from == to {
        return Ok(0);
    }
    let count = bag_item_count(save, from);
    if count == 0 {
        return Ok(0);
    }
    let bound = save["bound"][from]
        .as_u64()
        .unwrap_or(0)
        .min(u64::from(count));
    remove_bag_item(save, from, count);
    if !super::super::inventory::can_add_bag_items(state, save, &[(to, count)]) {
        return Err("Hành trang đã đầy hoặc vật phẩm đạt giới hạn cộng dồn.");
    }
    add_bag_item(save, to, count);
    if bound > 0 {
        if !save["bound"].is_object() {
            save["bound"] = json!({});
        }
        save["bound"][to] = json!(save["bound"][to].as_u64().unwrap_or(0) + bound);
    }
    Ok(count)
}

fn add_bound(state: &AppState, save: &mut Value, item: &str) -> Result<(), &'static str> {
    if !super::super::inventory::can_add_bag_items(state, save, &[(item, 1)]) {
        return Err("Hành trang đã đầy, cần chỗ cho trang bị đổi đạo.");
    }
    add_bag_item(save, item, 1);
    if !save["bound"].is_object() {
        save["bound"] = json!({});
    }
    save["bound"][item] = json!(save["bound"][item].as_u64().unwrap_or(0) + 1);
    Ok(())
}

/// ChinhDao.aoTheoDao: reclaim only a previously allocated robe, preserve a
/// player's owned robes, and remember the robe displaced by the first grant.
fn dao_robe(
    state: &AppState,
    save: &mut Value,
    dao: &str,
    gender: &str,
) -> Result<Value, &'static str> {
    let old = save["flags"]["aoDao"].clone();
    let old_id = old["id"].as_str().unwrap_or("");
    let target = state.world_data["ChinhDao"]["AO_DAO"][dao][gender]
        .as_str()
        .unwrap_or("");
    let def = &state.game_data["ITEMS"][target];
    let target = if def["slot"] == "ao" && def["requireGender"].as_str().is_none_or(|g| g == gender)
    {
        target
    } else {
        ""
    };
    let allocated = old["them"] == true || old["them"] == 1;
    let mut previous = old["truoc"].as_str().unwrap_or("").to_owned();
    let mut removed = String::new();
    if !old_id.is_empty() && old_id != target && allocated {
        if save["equipment"]["ao"] == old_id {
            // Removing the allocated equipped copy directly is equivalent to
            // public unequip()+remove(), without a temporary capacity spike.
            save["equipment"]["ao"] = Value::Null;
        } else if bag_item_count(save, old_id) > 0 {
            remove_bag_item(save, old_id, 1);
        }
        removed = old_id.to_owned();
    }
    let mut granted = false;
    let mut equipped = false;
    let mut ours = old_id == target && allocated;
    if !target.is_empty() && save["equipment"]["ao"] != target {
        let current = save["equipment"]["ao"].as_str().unwrap_or("").to_owned();
        if bag_item_count(save, target) == 0 {
            // Equip the new allocated copy directly; it never occupies a bag slot.
            granted = true;
            ours = true;
        } else {
            remove_bag_item(save, target, 1);
        }
        if !current.is_empty() {
            add_bound(state, save, &current)?;
            if current != old_id {
                previous = current;
            }
        }
        if !save["equipment"].is_object() {
            save["equipment"] = json!({});
        }
        save["equipment"]["ao"] = json!(target);
        equipped = true;
    }
    if !target.is_empty()
        && (!removed.is_empty() || granted || equipped || old_id != target || old["dao"] != dao)
    {
        flag(
            save,
            "aoDao",
            json!({"dao":dao,"id":target,"them":u32::from(ours),"truoc":previous}),
        );
    }
    Ok(json!({"id":target,"trao":granted,"mac":equipped,"thu":removed}))
}

// Public Skills.DOI_UNG_DAO, with registered TheTu/HopHoan equivalents.
// Columns are PATHS order: ma, chinh, the, hop, nho, huyet, doc, thien.
const SKILL_GROUPS: [[&str; 8]; 11] = [
    [
        "xich_ma_hoa_than",
        "kim_cuong_hoa_than",
        "man_tuong_phap_than",
        "kinh_hoa_thuy_nguyet",
        "thanh_an_ho_the",
        "xich_ma_hoa_than_huyet",
        "kim_thien_doc_than",
        "thanh_tam_chu",
    ],
    [
        "ma_hon_phe",
        "kim_quang_cu_kiem",
        "bang_son_quyen",
        "hong_tu_doat_menh",
        "thanh_long_ngam_nho",
        "huyet_hai_phien_thien",
        "thanh_xa_tho_tin",
        "bach_bat_niem_chau",
    ],
    [
        "ma_bao_an",
        "van_kiem_quy_tong",
        "cu_thach_thien_giang",
        "mong_diep_me_tran",
        "truc_gian_tam_tinh",
        "huyet_chu_phe_mach",
        "doan_truong_doc_trach",
        "hang_ma_tich_truong",
    ],
    [
        "cuu_u_ma_trao",
        "phi_long_tai_thien",
        "ham_thien_thu",
        "thien_ma_lien_vu",
        "thien_thu_giang_the",
        "huyet_te_ma_dong",
        "van_xa_quat_dia",
        "phap_luan_toan_chuong",
    ],
    [
        "cuu_u_hac_trao",
        "cuu_thien_lien_am",
        "toai_nhac_chuy",
        "huyet_lien_ky",
        "mac_truc_binh_phong",
        "huyet_mau_xuyen_tam",
        "hu_kim_chuong",
        "pham_am_su_hong",
    ],
    [
        "hac_vu_xuyen_tam",
        "thanh_long_ngam",
        "lien_hoan_bach_quyen",
        "to_hong_phuoc",
        "hoa_dia_vi_lao",
        "huyet_ti_trien_than",
        "bich_lan_phi_cham",
        "nhat_chi_thien",
    ],
    [
        "tu_van_ma_vuc",
        "hoanh_tao_mac_ngan",
        "toan_phong_thoi",
        "nhiep_hon_linh",
        "ngoc_luu_chan_am",
        "huyet_co_phe_tam",
        "van_doc_chuong_vu",
        "phan_am_tran",
    ],
    [
        "tu_van_cuong_phong",
        "son_ha_nhap_hoa",
        "thien_quan_truy",
        "mi_huong_dan",
        "son_ha_nhap_hoa_nho",
        "huyet_anh_tam_cham",
        "thuc_kim_trung_trieu",
        "thien_hoa_loan_truy",
    ],
    [
        "huyet_nguyet_am_thuc",
        "nguyet_quang",
        "xich_nhat_quyen_an",
        "ho_diep_phe_tam",
        "chu_phe_dinh_toi",
        "huyet_nguyet_am_thuc_huyet",
        "loan_kinh_co",
        "van_phat_trieu_tong",
    ],
    [
        "am_huyet_ma_chuong",
        "ngu_sac_than_chuong",
        "khai_bi_chuong",
        "diep_anh_bo",
        "hao_nhien_thuan",
        "am_huyet_ma_chuong_huyet",
        "ngu_doc_trieu_tong",
        "tran_ma_phan_chung",
    ],
    [
        "huyet_nguyet_luan_liem",
        "tieu_canh_kiem_tran",
        "kim_long_phap_tuong",
        "anh_dao_phong_tran",
        "thien_dia_vi_ky",
        "huyet_nguyet_luan_liem_huyet",
        "cuu_doc_on_dich",
        "dai_nhat_kim_cuong",
    ],
];

fn book<'a>(state: &'a AppState, id: &str) -> Option<&'a str> {
    state.game_data["Skills_DEFS"][id]["book"]
        .as_str()
        .filter(|book| state.game_data["ITEMS"][*book]["type"] == "bi_tich")
}

fn forget_skill(state: &AppState, save: &mut Value, id: &str, book: &str) {
    if let Some(learned) = save["flags"]["linhNgo"].as_object_mut() {
        learned.remove(book);
    }
    if let Some(flags) = save["flags"].as_object_mut() {
        flags.remove(&format!("learned_{book}"));
        if let Some(old) = state.game_data["Skills_DEFS"][id]["legacyBook"].as_str() {
            flags.remove(&format!("learned_{old}"));
        }
    }
    if let Some(list) = save["learnedSkills"].as_array_mut() {
        list.retain(|v| v.as_str() != Some(id));
    }
}

fn remap_selected(save: &mut Value, old: &str, new: &str) {
    if save["flags"]["phap_thuat_dung"] == old {
        save["flags"]["phap_thuat_dung"] = json!(new);
    }
    for key in ["vong_cung", "chieuTuDong"] {
        if let Some(list) = save["flags"][key].as_array_mut() {
            for value in list {
                if value.as_str() == Some(old) {
                    *value = json!(new);
                }
            }
        }
    }
    if let Some(list) = save["activeSkills"].as_array_mut() {
        for value in list {
            if value.as_str() == Some(old) {
                *value = json!(new);
            }
        }
    }
}

fn change_skills(
    state: &AppState,
    save: &mut Value,
    from: &str,
    to: &str,
) -> Result<usize, &'static str> {
    super::normalize_learned_books(state, save);
    let from_index = PATHS.iter().position(|p| p.dao == from).unwrap();
    let to_index = PATHS.iter().position(|p| p.dao == to).unwrap();
    let mut changes = 0;
    for (index, group) in SKILL_GROUPS.iter().enumerate() {
        let target_skill = group[to_index];
        let Some(target) = book(state, target_skill) else {
            continue;
        };
        remap_selected(save, group[from_index], target_skill);
        if from == to && index < 8 {
            continue;
        }
        // theoDao groups normalize every learned alternative, returning
        // duplicate mastery as the original public book rather than losing it.
        if index >= 8
            && group.iter().any(|id| {
                book(state, id)
                    .is_some_and(|book| save["flags"]["linhNgo"][book].as_u64() == Some(1))
            })
        {
            for old_skill in group.iter().copied().filter(|id| *id != target_skill) {
                let Some(old) = book(state, old_skill) else {
                    continue;
                };
                if save["flags"]["linhNgo"][old].as_u64() != Some(1) {
                    continue;
                }
                forget_skill(state, save, old_skill, old);
                if save["flags"]["linhNgo"][target].as_u64() == Some(1) {
                    if !super::super::inventory::can_add_bag_items(state, save, &[(old, 1)]) {
                        return Err("Hành trang đã đầy, cần chỗ cho bí tịch hoàn trả.");
                    }
                    add_bag_item(save, old, 1);
                } else {
                    if !save["flags"]["linhNgo"].is_object() {
                        save["flags"]["linhNgo"] = json!({});
                    }
                    save["flags"]["linhNgo"][target] = json!(1);
                }
                changes += 1;
            }
            continue;
        }
        if super::book_is_learned(save, target) || bag_item_count(save, target) > 0 {
            continue;
        }
        let learned = std::iter::once(group[from_index])
            .chain(
                group
                    .iter()
                    .copied()
                    .filter(|id| *id != target_skill && *id != group[from_index]),
            )
            .find(|id| {
                book(state, id).is_some_and(|old| save["flags"]["linhNgo"][old].as_u64() == Some(1))
            });
        if let Some(old_skill) = learned {
            let old = book(state, old_skill).unwrap();
            forget_skill(state, save, old_skill, old);
            if !save["flags"]["linhNgo"].is_object() {
                save["flags"]["linhNgo"] = json!({});
            }
            save["flags"]["linhNgo"][target] = json!(1);
            changes += 1;
        } else if let Some(old) =
            book(state, group[from_index]).filter(|old| bag_item_count(save, old) > 0)
        {
            let bound = save["bound"][old].as_u64().unwrap_or(0) > 0;
            remove_bag_item(save, old, 1);
            if bound {
                add_bound(state, save, target)?;
            } else {
                if !super::super::inventory::can_add_bag_items(state, save, &[(target, 1)]) {
                    return Err("Hành trang đã đầy, cần chỗ cho bí tịch đổi đạo.");
                }
                add_bag_item(save, target, 1);
            }
            changes += 1;
        }
    }
    Ok(changes)
}

fn change_path(state: &AppState, p: &mut OnlinePlayer, payload: &Value) -> Value {
    let Some(from) = active_dao(&p.save).and_then(path) else {
        return fail("Chưa theo đạo nào.");
    };
    let target = match payload.get("sang") {
        None => match from.dao {
            "ma" => "chinh",
            "chinh" => "ma",
            _ => "",
        },
        Some(value) => value.as_str().unwrap_or(""),
    };
    let Some(to) = Some(target)
        .and_then(path)
        .filter(|kind| kind.dao != from.dao)
    else {
        return fail("Không đổi sang đạo ấy được.");
    };
    let now = AppState::now_ms();
    if p.save["flags"]["doiDaoLuc"]
        .as_i64()
        .filter(|last| *last > 0)
        .is_some_and(|last| now.saturating_sub(last) < 86_400_000)
    {
        return fail("Chưa hết thời gian chờ chuyển đạo.");
    }
    let mut save = p.save.clone();
    if !remove_bag_item(&mut save, "chuyen_dao_dan", 1) {
        return fail("Cần Chuyển Đạo Đan.");
    }
    remove_bag_item(&mut save, from.relic, bag_item_count(&p.save, from.relic));
    if bag_item_count(&save, to.relic) == 0 {
        if !super::super::inventory::can_add_bag_items(state, &save, &[(to.relic, 1)]) {
            return fail("Hành trang đã đầy.");
        }
        add_bag_item(&mut save, to.relic, 1);
    }
    let count = match transfer_all(state, &mut save, from.swarm, to.swarm) {
        Ok(n) => n,
        Err(why) => return fail(why),
    };
    let old_formation = if from.righteous {
        "tran_ban_dao_gia"
    } else {
        "tran_ban_ma_dao"
    };
    let new_formation = if to.righteous {
        "tran_ban_dao_gia"
    } else {
        "tran_ban_ma_dao"
    };
    let formation = if old_formation != new_formation && bag_item_count(&save, new_formation) == 0 {
        match transfer_all(state, &mut save, old_formation, new_formation) {
            Ok(n) => n,
            Err(why) => return fail(why),
        }
    } else {
        0
    };
    let skills = match change_skills(state, &mut save, from.dao, to.dao) {
        Ok(n) => n,
        Err(why) => return fail(why),
    };
    if let Err(why) = remove_locked_equipment(state, &mut save) {
        return fail(why);
    }
    let gender = if p.appearance["gender"] == "female" {
        "female"
    } else {
        "male"
    };
    let robe = match dao_robe(state, &mut save, to.dao, gender) {
        Ok(robe) => robe,
        Err(why) => return fail(why),
    };
    flag(&mut save, "dao", json!(to.dao));
    flag(&mut save, "doiDaoLuc", json!(now));
    p.save = save;
    p.recompute_vitals(&state.game_data["ITEMS"]);
    finish(
        state,
        p,
        "hon.doiDao",
        json!({"ok":true,"tu":from.dao,"sang":to.dao,"dao":to.dao,
        "con":count,"chieu":skills,"ban":formation>0,"ao":robe,"toast":"Đã chuyển đổi Đạo Lộ!"}),
    )
}

fn acquire_relic(state: &AppState, p: &mut OnlinePlayer, cmd: &str) -> Value {
    let dao = match cmd {
        "hon.thinhHap" => "chinh",
        "hon.thinhPhien" => "ma",
        "hon.thinhHoan" => "the",
        "hon.thinhKet" => "hop",
        "hon.thinhThu" => "nho",
        "hon.thinhChau" => "huyet",
        "hon.thinhHoLo" => "doc",
        _ => "thien",
    };
    let kind = path(dao).unwrap();
    let realm = p.save["realm"].as_str().unwrap_or("pham_nhan");
    if !super::super::inventory::realm_at_least(realm, "truc_co_1")
        || p.save["stage"].as_i64().unwrap_or(0) < 23
    {
        return fail("Cần Trúc Cơ và hoàn thành nhiệm vụ chính.");
    }
    if active_dao(&p.save).is_some() {
        return fail("Đã mang tín vật đạo, cần trả tín vật trước.");
    }
    if dao == "chinh" && p.save["satNghiep"].as_i64().unwrap_or(0) > 0 {
        return fail("Sát Nghiệp chưa sạch.");
    }
    if p.save["stones"].as_i64().unwrap_or(0) < 4444 {
        return fail("Cần 4.444 Linh Thạch.");
    }
    let mut save = p.save.clone();
    if !super::super::inventory::can_add_bag_items(state, &save, &[(kind.relic, 1)]) {
        return fail("Hành trang đã đầy.");
    }
    add_stones(&mut save, -4444);
    add_bag_item(&mut save, kind.relic, 1);
    if let Err(why) = change_skills(state, &mut save, dao, dao) {
        return fail(why);
    }
    let gender = if p.appearance["gender"] == "female" {
        "female"
    } else {
        "male"
    };
    let robe = match dao_robe(state, &mut save, dao, gender) {
        Ok(robe) => robe,
        Err(why) => return fail(why),
    };
    flag(&mut save, "dao", json!(dao));
    p.save = save;
    p.recompute_vitals(&state.game_data["ITEMS"]);
    finish(
        state,
        p,
        cmd,
        json!({"ok":true,"itemId":kind.relic,"cost":4444,"stones":p.save["stones"],
        "ao":robe,"toast":"Đã thỉnh Tín Vật Đạo!"}),
    )
}

fn reduce_karma(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value) -> Value {
    let debt = p.save["satNghiep"].as_i64().unwrap_or(0).max(0);
    if debt == 0 {
        return fail("Không mang Sát Nghiệp.");
    }
    let result = if cmd == "nghiep.cung" {
        let requested = match payload.get("diem") {
            None => 0,
            Some(value) => match value.as_i64().filter(|n| *n >= 0) {
                Some(n) => n,
                None => return fail("Số điểm cúng không hợp lệ."),
            },
        };
        let affordable = p.save["stones"].as_i64().unwrap_or(0).max(0) / 500;
        if affordable == 0 {
            return fail("Cần 500 Linh Thạch cho mỗi điểm Sát Nghiệp.");
        }
        let reduction = if requested == 0 {
            debt
        } else {
            requested.min(debt)
        }
        .min(affordable);
        let price = reduction * 500;
        add_stones(&mut p.save, -price);
        p.save["satNghiep"] = json!(debt - reduction);
        json!({"ok":true,"diem":reduction,"gia":price,"con":debt-reduction,"stones":p.save["stones"]})
    } else {
        if !remove_bag_item(&mut p.save, "tay_tam_dan", 1) {
            return fail("Không có Tẩy Tâm Đan.");
        }
        let reduction = debt.min(100);
        p.save["satNghiep"] = json!(debt - reduction);
        json!({"ok":true,"bot":reduction,"con":debt-reduction})
    };
    if state.world_data["LuyenQuy"]["CO_DEN_BAT"] != true
        || p.save["satNghiep"].as_i64().unwrap_or(0) < 80
    {
        p.save["coDen"] = json!(false);
    }
    finish(state, p, cmd, result)
}

pub(super) fn execute(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value) -> Value {
    match cmd {
        "hon.doiDao" => change_path(state, p, payload),
        "nghiep.cung" | "nghiep.uongDan" => reduce_karma(state, p, cmd, payload),
        "hon.thinhHap" | "hon.thinhPhien" | "hon.thinhHoan" | "hon.thinhKet" | "hon.thinhThu"
        | "hon.thinhChau" | "hon.thinhHoLo" | "hon.thinhNiemChau" => acquire_relic(state, p, cmd),
        "hon.luyen" => train(state, p, payload),
        "hon.traVat" => return_relic(state, p),
        "hon.tuDong" => {
            let enabled = match &payload["bat"] {
                Value::Bool(v) => *v,
                v if v.as_u64() == Some(0) => false,
                v if v.as_u64() == Some(1) => true,
                _ => return fail("Trạng thái Tự Động không hợp lệ."),
            };
            flag(&mut p.save, "honTuDong", json!(enabled));
            finish(state, p, cmd, json!({"ok":true,"bat":u32::from(enabled)}))
        }
        _ => fail("Lệnh luyện hồn không hợp lệ."),
    }
}

pub(super) struct Request {
    session: String,
    rid: u64,
    intent: Value,
}

/// Scope Gateway rid to the authenticated server session; payload session
/// markers cannot turn a replay into another material debit or relic exchange.
pub(super) fn request(
    state: &AppState,
    p: &OnlinePlayer,
    cmd: &str,
    payload: &Value,
) -> Result<Option<Request>, Value> {
    if !cmd.starts_with("hon.") && !matches!(cmd, "nghiep.cung" | "nghiep.uongDan") {
        return Ok(None);
    }
    let Some(session) = state.active_sessions.get(&p.user_id) else {
        return Ok(None);
    };
    let Some(rid) = payload["rid"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= 9_007_199_254_740_991)
    else {
        return Err(fail("Mã yêu cầu luyện hồn không hợp lệ."));
    };
    let args = match cmd {
        "hon.luyen" => {
            json!({"congThuc":payload.get("congThuc").cloned().unwrap_or(json!("tiep"))})
        }
        "hon.doiDao" => json!({"sang":payload["sang"]}),
        "hon.tuDong" => json!({"bat":payload["bat"]}),
        "nghiep.cung" => json!({"diem":payload.get("diem").cloned().unwrap_or(json!(0))}),
        _ => json!({}),
    };
    Ok(Some(Request {
        session: format!("{:x}", Sha256::digest(session.as_bytes())),
        rid,
        intent: json!({"cmd":cmd,"args":args}),
    }))
}

pub(super) fn receipt(save: &Value, request: &Request) -> Option<Value> {
    let book = &save["flags"][RECEIPTS];
    if book["session"] != request.session {
        return None;
    }
    if let Some(row) = book["receipts"].get(request.rid.to_string()) {
        return Some(if row["intent"] == request.intent {
            row["result"].clone()
        } else {
            fail("Mã yêu cầu đã được dùng cho thao tác luyện hồn khác.")
        });
    }
    (book["lastRid"].as_u64().unwrap_or(0) >= request.rid)
        .then(|| fail("Yêu cầu luyện hồn đã cũ; hãy đồng bộ lại trạng thái."))
}

pub(super) fn remember(save: &mut Value, request: &Request, result: &Value) {
    if save["flags"][RECEIPTS]["session"] != request.session {
        flag(
            save,
            RECEIPTS,
            json!({"session":request.session,"lastRid":0,"receipts":{}}),
        );
    }
    let book = &mut save["flags"][RECEIPTS];
    book["lastRid"] = json!(request.rid);
    if !book["receipts"].is_object() {
        book["receipts"] = json!({});
    }
    let entries = book["receipts"].as_object_mut().unwrap();
    entries.insert(
        request.rid.to_string(),
        json!({"intent":request.intent,"result":result}),
    );
    while entries.len() > 128 {
        let Some(old) = entries
            .keys()
            .filter_map(|k| k.parse::<u64>().ok().map(|n| (n, k.clone())))
            .min_by_key(|(n, _)| *n)
            .map(|(_, k)| k)
        else {
            break;
        };
        entries.remove(&old);
    }
}

#[cfg(test)]
#[path = "cultivation_hon_tests.rs"]
mod tests;
