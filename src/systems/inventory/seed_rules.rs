//! Dược Công rules from public Quest, including VN daily counters and starter cap.
use super::{nearby_prop, realm_at_least};
use crate::state::{vn_day, AppState, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, push_player_state, remove_bag_item,
};
use serde_json::{json, Value};

#[derive(Clone, Copy)]
struct Task {
    id: &'static str,
    kind: &'static str,
    reward: i64,
    stones: i64,
    need: u32,
    item: &'static str,
}
fn task(id: &str) -> Option<Task> {
    let (kind, reward, stones, need, item) = match id {
        "linh_chi" => ("collect", 1, 10, 3, "nam_linh_chi"),
        "cau_ca" => ("fishing", 4, 30, 3, ""),
        "ho_tong_chau" => ("escort", 2, 25, 0, ""),
        "truc_gia" => ("collect", 1, 15, 4, "truc_tam"),
        "duoc_moc" => ("collect", 3, 20, 5, "canh_kho"),
        "dai_hoi" => ("tournament", 10, 100, 0, ""),
        "van_tieu" => ("convoy", 3, 10, 0, ""),
        "chien_bang" => ("chien_bang", 2, 10, 0, ""),
        _ => return None,
    };
    let id = match id {
        "linh_chi" => "linh_chi",
        "cau_ca" => "cau_ca",
        "ho_tong_chau" => "ho_tong_chau",
        "truc_gia" => "truc_gia",
        "duoc_moc" => "duoc_moc",
        "dai_hoi" => "dai_hoi",
        "van_tieu" => "van_tieu",
        _ => "chien_bang",
    };
    Some(Task {
        id,
        kind,
        reward,
        stones,
        need,
        item,
    })
}
fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}
fn active(save: &Value) -> Option<Task> {
    if save["seedQuest"]["active"] != true {
        return None;
    }
    task(save["seedQuest"]["task"].as_str()?)
}
fn near_npc(state: &AppState, p: &OnlinePlayer, id: &str) -> bool {
    nearby_prop(state, p, id).is_some_and(|prop| {
        let x = (prop["tx"].as_f64().unwrap_or(-999.0) + 0.5) * 32.0;
        let y = (prop["ty"].as_f64().unwrap_or(-999.0) + 1.0) * 32.0;
        (p.x - x).hypot(p.y - y) <= prop["r"].as_f64().unwrap_or(48.0)
    })
}
pub(super) fn can_add(state: &AppState, save: &Value, items: &[(&str, u32)]) -> bool {
    let mut bag = save["bag"].as_object().cloned().unwrap_or_default();
    for (id, qty) in items {
        let total = bag
            .get(*id)
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .saturating_add(u64::from(*qty));
        if *qty == 0 || total > 9999 || state.game_data["ITEMS"].get(*id).is_none() {
            return false;
        }
        bag.insert((*id).into(), json!(total));
    }
    let slots = bag
        .iter()
        .filter(|(id, n)| {
            n.as_u64().unwrap_or(0) > 0 && state.game_data["ITEMS"].get(*id).is_some()
        })
        .count();
    slots <= save["bagSlots"].as_u64().unwrap_or(90).clamp(90, 300) as usize
}
fn reset(save: &mut Value) {
    let round = save["seedQuest"]["round"].as_u64().unwrap_or(0);
    let daily = save["seedQuest"]["daily"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    save["seedQuest"] =
        json!({"active":false,"task":null,"collected":{},"round":round,"daily":daily});
}
fn reward(p: &mut OnlinePlayer, t: Task) -> Value {
    let realm = p.save["realm"].as_str().unwrap_or("pham_nhan");
    let used = p.save["dcTanThu"].as_i64().unwrap_or(0).max(0);
    let extra = if realm_at_least(realm, "luyen_khi_10") {
        0
    } else {
        t.reward.min((50 - used).max(0))
    };
    p.save["dcTanThu"] = json!(used.saturating_add(extra));
    p.save["duocCong"] = json!(p.save["duocCong"]
        .as_i64()
        .unwrap_or(0)
        .max(0)
        .saturating_add(t.reward + extra));
    let round = p.save["seedQuest"]["round"]
        .as_u64()
        .unwrap_or(0)
        .saturating_add(1);
    reset(&mut p.save);
    p.save["seedQuest"]["round"] = json!(round);
    add_stones(&mut p.save, t.stones);
    push_player_state(p, "seed.complete", None);
    json!({"ok":true,"taskId":t.id,"reward":t.reward+extra,"stones":t.stones})
}

/// Only authoritative tournament/convoy/ladder result handlers may call this.
pub(super) fn record_activity_win(p: &mut OnlinePlayer, kind: &str, now: i64) -> Option<Value> {
    let t = active(&p.save)?;
    if t.kind != kind || !["tournament", "convoy", "chien_bang"].contains(&kind) {
        return None;
    }
    if t.id == "dai_hoi" {
        p.save["seedQuest"]["daily"][t.id] = json!({"day":vn_day(now),"n":1});
    }
    Some(reward(p, t))
}

pub(super) fn handle(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if ![
        "seed.start",
        "seed.collect",
        "seed.complete",
        "seed.escortComplete",
        "seed.cancel",
        "seed.buyPack",
    ]
    .contains(&cmd)
    {
        return None;
    }
    if p.downed || p.hp <= 0.0 {
        return Some(fail("Đang trọng thương."));
    }
    let result = match cmd {
        "seed.start" => {
            let Some(t) = payload["taskId"].as_str().and_then(task) else {
                return Some(fail("Việc Dược Công không hợp lệ."));
            };
            if p.save["stage"].as_u64().unwrap_or(0) < 8 || !near_npc(state, p, "dai_phu") {
                return Some(fail("Hãy nhận việc tại Đại Phu sau nhiệm vụ thứ tám."));
            }
            if active(&p.save).is_some() {
                return Some(fail("Đang làm một việc Dược Công khác."));
            }
            if t.id == "van_tieu"
                && !realm_at_least(p.save["realm"].as_str().unwrap_or("pham_nhan"), "truc_co_1")
            {
                return Some(fail("Cần Trúc Cơ để nhận việc Vận Tiêu."));
            }
            let day = vn_day(now);
            let entry = &p.save["seedQuest"]["daily"][t.id];
            let runs = if entry["day"] == day {
                entry["n"].as_u64().unwrap_or(0)
            } else {
                0
            };
            if runs >= if t.id == "dai_hoi" { 1 } else { 3 } {
                return Some(fail("Hôm nay đã hết lượt việc này."));
            }
            reset(&mut p.save);
            p.save["seedQuest"]["active"] = json!(true);
            p.save["seedQuest"]["task"] = json!(t.id);
            p.save["seedQuest"]["daily"][t.id] = json!({"day":day,"n":runs+1});
            json!({"ok":true,"taskId":t.id})
        }
        "seed.cancel" => {
            let Some(t) = active(&p.save) else {
                return Some(fail("Không có việc Dược Công đang làm."));
            };
            let entry = &p.save["seedQuest"]["daily"][t.id];
            let today = vn_day(now);
            let runs = if entry.as_str() == Some(today.as_str()) {
                1
            } else if entry["day"] == today {
                entry["n"].as_u64().unwrap_or(0)
            } else {
                0
            };
            if runs == 1 {
                p.save["seedQuest"]["daily"]
                    .as_object_mut()
                    .map(|d| d.remove(t.id));
            } else if runs > 1 {
                p.save["seedQuest"]["daily"][t.id]["n"] = json!(runs - 1);
            }
            reset(&mut p.save);
            json!({"ok":true})
        }
        "seed.collect" => {
            let Some(t) = active(&p.save).filter(|t| t.kind == "collect") else {
                return Some(fail("Không có việc thu gom tương ứng."));
            };
            let id = payload["propId"].as_str().unwrap_or("");
            let (prefix, limit, physical) = match t.id {
                "linh_chi" => ("linh_chi_", 10, id),
                "truc_gia" => ("truc_gia_", 4, id),
                _ => ("canh_kho_", 5, "co_thu_linh_moc"),
            };
            let valid = id
                .strip_prefix(prefix)
                .and_then(|s| s.parse::<usize>().ok())
                .is_some_and(|n| (1..=limit).contains(&n) && id == format!("{prefix}{n}"));
            if !valid
                || p.save["seedQuest"]["collected"][id] == true
                || bag_item_count(&p.save, t.item) >= t.need
            {
                return Some(fail("Vật liệu này đã lấy hoặc không thuộc việc đang làm."));
            }
            if nearby_prop(state, p, physical).is_none() {
                return Some(fail("Phải đến đúng vị trí để thu gom."));
            }
            if !can_add(state, &p.save, &[(t.item, 1)]) {
                return Some(fail("Hành trang đã đầy."));
            }
            p.save["seedQuest"]["collected"][id] = json!(true);
            add_bag_item(&mut p.save, t.item, 1);
            json!({"ok":true,"itemId":t.item})
        }
        "seed.complete" | "seed.escortComplete" => {
            let Some(t) = active(&p.save) else {
                return Some(fail("Không có việc Dược Công đang làm."));
            };
            if cmd == "seed.escortComplete" {
                if t.kind != "escort" || p.map_id != "tan_vien" || !near_npc(state, p, "su_phu") {
                    return Some(fail("Hãy đưa người cháu tới Thầy Ông Nội tại Tản Viên."));
                }
            } else {
                if !["collect", "fishing"].contains(&t.kind) {
                    return Some(fail("Việc này được chốt bởi kết quả hoạt động."));
                }
                if !near_npc(state, p, "dai_phu") {
                    return Some(fail("Hãy mang vật liệu về Đại Phu."));
                }
                if t.kind == "fishing" {
                    if bag_item_count(&p.save, "ca_song")
                        .saturating_add(bag_item_count(&p.save, "linh_ngu"))
                        < t.need
                    {
                        return Some(fail("Chưa đủ ba con cá."));
                    }
                    let normal = bag_item_count(&p.save, "ca_song").min(t.need);
                    if normal > 0 {
                        remove_bag_item(&mut p.save, "ca_song", normal);
                    }
                    if normal < t.need {
                        remove_bag_item(&mut p.save, "linh_ngu", t.need - normal);
                    }
                } else if !remove_bag_item(&mut p.save, t.item, t.need) {
                    return Some(fail("Chưa đủ vật liệu trả việc."));
                }
            }
            return Some(reward(p, t));
        }
        "seed.buyPack" => {
            if p.save["stage"].as_u64().unwrap_or(0) < 8 || !near_npc(state, p, "dai_phu") {
                return Some(fail("Hãy đổi hạt giống tại Đại Phu."));
            }
            let id = payload["packId"]
                .as_str()
                .or_else(|| payload["id"].as_str())
                .unwrap_or("");
            let Some(pack) = state.world_data["Quest"]["SEED_PACKS"]
                .as_array()
                .and_then(|a| a.iter().find(|p| p["id"] == id))
            else {
                return Some(fail("Gói hạt không hợp lệ."));
            };
            let realm = p.save["realm"].as_str().unwrap_or("pham_nhan");
            if pack["realm"]
                .as_str()
                .is_some_and(|r| !realm_at_least(realm, r))
            {
                return Some(fail("Chưa đủ cảnh giới đổi gói hạt."));
            }
            let points = p.save["duocCong"].as_i64().unwrap_or(0);
            let cost = pack["cost"].as_i64().unwrap_or(i64::MAX);
            if cost <= 0 || points < cost {
                return Some(fail("Không đủ Dược Công."));
            }
            let items: Vec<_> = pack["give"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| Some((v[0].as_str()?, u32::try_from(v[1].as_u64()?).ok()?)))
                .collect();
            if items.is_empty() || !can_add(state, &p.save, &items) {
                return Some(fail("Hành trang không đủ chỗ cho cả gói hạt."));
            }
            let bound = !realm_at_least(realm, "luyen_khi_13");
            p.save["duocCong"] = json!(points - cost);
            for (item, qty) in items {
                add_bag_item(&mut p.save, item, qty);
                if bound {
                    if !p.save["bound"].is_object() {
                        p.save["bound"] = json!({});
                    }
                    p.save["bound"][item] = json!(p.save["bound"][item]
                        .as_u64()
                        .unwrap_or(0)
                        .saturating_add(u64::from(qty)));
                }
            }
            json!({"ok":true})
        }
        _ => unreachable!(),
    };
    push_player_state(p, cmd, None);
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    fn at(state: &AppState, p: &mut OnlinePlayer, map: &str, id: &str) {
        p.map_id = map.into();
        let m = state.find_map_def(map).unwrap();
        let prop = m["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == id)
            .unwrap();
        p.x = (prop["tx"].as_f64().unwrap() + 0.5) * 32.0;
        p.y = (prop["ty"].as_f64().unwrap() + 1.0) * 32.0;
    }
    #[test]
    fn collect_checks_real_nodes_uniqueness_consumption_and_daily_refund() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        p.save["stage"] = json!(8);
        let now = AppState::now_ms();
        assert_eq!(
            handle(&s, &mut p, "seed.start", &json!({"taskId":"truc_gia"}), now).unwrap()["ok"],
            false
        );
        at(&s, &mut p, "duoc_vien", "dai_phu");
        assert_eq!(
            handle(&s, &mut p, "seed.start", &json!({"taskId":"truc_gia"}), now).unwrap()["ok"],
            true
        );
        let before = p.save.clone();
        assert_eq!(
            handle(
                &s,
                &mut p,
                "seed.collect",
                &json!({"propId":"truc_gia_1","qty":9999}),
                now
            )
            .unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
        for n in 1..=4 {
            let id = format!("truc_gia_{n}");
            at(&s, &mut p, "thanh_truc_lam", &id);
            assert_eq!(
                handle(&s, &mut p, "seed.collect", &json!({"propId":id}), now).unwrap()["ok"],
                true
            );
            assert_eq!(
                handle(&s, &mut p, "seed.collect", &json!({"propId":id}), now).unwrap()["ok"],
                false
            );
        }
        at(&s, &mut p, "duoc_vien", "dai_phu");
        assert_eq!(
            handle(&s, &mut p, "seed.complete", &json!({}), now).unwrap()["reward"],
            2
        );
        assert_eq!(bag_item_count(&p.save, "truc_tam"), 0);
        assert_eq!(p.save["seedQuest"]["daily"]["truc_gia"]["n"], 1);
        assert_eq!(p.save["seedQuest"]["round"], 1);
        assert_eq!(
            handle(&s, &mut p, "seed.complete", &json!({}), now).unwrap()["ok"],
            false
        );
        handle(&s, &mut p, "seed.start", &json!({"taskId":"truc_gia"}), now);
        handle(&s, &mut p, "seed.cancel", &json!({}), now);
        assert_eq!(p.save["seedQuest"]["daily"]["truc_gia"]["n"], 1);
    }
    #[test]
    fn fishing_respects_bonus_cap_and_buys_bound_pack_atomically() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        p.save["stage"] = json!(8);
        p.save["dcTanThu"] = json!(49);
        at(&s, &mut p, "duoc_vien", "dai_phu");
        let now = AppState::now_ms();
        handle(&s, &mut p, "seed.start", &json!({"taskId":"cau_ca"}), now);
        add_bag_item(&mut p.save, "ca_song", 2);
        add_bag_item(&mut p.save, "linh_ngu", 2);
        let done = handle(&s, &mut p, "seed.complete", &json!({}), now).unwrap();
        assert_eq!(done["reward"], 5);
        assert_eq!(p.save["dcTanThu"], 50);
        assert_eq!(bag_item_count(&p.save, "ca_song"), 0);
        assert_eq!(bag_item_count(&p.save, "linh_ngu"), 1);
        assert_eq!(
            handle(
                &s,
                &mut p,
                "seed.buyPack",
                &json!({"packId":"pham","cost":0}),
                now
            )
            .unwrap()["ok"],
            true
        );
        assert_eq!(p.save["duocCong"], 3);
        assert_eq!(p.save["bound"]["hat_linh_diep"], 4);
        let before = p.save.clone();
        assert_eq!(
            handle(&s, &mut p, "seed.buyPack", &json!({"packId":"dia"}), now).unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
    #[test]
    fn activity_rewards_reject_client_completion_and_enforce_vn_daily_limit() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        p.save["stage"] = json!(8);
        at(&s, &mut p, "duoc_vien", "dai_phu");
        let now = AppState::now_ms();
        handle(&s, &mut p, "seed.start", &json!({"taskId":"dai_hoi"}), now);
        assert_eq!(
            handle(&s, &mut p, "seed.complete", &json!({"win":true}), now).unwrap()["ok"],
            false
        );
        assert!(record_activity_win(&mut p, "convoy", now).is_none());
        assert_eq!(
            record_activity_win(&mut p, "tournament", now).unwrap()["reward"],
            20
        );
        assert!(record_activity_win(&mut p, "tournament", now).is_none());
        assert_eq!(
            handle(&s, &mut p, "seed.start", &json!({"taskId":"dai_hoi"}), now).unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &s,
                &mut p,
                "seed.start",
                &json!({"taskId":"dai_hoi"}),
                now + 86_400_000
            )
            .unwrap()["ok"],
            true
        );
    }
}
