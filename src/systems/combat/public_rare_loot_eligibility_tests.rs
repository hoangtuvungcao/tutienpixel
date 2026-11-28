use super::*;

fn fixture() -> Arc<AppState> {
    let mut state = crate::state::test_support::state();
    let mutable = Arc::get_mut(&mut state).unwrap();
    mutable.game_data["LootRates"] = json!({
        "NHEN_HOA_KIM_THUONG_CHANCE":1.0,
        "NHEN_HOANG_LOI_THUONG_CHANCE":1.0,
        "NHEN_BANG_LINH_KIEM_CHANCE":1.0,
        "NHEN_THANH_TIEU_CHANCE":1.0,
        "NHEN_HAC_VU_CHANCE":1.0
    });
    mutable.world_data["ChinhDao"]["SAP_CO"] = json!({});
    for module in ["TheTu", "HopHoan", "NhoTu", "HuyetTu", "DocTu", "ThienTu"] {
        mutable.world_data[module]["MO"] = json!(true);
    }
    for item in [
        "hoa_kim_thuong",
        "hoang_loi_thuong",
        "bang_linh_kiem",
        "thanh_tieu_ngoc_cam",
        "hac_vu_ma_phien",
    ] {
        assert!(mutable.game_data["ITEMS"][item].is_object(), "{item}");
    }
    state
}

#[test]
fn public_rare_loot_live_spider_gate_respects_pending_and_closed_dao_without_changing_rolls() {
    let mut state = fixture();
    let mutable = Arc::get_mut(&mut state).unwrap();
    mutable.world_data["ChinhDao"]["SAP_CO"] = json!({"doc":{"do":["hoa_kim_thuong"]}});
    mutable.world_data["DocTu"]["MO"] = json!(false);
    mutable.world_data["TheTu"]["VU_KHI"] = json!(["hoang_loi_thuong"]);
    mutable.world_data["TheTu"]["MO"] = json!(false);
    let mut draws = 0;
    let drops = plan_public_rare_loot(&state, "male", "nhen_bach_ngoc", true, 1.0, || {
        draws += 1;
        0.0
    });
    assert_eq!(
        draws, 5,
        "the five public base trials retain their RNG order"
    );
    assert!(!drops.iter().any(|(id, _)| id == "hoa_kim_thuong"));
    assert!(!drops.iter().any(|(id, _)| id == "hoang_loi_thuong"));
    assert_eq!(drops.len(), 3);

    let mutable = Arc::get_mut(&mut state).unwrap();
    mutable.world_data["DocTu"]["MO"] = json!(true);
    mutable.world_data["TheTu"]["MO"] = json!(true);
    assert_eq!(
        plan_public_rare_loot(&state, "male", "nhen_bach_ngoc", true, 1.0, || 0.0).len(),
        5,
        "opening the registered paths restores their eligible drops"
    );
}

#[test]
fn public_rare_loot_live_spider_gate_does_not_rewrite_other_boss_branches_or_artificial_spawns() {
    let mut state = fixture();
    let mutable = Arc::get_mut(&mut state).unwrap();
    mutable.world_data["ChinhDao"]["SAP_CO"] = json!({"doc":{"do":["hoang_loi_thuong"]}});
    mutable.world_data["DocTu"]["MO"] = json!(false);
    assert!(!super::super::inventory::dao_drop_allowed(
        &state,
        "hoang_loi_thuong"
    ));
    let drops = plan_public_rare_loot(&state, "male", "song_duc_ma_bao", true, 1.0, || 0.0);
    assert!(drops.iter().any(|(id, _)| id == "hoang_loi_thuong"));
    assert!(
        plan_public_rare_loot(&state, "male", "nhen_bach_ngoc", false, 1.0, || {
            panic!("an artificial spawn must not roll")
        })
        .is_empty()
    );
}
