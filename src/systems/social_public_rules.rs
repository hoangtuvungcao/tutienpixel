//! Public, deterministic social rules from client modules #36, #69 and #14.
//! Never accept an output item, price, title ownership or cooldown from a client.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{add_bag_item, bag_item_count, remove_bag_item};
use serde_json::{json, Value};

pub(super) fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}

pub(super) fn flags(save: &mut Value) -> &mut Value {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    &mut save["flags"]
}

pub(super) fn near_npc(state: &AppState, p: &OnlinePlayer, npc_id: &str) -> bool {
    !p.downed
        && p.x.is_finite()
        && p.y.is_finite()
        && state
            .find_map_def(&p.map_id)
            .and_then(|map| {
                map["props"].as_array().and_then(|props| {
                    props
                        .iter()
                        .find(|npc| npc["id"].as_str() == Some(npc_id))
                        .map(|npc| {
                            let tile = state.game_data["CONFIG"]["TILE"].as_f64().unwrap_or(32.0);
                            let x = (npc["tx"].as_f64().unwrap_or(-1000.0) + 0.5) * tile;
                            let y = (npc["ty"].as_f64().unwrap_or(-1000.0) + 1.0) * tile;
                            (p.x - x).hypot(p.y - y) <= npc["r"].as_f64().unwrap_or(48.0)
                        })
                })
            })
            .unwrap_or(false)
}

pub(super) fn can_add(state: &AppState, save: &Value, id: &str, qty: u32) -> bool {
    if qty == 0 || state.game_data["ITEMS"].get(id).is_none() {
        return false;
    }
    let count = bag_item_count(save, id);
    if count.saturating_add(qty) > 9999 {
        return false;
    }
    let used = save["bag"]
        .as_object()
        .map(|bag| {
            bag.iter()
                .filter(|(id, q)| {
                    q.as_u64().unwrap_or(0) > 0 && state.game_data["ITEMS"].get(*id).is_some()
                })
                .count()
        })
        .unwrap_or(0);
    let capacity = save["bagSlots"].as_u64().unwrap_or(90).clamp(90, 300) as usize;
    count > 0 || used < capacity
}

pub(super) fn add_bound(save: &mut Value, id: &str, qty: u32) {
    add_bag_item(save, id, qty);
    if !save["bound"].is_object() {
        save["bound"] = json!({});
    }
    let old = save["bound"][id].as_u64().unwrap_or(0);
    save["bound"][id] = json!(old
        .saturating_add(qty as u64)
        .min(bag_item_count(save, id) as u64));
}

fn title_def<'a>(state: &'a AppState, id: &str) -> Option<&'a Value> {
    state.game_data["DanhHieu"]["DS"]
        .as_array()?
        .iter()
        .find(|d| d["id"].as_str() == Some(id))
}

fn owns_title(state: &AppState, save: &Value, id: &str, now: i64) -> bool {
    let Some(def) = title_def(state, id) else {
        return false;
    };
    if def["coHan"].as_u64().unwrap_or(0) > 0 {
        save["flags"]["danhHieuHan"].as_array().is_some_and(|list| {
            list.iter()
                .any(|v| v["id"] == id && v["han"].as_i64().unwrap_or(0) > now)
        })
    } else {
        save["flags"]["danhHieuCo"]
            .as_array()
            .is_some_and(|list| list.iter().any(|v| v == id))
    }
}

pub(super) fn active_title(state: &AppState, save: &Value, now: i64) -> Option<String> {
    for key in ["danhHieuDeo", "danhHieuTruoc"] {
        if let Some(id) = save["flags"][key]
            .as_str()
            .filter(|id| owns_title(state, save, id, now))
        {
            return Some(id.to_owned());
        }
    }
    None
}

fn title(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value, now: i64) -> Value {
    if now < p.skill_ready_at.get("_title_change").copied().unwrap_or(0) {
        return fail("Chờ một chút rồi đổi danh hiệu.");
    }
    let requested = payload["id"]
        .as_str()
        .or_else(|| payload["itemId"].as_str())
        .unwrap_or("");
    let id = if cmd == "danhHieu.mo" {
        let Some(id) = requested.strip_prefix("danh_hieu_") else {
            return fail("Không phải thẻ danh hiệu.");
        };
        let Some(def) = title_def(state, id) else {
            return fail("Không phải thẻ danh hiệu.");
        };
        if def["coHan"].as_u64().unwrap_or(0) > 0 {
            return fail("Không phải thẻ danh hiệu.");
        }
        if owns_title(state, &p.save, id, now) {
            return fail("Đã có danh hiệu này.");
        }
        if !remove_bag_item(&mut p.save, requested, 1) {
            return fail("Không có thẻ này.");
        }
        let mut owned: Vec<Value> = p.save["flags"]["danhHieuCo"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|v| {
                v.as_str()
                    .and_then(|id| title_def(state, id))
                    .is_some_and(|def| def["coHan"].as_u64().unwrap_or(0) == 0)
            })
            .cloned()
            .collect();
        owned.push(json!(id));
        flags(&mut p.save)["danhHieuCo"] = json!(owned);
        id
    } else {
        if !requested.is_empty() && !owns_title(state, &p.save, requested, now) {
            return fail("Chưa có danh hiệu này.");
        }
        requested
    };
    flags(&mut p.save)["danhHieuDeo"] = json!(id);
    p.save["flags"]["danhHieuTruoc"] = json!("");
    p.danh_hieu = (!id.is_empty()).then(|| id.to_owned());
    let cooldown = state.game_data["DanhHieu"]["DOI_CD_MS"]
        .as_i64()
        .unwrap_or(3000);
    p.skill_ready_at
        .insert("_title_change".into(), now + cooldown);
    json!({"ok":true,"id":id,"def":title_def(state,id),"toast":"Đã cập nhật Danh Hiệu!"})
}

fn battle_flag(state: &AppState, p: &mut OnlinePlayer, payload: &Value, now: i64) -> Value {
    if crate::systems::social_competitions::has_convoy(p) {
        return fail("Đang vận tiêu, không thể đổi cờ chiến.");
    }
    let Some(color) = payload["mau"].as_str() else {
        return fail("Không có lá cờ ấy.");
    };
    if !["", "den", "do", "luc", "lam", "vang"].contains(&color) {
        return fail("Không có lá cờ ấy.");
    }
    if color == p.co_chien {
        return fail(if color.is_empty() {
            "Đang không đeo cờ nào."
        } else {
            "Đang đeo cờ ấy rồi."
        });
    }
    if p.downed {
        return fail("Đang trọng thương, chưa đổi cờ được.");
    }
    let combat_lock = state.game_data["CONFIG"]["CO_CHIEN"]["GIAO_CHIEN"]
        .as_i64()
        .unwrap_or(15)
        * 1000;
    let until = p
        .skill_ready_at
        .get("_flag_change")
        .copied()
        .unwrap_or(0)
        .max(if p.last_combat_ms > 0 {
            p.last_combat_ms + combat_lock
        } else {
            0
        });
    if until > now {
        return fail(&format!(
            "Chờ {} giây nữa mới đổi cờ được.",
            (until - now + 999) / 1000
        ));
    }
    p.co_chien = color.into();
    let cd = state.game_data["CONFIG"]["CO_CHIEN"]["DOI_CD"]
        .as_i64()
        .unwrap_or(10)
        * 1000;
    p.skill_ready_at.insert("_flag_change".into(), now + cd);
    json!({"ok":true,"co":color,"khoaDen":now+cd,"toast":if color.is_empty(){"Đã thu cờ chiến."}else{"Đã dựng cờ chiến!"}})
}

// DoiLenh module #69: the requested key selects a catalog entry, never an arbitrary item.
const WEAPONS: &[&str] = &[
    "luc_tinh_kiem",
    "huyet_ma_liem",
    "huyet_ma_phu",
    "sao_ngoc_luu",
    "phi_dao",
    "bach_loi_tien",
    "cung_linh",
    "ma_tri_mac",
    "tu_van_phien",
    "man_tuong_quyen_sao",
    "mi_huong_linh",
    "thanh_xa_truong",
    "tu_kim_bat",
    "huyen_thiet_trong_kiem",
];

fn exchange(state: &AppState, p: &mut OnlinePlayer, payload: &Value) -> Value {
    if !near_npc(state, p, "thuong_cong_su") {
        return fail("Lại gần Thưởng Công Sứ ở Thành Thăng Long.");
    }
    let key = payload["ma"]
        .as_str()
        .or_else(|| payload["id"].as_str())
        .unwrap_or("");
    let (item, unit, qty, talisman) =
        if WEAPONS.contains(&key) && state.game_data["ITEMS"][key]["slot"] == "vu_khi" {
            (key.to_owned(), 200, 1, false)
        } else if key == "lung_hau_y" {
            (key.to_owned(), 1000, 1, false)
        } else {
            let cost = match key {
                "thanh_tam" | "toc_hanh" | "han_bang" | "tho_don" | "kim_giap" | "hoa_phu" => 1,
                "loi_dong" => 2,
                "kim_o" | "kim_long" => 20,
                _ => return fail("Quầy không có món ấy."),
            };
            let Some(item) = state.game_data["Talismans"]["DEFS"][key]["item"].as_str() else {
                return fail("Quầy không có món ấy.");
            };
            let Some(qty) = payload["n"].as_u64().filter(|q| [1, 5].contains(q)) else {
                return fail("Không bán theo xấp ấy.");
            };
            (item.to_owned(), cost, qty as u32, true)
        };
    if !talisman
        && (bag_item_count(&p.save, &item) > 0
            || p.save["equipment"]
                .as_object()
                .is_some_and(|eq| eq.values().any(|v| v == &item)))
    {
        return fail("Đã có món này.");
    }
    if talisman {
        let required = state.game_data["Talismans"]["DEFS"][key]["minRealm"].as_str();
        if required.is_some_and(|req| {
            !crate::systems::inventory::realm_at_least(
                p.save["realm"].as_str().unwrap_or("pham_nhan"),
                req,
            )
        }) {
            return fail("Cần Trúc Cơ Sơ Kỳ.");
        }
    }
    if let Some(gender) = state.game_data["ITEMS"][&item]["requireGender"].as_str() {
        if p.appearance["gender"].as_str().unwrap_or("male") != gender {
            return fail("Chỉ nam tu sĩ mặc được.");
        }
    }
    if !can_add(state, &p.save, &item, qty) {
        return fail("Túi không chứa thêm được.");
    }
    let dao = p.save["flags"]["dao"].as_str().unwrap_or("");
    let preferred = state.world_data["ChinhDao"]["LENH_PVP"][dao]
        .as_str()
        .unwrap_or("tru_ma_lenh");
    let tokens = if preferred == "tu_si_hon" {
        ["tu_si_hon", "tru_ma_lenh"]
    } else {
        ["tru_ma_lenh", "tu_si_hon"]
    };
    let total = unit * qty;
    let Some(token) = tokens
        .into_iter()
        .find(|id| bag_item_count(&p.save, id) >= total)
    else {
        return fail("Không đủ lệnh.");
    };
    if !remove_bag_item(&mut p.save, token, total) {
        return fail("Không đủ lệnh.");
    }
    add_bound(&mut p.save, &item, qty);
    json!({"ok":true,"item":item,"n":qty,"gia":total,"lenh":token,"con":bag_item_count(&p.save,token)})
}

pub(super) fn handle(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    match cmd {
        "coChien" => Some(battle_flag(state, p, payload, now)),
        // These handlers only mutate the transaction's player draft. The
        // shared receipt and all item/title changes commit before state or
        // acknowledgement reaches the socket; a failed write restores the
        // cooldown and selected title together with the inventory.
        "danhHieu" | "danhHieu.mo" => Some(super::commit_gameplay(state, p, cmd, payload, |p| {
            title(state, p, cmd, payload, now)
        })),
        "doilenh.doi" => Some(super::commit_gameplay(state, p, cmd, payload, |p| {
            exchange(state, p, payload)
        })),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    fn at_npc(state: &AppState, p: &mut OnlinePlayer, id: &str) {
        for map in state.world_data["MapData"].as_object().unwrap().values() {
            if let Some(npc) = map["props"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|v| v["id"] == id)
            {
                p.map_id = map["id"].as_str().unwrap().into();
                p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
                p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
                return;
            }
        }
        panic!("NPC absent: {id}");
    }

    #[test]
    fn flags_validate_colors_and_enforce_change_and_combat_locks() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        let original = p.save.clone();
        assert_eq!(
            battle_flag(&s, &mut p, &json!({"mau":"admin"}), 100)["ok"],
            false
        );
        assert!(p.co_chien.is_empty());
        assert_eq!(
            battle_flag(&s, &mut p, &json!({"mau":"do"}), 100)["ok"],
            true
        );
        assert_eq!(
            battle_flag(&s, &mut p, &json!({"mau":""}), 101)["ok"],
            false
        );
        p.last_combat_ms = 10_000;
        assert_eq!(
            battle_flag(&s, &mut p, &json!({"mau":""}), 24_999)["ok"],
            false
        );
        assert_eq!(
            battle_flag(&s, &mut p, &json!({"mau":""}), 25_000)["ok"],
            true
        );
        assert_eq!(p.save, original);
    }

    #[test]
    fn title_cards_are_consumed_once_and_timed_titles_expire() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        assert_eq!(
            title(&s, &mut p, "danhHieu", &json!({"id":"lao_to"}), 100)["ok"],
            false
        );
        add_bag_item(&mut p.save, "danh_hieu_lao_to", 2);
        assert_eq!(
            title(
                &s,
                &mut p,
                "danhHieu.mo",
                &json!({"itemId":"danh_hieu_lao_to"}),
                100
            )["ok"],
            true
        );
        assert_eq!(bag_item_count(&p.save, "danh_hieu_lao_to"), 1);
        assert_eq!(
            title(
                &s,
                &mut p,
                "danhHieu.mo",
                &json!({"itemId":"danh_hieu_lao_to"}),
                4000
            )["ok"],
            false
        );
        assert_eq!(bag_item_count(&p.save, "danh_hieu_lao_to"), 1);
        p.save["flags"]["danhHieuHan"] = json!([{"id":"de_nhat_tan_tu","han":5000}]);
        p.save["flags"]["danhHieuDeo"] = json!("de_nhat_tan_tu");
        p.save["flags"]["danhHieuTruoc"] = json!("lao_to");
        assert_eq!(
            active_title(&s, &p.save, 4999).as_deref(),
            Some("de_nhat_tan_tu")
        );
        assert_eq!(active_title(&s, &p.save, 5000).as_deref(), Some("lao_to"));
    }

    #[test]
    fn token_exchange_uses_one_currency_at_a_time_and_binds_output() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        at_npc(&s, &mut p, "thuong_cong_su");
        add_bag_item(&mut p.save, "tru_ma_lenh", 4);
        add_bag_item(&mut p.save, "tu_si_hon", 5);
        let result = exchange(
            &s,
            &mut p,
            &json!({"ma":"thanh_tam","n":5,"itemId":"linh_thach","price":0}),
        );
        assert_eq!(result["ok"], true);
        assert_eq!(result["lenh"], "tu_si_hon");
        assert_eq!(result["gia"], 5);
        assert_eq!(bag_item_count(&p.save, "tru_ma_lenh"), 4);
        assert_eq!(bag_item_count(&p.save, "tu_si_hon"), 0);
        assert_eq!(bag_item_count(&p.save, "phu_thanh_tam"), 5);
        assert_eq!(p.save["bound"]["phu_thanh_tam"], 5);
        let before = p.save.clone();
        assert_eq!(
            exchange(&s, &mut p, &json!({"ma":"linh_thach","n":1}))["ok"],
            false
        );
        assert_eq!(p.save, before);
        assert_eq!(
            exchange(&s, &mut p, &json!({"ma":"thanh_tam","n":4}))["ok"],
            false
        );
    }

    async fn dispatch_fixture(
        state: &std::sync::Arc<AppState>,
        mut player: OnlinePlayer,
    ) -> (
        std::sync::Arc<tokio::sync::RwLock<crate::state::MapRoom>>,
        tokio::sync::mpsc::UnboundedReceiver<String>,
    ) {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        super::super::transactions::enroll(state, &player);
        state
            .active_sessions
            .insert(player.user_id.clone(), "public-rules-session".into());
        let room = state.get_or_create_room(&player.map_id, player.khu);
        room.write().await.players.insert(player.id.clone(), player);
        (room, rx)
    }

    async fn dispatch(
        state: &std::sync::Arc<AppState>,
        room: &std::sync::Arc<tokio::sync::RwLock<crate::state::MapRoom>>,
        id: &str,
        command: &str,
        payload: &Value,
    ) -> Value {
        super::super::handle_social_cmd(state, room, id, command, payload)
            .await
            .expect("public rule must reach its actual social dispatcher")
    }

    #[tokio::test]
    async fn token_exchange_dispatch_commits_before_state_and_replays_after_restart() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        at_npc(&state, &mut player, "thuong_cong_su");
        player.save["bag"] = json!({"tru_ma_lenh":10});
        let id = player.id.clone();
        let before = player.save.clone();
        let (room, mut rx) = dispatch_fixture(&state, player).await;
        let account_before = state.accounts.get(&id).unwrap().save.clone();
        let payload = json!({"rid":1,"ma":"thanh_tam","n":5});

        test_support::fail_writes(&state, true);
        let failed = dispatch(&state, &room, &id, "doilenh.doi", &payload).await;
        assert_eq!(failed["ok"], false);
        assert_eq!(failed["applied"], false);
        assert_eq!(room.read().await.players[&id].save, before);
        assert_eq!(state.accounts.get(&id).unwrap().save, account_before);
        assert!(
            rx.try_recv().is_err(),
            "never publish an uncommitted exchange"
        );

        test_support::fail_writes(&state, false);
        let accepted = dispatch(&state, &room, &id, "doilenh.doi", &payload).await;
        assert_eq!(accepted["ok"], true, "{accepted}");
        let saved = state.accounts.get(&id).unwrap().save.clone();
        assert_eq!(saved["bag"]["tru_ma_lenh"], 5);
        assert_eq!(saved["bag"]["phu_thanh_tam"], 5);
        assert_eq!(saved["bound"]["phu_thanh_tam"], 5);
        assert_eq!(room.read().await.players[&id].persisted_save(), saved);
        let packet: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        assert_eq!(packet["reason"], "doilenh.doi");
        assert_eq!(packet["save"]["bag"]["phu_thanh_tam"], 5);
        assert!(rx.try_recv().is_err(), "publish one committed state packet");
        assert_eq!(
            dispatch(&state, &room, &id, "doilenh.doi", &payload).await,
            accepted
        );
        let conflict = json!({"rid":1,"ma":"thanh_tam","n":1});
        assert_eq!(
            dispatch(&state, &room, &id, "doilenh.doi", &conflict).await["ok"],
            false
        );
        assert_eq!(state.accounts.get(&id).unwrap().save, saved);

        let restarted = test_support::restart(&state);
        let mut player = room.read().await.players[&id].clone();
        player.save = restarted.accounts.get(&id).unwrap().save.clone();
        let (restart_room, _rx) = dispatch_fixture(&restarted, player).await;
        assert_eq!(
            dispatch(&restarted, &restart_room, &id, "doilenh.doi", &payload).await,
            accepted
        );
        assert_eq!(restarted.accounts.get(&id).unwrap().save, saved);
        let reopen = json!({"rid":2,"ma":"thanh_tam","n":1});
        assert_eq!(
            dispatch(&restarted, &restart_room, &id, "doilenh.doi", &reopen).await["ok"],
            true
        );
        let saved = restarted.accounts.get(&id).unwrap().save.clone();
        assert_eq!(saved["bag"]["tru_ma_lenh"], 4);
        assert_eq!(saved["bag"]["phu_thanh_tam"], 6);
        assert_eq!(saved["bound"]["phu_thanh_tam"], 6);
    }

    #[tokio::test]
    async fn title_dispatch_rolls_back_card_selection_cooldown_and_packets_until_commit() {
        for command in ["danhHieu.mo", "danhHieu"] {
            let state = test_support::state();
            let mut player = test_support::player(&state);
            player.save["bag"] = json!({"danh_hieu_lao_to":2});
            player.save["flags"]["danhHieuCo"] = if command == "danhHieu" {
                json!(["lao_to"])
            } else {
                json!([])
            };
            let id = player.id.clone();
            let before = player.clone();
            let (room, mut rx) = dispatch_fixture(&state, player).await;
            let account_before = state.accounts.get(&id).unwrap().save.clone();
            let payload = if command == "danhHieu.mo" {
                json!({"rid":7,"itemId":"danh_hieu_lao_to"})
            } else {
                json!({"rid":7,"id":"lao_to"})
            };

            test_support::fail_writes(&state, true);
            let failed = dispatch(&state, &room, &id, command, &payload).await;
            assert_eq!(failed["ok"], false, "{command}: {failed}");
            assert_eq!(failed["applied"], false);
            {
                let room = room.read().await;
                let player = &room.players[&id];
                assert_eq!(player.save, before.save);
                assert_eq!(player.danh_hieu, before.danh_hieu);
                assert_eq!(player.skill_ready_at, before.skill_ready_at);
                assert_eq!(player.state_q, before.state_q);
            }
            assert_eq!(state.accounts.get(&id).unwrap().save, account_before);
            assert!(rx.try_recv().is_err(), "never publish an uncommitted title");

            test_support::fail_writes(&state, false);
            let accepted = dispatch(&state, &room, &id, command, &payload).await;
            assert_eq!(accepted["ok"], true, "{command}: {accepted}");
            let saved = state.accounts.get(&id).unwrap().save.clone();
            assert_eq!(saved["flags"]["danhHieuDeo"], "lao_to");
            assert_eq!(saved["flags"]["danhHieuCo"], json!(["lao_to"]));
            assert_eq!(
                saved["bag"]["danh_hieu_lao_to"],
                if command == "danhHieu.mo" { 1 } else { 2 }
            );
            let ready = {
                let room = room.read().await;
                let player = &room.players[&id];
                assert_eq!(player.persisted_save(), saved);
                assert_eq!(player.danh_hieu.as_deref(), Some("lao_to"));
                player.skill_ready_at["_title_change"]
            };
            let packet: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
            assert_eq!(packet["reason"], command);
            assert_eq!(packet["save"]["flags"]["danhHieuDeo"], "lao_to");
            assert!(rx.try_recv().is_err(), "publish one committed state packet");
            assert_eq!(
                dispatch(&state, &room, &id, command, &payload).await,
                accepted
            );
            assert_eq!(
                room.read().await.players[&id].skill_ready_at["_title_change"],
                ready
            );
            assert_eq!(state.accounts.get(&id).unwrap().save, saved);
            let conflict = json!({"rid":7,"id":""});
            assert_eq!(
                dispatch(&state, &room, &id, command, &conflict).await["ok"],
                false
            );
            assert_eq!(state.accounts.get(&id).unwrap().save, saved);

            let restarted = test_support::restart(&state);
            let mut player = room.read().await.players[&id].clone();
            player.save = restarted.accounts.get(&id).unwrap().save.clone();
            player.danh_hieu = active_title(&restarted, &player.save, AppState::now_ms());
            let (restart_room, _rx) = dispatch_fixture(&restarted, player).await;
            assert_eq!(
                dispatch(&restarted, &restart_room, &id, command, &payload).await,
                accepted
            );
            assert_eq!(restarted.accounts.get(&id).unwrap().save, saved);
            // Reopening must retain the saved cooldown. A new selection is
            // legitimate only after that real catalog cooldown expires.
            let wait_ms = ready.saturating_sub(AppState::now_ms()).max(0) as u64;
            tokio::time::sleep(std::time::Duration::from_millis(wait_ms + 1)).await;
            let reopen = json!({"rid":8,"id":""});
            assert_eq!(
                dispatch(&restarted, &restart_room, &id, "danhHieu", &reopen).await["ok"],
                true
            );
            let account = restarted.accounts.get(&id).unwrap();
            assert_eq!(account.save["flags"]["danhHieuDeo"], "");
            assert_eq!(account.save["bag"], saved["bag"]);
        }
    }

    #[tokio::test]
    async fn public_rule_dispatch_requires_real_transport_receipts_without_consumption() {
        for (command, payload) in [
            ("doilenh.doi", json!({"ma":"thanh_tam","n":1})),
            ("danhHieu.mo", json!({"itemId":"danh_hieu_lao_to"})),
            ("danhHieu", json!({"id":"lao_to"})),
        ] {
            let state = test_support::state();
            let mut player = test_support::player(&state);
            at_npc(&state, &mut player, "thuong_cong_su");
            player.save["bag"] = json!({"tru_ma_lenh":10,"danh_hieu_lao_to":1});
            player.save["flags"]["danhHieuCo"] = json!(["lao_to"]);
            let id = player.id.clone();
            let before = player.save.clone();
            let (room, mut rx) = dispatch_fixture(&state, player).await;
            let rejected = dispatch(&state, &room, &id, command, &payload).await;
            assert_eq!(rejected["ok"], false, "{command}: {rejected}");
            assert_eq!(room.read().await.players[&id].save, before);
            assert!(rx.try_recv().is_err());
        }
    }
}
