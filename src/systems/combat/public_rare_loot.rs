//! Natural, non-ranked boss loot recovered from public Loot.rollKill (module25)
//! and PhapBao.rollDrop (module30) in 02_items_skills_and_quests.js.
//! Numeric public chances stay fixed. Named private chances use LootRates,
//! then LocalRules.bossLoot, then explicit LOCAL defaults (see docs).
//! This pure planner never grants items or publishes packets: the existing
//! authoritative death CombatDraft owns ground loot and its commit boundary.
use serde_json::Value;

const MAX_QUANTITY: u32 = 1000;
const CLOTHING: [&str; 3] = ["tuyet_son_kiem_y", "man_ho_tu_y", "than_kiem_y"];
const PHAP_BAO: [&str; 14] = [
    "thanh_lam_dao_bao",
    "tong_ngoc_y",
    "bach_nguyet_hong_lien",
    "van_lo_lao_ma_bao",
    "man_ho_tu_bao",
    "ma_vuong_bao",
    "bach_kim_an_dien_bao",
    "huyen_cot_y",
    "vuong_lam_y",
    "nam_tu_y",
    "hoat_tu_y",
    "chi_ton_kiem_y",
    "thien_luan_kiem_y",
    "lan_thanh_y",
];
const BOOKS: [(&str, f64); 11] = [
    ("bi_tich_phi_long_tai_thien", 0.02),
    ("bi_tich_cuu_u_ma_trao", 0.02),
    ("bi_tich_ma_hon_phe", 0.1),
    ("bi_tich_nguyet_quang", 0.005),
    ("bi_tich_kim_quang_cu_kiem", 0.1),
    ("bi_tich_ngu_sac_than_chuong", 0.005),
    ("bi_tich_loi_thuong_quan_dia", 0.01),
    ("bi_tich_ngu_loi_thuong_vu", 0.005),
    ("bi_tich_huyet_nguyet_am_thuc", 0.005),
    ("bi_tich_am_huyet_ma_chuong", 0.005),
    ("bi_tich_ngu_hoa_thuong_vu", 0.005),
];
const LEOPARD_WEAPONS: [(&str, &str); 3] = [
    ("hoang_loi_thuong", "MA_BAO_HOANG_LOI_THUONG_CHANCE"),
    ("bang_linh_kiem", "MA_BAO_BANG_LINH_KIEM_CHANCE"),
    ("hac_vu_ma_phien", "MA_BAO_HAC_VU_CHANCE"),
];
const SPIDER_WEAPONS: [(&str, &str); 5] = [
    ("hoa_kim_thuong", "NHEN_HOA_KIM_THUONG_CHANCE"),
    ("hoang_loi_thuong", "NHEN_HOANG_LOI_THUONG_CHANCE"),
    ("bang_linh_kiem", "NHEN_BANG_LINH_KIEM_CHANCE"),
    ("thanh_tieu_ngoc_cam", "NHEN_THANH_TIEU_CHANCE"),
    ("hac_vu_ma_phien", "NHEN_HAC_VU_CHANCE"),
];

fn valid_rate(n: &f64) -> bool {
    n.is_finite() && (0.0..=1.0).contains(n)
}
fn private_rate(game: &Value, key: &str) -> f64 {
    game["LootRates"][key]
        .as_f64()
        .filter(valid_rate)
        .or_else(|| {
            game["LocalRules"]["bossLoot"][key]
                .as_f64()
                .filter(valid_rate)
        })
        .unwrap_or(if key == "XICH_LONG_GIAP_CHANCE" {
            0.01
        } else {
            0.001
        })
}
fn known(game: &Value, item: &str) -> bool {
    game["ITEMS"].get(item).is_some_and(Value::is_object)
}
fn sample(roll: &mut impl FnMut() -> f64) -> Option<f64> {
    let n = roll();
    (n.is_finite() && (0.0..1.0).contains(&n)).then_some(n)
}
fn chance(rate: f64, roll: &mut impl FnMut() -> f64) -> bool {
    sample(roll).is_some_and(|n| n < rate)
}
fn trial(raw: &mut Vec<String>, item: &str, rate: f64, roll: &mut impl FnMut() -> f64) {
    if chance(rate, roll) {
        raw.push(item.to_owned());
    }
}
fn phap_bao(game: &Value, gender: &str, roll: &mut impl FnMut() -> f64) -> Option<String> {
    // Module30 filters the shop by catalog presence and gender BEFORE drawing.
    let choices: Vec<_> = PHAP_BAO
        .iter()
        .copied()
        .filter(|id| {
            known(game, id)
                && game["ITEMS"][*id]["requireGender"]
                    .as_str()
                    .is_none_or(|g| g == gender)
        })
        .collect();
    if choices.is_empty() {
        let fallback = if gender == "female" {
            "bach_nguyet_hong_lien"
        } else {
            "van_lo_lao_ma_bao"
        };
        return known(game, fallback).then(|| fallback.to_owned());
    }
    let n = sample(roll)?;
    Some(choices[(n * choices.len() as f64) as usize].to_owned())
}

/// Compatibility entrypoint with the public context/default-gender convention.
/// The live death adapter should use drops_for_gender with its killer's server
/// appearance, avoiding a catalog clone to inject player-specific context.
pub(super) fn drops(
    game: &Value,
    kind: &str,
    natural: bool,
    multiplier: f64,
    roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    let gender = game["Progress"]["gender"]
        .as_str()
        .or_else(|| game["DEFAULT_CHARACTER"]["gender"].as_str())
        .unwrap_or("male");
    drops_for_gender(game, gender, kind, natural, multiplier, roll)
}

pub(super) fn drops_for_gender(
    game: &Value,
    gender: &str,
    kind: &str,
    natural: bool,
    multiplier: f64,
    mut roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    if !natural || !multiplier.is_finite() || multiplier <= 0. {
        return Vec::new();
    }
    let mut raw = Vec::<String>::new();
    match kind {
        "than_thu_xich_long" => {
            // One public draw: armor and dragon blood are mutually exclusive.
            let armor = private_rate(game, "XICH_LONG_GIAP_CHANCE");
            if let Some(n) = sample(&mut roll) {
                if n < armor {
                    raw.push("hoang_lan_giap".into());
                } else if n < armor + 0.2 {
                    raw.push("xich_long_huyet".into());
                }
            }
            if chance(0.005, &mut roll) {
                if let Some(item) = phap_bao(game, gender, &mut roll) {
                    raw.push(item);
                }
            }
        }
        "linh_ho_tran_son" => {
            if chance(0.01, &mut roll) {
                if let Some(item) = phap_bao(game, gender, &mut roll) {
                    raw.push(item);
                }
            }
            trial(
                &mut raw,
                "ngua_hac_tho",
                private_rate(game, "LINH_HO_HAC_THO_CHANCE"),
                &mut roll,
            );
        }
        "song_duc_ma_bao" => {
            trial(&mut raw, "quan_dui", 0.05, &mut roll);
            if chance(0.05, &mut roll) {
                if let Some(n) = sample(&mut roll) {
                    raw.push(CLOTHING[(n * CLOTHING.len() as f64) as usize].into());
                }
            }
            trial(&mut raw, "thanh_tam_y", 0.01, &mut roll);
            for (item, rate) in BOOKS {
                trial(&mut raw, item, rate, &mut roll);
            }
            for (item, key) in LEOPARD_WEAPONS {
                trial(&mut raw, item, private_rate(game, key), &mut roll);
            }
        }
        "nhen_bach_ngoc" => {
            for (item, key) in SPIDER_WEAPONS {
                trial(&mut raw, item, private_rate(game, key), &mut roll);
            }
        }
        _ => return Vec::new(),
    }
    // Preserve the base source's branch/RNG order, including at missing item
    // catalog entries. Local quantity scaling happens only after all base rolls.
    let multiplier = multiplier.min(f64::from(MAX_QUANTITY));
    let whole = multiplier.floor() as u32;
    let fraction = multiplier.fract();
    let mut result = Vec::<(String, u32)>::new();
    for item in raw {
        let qty = whole + u32::from(fraction > 0. && chance(fraction, &mut roll));
        if qty == 0 || !known(game, &item) {
            continue;
        }
        if let Some((_, n)) = result.iter_mut().find(|(id, _)| *id == item) {
            *n = n.saturating_add(qty).min(MAX_QUANTITY);
        } else {
            result.push((item, qty));
        }
    }
    result
}

#[cfg(test)]
#[path = "public_rare_loot_tests.rs"]
mod tests;
