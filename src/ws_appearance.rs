//! The public renderer accepts a small appearance schema. Client configuration
//! objects also contain local effects and progress; those never become account
//! fields or get relayed to every other player.
use crate::state::{get_realm_stats, AccountRecord, AppState, OnlinePlayer};
use crate::systems::{
    combat,
    inventory::{appearance_choice_valid_for, realm_at_least},
};
use serde_json::{json, Value};

const COSMETICS: [(&str, &str); 10] = [
    ("hair", "dao_ke"),
    ("hairColor", "hac"),
    ("beard", "none"),
    ("eyeColor", "brown"),
    ("shoes", "ink"),
    ("skin", "light"),
    ("hat", "none"),
    ("bag", "none"),
    ("accessory", "none"),
    ("outfit", "nam_luyen_khi_thanh_van"),
];

fn gender(raw: &Value) -> &str {
    match raw["gender"].as_str() {
        Some("female") => "female",
        _ => "male",
    }
}

fn default_choice(state: &AppState, sex: &str, field: &str, preferred: &str) -> String {
    let empty = json!({"realm":"pham_nhan"});
    if appearance_choice_valid_for(state, sex, &empty, field, &json!(preferred)) {
        return preferred.into();
    }
    let key = match field {
        "hair" => "HAIRS",
        "outfit" => "BO_TAN_THU",
        _ => return preferred.into(),
    };
    state.game_data["OPTIONS"][key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|choice| choice.as_str().or_else(|| choice["id"].as_str()))
        .find(|id| appearance_choice_valid_for(state, sex, &empty, field, &json!(id)))
        .unwrap_or(preferred)
        .into()
}

pub(super) fn creation(state: &AppState, raw: &Value) -> Result<Value, &'static str> {
    if !raw.is_object() {
        return Err("Thông tin nhân vật không hợp lệ.");
    }
    let name = raw["name"].as_str().unwrap_or("ĐạoHữu").trim();
    if !(3..=12).contains(&name.chars().count())
        || !name.chars().all(char::is_alphanumeric)
        || !name.chars().next().is_some_and(char::is_alphabetic)
    {
        return Err("Tên nhân vật phải có 3–12 chữ hoặc số và bắt đầu bằng chữ.");
    }
    if raw
        .get("gender")
        .is_some_and(|value| !matches!(value.as_str(), Some("male" | "female")))
    {
        return Err("Giới tính nhân vật không hợp lệ.");
    }
    let sex = gender(raw);
    let save = json!({"realm":"pham_nhan"});
    let mut result =
        json!({"name":name,"gender":sex,"realm":"Phàm Nhân","aura":"none","weapon":"none"});
    for (field, preferred) in COSMETICS {
        // eyeColor is the active protocol; accept the old spelling without
        // letting two independently supplied values disagree.
        let supplied = raw
            .get(field)
            .or_else(|| (field == "eyeColor").then(|| raw.get("eyes")).flatten());
        let value = supplied
            .cloned()
            .unwrap_or_else(|| json!(default_choice(state, sex, field, preferred)));
        if !appearance_choice_valid_for(state, sex, &save, field, &value) {
            return Err("Ngoại hình không hợp lệ hoặc chưa được mở khóa.");
        }
        if field == "outfit"
            && !state.game_data["OPTIONS"]["BO_TAN_THU"]
                .as_array()
                .is_some_and(|choices| {
                    choices.iter().any(|choice| {
                        choice["id"] == value && choice["gender"].as_str() == Some(sex)
                    })
                })
        {
            return Err("Ngoại trang tân thủ không hợp lệ.");
        }
        result[field] = value;
    }
    Ok(result)
}

fn equipped<'a>(state: &AppState, save: &'a Value, sex: &str, slot: &str) -> Option<&'a str> {
    let id = save["equipment"][slot].as_str()?;
    let item = &state.game_data["ITEMS"][id];
    (id.len() <= 64
        && item["slot"].as_str() == Some(slot)
        && item["requireGender"]
            .as_str()
            .is_none_or(|gender| gender == sex)
        && item["requireRealm"].as_str().is_none_or(|required| {
            realm_at_least(save["realm"].as_str().unwrap_or("pham_nhan"), required)
        }))
    .then_some(id)
}

/// Also clean accounts created before the transport enforced its schema. A
/// successful spawn persists this normalized form in the existing transaction.
pub(super) fn public(state: &AppState, account: &AccountRecord) -> Value {
    normalized(state, &account.appearance, &account.save, &account.username)
}

pub(super) fn refresh(state: &AppState, player: &mut OnlinePlayer) {
    player.appearance = normalized(state, &player.appearance, &player.save, &player.name);
}

fn normalized(state: &AppState, raw: &Value, save: &Value, username: &str) -> Value {
    let sex = gender(raw);
    let realm = get_realm_stats(save["realm"].as_str().unwrap_or("pham_nhan"));
    let name: String = raw["name"]
        .as_str()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(username)
        .chars()
        .filter(|ch| !ch.is_control())
        .take(64)
        .collect();
    let mut result = json!({"name":name,"gender":sex,"realm":realm.name,"realmId":realm.id,
        "weapon":"none","fly":"none","aura":if realm.id.starts_with("truc_co") || realm.id == "gia_dan" || realm.id.starts_with("ket_dan") { "qi_ring" } else { "none" }});
    for (field, preferred) in COSMETICS {
        let supplied = raw
            .get(field)
            .or_else(|| (field == "eyeColor").then(|| raw.get("eyes")).flatten());
        result[field] = supplied
            .filter(|value| appearance_choice_valid_for(state, sex, save, field, value))
            .cloned()
            .unwrap_or_else(|| json!(default_choice(state, sex, field, preferred)));
    }
    result["baseOutfit"] = result["outfit"].clone();
    result["outfit"] = json!("quan_dui");
    result["hat"] = json!("none");
    for (slot, field, art) in [
        ("ao", "outfit", "outfitArt"),
        ("mu", "hat", "hatArt"),
        ("vu_khi", "weapon", "id"),
        ("phi_hanh", "fly", "id"),
    ] {
        if let Some(id) = equipped(state, save, sex, slot) {
            result[field] = json!(state.game_data["ITEMS"][id][art].as_str().unwrap_or(id));
        }
    }
    if let Some(id) = equipped(state, save, sex, "hu_anh") {
        let overlay = &state.game_data["ITEMS"][id];
        if let Some(fly) = overlay["huAnh"]["fly"].as_str().filter(|fly| {
            result["fly"] != "none" && state.game_data["ITEMS"][*fly]["fly"].is_object()
        }) {
            result["fly"] = json!(fly);
            result["huAnh"] =
                json!((1.0 - overlay["huAnh"]["mo"].as_f64().unwrap_or(0.0)).clamp(0.0, 1.0));
        }
        if let Some(seconds) = overlay["donQuang"]["nghi"]
            .as_f64()
            .filter(|seconds| *seconds > 0.0)
        {
            result["donQuang"] = json!(seconds);
        }
    }
    if let Some(root) = save["linhCan"]
        .as_str()
        .filter(|root| state.game_data["LINH_CAN_CHI_SO"][*root].is_object() || *root == "hon")
    {
        result["linhCan"] = json!(root);
        let tier = save["flags"]["linh_can"]["t"].as_u64().unwrap_or(0).min(10);
        if tier > 0 {
            result["lcT"] = json!(tier);
        }
        if root == "hon" {
            if let Some(roots) = save["flags"]["linh_can"]["hd"].as_array().filter(|roots| {
                roots.len() == 2
                    && roots.iter().all(|root| {
                        root.as_str().is_some_and(|root| {
                            state.game_data["LINH_CAN_CHI_SO"][root].is_object()
                        })
                    })
            }) {
                result["lcHD"] = json!(roots);
            }
        }
    }
    if realm_at_least(&realm.id, "truc_co_3") {
        for (field, skill, legacy, dao) in [
            (
                "lucTinh",
                "tieu_canh_kiem_tran",
                "bi_tich_luc_tinh_truc_kiem",
                "chinh",
            ),
            (
                "huyenAnh",
                "huyet_nguyet_luan_liem",
                "bi_tich_huyen_anh_ma_tram",
                "ma",
            ),
        ] {
            let book = state.game_data["Skills_DEFS"][skill]["book"]
                .as_str()
                .unwrap_or(legacy);
            let owned = combat::skill_is_learned(save, &state.game_data, skill)
                || crate::systems::cultivation::book_is_learned(save, legacy)
                || combat::bag_item_count(save, book) > 0
                || combat::bag_item_count(save, legacy) > 0;
            let rules = &state.world_data["ChinhDao"];
            let carries = rules["VAT"][dao]
                .as_str()
                .or_else(|| rules["TIN_VAT_DAO"][dao].as_str())
                .is_some_and(|item| combat::bag_item_count(save, item) > 0);
            let weapon = result["weapon"].as_str().unwrap_or("none");
            let compatible = if field == "lucTinh" {
                [
                    "thiet_kiem",
                    "luc_tinh_kiem",
                    "bang_linh_kiem",
                    "huyet_kiem",
                ]
                .contains(&weapon)
            } else {
                ![
                    "cung_linh",
                    "thiet_cot_nha_no",
                    "luc_doc_cham",
                    "phi_dao",
                    "sao_ngoc_luu",
                    "truc_tieu",
                ]
                .contains(&weapon)
            };
            if owned && carries && compatible {
                result[field] = json!(1);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    #[test]
    fn creation_keeps_catalog_cosmetics_and_discards_forged_progress_and_effects() {
        let state = test_support::state();
        let raw = json!({"name":"ĐạoHữu12","gender":"female","outfit":"nu_luyen_khi_y_nu_xanh_ngoc",
            "hair":"tien_tu","eyeColor":"blue","skin":"tan","realm":"Kết Đan", "realmId":"ket_dan_1",
            "weapon":"luc_tinh_kiem","fly":"phong_loi_si","aura":"qi_ring","huyenAnh":1,
            "private":{"data":"x".repeat(20000)}});
        let created = creation(&state, &raw).unwrap();
        assert_eq!(created["name"], "ĐạoHữu12");
        assert_eq!(created["hair"], "tien_tu");
        assert_eq!(created["eyeColor"], "blue");
        assert_eq!(created["realm"], "Phàm Nhân");
        assert_eq!(created["weapon"], "none");
        assert_eq!(created["aura"], "none");
        assert!(created.get("private").is_none());
        assert!(created.get("realmId").is_none());
        assert!(created.get("huyenAnh").is_none());
        assert!(created.get("fly").is_none());
        assert!(serde_json::to_string(&created).unwrap().len() < 1024);
    }

    #[test]
    fn creation_rejects_oversized_nested_unknown_or_locked_known_choices() {
        let state = test_support::state();
        let original =
            json!({"name":"ValidName","gender":"male","outfit":"nam_luyen_khi_thanh_van"});
        assert!(creation(&state, &original).is_ok());
        for (field, value) in [
            ("hair", json!("x".repeat(3000))),
            ("hair", json!({"id":"dao_ke"})),
            ("hair", json!("sat_luc_toc")),
            ("hair", json!("tien_tu")),
            ("eyeColor", json!("not-an-eye-color")),
            ("outfit", json!("bach_y")),
            ("outfit", json!("nu_luyen_khi_y_nu_xanh_ngoc")),
            ("gender", json!(false)),
        ] {
            let mut raw = original.clone();
            raw[field] = value;
            assert!(
                creation(&state, &raw).is_err(),
                "accepted {field}: {}",
                raw[field]
            );
        }
    }

    #[test]
    fn legacy_public_configuration_derives_realm_and_equipment_from_save() {
        let state = test_support::state();
        let mut account =
            state.create_or_get_guest("public", &crate::config::ServerConfig::default());
        account.appearance = json!({"name":"PublicName","gender":"male","hair":"sat_luc_toc", "skin":{"huge":"x".repeat(2000)},
            "weapon":"luc_tinh_kiem","aura":"qi_ring","realmId":"ket_dan_1","private":"secret"});
        account.save["equipment"]["vu_khi"] = json!("truc_kiem");
        let value = public(&state, &account);
        assert_eq!(value["realmId"], "pham_nhan");
        assert_eq!(value["weapon"], "truc_kiem");
        assert_eq!(value["aura"], "none");
        assert_eq!(value["hair"], "dao_ke");
        assert_eq!(value["skin"], "light");
        assert!(value.get("private").is_none());
    }

    #[test]
    fn public_configuration_preserves_authoritative_render_art_and_clears_removed_equipment() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        player.save["realm"] = json!("truc_co_3");
        player.save["linhCan"] = json!("phong");
        player.save["flags"]["linh_can"] = json!({"t":3});
        player.save["equipment"] = json!({"ao":"bach_y","mu":"mu_tieu_dao",
            "vu_khi":"thiet_kiem","phi_hanh":"phi_diep","hu_anh":"hu_anh_phi_hanh"});
        player.appearance["huyenAnh"] = json!(1);
        player.appearance["private"] = json!({"huge":"x".repeat(4000)});
        refresh(&state, &mut player);
        assert_eq!(player.appearance["outfit"], "bach_y");
        assert_eq!(player.appearance["hat"], "tieu_dao");
        assert_eq!(player.appearance["fly"], "phong_loi_si");
        assert_eq!(player.appearance["huAnh"], 0.9);
        assert_eq!(player.appearance["linhCan"], "phong");
        assert_eq!(player.appearance["lcT"], 3);
        assert!(player.appearance.get("private").is_none());
        assert!(player.appearance.get("huyenAnh").is_none());
        player.save["equipment"] = json!({"hu_anh":"van_xich_nhat_tuyen"});
        refresh(&state, &mut player);
        assert_eq!(player.appearance["weapon"], "none");
        assert_eq!(player.appearance["hat"], "none");
        assert_eq!(player.appearance["outfit"], "quan_dui");
        assert_eq!(player.appearance["fly"], "none");
        assert_eq!(player.appearance["donQuang"], 2.0);
        assert!(player.appearance.get("huAnh").is_none());
    }

    #[test]
    fn special_weapon_visuals_require_saved_book_relic_realm_and_compatible_weapon() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        player.save["realm"] = json!("truc_co_3");
        player.save["equipment"]["vu_khi"] = json!("thiet_kiem");
        player.save["flags"]["learned_bi_tich_tieu_canh_kiem_tran"] = json!(true);
        let relic = state.world_data["ChinhDao"]["VAT"]["chinh"]
            .as_str()
            .or_else(|| state.world_data["ChinhDao"]["TIN_VAT_DAO"]["chinh"].as_str())
            .unwrap();
        player.save["bag"][relic] = json!(1);
        refresh(&state, &mut player);
        assert_eq!(player.appearance["lucTinh"], 1);
        player.save["equipment"]["vu_khi"] = json!("cung_linh");
        refresh(&state, &mut player);
        assert!(player.appearance.get("lucTinh").is_none());
        player.save["equipment"]["vu_khi"] = json!("thiet_kiem");
        player.save["bag"][relic] = json!(0);
        refresh(&state, &mut player);
        assert!(player.appearance.get("lucTinh").is_none());
    }
}
