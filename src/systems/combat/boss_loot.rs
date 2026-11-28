//! Bounded public boss loot identities and known death rewards.
//!
//! Source: public Loot module 25 in 02_items_skills_and_quests.js:
//! YEU_DAN, YEU_DAN_CHOT_HA, YEU_HUYET, RUONG_CHOT_HA,
//! PHAP_BOI_CHOT_HA, TINH_HOA_BOSS, TAY_NIEM_BOSS, HO_PHAP_MA_BAO
//! and the once-per-life PHONG_SONG_DUC threshold. Private rates are not guessed.
//! The caller owns natural-spawn checks for core substitution and all durable
//! commits, killer ownership, expiry and pickup checks. This helper does not
//! implement the public contribution lottery or general mid-fight scheduler.
use serde_json::Value;

const BLOOD_CHANCE: f64 = 0.2;
const TALISMAN: &str = "tam_yeu_linh_boi";
const FLIGHT_CHEST: &str = "ruong_phi_hanh";
const ESSENCE: &str = "linh_can_tinh_hoa";
const CLEANSING: &str = "tay_niem_phu";
const WING: &str = "phong_song_duc";
const GUARDIAN_GEAR: [&str; 7] = [
    "giay_van_bo",
    "giap_moc_tam",
    "mu_bach_van",
    "mu_tieu_dao",
    "mu_tu_lien",
    "mu_nguyet_bach",
    "tu_linh_ngoc_boi",
];

/// Exact union of public YEU_DAN and YEU_DAN_CHOT_HA. Return only an identity;
/// the caller validates the catalog and retains its configured baseline count.
pub(super) fn core(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "bach_ho_tuyet" | "xich_nhan_nguu" | "xich_ma" | "nhen_ngoc_con" => "yeu_dan_cap_1",
        "ngan_mao_hong" | "xich_mang_vuong" | "thach_mach_vuong" | "u_minh_cu_mang" => {
            "yeu_dan_cap_2"
        }
        "than_thu_xich_long" => "yeu_dan_cap_3",
        "linh_ho_tran_son" => "yeu_dan_cap_4",
        "nhen_bach_ngoc" => "yeu_dan_cap_5",
        "song_duc_ma_bao" => "yeu_dan_cap_6",
        _ => return None,
    })
}

fn known_item(game: &Value, item: &str) -> bool {
    game["ITEMS"].get(item).is_some_and(Value::is_object)
}

fn valid_roll(value: f64) -> bool {
    value.is_finite() && (0.0..1.0).contains(&value)
}

/// Local multiplier policy: select the public outcome first, then scale its
/// quantity. Integer multipliers consume no additional random numbers; a
/// fractional unit consumes one server-owned roll. Quantities cap at 1000.
fn quantity(base: u32, multiplier: f64, roll: &mut impl FnMut() -> f64) -> u32 {
    let scaled = (f64::from(base) * multiplier.min(1000.0)).min(1000.0);
    let mut count = scaled.floor() as u32;
    let fraction = scaled.fract();
    if fraction > 0.0 {
        let value = roll();
        if valid_roll(value) && value < fraction {
            count += 1;
        }
    }
    count
}

/// Finite named public death-reward tables. Blood gets one independent `< 0.2`
/// roll; a Ngân Mao Hống selects one uniform item from all seven public entries.
/// Cleansing, essence, chest and talisman have fixed public base quantities.
/// Primary chance rolls occur before local quantity rolls, even if a selected
/// item is absent from the catalog. A missing item never becomes another drop.
pub(super) fn material_drops(
    game: &Value,
    kind: &str,
    natural: bool,
    multiplier: f64,
    mut roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    if !natural || !multiplier.is_finite() || multiplier <= 0.0 {
        return Vec::new();
    }
    let blood = match kind {
        "linh_ho_tran_son" => Some("yeu_huyet_cap_4"),
        "song_duc_ma_bao" => Some("yeu_huyet_cap_6"),
        "nhen_bach_ngoc" | "than_thu_xich_long" | "giao_long" | "ngan_mao_hong" => None,
        _ => return Vec::new(),
    };
    let mut selected = Vec::with_capacity(5);
    if let Some(item) = blood {
        let value = roll();
        if valid_roll(value) && value < BLOOD_CHANCE {
            selected.push((item, 1));
        }
    }
    if kind == "ngan_mao_hong" {
        let value = roll();
        if valid_roll(value) {
            let index = ((value * GUARDIAN_GEAR.len() as f64).floor() as usize)
                .min(GUARDIAN_GEAR.len() - 1);
            selected.push((GUARDIAN_GEAR[index], 1));
        }
    }
    let cleansing = match kind {
        "song_duc_ma_bao" => 2,
        "giao_long" => 10,
        _ => 0,
    };
    if cleansing > 0 {
        selected.push((CLEANSING, cleansing));
    }
    let essence = match kind {
        "than_thu_xich_long" | "linh_ho_tran_son" | "song_duc_ma_bao" => 1,
        "giao_long" => 3,
        _ => 0,
    };
    if essence > 0 {
        selected.push((ESSENCE, essence));
    }
    if kind == "song_duc_ma_bao" {
        selected.push((FLIGHT_CHEST, 1));
    }
    if matches!(
        kind,
        "linh_ho_tran_son" | "nhen_bach_ngoc" | "song_duc_ma_bao"
    ) {
        selected.push((TALISMAN, 1));
    }
    selected
        .into_iter()
        .filter(|(item, _)| known_item(game, item))
        .filter_map(|(item, base)| {
            let count = quantity(base, multiplier, &mut roll);
            (count > 0).then(|| (item.to_owned(), count))
        })
        .collect()
}

fn clear_wing_on_death(life: &mut Value, hp_after: f64) {
    if hp_after <= 0.0 {
        if let Some(object) = life.as_object_mut() {
            object.remove("songDucMoc");
            object.remove("songDucXong");
        }
    }
}

/// Exact public phongSongDuc lifecycle, scoped to a natural Ma Báo. The caller
/// owns the life UUID, atomic reward receipt and reset on native respawn. Only
/// songDucMoc/songDucXong are changed; death clears them after evaluating its
/// crossing, so a lethal hit can still award the wing. Invalid local rates,
/// HP inputs or random samples cannot create rewards.
pub(super) fn phong_song_duc(
    game: &Value,
    kind: &str,
    natural: bool,
    hp_before: f64,
    hp_after: f64,
    hp_max: f64,
    life: &mut Value,
    multiplier: f64,
    mut roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    if !natural
        || kind != "song_duc_ma_bao"
        || !hp_before.is_finite()
        || !hp_after.is_finite()
        || !hp_max.is_finite()
        || hp_max <= 0.0
        || !multiplier.is_finite()
        || multiplier <= 0.0
    {
        return Vec::new();
    }
    if !life.is_object() {
        *life = serde_json::json!({});
    }
    let threshold = match life["songDucMoc"]
        .as_f64()
        .filter(|value| value.is_finite() && (0.2..=0.4).contains(value))
    {
        Some(value) => value,
        None => {
            let value = roll();
            if !valid_roll(value) {
                clear_wing_on_death(life, hp_after);
                return Vec::new();
            }
            let threshold = 0.2 + 0.2 * value;
            life["songDucMoc"] = Value::from(threshold);
            threshold
        }
    };
    let boundary = threshold * hp_max;
    let crossed =
        life["songDucXong"] != true && hp_before > boundary && hp_after.max(0.0) <= boundary;
    if crossed {
        life["songDucXong"] = Value::Bool(true);
    }
    let count = if crossed && known_item(game, WING) {
        quantity(1, multiplier, &mut roll)
    } else {
        0
    };
    clear_wing_on_death(life, hp_after);
    if count > 0 {
        vec![(WING.to_owned(), count)]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
#[path = "boss_loot_tests.rs"]
mod tests;
