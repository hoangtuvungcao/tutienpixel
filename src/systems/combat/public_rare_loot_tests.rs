use super::*;
use serde_json::json;

fn game() -> Value {
    let mut game = json!({"ITEMS":{},"LootRates":{}});
    for id in PHAP_BAO
        .into_iter()
        .chain(CLOTHING)
        .chain(BOOKS.map(|(id, _)| id))
        .chain(LEOPARD_WEAPONS.map(|(id, _)| id))
        .chain(SPIDER_WEAPONS.map(|(id, _)| id))
        .chain([
            "hoang_lan_giap",
            "xich_long_huyet",
            "ngua_hac_tho",
            "quan_dui",
            "thanh_tam_y",
        ])
    {
        game["ITEMS"][id] = json!({"name":id});
    }
    game
}
fn planned(game: &Value, kind: &str, rolls: &[f64]) -> Vec<(String, u32)> {
    let mut rolls = rolls.iter().copied();
    let result = drops(game, kind, true, 1., || {
        rolls.next().expect("unexpected source RNG draw")
    });
    assert_eq!(
        rolls.next(),
        None,
        "source RNG branch did not consume all expected draws"
    );
    result
}

#[test]
fn public_rare_loot_natural_gate_unknown_kind_and_bad_multipliers_do_not_roll() {
    let game = game();
    for kind in [
        "than_thu_xich_long",
        "linh_ho_tran_son",
        "song_duc_ma_bao",
        "nhen_bach_ngoc",
    ] {
        assert!(drops(&game, kind, false, 1., || panic!(
            "scripted boss must not roll"
        ))
        .is_empty());
        for n in [0., -1., f64::NAN, f64::INFINITY] {
            assert!(drops(&game, kind, true, n, || panic!(
                "invalid multiplier must not roll"
            ))
            .is_empty());
        }
    }
    assert!(drops(&game, "giao_long", true, 1., || panic!(
        "other owner handles this boss"
    ))
    .is_empty());
}

#[test]
fn public_rare_loot_xich_long_armor_and_blood_share_one_exclusive_source_draw() {
    let mut game = game();
    game["LootRates"]["XICH_LONG_GIAP_CHANCE"] = json!(0.1);
    assert_eq!(
        planned(&game, "than_thu_xich_long", &[0.09999, 0.99]),
        [("hoang_lan_giap".into(), 1)]
    );
    assert_eq!(
        planned(&game, "than_thu_xich_long", &[0.1, 0.99]),
        [("xich_long_huyet".into(), 1)]
    );
    assert_eq!(
        planned(&game, "than_thu_xich_long", &[0.29999, 0.99]),
        [("xich_long_huyet".into(), 1)]
    );
    assert!(planned(&game, "than_thu_xich_long", &[0.30001, 0.99]).is_empty());
    game["LootRates"]["XICH_LONG_GIAP_CHANCE"] = json!(1);
    assert_eq!(
        planned(&game, "than_thu_xich_long", &[0.99999, 0.99]),
        [("hoang_lan_giap".into(), 1)]
    );
}

#[test]
fn public_rare_loot_numeric_phap_bao_chances_and_gender_filtered_uniform_shop_match_source() {
    let mut game = game();
    for id in PHAP_BAO {
        game["ITEMS"][id]["requireGender"] = json!("male");
    }
    game["ITEMS"]["tong_ngoc_y"]["requireGender"] = json!("female");
    game["ITEMS"]["bach_nguyet_hong_lien"]["requireGender"] = json!("female");
    game["Progress"]["gender"] = json!("female");
    assert_eq!(
        planned(&game, "than_thu_xich_long", &[0.99, 0.004999, 0.49]),
        [("tong_ngoc_y".into(), 1)]
    );
    assert_eq!(
        planned(&game, "than_thu_xich_long", &[0.99, 0.004999, 0.5]),
        [("bach_nguyet_hong_lien".into(), 1)]
    );
    assert!(planned(&game, "than_thu_xich_long", &[0.99, 0.005]).is_empty());
    assert_eq!(
        planned(&game, "linh_ho_tran_son", &[0.009999, 0.5, 0.99]),
        [("bach_nguyet_hong_lien".into(), 1)]
    );
    assert!(planned(&game, "linh_ho_tran_son", &[0.01, 0.99]).is_empty());
}

#[test]
fn public_rare_loot_private_rates_use_valid_supply_then_local_then_documented_defaults() {
    let mut game = game();
    assert_eq!(private_rate(&game, "XICH_LONG_GIAP_CHANCE"), 0.01);
    assert_eq!(private_rate(&game, "LINH_HO_HAC_THO_CHANCE"), 0.001);
    game["LocalRules"]["bossLoot"]["LINH_HO_HAC_THO_CHANCE"] = json!(0.2);
    game["LootRates"]["LINH_HO_HAC_THO_CHANCE"] = json!(0.1);
    assert_eq!(
        planned(&game, "linh_ho_tran_son", &[0.99, 0.09999]),
        [("ngua_hac_tho".into(), 1)]
    );
    assert!(planned(&game, "linh_ho_tran_son", &[0.99, 0.1]).is_empty());
    for invalid in [json!(-1), json!(2), json!("1"), Value::Null] {
        game["LootRates"]["LINH_HO_HAC_THO_CHANCE"] = invalid;
        assert_eq!(private_rate(&game, "LINH_HO_HAC_THO_CHANCE"), 0.2);
    }
    game["LootRates"]["LINH_HO_HAC_THO_CHANCE"] = json!(0);
    assert!(planned(&game, "linh_ho_tran_son", &[0.99, 0.]).is_empty());
}

#[test]
fn public_rare_loot_ma_bao_independent_numeric_books_and_clothing_boundaries() {
    let game = game();
    for (index, expected) in CLOTHING.iter().enumerate() {
        let mut stream = vec![0.99; 17];
        stream[1] = 0.049999;
        stream.insert(2, (index as f64 + 0.5) / 3.);
        assert_eq!(
            planned(&game, "song_duc_ma_bao", &stream),
            [(expected.to_string(), 1)]
        );
    }
    let numeric = [
        ("quan_dui", 0.05, 0),
        ("thanh_tam_y", 0.01, 2),
        ("bi_tich_phi_long_tai_thien", 0.02, 3),
        ("bi_tich_cuu_u_ma_trao", 0.02, 4),
        ("bi_tich_ma_hon_phe", 0.1, 5),
        ("bi_tich_nguyet_quang", 0.005, 6),
        ("bi_tich_kim_quang_cu_kiem", 0.1, 7),
        ("bi_tich_ngu_sac_than_chuong", 0.005, 8),
        ("bi_tich_loi_thuong_quan_dia", 0.01, 9),
        ("bi_tich_ngu_loi_thuong_vu", 0.005, 10),
        ("bi_tich_huyet_nguyet_am_thuc", 0.005, 11),
        ("bi_tich_am_huyet_ma_chuong", 0.005, 12),
        ("bi_tich_ngu_hoa_thuong_vu", 0.005, 13),
    ];
    for (id, chance, index) in numeric {
        let mut stream = vec![0.99; 17];
        stream[index] = chance - 1e-8;
        assert_eq!(
            planned(&game, "song_duc_ma_bao", &stream),
            [(id.to_string(), 1)]
        );
        stream[index] = chance;
        assert!(planned(&game, "song_duc_ma_bao", &stream).is_empty());
    }
}

#[test]
fn public_rare_loot_private_weapon_rows_are_independent_and_share_only_named_rate_keys() {
    let mut game = game();
    for (kind, rows, count, offset) in [
        ("song_duc_ma_bao", LEOPARD_WEAPONS.to_vec(), 17, 14),
        ("nhen_bach_ngoc", SPIDER_WEAPONS.to_vec(), 5, 0),
    ] {
        for (i, (item, key)) in rows.iter().enumerate() {
            game["LootRates"][*key] = json!(0.3);
            let mut stream = vec![0.99; count];
            stream[offset + i] = 0.29999;
            assert_eq!(planned(&game, kind, &stream), [(item.to_string(), 1)]);
            stream[offset + i] = 0.3;
            assert!(planned(&game, kind, &stream).is_empty());
        }
        for (_, key) in rows {
            game["LootRates"][key] = json!(1);
        }
        let out = drops(&game, kind, true, 1., || 0.99);
        assert_eq!(out.len(), if kind == "nhen_bach_ngoc" { 5 } else { 3 });
    }
}

#[test]
fn public_rare_loot_missing_catalog_does_not_reroll_clothing_or_create_unknown_items() {
    let mut game = game();
    game["ITEMS"]
        .as_object_mut()
        .unwrap()
        .remove("tuyet_son_kiem_y");
    let mut stream = vec![0.99; 17];
    stream[1] = 0.;
    stream.insert(2, 0.);
    assert!(planned(&game, "song_duc_ma_bao", &stream).is_empty());
    game["ITEMS"] = json!({});
    for kind in [
        "than_thu_xich_long",
        "linh_ho_tran_son",
        "song_duc_ma_bao",
        "nhen_bach_ngoc",
    ] {
        assert!(drops(&game, kind, true, 1., || 0.).is_empty());
    }
}

#[test]
fn public_rare_loot_bad_server_rng_is_rejected_and_quantities_are_bounded() {
    let game = game();
    for invalid in [-1., 1., f64::NAN, f64::INFINITY] {
        for kind in [
            "than_thu_xich_long",
            "linh_ho_tran_son",
            "song_duc_ma_bao",
            "nhen_bach_ngoc",
        ] {
            assert!(drops(&game, kind, true, 1., || invalid).is_empty());
        }
    }
    assert_eq!(
        drops(&game, "than_thu_xich_long", true, 10_000., || 0.99),
        vec![]
    );
    let out = drops(&game, "than_thu_xich_long", true, 10_000., || 0.);
    assert!(!out.is_empty());
    assert!(out.iter().all(|(_, qty)| *qty == 1000));
    let out = drops(&game, "than_thu_xich_long", true, 0.5, || 0.);
    assert!(!out.is_empty());
    assert!(out.iter().all(|(_, qty)| *qty == 1));
}

#[test]
fn public_rare_loot_does_not_duplicate_core_ranked_quest_or_other_owner_rewards() {
    let game = game();
    let forbidden = [
        "yeu_dan_cap_3",
        "yeu_huyet_cap_4",
        "yeu_huyet_cap_6",
        "tam_yeu_linh_boi",
        "ruong_phi_hanh",
        "tong_mon_lenh",
        "linh_thach",
        "huyen_thiet_khoang",
    ];
    for kind in [
        "than_thu_xich_long",
        "linh_ho_tran_son",
        "song_duc_ma_bao",
        "nhen_bach_ngoc",
    ] {
        assert!(drops(&game, kind, true, 1., || 0.)
            .iter()
            .all(|(id, _)| !forbidden.contains(&id.as_str())));
    }
}

#[tokio::test]
async fn public_rare_loot_death_draft_adapter_discards_loot_and_packets_on_account_rollback() {
    use crate::state::{test_support, GroundLoot};
    use crate::systems::combat::{send_to_player, CombatDraft};
    let state = test_support::state();
    let mut p = test_support::player(&state);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    p.tx = tx;
    super::super::enroll_combat_player(&state, &p);
    state.try_save_accounts().unwrap();
    let room_ref = state.get_or_create_room("tan_vien", 1);
    let mut room = room_ref.read().await.clone();
    room.players.insert(p.id.clone(), p);
    let plan = drops(&state.game_data, "than_thu_xich_long", true, 1., || 0.);
    assert!(!plan.is_empty());
    for fail in [true, false] {
        test_support::fail_writes(&state, fail);
        let mut draft = CombatDraft::new(&room);
        draft.room.players.get_mut("test-player").unwrap().save["totalKills"] = json!(1);
        for (i, (item, qty)) in plan.iter().enumerate() {
            let id = format!("rare-test-{i}");
            draft.room.loot.insert(
                id.clone(),
                GroundLoot {
                    id,
                    item_id: item.clone(),
                    qty: *qty,
                    x: 100.,
                    y: 100.,
                    owner_id: Some("test-player".into()),
                    expires_at_ms: 180_000,
                },
            );
        }
        send_to_player(
            &draft.room.players["test-player"],
            &json!({"op":"loot","testRare":true}),
        );
        assert_eq!(
            draft.publish(&state, &mut room, "test.public.rare.death"),
            !fail
        );
        if fail {
            assert!(room.loot.is_empty());
            assert!(rx.try_recv().is_err());
        }
    }
    assert_eq!(room.loot.len(), plan.len());
    assert!(rx.try_recv().is_ok());
    assert!(rx.try_recv().is_err());
    assert_eq!(
        test_support::saved_accounts(&state)[0].save["totalKills"],
        1
    );
}
