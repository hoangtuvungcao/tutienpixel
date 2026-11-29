use crate::state::{AppState, GroundLoot, MapRoom, OnlinePlayer};
use rand::Rng;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;
use tokio::task::{Id, JoinError, JoinHandle, JoinSet};

mod activity_transaction;
mod boss_loot;
mod doc_skills;
mod doc_stacks;
mod effects;
pub(crate) mod enemy_controls;
mod hon_swarms;
mod passives;
mod public_rare_loot;
mod puppets;
mod quest_loot;
#[cfg(test)]
mod visibility_tests;
pub(crate) use doc_skills::snapshots as doc_skill_snapshots;
pub(crate) use doc_stacks::snapshots as doc_stack_snapshots;
pub use effects::*;
pub(crate) use hon_swarms::snapshot as hon_swarm_snapshot;
pub(crate) use puppets::{
    command as puppet_command, snapshot as puppet_snapshot, state_packet as puppet_state_packet,
};

#[cfg(test)]
#[path = "combat/public_rare_loot_eligibility_tests.rs"]
mod public_rare_loot_eligibility_tests;

#[cfg(test)]
#[path = "combat/ui_backend_authority_tests.rs"]
mod ui_backend_authority_tests;

#[cfg(test)]
#[path = "combat/activity_transaction_tests.rs"]
mod activity_transaction_tests;

fn plan_public_rare_loot(
    state: &AppState,
    gender: &str,
    kind: &str,
    natural: bool,
    multiplier: f64,
    roll: impl FnMut() -> f64,
) -> Vec<(String, u32)> {
    public_rare_loot::drops_for_gender(&state.game_data, gender, kind, natural, multiplier, roll)
        .into_iter()
        // Loot.rollKill calls ChinhDao.choRoi for the spider's weapon branch.
        // Keep this source-specific gate out of the other bosses' base branches.
        .filter(|(item, _)| {
            kind != "nhen_bach_ngoc" || super::inventory::dao_drop_allowed(state, item)
        })
        .collect()
}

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

pub(crate) fn combat_actor_visible_to(
    state: Option<&AppState>,
    room: &MapRoom,
    observer: &str,
    actor: &str,
    now: i64,
) -> bool {
    if observer == actor || actor.is_empty() {
        return true;
    }
    // Production combat always supplies state. A legacy internal callback
    // without its visibility context must not reveal a private encounter.
    let ordinary = !matches!(
        room.map_id.as_str(),
        "tam_ma"
            | "tam_lo"
            | "linh_thu"
            | "hu_thien_3"
            | "vet_nut_1"
            | "vet_nut_2"
            | "vet_nut_3"
            | "vet_nut_4"
            | "vet_nut_5"
    );
    if let Some(p) = room.players.get(actor) {
        state
            .map(|state| {
                crate::systems::social_activities::tam_ma_visible_to(state, room, observer, p, now)
            })
            .unwrap_or(ordinary)
    } else if let Some(e) = room.enemies.get(actor) {
        state
            .map(|state| {
                crate::systems::social_activities::enemy_visible(state, room, observer, e, now)
            })
            .unwrap_or(ordinary)
    } else {
        ordinary
    }
}

/// Combat events carry the same actor visibility as native world snapshots.
/// Keep the ordinary room/system broadcast API separate from these events.
pub(crate) fn broadcast_combat(
    state: Option<&AppState>,
    room: &MapRoom,
    msg: &Value,
    actors: &[&str],
    now: i64,
) {
    let text = msg.to_string();
    for p in room.players.values().filter(|p| {
        actors
            .iter()
            .all(|id| combat_actor_visible_to(state, room, &p.id, id, now))
    }) {
        let _ = p.tx.send(text.clone());
    }
}

pub fn send_to_player(p: &OnlinePlayer, msg: &Value) {
    let _ = p.tx.send(msg.to_string());
}

pub(crate) fn world_enemies_for(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    now: i64,
) -> Vec<Value> {
    room.enemies
        .values()
        .filter(|enemy| {
            crate::systems::social_activities::enemy_visible(state, room, observer, enemy, now)
        })
        .map(|enemy| {
            let mut out =
                crate::systems::social_activities::activity_enemy_snapshot(room, enemy, now);
            out["dk"] = json!(doc_stacks::highest(room, &enemy.id, now) > 0);
            out
        })
        .collect()
}

/// Validate a selected primary target before spending a cast or attack. Area
/// hits and ongoing effects keep their existing native damage rules.
pub(crate) fn client_target_visible(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &str,
    now: i64,
) -> bool {
    if !doc_skills::target_visible(room, observer, target, now) {
        return false;
    }
    if let Some(enemy) = room.enemies.get(target) {
        crate::systems::social_activities::enemy_visible(state, room, observer, enemy, now)
    } else if let Some(player) = room.players.get(target) {
        crate::systems::social_activities::tam_ma_visible_to(state, room, observer, player, now)
    } else {
        true
    }
}

pub fn push_player_state(p: &mut OnlinePlayer, reason: &str, act: Option<&str>) {
    p.state_q += 1;
    let mut pkt = json!({
        "op": "state",
        "save": crate::systems::social_activities::save_for_client(&p.save),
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
        && encounter["match"]
            .as_str()
            .is_some_and(|id| player.id == format!("cb-copy-{id}"))
        && player.user_id == player.id
        && encounter["opponent"]
            .as_str()
            .and_then(|id| room.players.get(id))
            .is_some_and(|opponent| {
                opponent.save["svChienBang"]["match"] == encounter["match"]
                    && opponent.save["svChienBang"]["opponent"] == player.id
            })
}

fn apply_offline_combat_patch(save: &mut Value, patch: &Value) -> anyhow::Result<()> {
    activity_transaction::merge_vetnut_owned(save, patch)?;
    if patch.get("convoyExpectedId").is_some() {
        crate::systems::social_competitions::apply_convoy_offline_patch(save, patch);
    }
    if let Some(id) = patch["formationExpectedId"].as_str() {
        if save
            .pointer("/flags/active_formation/formation/formationId")
            .and_then(Value::as_str)
            != Some(id)
        {
            return Ok(());
        }
        if let Some(flags) = save["flags"].as_object_mut() {
            flags.remove("active_formation");
            if let Some(upkeep) = flags
                .get_mut("formation_upkeep")
                .and_then(Value::as_object_mut)
            {
                upkeep.remove(id);
            }
        }
        if let (Some(key), Some(until)) = (
            patch["formationCooldownKey"].as_str(),
            patch["formationCooldownUntil"].as_i64(),
        ) {
            if !save["_serverRuntime"].is_object() {
                save["_serverRuntime"] = json!({});
            }
            if !save["_serverRuntime"]["skillReadyAt"].is_object() {
                save["_serverRuntime"]["skillReadyAt"] = json!({});
            }
            let old = save["_serverRuntime"]["skillReadyAt"][key]
                .as_i64()
                .unwrap_or(0);
            save["_serverRuntime"]["skillReadyAt"][key] = json!(old.max(until));
        }
    }
    Ok(())
}

/// Recover immutable Rift receipts even after another activity replaces the
/// owner's last event pointer. Currency and claim markers stay in player saves.
pub(crate) fn recover_vetnut_owned(
    state: &AppState,
    save: &mut Value,
    id: &str,
) -> anyhow::Result<()> {
    anyhow::ensure!(state.accounts.contains_key(id), "Missing Rift inbox owner");
    let Some(inbox) = state.runtime_document(&activity_transaction::vetnut_inbox_key(id)) else {
        return Ok(());
    };
    anyhow::ensure!(inbox["owner"] == id, "Wrong Rift inbox owner");
    anyhow::ensure!(inbox["vetnutOwned"].is_object(), "Invalid Rift inbox");
    activity_transaction::merge_vetnut_owned(save, &inbox)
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
        let sect_credits = self.room.social_runtime.remove("__combat_sect_credits");
        let revision_guard = self
            .room
            .social_runtime
            .remove("__combat_activity_revision_guard");
        let activity_document = self
            .room
            .social_runtime
            .remove("__combat_activity_document");
        let rift_inboxes = self.room.social_runtime.remove("__combat_vetnut_inboxes");
        // Guild writers take market_lock before a room. Never wait on that
        // mutex in the reverse order: leave this draft unpublished and retry.
        let _sect_guard = if sect_credits.is_some() {
            match state.market_lock.try_lock() {
                Ok(guard) => Some(guard),
                Err(_) => return false,
            }
        } else {
            None
        };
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
                    !old.same_persisted_runtime(candidate)
                        || !passives::same_durable_player_progress(state, old, candidate)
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
        let committed = if sect_credits.is_some()
            || revision_guard.is_some()
            || activity_document.is_some()
            || rift_inboxes.is_some()
        {
            state.transact_combat_accounts_state(&mut changed, |_, saves, sects| {
                activity_transaction::validate_revision(saves, revision_guard.as_ref())?;
                let mut documents = activity_transaction::prepare_document(
                    state,
                    activity_document.as_ref(),
                    revision_guard.as_ref(),
                )?;
                documents.extend(activity_transaction::prepare_vetnut_inboxes(
                    state,
                    saves,
                    rift_inboxes.as_ref(),
                )?);
                for (id, patch) in offline {
                    let save = saves
                        .get_mut(&id)
                        .ok_or_else(|| anyhow::anyhow!("Combat offline account disappeared"))?;
                    apply_offline_combat_patch(save, &patch)?;
                }
                activity_transaction::apply_sect_credits(sects, sect_credits.as_ref())?;
                Ok(documents)
            })
        } else if changed.is_empty() && offline.is_empty() {
            Ok(json!({"ok":true}))
        } else if offline.is_empty() {
            state.transact_players_state(&mut changed, |_| (json!({"ok":true}), true))
        } else {
            state.transact_players_accounts_state(&mut changed, |_, saves| {
                if offline.keys().any(|id| !saves.contains_key(id)) {
                    return (json!({"ok":false}), false);
                }
                for (id, patch) in offline {
                    if let Some(save) = saves.get_mut(&id) {
                        if apply_offline_combat_patch(save, &patch).is_err() {
                            return (json!({"ok":false}), false);
                        }
                    }
                }
                (json!({"ok":true}), true)
            })
        };
        let pending = match committed {
            Ok(result) if result["ok"] == true => false,
            Ok(_) => return false,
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
    if let Err(error) =
        state.transact_players_accounts_state(&mut players, |_, _| (json!({"ok":true}), true))
    {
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
    if target_id
        .as_deref()
        .is_some_and(|target| !client_target_visible(state, room, player_id, target, now_ms))
    {
        return;
    }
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
    let patk = patk * doc_stacks::outgoing_multiplier(state, room, player_id, now_ms);

    if downed {
        return;
    }
    doc_skills::reveal(room, player_id, now_ms);

    // Broadcast attack animation to other players
    broadcast_combat(
        Some(state),
        &room,
        &json!({
            "op": "act",
            "id": player_id,
            "k": "attack",
            "dir": p_dir
        }),
        &[player_id],
        now_ms,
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
            if e.dead
                || !crate::systems::social_activities::enemy_visible(
                    state, room, player_id, e, now_ms,
                )
            {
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
        if let Some(player) = room.players.get_mut(player_id) {
            puppets::owner_attacked(player, &eid, now_ms);
            hon_swarms::owner_target(state, player, &eid, now_ms);
        }
        let dmg = (patk * rand::thread_rng().gen_range(0.95..1.15))
            .round()
            .max(1.0);
        let mut observer_fx = Vec::new();
        let dmg = room
            .players
            .get_mut(player_id)
            .map(|p| passives::sword_hit(state, p, dmg, now_ms, &mut observer_fx))
            .unwrap_or(dmg);
        passives::fanout(Some(state), &room, observer_fx, now_ms);
        if apply_damage_to_enemy(state, &mut room, player_id, &eid, dmg, None).await {
            if let Some(p) = room.players.get(player_id) {
                let n = doc_skills::form_poison(state, p, now_ms);
                let power = p.skill_power;
                doc_stacks::attach(state, room, player_id, &eid, n, power, now_ms);
            }
        }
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
                if let Some(player) = room.players.get_mut(player_id) {
                    hon_swarms::owner_target(state, player, &tid, now_ms);
                }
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
                passives::fanout(Some(state), &room, observer_fx, now_ms);
                let n = room
                    .players
                    .get(player_id)
                    .map(|p| doc_skills::form_poison(state, p, now_ms))
                    .unwrap_or(0);
                let power = room
                    .players
                    .get(player_id)
                    .map(|p| p.skill_power)
                    .unwrap_or(patk);
                hit_target(
                    state,
                    &mut room,
                    player_id,
                    &tid,
                    damage,
                    &json!({"kind":"doc","n":n}),
                    power,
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
    let control_escape = skill_def.is_some_and(|d| d["dao"] == "doc" && d["thoatXac"].is_object());
    let casting_blocked = |p: &OnlinePlayer| {
        if control_escape {
            p.downed
                || crate::systems::social_activities::tam_lo_actions_blocked(p, now_ms)
                || crate::systems::social_competitions::ladder_countdown(p, now_ms)
                || status_active(p, "nhapDinh", now_ms)
        } else {
            actions_blocked(p, now_ms) || status_active(p, "cam_an", now_ms)
        }
    };
    let Some(caster) = room.players.get(player_id) else {
        return;
    };
    if crate::systems::tournament::is_spectator(caster)
        || casting_blocked(caster)
        || (is_bien_hinh && status_active(caster, "form", now_ms))
        || msg
            .get("ep")
            .is_some_and(|ep| ep.as_u64() != Some(caster.map_epoch as u64))
    {
        return;
    }
    if doc_skills::waiting(room, caster, &skill_id, now_ms) {
        send_to_player(
            caster,
            &json!({"op":"skill_res","s":skill_id,"ok":0,"n":0,"why":"waiting"}),
        );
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
    let self_cast = matches!(
        skill_def
            .and_then(|d| d.get("shape"))
            .and_then(Value::as_str),
        Some("self" | "aura")
    );
    let (cx, cy) = if self_cast {
        (caster.x, caster.y)
    } else if let Some(target) = target_id.as_ref() {
        if !client_target_visible(state, room, player_id, target, now_ms) {
            send_to_player(
                caster,
                &json!({"op":"skill_res","s":skill_id,"ok":0,"n":0,"why":"target"}),
            );
            return;
        }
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
            usize::MAX,
            now_ms,
        )
        .into_iter()
        .find(|id| client_target_visible(state, room, player_id, id, now_ms))
        .and_then(|id| target_position(&room, &id))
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
            if casting_blocked(p) {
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
    let p_sp_pow = p_sp_pow * doc_stacks::outgoing_multiplier(state, room, player_id, now_ms);
    passives::fanout(Some(state), &room, std::mem::take(&mut observer_fx), now_ms);

    if downed {
        return;
    }

    if let Some(target) = target_id
        .as_deref()
        .filter(|id| room.enemies.contains_key(*id))
    {
        if let Some(player) = room.players.get_mut(player_id) {
            puppets::owner_attacked(player, target, now_ms);
        }
    }
    if let Some(target) = target_id.as_deref() {
        if let Some(player) = room.players.get_mut(player_id) {
            hon_swarms::owner_target(state, player, target, now_ms);
        }
    }

    if skill_def.is_none_or(|def| def["shape"] != "self") {
        doc_skills::reveal(room, player_id, now_ms);
    }
    // Broadcast skill cast VFX to everyone in room
    let cast_actors: Vec<_> = std::iter::once(player_id)
        .chain(target_id.as_deref())
        .collect();
    broadcast_combat(
        Some(state),
        &room,
        &json!({
            "op": "act",
            "id": player_id,
            "k": "spell",
            "s": skill_id,
            "ax": cx,
            "ay": cy,
            "t": target_id
        }),
        &cast_actors,
        now_ms,
    );

    if let Some(def) = skill_def {
        if doc_skills::begin(
            state,
            room,
            player_id,
            def,
            cx,
            cy,
            target_id.as_deref(),
            p_sp_pow,
            now_ms,
        ) {
            return;
        }
    }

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
    passives::fanout(Some(state), &room, observer_fx, now_ms);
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
    async fn passive_observations_advance_without_sql_but_gameplay_stays_atomic() {
        let (state, arc, _) = fixture().await;
        let mut room = arc.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        passives::tick_player(&state, p, 1000, &mut Vec::new());
        enroll_combat_player(&state, p);
        let before = p.persisted_save();
        test_support::fail_writes(&state, true);

        let mut observation = CombatDraft::new(&room);
        let p = observation.room.players.get_mut("test-player").unwrap();
        passives::tick_player(&state, p, 1100, &mut Vec::new());
        assert_ne!(p.persisted_save(), before);
        assert!(observation.publish(&state, &mut room, "test.observation"));
        assert_eq!(
            room.players["test-player"].save[COMBAT_STATUS]["passiveRuntime"]["lastTick"],
            1100
        );

        let mutations: &[fn(&mut OnlinePlayer)] = &[
            |p| p.hp -= 1.0,
            |p| p.mp -= 1.0,
            |p| p.sp -= 1.0,
            |p| p.bp -= 1.0,
            |p| p.save["stones"] = json!(12345),
            |p| p.save[COMBAT_STATUS]["passiveRuntime"]["cd:probe"] = json!(99999),
            |p| p.save[COMBAT_STATUS]["passiveRuntime"]["hoTamUntil"] = json!(99999),
            |p| p.save[COMBAT_STATUS]["root"] = json!({"until":99999,"ep":1}),
            |p| p.downed = true,
        ];
        for mutate in mutations {
            let before = room.players["test-player"].persisted_save();
            let mut gameplay = CombatDraft::new(&room);
            mutate(gameplay.room.players.get_mut("test-player").unwrap());
            assert!(!gameplay.publish(&state, &mut room, "test.gameplay"));
            assert_eq!(room.players["test-player"].persisted_save(), before);
        }
        // The observation is eventually covered by the normal checkpoint.
        test_support::fail_writes(&state, false);
        drop(room);
        state.checkpoint().await.unwrap();
        assert_eq!(
            state.accounts.get("test-player").unwrap().save[COMBAT_STATUS]["passiveRuntime"]
                ["lastTick"],
            1100
        );
    }

    fn configure_tu_linh(state: &AppState, player: &mut OnlinePlayer, equipped: bool) {
        player.save["realm"] = json!("truc_co_1");
        let book = state.game_data["Skills_PASSIVES"]["tu_linh"]["book"]
            .as_str()
            .unwrap();
        player.save["flags"]["linhNgo"][book] = json!(1);
        player.save["flags"]["bi_dong_chon"] = if equipped {
            json!(["tu_linh"])
        } else {
            json!([])
        };
    }

    #[tokio::test]
    async fn inactive_tu_linh_phase_publishes_but_equip_boundaries_require_sql() {
        let (state, arc, _) = fixture().await;
        let mut room = arc.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        configure_tu_linh(&state, p, false);
        passives::tick_player(&state, p, 1000, &mut Vec::new());
        enroll_combat_player(&state, p);
        test_support::fail_writes(&state, true);

        let before = p.persisted_save();
        let mut idle = CombatDraft::new(&room);
        let p = idle.room.players.get_mut("test-player").unwrap();
        for now in (1500..=6000).step_by(500) {
            passives::tick_player(&state, p, now, &mut Vec::new());
        }
        assert_eq!(p.save[COMBAT_STATUS]["passiveRuntime"]["tuLinhNext"], 11000);
        assert_ne!(p.persisted_save(), before);
        assert!(idle.publish(&state, &mut room, "test.inactive.phase"));
        assert_eq!(
            room.players["test-player"].save[COMBAT_STATUS]["passiveRuntime"]["tuLinhNext"],
            11000
        );

        for equipped_before in [false, true] {
            configure_tu_linh(
                &state,
                room.players.get_mut("test-player").unwrap(),
                equipped_before,
            );
            let before = room.players["test-player"].persisted_save();
            let mut changed = CombatDraft::new(&room);
            let p = changed.room.players.get_mut("test-player").unwrap();
            configure_tu_linh(&state, p, !equipped_before);
            p.save[COMBAT_STATUS]["passiveRuntime"]["tuLinhNext"] = json!(16000);
            assert!(!changed.publish(&state, &mut room, "test.equip.boundary"));
            assert_eq!(room.players["test-player"].persisted_save(), before);
        }
    }

    #[tokio::test]
    async fn active_tu_linh_phase_and_resource_proc_commit_before_packets_and_retry_once() {
        let (state, arc, _) = fixture().await;
        let mut room = arc.write().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let p = room.players.get_mut("test-player").unwrap();
        p.tx = tx;
        configure_tu_linh(&state, p, true);
        passives::tick_player(&state, p, 1000, &mut Vec::new());
        enroll_combat_player(&state, p);
        test_support::fail_writes(&state, true);

        // Even a full-MP player keeps the equipped schedule fully durable.
        let before = room.players["test-player"].persisted_save();
        let mut phase = CombatDraft::new(&room);
        phase.room.players.get_mut("test-player").unwrap().save[COMBAT_STATUS]["passiveRuntime"]
            ["tuLinhNext"] = json!(11000);
        assert!(!phase.publish(&state, &mut room, "test.active.phase"));
        assert_eq!(room.players["test-player"].persisted_save(), before);

        room.players.get_mut("test-player").unwrap().mp = 0.0;
        let before = room.players["test-player"].persisted_save();
        let before_mp = room.players["test-player"].mp;
        let before_sp = room.players["test-player"].sp;
        let make_proc = |room: &MapRoom| {
            let mut draft = CombatDraft::new(room);
            let p = draft.room.players.get_mut("test-player").unwrap();
            for now in (1500..=6000).step_by(500) {
                passives::tick_player(&state, p, now, &mut Vec::new());
            }
            assert!(p.mp > before_mp);
            assert!(p.sp < before_sp);
            draft
        };
        assert!(!make_proc(&room).publish(&state, &mut room, "test.active.proc"));
        assert_eq!(room.players["test-player"].persisted_save(), before);
        assert!(
            rx.try_recv().is_err(),
            "failed proc must not publish packets"
        );

        test_support::fail_writes(&state, false);
        assert!(make_proc(&room).publish(&state, &mut room, "test.active.retry"));
        let committed = room.players["test-player"].persisted_save();
        assert_eq!(state.accounts.get("test-player").unwrap().save, committed);
        assert!(!received(&mut rx).is_empty());
        let mut repeated = CombatDraft::new(&room);
        passives::tick_player(
            &state,
            repeated.room.players.get_mut("test-player").unwrap(),
            6000,
            &mut Vec::new(),
        );
        assert!(repeated.publish(&state, &mut room, "test.active.replay"));
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn native_respawn_rerolls_variant_and_publishes_authoritative_appearance() {
        for chance in [0, 1] {
            let mut state = test_support::state();
            Arc::get_mut(&mut state).unwrap().game_data["LocalRules"]["enemyVariants"]
                ["xuyen_son_giap"] = json!({"spawnChance":chance});
            let map = state.world_data["MapData"]
                .as_object()
                .unwrap()
                .values()
                .find(|map| {
                    map["enemies"]
                        .as_array()
                        .is_some_and(|rows| rows.iter().any(|row| row["type"] == "xuyen_son_giap"))
                })
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .to_owned();
            let arc = state.get_or_create_room(&map, 1);
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let enemy_id;
            {
                let mut room = arc.write().await;
                let mut enemy = room
                    .enemies
                    .values()
                    .find(|enemy| enemy.enemy_type == "xuyen_son_giap")
                    .unwrap()
                    .clone();
                // Start with the opposite variant to test both transitions.
                enemy.reroll_variant(
                    &state.game_data,
                    &state.world_data,
                    if chance == 0 { -1.0 } else { 1.0 },
                );
                if chance == 0 {
                    let mut force = state.game_data.clone();
                    force["LocalRules"]["enemyVariants"]["xuyen_son_giap"]["spawnChance"] =
                        json!(1);
                    enemy.reroll_variant(&force, &state.world_data, 0.0);
                }
                assert_eq!(enemy.mutant, chance == 0);
                enemy.dead = true;
                enemy.hp = 0.0;
                enemy.respawn_at_ms = 1;
                enemy_id = enemy.id.clone();
                room.enemies.clear();
                room.enemies.insert(enemy.id.clone(), enemy);
                let mut p = test_support::player(&state);
                p.map_id = map.clone();
                p.tx = tx;
                enroll_combat_player(&state, &p);
                room.players.insert(p.id.clone(), p);
            }
            tick_room(&state, arc.clone(), AppState::now_ms(), 1.0).await;
            let room = arc.read().await;
            let enemy = &room.enemies[&enemy_id];
            assert!(!enemy.dead);
            assert_eq!(enemy.mutant, chance == 1);
            assert_eq!(enemy.hp_max, if chance == 1 { 1800.0 } else { 90.0 });
            assert_eq!(enemy.hp, enemy.hp_max);
            let packets = received(&mut rx);
            assert!(
                packets.iter().any(|p| p["op"] == "spawn"
                    && p["e"]["id"] == enemy_id
                    && p["e"]["mu"] == json!(chance == 1)),
                "{packets:?}"
            );
        }
    }

    #[tokio::test]
    async fn room_snapshots_apply_and_clear_tam_ma_disguise_without_changing_identity() {
        let state = test_support::state();
        let arc = state.get_or_create_room("tam_ma", 1);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let actual_name;
        let actual_cfg;
        let disguise_cfg = json!({"name":"Observed participant","gender":"female"});
        {
            let mut room = arc.write().await;
            let mut player = test_support::player(&state);
            player.map_id = "tam_ma".into();
            player.tx = tx;
            actual_name = player.name.clone();
            actual_cfg = player.appearance.clone();
            enroll_combat_player(&state, &player);
            room.social_runtime.insert(
                "tamma".into(),
                json!({
                    "phase":"dem", "dead":[], "disguises":{
                        "test-player":{"name":"Observed participant","cfg":disguise_cfg}
                    }
                }),
            );
            room.players.insert(player.id.clone(), player);
        }
        tick_room(&state, arc.clone(), AppState::now_ms(), 1.0).await;
        let packets = received(&mut rx);
        let snapshot = packets.iter().find(|p| p["op"] == "snap2").unwrap();
        let visible = snapshot["pf"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "test-player")
            .unwrap();
        assert_eq!(visible["name"], "Observed participant");
        assert_eq!(visible["cfg"], disguise_cfg);
        {
            let mut room = arc.write().await;
            assert_eq!(room.players["test-player"].name, actual_name);
            assert_eq!(room.players["test-player"].appearance, actual_cfg);
            room.social_runtime.get_mut("tamma").unwrap()["disguises"] = json!({});
        }
        tick_room(&state, arc.clone(), AppState::now_ms(), 1.0).await;
        let packets = received(&mut rx);
        let snapshot = packets.iter().find(|p| p["op"] == "snap2").unwrap();
        let restored = ["p", "pf"]
            .iter()
            .find_map(|key| {
                snapshot[*key]
                    .as_array()
                    .and_then(|rows| rows.iter().find(|p| p["id"] == "test-player"))
            })
            .unwrap();
        assert_eq!(restored["name"], actual_name);
        assert_eq!(restored["cfg"], actual_cfg);
    }

    #[tokio::test]
    async fn natural_mutant_kill_and_material_loot_share_durable_commit_and_retry() {
        for (kind, stage, key, material, stones) in [
            (
                "xuyen_son_giap",
                28,
                "ha_xsg_bien_di",
                "xuyen_son_giap_phien",
                5,
            ),
            ("thach_quy", 36, "ha_tq_bien_di", "thuy_mach_bi_phien", 8),
        ] {
            let (state, arc, enemy_id) = fixture().await;
            // At 100x both public rare rates are whole guaranteed quantities;
            // the test exercises real loot publication without a flaky RNG seed.
            state.config.write().await.rates.item_drop_chance_multiplier = 100.0;
            let mut room = arc.write().await;
            let e = room.enemies.get_mut(&enemy_id).unwrap();
            let def = &state.world_data["ENEMY_DEFS"][kind];
            e.enemy_type = kind.into();
            e.hp_max = def["hp"].as_f64().unwrap();
            e.atk = def["contactDmg"].as_f64().unwrap();
            e.exp = def["exp"].as_i64().unwrap();
            e.variant_base = None;
            e.reroll_variant(&state.game_data, &state.world_data, 0.0);
            assert!(e.mutant);
            let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
            let p = room.players.get_mut("test-player").unwrap();
            p.save["stage"] = json!(stage);
            p.tx = tx;
            enroll_combat_player(&state, p);
            let before = p.persisted_save();
            test_support::fail_writes(&state, true);
            assert!(
                !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None)
                    .await
            );
            assert!(room.loot.is_empty());
            assert!(!room.enemies[&enemy_id].dead);
            assert_eq!(room.players["test-player"].persisted_save(), before);
            assert!(packets.try_recv().is_err());
            test_support::fail_writes(&state, false);
            assert!(
                apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None).await
            );
            let p = &room.players["test-player"];
            assert_eq!(p.save["flags"][key], 1);
            assert_eq!(
                p.save["stones"].as_i64().unwrap() - before["stones"].as_i64().unwrap(),
                stones
            );
            let rare = room
                .loot
                .values()
                .find(|loot| loot.item_id == material)
                .unwrap();
            assert_eq!(rare.qty, 10);
            assert_eq!(rare.owner_id.as_deref(), Some("test-player"));
            let material_loot_id = rare.id.clone();
            if kind == "thach_quy" {
                assert_eq!(
                    room.loot
                        .values()
                        .find(|loot| loot.item_id == "xich_diem_quy_dan")
                        .unwrap()
                        .qty,
                    5
                );
            }
            let saved = p.persisted_save();
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get("test-player")
                    .unwrap()
                    .save,
                saved
            );
            let all = received(&mut packets);
            assert_eq!(
                all.iter().filter(|packet| packet["op"] == "loot").count(),
                1
            );
            assert!(
                !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None)
                    .await
            );
            assert_eq!(room.players["test-player"].persisted_save(), saved);
            assert!(packets.try_recv().is_err());
            let before_pickup = bag_item_count(&saved, material);
            drop(room);
            let pickup = crate::systems::inventory::handle_inventory_cmd(
                &state,
                &arc,
                "test-player",
                "loot.pick",
                &json!({"id":material_loot_id}),
            )
            .await
            .unwrap();
            assert_eq!(pickup["ok"], true, "{pickup}");
            let room = arc.read().await;
            assert!(!room.loot.contains_key(&material_loot_id));
            assert_eq!(
                bag_item_count(&room.players["test-player"].save, material),
                before_pickup + 10
            );
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get("test-player")
                    .unwrap()
                    .save["bag"][material],
                before_pickup + 10
            );
        }
    }

    #[tokio::test]
    async fn quest_material_kills_publish_owned_loot_and_pickup_persists_after_retry() {
        for (kind, material, expected) in [
            ("bach_ho_tuyet", "nanh_ho", 2),
            ("thach_giap_yeu", "thach_giap_tinh_hach", 1),
            ("hac_y_ta_tu_1", "manh_giay_am_hieu_1", 1),
        ] {
            let (state, arc, enemy_id) = fixture().await;
            state.config.write().await.rates.item_drop_chance_multiplier = 2.0;
            let mut room = arc.write().await;
            let enemy = room.enemies.get_mut(&enemy_id).unwrap();
            enemy.enemy_type = kind.into();
            enemy.natural_spawn = true;
            enemy.mutant = false;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["flags"]["hang_dong_da_nhan"] = json!(true);
            p.save["flags"]["hang_dong_da_lay_ruong"] = json!(false);
            p.save["stage"] = json!(32);
            p.save["flags"]["gap_an_may_gu"] = json!(true);
            p.save["flags"]["doc_am_hieu"] = json!(false);
            enroll_combat_player(&state, p);
            let before = p.persisted_save();
            test_support::fail_writes(&state, true);
            assert!(
                !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None,)
                    .await
            );
            assert!(room.loot.is_empty());
            assert_eq!(room.players["test-player"].persisted_save(), before);
            test_support::fail_writes(&state, false);
            assert!(
                apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None,)
                    .await
            );
            let loot = room
                .loot
                .values()
                .find(|loot| loot.item_id == material)
                .unwrap();
            assert_eq!(loot.qty, expected);
            assert_eq!(loot.owner_id.as_deref(), Some("test-player"));
            let loot_id = loot.id.clone();
            if kind == "thach_giap_yeu" {
                assert_eq!(
                    room.loot
                        .values()
                        .find(|loot| loot.item_id == "huyen_thiet_khoang")
                        .unwrap()
                        .qty,
                    1
                );
            }
            if kind != "bach_ho_tuyet" {
                // An unpicked guaranteed quest item must not multiply on another kill.
                room.enemies.get_mut(&enemy_id).unwrap().dead = false;
                room.enemies.get_mut(&enemy_id).unwrap().hp = 1.0;
                assert!(
                    apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None,)
                        .await
                );
                assert_eq!(
                    room.loot
                        .values()
                        .filter(|loot| loot.item_id == material)
                        .count(),
                    1
                );
            }
            let before_pickup = bag_item_count(&room.players["test-player"].save, material);
            drop(room);
            let pickup = crate::systems::inventory::handle_inventory_cmd(
                &state,
                &arc,
                "test-player",
                "loot.pick",
                &json!({"id":loot_id}),
            )
            .await
            .unwrap();
            assert_eq!(pickup["ok"], true, "{pickup}");
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get("test-player")
                    .unwrap()
                    .save["bag"][material],
                before_pickup + expected
            );
            assert!(!arc.read().await.loot.contains_key(&loot_id));
        }
    }

    #[tokio::test]
    async fn natural_boss_rewards_commit_once_and_real_pickup_survives_restart() {
        for (kind, natural, core, flight) in [
            ("linh_ho_tran_son", true, "yeu_dan_cap_4", false),
            ("nhen_bach_ngoc", true, "yeu_dan_cap_5", false),
            ("song_duc_ma_bao", true, "yeu_dan_cap_6", true),
            ("song_duc_ma_bao", false, "yeu_dan_cap_3", false),
        ] {
            let (state, arc, enemy_id) = fixture().await;
            state.config.write().await.rates.item_drop_chance_multiplier = 1.0;
            let mut room = arc.write().await;
            let enemy = room.enemies.get_mut(&enemy_id).unwrap();
            enemy.enemy_type = kind.into();
            enemy.is_boss = true;
            enemy.natural_spawn = natural;
            enemy.mutant = false;
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let player = room.players.get_mut("test-player").unwrap();
            player.tx = tx;
            enroll_combat_player(&state, player);
            let before = player.persisted_save();
            test_support::fail_writes(&state, true);
            assert!(
                !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None,)
                    .await
            );
            assert!(room.loot.is_empty());
            assert_eq!(room.players["test-player"].persisted_save(), before);
            assert!(received(&mut rx).is_empty());
            test_support::fail_writes(&state, false);
            assert!(
                apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None,)
                    .await
            );
            let core_loot: Vec<_> = room
                .loot
                .values()
                .filter(|loot| loot.item_id.starts_with("yeu_dan_cap_"))
                .collect();
            assert_eq!(core_loot.len(), 1, "{kind} must replace the generic core");
            assert_eq!(core_loot[0].item_id, core);
            assert_eq!(core_loot[0].qty, 1);
            assert_eq!(
                room.loot
                    .values()
                    .any(|loot| loot.item_id == "tam_yeu_linh_boi"),
                natural
            );
            assert_eq!(
                room.loot
                    .values()
                    .any(|loot| loot.item_id == "ruong_phi_hanh"),
                flight
            );
            let mut guaranteed = vec![core];
            if natural {
                guaranteed.push("tam_yeu_linh_boi");
            }
            if flight {
                guaranteed.push("ruong_phi_hanh");
            }
            let pickups: Vec<_> = guaranteed
                .iter()
                .map(|item| {
                    let loot = room
                        .loot
                        .values()
                        .find(|loot| loot.item_id == *item)
                        .unwrap();
                    assert_eq!(loot.owner_id.as_deref(), Some("test-player"));
                    assert_eq!(loot.qty, 1);
                    (
                        (*item).to_owned(),
                        loot.id.clone(),
                        bag_item_count(&before, item),
                    )
                })
                .collect();
            let count = room.loot.len();
            assert!(
                !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None,)
                    .await
            );
            assert_eq!(room.loot.len(), count);
            drop(room);
            for (item, id, previous) in pickups {
                let reply = crate::systems::inventory::handle_inventory_cmd(
                    &state,
                    &arc,
                    "test-player",
                    "loot.pick",
                    &json!({"id":id}),
                )
                .await
                .unwrap();
                assert_eq!(reply["ok"], true, "{reply}");
                assert_eq!(
                    test_support::restart(&state)
                        .accounts
                        .get("test-player")
                        .unwrap()
                        .save["bag"][&item],
                    previous + 1
                );
                assert!(!arc.read().await.loot.contains_key(&id));
            }
        }
    }

    #[tokio::test]
    async fn leopard_midfight_crossing_rolls_back_retries_and_resets_only_for_a_new_life() {
        let (state, arc, enemy_id) = fixture().await;
        state.config.write().await.rates.item_drop_chance_multiplier = 1.0;
        let mut room = arc.write().await;
        let enemy = room.enemies.get_mut(&enemy_id).unwrap();
        enemy.enemy_type = "song_duc_ma_bao".into();
        enemy.natural_spawn = true;
        enemy.is_boss = true;
        enemy.hp = 50_000.0;
        enemy.hp_max = 100_000.0;
        let mut ledger = json!({});
        ledger[&enemy_id] = json!({"id":"crossing-life","songDucMoc":0.3});
        room.social_runtime.insert(BOSS_MIDFIGHT.into(), ledger);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let player = room.players.get_mut("test-player").unwrap();
        player.tx = tx;
        player.save["flags"][BOSS_MIDFIGHT_RECEIPTS] = json!((0..128)
            .map(|index| json!({"id":format!("old-{index}")}))
            .collect::<Vec<_>>());
        enroll_combat_player(&state, player);
        let before = player.persisted_save();

        test_support::fail_writes(&state, true);
        assert!(
            !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 20_000.0, None,)
                .await
        );
        assert_eq!(room.enemies[&enemy_id].hp, 50_000.0);
        assert!(room.loot.is_empty());
        assert!(room.social_runtime[BOSS_MIDFIGHT][&enemy_id]["songDucXong"].is_null());
        assert_eq!(room.players["test-player"].persisted_save(), before);
        assert!(received(&mut rx).is_empty());

        test_support::fail_writes(&state, false);
        assert!(
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 20_000.0, None,)
                .await
        );
        assert_eq!(room.enemies[&enemy_id].hp, 30_000.0);
        assert!(!room.enemies[&enemy_id].dead);
        let receipt = room.players["test-player"].save["flags"][BOSS_MIDFIGHT_RECEIPTS].clone();
        assert_eq!(receipt.as_array().unwrap().len(), 128);
        assert_eq!(receipt[0]["id"], "old-1");
        assert_eq!(receipt[127]["id"], "crossing-life");
        let loot = room
            .loot
            .values()
            .find(|loot| loot.item_id == "phong_song_duc")
            .unwrap();
        assert_eq!(loot.qty, 1);
        assert_eq!(loot.owner_id.as_deref(), Some("test-player"));
        let loot_id = loot.id.clone();
        assert_eq!(
            received(&mut rx)
                .iter()
                .filter(|packet| packet["op"] == "loot")
                .count(),
            1
        );
        assert!(
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1.0, None,).await
        );
        assert_eq!(
            room.loot
                .values()
                .filter(|loot| loot.item_id == "phong_song_duc")
                .count(),
            1
        );
        assert_eq!(
            room.players["test-player"].save["flags"][BOSS_MIDFIGHT_RECEIPTS],
            receipt
        );
        drop(room);

        let picked = crate::systems::inventory::handle_inventory_cmd(
            &state,
            &arc,
            "test-player",
            "loot.pick",
            &json!({"id":loot_id}),
        )
        .await
        .unwrap();
        assert_eq!(picked["ok"], true, "{picked}");
        let restarted = test_support::restart(&state);
        {
            let account = restarted.accounts.get("test-player").unwrap();
            assert_eq!(
                bag_item_count(&account.save, "phong_song_duc"),
                bag_item_count(&before, "phong_song_duc") + 1
            );
            assert_eq!(
                account.save["flags"][BOSS_MIDFIGHT_RECEIPTS][127]["id"],
                "crossing-life"
            );
        }

        let mut room = arc.write().await;
        assert!(
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e9, None,).await
        );
        assert!(!room
            .loot
            .values()
            .any(|loot| loot.item_id == "phong_song_duc"));
        room.enemies.get_mut(&enemy_id).unwrap().respawn_at_ms = 1;
        drop(room);
        tick_room(&state, arc.clone(), AppState::now_ms(), 1.0).await;
        let mut room = arc.write().await;
        assert!(!room.enemies[&enemy_id].dead);
        assert!(room.social_runtime[BOSS_MIDFIGHT].get(&enemy_id).is_none());
        assert!(
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 1e12, None,).await
        );
        assert_eq!(
            room.loot
                .values()
                .filter(|loot| loot.item_id == "phong_song_duc")
                .count(),
            1
        );
        let receipts = room.players["test-player"].save["flags"][BOSS_MIDFIGHT_RECEIPTS]
            .as_array()
            .unwrap();
        assert_eq!(receipts.len(), 128);
        assert_ne!(receipts.last().unwrap()["id"], "crossing-life");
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
        state
            .transact_player_state(killer, |_| (json!({"ok":true}), true))
            .unwrap();
        let original = killer.persisted_save();
        let sequence = killer.state_q;
        let enemy_before = room.enemies[&enemy_id].clone();
        test_support::fail_writes(&state, true);
        assert!(
            !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None)
                .await
        );
        assert_eq!(room.enemies[&enemy_id].hp, enemy_before.hp);
        assert_eq!(room.enemies[&enemy_id].dead, enemy_before.dead);
        assert_eq!(
            room.enemies[&enemy_id].respawn_at_ms,
            enemy_before.respawn_at_ms
        );
        assert!(room.loot.is_empty());
        assert_eq!(room.players["test-player"].persisted_save(), original);
        assert_eq!(room.players["test-player"].state_q, sequence);
        assert!(received(&mut own).is_empty());
        assert!(received(&mut observer).is_empty());
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            original
        );

        test_support::fail_writes(&state, false);
        assert!(
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None)
                .await
        );
        assert!(room.enemies[&enemy_id].dead);
        assert_eq!(room.loot.len(), 1);
        assert_eq!(
            room.players["test-player"].save["totalKills"]
                .as_i64()
                .unwrap_or(0),
            original["totalKills"].as_i64().unwrap_or(0) + 1
        );
        assert_eq!(room.players["test-player"].state_q, sequence + 1);
        let committed = room.players["test-player"].persisted_save();
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            committed
        );
        for packets in [received(&mut own), received(&mut observer)] {
            assert_eq!(packets.iter().filter(|p| p["op"] == "kill").count(), 1);
            assert_eq!(packets.iter().filter(|p| p["op"] == "loot").count(), 1);
        }
        assert!(
            !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 200_000.0, None)
                .await
        );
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
                state
                    .transact_player_state(p, |_| (json!({"ok":true}), true))
                    .unwrap();
                p.persisted_save()
            };
            let request = json!({"skillId":"loi_chuong","targetId":enemy});
            test_support::fail_writes(&state, true);
            if skill {
                handle_skill(&state, &room, "test-player", &request).await;
            } else {
                handle_attack(&state, &room, "test-player", &request).await;
            }
            {
                let r = room.read().await;
                assert_eq!(r.players["test-player"].persisted_save(), before);
                assert!(!r.enemies[&enemy].dead);
                assert_eq!(r.enemies[&enemy].hp, 1.0);
                assert!(r.loot.is_empty());
            }
            assert!(received(&mut rx).is_empty());
            test_support::fail_writes(&state, false);
            if skill {
                handle_skill(&state, &room, "test-player", &request).await;
            } else {
                handle_attack(&state, &room, "test-player", &request).await;
            }
            let r = room.read().await;
            assert!(r.enemies[&enemy].dead);
            assert!(r.players["test-player"]
                .skill_ready_at
                .contains_key(if skill { "loi_chuong" } else { "_attack" }));
            assert_eq!(
                r.players["test-player"].mp,
                if skill { 86.0 } else { 100.0 }
            );
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get("test-player")
                    .unwrap()
                    .save,
                r.players["test-player"].persisted_save()
            );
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
            state
                .transact_player_state(&mut p, |_| (json!({"ok":true}), true))
                .unwrap();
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
            assert!((p.hp - 30.4).abs() < 0.001);
            assert!((p.mp - 30.6).abs() < 0.001);
            assert!((p.sp - 30.3).abs() < 0.001);
            assert!((p.bp - 11.8).abs() < 0.001);
            p.persisted_save()
        };
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            committed
        );
        let packets = received(&mut rx);
        assert_eq!(packets.iter().filter(|p| p["op"] == "snap2").count(), 1);
        room.write().await.snap_sq = 40;
        tick_world(&state).await;
        let r = room.read().await;
        assert_eq!(r.players["test-player"].save["exp"], 11);
        assert!(r.players["test-player"]
            .save
            .get("_meditateExpCarry")
            .is_none());
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            r.players["test-player"].persisted_save()
        );
    }

    #[tokio::test]
    async fn revival_regeneration_and_dosat_timeout_rollback_and_retry_as_one_world_tick() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut receivers = Vec::new();
        let mut before = HashMap::new();
        {
            let mut r = room.write().await;
            r.enemies.clear();
            r.snap_sq = 5;
            for id in ["revive", "regen", "timeout"] {
                let mut p = test_support::player(&state);
                p.id = id.into();
                p.user_id = id.into();
                let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                p.tx = tx;
                match id {
                    "revive" => {
                        p.downed = true;
                        p.hp = 0.0;
                        p.bp = 0.0;
                        p.downed_until_ms = AppState::now_ms() - 1;
                    }
                    "regen" => {
                        p.sp = 20.0;
                        p.bp = 10.0;
                    }
                    _ => {
                        p.do_sat = true;
                        p.do_sat_until_ms = AppState::now_ms() - 1;
                    }
                }
                enroll_combat_player(&state, &p);
                before.insert(id.to_owned(), p.persisted_save());
                r.players.insert(p.id.clone(), p);
                receivers.push((id, rx));
            }
        }
        test_support::fail_writes(&state, true);
        tick_world(&state).await;
        {
            let r = room.read().await;
            assert_eq!(r.snap_sq, 5);
            for (id, expected) in &before {
                assert_eq!(r.players[id].persisted_save(), *expected);
            }
        }
        for (_, rx) in &mut receivers {
            assert!(received(rx).is_empty());
        }
        test_support::fail_writes(&state, false);
        tick_world(&state).await;
        let r = room.read().await;
        assert_eq!(r.snap_sq, 6);
        assert!(!r.players["revive"].downed);
        assert_eq!(r.players["revive"].hp, 60.0);
        assert_eq!(r.players["revive"].bp, 24.0);
        assert!((r.players["regen"].sp - 20.075).abs() < 0.0001);
        assert_eq!(r.players["regen"].bp, 11.0);
        assert!(!r.players["timeout"].do_sat);
        let restarted = test_support::restart(&state);
        for (id, rx) in &mut receivers {
            assert_eq!(
                restarted.accounts.get(*id).unwrap().save,
                r.players[*id].persisted_save()
            );
            let packets = received(rx);
            assert_eq!(packets.iter().filter(|p| p["op"] == "snap2").count(), 1);
            if *id == "revive" {
                assert_eq!(packets.iter().filter(|p| p["op"] == "revived").count(), 1);
            }
            if *id == "timeout" {
                assert_eq!(
                    packets
                        .iter()
                        .filter(|p| p["op"] == "dosat" && p["act"] == "end")
                        .count(),
                    1
                );
            }
        }
    }

    #[test]
    fn staged_offline_formation_and_convoy_patches_preserve_unrelated_latest_rewards() {
        let mut save = json!({
            "stones":500,"bag":{"new_reward":7},
            "svVanTieu":{"id":"old-cart","hp":20},"coChien":"do",
            "flags":{"active_formation":{"formation":{"formationId":"old-core"}},
                "formation_upkeep":{"old-core":4,"new-core":5},"quest":13},
            "_serverRuntime":{"hp":37,"skillReadyAt":{"existing":4000,"form:cooldown":9000}}
        });
        let patch = json!({"convoyExpectedId":"old-cart","svVanTieu":null,"coChien":"lam",
            "formationExpectedId":"old-core","formationCooldownKey":"form:cooldown","formationCooldownUntil":8000});
        apply_offline_combat_patch(&mut save, &patch).unwrap();
        assert_eq!(save["stones"], 500);
        assert_eq!(save["bag"]["new_reward"], 7);
        assert_eq!(save["flags"]["quest"], 13);
        assert!(save.get("svVanTieu").is_none());
        assert_eq!(save["coChien"], "lam");
        assert!(save["flags"].get("active_formation").is_none());
        assert!(save["flags"]["formation_upkeep"].get("old-core").is_none());
        assert_eq!(save["flags"]["formation_upkeep"]["new-core"], 5);
        assert_eq!(save["_serverRuntime"]["hp"], 37);
        assert_eq!(
            save["_serverRuntime"]["skillReadyAt"]["form:cooldown"],
            9000
        );
        assert_eq!(save["_serverRuntime"]["skillReadyAt"]["existing"], 4000);
        let mut replacement = json!({"stones":900,"svVanTieu":{"id":"new-cart"},
            "flags":{"active_formation":{"formation":{"formationId":"new-core"}}}});
        let before = replacement.clone();
        apply_offline_combat_patch(&mut replacement, &patch).unwrap();
        assert_eq!(replacement, before);
    }

    #[tokio::test]
    async fn pending_packets_wait_for_recovery_and_never_apply_the_committed_reward_twice() {
        let (state, arc, _) = fixture().await;
        let mut room = arc.write().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let player = room.players.get_mut("test-player").unwrap();
        player.tx = tx;
        add_exp(&mut player.save, 12);
        state
            .transact_player_state(player, |_| (json!({"ok":true}), true))
            .unwrap();
        let committed = player.persisted_save();
        let packet =
            json!({"op":"kill","id":"already-committed","by":"test-player","exp":12}).to_string();
        room.social_runtime
            .insert(COMBAT_PENDING.into(), json!({"test-player":[packet]}));
        test_support::fail_writes(&state, true);
        assert!(!flush_pending_combat(&state, &mut room));
        assert!(rx.try_recv().is_err());
        assert!(room.social_runtime.contains_key(COMBAT_PENDING));
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        test_support::fail_writes(&state, false);
        assert!(flush_pending_combat(&state, &mut room));
        assert_eq!(
            received(&mut rx),
            vec![json!({"op":"kill","id":"already-committed","by":"test-player","exp":12})]
        );
        assert!(!room.social_runtime.contains_key(COMBAT_PENDING));
        assert!(flush_pending_combat(&state, &mut room));
        assert!(received(&mut rx).is_empty());
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            committed
        );
    }

    #[tokio::test]
    async fn companion_kill_and_cooldown_wait_for_the_same_world_commit() {
        let (state, room, enemy) = fixture().await;
        let pet_kind = state.world_data["LinhSung"]["DEFS"].as_array().unwrap()[0]["id"].clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let before = {
            let mut r = room.write().await;
            r.enemies.retain(|id, _| id == &enemy);
            let target = r.enemies.get_mut(&enemy).unwrap();
            target.hp = 1.0;
            target.atk = 10.0;
            target.speed = 1.0;
            let p = r.players.get_mut("test-player").unwrap();
            p.atk = 100.0;
            p.last_combat_ms = AppState::now_ms();
            p.save["svLinhSung"] = json!({"ra":"pet","che":"cong", "ds":[{"id":"pet","k":pet_kind,"cap":1,"ph":0,"gucDen":0}]});
            p.tx = tx;
            state
                .transact_player_state(p, |_| (json!({"ok":true}), true))
                .unwrap();
            p.persisted_save()
        };
        test_support::fail_writes(&state, true);
        tick_world(&state).await;
        {
            let r = room.read().await;
            assert_eq!(r.players["test-player"].persisted_save(), before);
            assert_eq!(r.enemies[&enemy].hp, 1.0);
            assert!(!r.enemies[&enemy].dead);
            assert!(r.loot.is_empty());
        }
        assert!(received(&mut rx).is_empty());
        test_support::fail_writes(&state, false);
        tick_world(&state).await;
        let r = room.read().await;
        assert!(r.enemies[&enemy].dead);
        assert_eq!(r.loot.len(), 1);
        assert!(r.players["test-player"].skill_ready_at["_pet"] > AppState::now_ms());
        let packets = received(&mut rx);
        assert_eq!(
            packets
                .iter()
                .filter(|p| p["op"] == "linhsung" && p["act"] == "cast")
                .count(),
            1
        );
        assert_eq!(packets.iter().filter(|p| p["op"] == "kill").count(), 1);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            r.players["test-player"].persisted_save()
        );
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
        let snapshot = crate::snapshot_delta::SnapshotCache::default().build(
            7,
            12_345,
            player_snapshots,
            enemy_snapshots,
        );
        let first: Value = serde_json::from_str(&snapshot.for_epoch(3)).unwrap();
        let second: Value = serde_json::from_str(&snapshot.for_epoch(4)).unwrap();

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
    async fn lam_lang_guild_buff_changes_actual_kill_rewards_once_and_requires_live_membership() {
        for (member, active, expected_exp, expected_loot) in [
            (true, true, 105, 101),
            (true, false, 100, 100),
            (false, true, 100, 100),
        ] {
            let (state, arc, enemy_id) = fixture().await;
            state.config.write().await.rates.item_drop_chance_multiplier = 100.0;
            let now = AppState::now_ms();
            let mut room = arc.write().await;
            let enemy = room.enemies.get_mut(&enemy_id).unwrap();
            enemy.exp = 100;
            enemy.natural_spawn = false;
            enemy.mutant = false;
            let p = room.players.get_mut("test-player").unwrap();
            p.save["exp"] = json!(0);
            p.sect_id = Some("lam-lang-reward-test".into());
            // Save flags and the cached sect id cannot award the guild buff.
            p.save["flags"]["lamLang"] = json!({"buffDen":now+600_000});
            enroll_combat_player(&state, p);
            state.sects.insert(
                "lam-lang-reward-test".into(),
                crate::state::SectRecord {
                    id: "lam-lang-reward-test".into(),
                    ten: "Thưởng Lam Lang".into(),
                    phe: "chinh_dao".into(),
                    chu_id: "guild-owner".into(),
                    chu_ten: "Chủ tông".into(),
                    cap: 1,
                    quy: 0,
                    thong_bao: String::new(),
                    co: json!({"lamLang":{"buffDen":if active {now+600_000}else{now-1}}}),
                    thanh_vien: if member {
                        vec![json!({"id":"test-player"})]
                    } else {
                        Vec::new()
                    },
                    don_xin: Vec::new(),
                },
            );
            assert!(apply_damage_to_enemy(
                &state,
                &mut room,
                "test-player",
                &enemy_id,
                200_000.0,
                None,
            )
            .await);
            assert_eq!(room.players["test-player"].save["exp"], expected_exp);
            assert_eq!(
                room.loot.values().map(|l| l.qty).sum::<u32>(),
                expected_loot
            );
            assert!(room
                .loot
                .values()
                .all(|l| l.owner_id.as_deref() == Some("test-player")));
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get("test-player")
                    .unwrap()
                    .save["exp"],
                expected_exp
            );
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
    async fn tam_lo_spectator_cannot_attack_cast_or_be_targeted_by_normal_enemy_ai() {
        let (state, room, enemy) = fixture().await;
        let now = AppState::now_ms();
        {
            let mut r = room.write().await;
            let e = r.enemies.get_mut(&enemy).unwrap();
            e.atk = 25.0;
            e.speed = 100.0;
            e.last_attack_ms = 0;
            e.aggro_target = Some("test-player".into());
            let p = r.players.get_mut("test-player").unwrap();
            p.save["svActivity"] = json!({"id":"tamlo-spectator-test","kind":"tamlo",
                "active":true,"spectator":true,"map":"tam_lo","khu":1,"end":now+60000});
            p.hp = p.hp_max;
            p.mp = p.mp_max;
            p.sp = p.sp_max;
            p.bp = p.bp_max;
            enroll_combat_player(&state, p);
        }
        let before = {
            let r = room.read().await;
            let p = &r.players["test-player"];
            (
                p.hp,
                p.mp,
                p.sp,
                p.bp,
                p.save.clone(),
                p.skill_ready_at.clone(),
            )
        };
        handle_attack(&state, &room, "test-player", &json!({"targetId":enemy})).await;
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"loi_chuong","targetId":enemy}),
        )
        .await;
        {
            let r = room.read().await;
            let p = &r.players["test-player"];
            assert_eq!(
                (
                    p.hp,
                    p.mp,
                    p.sp,
                    p.bp,
                    p.save.clone(),
                    p.skill_ready_at.clone()
                ),
                before
            );
            assert!(r.combat_effects.is_empty());
            assert_eq!(r.enemies[&enemy].hp, 100_000.0);
        }
        tick_room(&state, room.clone(), now + 100, 1.0).await;
        let r = room.read().await;
        let p = &r.players["test-player"];
        assert_eq!(
            (p.hp, p.mp, p.sp, p.bp),
            (before.0, before.1, before.2, before.3)
        );
        assert_eq!(r.enemies[&enemy].hp, 100_000.0);
        assert_eq!(r.enemies[&enemy].last_attack_ms, 0);
        assert_ne!(
            r.enemies[&enemy].aggro_target.as_deref(),
            Some("test-player")
        );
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

const BOSS_MIDFIGHT: &str = "__boss_midfight";
const BOSS_MIDFIGHT_RECEIPTS: &str = "svBossMidfightReceipts";

/// Room encounters restart at full health after process restart. A per-life
/// token prevents repeated crossings during that encounter, while the bounded
/// account receipt makes publishing its ground loot part of the combat commit.
async fn spawn_boss_midfight_loot(
    state: &Arc<AppState>,
    room: &mut MapRoom,
    attacker_id: &str,
    enemy_id: &str,
    hp_before: f64,
    now_ms: i64,
) {
    let Some(enemy) = room.enemies.get(enemy_id) else {
        return;
    };
    if !enemy.natural_spawn || enemy.enemy_type != "song_duc_ma_bao" || hp_before <= enemy.hp {
        return;
    }
    let (kind, hp, hp_max, x, y) = (
        enemy.enemy_type.clone(),
        enemy.hp,
        enemy.hp_max,
        enemy.x,
        enemy.y,
    );
    let multiplier = state.config.read().await.rates.item_drop_chance_multiplier;
    let ledger = room
        .social_runtime
        .entry(BOSS_MIDFIGHT.into())
        .or_insert_with(|| json!({}));
    if !ledger.is_object() {
        *ledger = json!({});
    }
    let life = ledger
        .as_object_mut()
        .unwrap()
        .entry(enemy_id)
        .or_insert_with(|| json!({"id":uuid::Uuid::new_v4().to_string()}));
    if !life.is_object() || life["id"].as_str().is_none() {
        *life = json!({"id":uuid::Uuid::new_v4().to_string()});
    }
    let drops = boss_loot::phong_song_duc(
        &state.game_data,
        &kind,
        true,
        hp_before,
        hp,
        hp_max,
        life,
        multiplier,
        rand::random,
    );
    if drops.is_empty() {
        return;
    }
    let life_id = life["id"].as_str().unwrap().to_owned();
    let Some(player) = room.players.get_mut(attacker_id) else {
        return;
    };
    if !player.save["flags"].is_object() {
        player.save["flags"] = json!({});
    }
    let receipts = &mut player.save["flags"][BOSS_MIDFIGHT_RECEIPTS];
    if !receipts.is_array() {
        *receipts = json!([]);
    }
    let receipts = receipts.as_array_mut().unwrap();
    if receipts
        .iter()
        .any(|receipt| receipt["id"].as_str() == Some(&life_id))
    {
        return;
    }
    receipts.push(json!({"id":life_id,"at":now_ms,"enemy":enemy_id,
        "map":room.map_id,"khu":room.khu,"item":"phong_song_duc"}));
    if receipts.len() > 128 {
        receipts.drain(..receipts.len() - 128);
    }

    let mut spawned = Vec::with_capacity(drops.len());
    for (item_id, qty) in drops {
        let id = state.next_loot_id();
        let loot = GroundLoot {
            id: id.clone(),
            item_id,
            qty,
            x,
            y,
            owner_id: Some(attacker_id.to_owned()),
            expires_at_ms: now_ms + LOOT_EXPIRE_SECS * 1000,
        };
        spawned.push(loot.to_json());
        room.loot.insert(id, loot);
    }
    broadcast_combat(
        Some(state),
        room,
        &json!({"op":"loot","l":spawned}),
        &[attacker_id, enemy_id],
        now_ms,
    );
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
    let mut killed_info = None;
    let hp_before = room.enemies.get(enemy_id).map_or(0.0, |enemy| enemy.hp);
    if dmg > 0.0 {
        enemy_controls::wake_positive(room, enemy_id, now_ms);
    }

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
            killed_info = Some(e.clone());
        }
    }
    if let Some((kind, natural, actual)) = room.enemies.get(enemy_id).and_then(|enemy| {
        let actual = (hp_before - enemy.hp).max(0.0);
        (enemy.is_boss && actual > 0.0)
            .then(|| (enemy.enemy_type.clone(), enemy.natural_spawn, actual))
    }) {
        if let Some(attacker) = room.players.get_mut(attacker_id) {
            crate::systems::social_activities::record_ranking_boss_damage(
                &mut attacker.save,
                &kind,
                natural,
                actual,
                now_ms,
            );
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

    broadcast_combat(
        Some(state),
        room,
        &json!({
            "op": "hit",
            "id": enemy_id,
            "dmg": dmg.round() as i32,
            "by": attacker_id
        }),
        &[attacker_id, enemy_id],
        now_ms,
    );

    spawn_boss_midfight_loot(state, room, attacker_id, enemy_id, hp_before, now_ms).await;

    if let Some(killed) = killed_info {
        let stones_base = killed.stones_base(&state.world_data);
        let (eid, etype, ex, ey, base_exp, is_boss) = (
            killed.id,
            killed.enemy_type,
            killed.x,
            killed.y,
            killed.exp,
            killed.is_boss,
        );
        let cfg = state.config.read().await;
        // Public Phong Địa grades multiply ambient cultivation in this room.
        // Fixed quest/mail rewards deliberately do not pass through this path.
        let territory_multiplier =
            crate::systems::social_competitions::territory_exp_multiplier(&room.map_id, room.khu);
        let (lam_lang_exp, lam_lang_loot) = room
            .players
            .get(attacker_id)
            .map(|p| {
                (
                    crate::systems::social_activities::lam_lang_exp_multiplier(state, p, now_ms),
                    crate::systems::social_activities::lam_lang_loot_multiplier(state, p, now_ms),
                )
            })
            .unwrap_or((1.0, 1.0));
        let exp_gain = ((base_exp as f64)
            * cfg.rates.exp_kill_multiplier
            * territory_multiplier
            * lam_lang_exp)
            .round()
            .max(1.0) as i64;
        let stones_gain = (stones_base * cfg.rates.stones_drop_multiplier)
            .round()
            .max(1.0) as i64;
        let drop_multiplier = cfg.rates.item_drop_chance_multiplier * lam_lang_loot;
        let loot_qty = scaled_loot_quantity(drop_multiplier, rand::random());
        let mut drops = crate::state::enemy_variants::material_drops(
            &state.game_data,
            &etype,
            killed.mutant,
            killed.natural_spawn,
            drop_multiplier,
            rand::random,
        );
        drops.extend(quest_loot::material_drops(
            &state.game_data,
            &etype,
            killed.natural_spawn,
            drop_multiplier,
            rand::random,
        ));
        drops.extend(boss_loot::material_drops(
            &state.game_data,
            &etype,
            killed.natural_spawn,
            drop_multiplier,
            rand::random,
        ));
        let gender = room
            .players
            .get(attacker_id)
            .and_then(|player| player.appearance["gender"].as_str())
            .unwrap_or("male");
        drops.extend(plan_public_rare_loot(
            state,
            gender,
            &etype,
            killed.natural_spawn,
            drop_multiplier,
            rand::random,
        ));
        if let Some(player) = room.players.get(attacker_id) {
            // Public quest drops go straight to the bag. Our owned ground
            // loot must count as pending possession until pickup, otherwise
            // rapid kills could duplicate keys/fragments or starve the bone
            // fallback behind another fragment that is already on the floor.
            let mut quest_save = std::borrow::Cow::Borrowed(&player.save);
            for loot in room.loot.values().filter(|loot| {
                loot.owner_id.as_deref() == Some(attacker_id)
                    && loot.expires_at_ms > now_ms
                    && matches!(
                        loot.item_id.as_str(),
                        "manh_bi_tich_ha"
                            | "thach_giap_tinh_hach"
                            | "manh_giay_am_hieu_1"
                            | "manh_giay_am_hieu_2"
                            | "manh_giay_am_hieu_3"
                    )
            }) {
                add_bag_item(quest_save.to_mut(), &loot.item_id, 1);
            }
            drops.extend(quest_loot::quest_drops(
                &state.game_data,
                &state.world_data,
                &room.map_id,
                quest_save.as_ref(),
                &etype,
                killed.natural_spawn,
                drop_multiplier,
                rand::random,
            ));
        }
        drop(cfg);

        broadcast_combat(
            Some(state),
            room,
            &json!({
                "op": "kill",
                "id": eid,
                "by": attacker_id,
                "exp": exp_gain
            }),
            &[attacker_id, &eid],
            now_ms,
        );

        // The baseline is one guaranteed drop. Whole multiples grant extra
        // rolls; a fractional multiple is the chance of one additional item.
        // Stack identical rolls into one entity, preserving normal ownership
        // and pickup rules without flooding the room with extra entities.
        if loot_qty > 0 {
            let core = killed
                .natural_spawn
                .then(|| boss_loot::core(&etype))
                .flatten()
                .filter(|item| state.game_data["ITEMS"][*item].is_object());
            let item = core
                .map(str::to_owned)
                .unwrap_or_else(|| choose_loot_for_enemy(&etype, is_boss));
            drops.push((item, loot_qty));
        }
        let mut spawned_loot = Vec::new();
        for (drop_item, qty) in drops {
            let loot_id = state.next_loot_id();
            let gl = GroundLoot {
                id: loot_id.clone(),
                item_id: drop_item,
                qty,
                x: ex,
                y: ey,
                owner_id: Some(attacker_id.to_string()),
                expires_at_ms: now_ms + LOOT_EXPIRE_SECS * 1000,
            };
            room.loot.insert(loot_id, gl.clone());
            spawned_loot.push(gl.to_json());
        }
        if !spawned_loot.is_empty() {
            broadcast_combat(
                Some(state),
                room,
                &json!({"op":"loot","l":spawned_loot}),
                &[attacker_id, &eid],
                now_ms,
            );
        }

        // Update killer's EXP, stones, kills, and quest progress
        let mut observer_fx = Vec::new();
        if let Some(p) = room.players.get_mut(attacker_id) {
            passives::on_monster_kill(state, p, now_ms, &mut observer_fx);
            crate::systems::social_activities::record_enemy_kill(state, &mut p.save, &etype);
            crate::systems::inventory::record_quest_monster_kill(
                &mut p.save,
                &etype,
                killed.mutant,
                killed.natural_spawn,
            );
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
        passives::fanout(Some(state), room, observer_fx, now_ms);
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

async fn tick_global_systems(state: &Arc<AppState>, now_ms: i64) {
    crate::systems::tournament::tick(state, now_ms).await;
    crate::systems::social_competitions::tick_ladder(state, now_ms).await;
    crate::systems::social_competitions::tick_territory(state, now_ms).await;
    crate::systems::social_activities::tick_rankings(state, now_ms).await;
}

// A room may wait on a durable save while retaining its authoritative write
// lock. Bound the jobs, but never put that wait in the dispatcher or queue a
// second simulation step for the same room. The cursor gives later rooms a
// turn even when there are more rooms than available worker slots.
const MAX_ROOM_TICK_JOBS: usize = 32;

struct RoomTickScheduler {
    jobs: JoinSet<String>,
    active: HashMap<String, Id>,
    pending: VecDeque<(String, Arc<tokio::sync::RwLock<MapRoom>>)>,
    frame: Option<(i64, f64)>,
    cursor: Option<String>,
    limit: usize,
    closed: bool,
}

impl RoomTickScheduler {
    fn new(limit: usize) -> Self {
        assert!(limit > 0);
        Self {
            jobs: JoinSet::new(),
            active: HashMap::new(),
            pending: VecDeque::new(),
            frame: None,
            cursor: None,
            limit,
            closed: false,
        }
    }

    fn finish(&mut self, result: Result<String, JoinError>) {
        match result {
            Ok(key) => {
                self.active.remove(&key);
            }
            Err(error) => {
                let id = error.id();
                self.active.retain(|_, active_id| *active_id != id);
                tracing::error!(%error, "Authoritative room tick failed");
            }
        }
    }

    fn reap_finished(&mut self) {
        while let Some(result) = self.jobs.try_join_next() {
            self.finish(result);
        }
    }

    fn dispatch(&mut self, state: &Arc<AppState>, now_ms: i64, meditation_multiplier: f64) {
        self.reap_finished();
        if self.closed || *state.shutdown_receiver().borrow() {
            return;
        }
        let mut rooms: Vec<_> = state
            .rooms
            .iter()
            .map(|entry| (entry.key().clone(), entry.value().clone()))
            .filter(|(key, _)| !self.active.contains_key(key))
            .collect();
        rooms.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        let start = self
            .cursor
            .as_ref()
            .and_then(|cursor| rooms.iter().position(|(key, _)| key > cursor))
            .unwrap_or(0);
        rooms.rotate_left(start);
        // Replace any unstarted steps from the previous frame. There is never
        // more than one frame of pending work, even under sustained overload.
        self.pending = rooms.into();
        self.frame = Some((now_ms, meditation_multiplier));
        self.fill_slots(state);
    }

    fn fill_slots(&mut self, state: &Arc<AppState>) {
        if self.closed
            || *state.shutdown_receiver().borrow()
            || state
                .postgres_storage
                .as_ref()
                .is_some_and(|storage| storage.authority_lost())
        {
            self.pending.clear();
            return;
        }
        let Some((now_ms, meditation_multiplier)) = self.frame else {
            return;
        };
        while self.active.len() < self.limit {
            let Some((key, room)) = self.pending.pop_front() else {
                break;
            };
            if self.active.contains_key(&key) {
                continue;
            }
            let tick_state = state.clone();
            let task_key = key.clone();
            let task = self.jobs.spawn(async move {
                tick_room(&tick_state, room, now_ms, meditation_multiplier).await;
                task_key
            });
            self.active.insert(key.clone(), task.id());
            self.cursor = Some(key);
        }
    }

    async fn drain(&mut self) {
        self.closed = true;
        self.pending.clear();
        while let Some(result) = self.jobs.join_next().await {
            self.finish(result);
        }
        debug_assert!(self.active.is_empty());
    }
}

async fn finish_housekeeping(task: &mut Option<JoinHandle<()>>) {
    if let Some(task) = task.take() {
        if let Err(error) = task.await {
            tracing::error!(%error, "Global world housekeeping failed");
        }
    }
}

/// Drive independent authoritative rooms without a world-wide persistence
/// barrier. Busy rooms miss their next step instead of accumulating catch-up
/// work. Existing wall-clock deadlines still use the frame's authoritative time.
pub async fn run_world(state: Arc<AppState>) {
    crate::systems::inventory::bootstrap_fishing_room(&state, AppState::now_ms());
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut shutdown = state.shutdown_receiver();
    let mut rooms = RoomTickScheduler::new(MAX_ROOM_TICK_JOBS);
    let mut housekeeping: Option<JoinHandle<()>> = None;
    let mut meditation_multiplier = state.config.read().await.rates.exp_meditate_multiplier;
    loop {
        tokio::select! {
            biased;
            _ = shutdown.changed() => break,
            _ = interval.tick() => {}
            Some(completed) = rooms.jobs.join_next(), if !rooms.jobs.is_empty() => {
                rooms.finish(completed);
                rooms.fill_slots(&state);
                continue;
            }
        }
        if *shutdown.borrow()
            || state
                .postgres_storage
                .as_ref()
                .is_some_and(|storage| storage.authority_lost())
        {
            break;
        }
        if let Ok(config) = state.config.try_read() {
            meditation_multiplier = config.rates.exp_meditate_multiplier;
        }
        if housekeeping.as_ref().is_some_and(JoinHandle::is_finished) {
            finish_housekeeping(&mut housekeeping).await;
        }
        let now_ms = AppState::now_ms();
        if housekeeping.is_none() {
            let global_state = state.clone();
            housekeeping = Some(tokio::spawn(async move {
                // Preserve the ordering of global competition systems. None of
                // their room/SQL waits can stop the room dispatcher.
                tick_global_systems(&global_state, now_ms).await;
                if now_ms / 100 % 3 == 0 {
                    crate::systems::multiplayer::sync_parties(&global_state).await;
                }
            }));
        }
        rooms.dispatch(&state, now_ms, meditation_multiplier);
    }
    // Never cancel a staged commit. Main awaits this task before its final
    // checkpoint and also joins the independently awaited periodic checkpoint.
    rooms.drain().await;
    finish_housekeeping(&mut housekeeping).await;
}

/// Deterministic single-step helper for simulation tests. Production uses the
/// bounded, non-overlapping dispatcher above rather than this serial barrier.
#[cfg(test)]
pub async fn tick_world(state: &Arc<AppState>) {
    let now_ms = AppState::now_ms();
    crate::systems::inventory::bootstrap_fishing_room(state, now_ms);
    let meditation_multiplier = state.config.read().await.rates.exp_meditate_multiplier;
    tick_global_systems(state, now_ms).await;

    let room_arcs: Vec<Arc<tokio::sync::RwLock<MapRoom>>> =
        state.rooms.iter().map(|r| r.value().clone()).collect();

    for room_arc in room_arcs {
        tick_room(state, room_arc, now_ms, meditation_multiplier).await;
    }
    // No room lock may be held while visiting parties in other rooms.
    if now_ms / 100 % 3 == 0 {
        crate::systems::multiplayer::sync_parties(state).await;
    }
}

async fn tick_room(
    state: &Arc<AppState>,
    room_arc: Arc<tokio::sync::RwLock<MapRoom>>,
    now_ms: i64,
    meditation_multiplier: f64,
) {
    let dt = 0.1_f64; // 10Hz; no accumulated catch-up on a slow durable commit.
    let mut room = room_arc.write().await;
    // Lock contention never replays an old frame's expired deadlines.
    let now_ms = now_ms.max(AppState::now_ms());
    if !flush_pending_combat(state, &mut room) {
        return;
    }
    crate::systems::social_competitions::tick(state, &mut room, now_ms);
    crate::systems::social_activities::tick_encounters(state, &mut room, now_ms);
    crate::systems::inventory::tick_fishing(state, &mut room, now_ms);
    crate::systems::formation::tick(state, &mut room, now_ms);
    crate::systems::formation::tick_effects(state, &mut room, now_ms).await;
    tick_effects(state, &mut room, now_ms).await;
    if !flush_pending_combat(state, &mut room) {
        return;
    }
    if room.players.is_empty() {
        return;
    }
    let mut simulation = CombatDraft::new(&room);
    {
        let mut room = &mut simulation.room;
        crate::systems::social_activities::tick_world_status(state, &mut room, now_ms);
        crate::systems::social_activities::tick_companions(state, &mut room, now_ms).await;
        let cur_sq = room.snap_sq;
        crate::systems::multiplayer::tick_duels(&mut room, now_ms);

        // 1. Update players (meditation, passive regen, downed revive timer)
        let mut state_updates: Vec<String> = Vec::new();
        let mut observer_fx = Vec::new();
        // Use the authoritative room, not a client's save or a stale player map.
        let room_territory_multiplier =
            crate::systems::social_competitions::territory_exp_multiplier(&room.map_id, room.khu);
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
                p.bp = (p.bp + 18.0 * dt * shield_healing_multiplier(p, now_ms)).min(p.bp_max);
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
                    p.bp = (p.bp + 10.0 * dt * shield_healing_multiplier(p, now_ms)).min(p.bp_max);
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
        passives::fanout(Some(state), &room, observer_fx, now_ms);

        for pid in state_updates {
            if let Some(p) = room.players.get_mut(&pid) {
                push_player_state(p, "meditate", None);
            }
        }

        doc_stacks::tick(state, &mut room, now_ms).await;
        doc_skills::tick(state, &mut room, now_ms).await;
        hon_swarms::tick(state, &mut room, now_ms).await;
        puppets::tick(state, &mut room, now_ms, dt).await;

        // 2. Update enemies (respawn, DoTs, chase, attack)
        let mut newly_spawned: Vec<Value> = Vec::new();
        let mut reset_midfight = Vec::new();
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

        let mut player_positions: HashMap<String, (f64, f64, bool)> = room
            .players
            .iter()
            .filter(|(_, p)| !crate::systems::tournament::is_spectator(p))
            .map(|(id, p)| (id.clone(), (p.x, p.y, p.downed)))
            .collect();
        player_positions.extend(puppets::target_positions(state, &room, now_ms));

        let enemy_motion: HashMap<_, _> = room
            .enemies
            .values()
            .map(|enemy| {
                let target = enemy.aggro_target.as_deref().and_then(|id| {
                    player_positions
                        .get(id)
                        .and_then(|(x, y, downed)| (!*downed).then_some((*x, *y)))
                });
                (
                    enemy.id.clone(),
                    enemy_controls::motion(
                        &room,
                        &enemy.id,
                        enemy.x,
                        enemy.y,
                        enemy.speed,
                        enemy.spawn_x,
                        enemy.spawn_y,
                        target,
                        now_ms,
                        dt,
                    ),
                )
            })
            .collect();
        let map = room.map_id.clone();
        let native_lam_lang = map == "lam_lang"
            && room
                .players
                .values()
                .any(|p| p.save["svActivity"]["nativeLamLang"] == true);

        for (_eid, e) in room.enemies.iter_mut() {
            if e.enemy_type.starts_with("tieu_xa_") || e.enemy_type == "pd_bia" {
                continue;
            }
            if e.dead {
                if now_ms >= e.respawn_at_ms {
                    reset_midfight.push(e.id.clone());
                    e.dead = false;
                    e.reroll_variant(&state.game_data, &state.world_data, rand::random());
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
            if e.enemy_type == "lt_phan_than"
                || (map == "tam_lo" && e.enemy_type.starts_with("tl_"))
                || (native_lam_lang
                    && (e.id.starts_with("ll_")
                        || (e.id.starts_with("act:") && e.id.contains(":ll:"))))
            {
                // Native battle AI owns its canonical position and animation.
                // The ordinary loop only advances shared status timers.
                continue;
            }
            let control = enemy_motion.get(&e.id);
            let rooted = control.is_some_and(|control| control.rooted);
            if let Some(control) = control.filter(|control| control.suppress_attacks) {
                let before = (e.x, e.y);
                if let Some((x, y)) = control.forced {
                    if !point_blocked(state, &map, x, e.y, false)
                        && !crate::systems::formation::blocks_walls(&walls, e.x, e.y, x, e.y)
                    {
                        e.x = x;
                    }
                    if !point_blocked(state, &map, e.x, y, false)
                        && !crate::systems::formation::blocks_walls(&walls, e.x, e.y, e.x, y)
                    {
                        e.y = y;
                    }
                }
                let (dx, dy) = (e.x - before.0, e.y - before.1);
                if dx != 0.0 || dy != 0.0 {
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
                }
                e.state = if (e.x - before.0).hypot(e.y - before.1) > 0.0 {
                    "walk".into()
                } else {
                    "idle".into()
                };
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
                        if dist > e.range + 8.0 && e.speed > 0.0 && !rooted {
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
                if dist > 2.0 && e.speed > 0.0 && !rooted {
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

        if let Some(ledger) = room
            .social_runtime
            .get_mut(BOSS_MIDFIGHT)
            .and_then(Value::as_object_mut)
        {
            for id in reset_midfight {
                ledger.remove(&id);
            }
        }
        for sp in newly_spawned {
            let enemy = sp["id"].as_str().unwrap_or("").to_owned();
            broadcast_combat(
                Some(state),
                &room,
                &json!({ "op": "spawn", "e": sp }),
                &[&enemy],
                now_ms,
            );
        }

        for (target_pid, by_eid, raw_atk) in player_hurts {
            let raw_atk = raw_atk * doc_stacks::outgoing_multiplier(state, &room, &by_eid, now_ms);
            if puppets::hurt(
                state,
                &mut room,
                &target_pid,
                raw_atk.round().max(1.0),
                now_ms,
            ) {
                continue;
            }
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

        puppets::broadcast(state, &mut room, now_ms);
        hon_swarms::broadcast(state, &mut room, now_ms);

        // 3. Clean up expired ground loot
        let expired_loot: Vec<_> = room
            .loot
            .iter()
            .filter(|(_, l)| now_ms >= l.expires_at_ms)
            .map(|(id, loot)| (id.clone(), loot.owner_id.clone()))
            .collect();
        for (lid, owner) in expired_loot {
            room.loot.remove(&lid);
            if lid.starts_with("hacthi-cargo:") {
                room.social_runtime.remove(&lid);
            }
            let actors: Vec<_> = owner.as_deref().into_iter().collect();
            broadcast_combat(
                Some(state),
                &room,
                &json!({ "op": "loot_gone", "id": lid }),
                &actors,
                now_ms,
            );
        }
    }
    if !simulation.publish(state, &mut room, "world.tick") {
        return;
    }

    // 4. Replicate changed fields at 10Hz using the client's native codec.
    // Periodic full keyframes and forced rebases preserve resync/epoch safety.
    room.snap_sq += 1;
    let sq = room.snap_sq;
    if room.map_id == "tam_ma"
        || room.map_id == "tam_lo"
        || room.map_id == "linh_thu"
        || room.map_id == "hu_thien_3"
        || matches!(
            room.map_id.as_str(),
            "vet_nut_1" | "vet_nut_2" | "vet_nut_3" | "vet_nut_4" | "vet_nut_5"
        )
    {
        // Activity sight differs by recipient and can change while nobody moves.
        // Full keyframes remove newly hidden actors without sharing a baseline
        // that could disclose another participant's private visibility set.
        for player in room.players.values() {
            let pf = crate::systems::social_activities::world_players_for(
                state, &room, &player.id, now_ms,
            );
            let ef = world_enemies_for(state, &room, &player.id, now_ms);
            let _ = player.tx.send(
                json!({"op":"snap2","full":true,"sq":sq,"t":now_ms,
                    "ep":player.map_epoch,"pf":pf,"ef":ef})
                .to_string(),
            );
        }
        return;
    }
    let ef: Vec<Value> = room
        .enemies
        .values()
        .map(|e| {
            let mut out =
                crate::systems::social_activities::activity_enemy_snapshot(&room, e, now_ms);
            out["dk"] = json!(doc_stacks::highest(&room, &e.id, now_ms) > 0);
            out
        })
        .collect();
    let pf: Vec<Value> = room
        .players
        .values()
        .filter(|p| crate::systems::social_activities::tam_ma_visible_in_world(&room, p))
        .map(|p| crate::systems::social_activities::tam_ma_world_player(&room, p))
        .collect();
    let Some(snapshot) = room.snapshot_cache.build_if_changed(sq, now_ms, pf, ef) else {
        return;
    };

    for p in room.players.values() {
        let _ = p.tx.send(snapshot.for_epoch(p.map_epoch));
    }
}

#[cfg(test)]
mod scheduler_tests {
    use super::*;
    use crate::state::test_support;

    async fn populated_rooms(
        count: u32,
    ) -> (Arc<AppState>, Vec<Arc<tokio::sync::RwLock<MapRoom>>>) {
        let state = test_support::state();
        let mut rooms = Vec::new();
        for khu in 1..=count {
            let mut player = test_support::player(&state);
            player.id = format!("scheduler-player-{khu}");
            player.user_id = player.id.clone();
            player.khu = khu;
            enroll_combat_player(&state, &player);
            let room = state.get_or_create_room("tan_vien", khu);
            room.write().await.players.insert(player.id.clone(), player);
            rooms.push(room);
        }
        (state, rooms)
    }

    async fn wait_for_snapshot(room: &Arc<tokio::sync::RwLock<MapRoom>>, expected: u64) {
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                if room.read().await.snap_sq >= expected {
                    return;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("independent room must keep progressing");
    }

    #[tokio::test]
    async fn blocked_room_does_not_stop_other_rooms_or_queue_duplicate_ticks() {
        let (state, rooms) = populated_rooms(2).await;
        let blocked = rooms[0].write().await;
        let mut scheduler = RoomTickScheduler::new(2);
        let now = AppState::now_ms();
        scheduler.dispatch(&state, now, 1.0);
        let blocked_task = scheduler.active["tan_vien:1"];
        for expected in 1..=4 {
            wait_for_snapshot(&rooms[1], expected).await;
            assert_eq!(rooms[1].read().await.snap_sq, expected);
            assert_eq!(blocked.snap_sq, 0);
            assert_eq!(scheduler.active["tan_vien:1"], blocked_task);
            assert!(scheduler.active.len() <= 2);
            if expected < 4 {
                scheduler.dispatch(&state, now + expected as i64 * 100, 1.0);
            }
        }

        let drained = tokio::spawn(async move {
            scheduler.drain().await;
            scheduler
        });
        tokio::task::yield_now().await;
        assert!(
            !drained.is_finished(),
            "shutdown must await the held room job"
        );
        drop(blocked);
        let mut scheduler = tokio::time::timeout(Duration::from_secs(2), drained)
            .await
            .unwrap()
            .unwrap();
        assert!(scheduler.active.is_empty());
        assert!(scheduler.pending.is_empty());
        assert_eq!(rooms[0].read().await.snap_sq, 1);
        assert_eq!(rooms[1].read().await.snap_sq, 4);
        scheduler.dispatch(&state, now + 500, 1.0);
        assert!(
            scheduler.jobs.is_empty(),
            "a drained scheduler stays closed"
        );
    }

    #[tokio::test]
    async fn bounded_slots_complete_more_rooms_than_the_limit_in_one_frame() {
        let (state, rooms) = populated_rooms(7).await;
        let mut scheduler = RoomTickScheduler::new(2);
        scheduler.dispatch(&state, AppState::now_ms(), 1.0);
        assert_eq!(scheduler.active.len(), 2);
        assert_eq!(scheduler.pending.len(), 5);
        tokio::time::timeout(Duration::from_secs(2), async {
            while let Some(completed) = scheduler.jobs.join_next().await {
                scheduler.finish(completed);
                scheduler.fill_slots(&state);
                assert!(scheduler.active.len() <= 2);
            }
        })
        .await
        .unwrap();
        assert!(scheduler.pending.is_empty());
        for room in rooms {
            assert_eq!(room.read().await.snap_sq, 1);
        }
    }

    #[tokio::test]
    async fn saturated_frames_rotate_pending_rooms_and_discard_old_work() {
        let (state, rooms) = populated_rooms(4).await;
        let mut blocked = Vec::new();
        for room in &rooms {
            blocked.push(room.clone().write_owned().await);
        }
        let mut scheduler = RoomTickScheduler::new(1);
        let now = AppState::now_ms();
        scheduler.dispatch(&state, now, 1.0);
        assert!(scheduler.active.contains_key("tan_vien:1"));
        for step in 1..=5 {
            scheduler.dispatch(&state, now + step * 100, 1.0);
            assert_eq!(scheduler.active.len(), 1);
            assert_eq!(scheduler.pending.len(), 3);
            assert_eq!(scheduler.pending.front().unwrap().0, "tan_vien:2");
        }
        drop(blocked.remove(0));
        let completed = tokio::time::timeout(Duration::from_secs(2), scheduler.jobs.join_next())
            .await
            .unwrap()
            .unwrap();
        scheduler.finish(completed);
        scheduler.fill_slots(&state);
        assert!(scheduler.active.contains_key("tan_vien:2"));
        assert!(!scheduler.active.contains_key("tan_vien:1"));
        drop(blocked);
        while let Some(completed) = scheduler.jobs.join_next().await {
            scheduler.finish(completed);
            scheduler.fill_slots(&state);
        }
        for room in rooms {
            assert_eq!(room.read().await.snap_sq, 1, "no stale frame is replayed");
        }
    }

    #[tokio::test]
    async fn production_world_keeps_independent_rooms_live_and_joins_on_shutdown() {
        let (state, rooms) = populated_rooms(2).await;
        let blocked = rooms[0].write().await;
        let world = tokio::spawn(run_world(state.clone()));
        wait_for_snapshot(&rooms[1], 3).await;
        assert_eq!(blocked.snap_sq, 0);
        state.begin_shutdown();
        tokio::task::yield_now().await;
        assert!(!world.is_finished(), "in-flight room commit must be joined");
        drop(blocked);
        tokio::time::timeout(Duration::from_secs(2), world)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(rooms[0].read().await.snap_sq, 1);
        let final_sq = rooms[1].read().await.snap_sq;
        tokio::time::sleep(Duration::from_millis(120)).await;
        assert_eq!(rooms[1].read().await.snap_sq, final_sq);
    }
}
