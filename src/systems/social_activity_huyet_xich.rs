//! Public Huyết Xích protocol on the authoritative encounter engine.
//! Admission confirmation in the shipped client charges 100 stones although
//! its NPC choice says “Miễn phí”; the confirmation is retained and the label
//! is repaired. Hidden gathering yields use the stated local value (six).
use super::{commit_shared, create_stage, fail, shared_from, warp, SAVE};
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{add_bag_item, push_player_state, send_to_player};
use serde_json::{json, Value};

const MAPS: [&str; 3] = ["rung_mang_xa", "mach_dat_dong", "dam_lay_boss"];
const HARVEST_MS: i64 = 2000;

pub(super) fn managed(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["nativeHuyetXich"] == true
}
fn date(now: i64) -> String {
    chrono::DateTime::from_timestamp_millis(now + 25_200_000)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}
pub(super) fn quota(p: &OnlinePlayer) -> u64 {
    if p.save["realm"]
        .as_str()
        .unwrap_or("")
        .starts_with("truc_co")
    {
        4
    } else {
        5
    }
}
pub(super) fn used(p: &OnlinePlayer, now: i64) -> u64 {
    if p.save["flags"]["huyetSacDay"] == date(now) {
        p.save["flags"]["huyetSacCount"].as_u64().unwrap_or(0)
    } else {
        0
    }
}

pub(super) fn entry_error(state: &AppState, p: &OnlinePlayer, now: i64) -> Option<&'static str> {
    let mut spec = super::spec("huyetsac").unwrap();
    spec.daily = u64::MAX;
    if let Err(why) = super::allowed(state, p, spec, now) {
        return Some(why);
    }
    if used(p, now) >= quota(p) {
        return Some("Đã dùng hết lượt Huyết Xích hôm nay.");
    }
    None
}

pub(super) fn initialize(state: &AppState, session: &mut Value, now: i64) {
    session["nativeHuyetXich"] = json!(true);
    session["id"] = json!(format!("hx-{}", session["id"].as_str().unwrap_or("")));
    let duration = state
        .find_map_def(MAPS[0])
        .and_then(|m| m["partyDungeon"]["durationSec"].as_i64())
        .filter(|n| *n > 0)
        .unwrap_or(900)
        * 1000;
    session["end"] = json!(now + duration);
    session["hxHarvested"] = json!([]);
    session["hxStages"] = json!({});
    session["hxCleared"] = json!(false);
}

pub(super) fn admit_flags(p: &mut OnlinePlayer, now: i64) {
    let n = used(p, now) + 1;
    p.save["flags"]["huyetSacDay"] = json!(date(now));
    p.save["flags"]["huyetSacCount"] = json!(n);
}

pub(super) fn complete(session: &mut Value, now: i64) -> bool {
    if session["nativeHuyetXich"] != true {
        return false;
    }
    if !session["mobs"]
        .as_array()
        .is_some_and(|m| m.iter().all(|m| m["dead"] == true))
    {
        return true;
    }
    session["hxCleared"] = json!(true);
    if session["stage"] == 3 && session["won"] != true {
        session["won"] = json!(true);
        session["hxCollapseAt"] = json!(now + 120_000);
        session["end"] = json!(now + 120_000);
    }
    true
}

pub(super) fn advance(session: &mut Value, now: i64) -> bool {
    if session["nativeHuyetXich"] != true || session["done"] == true {
        return false;
    }
    if session["won"] == true && now >= session["hxCollapseAt"].as_i64().unwrap_or(i64::MAX) {
        session["done"] = json!(true);
        return true;
    }
    false
}

pub(super) fn packet(p: &OnlinePlayer, now: i64) -> Value {
    let s = &p.save[SAVE];
    json!({"op":"party","act":"huyet_state","used":used(p,now),"expiresAt":if managed(p)&&s["active"]==true{s["end"].clone()}else{json!(0)},"collapseAt":s["hxCollapseAt"],"harvested":s["hxHarvested"].as_array().cloned().unwrap_or_default(),"serverNow":now})
}

pub(super) fn send_state(p: &OnlinePlayer, now: i64) {
    send_to_player(p, &packet(p, now));
}

fn item(node: &Value) -> Option<&'static str> {
    match node["type"].as_str()? {
        "bich_ngoc_chop" => Some("co_bich_moc"),
        "tran_than_thach" => Some("tran_than_thach"),
        "dia_linh_qua" => Some("dia_linh_qua"),
        "truc_co_thao" => Some("truc_co_thao"),
        _ => None,
    }
}

pub(super) fn action(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    act: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let Some(p) = room.players.get(id) else {
        return fail("Không tìm thấy đạo hữu.");
    };
    if act == "huyet_status" {
        send_state(p, now);
        return json!({"ok":true});
    }
    if !managed(p) || p.save[SAVE]["active"] != true {
        return fail("Chưa có lượt Huyết Xích đang mở.");
    }
    let session = shared_from(state, p);
    if act == "leave_dungeon" {
        let p = room.players.get_mut(id).unwrap();
        let result = super::super::commit_gameplay(state, p, "huyetsac.roi", payload, |p| {
            p.save[SAVE]["pendingWarp"] = warp(state, "mieu_hoang", 1);
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["abandoned"] = json!(true);
            p.save[SAVE]["rewarded"] = json!(true);
            p.save[SAVE]["hxChannel"] = Value::Null;
            json!({"ok":true})
        });
        if result["ok"] == true {
            push_player_state(p, "party.leave_dungeon", None);
            send_state(p, now);
        }
        return result;
    }
    if act != "huyet_harvest" {
        return fail("Không có thao tác Huyết Xích này.");
    }
    if p.downed
        || p.hp <= 0.0
        || p.map_id != session["map"].as_str().unwrap_or("")
        || p.khu as u64 != session["khu"].as_u64().unwrap_or(0)
        || now >= session["end"].as_i64().unwrap_or(0)
    {
        return fail("Chưa ở trong Cấm Địa còn hiệu lực.");
    }
    if session["hxCleared"] != true {
        return fail("Cấm chế còn phong — hạ hết yêu thú trong khu trước.");
    }
    let prop = payload["propId"].as_str().unwrap_or("");
    let key = format!("{}:{prop}", p.map_id);
    if session["hxHarvested"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|v| v == &key)
    {
        return fail("Điểm này tổ đội đã thu hoạch.");
    }
    let map = state.find_map_def(&p.map_id).unwrap_or(Value::Null);
    let Some(node) = map["props"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| p["id"] == prop && item(p).is_some())
    else {
        return fail("Không có tài nguyên này.");
    };
    let x = (node["tx"].as_f64().unwrap_or(-100.0) + 0.5) * 32.0;
    let y = (node["ty"].as_f64().unwrap_or(-100.0) + 1.0) * 32.0;
    if (p.x - x).hypot(p.y - y) > 100.0 {
        return fail("Hãy lại gần điểm tài nguyên.");
    }
    let p = room.players.get_mut(id).unwrap();
    let result = super::super::commit_gameplay(state, p, "huyetsac.hai", payload, |p| {
        if p.save[SAVE]["hxChannel"]["end"].as_i64().unwrap_or(0) > now {
            return fail("Đang thu hoạch — chờ hoàn tất.");
        }
        p.save[SAVE]["hxChannel"] = json!({"propId":prop,"key":key,"map":p.map_id,"x":p.x,"y":p.y,"combat":p.last_combat_ms,"end":now+HARVEST_MS,"item":item(node)});
        json!({"ok":true})
    });
    if result["ok"] == true {
        send_to_player(
            p,
            &json!({"op":"party","act":"huyet_thu","propId":prop,"ms":HARVEST_MS}),
        );
    }
    result
}

/// Complete a server-timed harvest and publish the shared node receipt with
/// the recipient's bag in one roster transaction, including storage rollback.
pub(super) fn tick_harvest(state: &AppState, room: &mut MapRoom, now: i64) {
    let ids: Vec<_> = room
        .players
        .values()
        .filter(|p| managed(p) && p.save[SAVE]["hxChannel"].is_object())
        .map(|p| p.id.clone())
        .collect();
    for id in ids {
        let p = &room.players[&id];
        let channel = p.save[SAVE]["hxChannel"].clone();
        let session = shared_from(state, p);
        let interrupted = p.downed
            || p.hp <= 0.0
            || p.map_id != channel["map"].as_str().unwrap_or("")
            || (p.x - channel["x"].as_f64().unwrap_or(p.x))
                .hypot(p.y - channel["y"].as_f64().unwrap_or(p.y))
                > 12.0
            || p.last_combat_ms != channel["combat"].as_i64().unwrap_or(0)
            || session["active"] != true
            || session["end"].as_i64().unwrap_or(0) <= now;
        if !interrupted && now < channel["end"].as_i64().unwrap_or(i64::MAX) {
            continue;
        }
        let key = channel["key"].as_str().unwrap_or("");
        let item = channel["item"].as_str().unwrap_or("");
        let already = session["hxHarvested"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|v| v == key);
        let capacity = super::super::can_add_item(state, &p.save, item, 6);
        let mut players: Vec<_> = room
            .players
            .values()
            .filter(|p| p.save[SAVE]["id"] == session["id"] && p.save[SAVE]["active"] == true)
            .cloned()
            .collect();
        let result = state.transact_players_state(&mut players, |roster| {
            for p in roster.iter_mut() {
                if p.id == id {
                    p.save[SAVE]["hxChannel"] = Value::Null;
                    if !interrupted && !already && capacity {
                        add_bag_item(&mut p.save, item, 6);
                    }
                }
                if !interrupted && !already && capacity {
                    p.save[SAVE]["hxHarvested"] = session["hxHarvested"].clone();
                    p.save[SAVE]["hxHarvested"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!(key));
                    p.save[SAVE]["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
                }
            }
            (json!({"ok":true}), true)
        });
        if result.is_ok() || result.as_ref().is_err_and(|e| e.published) {
            for mut p in players {
                if p.id == id {
                    push_player_state(&mut p, "party.huyet_harvest", None);
                    if interrupted || already || !capacity {
                        send_to_player(
                            &p,
                            &json!({"op":"party","act":"huyet_thu_huy","why":if interrupted{"Đã ngắt thu hoạch do di chuyển hoặc giao đấu."}else if already{"Tổ đội vừa thu hoạch điểm này."}else{"Túi đã đầy."}}),
                        );
                    }
                }
                send_state(&p, now);
                room.players.insert(p.id.clone(), p);
            }
        }
    }
}

/// Public portals advance the complete admitted session after the current
/// map is cleared. Return travel restores its saved enemies, never respawns
/// rewards. The websocket's next tick executes each durable pending warp.
pub(super) fn portal(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    destination: &str,
    now: i64,
) -> Value {
    let Some(p) = room.players.get(id) else {
        return fail("Không tìm thấy đạo hữu.");
    };
    if !managed(p) || p.save[SAVE]["active"] != true || p.downed {
        return fail("Chưa có lượt Huyết Xích còn hiệu lực.");
    }
    let mut session = shared_from(state, p);
    let source = session["map"].as_str().unwrap_or("").to_owned();
    if p.map_id != source || p.khu as u64 != session["khu"].as_u64().unwrap_or(0) {
        return fail("Chưa ở trong Cấm Địa của lượt này.");
    }
    let Some(target) = MAPS.iter().position(|m| *m == destination) else {
        return fail("Cổng không nối tới Cấm Địa này.");
    };
    let current = session["stage"].as_u64().unwrap_or(1) as usize - 1;
    if current.abs_diff(target) != 1 || now >= session["end"].as_i64().unwrap_or(0) {
        return fail("Cổng không nối tới khu này.");
    }
    if target > current && session["hxCleared"] != true {
        return fail("Cấm chế còn phong — hạ hết yêu thú trước khi sang khu.");
    }
    let map = state.find_map_def(&source).unwrap_or(Value::Null);
    let Some(portal) = map["portals"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|portal| {
            portal["toMap"] == destination
                && (p.x - (portal["tx"].as_f64().unwrap_or(-100.0) + 0.5) * 32.0)
                    .hypot(p.y - (portal["ty"].as_f64().unwrap_or(-100.0) + 0.5) * 32.0)
                    <= 120.0
        })
    else {
        return fail("Phải đứng gần cổng nối với bản đồ đích.");
    };
    session["hxStages"][&source] = json!({"mobs":session["mobs"],"cleared":session["hxCleared"]});
    let previous = session["hxStages"][destination].clone();
    create_stage(state, &mut session, target as u64 + 1);
    session["hxCleared"] = json!(false);
    if previous.is_object() {
        session["mobs"] = previous["mobs"].clone();
        session["hxCleared"] = previous["cleared"].clone();
    }
    session["hxPortalSpawn"] = portal["targetSpawn"].clone();
    session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
    if !commit_shared(state, room, &session) {
        return fail("Chưa lưu được hành trình Cấm Địa.");
    }
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == session["id"] && p.save[SAVE]["active"] == true)
    {
        push_player_state(p, "huyetsac.portal", None);
    }
    json!({"ok":true,"toast":"Đã mở lối cho tổ đội."})
}

pub(super) fn notice(p: &OnlinePlayer) {
    send_to_player(
        p,
        &json!({"op":"party","act":"notice","text":"Huyết Xích: 1–6 người, 15 phút, 5 lượt/ngày (Trúc Cơ: 4). Xác nhận mở cửa thu 100 Linh Thạch/người. Hạ hết quái để gỡ phong ấn, hái mỗi điểm tài nguyên một lần cho đội (đứng yên 2 giây; công thức cục bộ: sáu nguyên liệu/điểm), qua cổng để tiến tới khu tiếp theo. Hạ Thú Vương thì còn 2 phút thu thập trước khi sụp."}),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::ServerConfig, state::test_support};
    use std::sync::Arc;

    fn fixture(count: usize) -> (Arc<AppState>, Vec<OnlinePlayer>, i64) {
        let state = test_support::state();
        let now = AppState::now_ms();
        let map = state.find_map_def("mieu_hoang").unwrap();
        let npc = map["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "nu_tu_mieu_hoang")
            .unwrap();
        let mut players = vec![];
        for i in 0..count {
            let account =
                state.create_or_get_guest(&format!("HuyetXich{i}"), &ServerConfig::default());
            let mut p = test_support::player(&state);
            p.id = account.user_id.clone();
            p.user_id = account.user_id;
            p.map_id = "mieu_hoang".into();
            p.khu = 1;
            p.save["realm"] = json!("luyen_khi_7");
            p.save["stones"] = json!(1000);
            p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
            p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
            players.push(p);
        }
        (state, players, now)
    }

    async fn running() -> (
        Arc<AppState>,
        Arc<tokio::sync::RwLock<MapRoom>>,
        Vec<String>,
        i64,
    ) {
        let (state, mut roster, now) = fixture(2);
        let source = state.get_or_create_room("mieu_hoang", 1);
        let result = {
            let mut room = source.write().await;
            super::super::start_party_huyet_xich(&state, &mut room, &mut roster, now)
        };
        assert_eq!(result["ok"], true, "{result}");
        let room = state.get_or_create_room(
            MAPS[0],
            roster[0].save[SAVE]["khu"].as_u64().unwrap() as u32,
        );
        let ids = roster.iter().map(|p| p.id.clone()).collect();
        for mut p in roster {
            p.map_id = MAPS[0].into();
            p.khu = p.save[SAVE]["khu"].as_u64().unwrap() as u32;
            room.write().await.players.insert(p.id.clone(), p);
        }
        {
            let mut room = room.write().await;
            let s = room.players.values().next().unwrap().save[SAVE].clone();
            super::super::load_stage(&state, &mut room, &s);
        }
        (state, room, ids, now)
    }

    #[tokio::test]
    async fn huyet_xich_native_solo_public_quota_duration_fee_and_atomic_admission() {
        let (state, mut roster, now) = fixture(1);
        let source = state.get_or_create_room("mieu_hoang", 1);
        let mut room = source.write().await;
        let before = roster[0].persisted_save();
        test_support::fail_writes(&state, true);
        assert_eq!(
            super::super::start_party_huyet_xich(&state, &mut room, &mut roster, now)["ok"],
            false
        );
        assert_eq!(roster[0].persisted_save(), before);
        test_support::fail_writes(&state, false);
        assert_eq!(
            super::super::start_party_huyet_xich(&state, &mut room, &mut roster, now)["ok"],
            true
        );
        let p = &roster[0];
        assert!(managed(p));
        assert_eq!(used(p, now), 1);
        assert_eq!(quota(p), 5);
        assert_eq!(p.save["stones"], 900);
        assert_eq!(p.save[SAVE]["end"], now + 900_000);
        assert_eq!(packet(p, now)["used"], 1);
        assert_eq!(packet(p, now)["act"], "huyet_state");
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            p.persisted_save()
        );
    }

    #[tokio::test]
    async fn huyet_xich_clear_keeps_resources_harvest_is_timed_shared_once_and_storage_safe() {
        let (state, arc, ids, now) = running().await;
        let mut room = arc.write().await;
        let map = state.find_map_def(MAPS[0]).unwrap();
        let node = map["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| item(p).is_some())
            .unwrap();
        let payload = json!({"propId":node["id"],"n":99999,"itemId":"truc_co_dan"});
        assert_eq!(
            action(
                &state,
                &mut room,
                &ids[0],
                "huyet_harvest",
                &payload,
                now + 1
            )["ok"],
            false
        );
        let enemies: Vec<_> = room.enemies.keys().cloned().collect();
        assert!(!enemies.is_empty());
        for enemy in enemies {
            super::super::hit(&state, &mut room, &ids[0], &enemy, 1e9, now + 1);
        }
        assert_eq!(room.players[&ids[0]].save[SAVE]["stage"], 1);
        assert_eq!(room.players[&ids[0]].save[SAVE]["map"], MAPS[0]);
        assert_eq!(room.players[&ids[0]].save[SAVE]["hxCleared"], true);
        for id in &ids {
            let p = room.players.get_mut(id).unwrap();
            p.x = (node["tx"].as_f64().unwrap() + 0.5) * 32.0;
            p.y = (node["ty"].as_f64().unwrap() + 1.0) * 32.0;
        }
        for id in &ids {
            assert_eq!(
                action(&state, &mut room, id, "huyet_harvest", &payload, now + 2)["ok"],
                true
            );
        }
        tick_harvest(&state, &mut room, now + 1000);
        assert_eq!(room.players[&ids[0]].save[SAVE]["hxHarvested"], json!([]));
        test_support::fail_writes(&state, true);
        tick_harvest(&state, &mut room, now + 2003);
        assert_eq!(room.players[&ids[0]].save[SAVE]["hxHarvested"], json!([]));
        test_support::fail_writes(&state, false);
        tick_harvest(&state, &mut room, now + 2003);
        let gained: u64 = ids
            .iter()
            .map(|id| {
                room.players[id].save["bag"][item(node).unwrap()]
                    .as_u64()
                    .unwrap_or(0)
            })
            .sum();
        assert_eq!(gained, 6);
        for id in &ids {
            assert_eq!(
                room.players[id].save[SAVE]["hxHarvested"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            assert_eq!(
                action(&state, &mut room, id, "huyet_harvest", &payload, now + 2004)["ok"],
                false
            );
        }
        let snapshot = room.players[&ids[0]].persisted_save();
        tick_harvest(&state, &mut room, now + 3000);
        assert_eq!(room.players[&ids[0]].persisted_save(), snapshot);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&room.players[&ids[0]].user_id)
                .unwrap()
                .save,
            snapshot
        );
    }

    #[tokio::test]
    async fn huyet_xich_portals_require_clear_and_proximity_and_checkpoint_roster_before_warp() {
        let (state, arc, ids, now) = running().await;
        let mut room = arc.write().await;
        let map = state.find_map_def(MAPS[0]).unwrap();
        let portal_node = map["portals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["toMap"] == MAPS[1])
            .unwrap();
        assert_eq!(
            portal(&state, &mut room, &ids[0], MAPS[1], now + 1)["ok"],
            false
        );
        let enemies: Vec<_> = room.enemies.keys().cloned().collect();
        for enemy in enemies {
            super::super::hit(&state, &mut room, &ids[0], &enemy, 1e9, now + 1);
        }
        {
            let p = room.players.get_mut(&ids[0]).unwrap();
            p.x = (portal_node["tx"].as_f64().unwrap() + 0.5) * 32.0;
            p.y = (portal_node["ty"].as_f64().unwrap() + 0.5) * 32.0;
        }
        let before = room.players[&ids[0]].save.clone();
        test_support::fail_writes(&state, true);
        assert_eq!(
            portal(&state, &mut room, &ids[0], MAPS[1], now + 2)["ok"],
            false
        );
        assert_eq!(room.players[&ids[0]].save, before);
        test_support::fail_writes(&state, false);
        let result = portal(&state, &mut room, &ids[0], MAPS[1], now + 2);
        assert_eq!(result["ok"], true, "{result}");
        for id in &ids {
            let s = &room.players[id].save[SAVE];
            assert_eq!(s["stage"], 2);
            assert_eq!(s["map"], MAPS[1]);
            assert_eq!(s["pendingWarp"]["mapId"], MAPS[1]);
            assert_eq!(s["pendingWarp"]["tx"], portal_node["targetSpawn"]["tx"]);
            assert_eq!(s["hxStages"][MAPS[0]]["cleared"], true);
        }
    }

    #[test]
    fn huyet_xich_collapse_and_truc_co_quota_use_public_rules() {
        let (state, mut roster, now) = fixture(1);
        let p = &mut roster[0];
        p.save["realm"] = json!("truc_co_1");
        p.save["flags"]["huyetSacDay"] = json!(date(now));
        p.save["flags"]["huyetSacCount"] = json!(4);
        assert_eq!(quota(p), 4);
        assert!(entry_error(&state, p, now).unwrap().contains("hết lượt"));
        let mut session = json!({"nativeHuyetXich":true,"stage":3,"mobs":[{"dead":true}],"done":false,"won":false});
        assert!(complete(&mut session, now));
        assert_eq!(session["done"], false);
        assert_eq!(session["end"], now + 120_000);
        assert!(!advance(&mut session, now + 119_999));
        assert!(advance(&mut session, now + 120_000));
        assert_eq!(session["won"], true);
    }
}
