use crate::state::{
    all_realm_stats, build_cs_packet, get_realm_stats, next_realm_id, AppState, OnlinePlayer,
};
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, push_player_state, remove_bag_item, send_to_player,
    skill_is_learned,
};
use rand::{seq::SliceRandom, Rng};
use serde_json::{json, Value};
use std::sync::Arc;

fn fail(why: impl Into<String>) -> Option<Value> {
    Some(json!({ "ok": false, "why": why.into() }))
}

fn stones_of(save: &Value) -> i64 {
    save.get("stones").and_then(|v| v.as_i64()).unwrap_or(0)
}

#[derive(Clone, Copy)]
struct DotPhaTier {
    lt: i64,
    tl: f64,
    dh: f64,
    realm: &'static str,
    dan: &'static [(&'static str, u32)],
    binh: &'static [(&'static str, u32)],
}
const DP_A: [(&str, u32); 4] = [
    ("truc_co_thao", 3),
    ("dia_linh_qua", 3),
    ("co_bich_moc", 3),
    ("linh_ngu", 3),
];
const DP_B: [(&str, u32); 3] = [
    ("truc_co_thao", 3),
    ("ngu_hanh_thao", 3),
    ("xuyen_son_giap_phien", 3),
];
const DP_C: [(&str, u32); 3] = [
    ("ngu_hanh_thao", 3),
    ("xich_diem_quy_dan", 1),
    ("luc_tinh_thach", 3),
];
const DP_B4: [(&str, u32); 2] = [("yeu_dan_cap_3", 1), ("thu_hon_3", 1)];
const DP_B7: [(&str, u32); 2] = [("yeu_dan_cap_4", 1), ("yeu_huyet_cap_4", 1)];
const DP_B9: [(&str, u32); 2] = [("yeu_dan_cap_5", 1), ("ngu_hanh_thao", 1)];
const DP_B10: [(&str, u32); 3] = [
    ("yeu_dan_cap_6", 1),
    ("yeu_huyet_cap_6", 1),
    ("thu_hon_6", 1),
];
const DP_NONE: [(&str, u32); 0] = [];

fn dotpha_tier(level: usize) -> Option<DotPhaTier> {
    Some(match level {
        1 => DotPhaTier {
            lt: 500,
            tl: 1.0,
            dh: 2.0,
            realm: "truc_co_1",
            dan: &DP_A,
            binh: &DP_NONE,
        },
        2 => DotPhaTier {
            lt: 1000,
            tl: 0.95,
            dh: 3.0,
            realm: "truc_co_1",
            dan: &DP_A,
            binh: &DP_NONE,
        },
        3 => DotPhaTier {
            lt: 2000,
            tl: 0.90,
            dh: 4.0,
            realm: "truc_co_1",
            dan: &DP_A,
            binh: &DP_NONE,
        },
        4 => DotPhaTier {
            lt: 5000,
            tl: 0.80,
            dh: 6.0,
            realm: "truc_co_1",
            dan: &DP_B,
            binh: &DP_B4,
        },
        5 => DotPhaTier {
            lt: 8000,
            tl: 0.70,
            dh: 8.0,
            realm: "truc_co_1",
            dan: &DP_B,
            binh: &DP_NONE,
        },
        6 => DotPhaTier {
            lt: 12000,
            tl: 0.60,
            dh: 12.0,
            realm: "truc_co_1",
            dan: &DP_B,
            binh: &DP_NONE,
        },
        7 => DotPhaTier {
            lt: 30000,
            tl: 0.50,
            dh: 18.0,
            realm: "truc_co_2",
            dan: &DP_C,
            binh: &DP_B7,
        },
        8 => DotPhaTier {
            lt: 45000,
            tl: 0.40,
            dh: 28.0,
            realm: "truc_co_2",
            dan: &DP_C,
            binh: &DP_NONE,
        },
        9 => DotPhaTier {
            lt: 80000,
            tl: 0.30,
            dh: 45.0,
            realm: "truc_co_3",
            dan: &DP_NONE,
            binh: &DP_B9,
        },
        10 => DotPhaTier {
            lt: 250000,
            tl: 0.25,
            dh: 70.0,
            realm: "truc_co_3",
            dan: &DP_NONE,
            binh: &DP_B10,
        },
        _ => return None,
    })
}

fn dotpha_goc(skill: &str) -> &str {
    const GROUPS: &[(&str, &[&str])] = &[
        (
            "xich_ma_hoa_than",
            &[
                "xich_ma_hoa_than",
                "kim_cuong_hoa_than",
                "thanh_an_ho_the",
                "xich_ma_hoa_than_huyet",
                "kim_thien_doc_than",
                "thanh_tam_chu",
            ],
        ),
        (
            "ma_hon_phe",
            &[
                "ma_hon_phe",
                "kim_quang_cu_kiem",
                "thanh_long_ngam_nho",
                "huyet_hai_phien_thien",
                "thanh_xa_tho_tin",
                "bach_bat_niem_chau",
            ],
        ),
        (
            "ma_bao_an",
            &[
                "ma_bao_an",
                "van_kiem_quy_tong",
                "truc_gian_tam_tinh",
                "huyet_chu_phe_mach",
                "doan_truong_doc_trach",
                "hang_ma_tich_truong",
            ],
        ),
        (
            "cuu_u_ma_trao",
            &[
                "cuu_u_ma_trao",
                "phi_long_tai_thien",
                "thien_thu_giang_the",
                "huyet_te_ma_dong",
                "van_xa_quat_dia",
                "phap_luan_toan_chuong",
            ],
        ),
        (
            "cuu_u_hac_trao",
            &[
                "cuu_u_hac_trao",
                "cuu_thien_lien_am",
                "mac_truc_binh_phong",
                "huyet_mau_xuyen_tam",
                "hu_kim_chuong",
                "pham_am_su_hong",
            ],
        ),
        (
            "hac_vu_xuyen_tam",
            &[
                "hac_vu_xuyen_tam",
                "thanh_long_ngam",
                "hoa_dia_vi_lao",
                "huyet_ti_trien_than",
                "bich_lan_phi_cham",
                "nhat_chi_thien",
            ],
        ),
        (
            "tu_van_ma_vuc",
            &[
                "tu_van_ma_vuc",
                "hoanh_tao_mac_ngan",
                "ngoc_luu_chan_am",
                "huyet_co_phe_tam",
                "van_doc_chuong_vu",
                "phan_am_tran",
            ],
        ),
        (
            "tu_van_cuong_phong",
            &[
                "tu_van_cuong_phong",
                "son_ha_nhap_hoa",
                "son_ha_nhap_hoa_nho",
                "huyet_anh_tam_cham",
                "thuc_kim_trung_trieu",
                "thien_hoa_loan_truy",
            ],
        ),
        (
            "huyet_nguyet_am_thuc",
            &[
                "huyet_nguyet_am_thuc",
                "nguyet_quang",
                "chu_phe_dinh_toi",
                "huyet_nguyet_am_thuc_huyet",
                "loan_kinh_co",
                "van_phat_trieu_tong",
            ],
        ),
        (
            "am_huyet_ma_chuong",
            &[
                "am_huyet_ma_chuong",
                "ngu_sac_than_chuong",
                "hao_nhien_thuan",
                "am_huyet_ma_chuong_huyet",
                "ngu_doc_trieu_tong",
                "tran_ma_phan_chung",
            ],
        ),
        (
            "huyet_nguyet_luan_liem",
            &[
                "huyet_nguyet_luan_liem",
                "tieu_canh_kiem_tran",
                "anh_dao_phong_tran",
                "kim_long_phap_tuong",
                "thien_dia_vi_ky",
                "huyet_nguyet_luan_liem_huyet",
                "cuu_doc_on_dich",
                "dai_nhat_kim_cuong",
            ],
        ),
    ];
    GROUPS
        .iter()
        .find(|(_, ids)| ids.contains(&skill))
        .map(|(root, _)| *root)
        .unwrap_or(skill)
}

fn dotpha_chieu(
    state: &Arc<AppState>,
    p: &mut OnlinePlayer,
    payload: &Value,
) -> Result<Value, String> {
    let skill = payload
        .get("skillId")
        .or_else(|| payload.get("id"))
        .and_then(Value::as_str)
        .ok_or("Thiếu chiêu thức.")?;
    let goc = dotpha_goc(skill);
    let thunder = skill == "loi_chuong";
    if !thunder {
        let def = state
            .game_data
            .get("Skills_DEFS")
            .and_then(|d| d.get(skill))
            .ok_or("Chiêu thức không tồn tại.")?;
        if def.get("kind").is_some() || !skill_is_learned(&p.save, &state.game_data, skill) {
            return Err("Chưa lĩnh ngộ chiêu thức chủ động.".into());
        }
    } else if !book_is_learned(&p.save, "bi_tich_loi_chuong")
        && !skill_is_learned(&p.save, &state.game_data, "loi_chuong")
    {
        return Err("Chưa lĩnh ngộ Lôi Chưởng.".into());
    }
    let realm = p
        .save
        .get("realm")
        .and_then(Value::as_str)
        .unwrap_or("pham_nhan");
    if !realm_at_least(realm, "truc_co_1") {
        return Err("Cần Trúc Cơ Sơ Kỳ trở lên.".into());
    }
    let current = p
        .save
        .get("flags")
        .and_then(|f| f.get("dot_pha_chieu"))
        .and_then(|d| d.get("c"))
        .and_then(|c| c.get(goc))
        .cloned()
        .unwrap_or_else(|| json!({"t":0,"h":0}));
    let tang = current
        .get("t")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(10) as usize;
    let fail_count = current
        .get("h")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(u32::MAX as u64) as u32;
    let next = tang + 1;
    let max = if realm_at_least(realm, "truc_co_3") {
        10
    } else if realm_at_least(realm, "truc_co_2") {
        8
    } else {
        6
    };
    // The public DotPhaChieu initializer explicitly caps its currently open
    // tiers at TANG_MO=6 even though its data contains ten tiers.
    if next > max.min(6) {
        return Err("Tầng chiêu thức chưa mở hoặc đã viên mãn.".into());
    }
    let tier = dotpha_tier(next).ok_or("Tầng chiêu thức không hợp lệ.")?;
    if !realm_at_least(realm, tier.realm) {
        return Err("Cảnh giới chưa đủ.".into());
    }
    let def = state
        .game_data
        .get("Skills_DEFS")
        .and_then(|d| d.get(skill));
    let multiplier = def
        .map(|d| {
            if d.get("thuongPham").and_then(Value::as_bool) == Some(true) {
                2.2
            } else if d.get("medium").and_then(Value::as_bool) == Some(true) {
                1.5
            } else {
                1.0
            }
        })
        .unwrap_or(1.0);
    let cost = (tier.lt as f64 * multiplier).round() as i64;
    for (id, q) in tier.dan {
        if bag_item_count(&p.save, id) < *q {
            return Err(format!("Thiếu {}.", id));
        }
    }
    for (id, q) in tier.binh {
        if bag_item_count(&p.save, id) < *q {
            return Err(format!("Thiếu {}.", id));
        }
    }
    if stones_of(&p.save) < cost {
        return Err("Không đủ Linh Thạch.".into());
    }
    let exp_max = state
        .game_data
        .get("REALMS")
        .and_then(Value::as_array)
        .and_then(|r| {
            r.iter()
                .find(|r| r.get("id").and_then(Value::as_str) == Some(tier.realm))
        })
        .and_then(|r| r.get("expMax"))
        .and_then(Value::as_f64)
        .unwrap_or_else(|| get_realm_stats(tier.realm).exp_max);
    let dh = (exp_max * tier.dh / 100.0).round() as i64;
    let bank = p
        .save
        .get("flags")
        .and_then(|f| f.get("kho_dao_hanh"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
        .max(0.0);
    let exp = p
        .save
        .get("exp")
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
        .max(0.0);
    if bank + exp < dh as f64 {
        return Err("Không đủ Đạo Hạnh.".into());
    }
    add_stones(&mut p.save, -cost);
    for (id, q) in tier.dan {
        remove_bag_item(&mut p.save, id, *q);
    }
    let pity = fail_count >= 5;
    let roll = rand::thread_rng().gen::<f64>();
    let success = pity || roll < tier.tl;
    let spend = if success {
        dh
    } else {
        (dh as f64 * 0.25).round() as i64
    };
    let used_bank = bank.min(spend as f64);
    let remain = spend as f64 - used_bank;
    if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
        p.save["flags"] = json!({});
    }
    let remaining_bank = ((bank - used_bank) * 100.0).round() / 100.0;
    p.save["flags"]["kho_dao_hanh"] = json!(remaining_bank);
    p.save["exp"] = json!((exp - remain).max(0.0));
    let mut state_obj = p
        .save
        .get("flags")
        .and_then(|f| f.get("dot_pha_chieu"))
        .cloned()
        .unwrap_or_else(|| json!({"c":{},"n":0}));
    if !state_obj.is_object() {
        state_obj = json!({"c":{},"n":0});
    }
    if !state_obj.get("c").map(Value::is_object).unwrap_or(false) {
        state_obj["c"] = json!({});
    }
    state_obj["c"][goc] = if success {
        json!({"t":next,"h":0})
    } else {
        json!({"t":tang,"h":fail_count.saturating_add(1)})
    };
    state_obj["n"] = json!(state_obj
        .get("n")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .saturating_add(1));
    p.save["flags"]["dot_pha_chieu"] = state_obj;
    if success {
        for (id, q) in tier.binh {
            remove_bag_item(&mut p.save, id, *q);
        }
    }
    let gia = json!({"tang":next,"lt":cost,"tl":tier.tl,"dh":dh,"dan":tier.dan,"binh":tier.binh});
    Ok(
        json!({"ok":true,"id":skill,"goc":goc,"thanh":success,"tang":if success {next}else{tang},"h":if success {0}else{fail_count.saturating_add(1)},"baoDam":pity,"gia":gia,"kho":remaining_bank,"exp":(exp-remain).max(0.0),"stones":stones_of(&p.save)}),
    )
}

fn flag_set(save: &Value, flag: &str) -> bool {
    save.get("flags")
        .and_then(|f| f.get(flag))
        .map(|v| !(v.is_null() || v == &json!(false)))
        .unwrap_or(false)
}

/// Public Inventory.daLinhNgo stores exactly 1 in flags.linhNgo[book]. Read
/// the former server marker too so existing accounts keep their learned books.
pub(crate) fn book_is_learned(save: &Value, book: &str) -> bool {
    save["flags"]["linhNgo"][book].as_u64() == Some(1)
        || save["flags"][format!("learned_{book}")].as_bool() == Some(true)
}

/// Project verified, server-owned legacy learning markers into the public
/// inventory schema. Unknown IDs and unrelated flags are left untouched.
pub(crate) fn normalize_learned_books(state: &AppState, save: &mut Value) -> bool {
    if !save.is_object() {
        return false;
    }
    let learned_skill = |id: &str| {
        save["learnedSkills"]
            .as_array()
            .is_some_and(|skills| skills.iter().any(|skill| skill.as_str() == Some(id)))
    };
    let mut books = Vec::<String>::new();
    for table in ["Skills_DEFS", "Skills_PASSIVES"] {
        let Some(defs) = state.game_data[table].as_object() else {
            continue;
        };
        for (id, def) in defs {
            let Some(book) = def["book"]
                .as_str()
                .filter(|book| state.game_data["ITEMS"][*book]["type"].as_str() == Some("bi_tich"))
            else {
                continue;
            };
            let legacy = save["flags"][format!("learned_{book}")].as_bool() == Some(true)
                || def["legacyBook"].as_str().is_some_and(|old| {
                    save["flags"][format!("learned_{old}")].as_bool() == Some(true)
                });
            if (legacy || learned_skill(id)) && save["flags"]["linhNgo"][book].as_u64() != Some(1) {
                books.push(book.to_owned());
            }
        }
    }
    // The starter thunder skill deliberately has no Skills_DEFS row.
    let thunder = "bi_tich_loi_chuong";
    if state.game_data["ITEMS"][thunder]["type"].as_str() == Some("bi_tich")
        && (save["flags"][format!("learned_{thunder}")].as_bool() == Some(true)
            || learned_skill("loi_chuong"))
        && save["flags"]["linhNgo"][thunder].as_u64() != Some(1)
    {
        books.push(thunder.to_owned());
    }
    if books.is_empty() {
        return false;
    }
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if !save["flags"]["linhNgo"].is_object() {
        save["flags"]["linhNgo"] = json!({});
    }
    for book in books {
        save["flags"]["linhNgo"][book] = json!(1);
    }
    true
}

const PASSIVE_FLAG: &str = "bi_dong_chon";
const PASSIVE_MAX: usize = 5;
const PASSIVE_ORDER: [&str; 14] = [
    "kim_quang_chao",
    "moc_xuan",
    "tu_linh",
    "ho_tam",
    "phong_hanh",
    "kiem_y",
    "bang_tam",
    "hoa_mach",
    "tho_thuan",
    "moc_sinh",
    "tinh_tam",
    "ma_khi",
    "cat_tuong",
    "thao_duoc",
];

fn passive_is_known(state: &AppState, save: &Value, id: &str) -> bool {
    let Some(def) = state.game_data["Skills_PASSIVES"].get(id) else {
        return false;
    };
    let owned = def["book"]
        .as_str()
        .is_some_and(|book| book_is_learned(save, book) || bag_item_count(save, book) > 0);
    owned
        && def["requireRealm"].as_str().is_none_or(|required| {
            realm_at_least(save["realm"].as_str().unwrap_or("pham_nhan"), required)
        })
}

/// Public Skills.passiveList: filter an explicit selection, or auto-equip the
/// first five known passives in public order when no selection array exists.
pub(crate) fn equipped_passive_skills(state: &AppState, save: &Value) -> Vec<String> {
    let explicit = save["flags"][PASSIVE_FLAG].as_array();
    let candidates: Vec<&str> = match explicit {
        Some(ids) => ids.iter().filter_map(Value::as_str).collect(),
        None => PASSIVE_ORDER.to_vec(),
    };
    let mut selected = Vec::<String>::new();
    for id in candidates {
        if selected.len() == PASSIVE_MAX {
            break;
        }
        if !selected.iter().any(|selected| selected == id) && passive_is_known(state, save, id) {
            selected.push(id.to_owned());
        }
    }
    selected
}

fn realm_at_least(realm: &str, required: &str) -> bool {
    all_realm_stats()
        .iter()
        .position(|r| r.id == realm)
        .zip(all_realm_stats().iter().position(|r| r.id == required))
        .map(|(a, b)| a >= b)
        .unwrap_or(false)
}

fn linhcan_packet(state: &AppState, save: &Value) -> Value {
    let root = save.get("linhCan").and_then(Value::as_str);
    let realm = save
        .get("realm")
        .and_then(Value::as_str)
        .unwrap_or("pham_nhan");
    let ledger = save.get("flags").and_then(|f| f.get("linh_can"));
    let tier = ledger
        .and_then(|l| l.get("t"))
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(10);
    let cap = if realm_at_least(realm, "truc_co_3") {
        10
    } else if realm_at_least(realm, "truc_co_2") {
        5
    } else {
        0
    };
    // The bundled public module deliberately has MO_THEM=false. In particular,
    // its Bồi Dưỡng rates are supplied by the original server, not this table.
    json!({"ok":true,"du":realm_at_least(realm,"truc_co_1"),"mo":false,"he":root,"t":tier,"tMax":cap,
        "h":ledger.and_then(|l|l.get("h")).and_then(Value::as_u64).unwrap_or(0),
        "n":ledger.and_then(|l|l.get("n")).and_then(Value::as_u64).unwrap_or(0),
        "an":ledger.and_then(|l|l.get("an")).filter(|a|a.is_array()).cloned().unwrap_or_else(||json!([])),
        "moMuc":{"boi":false,"caiTao":false,"song":false,"honDo":false},
        "cs":root.and_then(|he|state.game_data.get("LINH_CAN_CHI_SO").and_then(|s|s.get(he)))})
}

/// Bí tịch bán cố định (Skills.*_COST / *_BOOK phía client).
fn fixed_book(cmd: &str) -> Option<(&'static str, i64)> {
    Some(match cmd {
        "kimcuong.buy" => ("bi_tich_kim_cuong_hoa_than", 20_000),
        "kimquang.buy" => ("bi_tich_kim_quang_cu_kiem", 20_000),
        "vankiem.buy" => ("bi_tich_van_kiem_quy_tong", 30_000),
        "mabaoan.buy" => ("bi_tich_ma_bao_an", 30_000),
        "mahonphe.buy" => ("bi_tich_ma_hon_phe", 20_000),
        "xichma.buy" => ("bi_tich_xich_ma_hoa_than", 20_000),
        _ => return None,
    })
}

/// Quầy bí tịch theo Đạo (Skills.BAN_THE_TU / BAN_NHO_TU / ... phía client): (skillId, giá).
fn dao_book_price(cmd: &str, skill: &str) -> Option<i64> {
    let table: &[(&str, i64)] = match cmd {
        "thetu.mua" => &[
            ("man_tuong_phap_than", 20_000),
            ("bang_son_quyen", 20_000),
            ("cu_thach_thien_giang", 30_000),
        ],
        "nhotu.mua" => &[
            ("thanh_an_ho_the", 20_000),
            ("truc_gian_tam_tinh", 30_000),
            ("ngoc_luu_chan_am", 20_000),
            ("hoa_dia_vi_lao", 20_000),
            ("mac_truc_binh_phong", 20_000),
            ("thanh_long_ngam_nho", 20_000),
            ("son_ha_nhap_hoa_nho", 20_000),
        ],
        "huyettu.mua" => &[
            ("huyet_mau_xuyen_tam", 20_000),
            ("huyet_hai_phien_thien", 20_000),
            ("huyet_co_phe_tam", 20_000),
            ("huyet_anh_tam_cham", 20_000),
            ("huyet_ti_trien_than", 20_000),
            ("huyet_chu_phe_mach", 30_000),
            ("xich_ma_hoa_than_huyet", 20_000),
        ],
        "doctu.mua" => &[
            ("kim_thien_doc_than", 20_000),
            ("thanh_xa_tho_tin", 20_000),
            ("van_doc_chuong_vu", 20_000),
            ("thuc_kim_trung_trieu", 20_000),
            ("hu_kim_chuong", 20_000),
            ("bich_lan_phi_cham", 20_000),
            ("doan_truong_doc_trach", 30_000),
        ],
        "thientu.mua" => &[
            ("thanh_tam_chu", 20_000),
            ("bach_bat_niem_chau", 20_000),
            ("hang_ma_tich_truong", 30_000),
            ("pham_am_su_hong", 20_000),
            ("nhat_chi_thien", 20_000),
            ("phan_am_tran", 20_000),
            ("thien_hoa_loan_truy", 20_000),
        ],
        "hophoan.mua" => &[
            ("kinh_hoa_thuy_nguyet", 20_000),
            ("hong_tu_doat_menh", 20_000),
            ("mong_diep_me_tran", 30_000),
        ],
        _ => return None,
    };
    table.iter().find(|(id, _)| *id == skill).map(|(_, c)| *c)
}

/// Kiểm tra (và nếu `consume` thì trừ) vật phẩm yêu cầu của một mục BREAKTHROUGH.
fn breakthrough_items_ok(save: &mut Value, bt: &Value, consume: bool) -> Result<(), String> {
    let mut reqs: Vec<(Vec<String>, u32, String)> = Vec::new();
    if let Some(item) = bt.get("item").and_then(|v| v.as_str()) {
        let q = bt.get("qty").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
        reqs.push((vec![item.to_string()], q, item.to_string()));
    }
    if let Some(list) = bt.get("items").and_then(|v| v.as_array()) {
        for r in list {
            let q = r.get("qty").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
            let ids: Vec<String> = if let Some(id) = r.get("id").and_then(|v| v.as_str()) {
                vec![id.to_string()]
            } else {
                r.get("ids")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let label = r
                .get("name")
                .and_then(|v| v.as_str())
                .map(String::from)
                .unwrap_or_else(|| ids.join("/"));
            reqs.push((ids, q, label));
        }
    }
    for (ids, q, label) in &reqs {
        let have: u32 = ids.iter().map(|id| bag_item_count(save, id)).sum();
        if have < *q {
            return Err(format!("Thiếu {} ({}/{})", label, have, q));
        }
    }
    if consume {
        for (ids, q, _) in &reqs {
            let mut left = *q;
            for id in ids {
                let take = bag_item_count(save, id).min(left);
                if take > 0 {
                    remove_bag_item(save, id, take);
                    left -= take;
                }
                if left == 0 {
                    break;
                }
            }
        }
    }
    Ok(())
}

pub fn handle_cultivation_cmd(
    state: &Arc<AppState>,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    if !matches!(
        cmd,
        "breakthrough"
            | "linhcan.tay"
            | "dotpha.chieu"
            | "skill.select"
            | "skill.biDong"
            | "bitich.linhNgo"
            | "bitich.gacha"
            | "bitich.point"
            | "bitich.equipTask"
            | "bitich.start"
            | "bitich.finish"
            | "hon.doiDao"
            | "hon.thinhHap"
            | "hon.thinhPhien"
            | "hon.thinhHoan"
            | "hon.thinhKet"
            | "hon.thinhThu"
            | "hon.thinhChau"
            | "hon.thinhHoLo"
            | "hon.thinhNiemChau"
            | "hon.traVat"
            | "hon.tuDong"
            | "nghiep.cung"
            | "nghiep.uongDan"
            | "dao.muaDan"
            | "kimcuong.buy"
            | "kimquang.buy"
            | "vankiem.buy"
            | "mabaoan.buy"
            | "mahonphe.buy"
            | "xichma.buy"
            | "thetu.mua"
            | "nhotu.mua"
            | "huyettu.mua"
            | "doctu.mua"
            | "thientu.mua"
            | "hophoan.mua"
            | "cuuu.buy"
    ) {
        return execute_cultivation_cmd(state, p, cmd, payload);
    }

    // Existing command logic builds several ordered packets. Keep them off
    // the socket until the complete player mutation has committed.
    let (buffer_tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
    let committed = state.transact_player_state(p, |p| {
        let socket = std::mem::replace(&mut p.tx, buffer_tx);
        let result = execute_cultivation_cmd(state, p, cmd, payload)
            .unwrap_or_else(|| json!({"ok":false,"why":"Lệnh tu luyện không hợp lệ."}));
        p.tx = socket;
        let changed = result["ok"] == true;
        (result, changed)
    });
    Some(match committed {
        Ok(result) => {
            if result["ok"] == true {
                while let Ok(packet) = packets.try_recv() {
                    let _ = p.tx.send(packet);
                }
            }
            result
        }
        Err(error) => {
            tracing::error!(%error, command=cmd, published=error.published,
                "Cannot commit cultivation command");
            if error.published {
                push_player_state(p, "cultivation.persistencePending", None);
            }
            json!({"ok":false,"applied":error.published,"pending":error.published,
            "why":if error.published {
                "Thao tác tu luyện đã ghi nhận; đang đồng bộ lưu trữ. Hãy đồng bộ lại trạng thái."
            } else {
                "Chưa lưu được thao tác tu luyện; tài nguyên chưa bị tiêu. Hãy thử lại."
            }})
        }
    })
}

fn execute_cultivation_cmd(
    state: &Arc<AppState>,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    match cmd {
        "meditate" => {
            let on = payload.get("on").and_then(|v| v.as_i64()).unwrap_or(0) != 0;
            p.meditating = on;
            p.state = if on {
                "sit".to_string()
            } else {
                "idle".to_string()
            };
            Some(json!({ "ok": true }))
        }

        "breakthrough" => {
            let cur_realm = p
                .save
                .get("realm")
                .and_then(|v| v.as_str())
                .unwrap_or("pham_nhan")
                .to_string();

            let next_r = match next_realm_id(&cur_realm) {
                Some(r) => r,
                None => {
                    return Some(json!({
                        "ok": false,
                        "why": "Đã đạt cảnh giới tối đa hiện tại."
                    }));
                }
            };

            // Điều kiện đột phá theo game_data.REALMS (expMax) và BREAKTHROUGH (blocked / questStage / questFlag / vật phẩm)
            let exp_max = state
                .game_data
                .get("REALMS")
                .and_then(|r| r.as_array())
                .and_then(|a| {
                    a.iter()
                        .find(|r| r.get("id").and_then(|v| v.as_str()) == Some(cur_realm.as_str()))
                })
                .and_then(|r| r.get("expMax"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let cur_exp = p.save.get("exp").and_then(|v| v.as_i64()).unwrap_or(0);
            if exp_max > 0 && cur_exp < exp_max {
                return fail(format!("Tu vi chưa đủ ({}/{}).", cur_exp, exp_max));
            }
            if let Some(bt) = state
                .game_data
                .get("BREAKTHROUGH")
                .and_then(|b| b.get(&cur_realm))
                .cloned()
            {
                if let Some(why) = bt.get("blocked").and_then(|v| v.as_str()) {
                    return fail(why);
                }
                if let Some(qs) = bt.get("questStage").and_then(|v| v.as_i64()) {
                    let stage = p.save.get("stage").and_then(|v| v.as_i64()).unwrap_or(0);
                    if stage < qs {
                        return fail("Chưa hoàn thành nhiệm vụ cần thiết để đột phá.");
                    }
                }
                if let Some(flag) = bt.get("questFlag").and_then(|v| v.as_str()) {
                    if !flag_set(&p.save, flag) {
                        let txt = bt
                            .get("questFlagText")
                            .and_then(|v| v.as_str())
                            .unwrap_or(flag);
                        return fail(format!("Cần hoàn thành: {}.", txt));
                    }
                }
                if let Err(why) = breakthrough_items_ok(&mut p.save, &bt, false) {
                    return fail(why);
                }
                let _ = breakthrough_items_ok(&mut p.save, &bt, true);
            }

            p.save["realm"] = json!(next_r);
            p.save["exp"] = json!((cur_exp - exp_max).max(0));
            p.save["lenCanhLuc"] = json!(AppState::now_ms());

            // Awaken spiritual root automatically when reaching Luyện Khí 1 or Trúc Cơ 1 if none
            if p.save.get("linhCan").and_then(|v| v.as_str()).is_none() {
                let roots = ["kim", "moc", "thuy", "hoa", "tho", "loi", "bang", "phong"];
                let chosen = roots
                    .choose(&mut rand::thread_rng())
                    .copied()
                    .unwrap_or("kim");
                p.save["linhCan"] = json!(chosen);
            }

            let rs = get_realm_stats(&next_r);
            p.appearance["realm"] = json!(rs.name);
            p.recompute_vitals(state.game_data.get("ITEMS").unwrap_or(&json!({})));
            p.hp = p.hp_max;
            p.mp = p.mp_max;
            p.sp = p.sp_max;
            p.bp = p.bp_max;

            let lc = p.save.get("linhCan").and_then(|v| v.as_str());
            let cs_pkt = build_cs_packet(&next_r, lc);
            send_to_player(p, &cs_pkt);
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
            push_player_state(p, "breakthrough", Some("tam_kiep_len"));

            Some(json!({
                "ok": true,
                "realm": next_r,
                "toast": format!("Đột phá thành công lên {}!", rs.name)
            }))
        }

        "linhcan.xem" => {
            let lc = linhcan_packet(state, &p.save);
            Some(json!({
                "ok": true,
                "he":lc["he"],"tang":lc["t"],"lc":lc
            }))
        }

        "linhcan.boi" | "linhcan.tayCan" | "linhcan.tayChot" | "linhcan.dinhCan"
        | "linhcan.songMo" | "linhcan.songDoi" | "linhcan.honDo" | "linhcan.chonDau" => {
            fail("Phần mở rộng Linh Căn chưa được mở trong bộ luật công khai.")
        }

        "linhcan.tay" => {
            if !realm_at_least(
                p.save
                    .get("realm")
                    .and_then(Value::as_str)
                    .unwrap_or("pham_nhan"),
                "truc_co_1",
            ) || p.save.get("linhCan").and_then(Value::as_str).is_none()
            {
                return fail("Cần thức tỉnh Linh Căn ở Trúc Cơ Sơ Kỳ.");
            }
            // Uống Tẩy Linh Căn Đan: phải có đan trong túi; client đọc kết quả ở `tayLinhCan.sang`
            let dan = state
                .game_data
                .get("TAY_LINH_CAN_DAN")
                .and_then(|v| v.as_str())
                .unwrap_or("tay_linh_can_dan")
                .to_string();
            if !remove_bag_item(&mut p.save, &dan, 1) {
                return fail("Không có Tẩy Linh Căn Đan.");
            }
            let old = p
                .save
                .get("linhCan")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let roots: Vec<&str> = [
                "kim", "moc", "thuy", "hoa", "tho", "loi", "bang", "phong", "am", "quang",
            ]
            .into_iter()
            .filter(|r| *r != old)
            .collect();
            let chosen = roots
                .choose(&mut rand::thread_rng())
                .copied()
                .unwrap_or("loi");
            p.save["linhCan"] = json!(chosen);
            if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                p.save["flags"] = json!({});
            }
            if !p.save["flags"]
                .get("linh_can")
                .map(Value::is_object)
                .unwrap_or(false)
            {
                p.save["flags"]["linh_can"] = json!({ "t": 0, "h": 0, "n": 0, "an": [] });
            }
            let mut seals = p.save["flags"]["linh_can"]
                .get("an")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for he in [old.as_str(), chosen] {
                if !he.is_empty() && !seals.iter().any(|v| v.as_str() == Some(he)) {
                    seals.push(json!(he));
                }
            }
            p.save["flags"]["linh_can"]["an"] = json!(seals);
            let realm_id = p
                .save
                .get("realm")
                .and_then(|v| v.as_str())
                .unwrap_or("pham_nhan")
                .to_string();
            let cs_pkt = build_cs_packet(&realm_id, Some(chosen));
            send_to_player(p, &cs_pkt);
            push_player_state(p, "linhcan.tay", None);
            Some(json!({
                "ok": true,
                "linhCan": chosen,
                "lc":linhcan_packet(state,&p.save),
                "rut": chosen,
                "tayLinhCan": { "tu": old, "sang": chosen },
                "toast": format!("Tẩy Linh Căn thành công: hệ {}!", chosen.to_uppercase())
            }))
        }

        "dotpha.chieu" => match dotpha_chieu(state, p, payload) {
            Ok(result) => {
                push_player_state(p, "dotpha.chieu", None);
                Some(result)
            }
            Err(why) => fail(why),
        },

        "skill.select" => {
            if let Some(sid) = payload.get("skillId").and_then(|v| v.as_str()) {
                if !skill_is_learned(&p.save, &state.game_data, sid) {
                    return fail("Chưa lĩnh ngộ chiêu thức này.");
                }
                if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                    p.save["flags"] = json!({});
                }
                let mut vc = p.save["flags"]
                    .get("vong_cung")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_else(|| {
                        vec![json!("loi_chuong"), json!(null), json!(null), json!(null)]
                    });
                while vc.len() < 4 {
                    vc.push(json!(null));
                }
                if !vc.iter().any(|x| x.as_str() == Some(sid)) {
                    let placed = vc.iter_mut().skip(1).find(|x| x.is_null());
                    if let Some(slot) = placed {
                        *slot = json!(sid);
                    } else {
                        vc[1] = json!(sid);
                    }
                }
                p.save["flags"]["vong_cung"] = json!(vc);
                push_player_state(p, "skill.select", None);
            }
            Some(json!({ "ok": true }))
        }

        "skill.biDong" => {
            let sid = payload
                .get("skillId")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if state.game_data["Skills_PASSIVES"].get(sid).is_none() {
                return fail("Không có bí pháp bị động này.");
            }
            let on = match payload.get("on") {
                None => true,
                Some(Value::Bool(on)) => *on,
                Some(value) => match value.as_i64() {
                    Some(0) => false,
                    Some(1) => true,
                    None => return fail("Trạng thái bí pháp bị động không hợp lệ."),
                    Some(_) => return fail("Trạng thái bí pháp bị động không hợp lệ."),
                },
            };
            let mut selected = equipped_passive_skills(state, &p.save);
            if on {
                if !passive_is_known(state, &p.save, sid) {
                    return fail("Chưa có bí pháp bị động hoặc cảnh giới chưa đủ.");
                }
                if !selected.iter().any(|id| id == sid) {
                    if selected.len() >= PASSIVE_MAX {
                        return fail("Chỉ mang được 5 bí tịch bị động.");
                    }
                    selected.push(sid.to_owned());
                }
            } else {
                selected.retain(|id| id != sid);
            }
            if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                p.save["flags"] = json!({});
            }
            p.save["flags"][PASSIVE_FLAG] = json!(selected);
            // Retain the former marker for compatibility; the public array is
            // the authoritative selection used by the UI and future runtime.
            p.save["flags"][format!("passive_{}", sid)] = json!(on);
            push_player_state(p, "skill.biDong", None);
            Some(json!({ "ok": true, "list": selected }))
        }

        "bitich.linhNgo" => {
            let item_id = payload.get("itemId").and_then(|v| v.as_str()).unwrap_or("");
            let skill = state
                .game_data
                .get("Skills_DEFS")
                .and_then(Value::as_object)
                .and_then(|defs| {
                    defs.iter()
                        .find(|(_, def)| def.get("book").and_then(Value::as_str) == Some(item_id))
                })
                .map(|(id, _)| id.clone());
            let passive = state
                .game_data
                .get("Skills_PASSIVES")
                .and_then(Value::as_object)
                .map(|defs| {
                    defs.values()
                        .any(|d| d.get("book").and_then(Value::as_str) == Some(item_id))
                })
                .unwrap_or(false);
            let thunder = item_id == "bi_tich_loi_chuong";
            if skill.is_none() && !passive && !thunder {
                return fail("Vật phẩm không phải bí tịch hợp lệ.");
            }
            if book_is_learned(&p.save, item_id) {
                return fail("Đã lĩnh ngộ bí tịch này.");
            }
            if item_id.is_empty() || !remove_bag_item(&mut p.save, item_id, 1) {
                return fail("Không có bí tịch này trong túi.");
            }
            {
                if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                    p.save["flags"] = json!({});
                }
                p.save["flags"][format!("learned_{}", item_id)] = json!(true);
                if !p.save["flags"]["linhNgo"].is_object() {
                    p.save["flags"]["linhNgo"] = json!({});
                }
                p.save["flags"]["linhNgo"][item_id] = json!(1);
                if let Some(skill) = skill.or_else(|| thunder.then(|| "loi_chuong".to_string())) {
                    let mut learned = p
                        .save
                        .get("learnedSkills")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    if !learned.iter().any(|s| s.as_str() == Some(&skill)) {
                        learned.push(json!(skill));
                    }
                    p.save["learnedSkills"] = json!(learned);
                }
                push_player_state(p, "bitich.linhNgo", None);
            }
            Some(json!({
                "ok": true,
                "toast": "Đã lĩnh ngộ Bí Tịch!"
            }))
        }

        "bitich.gacha" => {
            // Theo Gacha.pull phía client: gói 1 hoặc gói lớn, miễn phí 1 lượt/ngày (pool.free), trùng thì hoàn Linh Thạch
            let gacha = state.game_data.get("Gacha").cloned().unwrap_or(json!({}));
            let pool_id = payload
                .get("poolId")
                .and_then(|v| v.as_str())
                .or_else(|| gacha.get("activePoolId").and_then(|v| v.as_str()))
                .unwrap_or("so_cap")
                .to_string();
            let pool = match gacha.get("POOLS").and_then(|p| p.get(&pool_id)) {
                Some(p) => p.clone(),
                None => return fail("không có tủ sách ấy"),
            };
            let n = payload.get("n").and_then(|v| v.as_i64()).unwrap_or(1);
            let bulk = pool.get("bulk").and_then(|v| v.as_i64()).unwrap_or(10);
            let cost = if n == 1 {
                pool.get("cost").and_then(|v| v.as_i64()).unwrap_or(100)
            } else if n == bulk {
                pool.get("bulkCost")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(1000)
            } else {
                return fail("không có gói rút ấy");
            };
            let rows: Vec<(String, i64)> = pool
                .get("pool")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|r| {
                            Some((
                                r.get("id")?.as_str()?.to_string(),
                                r.get("weight")?.as_i64()?,
                            ))
                        })
                        .filter(|(_, weight)| *weight > 0)
                        .collect()
                })
                .unwrap_or_default();
            let total: i64 = rows.iter().map(|r| r.1).sum();
            if total <= 0 {
                return fail("tủ sách trống");
            }
            let free_flag = gacha
                .get("FREE_FLAG")
                .and_then(|v| v.as_str())
                .unwrap_or("gacha_mien_phi")
                .to_string();
            // Gacha.ngayVN: số ngày theo giờ Việt Nam (UTC+7)
            let today = (AppState::now_ms() + 25_200_000) / 86_400_000;
            let pool_free = pool.get("free").and_then(|v| v.as_bool()).unwrap_or(false);
            let used_today = p
                .save
                .get("flags")
                .and_then(|f| f.get(&free_flag))
                .and_then(|f| f.get(&pool_id))
                .and_then(|v| v.as_i64())
                == Some(today);
            let free = n == 1 && pool_free && !used_today;
            if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                p.save["flags"] = json!({});
            }
            if free {
                if p.save["flags"]
                    .get(&free_flag)
                    .and_then(|v| v.as_object())
                    .is_none()
                {
                    p.save["flags"][free_flag.as_str()] = json!({});
                }
                p.save["flags"][free_flag.as_str()][pool_id.as_str()] = json!(today);
            } else {
                if stones_of(&p.save) < cost {
                    return fail("không đủ Linh Thạch");
                }
                add_stones(&mut p.save, -cost);
            }
            let refund_each = pool
                .get("dupRefund")
                .and_then(|v| v.as_i64())
                .or_else(|| gacha.get("DUP_REFUND").and_then(|v| v.as_i64()))
                .unwrap_or(40);
            let mut rng = rand::thread_rng();
            let mut draws = Vec::new();
            let mut refunded = 0;
            let mut best: Option<(String, i64)> = None;
            for _ in 0..n {
                let mut roll = rand::Rng::gen_range(&mut rng, 0..total);
                let mut pick = rows[0].clone();
                for r in &rows {
                    if roll < r.1 {
                        pick = r.clone();
                        break;
                    }
                    roll -= r.1;
                }
                let dup = bag_item_count(&p.save, &pick.0) > 0 || book_is_learned(&p.save, &pick.0);
                if dup {
                    refunded += refund_each;
                } else {
                    add_bag_item(&mut p.save, &pick.0, 1);
                    if p.save.get("stage").and_then(Value::as_i64) == Some(17) {
                        p.save["flags"]["rut_bi_tich_17_2"] = json!(true);
                    }
                }
                draws.push(json!({ "id": pick.0, "dup": dup, "refund": if dup { refund_each } else { 0 }, "tui": false }));
                // độ hiếm: trọng số càng nhỏ càng quý
                if best.as_ref().map(|b| pick.1 < b.1).unwrap_or(true) {
                    best = Some(pick.clone());
                }
            }
            if refunded > 0 {
                add_stones(&mut p.save, refunded);
            }
            push_player_state(p, "bitich.gacha", None);
            Some(json!({
                "ok": true,
                "draws": draws,
                "spent": if free { 0 } else { cost },
                "refunded": refunded,
                "stones": stones_of(&p.save),
                "best": best.map(|b| b.0),
                "poolId": pool_id,
                "free": free
            }))
        }

        "bitich.point" | "bitich.equipTask" | "bitich.start" | "bitich.finish" => {
            if p.save.get("stage").and_then(Value::as_i64) != Some(14)
                || !crate::systems::inventory::realm_at_least(
                    p.save
                        .get("realm")
                        .and_then(Value::as_str)
                        .unwrap_or("pham_nhan"),
                    "luyen_khi_4",
                )
            {
                return fail("Chưa đủ điều kiện làm nhiệm vụ bí tịch.");
            }
            if p.save.get("flags").and_then(Value::as_object).is_none() {
                p.save["flags"] = json!({});
            }
            if cmd == "bitich.start" {
                p.save["flags"]["bi_tich_nhan_viec"] = json!(true);
            }
            if cmd == "bitich.finish" {
                const BI_TICH_CHOICES: [&str; 11] = [
                    "bi_tich_hoa_cau",
                    "bi_tich_phong_nhan",
                    "bi_tich_bang_thau",
                    "bi_tich_dia_thich",
                    "bi_tich_so_xich_chan",
                    "bi_tich_kim_mang",
                    "bi_tich_thanh_dang",
                    "bi_tich_thuy_tien",
                    "bi_tich_loi_xa",
                    "bi_tich_ngu_kiem_thuat",
                    "bi_tich_dinh_than",
                ];
                let choice = payload
                    .get("choiceId")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if !BI_TICH_CHOICES.contains(&choice) {
                    return fail("Bí tịch không hợp lệ.");
                }
                if flag_set(&p.save, "sv_bi_tich_thuong") {
                    return fail("Đã nhận phần thưởng này.");
                }
                if !flag_set(&p.save, "bi_tich_nhan_viec")
                    || bag_item_count(&p.save, "manh_bi_tich_thuong") == 0
                    || bag_item_count(&p.save, "manh_bi_tich_ha") == 0
                {
                    return fail("Chưa tìm đủ hai mảnh bí tịch.");
                }
                remove_bag_item(&mut p.save, "manh_bi_tich_thuong", 1);
                remove_bag_item(&mut p.save, "manh_bi_tich_ha", 1);
                if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                    p.save["flags"] = json!({});
                }
                p.save["flags"]["sv_bi_tich_thuong"] = json!(true);
                p.save["flags"]["bi_tich_hoan_thanh"] = json!(true);
                add_bag_item(&mut p.save, choice, 1);
            }
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true }))
        }

        "hon.doiDao" => {
            let sang = payload
                .get("sang")
                .and_then(|v| v.as_str())
                .unwrap_or("chinh");
            if !["chinh", "ma", "the", "hop", "nho", "huyet", "doc", "thien"].contains(&sang) {
                return fail("Đạo lộ không hợp lệ.");
            }
            let now = AppState::now_ms();
            if p.save
                .get("flags")
                .and_then(|f| f.get("doiDaoLuc"))
                .and_then(Value::as_i64)
                .map(|last| now - last < 86_400_000)
                .unwrap_or(false)
            {
                return fail("Chưa hết thời gian chờ chuyển đạo.");
            }
            if !remove_bag_item(&mut p.save, "chuyen_dao_dan", 1) {
                return fail("Cần Chuyển Đạo Đan.");
            }
            if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                p.save["flags"] = json!({});
            }
            p.save["flags"]["dao"] = json!(sang);
            p.save["flags"]["doiDaoLuc"] = json!(now);
            push_player_state(p, "hon.doiDao", None);
            send_to_player(
                p,
                &json!({
                    "op": "hon",
                    "act": "dao",
                    "dao": sang
                }),
            );
            Some(json!({
                "ok": true,
                "dao": sang,
                "toast": "Đã chuyển đổi Đạo Lộ!"
            }))
        }

        "hon.thinhHap" | "hon.thinhPhien" | "hon.thinhHoan" | "hon.thinhKet" | "hon.thinhThu"
        | "hon.thinhChau" | "hon.thinhHoLo" | "hon.thinhNiemChau" => {
            let (relic_id, dao_id) = match cmd {
                "hon.thinhHap" => ("kiem_hap", "chinh"),
                "hon.thinhPhien" => ("hon_phien", "ma"),
                "hon.thinhHoan" => ("thiet_hoan", "the"),
                "hon.thinhKet" => ("hong_loan_ket", "hop"),
                "hon.thinhThu" => ("van_khuc_thu", "nho"),
                "hon.thinhChau" => ("huyet_phach_chau", "huyet"),
                "hon.thinhHoLo" => ("van_doc_ho_lo", "doc"),
                _ => ("bo_de_niem_chau", "thien"),
            };
            let realm = p
                .save
                .get("realm")
                .and_then(Value::as_str)
                .unwrap_or("pham_nhan");
            if !crate::systems::inventory::realm_at_least(realm, "truc_co_1")
                || p.save.get("stage").and_then(Value::as_i64).unwrap_or(0) < 23
            {
                return fail("Cần Trúc Cơ và hoàn thành nhiệm vụ chính.");
            }
            if let Some(relics) = state
                .world_data
                .get("ChinhDao")
                .and_then(|d| d.get("TIN_VAT_DAO"))
                .and_then(Value::as_object)
            {
                if relics
                    .values()
                    .filter_map(Value::as_str)
                    .any(|id| bag_item_count(&p.save, id) > 0)
                {
                    return fail("Đã mang tín vật đạo, cần trả tín vật trước.");
                }
            }
            if bag_item_count(&p.save, relic_id) > 0 {
                return fail("Đã có tín vật này.");
            }
            if stones_of(&p.save) < 4444 {
                return fail("Cần 4.444 Linh Thạch.");
            }
            add_stones(&mut p.save, -4444);
            add_bag_item(&mut p.save, relic_id, 1);
            if p.save.get("flags").and_then(|v| v.as_object()).is_none() {
                p.save["flags"] = json!({});
            }
            p.save["flags"]["dao"] = json!(dao_id);
            push_player_state(p, cmd, None);
            Some(json!({
                "ok": true,
                "itemId": relic_id,
                "toast": "Đã thỉnh Tín Vật Đạo!"
            }))
        }

        "hon.traVat" | "hon.tuDong" | "nghiep.cung" | "nghiep.uongDan" => {
            if cmd == "hon.traVat" {
                if let Some(relics) = state
                    .world_data
                    .get("ChinhDao")
                    .and_then(|d| d.get("TIN_VAT_DAO"))
                    .and_then(Value::as_object)
                {
                    for id in relics.values().filter_map(Value::as_str) {
                        let qty = bag_item_count(&p.save, id);
                        if qty > 0 {
                            remove_bag_item(&mut p.save, id, qty);
                        }
                    }
                }
                if let Some(flags) = p.save.get_mut("flags").and_then(Value::as_object_mut) {
                    flags.remove("dao");
                }
            } else if cmd == "nghiep.cung" || cmd == "nghiep.uongDan" {
                let reduction = if cmd == "nghiep.cung" {
                    if stones_of(&p.save) < 500 {
                        return fail("Cần 500 Linh Thạch.");
                    }
                    add_stones(&mut p.save, -500);
                    10
                } else {
                    if !remove_bag_item(&mut p.save, "tay_tam_dan", 1) {
                        return fail("Không có Tẩy Tâm Đan.");
                    }
                    100
                };
                let debt = p
                    .save
                    .get("satNghiep")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    .saturating_sub(reduction)
                    .max(0);
                p.save["satNghiep"] = json!(debt);
                if debt < 80 {
                    p.save["coDen"] = json!(false);
                }
            }
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true }))
        }

        "dao.muaDan" => {
            // ChinhDao.muaDan: Chuyển Đạo Đan, gói 1 hoặc 5, 30.000 Linh Thạch mỗi viên
            let n = payload.get("n").and_then(|v| v.as_i64()).unwrap_or(1);
            if n != 1 && n != 5 {
                return fail("Số lượng không hợp lệ.");
            }
            let cost = 30_000 * n;
            if stones_of(&p.save) < cost {
                return fail(format!("Không đủ {} Linh Thạch.", cost));
            }
            add_stones(&mut p.save, -cost);
            add_bag_item(&mut p.save, "chuyen_dao_dan", n as u32);
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true, "n": n, "cost": cost, "stones": stones_of(&p.save) }))
        }

        "kimcuong.buy" | "kimquang.buy" | "vankiem.buy" | "mabaoan.buy" | "mahonphe.buy"
        | "xichma.buy" => {
            let (book, cost) = fixed_book(cmd)?;
            if bag_item_count(&p.save, book) > 0 {
                return fail("Đã có bí tịch.");
            }
            if stones_of(&p.save) < cost {
                return fail(format!("Cần {} Linh Thạch.", cost));
            }
            add_stones(&mut p.save, -cost);
            add_bag_item(&mut p.save, book, 1);
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true, "itemId": book, "cost": cost }))
        }

        "thetu.mua" | "nhotu.mua" | "huyettu.mua" | "doctu.mua" | "thientu.mua" | "hophoan.mua" => {
            let skill = payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let cost = match dao_book_price(cmd, skill) {
                Some(c) => c,
                None => return fail("Quầy không bán món này."),
            };
            let book = match state
                .game_data
                .get("Skills_DEFS")
                .and_then(|d| d.get(skill))
                .and_then(|d| d.get("book"))
                .and_then(|v| v.as_str())
            {
                Some(b) => b.to_string(),
                None => return fail("Quầy không bán món này."),
            };
            if bag_item_count(&p.save, &book) > 0 {
                return fail("Đã có bí tịch.");
            }
            if stones_of(&p.save) < cost {
                return fail("thiếu Linh Thạch");
            }
            add_stones(&mut p.save, -cost);
            add_bag_item(&mut p.save, &book, 1);
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true, "itemId": book, "cost": cost }))
        }

        "cuuu.buy" => {
            // Formations.MA_DAO_GIA: Linh Thạch + vật phẩm, đổi lấy Ma Đạo Cửu U Trận Bàn
            let gia = state
                .game_data
                .get("Formations")
                .and_then(|f| f.get("MA_DAO_GIA"))
                .cloned()
                .unwrap_or(json!({}));
            let cost = gia
                .get("stones")
                .and_then(|v| v.as_i64())
                .unwrap_or(100_000);
            let items: Vec<(String, u32)> = gia
                .get("items")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| {
                            Some((x.get(0)?.as_str()?.to_string(), x.get(1)?.as_u64()? as u32))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if bag_item_count(&p.save, "tran_ban_ma_dao") > 0 {
                return fail("Đã có trận bàn.");
            }
            if stones_of(&p.save) < cost {
                return fail(format!("Cần {} Linh Thạch.", cost));
            }
            if let Some((id, q)) = items
                .iter()
                .find(|(id, q)| bag_item_count(&p.save, id) < *q)
            {
                return fail(format!("Thiếu {} ×{}.", id, q));
            }
            add_stones(&mut p.save, -cost);
            for (id, q) in &items {
                remove_bag_item(&mut p.save, id, *q);
            }
            add_bag_item(&mut p.save, "tran_ban_ma_dao", 1);
            push_player_state(p, cmd, None);
            Some(json!({ "ok": true, "itemId": "tran_ban_ma_dao" }))
        }

        _ => None,
    }
}

#[cfg(test)]
mod audit_tests {
    use super::*;
    use crate::state::test_support;

    fn player(state: &Arc<AppState>) -> OnlinePlayer {
        let account = state.create_or_get_guest(
            &format!("cultivation-{}", uuid::Uuid::new_v4()),
            &crate::config::ServerConfig::default(),
        );
        let mut player = test_support::player(state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id;
        player
    }

    #[test]
    fn breakthrough_sql_failure_restores_vitals_items_appearance_and_packet_sequence() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["realm"] = json!("luyen_khi_2");
        p.save["exp"] = json!(1000);
        p.save["stage"] = json!(12);
        add_bag_item(&mut p.save, "tu_khi_dan", 1);
        p.hp = 14.0;
        p.mp = 15.0;
        p.sp = 16.0;
        p.bp = 17.0;
        let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let before = p.clone();
        let account_before = state.accounts.get(&p.user_id).unwrap().save.clone();
        test_support::fail_writes(&state, true);
        let failed = handle_cultivation_cmd(&state, &mut p, "breakthrough", &json!({})).unwrap();
        assert_eq!(failed["ok"], false);
        assert_eq!(failed["applied"], false);
        assert_eq!(p.persisted_save(), before.persisted_save());
        assert_eq!(p.appearance, before.appearance);
        assert_eq!(
            (p.hp_max, p.mp_max, p.sp_max, p.bp_max, p.atk, p.skill_power),
            (
                before.hp_max,
                before.mp_max,
                before.sp_max,
                before.bp_max,
                before.atk,
                before.skill_power
            )
        );
        assert_eq!(p.state_q, before.state_q);
        assert_eq!(state.accounts.get(&p.user_id).unwrap().save, account_before);
        assert!(
            packets.try_recv().is_err(),
            "failed breakthrough must publish no packets"
        );

        test_support::fail_writes(&state, false);
        let success = handle_cultivation_cmd(&state, &mut p, "breakthrough", &json!({})).unwrap();
        assert_eq!(success["ok"], true);
        assert_eq!(p.save["realm"], "luyen_khi_3");
        assert_eq!(bag_item_count(&p.save, "tu_khi_dan"), 0);
        assert_eq!(p.state_q, before.state_q + 1);
        for op in ["cs", "you", "state"] {
            let packet: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
            assert_eq!(packet["op"], op);
        }
        assert!(packets.try_recv().is_err());
        let restarted = test_support::restart(&state);
        let saved = restarted.accounts.get(&p.user_id).unwrap();
        assert_eq!(saved.save, p.persisted_save());
        assert_eq!(saved.appearance, p.appearance);
    }

    #[test]
    fn cultivation_sql_failure_never_spends_grants_or_announces_and_can_retry() {
        let mut state = test_support::state();
        Arc::get_mut(&mut state).unwrap().game_data["Gacha"]["POOLS"]["durable_fixture"] = json!({
            "cost":100,"free":true,"pool":[{"id":"bi_tich_phong_nhan","weight":1}]
        });
        for (cmd, payload) in [
            ("linhcan.tay", json!({})),
            ("bitich.linhNgo", json!({"itemId":"bi_tich_hoa_cau"})),
            ("bitich.gacha", json!({"poolId":"durable_fixture","n":1})),
            ("dotpha.chieu", json!({"id":"hoa_cau"})),
            ("bitich.finish", json!({"choiceId":"bi_tich_hoa_cau"})),
            ("hon.doiDao", json!({"sang":"ma"})),
            ("nghiep.uongDan", json!({})),
            ("dao.muaDan", json!({"n":1})),
        ] {
            let mut p = player(&state);
            p.save["realm"] = json!("truc_co_1");
            p.save["exp"] = json!(1000);
            p.save["stage"] = json!(14);
            p.save["stones"] = json!(100_000);
            p.save["linhCan"] = json!("kim");
            p.save["satNghiep"] = json!(200);
            p.save["learnedSkills"] = if cmd == "bitich.linhNgo" {
                json!([])
            } else {
                json!(["hoa_cau"])
            };
            p.save["flags"] = json!({"bi_tich_nhan_viec":true});
            p.save["bag"] = json!({
                "tay_linh_can_dan":1,"bi_tich_hoa_cau":1,"chuyen_dao_dan":1,"tay_tam_dan":1,
                "manh_bi_tich_thuong":1,"manh_bi_tich_ha":1,
                "truc_co_thao":3,"dia_linh_qua":3,"co_bich_moc":3,"linh_ngu":3
            });
            let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
            p.tx = tx;
            let before = p.clone();
            let account_before = state.accounts.get(&p.user_id).unwrap().save.clone();
            test_support::fail_writes(&state, true);
            let failed = handle_cultivation_cmd(&state, &mut p, cmd, &payload).unwrap();
            assert_eq!(failed["ok"], false, "{cmd}");
            assert_eq!(failed["applied"], false, "{cmd}");
            assert_eq!(p.persisted_save(), before.persisted_save(), "{cmd}");
            assert_eq!(p.appearance, before.appearance, "{cmd}");
            assert_eq!(p.state_q, before.state_q, "{cmd}");
            assert_eq!(
                state.accounts.get(&p.user_id).unwrap().save,
                account_before,
                "{cmd}"
            );
            assert!(packets.try_recv().is_err(), "{cmd}");

            test_support::fail_writes(&state, false);
            let success = handle_cultivation_cmd(&state, &mut p, cmd, &payload).unwrap();
            assert_eq!(success["ok"], true, "{cmd}: {success}");
            assert!(packets.try_recv().is_ok(), "{cmd}");
            let restarted = test_support::restart(&state);
            assert_eq!(
                restarted.accounts.get(&p.user_id).unwrap().save,
                p.persisted_save(),
                "{cmd}"
            );
        }
    }

    #[test]
    fn read_only_and_unhandled_commands_do_not_require_a_storage_write() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        test_support::fail_writes(&state, true);
        assert!(handle_cultivation_cmd(&state, &mut p, "item.sell", &json!({})).is_none());
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "linhcan.xem", &json!({})).unwrap()["ok"],
            true
        );
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "meditate", &json!({"on":1})).unwrap()["ok"],
            true
        );
        assert!(p.meditating);
    }

    #[test]
    fn skill_selection_learning_and_reward_require_authoritative_ownership() {
        let state = test_support::state();
        let mut p = player(&state);
        for (cmd, payload) in [
            ("skill.select", json!({"skillId":"van_kiem_quy_tong"})),
            ("skill.biDong", json!({"skillId":"made_up"})),
            ("bitich.linhNgo", json!({"itemId":"tay_ue_thao"})),
            ("bitich.finish", json!({"choiceId":"bi_tich_hoa_cau"})),
            ("hon.doiDao", json!({"sang":"chinh"})),
            ("hon.thinhHap", json!({})),
        ] {
            let before = p.save.clone();
            assert_eq!(
                handle_cultivation_cmd(&state, &mut p, cmd, &payload).unwrap()["ok"],
                false,
                "{}",
                cmd
            );
            assert_eq!(
                p.save, before,
                "failed command {} must not grant or consume",
                cmd
            );
        }
    }

    #[test]
    fn legacy_book_normalization_backfills_verified_books_without_touching_unknown_data() {
        let state = test_support::state();
        let mut save = json!({
            "bag":{"thiet_kiem":2},
            "learnedSkills":["phong_nhan","loi_chuong","unknown_skill",7],
            "flags":{
                "unrelated":{"keep":true},
                "learned_bi_tich_hoa_cau":true,
                "learned_bi_tich_ho_tam":true,
                "learned_hoa_kim_thuong":true,
                "learned_bi_tich_bang_thau":"true",
                "learned_unknown_book":true,
                "linhNgo":{"unknown_book":9,"bi_tich_hoa_cau":0,"bi_tich_dia_thich":1}
            }
        });
        let before = save.clone();
        assert!(normalize_learned_books(&state, &mut save));
        for book in [
            "bi_tich_hoa_cau",
            "bi_tich_ho_tam",
            "bi_tich_phong_nhan",
            "bi_tich_loi_chuong",
            "bi_tich_kim_thuong_giang_the",
            "bi_tich_dia_thich",
        ] {
            assert_eq!(save["flags"]["linhNgo"][book], 1, "{book}");
        }
        assert_eq!(save["flags"]["linhNgo"]["unknown_book"], 9);
        assert!(save["flags"]["linhNgo"].get("unknown_skill").is_none());
        assert!(save["flags"]["linhNgo"].get("bi_tich_bang_thau").is_none());
        assert_eq!(save["bag"], before["bag"]);
        assert_eq!(save["learnedSkills"], before["learnedSkills"]);
        assert_eq!(save["flags"]["unrelated"], before["flags"]["unrelated"]);
        for marker in [
            "learned_bi_tich_hoa_cau",
            "learned_hoa_kim_thuong",
            "learned_unknown_book",
        ] {
            assert_eq!(save["flags"][marker], before["flags"][marker]);
        }
        let normalized = save.clone();
        assert!(!normalize_learned_books(&state, &mut save));
        assert_eq!(save, normalized);
    }

    #[test]
    fn legacy_book_normalization_never_infers_unknown_or_unlearned_books() {
        let state = test_support::state();
        for marker in [json!(false), json!(1), json!("true"), Value::Null] {
            let mut save = json!({
                "bag":{"bi_tich_hoa_cau":3},
                "learnedSkills":["unknown_skill","tay_ue_thao"],
                "flags":{
                    "learned_bi_tich_hoa_cau":marker,
                    "learned_tay_ue_thao":true,
                    "learned_unknown_book":true,
                    "linhNgo":{"unknown_book":true}
                }
            });
            let before = save.clone();
            assert!(!normalize_learned_books(&state, &mut save));
            assert_eq!(save, before);
        }
        let mut empty = Value::Null;
        assert!(!normalize_learned_books(&state, &mut empty));
        let mut save = json!({"learnedSkills":["hoa_cau"],"flags":null});
        assert!(normalize_learned_books(&state, &mut save));
        assert_eq!(save["flags"]["linhNgo"]["bi_tich_hoa_cau"], 1);
    }

    #[test]
    fn passive_wire_selection_matches_public_order_cap_and_boolean_off() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["realm"] = json!("truc_co_1");
        p.save["bag"] = json!({});
        p.save["flags"] = json!({"linhNgo":{}});
        for sid in PASSIVE_ORDER {
            let book = state.game_data["Skills_PASSIVES"][sid]["book"]
                .as_str()
                .unwrap();
            p.save["flags"]["linhNgo"][book] = json!(1);
        }
        assert_eq!(equipped_passive_skills(&state, &p.save), PASSIVE_ORDER[..5]);
        let before = p.save.clone();
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "skill.biDong",
                &json!({"skillId":"kiem_y","on":1})
            )
            .unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
        let off = handle_cultivation_cmd(
            &state,
            &mut p,
            "skill.biDong",
            &json!({"skillId":"moc_xuan","on":false}),
        )
        .unwrap();
        assert_eq!(off["ok"], true);
        assert_eq!(
            off["list"],
            json!(["kim_quang_chao", "tu_linh", "ho_tam", "phong_hanh"])
        );
        assert_eq!(p.save["flags"][PASSIVE_FLAG], off["list"]);
        assert_eq!(p.save["flags"]["passive_moc_xuan"], false);
        let on = handle_cultivation_cmd(
            &state,
            &mut p,
            "skill.biDong",
            &json!({"skillId":"kiem_y","on":true}),
        )
        .unwrap();
        assert_eq!(
            on["list"],
            json!([
                "kim_quang_chao",
                "tu_linh",
                "ho_tam",
                "phong_hanh",
                "kiem_y"
            ])
        );
        let before = p.save.clone();
        let repeat = handle_cultivation_cmd(
            &state,
            &mut p,
            "skill.biDong",
            &json!({"skillId":"kiem_y","on":1}),
        )
        .unwrap();
        assert_eq!(repeat, on);
        assert_eq!(p.save, before);
        let off = handle_cultivation_cmd(
            &state,
            &mut p,
            "skill.biDong",
            &json!({"skillId":"kiem_y","on":0}),
        )
        .unwrap();
        assert_eq!(off["list"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn passive_wire_uses_public_bag_or_learning_and_realm_gates_without_failed_mutations() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["realm"] = json!("luyen_khi_1");
        p.save["bag"] = json!({"bi_tich_moc_xuan":1,"bi_tich_ho_tam":1});
        p.save["flags"] = json!({PASSIVE_FLAG:[]});
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "skill.biDong",
                &json!({"skillId":"moc_xuan","on":1})
            )
            .unwrap()["list"],
            json!(["moc_xuan"])
        );
        let before = p.save.clone();
        for payload in [
            json!({"skillId":"ho_tam","on":1}),
            json!({"skillId":"kim_quang_chao","on":1}),
            json!({"skillId":"unknown","on":0}),
            json!({"skillId":"moc_xuan","on":"false"}),
            json!({"skillId":"moc_xuan","on":2}),
        ] {
            assert_eq!(
                handle_cultivation_cmd(&state, &mut p, "skill.biDong", &payload).unwrap()["ok"],
                false,
                "{payload}"
            );
            assert_eq!(p.save, before);
        }
        p.save["bag"] = json!({});
        // Removing a passive remains possible after selling its unlearned book.
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "skill.biDong",
                &json!({"skillId":"moc_xuan","on":false})
            )
            .unwrap()["list"],
            json!([])
        );
        p.save["realm"] = json!("truc_co_1");
        p.save["flags"]["linhNgo"] = json!({"bi_tich_ho_tam":1});
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "skill.biDong",
                &json!({"skillId":"ho_tam","on":true})
            )
            .unwrap()["list"],
            json!(["ho_tam"])
        );
        p.save["realm"] = json!("luyen_khi_1");
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "skill.biDong",
                &json!({"skillId":"ho_tam","on":false})
            )
            .unwrap()["list"],
            json!([])
        );
    }

    #[test]
    fn explicit_passive_selection_filters_duplicates_unknown_locked_and_unowned_entries() {
        let state = test_support::state();
        let save = json!({
            "realm":"luyen_khi_1", "bag":{"bi_tich_moc_xuan":1},
            "flags":{
                "linhNgo":{"bi_tich_kim_quang_chao":1,"bi_tich_ho_tam":1},
                PASSIVE_FLAG:["unknown","moc_xuan","moc_xuan","ho_tam",false,"kim_quang_chao","tu_linh"]
            }
        });
        assert_eq!(
            equipped_passive_skills(&state, &save),
            ["moc_xuan", "kim_quang_chao"]
        );
        let save =
            json!({"realm":"truc_co_1","bag":{"bi_tich_moc_xuan":1},"flags":{PASSIVE_FLAG:[]}});
        assert!(equipped_passive_skills(&state, &save).is_empty());
    }

    #[test]
    fn learning_a_real_book_consumes_once_and_unlocks_skill() {
        let state = test_support::state();
        let mut p = player(&state);
        add_bag_item(&mut p.save, "bi_tich_hoa_cau", 2);
        p.save["flags"]["linhNgo"] = json!({"bi_tich_phong_nhan":1});
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "bitich.linhNgo",
                &json!({"itemId":"bi_tich_hoa_cau"})
            )
            .unwrap()["ok"],
            true
        );
        assert!(skill_is_learned(&p.save, &state.game_data, "hoa_cau"));
        assert_eq!(bag_item_count(&p.save, "bi_tich_hoa_cau"), 1);
        assert_eq!(p.save["flags"]["linhNgo"]["bi_tich_hoa_cau"], 1);
        assert_eq!(p.save["flags"]["linhNgo"]["bi_tich_phong_nhan"], 1);
        assert_eq!(p.save["flags"]["learned_bi_tich_hoa_cau"], true);
        let before = p.save.clone();
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "bitich.linhNgo",
                &json!({"itemId":"bi_tich_hoa_cau"})
            )
            .unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
    }

    #[test]
    fn canonical_and_legacy_learned_books_reject_repeat_learning_without_consumption() {
        let state = test_support::state();
        for canonical in [true, false] {
            for (book, skill) in [
                ("bi_tich_hoa_cau", Some("hoa_cau")),
                ("bi_tich_ho_tam", None),
                ("bi_tich_loi_chuong", Some("loi_chuong")),
            ] {
                let mut p = player(&state);
                p.save["realm"] = json!("truc_co_1");
                p.save["learnedSkills"] = json!([]);
                p.save["bag"] = json!({});
                p.save["bag"][book] = json!(2);
                p.save["flags"] = json!({});
                if canonical {
                    p.save["flags"]["linhNgo"] = json!({});
                    p.save["flags"]["linhNgo"][book] = json!(1);
                } else {
                    p.save["flags"][format!("learned_{book}")] = json!(true);
                }
                let before = p.save.clone();
                let result = handle_cultivation_cmd(
                    &state,
                    &mut p,
                    "bitich.linhNgo",
                    &json!({"itemId":book}),
                )
                .unwrap();
                assert_eq!(result["ok"], false, "{book}, canonical={canonical}");
                assert_eq!(p.save, before, "{book}, canonical={canonical}");
                if let Some(skill) = skill {
                    assert!(skill_is_learned(&p.save, &state.game_data, skill));
                    assert_eq!(
                        handle_cultivation_cmd(
                            &state,
                            &mut p,
                            "skill.select",
                            &json!({"skillId":skill})
                        )
                        .unwrap()["ok"],
                        true
                    );
                    assert!(p.save["flags"]["vong_cung"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|slot| slot.as_str() == Some(skill)));
                } else {
                    assert_eq!(
                        handle_cultivation_cmd(
                            &state,
                            &mut p,
                            "skill.biDong",
                            &json!({"skillId":"ho_tam","on":1})
                        )
                        .unwrap()["ok"],
                        true
                    );
                    assert_eq!(p.save["flags"]["passive_ho_tam"], true);
                }
                assert_eq!(bag_item_count(&p.save, book), 2);
            }
        }
    }

    #[test]
    fn passive_learning_writes_both_markers_and_canonical_gate_requires_exact_one() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["bag"]["bi_tich_ho_tam"] = json!(1);
        assert_eq!(
            handle_cultivation_cmd(
                &state,
                &mut p,
                "bitich.linhNgo",
                &json!({"itemId":"bi_tich_ho_tam"})
            )
            .unwrap()["ok"],
            true
        );
        assert_eq!(p.save["flags"]["linhNgo"]["bi_tich_ho_tam"], 1);
        assert_eq!(p.save["flags"]["learned_bi_tich_ho_tam"], true);
        assert_eq!(bag_item_count(&p.save, "bi_tich_ho_tam"), 0);
        for invalid in [
            json!(0),
            json!(2),
            json!(false),
            json!(true),
            json!("1"),
            Value::Null,
        ] {
            p.save["flags"] = json!({"linhNgo":{"bi_tich_ho_tam":invalid}});
            let before = p.save.clone();
            assert_eq!(
                handle_cultivation_cmd(
                    &state,
                    &mut p,
                    "skill.biDong",
                    &json!({"skillId":"ho_tam"})
                )
                .unwrap()["ok"],
                false
            );
            assert_eq!(p.save, before);
        }
    }

    #[test]
    fn gacha_refunds_books_already_learned_in_canonical_or_legacy_save() {
        let mut state = test_support::state();
        // One real public book makes the duplicate branch deterministic.
        Arc::get_mut(&mut state).unwrap().game_data["Gacha"]["POOLS"]["learned_fixture"] = json!({
            "cost":100,"dupRefund":40,"free":false,
            "pool":[{"id":"bi_tich_hoa_cau","weight":1}]
        });
        for canonical in [true, false] {
            let mut p = player(&state);
            p.save["bag"] = json!({});
            p.save["stones"] = json!(500);
            p.save["flags"] = if canonical {
                json!({"linhNgo":{"bi_tich_hoa_cau":1}})
            } else {
                json!({"learned_bi_tich_hoa_cau":true})
            };
            let result = handle_cultivation_cmd(
                &state,
                &mut p,
                "bitich.gacha",
                &json!({"poolId":"learned_fixture","n":1}),
            )
            .unwrap();
            assert_eq!(result["ok"], true);
            assert_eq!(result["draws"][0]["dup"], true);
            assert_eq!(result["draws"][0]["refund"], 40);
            assert_eq!(result["refunded"], 40);
            assert_eq!(p.save["stones"], 440);
            assert_eq!(bag_item_count(&p.save, "bi_tich_hoa_cau"), 0);
        }
    }

    #[test]
    fn sect_relics_are_paid_and_cannot_be_repeated() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["realm"] = json!("truc_co_1");
        p.save["stage"] = json!(26);
        p.save["stones"] = json!(5000);
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "hon.thinhHap", &json!({})).unwrap()["ok"],
            true
        );
        assert_eq!(p.save["stones"], 556);
        assert_eq!(bag_item_count(&p.save, "kiem_hap"), 1);
        let before = p.save.clone();
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "hon.thinhHap", &json!({})).unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
    }

    #[test]
    fn karma_reduction_requires_money_or_consumable_and_uses_original_amounts() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["satNghiep"] = json!(250);
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "nghiep.uongDan", &json!({})).unwrap()["ok"],
            false
        );
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "nghiep.cung", &json!({})).unwrap()["ok"],
            true
        );
        assert_eq!(p.save["satNghiep"], 240);
        assert_eq!(p.save["stones"], 0);
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "nghiep.cung", &json!({})).unwrap()["ok"],
            false
        );
    }

    #[test]
    fn dotpha_rejects_invalid_skill_without_any_cost() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["realm"] = json!("truc_co_1");
        p.save["stones"] = json!(5000);
        let before = p.save.clone();
        let result =
            handle_cultivation_cmd(&state, &mut p, "dotpha.chieu", &json!({"id":"not_a_skill"}))
                .unwrap();
        assert_eq!(result["ok"], false);
        assert_eq!(p.save, before);
    }

    #[test]
    fn dotpha_consumes_exact_cost_and_records_successful_level() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["realm"] = json!("truc_co_1");
        p.save["stones"] = json!(5000);
        p.save["exp"] = json!(1000);
        p.save["learnedSkills"] = json!(["hoa_cau"]);
        for (id, qty) in [
            ("truc_co_thao", 3),
            ("dia_linh_qua", 3),
            ("co_bich_moc", 3),
            ("linh_ngu", 3),
        ] {
            add_bag_item(&mut p.save, id, qty);
        }
        let result = dotpha_chieu(&state, &mut p, &json!({"id":"hoa_cau"})).unwrap();
        assert_eq!(result["ok"], true);
        // Stage 1 is guaranteed, independent of the random stream.
        assert_eq!(result["thanh"], true);
        assert_eq!(result["tang"], 1);
        assert_eq!(p.save["stones"], 4500);
        assert_eq!(p.save["flags"]["dot_pha_chieu"]["c"]["hoa_cau"]["t"], 1);
        assert_eq!(bag_item_count(&p.save, "truc_co_thao"), 0);
    }

    #[test]
    fn dotpha_preserves_fractional_dao_hanh_and_respects_public_open_tier() {
        let state = test_support::state();
        let mut p = player(&state);
        p.save["realm"] = json!("truc_co_3");
        p.save["stones"] = json!(999999);
        p.save["exp"] = json!(1000.75);
        p.save["flags"]["kho_dao_hanh"] = json!(1.25);
        p.save["learnedSkills"] = json!(["hoa_cau"]);
        for (id, qty) in DP_A {
            add_bag_item(&mut p.save, id, qty);
        }
        let result = dotpha_chieu(&state, &mut p, &json!({"id":"hoa_cau"})).unwrap();
        let cost = result["gia"]["dh"].as_f64().unwrap();
        assert_eq!(p.save["exp"].as_f64().unwrap(), 1002.0 - cost);
        assert_eq!(p.save["flags"]["kho_dao_hanh"].as_f64(), Some(0.0));
        p.save["flags"]["dot_pha_chieu"]["c"]["hoa_cau"] = json!({"t":6,"h":5});
        let before = p.save.clone();
        assert!(dotpha_chieu(&state, &mut p, &json!({"id":"hoa_cau"})).is_err());
        assert_eq!(p.save, before);
    }

    #[test]
    fn linhcan_state_uses_nested_ui_contract_and_only_rolls_after_awakening() {
        let state = test_support::state();
        let mut p = player(&state);
        let packet = handle_cultivation_cmd(&state, &mut p, "linhcan.xem", &json!({})).unwrap();
        assert_eq!(packet["lc"]["du"], false);
        assert_eq!(packet["lc"]["he"], Value::Null);
        assert_eq!(packet["lc"]["t"], 0);
        assert_eq!(packet["lc"]["mo"], false);
        add_bag_item(&mut p.save, "tay_linh_can_dan", 1);
        let before = p.save.clone();
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "linhcan.tay", &json!({})).unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
        p.save["realm"] = json!("truc_co_1");
        p.save["linhCan"] = json!("kim");
        p.save["flags"]["linh_can"] = json!({"t":3,"h":2,"an":["kim"]});
        let rolled = handle_cultivation_cmd(&state, &mut p, "linhcan.tay", &json!({})).unwrap();
        assert_eq!(rolled["ok"], true);
        assert_ne!(rolled["lc"]["he"], "kim");
        assert_eq!(rolled["lc"]["t"], 3);
        assert_eq!(bag_item_count(&p.save, "tay_linh_can_dan"), 0);
        let before = p.save.clone();
        assert_eq!(
            handle_cultivation_cmd(&state, &mut p, "linhcan.boi", &json!({})).unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
}
