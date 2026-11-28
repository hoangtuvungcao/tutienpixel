use super::*;
use serde_json::json;

fn game() -> Value {
    json!({"ITEMS":{
        "nanh_ho":{},"nguu_sung":{},"doc_dang_doc_dich":{},"linh_thuy":{},
        "manh_bi_tich_ha":{},"yeu_cot":{},
        "thach_giap_tinh_hach":{},"huyen_thiet_khoang":{},
        "manh_giay_am_hieu_1":{},"manh_giay_am_hieu_2":{},"manh_giay_am_hieu_3":{}
    }})
}

fn active_cave() -> Value {
    json!({"flags":{"hang_dong_da_nhan":true},"bag":{}})
}

#[test]
fn quest_loot_public_tiger_fang_is_guaranteed_without_a_random_roll() {
    assert_eq!(
        material_drops(&game(), "bach_ho_tuyet", true, 1.0, || {
            panic!("the public one-fang guarantee must not roll")
        }),
        [("nanh_ho".into(), 1)]
    );
    assert!(material_drops(&game(), "bach_ho", true, 1.0, || 0.0).is_empty());
}

#[test]
fn quest_loot_private_horn_and_material_rates_are_explicit_and_have_exact_boundaries() {
    for (kind, item) in [
        ("xich_nhan_nguu", "nguu_sung"),
        ("doc_dang_yeu", "doc_dang_doc_dich"),
        ("duoc_linh_thu", "linh_thuy"),
    ] {
        assert_eq!(
            material_drops(&game(), kind, true, 1.0, || 0.499),
            [(item.into(), 1)]
        );
        assert!(material_drops(&game(), kind, true, 1.0, || 0.5).is_empty());
    }
    let mut g = game();
    g["LocalRules"] = json!({"questLoot":{"NGUU_SUNG_CHANCE":0.75,"MATERIAL_DROP_CHANCE":0}});
    assert_eq!(
        material_drops(&g, "xich_nhan_nguu", true, 1.0, || 0.749),
        [("nguu_sung".into(), 1)]
    );
    assert!(material_drops(&g, "doc_dang_yeu", true, 1.0, || 0.0).is_empty());
    g["LootRates"] = json!({"NGUU_SUNG_CHANCE":0.2});
    assert!(material_drops(&g, "xich_nhan_nguu", true, 1.0, || 0.2).is_empty());
    assert_eq!(
        material_drops(&g, "xich_nhan_nguu", true, 1.0, || 0.199),
        [("nguu_sung".into(), 1)]
    );
}

#[test]
fn quest_loot_multiplier_scales_whole_and_fractional_units_but_rejects_invalid_inputs() {
    assert_eq!(
        material_drops(&game(), "bach_ho_tuyet", true, 2.25, || 0.249),
        [("nanh_ho".into(), 3)]
    );
    assert_eq!(
        material_drops(&game(), "bach_ho_tuyet", true, 2.25, || 0.25),
        [("nanh_ho".into(), 2)]
    );
    assert_eq!(
        material_drops(&game(), "doc_dang_yeu", true, 5.0, || 0.499),
        [("doc_dang_doc_dich".into(), 3)]
    );
    for multiplier in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(material_drops(&game(), "bach_ho_tuyet", true, multiplier, || 0.0).is_empty());
    }
    for invalid_roll in [-1.0, 1.0, f64::NAN, f64::INFINITY] {
        assert!(material_drops(&game(), "xich_nhan_nguu", true, 1.0, || invalid_roll).is_empty());
    }
    assert_eq!(
        material_drops(&game(), "bach_ho_tuyet", true, 10_000.0, || 0.0),
        [("nanh_ho".into(), 1000)]
    );
}

#[test]
fn quest_loot_artificial_unknown_and_variant_suppliers_never_add_materials() {
    for kind in [
        "bach_ho_tuyet",
        "xich_nhan_nguu",
        "doc_dang_yeu",
        "duoc_linh_thu",
    ] {
        assert!(material_drops(&game(), kind, false, 1000.0, || 0.0).is_empty());
    }
    for kind in ["xuyen_son_giap", "thach_quy", "encounter_bach_ho_tuyet", ""] {
        assert!(material_drops(&game(), kind, true, 1000.0, || 0.0).is_empty());
    }
    let mut g = game();
    g["ITEMS"]["nanh_ho"] = Value::Null;
    assert!(material_drops(&g, "bach_ho_tuyet", true, 1.0, || 0.0).is_empty());
}

#[test]
fn quest_loot_cave_key_requires_an_active_quest_and_missing_key_and_stays_single() {
    let g = game();
    let world = json!({});
    for multiplier in [0.0, 1.0, 1000.0] {
        assert_eq!(
            quest_drops(
                &g,
                &world,
                "mach_dat_dong",
                &active_cave(),
                "thach_giap_yeu",
                true,
                multiplier,
                || { panic!("the public quest-key guarantee must not roll") }
            ),
            [(CAVE_KEY.into(), 1)]
        );
    }
    for save in [
        json!({}),
        json!({"flags":{"hang_dong_da_nhan":true,"hang_dong_da_lay_ruong":true}}),
        json!({"flags":{"hang_dong_da_nhan":true},"bag":{"thach_giap_tinh_hach":1}}),
    ] {
        assert!(quest_drops(
            &g,
            &world,
            "hang_dong_co",
            &save,
            "thach_giap_yeu",
            true,
            1.0,
            || 0.0
        )
        .is_empty());
    }
    assert!(quest_drops(
        &g,
        &world,
        "hang_dong_co",
        &active_cave(),
        "thach_giap_yeu",
        false,
        1.0,
        || 0.0
    )
    .is_empty());
    assert!(quest_drops(
        &g,
        &world,
        "hang_dong_co",
        &active_cave(),
        "thach_yeu",
        true,
        1.0,
        || 0.0
    )
    .is_empty());
}

#[test]
fn quest_loot_ore_uses_catalog_supplier_flag_and_private_per_species_rate() {
    let mut g = game();
    g["LocalRules"] = json!({"questLoot":{"ORE":{"thach_yeu":0.25,"thach_giap_yeu":0}}});
    let world = json!({"ENEMY_DEFS":{"thach_yeu":{"ore":true},"thach_giap_yeu":{"ore":true},"xich_nhan_nguu":{}}});
    assert_eq!(
        quest_drops(
            &g,
            &world,
            "mach_dat_dong",
            &json!({}),
            "thach_yeu",
            true,
            1.0,
            || 0.249
        ),
        [(ORE.into(), 1)]
    );
    assert!(quest_drops(
        &g,
        &world,
        "mach_dat_dong",
        &json!({}),
        "thach_yeu",
        true,
        1.0,
        || 0.25
    )
    .is_empty());
    assert_eq!(
        quest_drops(
            &g,
            &world,
            "hang_dong_co",
            &active_cave(),
            "thach_giap_yeu",
            true,
            1000.0,
            || 0.0
        ),
        [(CAVE_KEY.into(), 1)]
    );
    assert!(quest_drops(
        &g,
        &world,
        "long_uyen",
        &json!({}),
        "xich_nhan_nguu",
        true,
        1000.0,
        || 0.0
    )
    .is_empty());
    assert!(quest_drops(
        &g,
        &world,
        "mach_dat_dong",
        &json!({}),
        "thach_yeu",
        false,
        1000.0,
        || 0.0
    )
    .is_empty());
    g["LootRates"] = json!({"ORE":{"thach_yeu":1}});
    assert_eq!(
        quest_drops(
            &g,
            &world,
            "mach_dat_dong",
            &json!({}),
            "thach_yeu",
            true,
            1.0,
            || 0.999
        ),
        [(ORE.into(), 1)]
    );
}

#[test]
fn quest_loot_actual_seed_suppliers_have_known_material_ids_and_no_invented_ore_amounts() {
    let state = crate::state::test_support::state();
    for kind in [
        "bach_ho_tuyet",
        "xich_nhan_nguu",
        "doc_dang_yeu",
        "duoc_linh_thu",
    ] {
        let drops = material_drops(&state.game_data, kind, true, 1.0, || 0.0);
        assert_eq!(drops.len(), 1, "missing material catalog entry for {kind}");
        assert_eq!(drops[0].1, 1);
    }
    let ore_suppliers = [
        "thach_yeu",
        "thach_ma",
        "linh_ho_tran_son",
        "thach_giap_yeu",
        "song_duc_ma_bao",
    ];
    for kind in ore_suppliers {
        assert_eq!(state.world_data["ENEMY_DEFS"][kind]["ore"], true);
        assert_eq!(
            quest_drops(
                &state.game_data,
                &state.world_data,
                "",
                &json!({}),
                kind,
                true,
                1.0,
                || 0.0
            ),
            [(ORE.into(), 1)]
        );
    }
}

#[test]
fn quest_loot_password_papers_follow_public_stage_flags_and_catalog_supplier_ids() {
    let state = crate::state::test_support::state();
    let save = json!({"stage":32,"flags":{"gap_an_may_gu":true},"bag":{}});
    for index in 1..=3 {
        let kind = format!("hac_y_ta_tu_{index}");
        let item = format!("manh_giay_am_hieu_{index}");
        for multiplier in [0.0, 1.0, 1000.0] {
            assert_eq!(
                quest_drops(
                    &state.game_data,
                    &state.world_data,
                    "ma_dong",
                    &save,
                    &kind,
                    true,
                    multiplier,
                    || { panic!("the public password-paper guarantee must not roll") }
                ),
                [(item.clone(), 1)]
            );
        }
        assert!(quest_drops(
            &state.game_data,
            &state.world_data,
            "ma_dong",
            &save,
            &kind,
            false,
            1.0,
            || 0.0
        )
        .is_empty());
        let mut owned = save.clone();
        owned["bag"][&item] = json!(1);
        assert!(quest_drops(
            &state.game_data,
            &state.world_data,
            "ma_dong",
            &owned,
            &kind,
            true,
            1.0,
            || 0.0
        )
        .is_empty());
    }
    for invalid in [
        json!({"stage":31,"flags":{"gap_an_may_gu":true}}),
        json!({"stage":33,"flags":{"gap_an_may_gu":true}}),
        json!({"stage":32,"flags":{}}),
        json!({"stage":32,"flags":{"gap_an_may_gu":true,"doc_am_hieu":true}}),
    ] {
        assert!(quest_drops(
            &state.game_data,
            &state.world_data,
            "ma_dong",
            &invalid,
            "hac_y_ta_tu_1",
            true,
            1.0,
            || 0.0
        )
        .is_empty());
    }
    assert!(quest_drops(
        &state.game_data,
        &state.world_data,
        "ma_dong",
        &save,
        "hac_y_ta_tu_4",
        true,
        1.0,
        || 0.0
    )
    .is_empty());
    let mut world = state.world_data.clone();
    world["ENEMY_DEFS"]["hac_y_ta_tu_1"]["manhGiay"] = json!("nanh_ho");
    assert!(quest_drops(
        &state.game_data,
        &world,
        "ma_dong",
        &save,
        "hac_y_ta_tu_1",
        true,
        1.0,
        || 0.0
    )
    .is_empty());
}

#[test]
fn quest_loot_yeu_quai_fragment_precedence_and_independent_bone_roll_match_public_boundaries() {
    let mut g = game();
    g["LocalRules"] = json!({"questLoot":{"YEU_COT_DROP_RATE":0.4}});
    let save = json!({"stage":14,"flags":{"bi_tich_nhan_viec":true},"bag":{}});
    for (values, expected) in [
        (vec![0.799], vec![(LOWER_FRAGMENT.to_owned(), 1)]),
        (vec![0.8, 0.399], vec![(BONE.to_owned(), 1)]),
        (vec![0.8, 0.4], vec![]),
        (vec![0.999, 0.0], vec![(BONE.to_owned(), 1)]),
    ] {
        let mut rolls = values.into_iter();
        assert_eq!(
            quest_drops(
                &g,
                &json!({}),
                "mieu_hoang",
                &save,
                "yeu_quai_ha_pham",
                true,
                1.0,
                || { rolls.next().expect("unexpected extra RNG call") }
            ),
            expected
        );
        assert!(
            rolls.next().is_none(),
            "the source branch must consume all required rolls"
        );
    }
    g["LootRates"] = json!({"YEU_COT_DROP_RATE":1});
    let mut rolls = [0.8, 0.999].into_iter();
    assert_eq!(
        quest_drops(
            &g,
            &json!({}),
            "",
            &save,
            "yeu_quai_ha_pham",
            true,
            1.0,
            || rolls.next().unwrap()
        ),
        [(BONE.into(), 1)]
    );
    g["LootRates"]["YEU_COT_DROP_RATE"] = json!(0);
    let mut rolls = [0.8, 0.0].into_iter();
    assert!(quest_drops(
        &g,
        &json!({}),
        "",
        &save,
        "yeu_quai_ha_pham",
        true,
        1.0,
        || rolls.next().unwrap()
    )
    .is_empty());
    assert!(
        rolls.next().is_none(),
        "even a disabled private rate consumes the public bone roll"
    );
}

#[test]
fn quest_loot_yeu_quai_fragment_gate_uses_flags_and_ownership_without_an_extra_stage_gate() {
    let g = game();
    for stage in [0, 13, 14, 15, 38] {
        let save = json!({"stage":stage,"flags":{"bi_tich_nhan_viec":true},"bag":{}});
        let mut calls = 0;
        assert_eq!(
            quest_drops(
                &g,
                &json!({}),
                "another_map",
                &save,
                "yeu_quai_ha_pham",
                true,
                1.0,
                || {
                    calls += 1;
                    0.0
                }
            ),
            [(LOWER_FRAGMENT.into(), 1)]
        );
        assert_eq!(calls, 1);
    }
    for save in [
        json!({}),
        json!({"stage":14,"flags":{"bi_tich_nhan_viec":false}}),
        json!({"stage":14,"flags":{"bi_tich_nhan_viec":true,"bi_tich_hoan_thanh":true}}),
        json!({"stage":14,"flags":{"bi_tich_nhan_viec":true},"bag":{"manh_bi_tich_ha":1}}),
    ] {
        let mut calls = 0;
        assert_eq!(
            quest_drops(
                &g,
                &json!({}),
                "mieu_hoang",
                &save,
                "yeu_quai_ha_pham",
                true,
                1.0,
                || {
                    calls += 1;
                    0.499
                }
            ),
            [(BONE.into(), 1)]
        );
        assert_eq!(
            calls, 1,
            "an inactive/owned fragment must skip its RNG call"
        );
    }
}

#[test]
fn quest_loot_yeu_quai_private_bone_rate_respects_configured_policy_and_public_rate_precedence() {
    let mut g = game();
    for (local, supplied, boundary) in [
        (Value::Null, Value::Null, 0.5),
        (json!(0.25), Value::Null, 0.25),
        (json!(0.25), json!(0.75), 0.75),
        (json!(0.25), json!(-1), 0.25),
        (json!(2), json!("private"), 0.5),
    ] {
        g["LocalRules"] = json!({"questLoot":{"YEU_COT_DROP_RATE":local}});
        g["LootRates"] = json!({"YEU_COT_DROP_RATE":supplied});
        assert_eq!(
            quest_drops(
                &g,
                &json!({}),
                "",
                &json!({}),
                "yeu_quai_ha_pham",
                true,
                1.0,
                || boundary - 0.001
            ),
            [(BONE.into(), 1)]
        );
        assert!(quest_drops(
            &g,
            &json!({}),
            "",
            &json!({}),
            "yeu_quai_ha_pham",
            true,
            1.0,
            || boundary
        )
        .is_empty());
    }
}

#[test]
fn quest_loot_yeu_quai_scales_only_the_selected_outcome_and_validates_supplier_and_catalog() {
    let g = game();
    let save = json!({"flags":{"bi_tich_nhan_viec":true},"bag":{}});
    for (multiplier, values, quantity) in [
        (2.0, vec![0.0], 2),
        (2.25, vec![0.0, 0.249], 3),
        (2.25, vec![0.0, 0.25], 2),
        (10_000.0, vec![0.0], 1000),
    ] {
        let mut rolls = values.into_iter();
        assert_eq!(
            quest_drops(
                &g,
                &json!({}),
                "",
                &save,
                "yeu_quai_ha_pham",
                true,
                multiplier,
                || rolls.next().unwrap()
            ),
            [(LOWER_FRAGMENT.into(), quantity)]
        );
        assert!(rolls.next().is_none());
    }
    for multiplier in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(quest_drops(
            &g,
            &json!({}),
            "",
            &save,
            "yeu_quai_ha_pham",
            true,
            multiplier,
            || panic!("disabled multiplier must not roll")
        )
        .is_empty());
    }
    for (kind, natural) in [("yeu_quai_ha_pham", false), ("yeu_quai", true), ("", true)] {
        assert!(
            quest_drops(&g, &json!({}), "", &save, kind, natural, 1.0, || panic!(
                "unavailable supplier must not roll"
            ))
            .is_empty()
        );
    }
    for invalid in [-1.0, 1.0, f64::NAN, f64::INFINITY] {
        assert!(quest_drops(
            &g,
            &json!({}),
            "",
            &save,
            "yeu_quai_ha_pham",
            true,
            1.0,
            || invalid
        )
        .is_empty());
    }
    let mut g = g;
    g["ITEMS"][LOWER_FRAGMENT] = Value::Null;
    let mut calls = 0;
    assert!(quest_drops(
        &g,
        &json!({}),
        "",
        &save,
        "yeu_quai_ha_pham",
        true,
        1.0,
        || {
            calls += 1;
            0.0
        }
    )
    .is_empty());
    assert_eq!(
        calls, 1,
        "a missing catalog result must not fall through to a second outcome"
    );
    g["ITEMS"][BONE] = Value::Null;
    assert!(quest_drops(
        &g,
        &json!({}),
        "",
        &json!({}),
        "yeu_quai_ha_pham",
        true,
        1.0,
        || 0.0
    )
    .is_empty());
}

#[test]
fn quest_loot_yeu_quai_public_source_and_real_seed_have_reachable_fragment_and_bone_suppliers() {
    let source = include_str!("../../../frontend/src/engine/02_items_skills_and_quests.js");
    assert!(source.contains("a.BI_TICH_DROP_RATE = .8"));
    assert!(source.contains("a.biTichActive = function () { return !(!a.flags.bi_tich_nhan_viec || a.flags.bi_tich_hoan_thanh); }"));
    assert!(source.contains("a.biTichNeedsHa = function () { return a.biTichActive() && !n.Inventory.has(a.MANH_HA, 1); }"));
    assert!(source.contains("a.biTichNeedsHa() && e() < a.BI_TICH_DROP_RATE ? a.MANH_HA : e() < n.Loot.rate(\"YEU_COT_DROP_RATE\", n) ? \"yeu_cot\" : null"));
    assert!(source.contains("else if (\"yeu_quai_ha_pham\" === a.type)"));

    let state = crate::state::test_support::state();
    assert!(state.world_data["ENEMY_DEFS"]["yeu_quai_ha_pham"].is_object());
    let map = state.world_data["MapData"]
        .as_object()
        .unwrap()
        .values()
        .find(|map| map["id"] == "mieu_hoang")
        .unwrap();
    assert!(map["enemies"]
        .as_array()
        .unwrap()
        .iter()
        .any(|spawn| spawn["type"] == "yeu_quai_ha_pham"));
    assert!(
        map["props"]
            .as_array()
            .unwrap()
            .iter()
            .any(|prop| prop["type"] == "bi_tich_prop"),
        "the complementary upper fragment must also be obtainable"
    );
    for item in [LOWER_FRAGMENT, BONE, "manh_bi_tich_thuong"] {
        assert!(
            known_item(&state.game_data, item),
            "missing catalog entry {item}"
        );
    }
    for (save, item) in [
        (
            json!({"stage":14,"flags":{"bi_tich_nhan_viec":true}}),
            LOWER_FRAGMENT,
        ),
        (
            json!({"stage":15,"flags":{"bi_tich_hoan_thanh":true}}),
            BONE,
        ),
    ] {
        assert_eq!(
            quest_drops(
                &state.game_data,
                &state.world_data,
                "mieu_hoang",
                &save,
                "yeu_quai_ha_pham",
                true,
                1.0,
                || 0.0
            ),
            [(item.into(), 1)]
        );
    }
}
