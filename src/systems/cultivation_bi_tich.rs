//! Duyên Pháp Bí Tịch and its equipment lesson, from the public Quest module.
//! All callers execute inside the existing player/inventory transaction.
use super::flag_set;
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{add_bag_item, bag_item_count, push_player_state, remove_bag_item};
use crate::systems::inventory::{can_add_bag_items, nearby_prop, realm_at_least};
use serde_json::{json, Value};

const LEAF: &str = "phi_diep";
const UPPER: &str = "manh_bi_tich_thuong";
const LOWER: &str = "manh_bi_tich_ha";
const CHOICES: [&str; 11] = [
    "bi_tich_hoa_cau",
    "bi_tich_phong_nhan",
    "bi_tich_bang_thau",
    "bi_tich_dia_thich",
    "bi_tich_so_xich_chan",
    "bi_tich_kim_mang",
    "bi_tich_thanh_dang",
    "bi_tich_thuy_tien",
    "bi_tich_loi_xa",
    "bi_tich_ngu_kiem_thuat",
    "bi_tich_dinh_than",
];

fn unlocked(save: &Value) -> bool {
    realm_at_least(save["realm"].as_str().unwrap_or("pham_nhan"), "luyen_khi_4")
}

fn completed(save: &Value) -> bool {
    flag_set(save, "bi_tich_hoan_thanh") || flag_set(save, "sv_bi_tich_thuong")
}

fn offered(save: &Value) -> bool {
    unlocked(save) && !flag_set(save, "bi_tich_nhan_viec") && !completed(save)
}

fn set_flag(save: &mut Value, id: &str) {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    save["flags"][id] = json!(true);
}

fn equipped(save: &Value, id: &str) -> bool {
    save["equipment"]
        .as_object()
        .is_some_and(|slots| slots.values().any(|value| value.as_str() == Some(id)))
}

/// Only a successful, server-owned equipment action may mark this lesson.
/// Preparing the lesson also reconciles equipment saved before the lesson.
pub(crate) fn record_equipment(save: &mut Value, id: &str) {
    if !offered(save) || !equipped(save, id) {
        return;
    }
    let flag = match id {
        "truc_kiem" => "da_trang_bi_truc_kiem",
        LEAF => "da_trang_bi_phi_diep",
        _ => return,
    };
    set_flag(save, flag);
}

fn prepare(state: &AppState, save: &mut Value) -> Result<(), &'static str> {
    let owns = bag_item_count(save, LEAF) > 0 || equipped(save, LEAF);
    let first = !flag_set(save, "phi_diep_da_trao");
    let replacement = !first
        && !owns
        && !flag_set(save, "da_trang_bi_phi_diep")
        && !flag_set(save, "rw_cap_lai_phi_diep");
    if !owns && (first || replacement) {
        if !can_add_bag_items(state, save, &[(LEAF, 1)]) {
            return Err("Hành trang đã đầy, hãy dành chỗ nhận Phi Diệp.");
        }
        add_bag_item(save, LEAF, 1);
    }
    if first {
        set_flag(save, "phi_diep_da_trao");
    }
    if replacement {
        set_flag(save, "rw_cap_lai_phi_diep");
    }
    record_equipment(save, "truc_kiem");
    record_equipment(save, LEAF);
    Ok(())
}

fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}

pub(super) fn handle(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value) -> Value {
    // This is a side quest: the public biTichUnlocked gate is realm-only.
    if !unlocked(&p.save) {
        return fail("Chưa đủ điều kiện làm nhiệm vụ bí tịch.");
    }
    let npc = if cmd == "bitich.point" {
        "dai_phu"
    } else {
        "tang_kinh_lao_nhan"
    };
    if nearby_prop(state, p, npc).is_none() {
        return fail("Hãy tới gần người giao nhiệm vụ bí tịch.");
    }
    match cmd {
        "bitich.point" | "bitich.equipTask" => {
            if !offered(&p.save) {
                return fail("Nhiệm vụ bí tịch đã nhận hoặc hoàn thành.");
            }
            if cmd == "bitich.point" && flag_set(&p.save, "bi_tich_dai_phu_chi") {
                return fail("Đại Phu đã chỉ đường tới Tàng Kinh Lão Nhân.");
            }
            if let Err(why) = prepare(state, &mut p.save) {
                return fail(why);
            }
            if cmd == "bitich.point" {
                set_flag(&mut p.save, "bi_tich_dai_phu_chi");
            }
        }
        "bitich.start" => {
            if !offered(&p.save) {
                return fail("Nhiệm vụ bí tịch đã nhận hoặc hoàn thành.");
            }
            if !flag_set(&p.save, "da_trang_bi_phi_diep") {
                return fail("Hãy trang bị Phi Diệp vào ô Phi Hành trước khi nhận việc.");
            }
            // Public startBiTichQuest calls grantPhiDiep for old saves that
            // completed the equipment lesson before the grant flag existed.
            if !flag_set(&p.save, "phi_diep_da_trao") {
                if !can_add_bag_items(state, &p.save, &[(LEAF, 1)]) {
                    return fail("Hành trang đã đầy, hãy dành chỗ nhận Phi Diệp.");
                }
                add_bag_item(&mut p.save, LEAF, 1);
                set_flag(&mut p.save, "phi_diep_da_trao");
            }
            set_flag(&mut p.save, "bi_tich_nhan_viec");
        }
        "bitich.finish" => {
            let choice = payload["choiceId"].as_str().unwrap_or("");
            if !CHOICES.contains(&choice) {
                return fail("Bí tịch không hợp lệ.");
            }
            if completed(&p.save) {
                return fail("Đã nhận phần thưởng này.");
            }
            if !flag_set(&p.save, "bi_tich_nhan_viec")
                || bag_item_count(&p.save, UPPER) == 0
                || bag_item_count(&p.save, LOWER) == 0
            {
                return fail("Chưa tìm đủ hai mảnh bí tịch.");
            }
            // Check the resulting inventory after the two fragments leave.
            // Reject before mutating the real save if the book cannot fit.
            let mut after = p.save.clone();
            remove_bag_item(&mut after, UPPER, 1);
            remove_bag_item(&mut after, LOWER, 1);
            if !can_add_bag_items(state, &after, &[(choice, 1)]) {
                return fail("Hành trang đã đầy hoặc bí tịch đạt giới hạn cộng dồn.");
            }
            remove_bag_item(&mut p.save, UPPER, 1);
            remove_bag_item(&mut p.save, LOWER, 1);
            add_bag_item(&mut p.save, choice, 1);
            set_flag(&mut p.save, "sv_bi_tich_thuong");
            set_flag(&mut p.save, "bi_tich_hoan_thanh");
            p.save["flags"]["bi_tich_chon"] = json!(choice);
            if let Some((id, _)) = state.game_data["Skills_DEFS"].as_object().and_then(|defs| {
                defs.iter()
                    .find(|(_, skill)| skill["book"].as_str() == Some(choice))
            }) {
                p.save["flags"]["phap_thuat_dung"] = json!(id);
            }
        }
        _ => return fail("Lệnh nhiệm vụ bí tịch không hợp lệ."),
    }
    push_player_state(p, cmd, None);
    json!({"ok":true})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use crate::systems::cultivation::handle_cultivation_cmd;
    use std::sync::Arc;

    fn fixture(state: &Arc<AppState>) -> OnlinePlayer {
        let account = state.create_or_get_guest(
            &format!("bi-tich-{}", uuid::Uuid::new_v4()),
            &crate::config::ServerConfig::default(),
        );
        let mut p = test_support::player(state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id;
        p.save["realm"] = json!("luyen_khi_4");
        p.save["stage"] = json!(14);
        p.save["flags"] = json!({});
        p.save["bag"] = json!({});
        p.save["equipment"] = json!({});
        at(state, &mut p, "tan_vien", "tang_kinh_lao_nhan");
        p
    }

    fn at(state: &AppState, p: &mut OnlinePlayer, map: &str, npc: &str) {
        let map_def = state.find_map_def(map).unwrap();
        let prop = map_def["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|prop| prop["id"] == npc)
            .unwrap();
        p.map_id = map.into();
        p.x = (prop["tx"].as_f64().unwrap() + 0.5) * 32.0;
        p.y = (prop["ty"].as_f64().unwrap() + 1.0) * 32.0;
    }

    fn call(state: &Arc<AppState>, p: &mut OnlinePlayer, cmd: &str, payload: Value) -> Value {
        handle_cultivation_cmd(state, p, cmd, &payload).unwrap()
    }

    fn full_bag(state: &AppState, p: &mut OnlinePlayer, slots: usize) {
        p.save["bag"] = json!({});
        let ids = state.game_data["ITEMS"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|id| {
                !CHOICES.contains(&id.as_str()) && ![LEAF, UPPER, LOWER].contains(&id.as_str())
            })
            .take(slots);
        for id in ids {
            p.save["bag"][id] = json!(1);
        }
        assert_eq!(p.save["bag"].as_object().unwrap().len(), slots);
    }

    #[tokio::test]
    async fn bi_tich_normal_equipment_commands_finish_and_restart_match_public_state() {
        let state = test_support::state();
        let mut p = fixture(&state);
        at(&state, &mut p, "duoc_vien", "dai_phu");
        assert_eq!(call(&state, &mut p, "bitich.point", json!({}))["ok"], true);
        assert_eq!(p.save["flags"]["bi_tich_dai_phu_chi"], true);
        assert_eq!(p.save["flags"]["phi_diep_da_trao"], true);
        assert_eq!(bag_item_count(&p.save, LEAF), 1);
        at(&state, &mut p, "tan_vien", "tang_kinh_lao_nhan");
        assert_eq!(
            call(
                &state,
                &mut p,
                "bitich.start",
                json!({"da_trang_bi_phi_diep":true})
            )["ok"],
            false
        );
        for _ in 0..3 {
            assert_eq!(
                call(&state, &mut p, "bitich.equipTask", json!({}))["ok"],
                true
            );
        }
        assert_eq!(bag_item_count(&p.save, LEAF), 1);
        let id = p.id.clone();
        let room = state.get_or_create_room("tan_vien", 1);
        room.write().await.players.insert(id.clone(), p);
        let result = crate::systems::inventory::handle_inventory_cmd(
            &state,
            &room,
            &id,
            "item.equip",
            &json!({"itemId":LEAF}),
        )
        .await
        .unwrap();
        assert_eq!(result["ok"], true, "{result}");
        let mut p = room.write().await.players.remove(&id).unwrap();
        assert_eq!(p.save["equipment"]["phi_hanh"], LEAF);
        assert_eq!(p.save["flags"]["da_trang_bi_phi_diep"], true);
        assert!(p.save["flags"]["da_trang_bi_truc_kiem"].is_null());
        assert_eq!(call(&state, &mut p, "bitich.start", json!({}))["ok"], true);
        assert_eq!(call(&state, &mut p, "bitich.start", json!({}))["ok"], false);
        assert_eq!(bag_item_count(&p.save, LEAF), 0);
        add_bag_item(&mut p.save, UPPER, 1);
        add_bag_item(&mut p.save, LOWER, 1);
        let before = p.save.clone();
        assert_eq!(
            call(
                &state,
                &mut p,
                "bitich.finish",
                json!({"choiceId":"bi_tich_van_kiem_quy_tong"})
            )["ok"],
            false
        );
        assert_eq!(p.save, before);
        assert_eq!(
            call(
                &state,
                &mut p,
                "bitich.finish",
                json!({"choiceId":"bi_tich_hoa_cau"})
            )["ok"],
            true
        );
        assert_eq!(bag_item_count(&p.save, UPPER), 0);
        assert_eq!(bag_item_count(&p.save, LOWER), 0);
        assert_eq!(bag_item_count(&p.save, "bi_tich_hoa_cau"), 1);
        assert_eq!(p.save["flags"]["bi_tich_hoan_thanh"], true);
        assert_eq!(p.save["flags"]["bi_tich_chon"], "bi_tich_hoa_cau");
        assert_eq!(p.save["flags"]["phap_thuat_dung"], "hoa_cau");
        assert!(!super::super::book_is_learned(&p.save, "bi_tich_hoa_cau"));
        let once = p.save.clone();
        for cmd in ["bitich.equipTask", "bitich.start", "bitich.finish"] {
            assert_eq!(
                call(
                    &state,
                    &mut p,
                    cmd,
                    json!({"choiceId":"bi_tich_phong_nhan"})
                )["ok"],
                false
            );
            assert_eq!(p.save, once);
        }
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.accounts.get(&p.user_id).unwrap().save,
            p.persisted_save()
        );
    }

    #[test]
    fn bi_tich_grant_reconciles_owned_equipment_and_replaces_a_lost_leaf_only_once() {
        let state = test_support::state();
        for owner in ["bag", "equipped", "missing"] {
            let mut p = fixture(&state);
            p.save["stage"] = json!(20); // Realm-only public side quest gate.
            if owner == "bag" {
                add_bag_item(&mut p.save, LEAF, 1);
            } else if owner == "equipped" {
                p.save["equipment"]["phi_hanh"] = json!(LEAF);
            }
            assert_eq!(
                call(&state, &mut p, "bitich.equipTask", json!({}))["ok"],
                true
            );
            assert_eq!(
                bag_item_count(&p.save, LEAF),
                if owner == "equipped" { 0 } else { 1 }
            );
            assert_eq!(p.save["flags"]["phi_diep_da_trao"], true);
            if owner == "equipped" {
                assert_eq!(p.save["flags"]["da_trang_bi_phi_diep"], true);
                p.save["equipment"] = json!({});
            }
            p.save["bag"] = json!({});
            assert_eq!(
                call(&state, &mut p, "bitich.equipTask", json!({}))["ok"],
                true
            );
            assert_eq!(
                bag_item_count(&p.save, LEAF),
                if owner == "equipped" { 0 } else { 1 }
            );
            p.save["bag"] = json!({});
            assert_eq!(
                call(&state, &mut p, "bitich.equipTask", json!({}))["ok"],
                true
            );
            assert_eq!(bag_item_count(&p.save, LEAF), 0);
            assert_eq!(
                p.save["flags"]["rw_cap_lai_phi_diep"] == true,
                owner != "equipped"
            );
        }
    }

    #[test]
    fn bi_tich_requires_realm_real_npc_equipment_history_and_active_fragments() {
        let state = test_support::state();
        let mut p = fixture(&state);
        p.save["realm"] = json!("luyen_khi_3");
        assert_eq!(
            call(&state, &mut p, "bitich.equipTask", json!({}))["ok"],
            false
        );
        p.save["realm"] = json!("luyen_khi_4");
        p.x = 0.0;
        p.y = 0.0;
        for cmd in [
            "bitich.point",
            "bitich.equipTask",
            "bitich.start",
            "bitich.finish",
        ] {
            assert_eq!(
                call(&state, &mut p, cmd, json!({"choiceId":CHOICES[0]}))["ok"],
                false
            );
        }
        at(&state, &mut p, "tan_vien", "tang_kinh_lao_nhan");
        p.save["flags"]["da_trang_bi_truc_kiem"] = json!(true);
        assert_eq!(call(&state, &mut p, "bitich.start", json!({}))["ok"], false);
        add_bag_item(&mut p.save, UPPER, 1);
        add_bag_item(&mut p.save, LOWER, 1);
        let before = p.save.clone();
        assert_eq!(
            call(
                &state,
                &mut p,
                "bitich.finish",
                json!({"choiceId":CHOICES[0]})
            )["ok"],
            false
        );
        assert_eq!(p.save, before);
        p.save["flags"]["bi_tich_nhan_viec"] = json!(true);
        p.save["flags"]["bi_tich_hoan_thanh"] = json!(true);
        assert_eq!(
            call(
                &state,
                &mut p,
                "bitich.finish",
                json!({"choiceId":CHOICES[0]})
            )["ok"],
            false
        );
    }

    #[test]
    fn bi_tich_capacity_checks_do_not_burn_grants_fragments_or_completion() {
        let state = test_support::state();
        let mut p = fixture(&state);
        full_bag(&state, &mut p, 90);
        let before = p.save.clone();
        assert_eq!(
            call(&state, &mut p, "bitich.equipTask", json!({}))["ok"],
            false
        );
        assert_eq!(p.save, before);
        at(&state, &mut p, "duoc_vien", "dai_phu");
        assert_eq!(call(&state, &mut p, "bitich.point", json!({}))["ok"], false);
        assert_eq!(p.save, before);
        at(&state, &mut p, "tan_vien", "tang_kinh_lao_nhan");
        p.save["flags"]["da_trang_bi_phi_diep"] = json!(true);
        assert_eq!(call(&state, &mut p, "bitich.start", json!({}))["ok"], false);
        assert!(p.save["flags"]["bi_tich_nhan_viec"].is_null());
        full_bag(&state, &mut p, 87);
        p.save["flags"]["bi_tich_nhan_viec"] = json!(true);
        add_bag_item(&mut p.save, UPPER, 1);
        add_bag_item(&mut p.save, LOWER, 1);
        add_bag_item(&mut p.save, CHOICES[0], 9999);
        let before = p.save.clone();
        assert_eq!(
            call(
                &state,
                &mut p,
                "bitich.finish",
                json!({"choiceId":CHOICES[0]})
            )["ok"],
            false
        );
        assert_eq!(p.save, before);
        // Consuming two fragment slots makes room for a different book.
        assert_eq!(
            call(
                &state,
                &mut p,
                "bitich.finish",
                json!({"choiceId":CHOICES[1]})
            )["ok"],
            true
        );
        assert_eq!(bag_item_count(&p.save, CHOICES[1]), 1);
    }

    #[test]
    fn bi_tich_every_command_rolls_back_sql_failure_then_retries_and_restarts() {
        let state = test_support::state();
        for cmd in [
            "bitich.point",
            "bitich.equipTask",
            "bitich.start",
            "bitich.finish",
        ] {
            let mut p = fixture(&state);
            if cmd == "bitich.point" {
                at(&state, &mut p, "duoc_vien", "dai_phu");
            } else if cmd == "bitich.start" {
                p.save["flags"]["da_trang_bi_phi_diep"] = json!(true);
            } else if cmd == "bitich.finish" {
                p.save["flags"]["bi_tich_nhan_viec"] = json!(true);
                add_bag_item(&mut p.save, UPPER, 1);
                add_bag_item(&mut p.save, LOWER, 1);
            }
            let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
            p.tx = tx;
            let before = p.clone();
            test_support::fail_writes(&state, true);
            let result = call(&state, &mut p, cmd, json!({"choiceId":CHOICES[0]}));
            assert_eq!(result["ok"], false, "{cmd}: {result}");
            assert_eq!(result["applied"], false, "{cmd}");
            assert_eq!(p.persisted_save(), before.persisted_save(), "{cmd}");
            assert_eq!(p.state_q, before.state_q, "{cmd}");
            assert!(packets.try_recv().is_err(), "{cmd}");
            test_support::fail_writes(&state, false);
            assert_eq!(
                call(&state, &mut p, cmd, json!({"choiceId":CHOICES[0]}))["ok"],
                true,
                "{cmd}"
            );
            assert!(packets.try_recv().is_ok(), "{cmd}");
            let restarted = test_support::restart(&state);
            assert_eq!(
                restarted.accounts.get(&p.user_id).unwrap().save,
                p.persisted_save(),
                "{cmd}"
            );
        }
    }

    #[tokio::test]
    async fn bi_tich_equip_flag_is_transactional_and_ignores_unowned_or_inactive_lessons() {
        let state = test_support::state();
        let mut p = fixture(&state);
        let id = p.id.clone();
        let room = state.get_or_create_room("tan_vien", 1);
        let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        room.write().await.players.insert(id.clone(), p);
        assert_eq!(
            crate::systems::inventory::handle_inventory_cmd(
                &state,
                &room,
                &id,
                "item.equip",
                &json!({"itemId":LEAF,"da_trang_bi_phi_diep":true})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert!(room.read().await.players[&id].save["flags"]["da_trang_bi_phi_diep"].is_null());
        {
            let mut r = room.write().await;
            add_bag_item(&mut r.players.get_mut(&id).unwrap().save, LEAF, 1);
        }
        let before = room.read().await.players[&id].clone();
        test_support::fail_writes(&state, true);
        let result = crate::systems::inventory::handle_inventory_cmd(
            &state,
            &room,
            &id,
            "item.equip",
            &json!({"itemId":LEAF}),
        )
        .await
        .unwrap();
        assert_eq!(result["ok"], false);
        assert_eq!(result["applied"], false);
        assert_eq!(
            room.read().await.players[&id].persisted_save(),
            before.persisted_save()
        );
        assert!(packets.try_recv().is_err());
        test_support::fail_writes(&state, false);
        assert_eq!(
            crate::systems::inventory::handle_inventory_cmd(
                &state,
                &room,
                &id,
                "item.equip",
                &json!({"itemId":LEAF})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let mut p = room.read().await.players[&id].clone();
        assert_eq!(p.save["flags"]["da_trang_bi_phi_diep"], true);
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.accounts.get(&p.user_id).unwrap().save,
            p.persisted_save()
        );
        p.save["flags"] = json!({"bi_tich_nhan_viec":true});
        p.save["equipment"]["vu_khi"] = json!("truc_kiem");
        record_equipment(&mut p.save, "truc_kiem");
        assert!(p.save["flags"]["da_trang_bi_truc_kiem"].is_null());
        p.save["flags"] = json!({});
        p.save["realm"] = json!("luyen_khi_3");
        record_equipment(&mut p.save, "truc_kiem");
        assert!(p.save["flags"]["da_trang_bi_truc_kiem"].is_null());
        p.save["realm"] = json!("luyen_khi_4");
        record_equipment(&mut p.save, "truc_kiem");
        assert_eq!(p.save["flags"]["da_trang_bi_truc_kiem"], true);
    }

    #[test]
    fn bi_tich_all_public_choices_record_their_actual_selected_spell() {
        let state = test_support::state();
        for book in CHOICES {
            let mut p = fixture(&state);
            p.save["flags"]["bi_tich_nhan_viec"] = json!(true);
            add_bag_item(&mut p.save, UPPER, 1);
            add_bag_item(&mut p.save, LOWER, 1);
            assert_eq!(
                call(&state, &mut p, "bitich.finish", json!({"choiceId":book}))["ok"],
                true,
                "{book}"
            );
            let (skill, _) = state.game_data["Skills_DEFS"]
                .as_object()
                .unwrap()
                .iter()
                .find(|(_, skill)| skill["book"] == book)
                .unwrap();
            assert_eq!(p.save["flags"]["bi_tich_chon"], book);
            assert_eq!(p.save["flags"]["phap_thuat_dung"], skill.as_str());
            assert_eq!(bag_item_count(&p.save, book), 1);
        }
    }
}
