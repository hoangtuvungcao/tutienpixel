//! Lossless server implementation of public Inventory.HOP/hopPool/moHop.
//!
//! Provenance: archived public bundle `7b5c47a2d0ae0a31.js`, Inventory in
//! module #2 (`Inventory.HOP`). Dao filters use ChinhDao.khoaVat,
//! ChinhDao.choRoi and the registered dao modules materialized in world_data.
//! This module only commits p.save after all draws and grants pass preflight;
//! its caller must durably persist before sending state or a success response.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::remove_bag_item;
use rand::Rng;
use serde_json::{json, Value};
use std::sync::OnceLock;

const MAX_STACK: u64 = 9999;

// The public materializer does not export Inventory.HOP. This is the complete
// seven-box catalogue, including omitted-property defaults in moHop. In the
// original u and m refer to the same six-outfit array, expanded here verbatim.
const PUBLIC_HOP: &str = r#"{
  "hop_van_bao": [
    {"ten":"Y bào","pool":["nam_luyen_khi_huyet_anh","nam_luyen_khi_bach_y","nam_luyen_khi_tu_quang","nu_luyen_khi_hac_y","nu_luyen_khi_thanh_y","nu_luyen_khi_y_nu"]},
    {"ten":"Vũ khí Trúc Cơ Sơ Kỳ","pool":["luc_tinh_kiem","cung_linh","huyet_ma_liem","phi_dao","sao_ngoc_luu","bach_loi_tien","huyen_thiet_phu","huyet_ma_phu","ma_tri_mac","man_tuong_quyen_sao","mi_huong_linh","huyen_thiet_trong_kiem","thanh_xa_truong","tu_kim_bat"]},
    {"ten":"Vũ khí Luyện Khí tầng 10","pool":["quat_phong","thiet_cot_nha_no","luc_doc_cham","truc_tieu","xich_viem_song_kich","nhuyen_tien"]}
  ],
  "ruong_khoi_loi":[{"ten":"Khôi lỗi","khoa":false,"uuTienChuaCo":false,"pool":["khoi_loi_bich_moc","khoi_loi_huyen_thiet","khoi_loi_yeu_cot","thi_khoi_thanh","thi_khoi_dong","thi_khoi_bach"]}],
  "ruong_phi_hanh":[{"ten":"Pháp khí phi hành","khoa":false,"pool":["kim_phi_kiem","tham_than","huyet_nguyet_ung"]}],
  "hop_qua_tan_thu":[{"ten":"Quà tân thủ","uuTienChuaCo":false,"pool":["nguu_sung","nanh_ho","manh_yeu_dan_cap_3","linh_thach"],"soLuong":{"linh_thach":[2000,3000]},"ep":[{"canhGioi":"luyen_khi_","item":"manh_yeu_dan_cap_3"}]}],
  "hop_y_phuc":[{"ten":"Y bào","pool":["nam_luyen_khi_huyet_anh","nam_luyen_khi_bach_y","nam_luyen_khi_tu_quang","nu_luyen_khi_hac_y","nu_luyen_khi_thanh_y","nu_luyen_khi_y_nu"]}],
  "hop_ngoai_trang":[{"ten":"Ngoại Trang","khoa":false,"khoaTheoHop":true,"pool":["nam_luyen_khi_huyet_anh","nam_luyen_khi_bach_y","nam_luyen_khi_tu_quang","nu_luyen_khi_hac_y","nu_luyen_khi_thanh_y","nu_luyen_khi_y_nu"]}],
  "hop_bi_tich_hau_ky":[{"ten":"Bí tịch Hậu Kỳ","pool":["bi_tich_tieu_canh_kiem_tran","bi_tich_huyet_nguyet_luan_liem","bi_tich_anh_dao_phong_tran","bi_tich_kim_long_phap_tuong","bi_tich_thien_dia_vi_ky","bi_tich_huyet_nguyet_luan_liem_huyet","bi_tich_cuu_doc_on_dich","bi_tich_dai_nhat_kim_cuong"]}]
}"#;

fn catalogue() -> &'static Value {
    static CATALOGUE: OnceLock<Value> = OnceLock::new();
    CATALOGUE.get_or_init(|| serde_json::from_str(PUBLIC_HOP).expect("public HOP catalogue"))
}

fn fail(reason: &str, why: &str) -> Value {
    json!({"ok":false,"reason":reason,"why":why})
}

fn positive_count(save: &Value, id: &str) -> u64 {
    save["bag"][id].as_u64().unwrap_or(0)
}

fn module_name(dao: &str) -> Option<&'static str> {
    Some(match dao {
        "the" => "TheTu",
        "hop" => "HopHoan",
        "nho" => "NhoTu",
        "huyet" => "HuyetTu",
        "doc" => "DocTu",
        "thien" => "ThienTu",
        _ => return None,
    })
}

fn dao_open(state: &AppState, dao: &str) -> bool {
    module_name(dao)
        .map(|module| state.world_data[module]["MO"].as_bool() == Some(true))
        .unwrap_or(true)
}

fn sap_co(state: &AppState, dao: &str) -> bool {
    state.world_data["ChinhDao"]["SAP_CO"].get(dao).is_some() && !dao_open(state, dao)
}

/// Exact Inventory.daoOk/ChinhDao.khoaVat gate shared with equipment changes.
/// Relic possession is authoritative; a saved/client `flags.dao` is not proof.
/// Closed registered dao and SAP_CO are deliberately distinct public concepts.
pub(super) fn dao_allowed(state: &AppState, p: &OnlinePlayer, def: &Value) -> bool {
    let Some(required) = def["requireDao"].as_str().filter(|s| !s.is_empty()) else {
        return true;
    };
    let rules = &state.world_data["ChinhDao"];
    let known = |dao: &str| {
        rules["DAO"]
            .as_array()
            .is_some_and(|list| list.iter().any(|entry| entry.as_str() == Some(dao)))
    };
    let carries = |dao: &str| {
        rules["VAT"][dao]
            .as_str()
            .or_else(|| rules["TIN_VAT_DAO"][dao].as_str())
            .is_some_and(|item| positive_count(&p.save, item) > 0)
    };
    if required == "chinh_ma" {
        return rules["DAO"]
            .as_array()
            .is_some_and(|list| list.iter().filter_map(Value::as_str).any(carries));
    }
    if sap_co(state, required) {
        return false;
    }
    !known(required) || carries(required)
}

fn contains(list: &Value, id: &str) -> bool {
    list.as_array()
        .is_some_and(|items| items.iter().any(|entry| entry.as_str() == Some(id)))
}

/// Public ChinhDao.choRoi, used only for book entries by Inventory.hopPool.
pub(super) fn book_drop_allowed(state: &AppState, id: &str) -> bool {
    let rules = &state.world_data["ChinhDao"];
    if rules["SAP_CO"].as_object().is_some_and(|pending| {
        pending
            .iter()
            .any(|(dao, def)| sap_co(state, dao) && contains(&def["do"], id))
    }) {
        return false;
    }
    // TheTu/HopHoan use CHIEU_* lists; their materialized Skills_DEFS carry
    // the same book->dao mapping. Other registered modules use that mapping
    // directly, including legacyBook aliases.
    let skill_dao = state.game_data["Skills_DEFS"]
        .as_object()
        .and_then(|skills| {
            skills.values().find(|skill| {
                skill["book"].as_str() == Some(id) || skill["legacyBook"].as_str() == Some(id)
            })
        })
        .and_then(|skill| skill["dao"].as_str());
    for dao in ["the", "hop", "nho", "huyet", "doc", "thien"] {
        let module = &state.world_data[module_name(dao).unwrap()];
        if (contains(&module["KHOA_CHO"], id)
            || contains(&module["VU_KHI"], id)
            || skill_dao == Some(dao))
            && !dao_open(state, dao)
        {
            return false;
        }
    }
    true
}

fn pool(state: &AppState, p: &OnlinePlayer, group: &Value) -> Vec<String> {
    let gender = p.appearance["gender"].as_str().unwrap_or("male");
    group["pool"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|id| {
            let Some(def) = state.game_data["ITEMS"].get(*id) else {
                return false;
            };
            def["requireGender"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|required| required == gender)
                .unwrap_or(true)
                && dao_allowed(state, p, def)
                && (def["type"].as_str() != Some("bi_tich") || book_drop_allowed(state, id))
        })
        .map(str::to_owned)
        .collect()
}

fn owns(state: &AppState, save: &Value, id: &str) -> bool {
    positive_count(save, id) > 0
        || save["flags"]["linhNgo"][id].as_u64() == Some(1)
        // Earlier server cultivation saves used this boolean instead of the
        // public numeric linhNgo map. Read that server-owned legacy marker so
        // existing players keep the same missing-book priority after upgrade.
        || (state.game_data["ITEMS"][id]["type"].as_str() == Some("bi_tich")
            && save["flags"][format!("learned_{id}")].as_bool() == Some(true))
        || (state.game_data["ITEMS"][id]["slot"]
            .as_str()
            .is_some_and(|slot| !slot.is_empty())
            && save["equipment"]
                .as_object()
                .is_some_and(|equipment| equipment.values().any(|item| item.as_str() == Some(id))))
}

fn capacity(save: &Value) -> u64 {
    // bagSlots is the server's existing canonical/migrated capacity. Preserve
    // purchased slots there; old saves without it use the public flag formula.
    save["bagSlots"]
        .as_u64()
        .map(|n| n.clamp(90, 300))
        .unwrap_or_else(|| {
            90 + save["flags"]["oTuiThem"]
                .as_u64()
                .unwrap_or(0)
                .saturating_add(save["flags"]["oTuiVatPham"].as_u64().unwrap_or(0))
                .min(210)
        })
}

fn add_reward(state: &AppState, save: &mut Value, reward: &Value) -> Result<(), Value> {
    let id = reward["item"].as_str().unwrap_or("");
    let qty = reward["n"].as_u64().unwrap_or(0);
    if id == "linh_thach" {
        let stones = save["stones"]
            .as_i64()
            .filter(|n| *n >= 0)
            .ok_or_else(|| fail("so_luong_khong_hop_le", "Số Linh Thạch chưa hợp lệ."))?;
        let next = i64::try_from(qty)
            .ok()
            .and_then(|qty| stones.checked_add(qty))
            .ok_or_else(|| fail("so_luong_qua_lon", "Linh Thạch đã tới giới hạn."))?;
        save["stones"] = json!(next);
        return Ok(());
    }
    let old = match save["bag"].get(id) {
        Some(value) => value
            .as_u64()
            .ok_or_else(|| fail("so_luong_khong_hop_le", "Số vật phẩm chưa hợp lệ."))?,
        None => 0,
    };
    let next = old
        .checked_add(qty)
        .filter(|n| *n <= MAX_STACK)
        .ok_or_else(|| fail("tui_day", "Vật phẩm đã tới giới hạn cộng dồn."))?;
    let used = save["bag"]
        .as_object()
        .map(|bag| {
            bag.iter()
                .filter(|(id, qty)| {
                    qty.as_u64().unwrap_or(0) > 0 && state.game_data["ITEMS"].get(*id).is_some()
                })
                .count() as u64
        })
        .unwrap_or(0);
    if old == 0 && used >= capacity(save) {
        return Err(fail("tui_day", "Túi đồ đầy — hãy chừa chỗ nhận quà."));
    }
    let bound = save["bound"][id].as_u64().unwrap_or(0).min(old);
    if !save["bag"].is_object() {
        save["bag"] = json!({});
    }
    save["bag"][id] = json!(next);
    if reward["khoa"].as_bool() == Some(true) {
        if !save["bound"].is_object() {
            save["bound"] = json!({});
        }
        save["bound"][id] = json!(bound + qty);
    }
    Ok(())
}

/// Open exactly one box using server randomness. No packets are emitted here.
pub(super) fn open_box(state: &AppState, p: &mut OnlinePlayer, item: &str) -> Value {
    open_box_with_rng(state, p, item, || rand::thread_rng().gen::<f64>())
}

fn open_box_with_rng<F: FnMut() -> f64>(
    state: &AppState,
    p: &mut OnlinePlayer,
    item: &str,
    mut random: F,
) -> Value {
    let Some(groups) = catalogue()[item].as_array() else {
        return fail("khong_phai_hop", "Không phải hộp quà.");
    };
    if positive_count(&p.save, item) == 0 {
        return fail("khong_co_trong_tui", "Không có hộp này trong túi.");
    }
    let bound_box = p.save["bound"][item].as_u64().unwrap_or(0) > 0;
    let mut rewards = Vec::with_capacity(groups.len());
    for group in groups {
        let mut choices = pool(state, p, group);
        if choices.is_empty() {
            return fail("hop_rong", "Hộp không có phần thưởng phù hợp.");
        }
        let forced = group["ep"]
            .as_array()
            .and_then(|entries| {
                entries.iter().find_map(|entry| {
                    let prefix = entry["canhGioi"].as_str()?;
                    p.save["realm"]
                        .as_str()
                        .unwrap_or("")
                        .starts_with(prefix)
                        .then(|| entry["item"].as_str())
                        .flatten()
                })
            })
            .filter(|item| choices.iter().any(|choice| choice == item));
        let (selected, duplicate) = if let Some(forced) = forced {
            let selected = forced.to_owned();
            choices = vec![selected.clone()];
            (selected, false)
        } else {
            let prefer_missing = group["uuTienChuaCo"].as_bool() != Some(false);
            let missing = if prefer_missing {
                choices
                    .iter()
                    .filter(|item| !owns(state, &p.save, item))
                    .cloned()
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let candidates = if missing.is_empty() {
                &choices
            } else {
                &missing
            };
            let index =
                ((random() * candidates.len() as f64).floor() as usize).min(candidates.len() - 1);
            (
                candidates[index].clone(),
                prefer_missing && missing.is_empty(),
            )
        };
        let mut quantity = 1;
        if let Some(range) = group["soLuong"][&selected].as_array() {
            let (Some(min), Some(max)) = (
                range.first().and_then(Value::as_u64),
                range.get(1).and_then(Value::as_u64),
            ) else {
                return fail("hop_rong", "Bảng phần thưởng chưa hợp lệ.");
            };
            let Some(width) = max.checked_sub(min).and_then(|n| n.checked_add(1)) else {
                return fail("hop_rong", "Bảng phần thưởng chưa hợp lệ.");
            };
            quantity = min + ((random() * width as f64).floor() as u64).min(width - 1);
        }
        let bound = selected != "linh_thach"
            && (group["khoa"].as_bool() != Some(false)
                || bound_box && group["khoaTheoHop"].as_bool() == Some(true));
        rewards.push(json!({"ten":group["ten"],"item":selected,"trung":duplicate,"pool":choices,"khoa":bound,"n":quantity}));
    }
    let mut next = p.save.clone();
    if !remove_bag_item(&mut next, item, 1) {
        return fail("khong_co_trong_tui", "Không có hộp này trong túi.");
    }
    for reward in &rewards {
        if let Err(error) = add_reward(state, &mut next, reward) {
            return error;
        }
    }
    p.save = next;
    json!({"ok":true,"ket":rewards})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    fn fixture() -> (std::sync::Arc<AppState>, OnlinePlayer) {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save["bag"] = json!({});
        p.save["bound"] = json!({});
        p.save["stones"] = json!(0);
        p.save["realm"] = json!("pham_nhan");
        (state, p)
    }

    #[test]
    fn complete_public_catalogue_references_real_items_and_book_rules() {
        let (state, p) = fixture();
        assert_eq!(catalogue().as_object().unwrap().len(), 7);
        for (id, groups) in catalogue().as_object().unwrap() {
            assert!(state.game_data["ITEMS"].get(id).is_some(), "{id}");
            for group in groups.as_array().unwrap() {
                for entry in group["pool"].as_array().unwrap() {
                    assert!(
                        state.game_data["ITEMS"]
                            .get(entry.as_str().unwrap())
                            .is_some(),
                        "{entry}"
                    );
                }
                assert!(!pool(&state, &p, group).is_empty());
            }
        }
        let books = pool(&state, &p, &catalogue()["hop_bi_tich_hau_ky"][0]);
        assert_eq!(
            books,
            vec![
                "bi_tich_tieu_canh_kiem_tran",
                "bi_tich_huyet_nguyet_luan_liem",
                "bi_tich_thien_dia_vi_ky",
                "bi_tich_huyet_nguyet_luan_liem_huyet"
            ]
        );
    }

    #[test]
    fn unknown_or_absent_box_does_not_change_save_or_emit_state() {
        let (state, mut p) = fixture();
        let before = p.save.clone();
        assert_eq!(
            open_box_with_rng(&state, &mut p, "invented", || 0.0)["reason"],
            "khong_phai_hop"
        );
        assert_eq!(
            open_box_with_rng(&state, &mut p, "hop_y_phuc", || 0.0)["reason"],
            "khong_co_trong_tui"
        );
        assert_eq!(p.save, before);
        assert_eq!(p.state_q, 1);
    }

    #[test]
    fn gender_filter_and_equipped_ownership_prefer_missing_outfits() {
        let (state, mut p) = fixture();
        p.appearance["gender"] = json!("female");
        p.save["bag"] = json!({"hop_y_phuc":1,"nu_luyen_khi_thanh_y":1});
        p.save["equipment"]["ao"] = json!("nu_luyen_khi_hac_y");
        let result = open_box_with_rng(&state, &mut p, "hop_y_phuc", || 0.0);
        assert_eq!(result["ok"], true);
        assert_eq!(result["ket"][0]["item"], "nu_luyen_khi_y_nu");
        assert_eq!(result["ket"][0]["trung"], false);
        assert_eq!(result["ket"][0]["pool"].as_array().unwrap().len(), 3);
        assert_eq!(p.save["bound"]["nu_luyen_khi_y_nu"], 1);
        assert!(p.save["bag"].get("hop_y_phuc").is_none());
    }

    #[test]
    fn understood_books_count_as_owned_and_all_owned_sets_duplicate() {
        let (state, mut p) = fixture();
        p.save["bag"] = json!({"hop_bi_tich_hau_ky":2});
        p.save["flags"]["linhNgo"] = json!({"bi_tich_tieu_canh_kiem_tran":1,"bi_tich_huyet_nguyet_luan_liem":1,"bi_tich_thien_dia_vi_ky":1});
        let first = open_box_with_rng(&state, &mut p, "hop_bi_tich_hau_ky", || 0.0);
        assert_eq!(
            first["ket"][0]["item"],
            "bi_tich_huyet_nguyet_luan_liem_huyet"
        );
        assert_eq!(first["ket"][0]["trung"], false);
        let second = open_box_with_rng(&state, &mut p, "hop_bi_tich_hau_ky", || 0.0);
        assert_eq!(second["ket"][0]["item"], "bi_tich_tieu_canh_kiem_tran");
        assert_eq!(second["ket"][0]["trung"], true);
    }

    #[test]
    fn legacy_understood_book_markers_preserve_missing_priority_and_duplicate_fallback() {
        let (state, mut p) = fixture();
        p.save["bag"] = json!({"hop_bi_tich_hau_ky":2});
        p.save["flags"]["learned_bi_tich_tieu_canh_kiem_tran"] = json!(true);
        p.save["flags"]["learned_bi_tich_huyet_nguyet_luan_liem"] = json!("true");
        let first = open_box_with_rng(&state, &mut p, "hop_bi_tich_hau_ky", || 0.0);
        assert_eq!(first["ket"][0]["item"], "bi_tich_huyet_nguyet_luan_liem");
        assert_eq!(first["ket"][0]["trung"], false);
        for book in pool(&state, &p, &catalogue()["hop_bi_tich_hau_ky"][0]) {
            p.save["flags"][format!("learned_{book}")] = json!(true);
        }
        let second = open_box_with_rng(&state, &mut p, "hop_bi_tich_hau_ky", || 0.0);
        assert_eq!(second["ket"][0]["item"], "bi_tich_tieu_canh_kiem_tran");
        assert_eq!(second["ket"][0]["trung"], true);
        assert!(p.save["flags"].get("linhNgo").is_none());
    }

    #[test]
    fn beginner_realm_prefix_forces_fragment_without_using_randomness() {
        let (state, mut p) = fixture();
        p.save["realm"] = json!("luyen_khi_13");
        p.save["bag"] = json!({"hop_qua_tan_thu":1});
        p.save["bound"] = json!({"hop_qua_tan_thu":1});
        let result = open_box_with_rng(&state, &mut p, "hop_qua_tan_thu", || panic!("forced draw"));
        assert_eq!(result["ket"][0]["item"], "manh_yeu_dan_cap_3");
        assert_eq!(result["ket"][0]["pool"], json!(["manh_yeu_dan_cap_3"]));
        assert_eq!(p.save["bound"]["manh_yeu_dan_cap_3"], 1);
        assert!(p.save["bound"].get("hop_qua_tan_thu").is_none());
    }

    #[test]
    fn currency_quantity_is_uniform_inclusive_and_not_an_inventory_item() {
        for (sample, expected) in [(0.0, 2000), (0.5, 2500), (1.0, 3000)] {
            let (state, mut p) = fixture();
            p.save["bag"] = json!({"hop_qua_tan_thu":1});
            let mut rolls = [0.99, sample].into_iter();
            let result =
                open_box_with_rng(&state, &mut p, "hop_qua_tan_thu", || rolls.next().unwrap());
            assert_eq!(result["ket"][0]["n"], expected);
            assert_eq!(result["ket"][0]["khoa"], false);
            assert_eq!(p.save["stones"], expected);
            assert!(p.save["bag"].get("linh_thach").is_none());
        }
    }

    #[test]
    fn public_binding_rules_propagate_only_for_outfit_box() {
        for (id, bound, expected) in [
            ("hop_ngoai_trang", 0, false),
            ("hop_ngoai_trang", 1, true),
            ("ruong_khoi_loi", 1, false),
            ("ruong_phi_hanh", 1, false),
        ] {
            let (state, mut p) = fixture();
            p.save["bag"][id] = json!(1);
            p.save["bound"][id] = json!(bound);
            let result = open_box_with_rng(&state, &mut p, id, || 0.0);
            assert_eq!(result["ok"], true, "{id}");
            let reward = &result["ket"][0];
            assert_eq!(reward["khoa"], expected, "{id}");
            assert_eq!(
                p.save["bound"][reward["item"].as_str().unwrap()]
                    .as_u64()
                    .unwrap_or(0),
                u64::from(expected)
            );
        }
    }

    #[test]
    fn puppet_box_does_not_prefer_missing_or_enforce_reward_realm() {
        let (state, mut p) = fixture();
        p.save["bag"] = json!({"ruong_khoi_loi":1,"khoi_loi_bich_moc":1});
        let result = open_box_with_rng(&state, &mut p, "ruong_khoi_loi", || 0.0);
        assert_eq!(result["ket"][0]["item"], "khoi_loi_bich_moc");
        assert_eq!(result["ket"][0]["trung"], false);
        assert_eq!(p.save["bag"]["khoi_loi_bich_moc"], 2);
    }

    #[test]
    fn token_gate_ignores_claimed_dao_and_distinguishes_pending_from_registered() {
        let (state, mut p) = fixture();
        p.save["flags"]["dao"] = json!("chinh");
        assert!(!dao_allowed(&state, &p, &json!({"requireDao":"chinh"})));
        p.save["bag"]["kiem_hap"] = json!(1);
        assert!(dao_allowed(&state, &p, &json!({"requireDao":"chinh"})));
        assert!(dao_allowed(&state, &p, &json!({"requireDao":"chinh_ma"})));
        p.save["bag"]["van_doc_ho_lo"] = json!(1);
        assert!(!dao_allowed(&state, &p, &json!({"requireDao":"doc"})));
        p.save["bag"]["thiet_hoan"] = json!(1);
        assert!(dao_allowed(&state, &p, &json!({"requireDao":"the"})));
        assert!(!book_drop_allowed(&state, "bi_tich_kim_long_phap_tuong"));
    }

    fn fill_bag(state: &AppState, p: &mut OnlinePlayer, count: usize) {
        let mut ids = state.game_data["ITEMS"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|id| {
                !id.starts_with("hop_")
                    && !id.starts_with("nam_luyen_khi_")
                    && !id.starts_with("nu_luyen_khi_")
                    && !["linh_thach", "cung_linh", "quat_phong"].contains(&id.as_str())
            })
            .take(count);
        for id in &mut ids {
            p.save["bag"][id] = json!(1);
        }
    }

    #[test]
    fn multi_reward_capacity_failure_rolls_back_box_binding_and_prior_grants() {
        let (state, mut p) = fixture();
        fill_bag(&state, &mut p, 89);
        p.save["bag"]["hop_van_bao"] = json!(1);
        p.save["bound"]["hop_van_bao"] = json!(1);
        let before = p.save.clone();
        let result = open_box_with_rng(&state, &mut p, "hop_van_bao", || 0.0);
        assert_eq!(result["ok"], false);
        assert_eq!(result["reason"], "tui_day");
        assert_eq!(p.save, before);
    }

    #[test]
    fn consumed_last_box_frees_a_slot_and_canonical_purchased_capacity_is_kept() {
        let (state, mut p) = fixture();
        fill_bag(&state, &mut p, 90);
        p.save["bagSlots"] = json!(91);
        p.save["bag"]["hop_y_phuc"] = json!(1);
        assert_eq!(
            open_box_with_rng(&state, &mut p, "hop_y_phuc", || 0.0)["ok"],
            true
        );
        assert_eq!(p.save["bagSlots"], 91);
        assert_eq!(p.save["bag"].as_object().unwrap().len(), 91);
        let legacy = json!({"flags":{"oTuiThem":2,"oTuiVatPham":3}});
        assert_eq!(capacity(&legacy), 95);
    }

    #[test]
    fn stack_and_currency_overflow_leave_the_box_untouched() {
        let (state, mut p) = fixture();
        p.save["bag"] = json!({"ruong_khoi_loi":1,"khoi_loi_bich_moc":9999});
        let before = p.save.clone();
        assert_eq!(
            open_box_with_rng(&state, &mut p, "ruong_khoi_loi", || 0.0)["ok"],
            false
        );
        assert_eq!(p.save, before);
        p.save["bag"] = json!({"hop_qua_tan_thu":1});
        p.save["stones"] = json!(i64::MAX);
        let before = p.save.clone();
        assert_eq!(
            open_box_with_rng(&state, &mut p, "hop_qua_tan_thu", || 0.99)["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
}
