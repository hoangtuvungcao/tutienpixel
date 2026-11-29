//! Public DocTu.TANG/HU_KIM rules. Counts and absolute schedules are owned by
//! the caster's durable combat draft; native `act/doc` frames are projections.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const SAVE: &str = "svDocTu";

#[derive(Default, Deserialize, Serialize)]
struct Runtime {
    #[serde(default)]
    ep: u32,
    #[serde(default)]
    map: String,
    #[serde(default)]
    khu: u32,
    #[serde(default)]
    targets: BTreeMap<String, Stack>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Stack {
    n: u32,
    until: i64,
    unit: f64,
    next: i64,
    human: bool,
    target_ep: Option<u32>,
}

fn rule(state: &AppState, group: &str, key: &str, fallback: f64) -> f64 {
    state.world_data["DocTu"][group][key]
        .as_f64()
        .filter(|n| n.is_finite() && *n > 0.0)
        .unwrap_or(fallback)
}

fn read(p: &OnlinePlayer) -> Runtime {
    serde_json::from_value(p.save[SAVE].clone()).unwrap_or_default()
}

fn context(p: &OnlinePlayer, room: &MapRoom, r: &Runtime) -> bool {
    r.ep == p.map_epoch
        && r.map == p.map_id
        && r.khu == p.khu
        && p.map_id == room.map_id
        && p.khu == room.khu
        && !p.downed
        && !crate::systems::tournament::is_spectator(p)
}

fn store(p: &mut OnlinePlayer, r: &Runtime) {
    if r.targets.is_empty() {
        if let Some(save) = p.save.as_object_mut() {
            save.remove(SAVE);
        }
    } else {
        p.save[SAVE] = serde_json::to_value(r).expect("serializable DocTu runtime");
    }
}

fn valid(state: &AppState, room: &MapRoom, owner: &str, target: &str, s: &Stack, now: i64) -> bool {
    if s.human {
        room.players.get(target).is_some_and(|p| {
            !p.downed
                && !crate::systems::tournament::is_spectator(p)
                && p.map_id == room.map_id
                && p.khu == room.khu
                && s.target_ep == Some(p.map_epoch)
                && can_pvp(state, room, owner, target, now)
                && crate::systems::social_activities::tam_ma_visible_to(state, room, owner, p, now)
        })
    } else {
        room.enemies.get(target).is_some_and(|e| {
            !e.dead
                && !e.enemy_type.starts_with("tieu_xa_")
                && e.enemy_type != "pd_bia"
                && crate::systems::social_activities::enemy_visible(state, room, owner, e, now)
        })
    }
}

pub(super) fn immune(state: &AppState, p: &OnlinePlayer, now: i64) -> bool {
    status_active(p, "immune", now)
        || (status_active(p, "form", now)
            && p.save[COMBAT_STATUS]["form"]["id"]
                .as_str()
                .is_some_and(|id| {
                    state.game_data["Skills_DEFS"][id]["bachDoc"] == true
                        || state.game_data["Skills_DEFS"][id]["bienHinh"]["bachDoc"] == true
                }))
}

fn native(owner: &str, target: &str, s: &Stack, now: i64) -> Value {
    json!({"op":"act","k":"doc","id":owner,"o":target,
        "t":if s.human {"p"} else {"e"},"n":if now<s.until {s.n} else {0},
        "s":(s.until-now).max(0) as f64/1000.0})
}

fn visible(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    owner: &str,
    target: &str,
    s: &Stack,
    now: i64,
) -> bool {
    room.players.get(owner).is_some_and(|p| {
        crate::systems::social_activities::tam_ma_visible_to(state, room, observer, p, now)
    }) && if s.human {
        room.players.get(target).is_some_and(|p| {
            crate::systems::social_activities::tam_ma_visible_to(state, room, observer, p, now)
        })
    } else {
        room.enemies.get(target).is_some_and(|e| {
            crate::systems::social_activities::enemy_visible(state, room, observer, e, now)
        })
    }
}

fn fanout(state: &AppState, room: &MapRoom, owner: &str, target: &str, s: &Stack, now: i64) {
    let packet = native(owner, target, s, now);
    for p in room.players.values() {
        if visible(state, room, &p.id, owner, target, s, now) {
            send_to_player(p, &packet);
        }
    }
}

pub(crate) fn snapshots(state: &AppState, room: &MapRoom, observer: &str, now: i64) -> Vec<Value> {
    let mut owners: Vec<_> = room.players.values().collect();
    owners.sort_by(|a, b| a.id.cmp(&b.id));
    let mut result = Vec::new();
    for p in owners {
        let r = read(p);
        if !context(p, room, &r) {
            continue;
        }
        for (target, s) in &r.targets {
            if s.until > now
                && valid(state, room, &p.id, target, s, now)
                && visible(state, room, observer, &p.id, target, s, now)
            {
                result.push(native(&p.id, target, s, now));
            }
        }
    }
    result
}

pub(super) fn highest(room: &MapRoom, target: &str, now: i64) -> u32 {
    if room.enemies.get(target).is_some_and(|e| e.dead) {
        return 0;
    }
    room.players
        .values()
        .filter_map(|p| {
            let r = read(p);
            context(p, room, &r)
                .then(|| {
                    r.targets
                        .get(target)
                        .filter(|s| {
                            s.until > now
                                && s.n > 0
                                && room
                                    .players
                                    .get(target)
                                    .is_none_or(|p| s.target_ep == Some(p.map_epoch))
                        })
                        .map(|s| s.n)
                })
                .flatten()
        })
        .max()
        .unwrap_or(0)
        .min(10)
}

pub(super) fn owned(room: &MapRoom, owner: &str, target: &str, now: i64) -> u32 {
    room.players
        .get(owner)
        .and_then(|p| {
            let r = read(p);
            context(p, room, &r).then(|| {
                r.targets
                    .get(target)
                    .filter(|s| {
                        s.until > now
                            && room
                                .players
                                .get(target)
                                .is_none_or(|p| s.target_ep == Some(p.map_epoch))
                    })
                    .map(|s| s.n)
                    .unwrap_or(0)
            })
        })
        .unwrap_or(0)
}

/// Explosion consumes only this caster's source and its remaining public DOT.
pub(super) fn consume(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    now: i64,
) -> (u32, f64) {
    let Some(p) = room.players.get(owner) else {
        return (0, 0.0);
    };
    let mut r = read(p);
    if !context(p, room, &r) {
        return (0, 0.0);
    }
    let Some(mut s) = r.targets.remove(target) else {
        return (0, 0.0);
    };
    let n = if s.until > now { s.n } else { 0 };
    let damage = n as f64
        * s.unit
        * (((s.until - now).max(0) as f64 / 1000.0 - 0.000001)
            .ceil()
            .max(0.0));
    s.until = now;
    store(room.players.get_mut(owner).unwrap(), &r);
    fanout(state, room, owner, target, &s, now);
    doc_skills::consumed(room, owner, target);
    (n, damage)
}

pub(super) fn outgoing_multiplier(state: &AppState, room: &MapRoom, target: &str, now: i64) -> f64 {
    let n = highest(room, target, now);
    let sword = room
        .players
        .get(target)
        .is_some_and(|p| puppets::active_dao(state, p) == Some("chinh"));
    let key = if sword { "huKimKiem" } else { "huKim" };
    let per = state.world_data["ChinhDao"]["DAO_TINH"]["doc"][key]
        .as_f64()
        .unwrap_or_else(|| {
            rule(
                state,
                "HU_KIM",
                if sword { "kiem" } else { "moi" },
                if sword { 0.015 } else { 0.01 },
            )
        });
    (1.0 - n as f64 * per).clamp(0.0, 1.0)
}

pub(super) fn control_multiplier(state: &AppState, p: &OnlinePlayer) -> f64 {
    if puppets::active_dao(state, p) == Some("doc") {
        state.world_data["ChinhDao"]["DAO_TINH"]["doc"]["docThe"]
            .as_f64()
            .or_else(|| state.world_data["DocTu"]["DOC_THE"].as_f64())
            .unwrap_or(0.75)
            .clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Catalog metadata is attached to the real accepted hit, never to cast/aim.
pub(super) fn skill_effect(skill: &Value) -> Value {
    let n = skill["docTang"].as_u64().unwrap_or(0).min(10);
    let original = skill["effect"].clone();
    if skill["dao"] != "doc" || n == 0 {
        return original;
    }
    let mut effects = match original {
        Value::Array(items) => items,
        Value::Null => Vec::new(),
        other => vec![other],
    };
    effects.push(json!({"kind":"doc","n":n}));
    Value::Array(effects)
}

pub(super) fn attach(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    amount: u32,
    power: f64,
    now: i64,
) {
    if amount == 0 || !power.is_finite() {
        return;
    }
    let Some(p) = room.players.get(owner) else {
        return;
    };
    if puppets::active_dao(state, p) != Some("doc") {
        return;
    }
    let mut r = read(p);
    if !context(p, room, &r) {
        r = Runtime {
            ep: p.map_epoch,
            map: p.map_id.clone(),
            khu: p.khu,
            targets: BTreeMap::new(),
        };
    }
    if !context(p, room, &r) {
        return;
    }
    let human = room.players.contains_key(target);
    let mut s = r
        .targets
        .get(target)
        .filter(|s| s.until > now)
        .cloned()
        .unwrap_or(Stack {
            n: 0,
            until: 0,
            unit: 0.0,
            next: now + 1000,
            human,
            target_ep: room.players.get(target).map(|p| p.map_epoch),
        });
    if !valid(state, room, owner, target, &s, now)
        || room
            .players
            .get(target)
            .is_some_and(|p| immune(state, p, now))
    {
        return;
    }
    let cap = rule(state, "TANG", "TRAN_CHU", 8.0) as usize;
    let mut sources: Vec<_> = room
        .players
        .values()
        .filter_map(|p| {
            let other = read(p);
            context(p, room, &other)
                .then(|| {
                    other
                        .targets
                        .get(target)
                        .filter(|s| s.until > now)
                        .map(|s| (p.id.clone(), s.until, s.next))
                })
                .flatten()
        })
        .collect();
    if s.n == 0 {
        if let Some(next) = sources.iter().map(|s| s.2).min() {
            s.next = next;
        }
        sources.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
        if sources.len() >= cap {
            if let Some((id, _, _)) = sources.first() {
                let mut removed = read(&room.players[id]);
                if let Some(mut expired) = removed.targets.remove(target) {
                    expired.until = now;
                    fanout(state, room, id, target, &expired, now);
                }
                store(room.players.get_mut(id).unwrap(), &removed);
            }
        }
    }
    s.n =
        s.n.saturating_add(amount)
            .min(rule(state, "TANG", "MAX", 10.0) as u32);
    s.until = now + (rule(state, "TANG", "HAN", 6.0) * 1000.0) as i64;
    s.unit = s
        .unit
        .max(power.max(0.0) * rule(state, "TANG", "heSo", 0.06));
    r.targets.insert(target.to_owned(), s.clone());
    store(room.players.get_mut(owner).unwrap(), &r);
    fanout(state, room, owner, target, &s, now);
}

pub(super) fn cleanse(state: &AppState, room: &mut MapRoom, target: &str, now: i64) {
    doc_skills::cleanse(room, target);
    let ids: Vec<_> = room.players.keys().cloned().collect();
    for id in ids {
        let mut r = read(&room.players[&id]);
        if let Some(mut s) = r.targets.remove(target) {
            s.until = now;
            store(room.players.get_mut(&id).unwrap(), &r);
            fanout(state, room, &id, target, &s, now);
        }
    }
}

pub(super) async fn tick(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    let mut owners: Vec<_> = room.players.keys().cloned().collect();
    owners.sort();
    for owner in owners {
        let p = &room.players[&owner];
        let mut r = read(p);
        let mut hits = Vec::new();
        let mut cleared = Vec::new();
        let matches = context(p, room, &r);
        let grace = (rule(state, "TANG", "BU", 0.25) * 1000.0) as i64;
        r.targets.retain(|target, s| {
            if !matches
                || !valid(state, room, &owner, target, s, now)
                || room
                    .players
                    .get(target)
                    .is_some_and(|p| immune(state, p, now))
            {
                cleared.push((target.clone(), s.clone()));
                return false;
            }
            if now >= s.next && s.next <= s.until && now < s.until + grace {
                hits.push((target.clone(), s.n as f64 * s.unit));
                s.next = now + 1000;
            }
            if now >= s.until {
                cleared.push((target.clone(), s.clone()));
                false
            } else {
                true
            }
        });
        store(room.players.get_mut(&owner).unwrap(), &r);
        for (target, mut s) in cleared {
            s.until = now;
            fanout(state, room, &owner, &target, &s, now);
        }
        for (target, damage) in hits {
            effects::hit_target_context(
                state,
                room,
                &owner,
                &target,
                damage,
                &Value::Null,
                0.0,
                now,
                true,
            )
            .await;
        }
    }
}

#[cfg(test)]
#[path = "doc_stacks_tests.rs"]
mod tests;
