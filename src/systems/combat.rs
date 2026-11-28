use crate::state::{AppState, GroundLoot, MapRoom, OnlinePlayer};
use rand::Rng;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

mod effects;
mod passives;
pub use effects::*;

pub fn add_bag_item(save: &mut Value, item_id: &str, qty: u32) {
    if qty == 0 || item_id.is_empty() {
        return;
    }
    if save.get("bag").and_then(|v| v.as_object()).is_none() {
        save["bag"] = json!({});
    }
    if let Some(bag) = save.get_mut("bag").and_then(|v| v.as_object_mut()) {
        let cur = bag.get(item_id).and_then(|v| v.as_u64()).unwrap_or(0);
        bag.insert(
            item_id.to_string(),
            json!(cur.saturating_add(qty as u64).min(u32::MAX as u64)),
        );
    }
}

pub fn remove_bag_item(save: &mut Value, item_id: &str, qty: u32) -> bool {
    if qty == 0 || item_id.is_empty() {
        return false;
    }
    if let Some(bag) = save.get_mut("bag").and_then(|v| v.as_object_mut()) {
        let cur = bag.get(item_id).and_then(|v| v.as_u64()).unwrap_or(0);
        if cur < qty as u64 {
            return false;
        }
        if cur == qty as u64 {
            bag.remove(item_id);
        } else {
            bag.insert(item_id.to_string(), json!(cur - qty as u64));
        }
        let remaining = cur - qty as u64;
        if let Some(bound) = save.get_mut("bound").and_then(Value::as_object_mut) {
            let count = bound
                .get(item_id)
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .saturating_sub(qty as u64)
                .min(remaining);
            if count == 0 {
                bound.remove(item_id);
            } else {
                bound.insert(item_id.into(), json!(count));
            }
        }
        return true;
    }
    false
}

pub fn bag_item_count(save: &Value, item_id: &str) -> u32 {
    save.get("bag")
        .and_then(|v| v.get(item_id))
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        .min(u32::MAX as u64) as u32
}

pub fn add_stones(save: &mut Value, delta: i64) -> i64 {
    let cur = save.get("stones").and_then(|v| v.as_i64()).unwrap_or(0);
    let next = cur.saturating_add(delta).max(0);
    save["stones"] = json!(next);
    next
}

pub fn add_exp(save: &mut Value, delta: i64) -> i64 {
    let cur = save.get("exp").and_then(|v| v.as_i64()).unwrap_or(0);
    let next = cur.saturating_add(delta).max(0);
    save["exp"] = json!(next);
    next
}

pub fn broadcast_room(room: &MapRoom, msg: &Value) {
    let txt = msg.to_string();
    for p in room.players.values() {
        let _ = p.tx.send(txt.clone());
    }
}

pub fn send_to_player(p: &OnlinePlayer, msg: &Value) {
    let _ = p.tx.send(msg.to_string());
}

fn full_snapshot_packet(
    sequence: u64,
    epoch: u32,
    server_time_ms: i64,
    players_json: &str,
    enemies_json: &str,
) -> String {
    let mut packet = String::with_capacity(players_json.len() + enemies_json.len() + 96);
    use std::fmt::Write as _;
    write!(
        &mut packet,
        r#"{{"op":"snap2","full":true,"sq":{sequence},"ep":{epoch},"t":{server_time_ms},"pf":{players_json},"ef":{enemies_json}}}"#
    )
    .expect("writing a websocket snapshot into a String cannot fail");
    packet
}

pub fn push_player_state(p: &mut OnlinePlayer, reason: &str, act: Option<&str>) {
    p.state_q += 1;
    let mut pkt = json!({
        "op": "state",
        "save": p.save,
        "reason": reason,
        "q": p.state_q
    });
    if let Some(a) = act {
        pkt["act"] = json!(a);
    }
    send_to_player(p, &pkt);
}

const COMBAT_PENDING: &str = "__combat_commit_pending";
pub(crate) const COMBAT_STAGED: &str = "__combat_staged";

fn is_ladder_copy(room: &MapRoom, player: &OnlinePlayer) -> bool {
    let encounter = &player.save["svChienBang"];
    room.map_id == "chien_bang_dai"
        && encounter["match"].as_str().is_some_and(|id| player.id == format!("cb-copy-{id}"))
        && player.user_id == player.id
        && encounter["opponent"].as_str().and_then(|id| room.players.get(id)).is_some_and(|opponent| {
            opponent.save["svChienBang"]["match"] == encounter["match"]
                && opponent.save["svChienBang"]["opponent"] == player.id
        })
}

fn apply_offline_combat_patch(save: &mut Value, patch: &Value) {
    if patch.get("convoyExpectedId").is_some() {
        crate::systems::social_competitions::apply_convoy_offline_patch(save, patch);
    }
    if let Some(id) = patch["formationExpectedId"].as_str() {
        if save.pointer("/flags/active_formation/formation/formationId").and_then(Value::as_str) != Some(id) {
            return;
        }
        if let Some(flags) = save["flags"].as_object_mut() {
            flags.remove("active_formation");
            if let Some(upkeep) = flags.get_mut("formation_upkeep").and_then(Value::as_object_mut) {
                upkeep.remove(id);
            }
        }
        if let (Some(key), Some(until)) = (patch["formationCooldownKey"].as_str(), patch["formationCooldownUntil"].as_i64()) {
            if !save["_serverRuntime"].is_object() { save["_serverRuntime"] = json!({}); }
            if !save["_serverRuntime"]["skillReadyAt"].is_object() { save["_serverRuntime"]["skillReadyAt"] = json!({}); }
            let old = save["_serverRuntime"]["skillReadyAt"][key].as_i64().unwrap_or(0);
            save["_serverRuntime"]["skillReadyAt"][key] = json!(old.max(until));
        }
    }
}

/// Keep room entities and outgoing packets private until every changed player
/// has been saved. Room locks remain owned by the caller throughout the event.
pub(crate) struct CombatDraft {
    pub(crate) room: MapRoom,
    packets: Vec<(
        String,
        tokio::sync::mpsc::UnboundedSender<String>,
        tokio::sync::mpsc::UnboundedReceiver<String>,
    )>,
}

impl CombatDraft {
    pub(crate) fn new(room: &MapRoom) -> Self {
        let mut draft = Self {
            room: room.clone(),
            packets: Vec::with_capacity(room.players.len()),
        };
        draft
            .room
            .social_runtime
            .insert(COMBAT_STAGED.into(), json!(true));
        for (id, player) in &mut draft.room.players {
            let (buffer, receiver) = tokio::sync::mpsc::unbounded_channel();
            let destination = std::mem::replace(&mut player.tx, buffer);
            draft.packets.push((id.clone(), destination, receiver));
        }
        draft
    }

    pub(crate) fn publish(mut self, state: &AppState, room: &mut MapRoom, reason: &str) -> bool {
        self.room.social_runtime.remove(COMBAT_STAGED);
        let offline = self
            .room
            .social_runtime
            .remove("__combat_offline_saves")
            .and_then(|saves| saves.as_object().cloned())
            .unwrap_or_default();
        if offline.keys().any(|id| !state.accounts.contains_key(id)) {
            tracing::error!(reason, "Combat event contains an unknown offline account");
            return false;
        }
        let mut changed: Vec<_> = self
            .room
            .players
            .iter()
            .filter(|(_, candidate)| !is_ladder_copy(&self.room, candidate))
            .filter(|(id, candidate)| {
                room.players.get(*id).is_some_and(|old| {
                    old.persisted_save() != candidate.persisted_save()
                        || old.appearance != candidate.appearance
                        || old.map_id != candidate.map_id
                        || old.khu != candidate.khu
                        || old.x != candidate.x
                        || old.y != candidate.y
                        || old.dir != candidate.dir
                })
            })
            .map(|(_, player)| player.clone())
            .collect();
        let committed = if changed.is_empty() && offline.is_empty() {
            Ok(json!({"ok":true}))
        } else {
            state.transact_players_accounts_state(&mut changed, |_, saves| {
                for (id, patch) in offline {
                    if let Some(save) = saves.get_mut(&id) {
                        apply_offline_combat_patch(save, &patch);
                    }
                }
                (json!({"ok":true}), true)
            })
        };
        let pending = match committed {
            Ok(_) => false,
            Err(error) if error.published => {
                tracing::error!(%error, reason, "Combat commit awaits confirmation");
                true
            }
            Err(error) => {
                tracing::error!(%error, reason, "Combat event was not committed");
                return false;
            }
        };
        let mut waiting = serde_json::Map::new();
        for (id, destination, mut receiver) in self.packets {
            if let Some(player) = self.room.players.get_mut(&id) {
                player.tx = destination.clone();
            }
            let mut packets = Vec::new();
            while let Ok(packet) = receiver.try_recv() {
                packets.push(packet);
            }
            if pending {
                waiting.insert(id, json!(packets));
            } else {
                for packet in packets {
                    let _ = destination.send(packet);
                }
            }
        }
        if pending {
            self.room
                .social_runtime
                .insert(COMBAT_PENDING.into(), Value::Object(waiting));
        }
        *room = self.room;
        !pending
    }
}

/// An ambiguous SQL acknowledgement keeps canonical state, but its packets
/// remain queued until a subsequent transaction confirms recovery. Retrying
/// writes the current player copies without applying the reward a second time.
pub(crate) fn flush_pending_combat(state: &AppState, room: &mut MapRoom) -> bool {
    if !room.social_runtime.contains_key(COMBAT_PENDING) {
        return true;
    }
    let mut players: Vec<_> = room
        .players
        .values()
        .filter(|player| state.accounts.contains_key(&player.user_id))
        .cloned()
        .collect();
    if let Err(error) = state.transact_players_accounts_state(&mut players, |_, _| (json!({"ok":true}), true)) {
        tracing::error!(%error, "Combat packet recovery awaits storage");
        return false;
    }
    if let Some(Value::Object(waiting)) = room.social_runtime.remove(COMBAT_PENDING) {
        for (id, packets) in waiting {
            if let Some(player) = room.players.get(&id) {
                for packet in packets
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    let _ = player.tx.send(packet.to_owned());
                }
            }
        }
    }
    true
}

#[cfg(test)]
fn enroll_combat_player(state: &AppState, player: &OnlinePlayer) {
    state.accounts.insert(
        player.user_id.clone(),
        crate::state::AccountRecord {
            user_id: player.user_id.clone(),
            username: player.name.clone(),
            email: String::new(),
            linked_email: None,
            linked_email_verified: false,
            recovery_code: None,
            password_hash: String::new(),
            token: format!("combat-test-{}", player.id),
            guest: true,
            has_char: true,
            appearance: player.appearance.clone(),
            save: player.persisted_save(),
            map_id: player.map_id.clone(),
            khu: player.khu,
            x: player.x,
            y: player.y,
            dir: player.dir,
        },
    );
}

pub async fn handle_attack(
    state: &Arc<AppState>,
    room_arc: &Arc<tokio::sync::RwLock<MapRoom>>,
    player_id: &str,
    msg: &Value,
) {
    let mut room = room_arc.write().await;
    if !flush_pending_combat(state, &mut room) {
        return;
    }
    let mut draft = CombatDraft::new(&room);
    attack_uncommitted(state, &mut draft.room, player_id, msg).await;
    draft.publish(state, &mut room, "combat.attack");
}

async fn attack_uncommitted(
    state: &Arc<AppState>,
    mut room: &mut MapRoom,
    player_id: &str,
    msg: &Value,
) {
    let target_id = msg
        .get("targetId")
        .or_else(|| msg.get("tid"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let now_ms = AppState::now_ms();
    let (reach, attack_time) = room
        .players
        .get(player_id)
        .map(|p| {
            let weapon = p
                .save
                .pointer("/equipment/vu_khi")
                .and_then(Value::as_str)
                .and_then(|id| state.game_data.get("ITEMS").and_then(|items| items.get(id)));
            let base = state
                .game_data
                .pointer("/CONFIG/PLAYER/REACH")
                .and_then(Value::as_f64)
                .unwrap_or(26.0);
            let origin = weapon
                .and_then(|v| v.get("attackOrigin"))
                .and_then(Value::as_f64)
                .unwrap_or_else(|| {
                    state
                        .game_data
                        .pointer("/CONFIG/PLAYER/ATTACK_ORIGIN")
                        .and_then(Value::as_f64)
                        .unwrap_or(14.0)
                });
            let bonus = weapon
                .and_then(|v| v.get("reachBonus"))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let mut time = weapon
                .and_then(|v| v.get("attackTime"))
                .and_then(Value::as_f64)
                .unwrap_or_else(|| {
                    state
                        .game_data
                        .pointer("/CONFIG/PLAYER/ATTACK_TIME")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.8)
                });
            if status_active(p, "form", now_ms) {
                let form = &p.save[COMBAT_STATUS]["form"];
                time = (time / number(form, "speed").max(1.0)).max(number(form, "minAttack"));
            }
            ((base + bonus + origin).max(1.0), time.max(0.2))
        })
        .unwrap_or((40.0, 0.8));
    let (px, py, patk, p_dir, downed) = match room.players.get_mut(player_id) {
        Some(p) => {
            if crate::systems::tournament::is_spectator(p)
                || actions_blocked(p, now_ms)
                || msg
                    .get("ep")
                    .is_some_and(|ep| ep.as_u64() != Some(p.map_epoch as u64))
                || now_ms < p.skill_ready_at.get("_attack").copied().unwrap_or(0)
            {
                return;
            }
            p.skill_ready_at
                .insert("_attack".into(), now_ms + (attack_time * 1000.0) as i64);
            p.meditating = false;
            p.last_combat_ms = now_ms;
            if p.state == "sit" {
                p.state = "idle".to_string();
            }
            (p.x, p.y, p.atk, p.dir, p.downed)
        }
        None => return,
    };

    if downed {
        return;
    }

    // Broadcast attack animation to other players
    broadcast_room(
        &room,
        &json!({
            "op": "act",
            "id": player_id,
            "k": "attack",
            "dir": p_dir
        }),
    );

    // Find enemy target (either explicit targetId or closest enemy within 160px)
    let chosen_eid = if let Some(tid) = &target_id {
        if room
            .enemies
            .get(tid)
            .map(|e| {
                !e.dead
                    && (e.x - px).powi(2) + (e.y - py).powi(2) <= reach.powi(2)
                    && !crate::systems::formation::blocks_segment(&room, px, py, e.x, e.y)
            })
            .unwrap_or(false)
        {
            Some(tid.clone())
        } else {
            None
        }
    } else {
        let mut best: Option<(String, f64)> = None;
        for (eid, e) in &room.enemies {
            if e.dead {
                continue;
            }
            let d2 = (e.x - px).powi(2) + (e.y - py).powi(2);
            if d2 <= reach.powi(2)
                && !crate::systems::formation::blocks_segment(&room, px, py, e.x, e.y)
            {
                if best.as_ref().map(|b| d2 < b.1).unwrap_or(true) {
                    best = Some((eid.clone(), d2));
                }
            }
        }
        best.map(|b| b.0)
    };

    if let Some(eid) = chosen_eid {
        let dmg = (patk * rand::thread_rng().gen_range(0.95..1.15))
            .round()
            .max(1.0);
        let mut observer_fx = Vec::new();
        let dmg = room
            .players
            .get_mut(player_id)
            .map(|p| passives::sword_hit(state, p, dmg, now_ms, &mut observer_fx))
            .unwrap_or(dmg);
        passives::fanout(&room, observer_fx);
        apply_damage_to_enemy(state, &mut room, player_id, &eid, dmg, None).await;
        return;
    }
    if target_id.is_none()
        && crate::systems::formation::attack_nearest_core(
            state, &mut room, player_id, px, py, reach, patk, now_ms,
        )
    {
        if let Some(p) = room.players.get_mut(player_id) {
            passives::missed_attack(p);
        }
        return;
    }

    // Check PvP target (duel or doSat)
    if let Some(tid) = target_id {
        if tid != player_id && room.players.contains_key(&tid) {
            let in_range = room
                .players
                .get(&tid)
                .map(|p| {
                    (p.x - px).powi(2) + (p.y - py).powi(2) <= reach.powi(2)
                        && !crate::systems::formation::blocks_segment(&room, px, py, p.x, p.y)
                })
                .unwrap_or(false);
            let vulnerable = room
                .players
                .get(&tid)
                .is_some_and(|p| !p.downed && p.invuln_until_ms <= now_ms);
            if in_range && vulnerable && can_pvp(state, &room, player_id, &tid, now_ms) {
                let mut observer_fx = Vec::new();
                let damage = room
                    .players
                    .get_mut(player_id)
                    .map(|p| {
                        passives::sword_hit(
                            state,
                            p,
                            patk.round().max(1.0),
                            now_ms,
                            &mut observer_fx,
                        )
                    })
                    .unwrap_or(patk.round().max(1.0));
                passives::fanout(&room, observer_fx);
                hit_target(
                    state,
                    &mut room,
                    player_id,
                    &tid,
                    damage,
                    &Value::Null,
                    patk,
                    now_ms,
                )
                .await;
                return;
            }
        }
    }
    if let Some(p) = room.players.get_mut(player_id) {
        passives::missed_attack(p);
    }
}

/// Public Skills.giaChieu applies the intermediate-skill surcharge before any
/// Tĩnh Tâm discount. Starter skills and Lôi Chưởng retain their catalog costs.
fn skill_base_cost(skill: &str, mp: f64, sp: f64) -> (f64, f64) {
    const STARTER: [&str; 13] = [
        "hoa_cau",
        "phong_nhan",
        "bang_thau",
        "dia_thich",
        "xich_chan",
        "kim_mang",
        "thanh_dang",
        "thuy_tien",
        "loi_xa",
        "ngu_kiem_thuat",
        "dinh_than",
        "kim_chung_trao",
        "su_tu_hong",
    ];
    let multiplier = if skill == "loi_chuong" || STARTER.contains(&skill) {
        1.0
    } else {
        1.2
    };
    ((mp * multiplier).round(), (sp * multiplier).round())
}

pub async fn handle_skill(
    state: &Arc<AppState>,
    room_arc: &Arc<tokio::sync::RwLock<MapRoom>>,
    player_id: &str,
    msg: &Value,
) {
    let mut room = room_arc.write().await;
    if !flush_pending_combat(state, &mut room) {
        return;
    }
    let mut draft = CombatDraft::new(&room);
    skill_uncommitted(state, &mut draft.room, player_id, msg).await;
    draft.publish(state, &mut room, "combat.skill");
}

async fn skill_uncommitted(
    state: &Arc<AppState>,
    mut room: &mut MapRoom,
    player_id: &str,
    msg: &Value,
) {
    let skill_id = msg
        .get("skillId")
        .or_else(|| msg.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("loi_chuong")
        .to_string();
    let target_id = msg
        .get("targetId")
        .or_else(|| msg.get("tid"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let hx = msg
        .get("hx")
        .or_else(|| msg.get("tx"))
        .and_then(|v| v.as_f64());
    let hy = msg
        .get("hy")
        .or_else(|| msg.get("ty"))
        .and_then(|v| v.as_f64());

    let skill_def = state
        .game_data
        .get("Skills_DEFS")
        .and_then(|d| d.get(&skill_id));
    if skill_def.is_none() && skill_id != "loi_chuong" {
        return;
    }
    let learned = room
        .players
        .get(player_id)
        .map(|p| skill_is_learned(&p.save, &state.game_data, &skill_id))
        .unwrap_or(false);
    if !learned {
        return;
    }
    if let Some(required) = skill_def
        .and_then(|d| d.get("requireRealm"))
        .and_then(Value::as_str)
    {
        let realm = room
            .players
            .get(player_id)
            .and_then(|p| p.save.get("realm"))
            .and_then(Value::as_str)
            .unwrap_or("pham_nhan");
        if !crate::systems::inventory::realm_at_least(realm, required) {
            return;
        }
    }
    if let Some(dao) = skill_def.and_then(|d| d.get("dao")).and_then(Value::as_str) {
        let qualified = room
            .players
            .get(player_id)
            .map(|p| {
                let current = p
                    .save
                    .get("flags")
                    .and_then(|f| f.get("dao"))
                    .and_then(Value::as_str);
                let relic = state
                    .world_data
                    .get("ChinhDao")
                    .and_then(|d| d.get("TIN_VAT_DAO"))
                    .and_then(|d| d.get(dao))
                    .and_then(Value::as_str);
                current == Some(dao)
                    && relic
                        .map(|id| bag_item_count(&p.save, id) > 0)
                        .unwrap_or(false)
            })
            .unwrap_or(false);
        if !qualified {
            return;
        }
    }

    let mp_cost = skill_def
        .and_then(|d| d.get("mp"))
        .and_then(|v| v.as_f64())
        .unwrap_or(if skill_id == "loi_chuong" { 14.0 } else { 10.0 });
    let sp_cost = skill_def
        .and_then(|d| d.get("sp"))
        .and_then(|v| v.as_f64())
        .unwrap_or(if skill_id == "loi_chuong" { 6.0 } else { 4.0 });
    let (mp_cost, sp_cost) = skill_base_cost(&skill_id, mp_cost, sp_cost);
    let coef = skill_def
        .and_then(|d| d.get("coef"))
        .and_then(|v| v.as_f64())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(if skill_id == "loi_chuong" { 5.45 } else { 2.2 });
    let range = skill_def
        .and_then(|d| d.get("range"))
        .and_then(|v| v.as_f64())
        .unwrap_or(if skill_id == "loi_chuong" {
            96.0
        } else {
            160.0
        })
        .max(0.0);
    let blast_r = skill_def
        .and_then(|d| d.get("blastR").or_else(|| d.get("radius")))
        .and_then(|v| v.as_f64())
        .unwrap_or(if skill_id == "loi_chuong" { 30.0 } else { 48.0 });
    let cooldown_s = skill_def
        .and_then(|d| d.get("cooldown"))
        .and_then(|v| v.as_f64())
        .unwrap_or(if skill_id == "loi_chuong" { 5.0 } else { 1.0 })
        .max(0.0);
    let is_nhap_dinh = skill_def
        .and_then(|d| d.get("nhapDinh"))
        .is_some_and(|v| v.is_object() || v.as_bool() == Some(true));
    let is_bien_hinh = skill_def
        .and_then(|d| d.get("bienHinh"))
        .is_some_and(|v| v.is_object() || v.as_bool() == Some(true));
    let is_support = skill_def.is_some_and(|d| {
        ["hoThe", "hoiKhi", "thanhChu", "thanhAn"]
            .iter()
            .any(|k| d[*k].is_object())
    });

    let now_ms = AppState::now_ms();
    let Some(caster) = room.players.get(player_id) else {
        return;
    };
    if crate::systems::tournament::is_spectator(caster)
        || actions_blocked(caster, now_ms)
        || status_active(caster, "cam_an", now_ms)
        || (is_bien_hinh && status_active(caster, "form", now_ms))
        || msg
            .get("ep")
            .is_some_and(|ep| ep.as_u64() != Some(caster.map_epoch as u64))
    {
        return;
    }
    if let Some(def) = skill_def {
        let shield = &caster.save["svTalismanStatus"]["shield"];
        if def["hoThe"].is_object()
            && shield["until"].as_i64().unwrap_or(0) > now_ms
            && number(shield, "hp") >= skill_shield_amount(state, caster, def)
        {
            send_to_player(
                caster,
                &json!({"op":"skill_res","s":skill_id,"ok":0,"n":0,"why":"full"}),
            );
            return;
        }
        if def["hoiKhi"].is_object()
            && caster.hp_max - caster.hp + 0.001 < realm_amount(state, caster, &def["hoiKhi"])
        {
            send_to_player(
                caster,
                &json!({"op":"skill_res","s":skill_id,"ok":0,"n":0,"why":"full"}),
            );
            return;
        }
    }
    let self_cast = skill_def
        .and_then(|d| d.get("shape"))
        .and_then(Value::as_str)
        == Some("self");
    let (cx, cy) = if self_cast {
        (caster.x, caster.y)
    } else if let Some(target) = target_id.as_ref() {
        let Some(position) = target_position(&room, target) else {
            send_to_player(
                caster,
                &json!({"op":"skill_res","s":skill_id,"ok":0,"n":0,"why":"target"}),
            );
            return;
        };
        if room.players.contains_key(target) && !can_pvp(state, &room, player_id, target, now_ms) {
            send_to_player(
                caster,
                &json!({"op":"skill_res","s":skill_id,"ok":0,"n":0,"why":"target"}),
            );
            return;
        }
        position
    } else if let (Some(x), Some(y)) = (hx, hy) {
        (x, y)
    } else {
        targets_in_radius(
            state,
            &room,
            player_id,
            caster.x,
            caster.y,
            range + 40.0,
            1,
            now_ms,
        )
        .first()
        .and_then(|id| target_position(&room, id))
        .unwrap_or((caster.x, caster.y))
    };
    if !cx.is_finite()
        || !cy.is_finite()
        || (cx - caster.x).hypot(cy - caster.y) > range + 40.0
        || crate::systems::formation::blocks_segment(&room, caster.x, caster.y, cx, cy)
    {
        send_to_player(
            caster,
            &json!({"op":"skill_res","s":skill_id,"ok":0,"n":0,"why":"range"}),
        );
        return;
    }
    let mut observer_fx = Vec::new();
    let (px, py, p_sp_pow, downed) = match room.players.get_mut(player_id) {
        Some(p) => {
            if actions_blocked(p, now_ms) {
                return;
            }
            // Kiểm tra hồi chiêu và Linh Lực / Thần Thức trước khi thi triển
            let ready_at = p.skill_ready_at.get(&skill_id).copied().unwrap_or(0);
            let not_ready =
                now_ms < ready_at || now_ms < p.skill_ready_at.get("_spell").copied().unwrap_or(0);
            let (mp_cost, sp_cost, discounted) =
                passives::spell_cost(state, p, mp_cost, sp_cost, now_ms);
            let lacking = p.mp + 0.001 < mp_cost || p.sp + 0.001 < sp_cost;
            if not_ready || lacking {
                send_to_player(
                    p,
                    &json!({
                        "op": "skill_res",
                        "s": skill_id,
                        "ok": 0,
                        "n": 0,
                        "why": if not_ready { "cd" } else { "mp" }
                    }),
                );
                return;
            }
            p.skill_ready_at.insert(
                skill_id.clone(),
                now_ms + (cooldown_s * 1000.0 * SKILL_CD_GRACE) as i64,
            );
            p.skill_ready_at.insert("_spell".into(), now_ms + 1200);
            p.meditating = false;
            p.last_combat_ms = now_ms;
            p.mp = (p.mp - mp_cost).max(0.0);
            p.sp = (p.sp - sp_cost).max(0.0);
            passives::record_spell(p, now_ms, discounted, &mut observer_fx);
            send_to_player(
                p,
                &json!({
                    "op": "you",
                    "mp": p.mp.round() as i32,
                    "sp": p.sp.round() as i32
                }),
            );
            (p.x, p.y, p.skill_power, p.downed)
        }
        None => return,
    };
    passives::fanout(&room, std::mem::take(&mut observer_fx));

    if downed {
        return;
    }

    // Broadcast skill cast VFX to everyone in room
    broadcast_room(
        &room,
        &json!({
            "op": "act",
            "id": player_id,
            "k": skill_id,
            "hx": cx,
            "hy": cy,
            "targetId": target_id
        }),
    );

    if is_support {
        let def = skill_def.unwrap();
        let delay = if def["thanhChu"].is_object() || def["thanhAn"].is_object() {
            number(def, "hitDelay").max(number(def, "delay"))
        } else {
            0.0
        };
        let hits = if delay > 0.0 {
            enqueue(
                &mut room,
                player_id,
                json!({"kind":"support","def":def,"x":cx,"y":cy,"nextAt":now_ms+(delay*1000.0) as i64}),
            );
            1
        } else {
            apply_support(state, &mut room, player_id, def, cx, cy, now_ms)
        };
        if let Some(p) = room.players.get(player_id) {
            send_to_player(p, &json!({"op":"skill_res","s":skill_id,"ok":1,"n":hits}));
        }
        return;
    }

    if is_nhap_dinh || is_bien_hinh {
        if let Some(p) = room.players.get_mut(player_id) {
            send_to_player(
                p,
                &json!({
                    "op": "skill_res",
                    "s": skill_id,
                    "ok": 1,
                    "n": 1
                }),
            );
            if is_bien_hinh {
                let form = skill_def
                    .and_then(|d| d.get("bienHinh"))
                    .unwrap_or(&Value::Null);
                let guard = (p.bp_max * number(form, "giap")).round();
                put_status(
                    p,
                    "form",
                    json!({"id":skill_id,"until":now_ms+(number(form,"time")*1000.0) as i64,
                    "guard":guard,"guardMax":guard,"speed":number(form,"speed"),"minAttack":number(form,"minAttack"),"lifesteal":form["lifesteal"]}),
                    now_ms,
                );
            } else if is_nhap_dinh {
                let duration = skill_def
                    .and_then(|d| d.get("nhapDinh"))
                    .map(|d| number(d, "time"))
                    .unwrap_or(0.0);
                put_status(
                    p,
                    "nhapDinh",
                    json!({"until":now_ms+(duration*1000.0) as i64,"absorbed":0.0,"skillId":skill_id}),
                    now_ms,
                );
            }
        }
        if is_nhap_dinh {
            let duration = skill_def
                .and_then(|d| d.get("nhapDinh"))
                .map(|d| number(d, "time"))
                .unwrap_or(0.0);
            enqueue(
                &mut room,
                player_id,
                json!({"kind":"nhap_release","def":skill_def,"power":p_sp_pow,
                "x":px,"y":py,"nextAt":now_ms+(duration*1000.0) as i64}),
            );
        }
        return;
    }

    let cast_effect = match (skill_def, room.players.get_mut(player_id)) {
        (Some(def), Some(p)) => passives::fire_effect(state, p, def, &mut observer_fx),
        _ => Value::Null,
    };
    passives::fanout(&room, observer_fx);
    if let Some(def) = skill_def.filter(|d| d["shape"] == "bolt") {
        let mut bolt_def = def.clone();
        bolt_def["effect"] = cast_effect;
        let count = enqueue_skill_bolts(
            state,
            &mut room,
            player_id,
            &bolt_def,
            cx,
            cy,
            target_id.as_deref(),
            (p_sp_pow * coef).round().max(1.0),
            p_sp_pow,
            now_ms,
        );
        if let Some(p) = room.players.get(player_id) {
            send_to_player(p, &json!({"op":"skill_res","s":skill_id,"ok":1,"n":count}));
        }
        return;
    }

    let maximum = skill_def
        .and_then(|d| d.get("maxTargets"))
        .and_then(Value::as_u64)
        .unwrap_or(u64::MAX) as usize;
    let mut targets = targets_in_radius(
        state,
        &room,
        player_id,
        cx,
        cy,
        blast_r.max(0.0),
        maximum,
        now_ms,
    );
    if let Some(target) = target_id.as_ref() {
        if !targets.contains(target) && target_position(&room, target).is_some() {
            targets.insert(0, target.clone());
            targets.truncate(maximum);
        }
    }
    let raw_dmg = (p_sp_pow * coef).round().max(1.0);
    let effect = cast_effect;
    let delay = skill_def
        .and_then(|d| d.get("hitDelay").or_else(|| d.get("delay")))
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
        .max(0.0);
    let hit_count = targets.len();
    if delay > 0.0 {
        enqueue(
            &mut room,
            player_id,
            json!({"kind":"impact","x":cx,"y":cy,"radius":blast_r.max(0.0),"maxTargets":maximum,
            "damage":raw_dmg,"effect":effect,"power":p_sp_pow,"nextAt":now_ms+(delay*1000.0) as i64}),
        );
    } else {
        for target in targets {
            hit_target(
                state, &mut room, player_id, &target, raw_dmg, &effect, p_sp_pow, now_ms,
            )
            .await;
        }
    }

    if let Some(p) = room.players.get(player_id) {
        send_to_player(
            p,
            &json!({
                "op": "skill_res",
                "s": skill_id,
                "ok": if hit_count > 0 { 1 } else { 0 },
                "n": hit_count
            }),
        );
    }
}

pub fn skill_is_learned(save: &Value, game_data: &Value, skill_id: &str) -> bool {
    if save
        .get("learnedSkills")
        .and_then(Value::as_array)
        .map(|a| a.iter().any(|s| s.as_str() == Some(skill_id)))
        .unwrap_or(false)
    {
        return true;
    }
    if skill_id == "loi_chuong"
        && crate::systems::cultivation::book_is_learned(save, "bi_tich_loi_chuong")
    {
        return true;
    }
    game_data
        .get("Skills_DEFS")
        .and_then(|d| d.get(skill_id))
        .map(|def| {
            ["book", "legacyBook"].iter().any(|key| {
                def[*key]
                    .as_str()
                    .is_some_and(|book| crate::systems::cultivation::book_is_learned(save, book))
            })
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod audit_tests {
    use super::*;
    use crate::state::test_support;

    async fn fixture() -> (Arc<AppState>, Arc<tokio::sync::RwLock<MapRoom>>, String) {
        let state = test_support::state();
        let room = state.get_or_create_room("thanh_truc_lam", 1);
        let enemy_id = {
            let mut locked = room.write().await;
            let (enemy_id, enemy) = locked.enemies.iter_mut().next().expect("fixture enemy");
            enemy.hp = 100_000.0;
            enemy.hp_max = 100_000.0;
            let (enemy_id, x, y) = (enemy_id.clone(), enemy.x, enemy.y);
            let mut player = test_support::player(&state);
            player.x = x;
            player.y = y;
            player.map_id = "thanh_truc_lam".into();
            enroll_combat_player(&state, &player);
            locked.players.insert(player.id.clone(), player);
            enemy_id
        };
        (state, room, enemy_id)
    }

    fn received(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
        let mut packets = Vec::new();
        while let Ok(packet) = rx.try_recv() {
            packets.push(serde_json::from_str(&packet).unwrap());
        }
        packets
    }

    #[tokio::test]
    async fn lethal_monster_hit_rolls_back_room_rewards_and_packets_then_retries_once() {
        let (state, arc, enemy_id) = fixture().await;
        let mut room = arc.write().await;
        let (tx, mut own) = tokio::sync::mpsc::unbounded_channel();
        let (tx_observer, mut observer) = tokio::sync::mpsc::unbounded_channel();
        let mut watching = test_support::player(&state);
        watching.id = "observer".into();
        watching.user_id = "observer".into();
        watching.tx = tx_observer;
        enroll_combat_player(&state, &watching);
        room.players.insert(watching.id.clone(), watching);
        let killer = room.players.get_mut("test-player").unwrap();
        killer.tx = tx;
        killer.hp = 50.0;
        killer.mp = 50.0;
        killer.save["realm"] = json!("truc_co_1");
        killer.save["stage"] = json!(5);
        killer.save["flags"]["bi_dong_chon"] = json!(["moc_sinh"]);
        killer.save["flags"]["linhNgo"]["bi_tich_moc_sinh"] = json!(1);
        state.transact_player_state(killer, |_| (json!({"ok":true}), true)).unwrap();
        let original = killer.persisted_save();
        let sequence = killer.state_q;
        let enemy_before = room.enemies[&enemy_id].clone();
        test_support::fail_writes(&state, true);
        assert!(!apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None).await);
        assert_eq!(room.enemies[&enemy_id].hp, enemy_before.hp);
        assert_eq!(room.enemies[&enemy_id].dead, enemy_before.dead);
        assert_eq!(room.enemies[&enemy_id].respawn_at_ms, enemy_before.respawn_at_ms);
        assert!(room.loot.is_empty());
        assert_eq!(room.players["test-player"].persisted_save(), original);
        assert_eq!(room.players["test-player"].state_q, sequence);
        assert!(received(&mut own).is_empty());
        assert!(received(&mut observer).is_empty());
        assert_eq!(test_support::restart(&state).accounts.get("test-player").unwrap().save, original);

        test_support::fail_writes(&state, false);
        assert!(apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None).await);
        assert!(room.enemies[&enemy_id].dead);
        assert_eq!(room.loot.len(), 1);
        assert_eq!(room.players["test-player"].save["totalKills"].as_i64().unwrap_or(0), original["totalKills"].as_i64().unwrap_or(0)+1);
        assert_eq!(room.players["test-player"].state_q, sequence+1);
        let committed = room.players["test-player"].persisted_save();
        assert_eq!(test_support::restart(&state).accounts.get("test-player").unwrap().save, committed);
        for packets in [received(&mut own), received(&mut observer)] {
            assert_eq!(packets.iter().filter(|p| p["op"] == "kill").count(), 1);
            assert_eq!(packets.iter().filter(|p| p["op"] == "loot").count(), 1);
        }
        assert!(!apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None).await);
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert!(received(&mut own).is_empty());
        assert!(received(&mut observer).is_empty());
        assert!(!room.social_runtime.contains_key(COMBAT_STAGED));
    }

    #[tokio::test]
    async fn attack_and_skill_costs_cooldowns_and_success_wait_for_the_reward_commit() {
        for skill in [false, true] {
            let (state, room, enemy) = fixture().await;
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let before = {
                let mut r = room.write().await;
                r.enemies.get_mut(&enemy).unwrap().hp = 1.0;
                let p = r.players.get_mut("test-player").unwrap();
                p.tx = tx;
                p.save["learnedSkills"] = json!(["loi_chuong"]);
                state.transact_player_state(p, |_| (json!({"ok":true}), true)).unwrap();
                p.persisted_save()
            };
            let request = json!({"skillId":"loi_chuong","targetId":enemy});
            test_support::fail_writes(&state, true);
            if skill { handle_skill(&state, &room, "test-player", &request).await; }
            else { handle_attack(&state, &room, "test-player", &request).await; }
            {
                let r = room.read().await;
                assert_eq!(r.players["test-player"].persisted_save(), before);
                assert!(!r.enemies[&enemy].dead);
                assert_eq!(r.enemies[&enemy].hp, 1.0);
                assert!(r.loot.is_empty());
            }
            assert!(received(&mut rx).is_empty());
            test_support::fail_writes(&state, false);
            if skill { handle_skill(&state, &room, "test-player", &request).await; }
            else { handle_attack(&state, &room, "test-player", &request).await; }
            let r = room.read().await;
            assert!(r.enemies[&enemy].dead);
            assert!(r.players["test-player"].skill_ready_at.contains_key(if skill {"loi_chuong"} else {"_attack"}));
            assert_eq!(r.players["test-player"].mp, if skill {86.0} else {100.0});
            assert_eq!(test_support::restart(&state).accounts.get("test-player").unwrap().save, r.players["test-player"].persisted_save());
            let packets = received(&mut rx);
            assert_eq!(packets.iter().filter(|p| p["op"] == "kill").count(), 1);
            assert!(packets.iter().any(|p| p["op"] == "act"));
        }
    }

    #[tokio::test]
    async fn failed_world_tick_keeps_fractional_meditation_and_vitals_retryable() {
        let state = test_support::state();
        state.config.write().await.rates.exp_meditate_multiplier = 0.125;
        let room = state.get_or_create_room("tan_vien", 1);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let before = {
            let mut r = room.write().await;
            r.enemies.clear();
            r.snap_sq = 20;
            let mut p = test_support::player(&state);
            p.tx = tx;
            p.save["realm"] = json!("luyen_khi_1");
            p.save["exp"] = json!(10);
            p.hp = 30.0;
            p.mp = 30.0;
            p.sp = 30.0;
            p.bp = 10.0;
            p.meditating = true;
            enroll_combat_player(&state, &p);
            state.transact_player_state(&mut p, |_| (json!({"ok":true}), true)).unwrap();
            let before = p.persisted_save();
            r.players.insert(p.id.clone(), p);
            before
        };
        test_support::fail_writes(&state, true);
        tick_world(&state).await;
        {
            let r = room.read().await;
            assert_eq!(r.snap_sq, 20);
            assert_eq!(r.players["test-player"].persisted_save(), before);
        }
        assert!(received(&mut rx).is_empty());
        test_support::fail_writes(&state, false);
        tick_world(&state).await;
        let committed = {
            let r = room.read().await;
            assert_eq!(r.snap_sq, 21);
            let p = &r.players["test-player"];
            assert_eq!(p.save["exp"], 10);
            assert_eq!(p.save["_meditateExpCarry"], 0.5);
            assert!((p.hp-30.4).abs()<0.001);
            assert!((p.mp-30.6).abs()<0.001);
            assert!((p.sp-30.3).abs()<0.001);
            assert!((p.bp-11.8).abs()<0.001);
            p.persisted_save()
        };
        assert_eq!(test_support::restart(&state).accounts.get("test-player").unwrap().save, committed);
        let packets = received(&mut rx);
        assert_eq!(packets.iter().filter(|p| p["op"] == "snap2").count(), 1);
        room.write().await.snap_sq = 40;
        tick_world(&state).await;
        let r = room.read().await;
        assert_eq!(r.players["test-player"].save["exp"], 11);
        assert!(r.players["test-player"].save.get("_meditateExpCarry").is_none());
        assert_eq!(test_support::restart(&state).accounts.get("test-player").unwrap().save, r.players["test-player"].persisted_save());
    }

    #[test]
    fn economy_arithmetic_never_wraps_or_accepts_zero_removal() {
        let mut save = json!({"bag":{"ore":u32::MAX},"stones":i64::MAX,"exp":i64::MAX});
        add_bag_item(&mut save, "ore", 10);
        assert_eq!(bag_item_count(&save, "ore"), u32::MAX);
        assert!(!remove_bag_item(&mut save, "missing", 0));
        assert_eq!(add_stones(&mut save, 10), i64::MAX);
        assert_eq!(add_exp(&mut save, 10), i64::MAX);
    }

    #[test]
    fn full_snapshot_serialization_reuses_room_payload_and_keeps_each_player_epoch() {
        let player_snapshots = vec![json!({"id":"a","x":12,"y":24})];
        let enemy_snapshots = vec![json!({"id":"e1","hp":80})];
        let players_json = serde_json::to_string(&player_snapshots).unwrap();
        let enemies_json = serde_json::to_string(&enemy_snapshots).unwrap();

        let first: Value = serde_json::from_str(&full_snapshot_packet(
            7,
            3,
            12_345,
            &players_json,
            &enemies_json,
        ))
        .unwrap();
        let second: Value = serde_json::from_str(&full_snapshot_packet(
            7,
            4,
            12_345,
            &players_json,
            &enemies_json,
        ))
        .unwrap();

        assert_eq!(first["op"], "snap2");
        assert_eq!(first["full"], true);
        assert_eq!(first["sq"], 7);
        assert_eq!(first["ep"], 3);
        assert_eq!(second["ep"], 4);
        assert_eq!(first["t"], 12_345);
        assert_eq!(first["pf"], json!([{"id":"a","x":12,"y":24}]));
        assert_eq!(first["ef"], json!([{"id":"e1","hp":80}]));
        assert_eq!(second["pf"], first["pf"]);
        assert_eq!(second["ef"], first["ef"]);
    }

    #[test]
    fn configured_drop_rates_cover_fractional_and_extra_rolls_without_rng_flakiness() {
        assert_eq!(scaled_loot_quantity(0.0, 0.0), 0);
        assert_eq!(scaled_loot_quantity(0.25, 0.249), 1);
        assert_eq!(scaled_loot_quantity(0.25, 0.25), 0);
        assert_eq!(scaled_loot_quantity(1.0, 0.0), 1);
        assert_eq!(scaled_loot_quantity(1.0, 0.999), 1);
        assert_eq!(scaled_loot_quantity(1.75, 0.5), 2);
        assert_eq!(scaled_loot_quantity(1.75, 0.9), 1);
        assert_eq!(scaled_loot_quantity(2.0, 0.999), 2);
        assert_eq!(scaled_loot_quantity(1000.0, 0.0), 1000);
        assert_eq!(scaled_loot_quantity(f64::NAN, 0.0), 0);
    }

    #[tokio::test]
    async fn configured_drop_multiplier_controls_actual_kill_loot_and_keeps_ownership() {
        for (multiplier, expected) in [(0.0, 0), (1.0, 1), (2.0, 2)] {
            let (state, room, enemy_id) = fixture().await;
            state.config.write().await.rates.item_drop_chance_multiplier = multiplier;
            let mut room = room.write().await;
            let expected_item = choose_loot_for_enemy(
                &room.enemies[&enemy_id].enemy_type,
                room.enemies[&enemy_id].is_boss,
            );
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None)
                .await;
            assert!(room.enemies[&enemy_id].dead);
            assert_eq!(
                room.loot.values().map(|loot| loot.qty).sum::<u32>(),
                expected
            );
            assert!(
                room.loot.len() <= 1,
                "Extra rolls should use one stack, not extra entities"
            );
            for loot in room.loot.values() {
                assert_eq!(loot.owner_id.as_deref(), Some("test-player"));
                assert_eq!(loot.item_id, expected_item);
                assert!(loot.expires_at_ms > AppState::now_ms());
            }
        }
    }

    #[tokio::test]
    async fn configured_meditation_multiplier_changes_actual_tick_reward_and_retains_fractions() {
        for (multiplier, expected) in [(0.0, 0), (1.0, 4), (2.0, 8)] {
            let state = test_support::state();
            state.config.write().await.rates.exp_meditate_multiplier = multiplier;
            let room = state.get_or_create_room("tan_vien", 1);
            {
                let mut room = room.write().await;
                room.enemies.clear();
                room.snap_sq = 20;
                let mut player = test_support::player(&state);
                player.save["realm"] = json!("luyen_khi_1");
                player.save["exp"] = json!(10);
                player.meditating = true;
                enroll_combat_player(&state, &player);
                room.players.insert(player.id.clone(), player);
            }
            tick_world(&state).await;
            assert_eq!(
                room.read().await.players["test-player"].save["exp"],
                10 + expected
            );
        }
        let state = test_support::state();
        state.config.write().await.rates.exp_meditate_multiplier = 0.125;
        let room = state.get_or_create_room("tan_vien", 1);
        {
            let mut room = room.write().await;
            room.enemies.clear();
            room.snap_sq = 20;
            let mut player = test_support::player(&state);
            player.save["realm"] = json!("luyen_khi_1");
            player.save["exp"] = json!(0);
            player.meditating = true;
            enroll_combat_player(&state, &player);
            room.players.insert(player.id.clone(), player);
        }
        tick_world(&state).await;
        assert_eq!(room.read().await.players["test-player"].save["exp"], 0);
        assert_eq!(
            room.read().await.players["test-player"].persisted_save()["_meditateExpCarry"],
            0.5
        );
        room.write().await.snap_sq = 40;
        tick_world(&state).await;
        let room = room.read().await;
        assert_eq!(room.players["test-player"].save["exp"], 1);
        assert!(room.players["test-player"]
            .save
            .get("_meditateExpCarry")
            .is_none());
    }

    #[tokio::test]
    async fn territory_kill_exp_uses_room_grade_and_combines_configured_rate_once() {
        for (map, khu, expected) in [
            ("phong_dia", 1, 25),
            ("phong_dia", 4, 25),
            ("phong_dia", 5, 19),
            ("phong_dia", 16, 19),
            ("phong_dia", 17, 13),
            ("phong_dia", 40, 13),
            ("phong_dia", 0, 13),
            ("phong_dia", 41, 13),
            ("tan_vien", 1, 13),
        ] {
            let (state, room, enemy_id) = fixture().await;
            state.config.write().await.rates.exp_kill_multiplier = 1.25;
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut room = room.write().await;
            room.map_id = map.into();
            room.khu = khu;
            room.enemies.get_mut(&enemy_id).unwrap().exp = 10;
            let player = room.players.get_mut("test-player").unwrap();
            player.map_id = if map == "phong_dia" {
                "tan_vien"
            } else {
                "phong_dia"
            }
            .into();
            player.khu = if khu <= 4 { 40 } else { 1 };
            player.save["exp"] = json!(100);
            player.save["stones"] = json!(0);
            player.tx = tx;
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None)
                .await;
            let player = &room.players["test-player"];
            assert_eq!(
                player.persisted_save()["exp"],
                100 + expected,
                "{map}:{khu}"
            );
            assert_eq!(
                player.save["stones"], 3,
                "territory does not invent a stone multiplier"
            );
            let mut kill = None;
            while let Ok(raw) = rx.try_recv() {
                let packet: Value = serde_json::from_str(&raw).unwrap();
                if packet["op"] == "kill" {
                    kill = Some(packet);
                }
            }
            assert_eq!(
                kill.unwrap()["exp"],
                expected,
                "published XP matches the award"
            );
        }
    }

    #[test]
    fn territory_meditation_caps_server_rate_before_grade_and_rejects_nonfinite_rates() {
        let mut save = json!({"exp":0});
        assert_eq!(award_meditation_exp(&mut save, 1000.0, 2.0), 8000);
        assert_eq!(award_meditation_exp(&mut save, 2000.0, 1.5), 6000);
        let before = save.clone();
        for rate in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(award_meditation_exp(&mut save, rate, 2.0), 0);
            assert_eq!(save, before);
        }
        assert_eq!(award_meditation_exp(&mut save, 1.0, f64::NAN), 0);
        assert_eq!(save, before);
    }

    #[tokio::test]
    async fn territory_meditation_exp_uses_room_grade_and_preserves_fractional_carry() {
        for (map, khu, expected) in [
            ("phong_dia", 1, 4),
            ("phong_dia", 4, 4),
            ("phong_dia", 5, 3),
            ("phong_dia", 16, 3),
            ("phong_dia", 17, 2),
            ("phong_dia", 40, 2),
            ("phong_dia", 0, 2),
            ("phong_dia", 41, 2),
            ("tan_vien", 1, 2),
        ] {
            let state = test_support::state();
            state.config.write().await.rates.exp_meditate_multiplier = 0.5;
            let room = state.get_or_create_room(map, khu);
            {
                let mut room = room.write().await;
                room.enemies.clear();
                room.snap_sq = 20;
                let mut player = test_support::player(&state);
                player.map_id = if map == "phong_dia" {
                    "tan_vien"
                } else {
                    "phong_dia"
                }
                .into();
                player.khu = if khu <= 4 { 40 } else { 1 };
                player.save["realm"] = json!("luyen_khi_1");
                player.save["exp"] = json!(10);
                player.meditating = true;
                enroll_combat_player(&state, &player);
                room.players.insert(player.id.clone(), player);
            }
            tick_world(&state).await;
            assert_eq!(
                room.read().await.players["test-player"].save["exp"],
                10 + expected,
                "{map}:{khu}"
            );
        }
        let state = test_support::state();
        state.config.write().await.rates.exp_meditate_multiplier = 0.125;
        let room = state.get_or_create_room("phong_dia", 5);
        {
            let mut room = room.write().await;
            room.enemies.clear();
            room.snap_sq = 20;
            let mut player = test_support::player(&state);
            player.map_id = "phong_dia".into();
            player.khu = 5;
            player.save["realm"] = json!("luyen_khi_1");
            player.save["exp"] = json!(0);
            player.meditating = true;
            enroll_combat_player(&state, &player);
            room.players.insert(player.id.clone(), player);
        }
        tick_world(&state).await;
        assert_eq!(
            room.read().await.players["test-player"].persisted_save()["_meditateExpCarry"],
            0.75
        );
        room.write().await.snap_sq = 40;
        tick_world(&state).await;
        let room = room.read().await;
        assert_eq!(room.players["test-player"].save["exp"], 1);
        assert_eq!(
            room.players["test-player"].persisted_save()["_meditateExpCarry"],
            0.5
        );
    }

    #[tokio::test]
    async fn tournament_spectator_cannot_attack_or_cast_and_spends_nothing() {
        let (state, room, enemy) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.skill_ready_at
                .insert("_tournament_spectator".into(), i64::MAX);
        }
        let before = {
            let r = room.read().await;
            let p = &r.players["test-player"];
            (p.hp, p.mp, p.sp, p.save.clone(), p.skill_ready_at.clone())
        };
        handle_attack(&state, &room, "test-player", &json!({"targetId":enemy})).await;
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":enemy}),
        )
        .await;
        let r = room.read().await;
        let p = &r.players["test-player"];
        assert_eq!(r.enemies[&enemy].hp, 100_000.0);
        assert_eq!(
            (p.hp, p.mp, p.sp, p.save.clone(), p.skill_ready_at.clone()),
            before
        );
        assert!(r.combat_effects.is_empty());
        assert!(movement_multiplier(p, AppState::now_ms()) > 0.0);
    }

    #[tokio::test]
    async fn explicit_basic_target_obeys_distance_and_attack_cooldown() {
        let (state, room, enemy) = fixture().await;
        {
            let mut locked = room.write().await;
            locked.players.get_mut("test-player").unwrap().x += 1000.0;
        }
        handle_attack(&state, &room, "test-player", &json!({"targetId":enemy})).await;
        assert_eq!(room.read().await.enemies[&enemy].hp, 100_000.0);
        {
            let mut locked = room.write().await;
            let x = locked.enemies[&enemy].x;
            let p = locked.players.get_mut("test-player").unwrap();
            p.x = x;
            p.skill_ready_at.clear();
        }
        handle_attack(&state, &room, "test-player", &json!({"targetId":enemy})).await;
        let after = room.read().await.enemies[&enemy].hp;
        assert!(after < 100_000.0);
        handle_attack(&state, &room, "test-player", &json!({"targetId":enemy})).await;
        assert_eq!(room.read().await.enemies[&enemy].hp, after);
    }

    #[tokio::test]
    async fn unlearned_unknown_and_distant_skills_do_no_damage() {
        let (state, room, enemy) = fixture().await;
        for skill in ["not_a_skill", "hoa_cau"] {
            handle_skill(
                &state,
                &room,
                "test-player",
                &json!({"skillId":skill,"targetId":enemy}),
            )
            .await;
        }
        assert_eq!(room.read().await.players["test-player"].mp, 100.0);
        {
            let mut locked = room.write().await;
            locked.players.get_mut("test-player").unwrap().x += 1000.0;
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":enemy}),
        )
        .await;
        assert_eq!(room.read().await.enemies[&enemy].hp, 100_000.0);
    }

    #[tokio::test]
    async fn canonical_learned_book_authorizes_actual_skill_cast_without_legacy_fields() {
        let (state, room, enemy) = fixture().await;
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut("test-player").unwrap();
            p.save["learnedSkills"] = json!([]);
            p.save["flags"] = json!({"linhNgo":{"bi_tich_hoa_cau":1}});
            assert!(skill_is_learned(&p.save, &state.game_data, "hoa_cau"));
            assert!(!skill_is_learned(&p.save, &state.game_data, "phong_nhan"));
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"hoa_cau","targetId":enemy}),
        )
        .await;
        let mut locked = room.write().await;
        assert_eq!(locked.players["test-player"].mp, 86.0);
        assert_eq!(locked.players["test-player"].sp, 96.0);
        assert!(locked.players["test-player"]
            .skill_ready_at
            .get("hoa_cau")
            .is_some_and(|at| *at > AppState::now_ms()));
        assert!(!locked.combat_effects.is_empty());
        let fired_at = locked
            .combat_effects
            .values()
            .find(|fx| fx["kind"] == "skill_bolt")
            .unwrap()["lastAt"]
            .as_i64()
            .unwrap();
        tick_effects(&state, &mut locked, fired_at + 100).await;
        assert!(locked.enemies[&enemy].hp < 100_000.0);
    }

    #[tokio::test]
    async fn default_thunder_skill_has_cost_and_real_cooldown() {
        let (state, room, enemy) = fixture().await;
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":enemy}),
        )
        .await;
        let after = room.read().await.enemies[&enemy].hp;
        assert!(after < 100_000.0);
        assert_eq!(room.read().await.players["test-player"].mp, 86.0);
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":enemy}),
        )
        .await;
        assert_eq!(room.read().await.enemies[&enemy].hp, after);
        assert_eq!(room.read().await.players["test-player"].mp, 86.0);
    }

    #[tokio::test]
    async fn duel_skill_damages_player_and_invalid_targets_never_spend_resources() {
        let (state, room, enemy) = fixture().await;
        {
            let mut r = room.write().await;
            let mut opponent = r.players["test-player"].clone();
            opponent.id = "opponent".into();
            opponent.user_id = "opponent".into();
            opponent.bp = 0.0;
            opponent.hp = 1000.0;
            opponent.duel_target_id = Some("test-player".into());
            opponent
                .skill_ready_at
                .insert("_duel".into(), AppState::now_ms() + 60000);
            enroll_combat_player(&state, &opponent);
            r.players.insert(opponent.id.clone(), opponent);
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":"opponent"}),
        )
        .await;
        assert_eq!(room.read().await.players["test-player"].mp, 100.0);
        assert_eq!(room.read().await.players["opponent"].hp, 1000.0);
        {
            let mut r = room.write().await;
            r.enemies.remove(&enemy);
            let p = r.players.get_mut("test-player").unwrap();
            p.duel_target_id = Some("opponent".into());
            p.skill_ready_at
                .insert("_duel".into(), AppState::now_ms() + 60000);
            p.skill_power = 10.0;
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":"opponent"}),
        )
        .await;
        let after = room.read().await.players["opponent"].hp;
        assert_eq!(after, 945.0);
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":"opponent"}),
        )
        .await;
        assert_eq!(room.read().await.players["opponent"].hp, after);
        assert_eq!(room.read().await.players["test-player"].mp, 86.0);
    }

    #[tokio::test]
    async fn self_shield_and_heal_do_not_damage_nearby_enemies_or_charge_when_full() {
        let (state, room, enemy) = fixture().await;
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.save["learnedSkills"] = json!(["kim_chung_trao", "su_tu_hong"]);
            p.sp = 100.0;
            p.save["realm"] = json!("luyen_khi_1");
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"su_tu_hong"}),
        )
        .await;
        assert_eq!(room.read().await.players["test-player"].mp, 100.0);
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"kim_chung_trao"}),
        )
        .await;
        {
            let r = room.read().await;
            assert_eq!(
                r.players["test-player"].save["svTalismanStatus"]["shield"]["hp"],
                12.0
            );
            assert_eq!(r.players["test-player"].mp, 84.0);
            assert_eq!(r.enemies[&enemy].hp, 100_000.0);
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"kim_chung_trao"}),
        )
        .await;
        assert_eq!(room.read().await.players["test-player"].mp, 84.0);
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.hp = 10.0;
            p.skill_ready_at.clear();
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"su_tu_hong"}),
        )
        .await;
        assert_eq!(room.read().await.players["test-player"].hp, 26.0);
        assert_eq!(room.read().await.players["test-player"].mp, 66.0);
        assert_eq!(room.read().await.enemies[&enemy].hp, 100_000.0);
    }
}

pub(crate) async fn apply_damage_to_enemy(
    state: &Arc<AppState>,
    room: &mut MapRoom,
    attacker_id: &str,
    enemy_id: &str,
    dmg: f64,
    skill_id: Option<&str>,
) -> bool {
    let now_ms = AppState::now_ms();
    if !dmg.is_finite() || dmg < 0.0 {
        return false;
    }
    if !room.social_runtime.contains_key(COMBAT_STAGED) && !flush_pending_combat(state, room) {
        return false;
    }
    if crate::systems::social_activities::hit_activity_enemy(
        state,
        room,
        attacker_id,
        enemy_id,
        dmg,
        now_ms,
    ) {
        return true;
    }
    if crate::systems::social_competitions::hit_convoy(
        state,
        room,
        attacker_id,
        enemy_id,
        dmg,
        now_ms,
    ) {
        return true;
    }
    if crate::systems::social_competitions::hit_territory_beacon(
        state,
        room,
        attacker_id,
        enemy_id,
        dmg,
        now_ms,
    ) {
        return true;
    }
    if !room.enemies.get(enemy_id).is_some_and(|e| !e.dead)
        || !room.players.contains_key(attacker_id)
    {
        return false;
    }
    if room.social_runtime.contains_key(COMBAT_STAGED) {
        damage_enemy_uncommitted(state, room, attacker_id, enemy_id, dmg, skill_id, now_ms).await;
        return true;
    }
    let mut draft = CombatDraft::new(room);
    damage_enemy_uncommitted(
        state,
        &mut draft.room,
        attacker_id,
        enemy_id,
        dmg,
        skill_id,
        now_ms,
    )
    .await;
    draft.publish(state, room, "monster.hit")
}

async fn damage_enemy_uncommitted(
    state: &Arc<AppState>,
    room: &mut MapRoom,
    attacker_id: &str,
    enemy_id: &str,
    dmg: f64,
    skill_id: Option<&str>,
    now_ms: i64,
) {
    let mut killed_info: Option<(String, String, f64, f64, i64, bool)> = None;

    if let Some(e) = room.enemies.get_mut(enemy_id) {
        if e.dead {
            return;
        }
        e.hp = (e.hp - dmg).max(0.0);
        e.aggro_target = Some(attacker_id.to_string());

        if e.hp <= 0.0 {
            e.dead = true;
            e.state = "dead".to_string();
            e.aggro_target = None;
            let respawn_sec = if e.respawn_sec > 0 {
                e.respawn_sec
            } else if e.is_boss {
                60
            } else {
                10
            };
            e.respawn_at_ms = now_ms + respawn_sec * 1000;
            killed_info = Some((
                e.id.clone(),
                e.enemy_type.clone(),
                e.x,
                e.y,
                e.exp,
                e.is_boss,
            ));
        }
    }
    if let Some(eff) = skill_id
        .and_then(|sid| state.game_data.get("Skills_DEFS").and_then(|d| d.get(sid)))
        .and_then(|d| d.get("effect"))
    {
        let power = room
            .players
            .get(attacker_id)
            .map(|p| p.skill_power)
            .unwrap_or(0.0);
        apply_status_with_passives(state, room, attacker_id, enemy_id, eff, power, now_ms);
    }

    broadcast_room(
        room,
        &json!({
            "op": "hit",
            "id": enemy_id,
            "dmg": dmg.round() as i32,
            "by": attacker_id
        }),
    );

    if let Some((eid, etype, ex, ey, base_exp, is_boss)) = killed_info {
        let cfg = state.config.read().await;
        // Public Phong Địa grades multiply ambient cultivation in this room.
        // Fixed quest/mail rewards deliberately do not pass through this path.
        let territory_multiplier =
            crate::systems::social_competitions::territory_exp_multiplier(&room.map_id, room.khu);
        let exp_gain = ((base_exp as f64) * cfg.rates.exp_kill_multiplier * territory_multiplier)
            .round()
            .max(1.0) as i64;
        let stones_gain = (((base_exp / 3).max(2) as f64) * cfg.rates.stones_drop_multiplier)
            .round()
            .max(1.0) as i64;
        let loot_qty = scaled_loot_quantity(cfg.rates.item_drop_chance_multiplier, rand::random());
        drop(cfg);

        broadcast_room(
            room,
            &json!({
                "op": "kill",
                "id": eid,
                "by": attacker_id,
                "exp": exp_gain
            }),
        );

        // The baseline is one guaranteed drop. Whole multiples grant extra
        // rolls; a fractional multiple is the chance of one additional item.
        // Stack identical rolls into one entity, preserving normal ownership
        // and pickup rules without flooding the room with extra entities.
        if loot_qty > 0 {
            let drop_item = choose_loot_for_enemy(&etype, is_boss);
            let loot_id = state.next_loot_id();
            let gl = GroundLoot {
                id: loot_id.clone(),
                item_id: drop_item,
                qty: loot_qty,
                x: ex,
                y: ey,
                owner_id: Some(attacker_id.to_string()),
                expires_at_ms: now_ms + LOOT_EXPIRE_SECS * 1000,
            };
            room.loot.insert(loot_id, gl.clone());
            broadcast_room(room, &json!({"op":"loot","l":[gl.to_json()]}));
        }

        // Update killer's EXP, stones, kills, and quest progress
        let mut observer_fx = Vec::new();
        if let Some(p) = room.players.get_mut(attacker_id) {
            passives::on_monster_kill(state, p, now_ms, &mut observer_fx);
            crate::systems::social_activities::record_enemy_kill(state, &mut p.save, &etype);
            add_exp(&mut p.save, exp_gain);
            add_stones(&mut p.save, stones_gain);
            let total = p
                .save
                .get("totalKills")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .saturating_add(1);
            p.save["totalKills"] = json!(total);
            if p.save["flags"]["sect_nv"]["dang"]["id"].as_str() == Some("tru_yeu") {
                let nv = crate::systems::social_activities::sect_task_state(state, p);
                send_to_player(p, &json!({"op":"sect","act":"nv","nv":nv}));
            }
            let stage = p.save.get("stage").and_then(Value::as_i64).unwrap_or(0);
            if (etype == "bo_ngua" || etype == "son_chuot") && stage == 5 {
                let kills = p
                    .save
                    .get("kills")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    .saturating_add(1);
                p.save["kills"] = json!(kills);
            }
            if (etype == "bo_ngua" || etype == "son_chuot") && stage == 6 {
                let pk = p
                    .save
                    .get("patrolKills")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0)
                    + 1;
                p.save["patrolKills"] = json!(pk);
            }
            push_player_state(p, "kill", None);
        }
        passives::fanout(room, observer_fx);
    }
}

fn scaled_loot_quantity(multiplier: f64, roll: f64) -> u32 {
    if !multiplier.is_finite() || multiplier <= 0.0 {
        return 0;
    }
    let multiplier = multiplier.min(1000.0);
    multiplier.floor() as u32 + u32::from(roll < multiplier.fract())
}

/// Preserve fractional multipliers across reward intervals instead of rounding
/// a low rate down to zero forever. Carry is part of the ordinary durable save.
fn award_meditation_exp(save: &mut Value, multiplier: f64, territory_multiplier: f64) -> i64 {
    if !multiplier.is_finite()
        || multiplier <= 0.0
        || !territory_multiplier.is_finite()
        || territory_multiplier <= 0.0
    {
        return 0;
    }
    let carry = save
        .get("_meditateExpCarry")
        .and_then(Value::as_f64)
        .filter(|carry| carry.is_finite() && (0.0..1.0).contains(carry))
        .unwrap_or(0.0);
    // Cap the configurable server rate before the independent public grade;
    // a valid rate of 1000 must still receive the territory's 2x bonus.
    let total = 4.0 * multiplier.min(1000.0) * territory_multiplier.min(2.0) + carry;
    let reward = (total + 1e-9).floor() as i64;
    let remainder = (total - reward as f64).max(0.0);
    if remainder > 1e-9 {
        save["_meditateExpCarry"] = json!(remainder);
    } else if let Some(object) = save.as_object_mut() {
        object.remove("_meditateExpCarry");
    }
    if reward > 0 {
        add_exp(save, reward);
    }
    reward
}

fn choose_loot_for_enemy(etype: &str, is_boss: bool) -> String {
    if is_boss {
        return "yeu_dan_cap_3".to_string();
    }
    match etype {
        "sau_truc" | "bo_ngua" => "mang_truc".to_string(),
        "son_chuot" => "tay_ue_thao".to_string(),
        "doc_dang_yeu" => "yeu_dan_cap_1".to_string(),
        "thach_yeu" | "thach_giap_yeu" | "thach_quy" => "yeu_dan_cap_2".to_string(),
        "son_tac" | "kiep_tac" => "tu_khi_dan".to_string(),
        _ => "yeu_dan_cap_1".to_string(),
    }
}

// Hằng số rơi đồ — khớp game_data.Loot (OWNER_SECS / EXPIRE_SECS / PICK_R)
pub const LOOT_OWNER_SECS: i64 = 45;
pub const LOOT_EXPIRE_SECS: i64 = 180;
pub const LOOT_PICK_R: f64 = 40.0;
/// Enforce the full configured cooldown; the bundled client grants no early-cast grace.
const SKILL_CD_GRACE: f64 = 1.0;

// Hằng số trọng thương — khớp CONFIG.DOWNED phía client (01_core_config_and_realms.js)
pub const DOWNED_HOME_MAP: &str = "tan_vien";
pub const DOWNED_HOME_HP: f64 = 0.6;
pub const DOWNED_ONSPOT_HP: f64 = 0.35;
pub const DOWNED_MAX_REVIVES: u32 = 3;
pub const DOWNED_REVIVE_INVULN_MS: i64 = 3_000;
/// Máy chủ tự hồi sinh nếu client không gửi "revive" (client tự về làng sau 60s).
pub const DOWNED_SERVER_FALLBACK_MS: i64 = 75_000;

/// Đánh gục người chơi: gửi "down" với `left` = số lượt hồi sinh tại chỗ còn lại.
pub fn knock_down_player(p: &mut OnlinePlayer, now_ms: i64) {
    p.downed = true;
    p.downed_until_ms = now_ms + DOWNED_SERVER_FALLBACK_MS;
    p.meditating = false;
    if p.save.get(COMBAT_STATUS).is_some() {
        p.save[COMBAT_STATUS] = json!({});
    }
    if p.do_sat {
        p.do_sat = false;
        p.do_sat_until_ms = 0;
        send_to_player(p, &json!({"op":"dosat","act":"end","why":"downed"}));
    }
    crate::systems::inventory::tick_talisman_status(p, 0.0, now_ms);
    let left = DOWNED_MAX_REVIVES.saturating_sub(p.revives_used);
    send_to_player(p, &json!({ "op": "down", "left": left, "lostExp": 0 }));
}

/// Hồi sinh người chơi với tỉ lệ khí huyết `frac` và gửi "revived" (client đóng bảng Trọng Thương).
pub fn revive_player(p: &mut OnlinePlayer, frac: f64) {
    apply_revive(p, frac);
    send_revived(p);
}

pub(crate) fn apply_revive(p: &mut OnlinePlayer, frac: f64) {
    p.downed = false;
    p.downed_until_ms = 0;
    p.invuln_until_ms = AppState::now_ms() + DOWNED_REVIVE_INVULN_MS;
    p.hp = (p.hp_max * frac).max(1.0);
    p.bp = (p.bp_max * frac).max(0.0);
    p.state = "idle".to_string();
}

pub(crate) fn send_revived(p: &OnlinePlayer) {
    send_to_player(
        p,
        &json!({
            "op": "revived",
            "x": p.x.round() as i32,
            "y": p.y.round() as i32,
            "hp": p.hp.round() as i32,
            "mp": p.mp.round() as i32,
            "bp": p.bp.round() as i32,
            "ep": p.map_epoch
        }),
    );
}

pub async fn tick_world(state: &Arc<AppState>) {
    let now_ms = AppState::now_ms();
    let dt = 0.1_f64; // 10Hz
    let meditation_multiplier = state.config.read().await.rates.exp_meditate_multiplier;
    crate::systems::tournament::tick(state, now_ms).await;
    crate::systems::social_competitions::tick_ladder(state, now_ms).await;
    crate::systems::social_competitions::tick_territory(state, now_ms).await;

    let room_arcs: Vec<Arc<tokio::sync::RwLock<MapRoom>>> =
        state.rooms.iter().map(|r| r.value().clone()).collect();

    for room_arc in room_arcs {
        let mut room = room_arc.write().await;
        if !flush_pending_combat(state, &mut room) {
            continue;
        }
        crate::systems::social_competitions::tick(state, &mut room, now_ms);
        crate::systems::social_activities::tick_encounters(state, &mut room, now_ms);
        crate::systems::social_activities::tick_companions(state, &mut room, now_ms).await;
        crate::systems::formation::tick(state, &mut room, now_ms);
        crate::systems::formation::tick_effects(state, &mut room, now_ms).await;
        tick_effects(state, &mut room, now_ms).await;
        if !flush_pending_combat(state, &mut room) {
            continue;
        }
        if room.players.is_empty() {
            continue;
        }
        let mut simulation = CombatDraft::new(&room);
        {
            let mut room = &mut simulation.room;
            let cur_sq = room.snap_sq;
            crate::systems::multiplayer::tick_duels(&mut room, now_ms);

            // 1. Update players (meditation, passive regen, downed revive timer)
            let mut state_updates: Vec<String> = Vec::new();
            let mut observer_fx = Vec::new();
            // Use the authoritative room, not a client's save or a stale player map.
            let room_territory_multiplier =
                crate::systems::social_competitions::territory_exp_multiplier(
                    &room.map_id,
                    room.khu,
                );
            for (pid, p) in room.players.iter_mut() {
                tick_player_status(p, now_ms);
                if crate::systems::social_activities::tick_player(state, p, now_ms) {
                    state_updates.push(pid.clone());
                }
                if p.downed {
                    if !crate::systems::tournament::active(p)
                        && !crate::systems::social_competitions::ladder_active(p)
                        && now_ms >= p.downed_until_ms
                    {
                        revive_player(p, DOWNED_HOME_HP);
                    }
                    continue;
                }

                passives::tick_player(state, p, now_ms, &mut observer_fx);

                if p.do_sat && now_ms >= p.do_sat_until_ms {
                    p.do_sat = false;
                    send_to_player(
                        p,
                        &json!({
                            "op": "dosat",
                            "act": "end",
                            "why": "timeout"
                        }),
                    );
                }

                // Food buffs are authoritative, timed save data. Tick their regen
                // alongside meditation/passive recovery, not just on use.
                let mut vitals_changed = crate::systems::inventory::tick_food(p, state, dt, now_ms);
                vitals_changed |= crate::systems::inventory::tick_talisman_status(p, dt, now_ms);
                if p.meditating || p.state == "sit" {
                    let old_hp = p.hp;
                    let old_mp = p.mp;
                    let old_sp = p.sp;
                    let old_bp = p.bp;
                    p.hp = (p.hp + 4.0 * dt * healing_multiplier(p, now_ms)).min(p.hp_max);
                    p.mp = (p.mp + 6.0 * dt).min(p.mp_max);
                    p.sp = (p.sp + 3.0 * dt).min(p.sp_max);
                    p.bp = (p.bp + 18.0 * dt).min(p.bp_max);
                    if (p.hp - old_hp).abs() > 0.01
                        || (p.mp - old_mp).abs() > 0.01
                        || (p.sp - old_sp).abs() > 0.01
                        || (p.bp - old_bp).abs() > 0.01
                    {
                        vitals_changed = true;
                    }
                    // Award meditation EXP every 2 seconds (20 ticks)
                    if cur_sq % 20 == 0 {
                        let realm_id = p
                            .save
                            .get("realm")
                            .and_then(|v| v.as_str())
                            .unwrap_or("pham_nhan");
                        if realm_id != "pham_nhan"
                            && award_meditation_exp(
                                &mut p.save,
                                meditation_multiplier,
                                room_territory_multiplier,
                            ) > 0
                        {
                            state_updates.push(pid.clone());
                        }
                    }
                } else {
                    // Out of combat passive SP & BP shield regen
                    if p.sp < p.sp_max {
                        p.sp = (p.sp + 0.75 * dt).min(p.sp_max);
                        vitals_changed = true;
                    }
                    if now_ms - p.last_combat_ms > 3000 && p.bp < p.bp_max {
                        p.bp = (p.bp + 10.0 * dt).min(p.bp_max);
                        vitals_changed = true;
                    }
                }

                if vitals_changed && cur_sq % 5 == 0 {
                    send_to_player(
                        p,
                        &json!({
                            "op": "you",
                            "hp": p.hp.round() as i32,
                            "mp": p.mp.round() as i32,
                            "sp": p.sp.round() as i32,
                            "bp": p.bp.round() as i32
                        }),
                    );
                }
            }
            passives::fanout(&room, observer_fx);

            for pid in state_updates {
                if let Some(p) = room.players.get_mut(&pid) {
                    push_player_state(p, "meditate", None);
                }
            }

            // 2. Update enemies (respawn, DoTs, chase, attack)
            let mut newly_spawned: Vec<Value> = Vec::new();
            let mut player_hurts: Vec<(String, String, f64)> = Vec::new();
            let walls = crate::systems::formation::wall_segments(&room);
            let enemy_slow: HashMap<String, f64> = room
                .combat_effects
                .values()
                .filter(|fx| {
                    fx["kind"] == "enemy_status"
                        && fx["status"] == "slow"
                        && fx["until"].as_i64().unwrap_or(0) > now_ms
                })
                .filter_map(|fx| {
                    Some((
                        fx["targetId"].as_str()?.to_string(),
                        number(fx, "mult").clamp(0.0, 1.0),
                    ))
                })
                .collect();

            let player_positions: HashMap<String, (f64, f64, bool)> = room
                .players
                .iter()
                .map(|(id, p)| (id.clone(), (p.x, p.y, p.downed)))
                .collect();

            for (_eid, e) in room.enemies.iter_mut() {
                if e.enemy_type.starts_with("tieu_xa_") || e.enemy_type == "pd_bia" {
                    continue;
                }
                if e.dead {
                    if now_ms >= e.respawn_at_ms {
                        e.dead = false;
                        e.hp = e.hp_max;
                        e.x = e.spawn_x;
                        e.y = e.spawn_y;
                        e.state = "idle".to_string();
                        e.aggro_target = None;
                        e.burn_t = 0.0;
                        e.poison_t = 0.0;
                        e.slow_t = 0.0;
                        e.stun_t = 0.0;
                        e.wander_x = e.spawn_x;
                        e.wander_y = e.spawn_y;
                        e.next_wander_ms = now_ms + (e.wander_pause * 1000.0) as i64;
                        newly_spawned.push(e.to_snap_json());
                    }
                    continue;
                }

                // Status timers & DoTs
                if e.burn_t > 0.0 {
                    e.burn_t = (e.burn_t - dt).max(0.0);
                }
                if e.poison_t > 0.0 {
                    e.poison_t = (e.poison_t - dt).max(0.0);
                }
                if e.slow_t > 0.0 {
                    e.slow_t = (e.slow_t - dt).max(0.0);
                }
                if e.stun_t > 0.0 {
                    e.stun_t = (e.stun_t - dt).max(0.0);
                    continue;
                }

                // Aggro / AI
                if e.aggro_target.is_none() && e.aggressive && e.aggro_range > 0.0 {
                    for (pid, (px, py, downed)) in &player_positions {
                        if *downed {
                            continue;
                        }
                        if (e.x - px).powi(2) + (e.y - py).powi(2) <= e.aggro_range.powi(2) {
                            e.aggro_target = Some(pid.clone());
                            break;
                        }
                    }
                }

                if let Some(tid) = e.aggro_target.clone() {
                    if let Some((tx, ty, downed)) = player_positions.get(&tid) {
                        let leash_d2 = (e.x - e.spawn_x).powi(2) + (e.y - e.spawn_y).powi(2);
                        if *downed || leash_d2 > e.leash_range.powi(2) {
                            e.aggro_target = None;
                            e.state = "walk".to_string();
                            // quay về điểm sinh rồi mới tiếp tục lang thang
                            e.wander_x = e.spawn_x;
                            e.wander_y = e.spawn_y;
                        } else {
                            let dx = tx - e.x;
                            let dy = ty - e.y;
                            let dist = (dx * dx + dy * dy).sqrt();
                            if dist > e.range + 8.0 && e.speed > 0.0 {
                                let spd = e.speed
                                    * enemy_slow.get(&e.id).copied().unwrap_or(if e.slow_t > 0.0 {
                                        0.5
                                    } else {
                                        1.0
                                    });
                                let step = (spd * dt).min(dist);
                                let nx = e.x + (dx / dist) * step;
                                let ny = e.y + (dy / dist) * step;
                                if !crate::systems::formation::blocks_walls(
                                    &walls, e.x, e.y, nx, ny,
                                ) {
                                    e.x = nx;
                                    e.y = ny;
                                }
                                e.state = "walk".to_string();
                                e.dir = if dx.abs() > dy.abs() {
                                    if dx < 0.0 {
                                        1
                                    } else {
                                        2
                                    }
                                } else if dy < 0.0 {
                                    3
                                } else {
                                    0
                                };
                            } else {
                                e.state = "idle".to_string();
                                if dist <= e.range + 8.0
                                    && e.atk > 0.0
                                    && now_ms - e.last_attack_ms >= e.hit_cooldown_ms
                                    && !crate::systems::formation::blocks_walls(
                                        &walls, e.x, e.y, *tx, *ty,
                                    )
                                {
                                    e.last_attack_ms = now_ms;
                                    player_hurts.push((tid, e.id.clone(), e.atk));
                                }
                            }
                        }
                    } else {
                        e.aggro_target = None;
                    }
                } else {
                    // Không có mục tiêu: đi lang thang quanh điểm sinh (wanderRadius / wanderPause)
                    let dx = e.wander_x - e.x;
                    let dy = e.wander_y - e.y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > 2.0 && e.speed > 0.0 {
                        let spd = e.speed
                            * enemy_slow.get(&e.id).copied().unwrap_or(if e.slow_t > 0.0 {
                                0.5
                            } else {
                                1.0
                            });
                        let step = (spd * dt).min(dist);
                        let nx = e.x + (dx / dist) * step;
                        let ny = e.y + (dy / dist) * step;
                        if !crate::systems::formation::blocks_walls(&walls, e.x, e.y, nx, ny) {
                            e.x = nx;
                            e.y = ny;
                        }
                        e.state = "walk".to_string();
                        e.dir = if dx.abs() > dy.abs() {
                            if dx < 0.0 {
                                1
                            } else {
                                2
                            }
                        } else if dy < 0.0 {
                            3
                        } else {
                            0
                        };
                        if dist - step <= 2.0 {
                            e.next_wander_ms = now_ms + (e.wander_pause * 1000.0) as i64;
                        }
                    } else {
                        e.state = "idle".to_string();
                        if e.wander_radius > 0.0 && e.speed > 0.0 && now_ms >= e.next_wander_ms {
                            let mut rng = rand::thread_rng();
                            let ang = rng.gen_range(0.0..std::f64::consts::TAU);
                            let r = e.wander_radius * rng.gen_range(0.2..1.0_f64).sqrt();
                            e.wander_x = e.spawn_x + ang.cos() * r;
                            e.wander_y = e.spawn_y + ang.sin() * r;
                            e.next_wander_ms =
                                now_ms + (e.wander_pause * 1000.0 * rng.gen_range(0.7..1.3)) as i64;
                        }
                    }
                }
            }

            for sp in newly_spawned {
                broadcast_room(&room, &json!({ "op": "spawn", "e": sp }));
            }

            for (target_pid, by_eid, raw_atk) in player_hurts {
                let hp_before = room.players.get(&target_pid).map(|p| p.hp).unwrap_or(0.0);
                damage_player_with_passives(
                    state,
                    &mut room,
                    &by_eid,
                    &target_pid,
                    raw_atk.round().max(1.0),
                    now_ms,
                    false,
                );
                if let Some(p) = room.players.get_mut(&target_pid) {
                    crate::systems::social_activities::companion_owner_hurt(
                        p,
                        (hp_before - p.hp).max(0.0),
                        now_ms,
                    );
                }
            }

            // 3. Clean up expired ground loot
            let expired_loot: Vec<String> = room
                .loot
                .iter()
                .filter(|(_, l)| now_ms >= l.expires_at_ms)
                .map(|(id, _)| id.clone())
                .collect();
            for lid in expired_loot {
                room.loot.remove(&lid);
                broadcast_room(&room, &json!({ "op": "loot_gone", "id": lid }));
            }
        }
        if !simulation.publish(state, &mut room, "world.tick") {
            continue;
        }

        // 4. Broadcast 10Hz snapshot (snap2 full=true so SnapDelta never desyncs!)
        room.snap_sq += 1;
        let sq = room.snap_sq;
        let pf: Vec<Value> = room.players.values().map(|p| p.to_snap_json()).collect();
        let ef: Vec<Value> = room
            .enemies
            .values()
            .map(|e| {
                crate::systems::social_competitions::territory_enemy_snapshot(&room, e, now_ms)
            })
            .collect();
        // Player/enemy data is identical for every recipient in this room tick.
        // Serialize those large arrays once; only the epoch varies per client.
        let pf_json = serde_json::to_string(&pf).expect("room player snapshots are JSON values");
        let ef_json = serde_json::to_string(&ef).expect("room enemy snapshots are JSON values");

        for p in room.players.values() {
            let _ = p.tx.send(full_snapshot_packet(
                sq,
                p.map_epoch,
                now_ms,
                &pf_json,
                &ef_json,
            ));
        }
    }
    // No room lock may be held while visiting parties in other rooms.
    // A quarter-second UI cadence is approximated by every third 10Hz tick.
    if now_ms / 100 % 3 == 0 {
        crate::systems::multiplayer::sync_parties(state).await;
    }
}
