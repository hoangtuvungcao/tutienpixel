//! Missing quest-material drops from the public Pixel `Loot.rollKill` rules.
//!
//! Source: frontend/src/engine/02_items_skills_and_quests.js, module 25.
//! Tiger fangs, the active cave key and missing password papers are guarantees. The public
//! client names NGUU_SUNG_CHANCE, MATERIAL_DROP_CHANCE, YEU_COT_DROP_RATE, and ORE[kind], but
//! deliberately omits their values. Supplied LootRates take precedence;
//! otherwise LocalRules.questLoot provides explicit local rate overrides.
//! The 0.5 fallback for those private rates is local policy, not public parity.
//! Variant scales, plates and pills belong to state::enemy_variants instead.
use serde_json::Value;

const LOCAL_PRIVATE_RATE: f64 = 0.5;
const CAVE_KEY: &str = "thach_giap_tinh_hach";
const ORE: &str = "huyen_thiet_khoang";
const LOWER_FRAGMENT: &str = "manh_bi_tich_ha";
const BONE: &str = "yeu_cot";
const FRAGMENT_CHANCE: f64 = 0.8;

fn valid_rate(rate: &f64) -> bool {
    rate.is_finite() && (0.0..=1.0).contains(rate)
}

fn private_rate(game: &Value, key: &str, kind: Option<&str>) -> f64 {
    let lookup = |root: &Value| match kind {
        Some(kind) => root[key][kind].as_f64(),
        None => root[key].as_f64(),
    };
    lookup(&game["LootRates"])
        .filter(valid_rate)
        .or_else(|| lookup(&game["LocalRules"]["questLoot"]).filter(valid_rate))
        .unwrap_or(LOCAL_PRIVATE_RATE)
}

fn known_item(game: &Value, item: &str) -> bool {
    game["ITEMS"].get(item).is_some_and(Value::is_object)
}

fn chance_succeeds(chance: f64, roll: &mut impl FnMut() -> f64) -> bool {
    let value = roll();
    value.is_finite() && (0.0..1.0).contains(&value) && value < chance
}

/// Public Quest.biTichNeedsHa/rollYeuQuaiDrop. Acceptance and completion flags
/// alone own the gate: there is deliberately no extra stage, map or realm check.
/// A fragment success consumes one roll and suppresses bone; a miss consumes a
/// second, independent roll for the private bone rate, including its 0/1 limits.
fn yeu_quai_drop(
    game: &Value,
    save: &Value,
    roll: &mut impl FnMut() -> f64,
) -> Option<&'static str> {
    let needs_lower = save["flags"]["bi_tich_nhan_viec"] == true
        && save["flags"]["bi_tich_hoan_thanh"] != true
        && save["bag"][LOWER_FRAGMENT].as_u64().unwrap_or(0) == 0;
    if needs_lower && chance_succeeds(FRAGMENT_CHANCE, roll) {
        Some(LOWER_FRAGMENT)
    } else if chance_succeeds(private_rate(game, "YEU_COT_DROP_RATE", None), roll) {
        Some(BONE)
    } else {
        None
    }
}

/// Preserve the server's configured drop multiplier without inventing a new
/// chance for public guarantees: whole expected units are certain, and the
/// fractional unit uses one server-owned roll. Quantities are bounded at 1000.
fn scaled_quantity(rate: f64, multiplier: f64, roll: &mut impl FnMut() -> f64) -> u32 {
    if !valid_rate(&rate) || !multiplier.is_finite() || multiplier <= 0.0 {
        return 0;
    }
    let expected = (rate * multiplier.min(1000.0)).min(1000.0);
    let mut quantity = expected.floor() as u32;
    let fraction = expected.fract();
    if fraction > 0.0 {
        let value = roll();
        if value.is_finite() && (0.0..1.0).contains(&value) && value < fraction {
            quantity += 1;
        }
    }
    quantity
}

/// Additional natural-enemy materials. These are ground-loot candidates, not
/// direct inventory writes; the authoritative death draft owns their commit,
/// owner, expiry and ordinary pickup checks.
pub(super) fn material_drops(
    game: &Value,
    kind: &str,
    natural: bool,
    multiplier: f64,
    mut roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    if !natural {
        return Vec::new();
    }
    let (item, rate) = match kind {
        "bach_ho_tuyet" => ("nanh_ho", 1.0),
        "xich_nhan_nguu" => ("nguu_sung", private_rate(game, "NGUU_SUNG_CHANCE", None)),
        "doc_dang_yeu" => (
            "doc_dang_doc_dich",
            private_rate(game, "MATERIAL_DROP_CHANCE", None),
        ),
        "duoc_linh_thu" => (
            "linh_thuy",
            private_rate(game, "MATERIAL_DROP_CHANCE", None),
        ),
        _ => return Vec::new(),
    };
    if !known_item(game, item) {
        return Vec::new();
    }
    let quantity = scaled_quantity(rate, multiplier, &mut roll);
    if quantity == 0 {
        Vec::new()
    } else {
        vec![(item.to_owned(), quantity)]
    }
}

/// Conditional fragment/cave/password progress and catalog-declared ore. Public needHangDongKey
/// has no map restriction: any natural Thạch Giáp Yêu can supply an accepted,
/// unfinished cave quest that lacks its key. That progression guarantee is
/// exactly one key and is independent of the configured random-drop multiplier.
/// The public ore flag is boolean and each successful base roll yields one ore.
pub(super) fn quest_drops(
    game: &Value,
    world: &Value,
    _map: &str,
    save: &Value,
    kind: &str,
    natural: bool,
    multiplier: f64,
    mut roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    if !natural {
        return Vec::new();
    }
    let mut result = Vec::new();
    if kind == "yeu_quai_ha_pham" && multiplier.is_finite() && multiplier > 0.0 {
        if let Some(item) = yeu_quai_drop(game, save, &mut roll).filter(|id| known_item(game, id)) {
            // Select the public exclusive outcome first. The local multiplier
            // scales only its quantity, so it cannot grant both outcomes or
            // change the public fragment-before-bone RNG order at multiplier 1.
            let quantity = scaled_quantity(1.0, multiplier, &mut roll);
            if quantity > 0 {
                result.push((item.to_owned(), quantity));
            }
        }
    }
    if kind == "thach_giap_yeu"
        && save["flags"]["hang_dong_da_nhan"] == true
        && save["flags"]["hang_dong_da_lay_ruong"] != true
        && save["bag"][CAVE_KEY].as_u64().unwrap_or(0) == 0
        && known_item(game, CAVE_KEY)
    {
        result.push((CAVE_KEY.to_owned(), 1));
    }
    if let Some(item) = world["ENEMY_DEFS"][kind]["manhGiay"].as_str() {
        let market = &world["HacThi"];
        let flag = |key: &str| {
            market["CO"][key]
                .as_str()
                .is_some_and(|key| save["flags"][key] == true)
        };
        let active_stage = save["stage"]
            .as_i64()
            .zip(market["GD"]["AM_HIEU"].as_i64())
            .is_some_and(|(stage, required)| stage == required);
        let listed = market["MANH_GIAY"]
            .as_array()
            .is_some_and(|items| items.iter().any(|id| id.as_str() == Some(item)));
        if active_stage
            && flag("GAP_AN_MAY")
            && !flag("AM_HIEU")
            && listed
            && save["bag"][item].as_u64().unwrap_or(0) == 0
            && known_item(game, item)
        {
            result.push((item.to_owned(), 1));
        }
    }
    if world["ENEMY_DEFS"][kind]["ore"] == true && known_item(game, ORE) {
        let quantity =
            scaled_quantity(private_rate(game, "ORE", Some(kind)), multiplier, &mut roll);
        if quantity > 0 {
            result.push((ORE.to_owned(), quantity));
        }
    }
    result
}

#[cfg(test)]
#[path = "quest_loot_tests.rs"]
mod tests;
