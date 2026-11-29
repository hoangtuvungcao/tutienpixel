//! Public Quest.brewList and HuyetSac recipes, including binding and fusion.
use super::{bag_item_count, brew_recipe, flag, nearby_prop, realm_at_least, seed_rules};
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{add_bag_item, remove_bag_item};
use serde_json::{json, Value};

pub(super) fn near_cauldron(state: &AppState, player: &OnlinePlayer) -> bool {
    state
        .find_map_def(&player.map_id)
        .and_then(|map| map["props"].as_array().cloned())
        .is_some_and(|props| {
            props.iter().any(|prop| {
                prop["type"] == "cauldron"
                    && prop["id"]
                        .as_str()
                        .is_some_and(|id| nearby_prop(state, player, id).is_some())
            })
        })
}

struct Ingredient {
    ids: Vec<String>,
    qty: u32,
    catalyst: bool,
}

fn ingredient(id: &str, qty: u32) -> Ingredient {
    Ingredient {
        ids: vec![id.into()],
        qty,
        catalyst: false,
    }
}

fn ingredients(state: &AppState, id: &str) -> Option<Vec<Ingredient>> {
    Some(match id {
        "truc_co_dan" => {
            // HuyetSac accepts every catalogued core of grade 3 or higher,
            // ordered by grade, rather than requiring exactly grade 3.
            let mut cores: Vec<_> = state.game_data["ITEMS"]
                .as_object()?
                .keys()
                .filter_map(|id| {
                    id.strip_prefix("yeu_dan_cap_")?
                        .parse::<u32>()
                        .ok()
                        .filter(|grade| *grade >= 3)
                        .map(|grade| (grade, id.clone()))
                })
                .collect();
            cores.sort();
            vec![
                ingredient("truc_co_thao", 50),
                ingredient("dia_linh_qua", 30),
                Ingredient {
                    ids: cores.into_iter().map(|(_, id)| id).collect(),
                    qty: 1,
                    catalyst: false,
                },
            ]
        }
        "bao_menh_phu" => vec![
            ingredient("co_bich_moc", 12),
            ingredient("tran_than_thach", 12),
        ],
        "ghep_yeu_dan" => vec![ingredient("manh_yeu_dan_cap_3", 3)],
        "ghep_yeu_dan_phu" => vec![
            ingredient("manh_yeu_dan_cap_3", 3),
            Ingredient {
                catalyst: true,
                ..ingredient("bao_menh_phu", 3)
            },
        ],
        _ => brew_recipe(id)?
            .iter()
            .map(|(item, qty)| ingredient(item, *qty))
            .collect(),
    })
}

fn unlocked(save: &Value, id: &str) -> bool {
    let realm = save["realm"].as_str().unwrap_or("pham_nhan");
    let stage = save["stage"].as_u64().unwrap_or(0);
    let has = |item| bag_item_count(save, item) > 0;
    match id {
        "tay_tuy_thang" => stage == 3 || stage == 4 && flag(save, "tay_tuy_that_bai"),
        "tu_khi_duoc" => matches!(stage, 9 | 10) && !flag(save, "dung_tu_khi_duoc") && !has(id),
        "tu_khi_dan" => stage >= 11 || has("phuong_tu_khi_dan"),
        "luyen_khi_dan" => realm_at_least(realm, "luyen_khi_4"),
        "pha_canh_dan" => realm_at_least(realm, "luyen_khi_7"),
        "dan_ngu_hanh" => realm_at_least(realm, "truc_co_1"),
        "tay_tam_dan" => {
            save["satNghiep"].as_f64().unwrap_or(0.0) > 0.0
                || has(id)
                || stage == 29
                || realm == "truc_co_1"
        }
        "truc_co_dan" => {
            realm_at_least(realm, "luyen_khi_7")
                || has("truc_co_thao")
                || has("dia_linh_qua")
                || has("yeu_dan_cap_3")
        }
        "ngung_nguyen_dan" => realm_at_least(realm, "truc_co_1") || has("huyet_ngoc_chi"),
        "bao_menh_phu" => {
            realm_at_least(realm, "luyen_khi_7")
                || has("co_bich_moc")
                || has("tran_than_thach")
                || has(id)
        }
        "ghep_yeu_dan" | "ghep_yeu_dan_phu" => {
            realm_at_least(realm, "luyen_khi_7") || has("manh_yeu_dan_cap_3")
        }
        // Keep the older server's introductory formula available.
        "dan_khi_dan" => realm_at_least(realm, "luyen_khi_1"),
        _ => false,
    }
}

fn bound_count(save: &Value, item: &str) -> u32 {
    save["bound"][item]
        .as_u64()
        .unwrap_or(0)
        .min(bag_item_count(save, item) as u64) as u32
}

fn unbound_count(save: &Value, item: &str) -> u32 {
    bag_item_count(save, item).saturating_sub(bound_count(save, item))
}

fn take(save: &mut Value, ingredient: &Ingredient, unbound: bool) -> bool {
    let mut remaining = ingredient.qty;
    for item in &ingredient.ids {
        let available = if unbound {
            unbound_count(save, item)
        } else {
            bag_item_count(save, item)
        };
        let n = remaining.min(available);
        if n == 0 {
            continue;
        }
        let bound = bound_count(save, item);
        if !remove_bag_item(save, item, n) {
            return false;
        }
        if unbound && bound > 0 {
            // Inventory.remove(..., false) consumes free copies and retains
            // the existing bound copies, even if they share one bag stack.
            save["bound"][item] = json!(bound);
        }
        remaining -= n;
        if remaining == 0 {
            return true;
        }
    }
    false
}

/// Called inside the ordinary inventory transaction. Work on a further save
/// draft so malformed batches never consume a prefix of their ingredients.
pub(super) fn brew(
    state: &AppState,
    player: &mut OnlinePlayer,
    id: &str,
    qty: u32,
    mut roll: impl FnMut() -> f64,
) -> Value {
    let Some(recipe) = ingredients(state, id) else {
        return json!({"ok":false,"why":"Không có đan phương này."});
    };
    if qty == 0 || qty > 99 {
        return json!({"ok":false,"why":"Số lượng không hợp lệ."});
    }
    if !unlocked(&player.save, id) {
        return json!({"ok":false,"why":"Chưa mở đan phương này."});
    }
    let output = if matches!(id, "ghep_yeu_dan" | "ghep_yeu_dan_phu") {
        "yeu_dan_cap_3"
    } else {
        id
    };
    let inherits_binding = matches!(
        id,
        "tu_khi_dan"
            | "luyen_khi_dan"
            | "pha_canh_dan"
            | "dan_ngu_hanh"
            | "ghep_yeu_dan"
            | "ghep_yeu_dan_phu"
    );
    let always_bound = matches!(id, "truc_co_dan" | "ngung_nguyen_dan")
        || matches!(id, "tu_khi_dan" | "luyen_khi_dan" | "pha_canh_dan")
            && !realm_at_least(
                player.save["realm"].as_str().unwrap_or("pham_nhan"),
                "luyen_khi_13",
            );
    let mut save = player.save.clone();
    let mut produced = 0;
    let mut bound_produced = 0;
    for _ in 0..qty {
        let output_bound = always_bound
            || inherits_binding
                && recipe.iter().any(|ingredient| {
                    !ingredient.catalyst
                        && ingredient
                            .ids
                            .iter()
                            .map(|id| unbound_count(&save, id) as u64)
                            .sum::<u64>()
                            < ingredient.qty as u64
                });
        for ingredient in &recipe {
            if !take(
                &mut save,
                ingredient,
                inherits_binding && !output_bound && !ingredient.catalyst,
            ) {
                return json!({"ok":false,"why":format!("Thiếu nguyên liệu: {} (cần {}).",
                    ingredient.ids.join(" / "), ingredient.qty)});
            }
        }
        let success = id != "ghep_yeu_dan" || roll() < 0.7;
        if success {
            if !seed_rules::can_add(state, &save, &[(output, 1)]) {
                return json!({"ok":false,"why":"Hành trang đã đầy hoặc vật phẩm đạt giới hạn cộng dồn."});
            }
            let bound = bound_count(&save, output);
            add_bag_item(&mut save, output, 1);
            if output_bound {
                if !save["bound"].is_object() {
                    save["bound"] = json!({});
                }
                save["bound"][output] = json!(bound + 1);
                bound_produced += 1;
            }
            produced += 1;
        }
    }
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if produced > 0 {
        save["flags"][format!("brewed_{output}")] = json!(true);
        if output == "tu_khi_dan" {
            save["flags"]["luyen_tu_khi_dan"] = json!(true);
        }
    }
    player.save = save;
    json!({"ok":true,"success":produced == qty,"itemId":output,"n":produced,
        "attempts":qty,"bound":bound_produced,"khoa":bound_produced > 0,
        "toast":if produced == 0 { "Ghép không thành; các mảnh đan đã tan trong lò." }
            else { "Luyện đan thành công!" }})
}

#[cfg(test)]
#[path = "alchemy_rules_tests.rs"]
mod tests;
