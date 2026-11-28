use super::*;
use crate::state::{test_support, AppState};

fn specimen(state: &AppState, kind: &str) -> EnemyInstance {
    // Use the native loader and the actual catalog's base stats, independent of
    // the random initial roll and the map chosen for the fixture.
    let room = state.get_or_create_room("thanh_truc_lam", 1);
    let mut enemy = room
        .try_read()
        .unwrap()
        .enemies
        .values()
        .next()
        .unwrap()
        .clone();
    let def = &state.world_data["ENEMY_DEFS"][kind];
    enemy.enemy_type = kind.to_owned();
    enemy.hp_max = def["hp"].as_f64().unwrap();
    enemy.atk = def["contactDmg"].as_f64().unwrap();
    enemy.exp = def["exp"].as_i64().unwrap();
    enemy.variant_base = None;
    enemy.mutant = false;
    enemy
}

#[test]
fn native_map_loader_rolls_catalog_variants_from_server_policy() {
    let mut state = test_support::state();
    let owned = std::sync::Arc::get_mut(&mut state).unwrap();
    for kind in ["xuyen_son_giap", "thach_quy"] {
        owned.game_data["LocalRules"]["enemyVariants"][kind] = serde_json::json!({"spawnChance":1});
    }
    for kind in ["xuyen_son_giap", "thach_quy"] {
        let map = state.world_data["MapData"]
            .as_object()
            .unwrap()
            .values()
            .find(|map| {
                map["enemies"]
                    .as_array()
                    .is_some_and(|rows| rows.iter().any(|row| row["type"] == kind))
            })
            .unwrap()["id"]
            .as_str()
            .unwrap();
        let arc = state.get_or_create_room(map, 1);
        let room = arc.try_read().unwrap();
        let enemy = room
            .enemies
            .values()
            .find(|enemy| enemy.enemy_type == kind)
            .unwrap();
        assert!(enemy.natural_spawn && enemy.mutant);
        assert_eq!(
            enemy.hp_max,
            state.world_data["ENEMY_DEFS"][kind]["hp"].as_f64().unwrap() * 20.0
        );
    }
}

#[test]
fn variants_use_catalog_multipliers_and_restore_exact_base_between_respawns() {
    let state = test_support::state();
    for kind in ["xuyen_son_giap", "thach_quy"] {
        let mut enemy = specimen(&state, kind);
        let base = (enemy.hp_max, enemy.atk, enemy.exp);
        for _ in 0..4 {
            enemy.reroll_variant(&state.game_data, &state.world_data, 0.0);
            assert!(enemy.mutant);
            assert_eq!(
                (enemy.hp_max, enemy.atk, enemy.exp),
                (base.0 * 20.0, base.1 * 5.0, base.2 * 5)
            );
            assert_eq!(enemy.hp, enemy.hp_max);
        }
        let stones = if kind == "thach_quy" { 8.0 } else { 5.0 };
        assert_eq!(enemy.stones_base(&state.world_data), stones);
        assert_eq!(enemy.to_snap_json()["mu"], true);
        enemy.reroll_variant(&state.game_data, &state.world_data, 0.5);
        assert!(!enemy.mutant);
        assert_eq!((enemy.hp_max, enemy.atk, enemy.exp), base);
        enemy.burn_dps = 12.0;
        let snap = enemy.to_snap_json();
        assert_eq!(snap["bd"], 12);
        assert_eq!(
            snap["mu"], false,
            "burn DPS must not masquerade as mutation"
        );
    }
}

#[test]
fn local_spawn_rate_boundaries_and_activity_exclusion_are_authoritative() {
    let state = test_support::state();
    let mut game = state.game_data.clone();
    game["LocalRules"]["enemyVariants"]["thach_quy"] = serde_json::json!({"spawnChance":1.0});
    let mut enemy = specimen(&state, "thach_quy");
    enemy.reroll_variant(&game, &state.world_data, 0.99999);
    assert!(enemy.mutant);
    game["LocalRules"]["enemyVariants"]["thach_quy"]["spawnChance"] = serde_json::json!(0);
    enemy.reroll_variant(&game, &state.world_data, 0.0);
    assert!(!enemy.mutant);
    enemy.natural_spawn = false;
    game["LocalRules"]["enemyVariants"]["thach_quy"]["spawnChance"] = serde_json::json!(1);
    enemy.reroll_variant(&game, &state.world_data, 0.0);
    assert!(!enemy.mutant);
}

#[test]
fn public_material_and_pill_rates_are_independent_and_only_natural_mobs_drop() {
    let state = test_support::state();
    let drops = material_drops(&state.game_data, "thach_quy", true, true, 1.0, || 0.049);
    assert_eq!(
        drops,
        [
            ("thuy_mach_bi_phien".into(), 1),
            ("xich_diem_quy_dan".into(), 1)
        ]
    );
    assert_eq!(
        material_drops(&state.game_data, "thach_quy", true, true, 1.0, || 0.05),
        [("thuy_mach_bi_phien".into(), 1)]
    );
    assert!(material_drops(&state.game_data, "thach_quy", true, true, 1.0, || 0.1).is_empty());
    assert!(material_drops(&state.game_data, "thach_quy", true, false, 1000.0, || 0.0).is_empty());
    assert!(material_drops(&state.game_data, "thach_quy", true, true, 0.0, || 0.0).is_empty());
    assert_eq!(
        material_drops(&state.game_data, "xuyen_son_giap", false, true, 1.0, || 0.0),
        [("xuyen_son_giap_phien".into(), 1)]
    );
    assert!(
        material_drops(&state.game_data, "xuyen_son_giap", false, true, 1.0, || {
            0.01
        })
        .is_empty()
    );
    assert_eq!(
        material_drops(&state.game_data, "xuyen_son_giap", true, true, 20.0, || {
            0.99
        }),
        [("xuyen_son_giap_phien".into(), 2)]
    );
}
