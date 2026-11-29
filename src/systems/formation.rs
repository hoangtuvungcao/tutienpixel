//! Authoritative room-scoped formation placement and upkeep.
//!
//! Placement, costs, upkeep, destructible cores and the catalog combat effects.

use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    add_stones, bag_item_count, push_player_state, remove_bag_item, send_to_player,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::RwLock;

const REQUEST_TTL_MS: i64 = 120_000;
const ACTION_RATE_MS: i64 = 800;
const MAX_ROOM_FORMATIONS: usize = 8;
const DURABLE_REQUESTS: &str = "formation_requests";
const DURABLE_FORMATION: &str = "active_formation";

fn catalog(state: &AppState) -> Option<&Value> {
    state.game_data.get("Formations")
}

pub fn protocol(state: &AppState) -> Option<u64> {
    let forms = catalog(state)?;
    let version = forms.get("PROTOCOL")?.as_u64()?;
    let defs = forms.get("DEFS")?.as_object()?;
    (!defs.is_empty() && forms.get("UPKEEP_MS")?.as_u64().unwrap_or(0) > 0).then_some(version)
}

fn def<'a>(state: &'a AppState, id: &str) -> Option<&'a Value> {
    catalog(state)?.get("DEFS")?.get(id)
}

fn int(def: &Value, key: &str) -> Option<i64> {
    def.get(key).and_then(Value::as_i64)
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b':' | b'_' | b'-'))
}

fn denial_packet(state: &AppState, p: &OnlinePlayer, request_id: Option<&str>, why: &str) -> Value {
    let mut packet = json!({
        "op": "formation",
        "act": "deny",
        "protocol": protocol(state).unwrap_or(1),
        "ep": p.map_epoch,
        "why": why,
    });
    if let Some(request_id) = request_id {
        packet["requestId"] = json!(request_id);
    }
    packet
}

fn send_deny(state: &AppState, p: &OnlinePlayer, request_id: Option<&str>, why: &str) {
    send_to_player(p, &denial_packet(state, p, request_id, why));
}

fn cooldown_key(def_id: &str) -> String {
    format!("_formation_{def_id}")
}

fn cooldowns_for(state: &AppState, p: &OnlinePlayer, now_ms: i64) -> Vec<Value> {
    let Some(defs) = catalog(state)
        .and_then(|f| f.get("DEFS"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    defs.iter()
        .filter_map(|(id, _)| {
            let remaining = p
                .skill_ready_at
                .get(&cooldown_key(id))
                .copied()
                .unwrap_or(0)
                - now_ms;
            (remaining > 0).then(|| json!({"defId":id,"remainingMs":remaining}))
        })
        .collect()
}

fn public_formation(value: &Value, now_ms: i64) -> Value {
    let remaining = value
        .get("expiresAt")
        .and_then(Value::as_i64)
        .unwrap_or(now_ms)
        .saturating_sub(now_ms)
        .max(0);
    json!({
        "formationId": value["formationId"],
        "ownerId": value["ownerId"],
        "ownerName": value["ownerName"],
        "defId": value["defId"],
        "x": value["x"],
        "y": value["y"],
        "hp": value["hp"],
        "hpMax": value["hpMax"],
        "revision": value["revision"],
        "durationMs": value["durationMs"],
        "remainingMs": remaining,
        "budgetSpent": value["budgetSpent"],
        "eyes": value["eyes"],
    })
}

pub fn state_packet(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now_ms: i64) -> Value {
    let formations: Vec<_> = room
        .formations
        .values()
        .filter(|f| !persistence_pending(f))
        .map(|v| public_formation(v, now_ms))
        .collect();
    json!({
        "op": "formation",
        "act": "state",
        "protocol": protocol(state).unwrap_or(1),
        "ep": p.map_epoch,
        "revision": room.formation_rev,
        "formations": formations,
        "cooldowns": cooldowns_for(state, p, now_ms),
    })
}

fn broadcast_epoch_packets(room: &MapRoom, packet: &Value) {
    for p in room.players.values() {
        let mut per_player = packet.clone();
        per_player["ep"] = json!(p.map_epoch);
        send_to_player(p, &per_player);
    }
}

fn persistence_pending(formation: &Value) -> bool {
    formation["persistencePending"].as_bool().unwrap_or(false)
        || formation["recoveredDormant"].as_bool().unwrap_or(false)
}

fn send_pending(state: &AppState, p: &mut OnlinePlayer, request_id: Option<&str>, applied: bool) {
    if applied {
        push_player_state(p, "formation.persistencePending", None);
        send_to_player(
            p,
            &json!({"op":"you","hp":p.hp.round(),"mp":p.mp.round(),"sp":p.sp.round(),"bp":p.bp.round()}),
        );
    }
    let mut packet = denial_packet(state, p, request_id, "persistence_pending");
    packet["applied"] = json!(applied);
    packet["pending"] = json!(true);
    packet["retryable"] = json!(true);
    send_to_player(p, &packet);
}

fn broadcast_state(state: &AppState, room: &MapRoom, now: i64) {
    for p in room.players.values() {
        send_to_player(p, &state_packet(state, room, p, now));
    }
}

fn durable_receipt<'a>(p: &'a OnlinePlayer, request_id: &str) -> Option<&'a Value> {
    p.save.get("flags")?.get(DURABLE_REQUESTS)?.get(request_id)
}

fn remember_begin(
    player: &mut OnlinePlayer,
    request_id: &str,
    request: &Value,
    formation_id: &str,
) {
    if !player.save["flags"].is_object() {
        player.save["flags"] = json!({});
    }
    if !player.save["flags"][DURABLE_REQUESTS].is_object() {
        player.save["flags"][DURABLE_REQUESTS] = json!({});
    }
    // Request IDs are opaque, not ordered. Keep spent IDs: TTL eviction would
    // let a delayed/reconnected client pay twice for one original request.
    player.save["flags"][DURABLE_REQUESTS][request_id] = json!({
        "request":request,"formationId":formation_id,"mapId":player.map_id,
        "khu":player.khu,"ep":player.map_epoch,
    });
}

fn store_active_formation(
    player: &mut OnlinePlayer,
    map_id: &str,
    khu: u32,
    room_revision: u64,
    formation: &Value,
) {
    if !player.save["flags"].is_object() {
        player.save["flags"] = json!({});
    }
    let mut formation = formation.clone();
    if let Some(object) = formation.as_object_mut() {
        object.remove("persistencePending");
        object.remove("pendingAct");
        object.remove("pendingDebitApplied");
        object.remove("pendingEndWhy");
        object.remove("recoveredDormant");
    }
    player.save["flags"][DURABLE_FORMATION] = json!({
        "version": 1,
        "mapId": map_id,
        "khu": khu,
        "roomRevision": room_revision,
        "formation": formation,
    });
}

fn clear_active_formation(player: &mut OnlinePlayer, formation_id: &str) {
    let saved_id = player.save["flags"][DURABLE_FORMATION]["formation"]["formationId"].as_str();
    if saved_id == Some(formation_id) {
        player.save["flags"]
            .as_object_mut()
            .unwrap()
            .remove(DURABLE_FORMATION);
    }
    if let Some(upkeep) = player.save["flags"]["formation_upkeep"].as_object_mut() {
        upkeep.remove(formation_id);
    }
}

/// Roll back a command-staged save after a failed travel without undoing a
/// formation transaction that may already have been published.
pub(crate) fn restore_save_after_failed_transfer(player: &mut OnlinePlayer, mut save: Value) {
    let current_flags = player.save.get("flags").and_then(Value::as_object);
    let active_formation = current_flags
        .and_then(|flags| flags.get(DURABLE_FORMATION))
        .cloned();
    let upkeep = current_flags
        .and_then(|flags| flags.get("formation_upkeep"))
        .cloned();
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    let flags = save["flags"].as_object_mut().unwrap();
    match active_formation {
        Some(value) => {
            flags.insert(DURABLE_FORMATION.to_owned(), value);
        }
        None => {
            flags.remove(DURABLE_FORMATION);
        }
    }
    match upkeep {
        Some(value) => {
            flags.insert("formation_upkeep".into(), value);
        }
        None => {
            flags.remove("formation_upkeep");
        }
    }
    player.save = save;
}

fn persist_formation_snapshot(
    state: &AppState,
    room: &mut MapRoom,
    formation_id: &str,
    room_revision: u64,
) -> Result<(), (bool, String)> {
    let Some(mut formation) = room.formations.get(formation_id).cloned() else {
        return Ok(());
    };
    let owner_id = formation["ownerId"].as_str().unwrap_or("").to_owned();
    let map_id = room.map_id.clone();
    let khu = room.khu;
    let staged = room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED);
    formation["revision"] = json!(room_revision);
    let Some(owner) = room.players.get_mut(&owner_id) else {
        return Err((false, "Formation owner is not in the room".into()));
    };
    // Legacy or test-only room entities without an activation receipt have no
    // durable snapshot to advance; their room state remains authoritative.
    if owner.save["flags"][DURABLE_FORMATION]["formation"]["formationId"].as_str()
        != Some(formation_id)
    {
        return Ok(());
    }
    if staged {
        store_active_formation(owner, &map_id, khu, room_revision, &formation);
        return Ok(());
    }
    state
        .transact_player_state(owner, |owner| {
            store_active_formation(owner, &map_id, khu, room_revision, &formation);
            (json!({"ok":true}), true)
        })
        .map(|_| ())
        .map_err(|error| (error.published, error.to_string()))
}

fn recovered_formation(
    state: &AppState,
    owner_id: &str,
    save: &Value,
    map_id: &str,
    khu: u32,
    now_ms: i64,
) -> Option<(Value, u64)> {
    let saved = save.get("flags")?.get(DURABLE_FORMATION)?;
    if saved["version"].as_u64() != Some(1)
        || saved["mapId"].as_str() != Some(map_id)
        || saved["khu"].as_u64() != Some(u64::from(khu))
    {
        return None;
    }
    let mut formation = saved.get("formation")?.clone();
    let id = formation.get("formationId")?.as_str()?;
    let def_id = formation.get("defId")?.as_str()?;
    let request_id = formation.pointer("/request/requestId")?.as_str()?;
    let receipt = save.get("flags")?.get(DURABLE_REQUESTS)?.get(request_id)?;
    let x = formation.get("x")?.as_f64()?;
    let y = formation.get("y")?.as_f64()?;
    let radius = formation.get("radius")?.as_f64()?;
    let hp = formation.get("hp")?.as_f64()?;
    let hp_max = formation.get("hpMax")?.as_f64()?;
    let power = formation.get("power")?.as_f64()?;
    let budget = formation.get("upkeepBudget")?.as_i64()?;
    let spent = formation.get("budgetSpent")?.as_i64()?;
    let expires = formation.get("expiresAt")?.as_i64()?;
    let room_revision = saved.get("roomRevision")?.as_u64()?;
    if !valid_id(id)
        || formation.get("ownerId")?.as_str()? != owner_id
        || def(state, def_id).is_none()
        || ![x, y, radius, hp, hp_max, power]
            .iter()
            .all(|value| value.is_finite())
        || radius <= 0.0
        || hp <= 0.0
        || hp > hp_max
        || budget < spent
        || spent < 0
        || expires <= now_ms
        || receipt.get("formationId")?.as_str()? != id
        || receipt.get("request")? != formation.get("request")?
        || receipt.get("mapId")?.as_str()? != map_id
        || receipt.get("khu")?.as_u64()? != u64::from(khu)
    {
        return None;
    }
    formation["recoveredDormant"] = json!(true);
    Some((formation, room_revision))
}

pub(crate) fn restore_room(state: &AppState, room: &mut MapRoom, now_ms: i64) {
    let owners: Vec<_> = state
        .accounts
        .iter()
        .filter_map(|account| {
            let account = account.value();
            (account.map_id == room.map_id && account.khu == room.khu)
                .then(|| {
                    recovered_formation(
                        state,
                        &account.user_id,
                        &account.save,
                        &room.map_id,
                        room.khu,
                        now_ms,
                    )
                })
                .flatten()
        })
        .collect();
    for (formation, revision) in owners {
        if room.formations.len() >= MAX_ROOM_FORMATIONS
            || room
                .formations
                .contains_key(formation["formationId"].as_str().unwrap_or_default())
            || room
                .formations
                .values()
                .any(|existing| existing["ownerId"] == formation["ownerId"])
        {
            continue;
        }
        room.formation_rev = room.formation_rev.max(revision);
        room.formations.insert(
            formation["formationId"].as_str().unwrap().to_owned(),
            formation,
        );
    }
}

pub fn restore_owner(state: &AppState, room: &mut MapRoom, owner_id: &str, now_ms: i64) {
    let ids: Vec<_> = room
        .formations
        .iter()
        .filter(|(_, formation)| {
            formation["ownerId"].as_str() == Some(owner_id) && formation["recoveredDormant"] == true
        })
        .map(|(id, _)| id.clone())
        .collect();
    for id in ids {
        let Some((owner_downed, owner_epoch)) = room
            .players
            .get(owner_id)
            .map(|owner| (owner.downed, owner.map_epoch))
        else {
            continue;
        };
        if let Some(why) = room.formations[&id]
            .get("pendingEndWhy")
            .and_then(Value::as_str)
            .map(str::to_owned)
        {
            end_formation(state, room, &id, &why, now_ms);
            continue;
        }
        let expired = room.formations[&id]["expiresAt"]
            .as_i64()
            .is_none_or(|expires| expires <= now_ms);
        if expired || owner_downed {
            end_formation(
                state,
                room,
                &id,
                if expired { "expired" } else { "downed" },
                now_ms,
            );
            continue;
        }
        let Some(formation) = room.formations.get_mut(&id) else {
            continue;
        };
        formation
            .as_object_mut()
            .unwrap()
            .remove("recoveredDormant");
        formation["ownerEpoch"] = json!(owner_epoch);
        let formation = formation.clone();
        let packet = active_packet(state, room, &formation, now_ms);
        broadcast_epoch_packets(room, &packet);
    }
}

fn map_blocked(state: &AppState, map_id: &str, x: f64, y: f64) -> Option<bool> {
    if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 {
        return None;
    }
    let map = state.find_map_def(map_id)?;
    let tile = state
        .game_data
        .pointer("/CONFIG/TILE")
        .and_then(Value::as_f64)
        .filter(|v| *v > 0.0)
        .unwrap_or(32.0);
    let width = map.get("width")?.as_u64()? as f64;
    let height = map.get("height")?.as_u64()? as f64;
    if x >= width * tile || y >= height * tile {
        return None;
    }
    let tx = (x / tile).floor() as usize;
    let ty = (y / tile).floor() as usize;
    let row = map.get("ground")?.as_array()?.get(ty)?.as_str()?;
    let cell = row.chars().nth(tx)?;
    let blocked = map
        .get("legend")
        .and_then(|v| v.get(cell.to_string()))
        .and_then(|v| v.get("block"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Some(blocked)
}

fn portal_at(state: &AppState, map_id: &str, x: f64, y: f64) -> bool {
    let tile = state
        .game_data
        .pointer("/CONFIG/TILE")
        .and_then(Value::as_f64)
        .filter(|v| *v > 0.0)
        .unwrap_or(32.0);
    state
        .find_map_def(map_id)
        .and_then(|m| m.get("portals").cloned())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .any(|p| {
            let px = (p.get("tx").and_then(Value::as_f64).unwrap_or(-1.0) + 0.5) * tile;
            let py = (p.get("ty").and_then(Value::as_f64).unwrap_or(-1.0) + 0.5) * tile;
            (px - x).hypot(py - y) <= 20.0
        })
}

fn placement_error(
    state: &AppState,
    p: &OnlinePlayer,
    formation_def: &Value,
    aim_x: f64,
    aim_y: f64,
) -> Option<&'static str> {
    if matches!(
        p.map_id.as_str(),
        "hu_thien_1" | "hu_thien_2" | "hu_thien_3" | "hu_thien_4"
    ) || (p.save["svActivity"]["kind"] == "tmc"
        && p.save["svActivity"]["guildTeams"] == true
        && p.save["svActivity"]["active"] == true)
    {
        return Some("cam_tran");
    }
    let map = state.find_map_def(&p.map_id)?;
    if map.get("camTran").and_then(Value::as_bool).unwrap_or(false) {
        return Some("cam_tran");
    }
    let range = formation_def
        .get("range")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let distance = (aim_x - p.x).hypot(aim_y - p.y);
    if !distance.is_finite() || distance > range + 0.5 {
        return Some("out_of_range");
    }
    let tile = state
        .game_data
        .pointer("/CONFIG/TILE")
        .and_then(Value::as_f64)
        .filter(|v| *v > 0.0)
        .unwrap_or(32.0);
    let map_width = map.get("width")?.as_f64()? * tile;
    let map_height = map.get("height")?.as_f64()? * tile;
    if aim_x < 4.0 || aim_y < 4.0 || aim_x >= map_width - 4.0 || aim_y >= map_height - 4.0 {
        return Some("invalid_center");
    }
    for (dx, dy) in [
        (-4.0, -4.0),
        (0.0, -4.0),
        (4.0, -4.0),
        (-4.0, 0.0),
        (0.0, 0.0),
        (4.0, 0.0),
        (-4.0, 4.0),
        (0.0, 4.0),
        (4.0, 4.0),
    ] {
        if map_blocked(state, &p.map_id, aim_x + dx, aim_y + dy) != Some(false) {
            return Some("blocked");
        }
    }
    if portal_at(state, &p.map_id, aim_x, aim_y) {
        return Some("blocked");
    }
    let steps = (distance / 2.0).ceil().max(1.0) as usize;
    for step in 0..=steps {
        let t = step as f64 / steps as f64;
        let x = p.x + (aim_x - p.x) * t;
        let y = p.y + (aim_y - p.y) * t;
        if map_blocked(state, &p.map_id, x, y) != Some(false) {
            return Some("no_line");
        }
    }
    None
}

fn realm_and_faction_error(state: &AppState, p: &OnlinePlayer, d: &Value) -> Option<&'static str> {
    let realm = p
        .save
        .get("realm")
        .and_then(Value::as_str)
        .unwrap_or("pham_nhan");
    let required = d
        .get("minRealm")
        .and_then(Value::as_str)
        .or_else(|| catalog(state)?.get("MIN_REALM")?.as_str())?;
    if !crate::systems::inventory::realm_at_least(realm, required) {
        return Some("commit_failed");
    }
    let Some(dao) = d.get("dao").and_then(Value::as_str) else {
        return None;
    };
    let current_dao = p
        .save
        .get("flags")
        .and_then(|v| v.get("dao"))
        .and_then(Value::as_str);
    if current_dao != Some(dao) {
        return Some("commit_failed");
    }
    let token = state
        .world_data
        .get("ChinhDao")
        .and_then(|v| v.get("VAT"))
        .and_then(|v| v.get(dao))
        .and_then(Value::as_str)
        .unwrap_or("");
    (token.is_empty() || bag_item_count(&p.save, token) == 0).then_some("commit_failed")
}

fn strict_fields(msg: &Value, allowed: &[&str]) -> bool {
    msg.as_object()
        .map(|o| o.keys().all(|key| allowed.contains(&key.as_str())))
        .unwrap_or(false)
}

fn next_revision(room: &mut MapRoom) -> u64 {
    room.formation_rev = room.formation_rev.saturating_add(1);
    room.formation_rev
}

fn end_formation(state: &AppState, room: &mut MapRoom, id: &str, why: &str, now_ms: i64) {
    let Some(formation) = room.formations.get(id).cloned() else {
        return;
    };
    let owner_id = formation["ownerId"].as_str().unwrap_or("").to_string();
    let def_id = formation["defId"].as_str().unwrap_or("").to_string();
    let cooldown = def(state, &def_id)
        .and_then(|d| d.get("cooldownMs"))
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0);
    let staged = room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED);
    let mut offline_save = None;
    let commit = if let Some(owner) = room.players.get_mut(&owner_id) {
        let until = now_ms.saturating_add(cooldown);
        let mutate = |owner: &mut OnlinePlayer| {
            owner.skill_ready_at.insert(cooldown_key(&def_id), until);
            clear_active_formation(owner, id);
            (json!({"ok":true}), true)
        };
        if staged {
            Some(Ok(mutate(owner).0))
        } else {
            Some(state.transact_player_state(owner, mutate))
        }
    } else if let Some(owner) = room.formation_disconnects.get_mut(&owner_id) {
        let until = now_ms.saturating_add(cooldown);
        let mutate = |owner: &mut OnlinePlayer| {
            owner.skill_ready_at.insert(cooldown_key(&def_id), until);
            clear_active_formation(owner, id);
            (json!({"ok":true}), true)
        };
        if staged {
            let result = mutate(owner).0;
            offline_save = Some((
                owner.user_id.clone(),
                json!({
                    "formationExpectedId":id,"formationCooldownKey":cooldown_key(&def_id),
                    "formationCooldownUntil":until,
                }),
            ));
            Some(Ok(result))
        } else {
            Some(state.transact_player_state(owner, mutate))
        }
    } else {
        None
    };
    if let Some((id, save)) = offline_save {
        let saves = room
            .social_runtime
            .entry("__combat_offline_saves".into())
            .or_insert_with(|| json!({}));
        if !saves[&id].is_object() {
            saves[&id] = json!({});
        }
        saves[&id]
            .as_object_mut()
            .unwrap()
            .extend(save.as_object().unwrap().clone());
    }
    if commit.is_none() {
        if let Some(active) = room.formations.get_mut(id) {
            active["recoveredDormant"] = json!(true);
            active["pendingEndWhy"] = json!(why);
        }
        return;
    }
    if let Some(Err(error)) = commit {
        tracing::error!(%error, "Formation end persistence pending");
        if let Some(active) = room.formations.get_mut(id) {
            active["persistencePending"] = json!(true);
            active["pendingEndWhy"] = json!(why);
        }
        if let Some(owner) = room.players.get_mut(&owner_id) {
            send_pending(state, owner, None, error.published);
        }
        broadcast_state(state, room, now_ms);
        return;
    }
    if room.formations.remove(id).is_none() {
        return;
    }
    if !room
        .formations
        .values()
        .any(|active| active["ownerId"].as_str() == Some(owner_id.as_str()))
    {
        room.formation_disconnects.remove(&owner_id);
    }
    let revision = next_revision(room);
    let owner_epoch = room
        .players
        .get(&owner_id)
        .map(|p| p.map_epoch)
        .unwrap_or(0);
    let packet = json!({
        "op": "formation", "act": "end", "protocol": protocol(state).unwrap_or(1),
        "ep": owner_epoch, "roomRevision": revision, "revision": revision,
        "formationId": id, "ownerId": owner_id, "why": why
    });
    broadcast_epoch_packets(room, &packet);
    if let Some(owner) = room.players.get_mut(&owner_id) {
        push_player_state(owner, "formation", None);
        send_to_player(
            owner,
            &json!({"op":"formation","act":"balance","protocol":protocol(state).unwrap_or(1),"ep":owner.map_epoch,"defId":def_id,"cooldownMs":cooldown}),
        );
    }
}

/// End owned fields while the player is still present, so an early departure
/// starts its cooldown at the actual end rather than its original expiry.
pub fn remove_owner_formations(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    why: &str,
    now: i64,
) -> bool {
    let ids: Vec<String> = room
        .formations
        .iter()
        .filter(|(_, f)| f["ownerId"].as_str() == Some(owner))
        .map(|(id, _)| id.clone())
        .collect();
    for id in ids {
        end_formation(state, room, &id, why, now);
    }
    room.combat_effects
        .retain(|_, fx| fx["ownerId"].as_str() != Some(owner));
    room.formations
        .values()
        .any(|formation| formation["ownerId"].as_str() == Some(owner))
}

/// Remove a disconnected player from simulation while retaining its transaction
/// context if a formation end still needs a durable retry.
pub fn detach_disconnected_owner(room: &mut MapRoom, owner: &str) -> Option<OnlinePlayer> {
    let player = room.players.remove(owner)?;
    room.formation_disconnects
        .insert(owner.to_owned(), player.clone());
    Some(player)
}

fn finish_deferred_disconnects(state: &AppState, room: &mut MapRoom) {
    let owners: Vec<_> = room.formation_disconnects.keys().cloned().collect();
    for owner_id in owners {
        if room
            .formations
            .values()
            .any(|formation| formation["ownerId"].as_str() == Some(owner_id.as_str()))
        {
            continue;
        }
        let Some(player) = room.formation_disconnects.get_mut(&owner_id) else {
            continue;
        };
        match state.transact_player_state(player, |_| (json!({"ok":true}), true)) {
            Ok(_) => {
                room.formation_disconnects.remove(&owner_id);
            }
            Err(error) => {
                tracing::warn!(%error, player=%owner_id,"Deferred disconnect save will retry");
            }
        }
    }
}

fn active_packet(state: &AppState, room: &MapRoom, formation: &Value, now_ms: i64) -> Value {
    let mut packet = public_formation(formation, now_ms);
    packet["op"] = json!("formation");
    packet["act"] = json!("active");
    packet["protocol"] = json!(protocol(state).unwrap_or(1));
    packet["ep"] = json!(0);
    packet["roomRevision"] = json!(room.formation_rev);
    if let Some(request_id) = formation
        .pointer("/request/requestId")
        .and_then(Value::as_str)
    {
        packet["requestId"] = json!(request_id);
    }
    packet
}

/// Sends the room's current authoritative formation snapshot to a joining player.
pub fn send_initial_state(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now_ms: i64) {
    send_to_player(p, &state_packet(state, room, p, now_ms));
}

/// Applies begin/dismiss requests. All resource checks and mutations happen under the room lock.
pub async fn handle(
    state: &Arc<AppState>,
    room_arc: &Arc<RwLock<MapRoom>>,
    player_id: &str,
    msg: &Value,
) {
    let now_ms = AppState::now_ms();
    let mut room = room_arc.write().await;
    let Some(p) = room.players.get(player_id).cloned() else {
        return;
    };
    let act = msg.get("act").and_then(Value::as_str).unwrap_or("");
    let request_id = msg.get("requestId").and_then(Value::as_str);
    let version = protocol(state);
    if version.is_none() {
        send_deny(state, &p, request_id, "commit_failed");
        return;
    }
    let version = version.unwrap();
    if msg.get("protocol").and_then(Value::as_u64) != Some(version) {
        send_deny(state, &p, request_id, "commit_failed");
        return;
    }
    if msg.get("ep").and_then(Value::as_u64) != Some(p.map_epoch as u64) {
        send_deny(state, &p, request_id, "commit_failed");
        return;
    }

    if act == "begin" {
        let allowed = [
            "op",
            "act",
            "protocol",
            "requestId",
            "defId",
            "ep",
            "upkeepBudget",
            "aimX",
            "aimY",
        ];
        if msg.get("op").and_then(Value::as_str) != Some("formation")
            || !strict_fields(msg, &allowed)
            || !request_id.map(valid_id).unwrap_or(false)
        {
            send_deny(state, &p, request_id, "commit_failed");
            return;
        }
        let request_id = request_id.unwrap();
        if durable_receipt(&p, request_id)
            .is_some_and(|receipt| receipt.get("request") != Some(msg))
        {
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        }
        // Resolve a previous journal before acknowledging any cached request.
        // Recovery can fail before this closure even when this request was
        // already published, so consult its authoritative receipt on error.
        let recovered = state.transact_player_state(
            room.players
                .get_mut(player_id)
                .expect("player checked above"),
            |_| (json!({"ok":true}), false),
        );
        if let Err(error) = recovered {
            let player = room.players.get_mut(player_id).unwrap();
            let applied = durable_receipt(player, request_id).is_some();
            tracing::error!(%error, applied, "Formation request persistence unavailable");
            send_pending(state, player, Some(request_id), applied);
            return;
        }
        if let Some(receipt) = durable_receipt(&p, request_id) {
            let formation_id = receipt["formationId"].as_str().unwrap_or("");
            let same_context = receipt["mapId"].as_str() == Some(p.map_id.as_str())
                && receipt["khu"].as_u64() == Some(u64::from(p.khu))
                && receipt["ep"].as_u64() == Some(u64::from(p.map_epoch));
            let current = room
                .formations
                .get(formation_id)
                .filter(|f| {
                    same_context && f["ownerId"] == player_id && f.get("request") == Some(msg)
                })
                .cloned();
            if let Some(active_snapshot) = current {
                let was_pending = persistence_pending(&active_snapshot);
                if was_pending
                    && active_snapshot["pendingAct"] == "update"
                    && active_snapshot["pendingDebitApplied"] != true
                {
                    // Recovering the journal is not payment of an upkeep
                    // debit that failed before publication. Only tick may
                    // retry that debit and resume this paused field.
                    send_pending(
                        state,
                        room.players.get_mut(player_id).unwrap(),
                        Some(request_id),
                        true,
                    );
                    return;
                }
                if was_pending {
                    let revision = active_snapshot["revision"]
                        .as_u64()
                        .unwrap_or(room.formation_rev);
                    if persist_formation_snapshot(state, &mut room, formation_id, revision).is_err()
                    {
                        send_pending(
                            state,
                            room.players.get_mut(player_id).unwrap(),
                            Some(request_id),
                            true,
                        );
                        return;
                    }
                }
                let Some(active) = room.formations.get_mut(formation_id) else {
                    send_deny(state, &p, Some(request_id), "commit_failed");
                    return;
                };
                active.as_object_mut().unwrap().remove("persistencePending");
                active.as_object_mut().unwrap().remove("pendingAct");
                let mut active = active.clone();
                if was_pending {
                    // A pending state snapshot may have made this revision a
                    // client tombstone. Advance room and entity together.
                    let revision = next_revision(&mut room);
                    active["revision"] = json!(revision);
                    room.formations.get_mut(formation_id).unwrap()["revision"] = json!(revision);
                }
                let mut packet = active_packet(state, &room, &active, now_ms);
                packet["ep"] = json!(p.map_epoch);
                if was_pending {
                    broadcast_epoch_packets(&room, &packet);
                } else {
                    send_to_player(&p, &packet);
                }
            } else {
                // An activation receipt survives a crash/map change, but a
                // room field does not. Never recreate it or charge again from
                // an old request in a new map/session.
                let mut packet = denial_packet(state, &p, Some(request_id), "already_applied");
                packet["applied"] = json!(true);
                packet["retryable"] = json!(false);
                send_to_player(&p, &packet);
            }
            return;
        }
        room.formation_requests
            .retain(|_, (_, expires)| *expires > now_ms);
        if let Some((formation_id, _)) = room
            .formation_requests
            .get(&(player_id.to_string(), request_id.to_string()))
        {
            if let Some(id) = formation_id {
                if let Some(active) = room.formations.get(id) {
                    if active.get("request") != Some(msg) {
                        send_deny(state, &p, Some(request_id), "commit_failed");
                        return;
                    }
                    let active = active.clone();
                    let packet = active_packet(state, &room, &active, now_ms);
                    if let Some(p) = room.players.get(player_id) {
                        let mut per_player = packet;
                        per_player["ep"] = json!(p.map_epoch);
                        send_to_player(p, &per_player);
                    }
                    return;
                }
            }
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        }
        if now_ms
            - room
                .formation_action_at
                .get(player_id)
                .copied()
                .unwrap_or(0)
            < ACTION_RATE_MS
        {
            send_deny(state, &p, Some(request_id), "rate_limit");
            return;
        }
        room.formation_action_at
            .insert(player_id.to_string(), now_ms);
        if room.formations.len() >= MAX_ROOM_FORMATIONS {
            send_deny(state, &p, Some(request_id), "room_full");
            return;
        }
        if crate::systems::tournament::is_spectator(&p)
            || crate::systems::social_competitions::ladder_active(&p)
            || crate::systems::combat::actions_blocked(&p, now_ms)
        {
            send_deny(state, &p, Some(request_id), "downed");
            return;
        }
        if room
            .formations
            .values()
            .any(|f| f["ownerId"].as_str() == Some(player_id))
        {
            send_deny(state, &p, Some(request_id), "owner_busy");
            return;
        }
        let Some(def_id) = msg.get("defId").and_then(Value::as_str) else {
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        };
        let Some(d) = def(state, def_id).cloned() else {
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        };
        if let Some(why) = realm_and_faction_error(state, &p, &d) {
            send_deny(state, &p, Some(request_id), why);
            return;
        }
        let min_budget = int(&d, "upkeepStones").unwrap_or(i64::MAX);
        let max_budget = catalog(state)
            .and_then(|f| f.get("MAX_UPKEEP_BUDGET"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let budget = msg
            .get("upkeepBudget")
            .and_then(Value::as_i64)
            .unwrap_or(-1);
        if budget < min_budget || budget > max_budget {
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        }
        let aim = d.get("aim").and_then(Value::as_str).unwrap_or("");
        let (x, y) = if aim == "self" {
            if msg.get("aimX").is_some() || msg.get("aimY").is_some() {
                send_deny(state, &p, Some(request_id), "invalid_center");
                return;
            }
            (p.x, p.y)
        } else if aim == "point" {
            let (Some(x), Some(y)) = (
                msg.get("aimX").and_then(Value::as_f64),
                msg.get("aimY").and_then(Value::as_f64),
            ) else {
                send_deny(state, &p, Some(request_id), "invalid_center");
                return;
            };
            if !x.is_finite() || !y.is_finite() || x.abs() > 100_000.0 || y.abs() > 100_000.0 {
                send_deny(state, &p, Some(request_id), "invalid_center");
                return;
            }
            (x, y)
        } else {
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        };
        if let Some(why) = placement_error(state, &p, &d, x, y) {
            send_deny(state, &p, Some(request_id), why);
            return;
        }
        let item = d.get("item").and_then(Value::as_str).unwrap_or("");
        if item.is_empty() || bag_item_count(&p.save, item) == 0 {
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        }
        let def_cooldown_key = cooldown_key(def_id);
        if p.skill_ready_at
            .get(&def_cooldown_key)
            .is_some_and(|until| *until > now_ms)
        {
            send_deny(state, &p, Some(request_id), "cooldown");
            return;
        }
        let initial_stones = int(&d, "setupStones")
            .unwrap_or(i64::MAX)
            .saturating_add(min_budget);
        let mp_cost = int(&d, "activationMp").unwrap_or(i64::MAX) as f64;
        let stones = p.save.get("stones").and_then(Value::as_i64).unwrap_or(0);
        if stones < initial_stones || p.mp < mp_cost {
            send_deny(state, &p, Some(request_id), "commit_failed");
            return;
        }
        let cooldown = int(&d, "cooldownMs").unwrap_or(0).max(0);
        let duration = int(&d, "durationMs").unwrap_or(0).max(0);
        let hp = d
            .get("coreHp")
            .and_then(Value::as_f64)
            .unwrap_or(1.0)
            .max(1.0)
            * if def_id == "tu_tuong" { 4.0 } else { 1.0 };
        let formation_id = format!("frm_{}", uuid::Uuid::new_v4().simple());
        let revision = room.formation_rev.saturating_add(1);
        let mut eyes = Value::Null;
        if d.get("effect").and_then(Value::as_str) == Some("tu_tuong") {
            let eye_hp = d.get("coreHp").and_then(Value::as_f64).unwrap_or(150.0);
            eyes = json!([eye_hp, eye_hp, eye_hp, eye_hp]);
        }
        let expiry = now_ms.saturating_add(duration);
        let cooldown_until = expiry.saturating_add(cooldown);
        let reusable = d.get("reusable").and_then(Value::as_bool).unwrap_or(false);
        let mut formation = json!({
            "formationId":formation_id,
            "ownerId":p.id,
            "ownerName":p.name,
            "defId":def_id,
            "x":x,
            "y":y,
            "radius":d["radius"],
            "hp":hp,
            "hpMax":hp,
            "revision":revision,
            "durationMs":duration,
            "remainingMs":duration,
            "budgetSpent":min_budget,
            "eyes":eyes,
            "expiresAt":expiry,
            "nextUpkeepAt":now_ms.saturating_add(catalog(state).and_then(|f| f.get("UPKEEP_MS")).and_then(Value::as_i64).unwrap_or(1000)),
            "upkeepBudget":budget,
            "upkeepStones":min_budget,
            "createdAt":now_ms,
            "ownerEpoch":p.map_epoch,
            "power":p.skill_power,
            "nextEffectAt":now_ms.saturating_add(int(&d,"windupMs").unwrap_or_else(||int(&d,"effectIntervalMs").unwrap_or(1000))),
            "effectIndex":0,"stacks":0,"request":msg
        });
        let room_map_id = room.map_id.clone();
        let room_khu = room.khu;
        let player = room
            .players
            .get_mut(player_id)
            .expect("player checked above");
        let committed = state.transact_player_state(player, |player| {
            if !reusable && !remove_bag_item(&mut player.save, item, 1) {
                return (json!({"ok":false}), false);
            }
            add_stones(&mut player.save, -initial_stones);
            player.mp = (player.mp - mp_cost).max(0.0);
            player.last_combat_ms = now_ms;
            player
                .skill_ready_at
                .insert(def_cooldown_key, cooldown_until);
            remember_begin(player, request_id, msg, &formation_id);
            store_active_formation(player, &room_map_id, room_khu, revision, &formation);
            (json!({"ok":true}), true)
        });
        let pending = match committed {
            Ok(result) if result["ok"] == true => false,
            Ok(_) => {
                send_deny(state, player, Some(request_id), "commit_failed");
                return;
            }
            Err(error) => {
                tracing::error!(%error, "Formation activation persistence pending");
                send_pending(state, player, Some(request_id), error.published);
                if !error.published {
                    room.formation_action_at.remove(player_id);
                    return;
                }
                true
            }
        };
        if pending {
            formation["persistencePending"] = json!(true);
            formation["pendingAct"] = json!("begin");
        }
        if !pending {
            push_player_state(player, "formation", None);
            send_to_player(
                player,
                &json!({"op":"you","hp":player.hp.round() as i32,"mp":player.mp.round() as i32,"sp":player.sp.round() as i32,"bp":player.bp.round() as i32}),
            );
        }
        room.formation_rev = revision;
        room.formations
            .insert(formation_id.clone(), formation.clone());
        room.formation_requests.insert(
            (player_id.to_string(), request_id.to_string()),
            (Some(formation_id.clone()), now_ms + REQUEST_TTL_MS),
        );
        if !pending {
            let packet = active_packet(state, &room, &formation, now_ms);
            broadcast_epoch_packets(&room, &packet);
        }
        return;
    }

    if act == "dismiss" {
        let allowed = ["op", "act", "protocol", "ep", "formationId"];
        let formation_id = msg.get("formationId").and_then(Value::as_str).unwrap_or("");
        if msg.get("op").and_then(Value::as_str) != Some("formation")
            || !strict_fields(msg, &allowed)
            || !valid_id(formation_id)
        {
            send_deny(state, &p, None, "commit_failed");
            return;
        }
        if now_ms
            - room
                .formation_action_at
                .get(player_id)
                .copied()
                .unwrap_or(0)
            < ACTION_RATE_MS
        {
            send_deny(state, &p, None, "rate_limit");
            return;
        }
        room.formation_action_at
            .insert(player_id.to_string(), now_ms);
        let owned = room
            .formations
            .get(formation_id)
            .and_then(|v| v.get("ownerId"))
            .and_then(Value::as_str)
            == Some(player_id);
        if !owned {
            send_deny(state, &p, None, "commit_failed");
            return;
        }
        end_formation(state, &mut room, formation_id, "dismissed", now_ms);
        return;
    }

    send_deny(state, &p, request_id, "commit_failed");
}

/// Advances upkeep/expiry and removes formations whose owners left the room or were downed.
pub fn tick(state: &Arc<AppState>, room: &mut MapRoom, now_ms: i64) {
    room.formation_requests
        .retain(|_, (_, expires)| *expires > now_ms);
    let ids: Vec<_> = room.formations.keys().cloned().collect();
    for id in ids {
        let Some(snapshot) = room.formations.get(&id).cloned() else {
            continue;
        };
        if let Some(why) = snapshot.get("pendingEndWhy").and_then(Value::as_str) {
            end_formation(state, room, &id, why, now_ms);
            continue;
        }
        if snapshot["recoveredDormant"] == true {
            continue;
        }
        let owner_id = snapshot["ownerId"].as_str().unwrap_or("").to_string();
        let def_id = snapshot["defId"].as_str().unwrap_or("").to_string();
        let Some(owner) = room.players.get(&owner_id) else {
            end_formation(state, room, &id, "dismissed", now_ms);
            continue;
        };
        if owner.downed
            || snapshot["ownerEpoch"]
                .as_u64()
                .is_some_and(|ep| ep != owner.map_epoch as u64)
        {
            end_formation(state, room, &id, "downed", now_ms);
            continue;
        }
        if now_ms >= snapshot["expiresAt"].as_i64().unwrap_or(now_ms) {
            end_formation(state, room, &id, "expired", now_ms);
            continue;
        }
        let resumed = persistence_pending(&snapshot);
        if resumed {
            let pending_act = snapshot["pendingAct"].as_str().unwrap_or("");
            if pending_act != "update" || snapshot["pendingDebitApplied"] == true {
                let revision = snapshot["revision"].as_u64().unwrap_or(room.formation_rev);
                if persist_formation_snapshot(state, room, &id, revision).is_err() {
                    continue;
                }
                if let Some(formation) = room.formations.get_mut(&id) {
                    formation.as_object_mut().unwrap().remove("pendingAct");
                    formation
                        .as_object_mut()
                        .unwrap()
                        .remove("persistencePending");
                    formation
                        .as_object_mut()
                        .unwrap()
                        .remove("pendingDebitApplied");
                }
            }
        }
        let interval = catalog(state)
            .and_then(|f| f.get("UPKEEP_MS"))
            .and_then(Value::as_i64)
            .unwrap_or(1000)
            .max(1);
        let cost = snapshot["upkeepStones"].as_i64().unwrap_or(1).max(1);
        let budget = snapshot["upkeepBudget"].as_i64().unwrap_or(0).max(0);
        let spent = snapshot["budgetSpent"].as_i64().unwrap_or(0).max(0);
        let mut next = snapshot["nextUpkeepAt"]
            .as_i64()
            .unwrap_or(now_ms + interval);
        let mut total_spent = spent;
        let mut ended = None;
        let mut available = room.players[&owner_id].save["stones"].as_i64().unwrap_or(0);
        while now_ms >= next {
            if total_spent.saturating_add(cost) > budget {
                ended = Some("budget");
                break;
            }
            if available < cost {
                ended = Some("insufficient_stones");
                break;
            }
            available -= cost;
            total_spent = total_spent.saturating_add(cost);
            next = next.saturating_add(interval);
        }
        let charged = total_spent > spent;
        if charged {
            let revision = room.formation_rev.saturating_add(1);
            let mut durable_formation = snapshot.clone();
            durable_formation["budgetSpent"] = json!(total_spent);
            durable_formation["nextUpkeepAt"] = json!(next);
            durable_formation["revision"] = json!(revision);
            let map_id = room.map_id.clone();
            let khu = room.khu;
            let owner = room.players.get_mut(&owner_id).unwrap();
            let result = state.transact_player_state(owner, |owner| {
                add_stones(&mut owner.save, -(total_spent - spent));
                if !owner.save["flags"].is_object() {
                    owner.save["flags"] = json!({});
                }
                if !owner.save["flags"]["formation_upkeep"].is_object() {
                    owner.save["flags"]["formation_upkeep"] = json!({});
                }
                owner.save["flags"]["formation_upkeep"][&id] =
                    json!({"budgetSpent":total_spent,"nextUpkeepAt":next});
                store_active_formation(owner, &map_id, khu, revision, &durable_formation);
                (json!({"ok":true}), true)
            });
            let pending = match result {
                Ok(_) => false,
                Err(error) => {
                    tracing::error!(%error, "Formation upkeep persistence pending");
                    send_pending(state, owner, None, error.published);
                    if let Some(formation) = room.formations.get_mut(&id) {
                        formation["persistencePending"] = json!(true);
                        formation["pendingAct"] = json!("update");
                        formation["pendingDebitApplied"] = json!(error.published);
                        if error.published {
                            formation["budgetSpent"] = json!(total_spent);
                            formation["nextUpkeepAt"] = json!(next);
                            formation["revision"] = json!(revision);
                            room.formation_rev = revision;
                        }
                    }
                    true
                }
            };
            if pending {
                room.combat_effects
                    .retain(|_, fx| fx["formationId"].as_str() != Some(id.as_str()));
                broadcast_state(state, room, now_ms);
                continue;
            }
            room.formation_rev = revision;
            if let Some(formation) = room.formations.get_mut(&id) {
                formation["budgetSpent"] = json!(total_spent);
                formation["nextUpkeepAt"] = json!(next);
                formation["revision"] = json!(revision);
                formation.as_object_mut().unwrap().remove("pendingAct");
                formation
                    .as_object_mut()
                    .unwrap()
                    .remove("persistencePending");
                formation
                    .as_object_mut()
                    .unwrap()
                    .remove("pendingDebitApplied");
            }
            if let Some(owner) = room.players.get_mut(&owner_id) {
                push_player_state(owner, "formation", None);
            }
            let packet = json!({
                "op":"formation", "act":"update", "protocol":protocol(state).unwrap_or(1),
                "ep":0, "roomRevision":revision, "revision":revision, "formationId":id,
                "budgetSpent":total_spent,"hp":snapshot["hp"],"hpMax":snapshot["hpMax"],"eyes":snapshot["eyes"]
            });
            broadcast_epoch_packets(room, &packet);
        }
        if let Some(why) = ended {
            end_formation(state, room, &id, why, now_ms);
            continue;
        }
        if resumed {
            let revision = next_revision(room);
            let formation = room.formations.get_mut(&id).unwrap();
            formation["revision"] = json!(revision);
            let formation = formation.clone();
            broadcast_epoch_packets(room, &active_packet(state, room, &formation, now_ms));
        }
        // Keep this mutable reference use explicit: ids/catalog can change only through
        // validated room mutations, never by the packet supplied by the client.
        let _ = def_id;
    }
    finish_deferred_disconnects(state, room);
}

/// Tứ Tượng stops attacks that cross its wall, including outside-to-outside
/// projectiles. Units already inside can still fight each other.
pub fn blocks_segment(room: &MapRoom, x: f64, y: f64, tx: f64, ty: f64) -> bool {
    blocks_walls(&wall_segments(room), x, y, tx, ty)
}

pub(crate) fn wall_segments(room: &MapRoom) -> Vec<(f64, f64, f64)> {
    room.formations
        .values()
        .filter(|f| {
            !persistence_pending(f)
                && f["defId"] == "tu_tuong"
                && f["hp"].as_f64().unwrap_or(0.0) > 0.0
        })
        .map(|f| {
            (
                f["x"].as_f64().unwrap_or(0.0),
                f["y"].as_f64().unwrap_or(0.0),
                f["radius"].as_f64().unwrap_or(176.0),
            )
        })
        .collect()
}

pub(crate) fn blocks_walls(walls: &[(f64, f64, f64)], x: f64, y: f64, tx: f64, ty: f64) -> bool {
    walls.iter().any(|&(cx, cy, radius)| {
        let a = (x - cx).hypot(y - cy);
        let b = (tx - cx).hypot(ty - cy);
        if a < radius - 0.5 && b < radius - 0.5 {
            return false;
        }
        crate::systems::combat::distance_to_segment(cx, cy, x, y, tx, ty) < radius - 0.5
    })
}

fn publish_core_at(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    eye: Option<usize>,
    revision: u64,
) {
    room.formation_rev = revision;
    let Some(f) = room.formations.get_mut(id) else {
        return;
    };
    f["revision"] = json!(revision);
    let mut packet = json!({"op":"formation","act":"core","protocol":protocol(state).unwrap_or(1),
        "ep":0,"formationId":id,"ownerId":f["ownerId"],"roomRevision":revision,"revision":revision,
        "hp":f["hp"],"hpMax":f["hpMax"],"eyes":f["eyes"],"budgetSpent":f["budgetSpent"]});
    if let Some(eye) = eye {
        packet["eye"] = json!(eye);
    }
    broadcast_epoch_packets(room, &packet);
}

/// Returns whether a valid hostile core was hit. Eye damage is split with its
/// opposite according to pairShare; destroyed eyes do not regenerate.
pub fn damage_core(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    id: &str,
    eye: Option<usize>,
    damage: f64,
    now: i64,
) -> bool {
    let Some(snapshot) = room.formations.get(id).cloned() else {
        return false;
    };
    if persistence_pending(&snapshot) {
        return false;
    }
    let owner = snapshot["ownerId"].as_str().unwrap_or("");
    if !damage.is_finite()
        || damage <= 0.0
        || !crate::systems::combat::can_pvp(state, room, attacker, owner, now)
    {
        return false;
    }
    let Some(d) = def(state, snapshot["defId"].as_str().unwrap_or("")) else {
        return false;
    };
    let f = room.formations.get_mut(id).unwrap();
    if d["effect"] == "tu_tuong" {
        let Some(eye) = eye.filter(|v| *v < 4) else {
            return false;
        };
        let Some(eyes) = f["eyes"].as_array_mut() else {
            return false;
        };
        if eyes[eye].as_f64().unwrap_or(0.0) <= 0.0 {
            return false;
        }
        let share = d["pairShare"].as_f64().unwrap_or(0.5).clamp(0.0, 1.0);
        let opposite = (eye + 2) % 4;
        eyes[eye] = json!((eyes[eye].as_f64().unwrap_or(0.0) - damage * (1.0 - share)).max(0.0));
        eyes[opposite] = json!((eyes[opposite].as_f64().unwrap_or(0.0) - damage * share).max(0.0));
        let total: f64 = eyes.iter().filter_map(Value::as_f64).sum();
        f["hp"] = json!(total);
    } else {
        f["hp"] = json!((f["hp"].as_f64().unwrap_or(0.0) - damage).max(0.0));
    }
    let destroyed = f["hp"].as_f64().unwrap_or(0.0) <= 0.0;
    let revision = room.formation_rev.saturating_add(1);
    f["revision"] = json!(revision);
    match persist_formation_snapshot(state, room, id, revision) {
        Ok(()) => publish_core_at(state, room, id, eye, revision),
        Err((published, error)) => {
            tracing::error!(%error, published, "Formation core persistence pending");
            if !published {
                room.formations.insert(id.to_owned(), snapshot);
                return false;
            }
            room.formation_rev = revision;
            if let Some(formation) = room.formations.get_mut(id) {
                formation["persistencePending"] = json!(true);
                formation["revision"] = json!(revision);
                if destroyed {
                    formation["pendingEndWhy"] = json!("destroyed");
                }
            }
            if let Some(owner) = room.players.get_mut(owner) {
                send_pending(state, owner, None, true);
            }
            return true;
        }
    }
    if destroyed {
        end_formation(state, room, id, "destroyed", now);
    }
    true
}

pub fn attack_nearest_core(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    x: f64,
    y: f64,
    reach: f64,
    damage: f64,
    now: i64,
) -> bool {
    let mut candidates = Vec::new();
    for (id, f) in &room.formations {
        if persistence_pending(f) {
            continue;
        }
        let owner = f["ownerId"].as_str().unwrap_or("");
        if !crate::systems::combat::can_pvp(state, room, attacker, owner, now) {
            continue;
        }
        let cx = f["x"].as_f64().unwrap_or(0.0);
        let cy = f["y"].as_f64().unwrap_or(0.0);
        if f["defId"] == "tu_tuong" {
            let r = f["radius"].as_f64().unwrap_or(176.0);
            for (eye, (dx, dy)) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)]
                .iter()
                .enumerate()
            {
                if f["eyes"][eye].as_f64().unwrap_or(0.0) > 0.0 {
                    candidates.push((
                        id.clone(),
                        Some(eye),
                        (cx + dx * r - x).hypot(cy + dy * r - y),
                    ));
                }
            }
        } else {
            candidates.push((id.clone(), None, (cx - x).hypot(cy - y)));
        }
    }
    candidates.retain(|v| v.2 <= reach);
    candidates.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
    candidates
        .first()
        .is_some_and(|(id, eye, _)| damage_core(state, room, attacker, id, *eye, damage, now))
}

/// Advance the six public formations. Delayed quẻ impacts use the room effect
/// queue, so moving away from the marked point can avoid the explosion.
pub async fn tick_effects(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        tick_effects_uncommitted(state, room, now).await;
        return;
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return;
    }
    // Skip cloning every player when there is no formation to advance, after
    // allowing a previously committed event to finish packet recovery.
    if room.formations.is_empty() {
        return;
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    tick_effects_uncommitted(state, &mut draft.room, now).await;
    draft.publish(state, room, "formation.effects");
}

async fn tick_effects_uncommitted(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    use crate::systems::combat::{
        allied_in_room, effect_fx, enqueue, hit_target, number, target_position, targets_in_radius,
    };
    let ids: Vec<_> = room.formations.keys().cloned().collect();
    for id in ids {
        let Some(snapshot) = room.formations.get(&id).cloned() else {
            continue;
        };
        if persistence_pending(&snapshot) {
            continue;
        }
        if snapshot["nextEffectAt"].as_i64().unwrap_or(i64::MAX) > now {
            continue;
        }
        let owner = snapshot["ownerId"].as_str().unwrap_or("").to_string();
        let def_id = snapshot["defId"].as_str().unwrap_or("");
        let Some(d) = def(state, def_id).cloned() else {
            continue;
        };
        let Some(caster) = room.players.get(&owner).cloned() else {
            continue;
        };
        if caster.downed {
            continue;
        }
        let x = number(&snapshot, "x");
        let y = number(&snapshot, "y");
        let r = number(&d, "radius");
        let power = number(&snapshot, "power");
        let index = snapshot["effectIndex"].as_u64().unwrap_or(0);
        let maximum = d["maxTargets"].as_u64().unwrap_or(u64::MAX) as usize;
        let interval = d["effectIntervalMs"].as_i64().unwrap_or(1000).max(1);
        let allies: std::collections::HashSet<_> = room
            .players
            .values()
            .filter(|p| allied_in_room(state, room, &caster, p, now))
            .map(|p| p.id.clone())
            .collect();
        let core_update = d["effect"] == "tu_tuong";
        let revision = if core_update {
            room.formation_rev.saturating_add(1)
        } else {
            snapshot["revision"].as_u64().unwrap_or(room.formation_rev)
        };
        let mut next_formation = snapshot.clone();
        next_formation["nextEffectAt"] = json!(now + interval);
        next_formation["effectIndex"] = json!(index + 1);
        if core_update {
            next_formation["revision"] = json!(revision);
            let eye = (index % 4) as usize;
            let max_stacks = d["maxStacks"].as_u64().unwrap_or(12);
            let stacks = snapshot["stacks"].as_u64().unwrap_or(0).min(max_stacks);
            if snapshot["eyes"][eye].as_f64().unwrap_or(0.0) > 0.0 {
                next_formation["stacks"] = json!((stacks + 1).min(max_stacks));
            }
            let seconds = interval as f64 / 1000.0;
            let regen = number(&d, "eyeRegen") * seconds;
            let mut total_hp = 0.0;
            if let Some(eyes) = next_formation["eyes"].as_array_mut() {
                for eye_hp in eyes {
                    let current = eye_hp.as_f64().unwrap_or(0.0);
                    let updated = if current > 0.0 {
                        (current + regen).min(number(&d, "coreHp"))
                    } else {
                        0.0
                    };
                    *eye_hp = json!(updated);
                    total_hp += updated;
                }
            }
            next_formation["hp"] = json!(total_hp);
        }
        room.formations.insert(id.clone(), next_formation);
        if let Err((published, error)) = persist_formation_snapshot(state, room, &id, revision) {
            tracing::error!(%error, published, "Formation effect checkpoint pending");
            if !published {
                room.formations.insert(id.clone(), snapshot);
                continue;
            }
            if core_update {
                room.formation_rev = revision;
            }
            if let Some(formation) = room.formations.get_mut(&id) {
                formation["persistencePending"] = json!(true);
            }
            if let Some(owner) = room.players.get_mut(&owner) {
                send_pending(state, owner, None, true);
            }
            continue;
        }
        if core_update {
            room.formation_rev = revision;
        }
        match d["effect"].as_str().unwrap_or("") {
            "restore_mp" => {
                let gain = number(&d, "restoreMp").max((power * number(&d, "mpCoef")).round());
                for p in room.players.values_mut() {
                    if !p.downed
                        && allies.contains(&p.id)
                        && (p.x - x).hypot(p.y - y) <= r
                        && p.mp < p.mp_max
                    {
                        p.mp = (p.mp + gain).min(p.mp_max);
                        send_to_player(p, &json!({"op":"you","mp":p.mp.round()}));
                    }
                }
            }
            "damage" | "stun_bolt" => {
                let bolt = d["effect"] == "stun_bolt";
                let cap = if bolt {
                    d["boltsPerTick"].as_u64().unwrap_or(1) as usize
                } else {
                    maximum
                };
                let eff = if bolt {
                    json!({"kind":"stun","time":number(&d,"boltStunMs")/1000.0})
                } else {
                    Value::Null
                };
                let targets = targets_in_radius(state, room, &owner, x, y, r, cap, now);
                let mut positions = Vec::new();
                for target in &targets {
                    if let Some((tx, ty)) = target_position(room, target) {
                        positions.push(json!([tx, ty]));
                    }
                    let (base, coef) = if room.players.contains_key(target) {
                        ("pvpDamage", "pvpCoef")
                    } else {
                        ("damage", "dmgCoef")
                    };
                    let damage = number(&d, base).max((power * number(&d, coef)).round());
                    hit_target(state, room, &owner, target, damage, &eff, power, now).await;
                }
                if !positions.is_empty() {
                    let target_ids: Vec<_> = targets.iter().map(String::as_str).collect();
                    effect_fx(
                        Some(state),
                        room,
                        &owner,
                        json!({"k":if bolt{"tran_loi_bao"}else{"tran_liet_hoa"},"x":x,"y":y,"t":positions}),
                        &target_ids,
                        now,
                    );
                }
            }
            "tu_tuong" => {
                let eye = (index % 4) as usize;
                let Some(eyes) = snapshot["eyes"].as_array() else {
                    continue;
                };
                let definitions = catalog(state)
                    .and_then(|v| v["TU_TUONG"].as_array())
                    .cloned()
                    .unwrap_or_default();
                let Some(eye_def) = definitions.get(eye) else {
                    continue;
                };
                let stacks = snapshot["stacks"].as_u64().unwrap_or(0);
                if eyes[eye].as_f64().unwrap_or(0.0) > 0.0 {
                    let damage = (power
                        * number(&d, "coef")
                        * number(eye_def, "coef")
                        * (1.0 + number(&d, "stackStep") * stacks as f64))
                        .round()
                        .max(1.0);
                    let targets = targets_in_radius(state, room, &owner, x, y, r, maximum, now);
                    let mut positions = Vec::new();
                    for target in &targets {
                        if let Some((tx, ty)) = target_position(room, target) {
                            positions.push(json!([tx, ty]));
                        }
                        hit_target(
                            state,
                            room,
                            &owner,
                            target,
                            damage,
                            &eye_def["effect"],
                            power,
                            now,
                        )
                        .await;
                    }
                    let target_ids: Vec<_> = targets.iter().map(String::as_str).collect();
                    effect_fx(
                        Some(state),
                        room,
                        &owner,
                        json!({"k":"tran_tu_tuong","x":x+number(eye_def,"dx")*r,"y":y+number(eye_def,"dy")*r,"e":eye,"s":stacks,"t":positions}),
                        &target_ids,
                        now,
                    );
                }
                let seconds = interval as f64 / 1000.0;
                for p in room.players.values_mut() {
                    if !p.downed && allies.contains(&p.id) && (p.x - x).hypot(p.y - y) <= r {
                        p.hp = (p.hp
                            + p.hp_max
                                * number(&d, "guardHpPct")
                                * seconds
                                * crate::systems::combat::healing_multiplier(p, now))
                        .min(p.hp_max);
                        p.mp = (p.mp + p.mp_max * number(&d, "guardMpPct") * seconds).min(p.mp_max);
                        send_to_player(p, &json!({"op":"you","hp":p.hp.round(),"mp":p.mp.round()}));
                    }
                }
                publish_core_at(state, room, &id, None, revision);
            }
            "dao_gia" | "cuu_u" => {
                let key = if d["effect"] == "dao_gia" {
                    "DAO_GIA"
                } else {
                    "CUU_U"
                };
                let definitions = catalog(state)
                    .and_then(|v| v[key].as_array())
                    .cloned()
                    .unwrap_or_default();
                if definitions.is_empty() {
                    continue;
                }
                let q = (index as usize) % definitions.len();
                let strike = &definitions[q];
                for target in targets_in_radius(state, room, &owner, x, y, r, maximum, now) {
                    let Some((tx, ty)) = target_position(room, &target) else {
                        continue;
                    };
                    let mut eff = vec![strike["effect"].clone()];
                    if strike["them"].is_object() {
                        eff.push(strike["them"].clone());
                    }
                    enqueue(
                        room,
                        &owner,
                        json!({"kind":"impact","formationId":id,"x":tx,"y":ty,"radius":strike["vung"],"maxTargets":maximum,
                        "damage":(power*number(strike,"coef")).round().max(1.0),"effect":eff,"power":power,"nextAt":now+strike["noMs"].as_i64().unwrap_or(2000)}),
                    );
                    effect_fx(
                        Some(state),
                        room,
                        &owner,
                        json!({"k":if key=="DAO_GIA"{"tran_dao_gia"}else{"tran_cuu_u"},"x":tx,"y":ty,"q":q,"ms":strike["noMs"],"r":strike["vung"]}),
                        &[&target],
                        now,
                    );
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use serde_json::json;
    use std::collections::HashMap;

    fn make_room(p: OnlinePlayer) -> MapRoom {
        let mut players = HashMap::new();
        players.insert(p.id.clone(), p);
        MapRoom {
            map_id: "tan_vien".into(),
            khu: 1,
            snap_sq: 0,
            snapshot_cache: Default::default(),
            players,
            admission_reservations: Default::default(),
            enemies: HashMap::new(),
            loot: HashMap::new(),
            formations: HashMap::new(),
            combat_effects: HashMap::new(),
            social_runtime: HashMap::new(),
            formation_disconnects: HashMap::new(),
            formation_rev: 0,
            formation_action_at: HashMap::new(),
            formation_requests: HashMap::new(),
            duel_invites: HashMap::new(),
        }
    }

    fn request(ep: u32, request_id: &str) -> Value {
        json!({
            "op":"formation", "act":"begin", "protocol":1, "ep":ep,
            "requestId":request_id, "defId":"tu_linh", "upkeepBudget":15
        })
    }

    fn eligible_player(state: &Arc<AppState>) -> OnlinePlayer {
        let mut p = test_support::player(state);
        let account =
            state.create_or_get_guest("formation-fixture", &crate::config::ServerConfig::default());
        p.user_id = account.user_id;
        p.save["realm"] = json!("truc_co_1");
        p.save["stones"] = json!(100);
        p.save["bag"]["tran_ban_tu_linh"] = json!(1);
        p.mp = 100.0;
        {
            let mut account = state.accounts.get_mut(&p.user_id).unwrap();
            account.save = p.persisted_save();
            account.map_id = p.map_id.clone();
            account.khu = p.khu;
            account.x = p.x;
            account.y = p.y;
        }
        state.try_save_accounts().unwrap();
        p
    }

    #[tokio::test]
    async fn human_tmc_and_all_hu_thien_floors_reject_formation_begin_without_cost() {
        for map in [
            "tan_vien",
            "hu_thien_1",
            "hu_thien_2",
            "hu_thien_3",
            "hu_thien_4",
        ] {
            let state = test_support::state();
            let mut p = eligible_player(&state);
            p.map_id = map.into();
            if map == "tan_vien" {
                p.save["svActivity"] = json!({"kind":"tmc","guildTeams":true,"human":true,"active":true,"phase":"queue"});
            }
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            p.tx = tx;
            let id = p.id.clone();
            let mut initial = make_room(p);
            initial.map_id = map.into();
            let room = Arc::new(RwLock::new(initial));
            handle(&state, &room, &id, &request(1, "forbidden-human-activity")).await;
            let guard = room.read().await;
            assert!(guard.formations.is_empty(), "{map}");
            assert_eq!(guard.players[&id].save["stones"], 100, "{map}");
            assert_eq!(guard.players[&id].mp, 100.0, "{map}");
            let mut denied = false;
            while let Ok(raw) = rx.try_recv() {
                let packet: Value = serde_json::from_str(&raw).unwrap();
                denied |= packet["act"] == "deny" && packet["why"] == "cam_tran";
            }
            assert!(
                denied,
                "formation protocol must explain the server ban on {map}"
            );
        }
    }

    #[tokio::test]
    async fn begin_charges_server_costs_broadcasts_state_and_replays_without_double_charge() {
        let state = test_support::state();
        let p = eligible_player(&state);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut p = p;
        p.tx = tx;
        let id = p.id.clone();
        let room = Arc::new(RwLock::new(make_room(p)));
        let before_mp = 100.0;

        handle(&state, &room, &id, &request(1, "request-1")).await;
        let mut active = None;
        while let Ok(raw) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&raw).unwrap();
            if packet["act"] == "active" {
                active = Some(packet);
            }
        }
        let active = active.expect("active packet");
        assert_eq!(active["defId"], "tu_linh");
        assert_eq!(active["ownerId"], id);
        assert_eq!(active["x"], 272.0);
        let room_read = room.read().await;
        let player = &room_read.players[&id];
        assert_eq!(player.save["stones"], 97); // setup 2 + first upkeep 1
        assert_eq!(player.mp, before_mp - 10.0);
        drop(room_read);

        handle(&state, &room, &id, &request(1, "request-1")).await;
        let mut replay = None;
        while let Ok(raw) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&raw).unwrap();
            if packet["act"] == "active" {
                replay = Some(packet);
            }
        }
        assert!(replay.is_some());
        let room_read = room.read().await;
        assert_eq!(room_read.players[&id].save["stones"], 97);
        assert_eq!(room_read.formations.len(), 1);
    }

    #[tokio::test]
    async fn durable_begin_receipt_never_recreates_a_lost_field_or_accepts_changed_intent() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let id = p.id.clone();
        let user_id = p.user_id.clone();
        let room = Arc::new(RwLock::new(make_room(p)));
        let msg = request(1, "durable-begin");
        handle(&state, &room, &id, &msg).await;
        let saved = state.accounts.get(&user_id).unwrap().save.clone();
        assert_eq!(saved["stones"], 97);
        assert_eq!(saved["_serverRuntime"]["mp"], 90.0);
        assert_eq!(
            saved["flags"][DURABLE_REQUESTS]["durable-begin"]["request"],
            msg
        );
        while rx.try_recv().is_ok() {}
        {
            let mut room = room.write().await;
            room.formations.clear();
            room.formation_requests.clear();
            room.players.get_mut(&id).unwrap().save = saved;
        }
        handle(&state, &room, &id, &msg).await;
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert!(packets
            .iter()
            .any(|p| p["act"] == "deny" && p["why"] == "already_applied" && p["applied"] == true));
        assert!(!packets.iter().any(|p| p["act"] == "active"));
        let mut changed = msg.clone();
        changed["upkeepBudget"] = json!(20);
        handle(&state, &room, &id, &changed).await;
        let room = room.read().await;
        assert!(room.formations.is_empty());
        assert_eq!(room.players[&id].save["stones"], 97);
        assert_eq!(room.players[&id].mp, 90.0);
        let reply: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        assert_eq!(reply["why"], "commit_failed");
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn active_formation_restores_dormant_after_restart_without_charging_twice() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        p.id = p.user_id.clone();
        let id = p.id.clone();
        let user_id = p.user_id.clone();
        let room = Arc::new(RwLock::new(make_room(p)));
        let request = request(1, "restart-formation");
        handle(&state, &room, &id, &request).await;
        let due = room.read().await.formations.values().next().unwrap()["nextUpkeepAt"]
            .as_i64()
            .unwrap();
        {
            let mut room = room.write().await;
            tick(&state, &mut room, due);
        }
        let mut before_restart = {
            let room = room.read().await;
            room.formations.values().next().unwrap().clone()
        };
        before_restart
            .as_object_mut()
            .unwrap()
            .remove("persistencePending");
        assert_eq!(before_restart["budgetSpent"], 2);
        assert_eq!(
            state.accounts.get(&user_id).unwrap().save["flags"][DURABLE_FORMATION]["formation"],
            before_restart
        );
        let restarted = crate::state::test_support::restart(&state);
        let room = restarted.get_or_create_room("tan_vien", 1);
        let mut visibility_player = test_support::player(&restarted);
        visibility_player.id = user_id.clone();
        {
            let restored_room = room.read().await;
            assert!(state_packet(
                &restarted,
                &restored_room,
                &visibility_player,
                AppState::now_ms()
            )["formations"]
                .as_array()
                .unwrap()
                .is_empty());
        }
        let formation_id = {
            let room = room.read().await;
            let (formation_id, formation) = room.formations.iter().next().unwrap();
            assert_eq!(formation["recoveredDormant"], true);
            assert_eq!(
                formation["formationId"].as_str(),
                Some(formation_id.as_str())
            );
            formation_id.clone()
        };
        let account = restarted.accounts.get(&user_id).unwrap().clone();
        assert_eq!(account.save["stones"], 96);
        assert_eq!(account.save["_serverRuntime"]["mp"], 90.0);
        let mut reconnect = test_support::player(&restarted);
        reconnect.id = user_id.clone();
        reconnect.user_id = user_id.clone();
        reconnect.map_id = account.map_id.clone();
        reconnect.khu = account.khu;
        reconnect.map_epoch = 2;
        reconnect.name = account.appearance["name"]
            .as_str()
            .unwrap_or("Restored")
            .into();
        reconnect.save = account.save.clone();
        reconnect.mp = account.save["_serverRuntime"]["mp"].as_f64().unwrap();
        {
            let mut room = room.write().await;
            room.players.insert(user_id.clone(), reconnect);
            restore_owner(&restarted, &mut room, &user_id, AppState::now_ms());
            assert_eq!(
                room.formations[&formation_id]["recoveredDormant"],
                Value::Null
            );
            assert_eq!(room.formations[&formation_id]["ownerEpoch"], 2);
            tick(&restarted, &mut room, due);
            assert_eq!(room.players[&user_id].save["stones"], 96);
        }
    }

    #[tokio::test]
    async fn unauthenticated_begin_cannot_publish_a_field_or_debit() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        state.accounts.remove(&p.user_id);
        let before = p.persisted_save();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let id = p.id.clone();
        let room = Arc::new(RwLock::new(make_room(p)));
        handle(&state, &room, &id, &request(1, "unauth")).await;
        let room = room.read().await;
        assert!(room.formations.is_empty());
        assert_eq!(room.formation_rev, 0);
        assert_eq!(room.players[&id].persisted_save(), before);
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert_eq!(packets.len(), 1);
        assert_eq!(packets[0]["act"], "deny");
        assert_eq!(packets[0]["applied"], false);
        assert_eq!(packets[0]["pending"], true);
    }

    #[tokio::test]
    async fn upkeep_failure_pauses_effects_and_keeps_balance_until_a_single_durable_retry() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let id = p.id.clone();
        let room_arc = Arc::new(RwLock::new(make_room(p)));
        handle(&state, &room_arc, &id, &request(1, "upkeep")).await;
        while rx.try_recv().is_ok() {}
        let mut room = room_arc.write().await;
        let formation_id = room.formations.keys().next().unwrap().clone();
        let due = room.formations[&formation_id]["nextUpkeepAt"]
            .as_i64()
            .unwrap();
        let visible_revision = room.formations[&formation_id]["revision"].as_u64().unwrap();
        room.players.get_mut(&id).unwrap().mp = 1.0;
        room.formations.get_mut(&formation_id).unwrap()["nextEffectAt"] = json!(due);
        crate::systems::combat::enqueue(
            &mut room,
            &id,
            json!({"kind":"impact","formationId":formation_id,"nextAt":due+1000}),
        );
        crate::state::test_support::fail_writes(&state, true);
        tick(&state, &mut room, due);
        assert_eq!(room.players[&id].save["stones"], 97);
        assert_eq!(room.formations[&formation_id]["budgetSpent"], 1);
        assert!(persistence_pending(&room.formations[&formation_id]));
        assert!(room.combat_effects.is_empty());
        assert_eq!(
            state_packet(&state, &room, &room.players[&id], due)["formations"],
            json!([])
        );
        tick_effects(&state, &mut room, due).await;
        assert_eq!(room.players[&id].mp, 1.0);
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert!(!packets
            .iter()
            .any(|p| p["act"] == "update" || p["act"] == "active" || p["op"] == "you"));
        crate::state::test_support::fail_writes(&state, false);
        drop(room);
        // Recovery now succeeds, but the previous upkeep was never paid.
        // Replaying the activation cannot bypass tick's owed debit.
        handle(&state, &room_arc, &id, &request(1, "upkeep")).await;
        let mut room = room_arc.write().await;
        assert!(persistence_pending(&room.formations[&formation_id]));
        assert_eq!(room.players[&id].save["stones"], 97);
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert!(packets.iter().any(|p| p["why"] == "persistence_pending"));
        assert!(!packets.iter().any(|p| p["act"] == "active"));
        tick(&state, &mut room, due);
        assert_eq!(room.players[&id].save["stones"], 96);
        assert_eq!(room.formations[&formation_id]["budgetSpent"], 2);
        assert!(!persistence_pending(&room.formations[&formation_id]));
        assert!(room.formations[&formation_id]["revision"].as_u64().unwrap() > visible_revision);
        assert!(room.formation_rev > visible_revision);
        tick(&state, &mut room, due);
        assert_eq!(room.players[&id].save["stones"], 96);
        let disk: Vec<crate::state::AccountRecord> =
            crate::state::test_support::saved_accounts(&state);
        assert_eq!(
            disk.iter()
                .find(|a| a.user_id == room.players[&id].user_id)
                .unwrap()
                .save["stones"],
            96
        );
        while rx.try_recv().is_ok() {}
        let original_cooldown = room.players[&id].skill_ready_at[&cooldown_key("tu_linh")];
        crate::state::test_support::fail_writes(&state, true);
        end_formation(&state, &mut room, &formation_id, "dismissed", due + 1);
        assert!(room.formations.contains_key(&formation_id));
        assert_eq!(room.formations[&formation_id]["pendingEndWhy"], "dismissed");
        assert_eq!(
            room.players[&id].skill_ready_at[&cooldown_key("tu_linh")],
            original_cooldown
        );
        assert_eq!(room.players[&id].save["stones"], 96);
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert!(!packets.iter().any(|p| p["act"] == "end"));
        assert!(packets.iter().any(|p| p["why"] == "persistence_pending"));
        assert!(!packets.iter().any(|p| p["act"] == "balance"));
        crate::state::test_support::fail_writes(&state, false);
        tick(&state, &mut room, due + 2);
        assert!(room.formations.is_empty());
        assert!(room.players[&id].skill_ready_at[&cooldown_key("tu_linh")] < original_cooldown);
    }

    #[tokio::test]
    async fn rejects_stale_epoch_missing_item_and_invalid_point_without_spending() {
        let state = test_support::state();
        let p = eligible_player(&state);
        let room = make_room(p);
        let id = "test-player";
        let before_stones = room.players[id].save["stones"].clone();
        let wrong_epoch = request(99, "bad-epoch");
        let room_arc = Arc::new(RwLock::new(room));
        handle(&state, &room_arc, id, &wrong_epoch).await;
        let mut room = Arc::try_unwrap(room_arc).ok().unwrap().into_inner();
        assert_eq!(room.players[id].save["stones"], before_stones);
        assert!(room.formations.is_empty());

        room.players.get_mut(id).unwrap().save["bag"]
            .as_object_mut()
            .unwrap()
            .remove("tran_ban_tu_linh");
        let room_arc = Arc::new(RwLock::new(room));
        handle(&state, &room_arc, id, &request(1, "missing-item")).await;
        let mut room = Arc::try_unwrap(room_arc).ok().unwrap().into_inner();
        assert_eq!(room.players[id].save["stones"], before_stones);
        assert!(room.formations.is_empty());

        room.players.get_mut(id).unwrap().save["bag"]["tran_ban_liet_hoa"] = json!(1);
        let mut point = request(1, "invalid-point");
        point["defId"] = json!("liet_hoa");
        point["aimX"] = json!(100_000.0);
        point["aimY"] = json!(100_000.0);
        let room_arc = Arc::new(RwLock::new(room));
        handle(&state, &room_arc, id, &point).await;
        let room = room_arc.read().await;
        assert_eq!(room.players[id].save["stones"], before_stones);
        assert!(room.formations.is_empty());
    }

    #[tokio::test]
    async fn dismiss_is_owner_only_and_expiry_ends_the_room_entity() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let id = p.id.clone();
        let room = Arc::new(RwLock::new(make_room(p)));
        handle(&state, &room, &id, &request(1, "begin-dismiss")).await;
        let formation_id = {
            let room = room.read().await;
            room.formations.keys().next().unwrap().clone()
        };
        // Another player cannot dismiss somebody else's formation.
        {
            let mut room = room.write().await;
            let mut other = eligible_player(&state);
            other.id = "other".into();
            other.user_id = "other".into();
            room.players.insert(other.id.clone(), other);
        }
        handle(
            &state,
            &room,
            "other",
            &json!({"op":"formation","act":"dismiss","protocol":1,"ep":1,"formationId":formation_id}),
        )
        .await;
        assert_eq!(room.read().await.formations.len(), 1);

        let expiry = room.read().await.formations[&formation_id]["expiresAt"]
            .as_i64()
            .unwrap();
        {
            let mut room = room.write().await;
            tick(&state, &mut room, expiry);
        }
        assert!(room.read().await.formations.is_empty());
        let mut saw_end = false;
        while let Ok(raw) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&raw).unwrap();
            saw_end |= packet["act"] == "end" && packet["why"] == "expired";
        }
        assert!(saw_end);
    }

    #[test]
    fn join_state_uses_room_revision_and_player_epoch() {
        let state = test_support::state();
        let p = eligible_player(&state);
        let mut room = make_room(p.clone());
        room.formation_rev = 7;
        let packet = state_packet(&state, &room, &p, 1_000);
        assert_eq!(packet["act"], "state");
        assert_eq!(packet["ep"], p.map_epoch);
        assert_eq!(packet["revision"], 7);
        assert_eq!(packet["formations"], json!([]));
    }

    fn insert_effect(state: &AppState, room: &mut MapRoom, def_id: &str, now: i64) {
        let p = &room.players["test-player"];
        let d = def(state, def_id).unwrap();
        room.formations.insert("field".into(),json!({"formationId":"field","defId":def_id,"ownerId":p.id,"ownerEpoch":p.map_epoch,
            "x":p.x,"y":p.y,"radius":d["radius"],"hp":d["coreHp"],"hpMax":d["coreHp"],"power":20.0,"createdAt":now,
            "nextEffectAt":now+d["windupMs"].as_i64().unwrap_or(0),"effectIndex":0,"stacks":0}));
    }

    #[tokio::test]
    async fn persistence_pending_field_has_no_walls_core_targets_or_runtime_effects() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        p.hp = 1.0;
        p.mp = 1.0;
        let mut room = make_room(p);
        insert_effect(&state, &mut room, "tu_tuong", 1000);
        let field = room.formations.get_mut("field").unwrap();
        field["persistencePending"] = json!(true);
        field["eyes"] = json!([150.0, 150.0, 150.0, 150.0]);
        field["nextEffectAt"] = json!(1000);
        assert!(!blocks_segment(&room, 0.0, 848.0, 600.0, 848.0));
        assert!(!damage_core(
            &state,
            &mut room,
            "hostile",
            "field",
            Some(0),
            100.0,
            1000
        ));
        assert!(!attack_nearest_core(
            &state, &mut room, "hostile", 272.0, 848.0, 1000.0, 100.0, 1000
        ));
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(
            room.formations["field"]["eyes"],
            json!([150.0, 150.0, 150.0, 150.0])
        );
        assert_eq!(room.formations["field"]["effectIndex"], 0);
        assert_eq!(room.players["test-player"].hp, 1.0);
        assert_eq!(room.players["test-player"].mp, 1.0);
        assert!(room.combat_effects.is_empty());
    }

    #[tokio::test]
    async fn empty_formations_preserve_state_and_recover_pending_packets_once() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let committed = p.persisted_save();
        let mut room = make_room(p);
        assert!(room.formations.is_empty());

        test_support::fail_writes(&state, true);
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert!(room.formations.is_empty());
        assert!(room.social_runtime.is_empty());
        assert_eq!(room.formation_rev, 0);
        assert!(rx.try_recv().is_err());

        const PENDING: &str = "__combat_commit_pending";
        let packet = json!({"op":"kill","id":"already-committed","exp":0}).to_string();
        room.social_runtime
            .insert(PENDING.into(), json!({"test-player":[packet.clone()]}));
        tick_effects(&state, &mut room, 1001).await;
        assert!(room.social_runtime.contains_key(PENDING));
        assert!(rx.try_recv().is_err());

        test_support::fail_writes(&state, false);
        tick_effects(&state, &mut room, 1002).await;
        assert_eq!(rx.try_recv().unwrap(), packet);
        assert!(!room.social_runtime.contains_key(PENDING));
        tick_effects(&state, &mut room, 1003).await;
        assert!(rx.try_recv().is_err());
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert!(room.formations.is_empty());
        assert_eq!(room.formation_rev, 0);
    }

    #[tokio::test]
    async fn restoration_selects_nearby_allies_and_follows_effect_interval() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        p.mp = 0.0;
        p.party_id = Some("party".into());
        let mut ally = p.clone();
        ally.id = "ally".into();
        ally.user_id = state
            .create_or_get_guest("formation-ally", &Default::default())
            .user_id;
        ally.x += 20.0;
        let mut outsider = p.clone();
        outsider.id = "outsider".into();
        outsider.user_id = state
            .create_or_get_guest("formation-outsider", &Default::default())
            .user_id;
        outsider.party_id = None;
        let mut distant = p.clone();
        distant.id = "distant".into();
        distant.user_id = state
            .create_or_get_guest("formation-distant", &Default::default())
            .user_id;
        distant.x += 200.0;
        let mut room = make_room(p);
        room.players.insert(ally.id.clone(), ally);
        room.players.insert(outsider.id.clone(), outsider);
        room.players.insert(distant.id.clone(), distant);
        insert_effect(&state, &mut room, "tu_linh", 1000);
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(room.players["test-player"].mp, 8.0);
        assert_eq!(room.players["ally"].mp, 8.0);
        assert_eq!(room.players["outsider"].mp, 0.0);
        assert_eq!(room.players["distant"].mp, 0.0);
        tick_effects(&state, &mut room, 1999).await;
        assert_eq!(room.players["test-player"].mp, 8.0);
        tick_effects(&state, &mut room, 2000).await;
        assert_eq!(room.players["test-player"].mp, 16.0);
    }

    #[tokio::test]
    async fn formation_effect_clock_and_restoration_commit_together_or_retry_unchanged() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        p.mp = 0.0;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let mut room = make_room(p);
        insert_effect(&state, &mut room, "tu_linh", 1000);
        let formation = room.formations["field"].clone();
        let revision = room.formation_rev;
        let owner = room.players.get_mut("test-player").unwrap();
        store_active_formation(owner, "tan_vien", 1, revision, &formation);
        state
            .transact_player_state(owner, |_| (json!({"ok":true}), true))
            .unwrap();
        let before = owner.persisted_save();
        test_support::fail_writes(&state, true);
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(room.players["test-player"].persisted_save(), before);
        assert_eq!(room.formations["field"]["effectIndex"], 0);
        assert!(rx.try_recv().is_err());
        test_support::fail_writes(&state, false);
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(room.players["test-player"].mp, 8.0);
        let owner = &room.players["test-player"];
        let restarted = test_support::restart(&state);
        let saved = &restarted.accounts.get(&owner.user_id).unwrap().save;
        assert_eq!(saved["_serverRuntime"]["mp"], 8.0);
        assert_eq!(
            saved["flags"][DURABLE_FORMATION]["formation"]["effectIndex"],
            1
        );
        assert!(rx.try_recv().is_ok());
    }

    #[tokio::test]
    async fn fire_caps_targets_and_lightning_waits_for_windup() {
        let state = test_support::state();
        let mut room = make_room(eligible_player(&state));
        let template = state
            .get_or_create_room("thanh_truc_lam", 1)
            .read()
            .await
            .enemies
            .values()
            .next()
            .unwrap()
            .clone();
        for n in 0..5 {
            let mut e = template.clone();
            e.id = format!("foe-{n}");
            e.hp = 100.0;
            e.hp_max = 100.0;
            e.x = 272.0 + n as f64;
            e.y = 848.0;
            room.enemies.insert(e.id.clone(), e);
        }
        insert_effect(&state, &mut room, "liet_hoa", 1000);
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(room.enemies.values().filter(|e| e.hp < 100.0).count(), 4);
        assert_eq!(room.enemies["foe-0"].hp, 96.0);
        assert_eq!(room.enemies["foe-4"].hp, 100.0);
        for e in room.enemies.values_mut() {
            e.hp = 100.0;
        }
        insert_effect(&state, &mut room, "loan_loi_hoa", 1000);
        tick_effects(&state, &mut room, 5999).await;
        assert!(room.enemies.values().all(|e| e.hp == 100.0));
        tick_effects(&state, &mut room, 6000).await;
        assert_eq!(room.enemies.values().filter(|e| e.hp < 100.0).count(), 1);
        assert_eq!(room.enemies["foe-0"].hp, 95.0);
        assert_eq!(room.enemies["foe-0"].stun_t, 1.0);
    }

    #[tokio::test]
    async fn tu_tuong_initializes_eyes_splits_damage_and_cleans_up_on_departure() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        p.save["realm"] = json!("ket_dan_1");
        p.save["bag"]["tran_ban_tu_tuong"] = json!(1);
        p.skill_power = 20.0;
        let mut attacker = p.clone();
        attacker.id = "hostile".into();
        attacker.do_sat = true;
        attacker.do_sat_until_ms = AppState::now_ms() + 60000;
        let mut room = make_room(p);
        room.players.insert(attacker.id.clone(), attacker);
        let room = Arc::new(RwLock::new(room));
        handle(&state,&room,"test-player",&json!({"op":"formation","act":"begin","protocol":1,"ep":1,"requestId":"eyes","defId":"tu_tuong","upkeepBudget":60,"aimX":272,"aimY":848})).await;
        let mut room = room.write().await;
        let id = room
            .formations
            .keys()
            .next()
            .expect("formation activated")
            .clone();
        assert_eq!(
            room.formations[&id]["eyes"],
            json!([150.0, 150.0, 150.0, 150.0])
        );
        assert_eq!(room.formations[&id]["hp"], 600.0);
        let now = AppState::now_ms();
        assert!(damage_core(
            &state,
            &mut room,
            "hostile",
            &id,
            Some(0),
            100.0,
            now
        ));
        assert_eq!(
            room.formations[&id]["eyes"],
            json!([100.0, 150.0, 100.0, 150.0])
        );
        assert!(blocks_segment(&room, 0.0, 848.0, 600.0, 848.0));
        assert!(!blocks_segment(&room, 272.0, 848.0, 300.0, 848.0));
        room.formations.get_mut(&id).unwrap()["eyes"] = json!([0.0, 100.0, 100.0, 100.0]);
        room.formations.get_mut(&id).unwrap()["nextEffectAt"] = json!(now);
        tick_effects(&state, &mut room, now).await;
        assert_eq!(room.formations[&id]["eyes"][0], 0.0);
        assert_eq!(room.formations[&id]["eyes"][1], 101.5);
        crate::systems::combat::enqueue(
            &mut room,
            "test-player",
            json!({"kind":"impact","nextAt":now+1000}),
        );
        remove_owner_formations(&state, &mut room, "test-player", "leave", now);
        assert!(room.formations.is_empty());
        assert!(room.combat_effects.is_empty());
        assert_eq!(
            room.players["test-player"].skill_ready_at[&cooldown_key("tu_tuong")],
            now + 90000
        );
    }

    #[tokio::test]
    async fn delayed_qua_impact_can_be_dodged_and_dismissal_cancels_pending_hits() {
        let state = test_support::state();
        let mut room = make_room(eligible_player(&state));
        let mut foe = state
            .get_or_create_room("thanh_truc_lam", 1)
            .read()
            .await
            .enemies
            .values()
            .next()
            .unwrap()
            .clone();
        foe.x = 280.0;
        foe.y = 848.0;
        foe.hp = 1000.0;
        foe.hp_max = 1000.0;
        let foe_id = foe.id.clone();
        room.enemies.insert(foe.id.clone(), foe);
        insert_effect(&state, &mut room, "dao_gia", 1000);
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(room.combat_effects.len(), 1);
        assert_eq!(room.enemies[&foe_id].hp, 1000.0);
        room.enemies.get_mut(&foe_id).unwrap().x += 100.0;
        crate::systems::combat::tick_effects(&state, &mut room, 2870).await;
        assert_eq!(room.enemies[&foe_id].hp, 1000.0);
        assert!(room.combat_effects.is_empty());
        room.enemies.get_mut(&foe_id).unwrap().x = 280.0;
        room.formations.get_mut("field").unwrap()["nextEffectAt"] = json!(3000);
        tick_effects(&state, &mut room, 3000).await;
        assert_eq!(room.combat_effects.len(), 1);
        room.formations.clear();
        crate::systems::combat::tick_effects(&state, &mut room, 5000).await;
        assert_eq!(room.enemies[&foe_id].hp, 1000.0);
        assert!(room.combat_effects.is_empty());
    }
}
