use super::*;
use serde_json::json;

fn game() -> Value {
    json!({"ITEMS":{
        "yeu_huyet_cap_4":{},"yeu_huyet_cap_6":{},
        "tam_yeu_linh_boi":{},"ruong_phi_hanh":{},
        "linh_can_tinh_hoa":{},"tay_niem_phu":{},"phong_song_duc":{},
        "giay_van_bo":{},"giap_moc_tam":{},"mu_bach_van":{},
        "mu_tieu_dao":{},"mu_tu_lien":{},"mu_nguyet_bach":{},
        "tu_linh_ngoc_boi":{}
    }})
}

#[test]
fn boss_loot_core_identities_match_every_public_table_entry_without_generic_fallback() {
    let cases = [
        ("bach_ho_tuyet", "yeu_dan_cap_1"),
        ("xich_nhan_nguu", "yeu_dan_cap_1"),
        ("xich_ma", "yeu_dan_cap_1"),
        ("nhen_ngoc_con", "yeu_dan_cap_1"),
        ("ngan_mao_hong", "yeu_dan_cap_2"),
        ("xich_mang_vuong", "yeu_dan_cap_2"),
        ("thach_mach_vuong", "yeu_dan_cap_2"),
        ("u_minh_cu_mang", "yeu_dan_cap_2"),
        ("than_thu_xich_long", "yeu_dan_cap_3"),
        ("linh_ho_tran_son", "yeu_dan_cap_4"),
        ("nhen_bach_ngoc", "yeu_dan_cap_5"),
        ("song_duc_ma_bao", "yeu_dan_cap_6"),
    ];
    let source = include_str!("../../../frontend/src/engine/02_items_skills_and_quests.js");
    let public = source
        .split_once("n.YEU_DAN = {")
        .unwrap()
        .1
        .split_once("n.RUONG_PHI_HANH =")
        .unwrap()
        .0;
    for (kind, item) in cases {
        assert_eq!(core(kind), Some(item));
        assert!(public.contains(&format!("{kind}: \"{item}\"")));
    }
    for kind in [
        "",
        "boss",
        "giao_long",
        "thach_quy",
        "encounter_nhen_bach_ngoc",
    ] {
        assert_eq!(core(kind), None, "unknown core supplier {kind}");
    }
}

#[test]
fn boss_loot_blood_rolls_match_public_hit_and_miss_boundaries_and_keep_guarantees() {
    for (kind, blood) in [
        ("linh_ho_tran_son", "yeu_huyet_cap_4"),
        ("song_duc_ma_bao", "yeu_huyet_cap_6"),
    ] {
        for (value, hit) in [(0.0, true), (0.199_999, true), (0.2, false), (0.999, false)] {
            let mut calls = 0;
            let drops = material_drops(&game(), kind, true, 1.0, || {
                calls += 1;
                value
            });
            assert_eq!(calls, 1, "one independent public blood roll");
            assert_eq!(drops.iter().any(|(id, n)| id == blood && *n == 1), hit);
            assert!(drops.contains(&(TALISMAN.to_owned(), 1)));
            assert!(drops.contains(&(ESSENCE.to_owned(), 1)));
            assert_eq!(
                drops.contains(&(CLEANSING.to_owned(), 2)),
                kind == "song_duc_ma_bao"
            );
            assert_eq!(
                drops.contains(&(FLIGHT_CHEST.to_owned(), 1)),
                kind == "song_duc_ma_bao"
            );
            assert_eq!(
                drops.len(),
                2 + usize::from(hit) + 2 * usize::from(kind == "song_duc_ma_bao")
            );
        }
    }
}

#[test]
fn boss_loot_spider_talisman_is_guaranteed_without_a_random_roll() {
    assert_eq!(
        material_drops(&game(), "nhen_bach_ngoc", true, 1.0, || {
            panic!("a public death guarantee must not roll")
        }),
        [(TALISMAN.to_owned(), 1)]
    );
}

#[test]
fn boss_loot_artificial_unknown_and_invalid_multiplier_suppliers_do_not_roll_or_drop() {
    for kind in [
        "linh_ho_tran_son",
        "nhen_bach_ngoc",
        "song_duc_ma_bao",
        "than_thu_xich_long",
        "giao_long",
        "ngan_mao_hong",
    ] {
        assert!(
            material_drops(&game(), kind, false, 1.0, || panic!("artificial supplier")).is_empty()
        );
        for multiplier in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(material_drops(&game(), kind, true, multiplier, || panic!(
                "invalid multiplier"
            ))
            .is_empty());
        }
    }
    for kind in ["", "boss", "thach_quy", "encounter_song_duc_ma_bao"] {
        assert!(
            material_drops(&game(), kind, true, 1.0, || panic!("unsupported supplier")).is_empty()
        );
    }
}

#[test]
fn boss_loot_catalog_validation_never_substitutes_another_material() {
    for missing in [
        "yeu_huyet_cap_6",
        CLEANSING,
        ESSENCE,
        FLIGHT_CHEST,
        TALISMAN,
    ] {
        let mut g = game();
        g["ITEMS"][missing] = Value::Null;
        let mut calls = 0;
        let drops = material_drops(&g, "song_duc_ma_bao", true, 1.0, || {
            calls += 1;
            0.0
        });
        assert_eq!(
            calls, 1,
            "catalog filtering must preserve the public chance roll"
        );
        assert_eq!(drops.len(), 4);
        assert!(!drops.iter().any(|(id, _)| id == missing));
    }
    let mut calls = 0;
    assert!(
        material_drops(&json!({}), "song_duc_ma_bao", true, 1.0, || {
            calls += 1;
            0.0
        })
        .is_empty()
    );
    assert_eq!(calls, 1);
}

#[test]
fn boss_loot_local_multiplier_scales_selected_quantities_after_the_public_blood_roll() {
    let mut values = [0.199, 0.499, 0.5, 0.499, 0.5].into_iter();
    assert_eq!(
        material_drops(&game(), "song_duc_ma_bao", true, 2.5, || values
            .next()
            .unwrap()),
        [
            ("yeu_huyet_cap_6".to_owned(), 3),
            (CLEANSING.to_owned(), 5),
            (ESSENCE.to_owned(), 2),
            (FLIGHT_CHEST.to_owned(), 3),
            (TALISMAN.to_owned(), 2),
        ]
    );
    assert_eq!(
        values.next(),
        None,
        "one primary roll precedes four fractional quantity rolls"
    );
    let mut calls = 0;
    assert_eq!(
        material_drops(&game(), "song_duc_ma_bao", true, 10_000.0, || {
            calls += 1;
            0.0
        }),
        [
            ("yeu_huyet_cap_6".to_owned(), 1000),
            (CLEANSING.to_owned(), 1000),
            (ESSENCE.to_owned(), 1000),
            (FLIGHT_CHEST.to_owned(), 1000),
            (TALISMAN.to_owned(), 1000),
        ]
    );
    assert_eq!(calls, 1);
    for (roll, expected) in [(0.499, 1), (0.5, 0)] {
        assert_eq!(
            material_drops(&game(), "nhen_bach_ngoc", true, 0.5, || roll)
                .iter()
                .map(|(_, n)| n)
                .sum::<u32>(),
            expected
        );
    }
}

#[test]
fn boss_loot_invalid_random_values_cannot_create_blood_or_fractional_rewards() {
    for invalid in [-1.0, 1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            material_drops(&game(), "linh_ho_tran_son", true, 1.0, || invalid),
            [(ESSENCE.to_owned(), 1), (TALISMAN.to_owned(), 1)]
        );
        assert!(material_drops(&game(), "nhen_bach_ngoc", true, 0.5, || invalid).is_empty());
    }
}

#[test]
fn boss_loot_fixed_public_essence_and_cleansing_quantities_need_no_chance_roll() {
    for (kind, expected) in [
        ("than_thu_xich_long", vec![(ESSENCE.to_owned(), 1)]),
        (
            "giao_long",
            vec![(CLEANSING.to_owned(), 10), (ESSENCE.to_owned(), 3)],
        ),
    ] {
        assert_eq!(
            material_drops(&game(), kind, true, 1.0, || panic!("fixed guarantee")),
            expected
        );
    }
    for (last_roll, essence_count) in [(0.749, 1), (0.75, 0)] {
        let mut rolls = [0.5, last_roll].into_iter();
        let drops = material_drops(&game(), "giao_long", true, 0.25, || rolls.next().unwrap());
        let mut expected = vec![(CLEANSING.to_owned(), 2)];
        if essence_count > 0 {
            expected.push((ESSENCE.to_owned(), essence_count));
        }
        assert_eq!(drops, expected);
        assert_eq!(rolls.next(), None);
    }
}

#[test]
fn boss_loot_guardian_selects_all_seven_uniform_entries_before_catalog_filtering() {
    for (index, item) in GUARDIAN_GEAR.iter().enumerate() {
        for value in [index as f64 / 7.0, (index + 1) as f64 / 7.0 - 1e-12] {
            let mut calls = 0;
            assert_eq!(
                material_drops(&game(), "ngan_mao_hong", true, 1.0, || {
                    calls += 1;
                    value
                }),
                [(item.to_string(), 1)]
            );
            assert_eq!(calls, 1);
        }
        let mut missing = game();
        missing["ITEMS"][*item] = Value::Null;
        let mut calls = 0;
        assert!(material_drops(&missing, "ngan_mao_hong", true, 2.5, || {
            calls += 1;
            (index as f64 + 0.5) / 7.0
        })
        .is_empty());
        assert_eq!(calls, 1, "missing chosen gear must not reroll or scale");
    }
    let mut rolls = [0.999, 0.499].into_iter();
    assert_eq!(
        material_drops(&game(), "ngan_mao_hong", true, 2.5, || rolls
            .next()
            .unwrap()),
        [("tu_linh_ngoc_boi".to_owned(), 3)]
    );
    assert_eq!(rolls.next(), None);
    for invalid in [-1.0, 1.0, f64::NAN, f64::INFINITY] {
        assert!(material_drops(&game(), "ngan_mao_hong", true, 1.0, || invalid).is_empty());
    }
}

#[test]
fn boss_loot_wing_rejects_invalid_supplier_hp_and_rate_without_mutating_life() {
    for (kind, natural, before, after, max, rate) in [
        ("linh_ho_tran_son", true, 100.0, 0.0, 100.0, 1.0),
        ("song_duc_ma_bao", false, 100.0, 0.0, 100.0, 1.0),
        ("song_duc_ma_bao", true, f64::NAN, 0.0, 100.0, 1.0),
        ("song_duc_ma_bao", true, 100.0, f64::INFINITY, 100.0, 1.0),
        ("song_duc_ma_bao", true, 100.0, 0.0, f64::INFINITY, 1.0),
        ("song_duc_ma_bao", true, 100.0, 0.0, 0.0, 1.0),
        ("song_duc_ma_bao", true, 100.0, 0.0, 100.0, 0.0),
        ("song_duc_ma_bao", true, 100.0, 0.0, 100.0, -1.0),
        ("song_duc_ma_bao", true, 100.0, 0.0, 100.0, f64::NAN),
        ("song_duc_ma_bao", true, 100.0, 0.0, 100.0, f64::INFINITY),
    ] {
        let initial = json!({"uuid":"life-1", "songDucMoc":0.3, "songDucXong":true});
        let mut life = initial.clone();
        assert!(phong_song_duc(
            &game(),
            kind,
            natural,
            before,
            after,
            max,
            &mut life,
            rate,
            || panic!("invalid input must not roll")
        )
        .is_empty());
        assert_eq!(life, initial);
    }
}

#[test]
fn boss_loot_wing_samples_threshold_once_and_keeps_unrelated_life_fields() {
    for sample in [0.0, 0.5, 0.999] {
        let mut life = json!({"uuid":"life-1", "other":{"keep":true}});
        let mut calls = 0;
        assert!(phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            100.0,
            80.0,
            100.0,
            &mut life,
            1.0,
            || {
                calls += 1;
                sample
            }
        )
        .is_empty());
        assert_eq!(calls, 1);
        assert_eq!(life["songDucMoc"], json!(0.2 + 0.2 * sample));
        assert!(phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            80.0,
            70.0,
            100.0,
            &mut life,
            1.0,
            || panic!("threshold sampled once")
        )
        .is_empty());
        assert_eq!(life["uuid"], "life-1");
        assert_eq!(life["other"], json!({"keep":true}));
    }
}

#[test]
fn boss_loot_wing_requires_strict_previous_and_inclusive_current_threshold() {
    let mut life = json!({"songDucMoc":0.3, "uuid":"life-1"});
    assert!(phong_song_duc(
        &game(),
        "song_duc_ma_bao",
        true,
        30.0,
        20.0,
        100.0,
        &mut life,
        1.0,
        || panic!("stored threshold")
    )
    .is_empty());
    assert_ne!(life["songDucXong"], true);
    assert_eq!(
        phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            40.0,
            30.0,
            100.0,
            &mut life,
            1.0,
            || panic!("stored threshold")
        ),
        [(WING.to_owned(), 1)]
    );
    assert_eq!(life["songDucXong"], true);
    assert!(phong_song_duc(
        &game(),
        "song_duc_ma_bao",
        true,
        40.0,
        20.0,
        100.0,
        &mut life,
        1.0,
        || panic!("already awarded")
    )
    .is_empty());
    assert_eq!(life["uuid"], "life-1");
}

#[test]
fn boss_loot_wing_lethal_crossing_awards_then_clears_only_its_own_fields() {
    let mut life = json!({"songDucMoc":0.4, "uuid":"life-1", "receipt":"keep"});
    assert_eq!(
        phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            100.0,
            -10.0,
            100.0,
            &mut life,
            1.0,
            || panic!("stored threshold")
        ),
        [(WING.to_owned(), 1)]
    );
    assert_eq!(life, json!({"uuid":"life-1", "receipt":"keep"}));
    life["songDucMoc"] = json!(0.2);
    life["songDucXong"] = json!(true);
    assert!(phong_song_duc(
        &game(),
        "song_duc_ma_bao",
        true,
        10.0,
        0.0,
        100.0,
        &mut life,
        1.0,
        || panic!("already awarded death")
    )
    .is_empty());
    assert_eq!(life, json!({"uuid":"life-1", "receipt":"keep"}));
}

#[test]
fn boss_loot_wing_missing_catalog_or_fractional_miss_still_finishes_the_life_reward() {
    for missing in [false, true] {
        let mut g = game();
        if missing {
            g["ITEMS"][WING] = Value::Null;
        }
        let mut life = json!({"songDucMoc":0.3});
        let mut calls = 0;
        assert!(phong_song_duc(
            &g,
            "song_duc_ma_bao",
            true,
            100.0,
            20.0,
            100.0,
            &mut life,
            0.5,
            || {
                calls += 1;
                0.5
            }
        )
        .is_empty());
        assert_eq!(calls, usize::from(!missing));
        assert_eq!(life["songDucXong"], true);
        assert!(phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            100.0,
            20.0,
            100.0,
            &mut life,
            1.0,
            || panic!("no retry after selection")
        )
        .is_empty());
    }
}

#[test]
fn boss_loot_wing_invalid_random_samples_cannot_award_and_quantities_are_bounded() {
    for invalid in [-1.0, 1.0, f64::NAN, f64::INFINITY] {
        let mut life = json!({"uuid":"life-1"});
        assert!(phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            100.0,
            10.0,
            100.0,
            &mut life,
            1.0,
            || invalid
        )
        .is_empty());
        assert_eq!(life, json!({"uuid":"life-1"}));
        life["songDucMoc"] = json!(0.3);
        assert!(phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            100.0,
            10.0,
            100.0,
            &mut life,
            0.5,
            || invalid
        )
        .is_empty());
        assert_eq!(life["songDucXong"], true);
    }
    let mut life = json!({"songDucMoc":0.3});
    assert_eq!(
        phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            100.0,
            10.0,
            100.0,
            &mut life,
            10_000.0,
            || panic!("integer cap")
        ),
        [(WING.to_owned(), 1000)]
    );
    let mut life = Value::Null;
    assert_eq!(
        phong_song_duc(
            &game(),
            "song_duc_ma_bao",
            true,
            100.0,
            0.0,
            100.0,
            &mut life,
            1.0,
            || 0.0
        ),
        [(WING.to_owned(), 1)]
    );
    assert_eq!(life, json!({}));
    let mut life = json!({"songDucMoc":0.9, "uuid":"life-1"});
    assert!(phong_song_duc(
        &game(),
        "song_duc_ma_bao",
        true,
        100.0,
        80.0,
        100.0,
        &mut life,
        1.0,
        || 0.0
    )
    .is_empty());
    assert_eq!(life["songDucMoc"], 0.2);
    assert_eq!(life["uuid"], "life-1");
}

#[test]
fn boss_loot_public_tables_and_real_catalog_have_reachable_grade_four_five_six_suppliers() {
    let source = include_str!("../../../frontend/src/engine/02_items_skills_and_quests.js");
    let blood_table = source
        .split_once("n.YEU_HUYET = {")
        .unwrap()
        .1
        .split_once("}, n.")
        .unwrap()
        .0;
    assert!(blood_table.contains("item: \"yeu_huyet_cap_4\", chance: .2"));
    assert!(blood_table.contains("item: \"yeu_huyet_cap_6\", chance: .2"));
    assert!(source.contains("n.RUONG_CHOT_HA = { song_duc_ma_bao: \"ruong_phi_hanh\" }"));
    assert!(source.contains("n.PHAP_BOI_CHOT_HA = { song_duc_ma_bao: \"tam_yeu_linh_boi\", nhen_bach_ngoc: \"tam_yeu_linh_boi\", linh_ho_tran_son: \"tam_yeu_linh_boi\" }"));
    assert!(source.contains("n.TINH_HOA_BOSS = { giao_long: 3, than_thu_xich_long: 1, linh_ho_tran_son: 1, song_duc_ma_bao: 1 }"));
    assert!(source.contains("n.TAY_NIEM_BOSS = { giao_long: 10, song_duc_ma_bao: 2 }"));
    assert!(source.contains("n.HO_PHAP_MA_BAO = { TYPE: \"ngan_mao_hong\", ITEMS: [\"giay_van_bo\", \"giap_moc_tam\", \"mu_bach_van\", \"mu_tieu_dao\", \"mu_tu_lien\", \"mu_nguyet_bach\", \"tu_linh_ngoc_boi\"] }"));
    assert!(source.contains("n.PHONG_SONG_DUC = { BOSS: \"song_duc_ma_bao\", ITEM: \"phong_song_duc\", MIN: .2, MAX: .4 }"));
    let ui = include_str!("../../../frontend/src/engine/09_hud_and_modal_controllers.js");
    for table in [
        "h.YEU_DAN",
        "h.YEU_DAN_CHOT_HA",
        "h.YEU_HUYET",
        "h.PHAP_BOI_CHOT_HA",
        "h.RUONG_CHOT_HA",
    ] {
        assert!(ui.contains(table), "public boss reward UI lost {table}");
    }
    let state = crate::state::test_support::state();
    for (kind, map_id, core_id) in [
        (
            "linh_ho_tran_son",
            "thach_phong_thung_lung",
            "yeu_dan_cap_4",
        ),
        ("nhen_bach_ngoc", "bai_da_hang_gio", "yeu_dan_cap_5"),
        ("song_duc_ma_bao", "mo_linh_thach", "yeu_dan_cap_6"),
    ] {
        assert_eq!(state.world_data["ENEMY_DEFS"][kind]["isBoss"], true);
        assert_eq!(core(kind), Some(core_id));
        assert!(known_item(&state.game_data, core_id));
        let map = state.world_data["MapData"]
            .as_object()
            .unwrap()
            .values()
            .find(|map| map["id"] == map_id)
            .unwrap();
        assert!(
            map["enemies"]
                .as_array()
                .unwrap()
                .iter()
                .any(|spawn| spawn["type"] == kind),
            "missing natural supplier {kind} in {map_id}"
        );
        let drops = material_drops(&state.game_data, kind, true, 1.0, || 0.0);
        assert!(drops.contains(&(TALISMAN.to_owned(), 1)));
        for (item, _) in &drops {
            assert!(
                known_item(&state.game_data, item),
                "missing catalog reward {item}"
            );
        }
        if kind != "nhen_bach_ngoc" {
            let blood = if kind == "linh_ho_tran_son" {
                "yeu_huyet_cap_4"
            } else {
                "yeu_huyet_cap_6"
            };
            assert!(
                drops.contains(&(blood.to_owned(), 1)),
                "missing {blood} supplier"
            );
        }
        if kind == "song_duc_ma_bao" {
            assert!(drops.contains(&(FLIGHT_CHEST.to_owned(), 1)));
        }
    }
}
