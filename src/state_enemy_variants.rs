//! Server-owned natural enemy variants. Public catalogs contain multipliers but
//! omit server spawn/ordinary material rates; those local defaults are explicit.
use super::EnemyInstance;
use serde_json::Value;

const LOCAL_SPAWN_CHANCE: f64 = 0.05;
const LOCAL_NORMAL_MATERIAL_CHANCE: f64 = 0.01;

fn local_rate(game: &Value, kind: &str, key: &str, default: f64) -> f64 {
    game["LocalRules"]["enemyVariants"][kind][key]
        .as_f64()
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
        .unwrap_or(default)
}

fn supported(kind: &str) -> bool {
    matches!(kind, "xuyen_son_giap" | "thach_quy")
}

impl EnemyInstance {
    /// Restore the exact pre-variant stats before every roll, so consecutive
    /// mutated respawns cannot compound multipliers or retain a stale variant.
    pub(crate) fn reroll_variant(&mut self, game: &Value, world: &Value, roll: f64) {
        if !self.natural_spawn || !supported(&self.enemy_type) {
            return;
        }
        let (hp, atk, exp) = *self
            .variant_base
            .get_or_insert((self.hp_max, self.atk, self.exp));
        self.hp_max = hp;
        self.atk = atk;
        self.exp = exp;
        self.mutant = false;
        let variant = &world["ENEMY_DEFS"][&self.enemy_type]["bienDi"];
        let chance = local_rate(game, &self.enemy_type, "spawnChance", LOCAL_SPAWN_CHANCE);
        if variant.is_object() && roll.is_finite() && (0.0..chance).contains(&roll) {
            let factor = |key: &str| {
                variant[key]
                    .as_f64()
                    .filter(|v| v.is_finite() && *v >= 1.0)
                    .unwrap_or(1.0)
            };
            self.hp_max = (hp * factor("hp")).round();
            self.atk = (atk * factor("dmg")).round();
            self.exp = ((exp as f64) * factor("exp")).round() as i64;
            self.mutant = true;
        }
        self.hp = self.hp_max;
    }

    /// The public variant's `stones` field is an absolute count, not a factor.
    /// Ordinary enemies retain the pre-existing local EXP-based currency rule.
    pub(crate) fn stones_base(&self, world: &Value) -> f64 {
        if self.mutant {
            if let Some(stones) = world["ENEMY_DEFS"][&self.enemy_type]["bienDi"]["stones"]
                .as_f64()
                .filter(|v| v.is_finite() && *v >= 0.0)
            {
                return stones;
            }
        }
        (self.variant_base.map(|base| base.2).unwrap_or(self.exp) / 3).max(2) as f64
    }
}

/// Independent material rolls are additional ground loot, using the same
/// owner, expiry, pickup capacity and combat commit as ordinary drops.
pub(crate) fn material_drops(
    game: &Value,
    kind: &str,
    mutant: bool,
    natural: bool,
    multiplier: f64,
    mut roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    if !natural || !supported(kind) || !multiplier.is_finite() || multiplier <= 0.0 {
        return Vec::new();
    }
    let loot = &game["Loot"];
    let (item_key, rate_key) = if kind == "xuyen_son_giap" {
        ("XUYEN_SON_ITEM", "XUYEN_SON_BIEN_DI_CHANCE")
    } else {
        ("THACH_QUY_ITEM", "THACH_QUY_BIEN_DI_CHANCE")
    };
    let rate = if mutant {
        loot[rate_key].as_f64().unwrap_or(0.1)
    } else {
        local_rate(
            game,
            kind,
            "normalMaterialChance",
            LOCAL_NORMAL_MATERIAL_CHANCE,
        )
    };
    let mut result = Vec::new();
    let mut add = |item: Option<&str>, rate: f64| {
        let Some(item) = item.filter(|id| game["ITEMS"].get(*id).is_some()) else {
            return;
        };
        let quantity = (rate.clamp(0.0, 1.0) * multiplier.min(1000.0)).clamp(0.0, 1000.0);
        let n = quantity.floor() as u32 + u32::from(roll() < quantity.fract());
        if n > 0 {
            result.push((item.to_owned(), n));
        }
    };
    add(loot[item_key].as_str(), rate);
    if kind == "thach_quy" && mutant {
        add(
            loot["THACH_QUY_BD_DAN"]["ITEM"].as_str(),
            loot["THACH_QUY_BD_DAN"]["CHANCE"].as_f64().unwrap_or(0.05),
        );
    }
    result
}

#[cfg(test)]
#[path = "state_enemy_variants_tests.rs"]
mod tests;
