//! Inventory.canDispose/canDiscard from the public client.
use super::realm_at_least;
use crate::state::AppState;
use serde_json::Value;

pub(super) fn can_discard(state: &AppState, save: &Value, id: &str) -> bool {
    let Some(def) = state.game_data["ITEMS"].get(id) else {
        return false;
    };
    let kind = def["type"].as_str().unwrap_or("");
    let disposable = !matches!(kind, "bi_tich" | "tien_te")
        && !kind.contains("nhiem_vu")
        && !matches!(
            id,
            "thang_tien_lenh"
                | "phuong_tu_khi_dan"
                | "hop_van_bao"
                | "hop_qua_tan_thu"
                | "hop_y_phuc"
                | "hop_bi_tich_hau_ky"
                | "truc_co_dan"
                | "hoa_kim_thuong"
                | "tong_mon_lenh"
                | "linh_lang_tan_do"
                | "huyet_ngoc_chi"
                | "ngung_nguyen_dan"
                | "dinh_co_dan_phuong"
                | "dinh_co_dan"
        );
    if disposable {
        return true;
    }
    if matches!(
        id,
        "manh_bi_tich_thuong" | "manh_bi_tich_ha" | "phuong_tu_khi_dan" | "bi_tich_dan_linh"
    ) {
        return realm_at_least(save["realm"].as_str().unwrap_or("pham_nhan"), "truc_co_1");
    }
    if kind.contains("nhiem_vu") {
        return !matches!(id, "quy_dien" | "htd_ngoc_phu");
    }
    kind == "bi_tich"
        && id != "bi_tich_dan_linh"
        && ["so_cap", "bi_dong"].iter().any(|pool| {
            state.game_data["Gacha"]["POOLS"][pool]["pool"]
                .as_array()
                .is_some_and(|entries| entries.iter().any(|entry| entry["id"] == id))
        })
}
