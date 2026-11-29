//! Public trained Dao swarms: permanent bag creatures, server attack cadence,
//! automatic-combat gate, delayed native animation and normal combat credit.
use super::*;
use serde::{Deserialize, Serialize};

const SAVE: &str = "svHonCombat";
const RANGE: f64 = 320.0;
const IMPACT_DELAY: i64 = 240; // AmHon.TOI: the public outgoing arc reaches its target.

#[derive(Default, Deserialize, Serialize)]
struct Runtime {
    #[serde(default)]
    ep: u32,
    #[serde(default)]
    map: String,
    #[serde(default)]
    khu: u32,
    #[serde(default)]
    dao: String,
    #[serde(default)]
    next: Vec<i64>,
    #[serde(default)]
    a: u64,
    #[serde(default)]
    m: String,
    #[serde(default)]
    mc: bool,
    #[serde(default)]
    last_launch: i64,
    #[serde(default)]
    focus: String,
    #[serde(default)]
    focus_until: i64,
    #[serde(default)]
    pending: Vec<Strike>,
}

#[derive(Deserialize, Serialize)]
struct Strike {
    target: String,
    player: bool,
    at: i64,
    damage: f64,
}

fn count(state: &AppState, p: &OnlinePlayer, dao: &str) -> usize {
    state.world_data["ChinhDao"]["BAY"][dao]
        .as_str()
        .map(|id| bag_item_count(&p.save, id) as usize)
        .unwrap_or(0)
        .min(
            state.world_data["LuyenQuy"]["TRAN_AM_HON"]
                .as_u64()
                .unwrap_or(5) as usize,
        )
}

fn rule(state: &AppState, key: &str, fallback: f64) -> f64 {
    state.world_data["LuyenQuy"][key]
        .as_f64()
        .filter(|n| n.is_finite() && *n > 0.0)
        .unwrap_or(fallback)
}

fn context(p: &OnlinePlayer, r: &Runtime) -> bool {
    r.ep == p.map_epoch && r.map == p.map_id && r.khu == p.khu
}

fn allowed(_state: &AppState, p: &OnlinePlayer, dao: &str) -> bool {
    !p.downed
        && !crate::systems::tournament::is_spectator(p)
        && p.save["flags"]["honTuDong"] == true
        && crate::systems::inventory::realm_at_least(
            p.save["realm"].as_str().unwrap_or("pham_nhan"),
            "truc_co_1",
        )
        && (dao != "chinh" || p.save["satNghiep"].as_f64().unwrap_or(0.0) <= 0.0)
}

fn valid_target(
    state: &AppState,
    room: &MapRoom,
    owner: &str,
    target: &str,
    player: bool,
    now: i64,
) -> bool {
    let Some(p) = room.players.get(owner) else {
        return false;
    };
    let position = if player {
        room.players
            .get(target)
            .filter(|t| {
                !t.downed
                    && t.invuln_until_ms <= now
                    && can_pvp(state, room, owner, target, now)
                    && crate::systems::social_activities::tam_ma_visible_to(
                        state, room, owner, t, now,
                    )
            })
            .map(|t| (t.x, t.y))
    } else {
        room.enemies
            .get(target)
            .filter(|e| {
                !e.dead
                    && crate::systems::social_activities::enemy_visible(state, room, owner, e, now)
            })
            .map(|e| (e.x, e.y))
    };
    position.is_some_and(|(x, y)| {
        (x - p.x).hypot(y - p.y) <= RANGE
            && !crate::systems::formation::blocks_segment(room, p.x, p.y, x, y)
    })
}

pub(super) fn owner_target(state: &AppState, p: &mut OnlinePlayer, target: &str, now: i64) {
    if puppets::active_dao(state, p).is_none_or(|dao| count(state, p, dao) == 0) {
        return;
    }
    // The selected target is observational until a cadence actually launches.
    // Preserve permanent trained counts in bag across death/map/reconnection.
    let mut r: Runtime = serde_json::from_value(p.save[SAVE].clone()).unwrap_or_default();
    r.focus = target.to_owned();
    r.focus_until = now + 6000;
    p.save[SAVE] = serde_json::to_value(r).expect("serializable Dao swarm focus");
}

fn native(p: &OnlinePlayer, r: &Runtime, n: usize, dao: &str) -> Value {
    json!({"o":p.id,"n":n,"a":r.a,"m":r.m,"mc":r.mc,
        "k":dao=="chinh","q":dao=="the","d":dao=="hop","v":dao=="nho",
        "h":dao=="huyet","t":dao=="doc","b":dao=="thien"})
}

pub(crate) fn snapshot(state: &AppState, room: &MapRoom, observer: &str, now: i64) -> Value {
    let mut packet = json!({"op":"hon","act":"bay","l":[],"b":[],"ac":[],
        "ch":[],"mt":[],"tt":[],"hh":[],"nh":[],"ht":[],"dc":[],"tn":[]});
    let mut owners: Vec<_> = room.players.values().collect();
    owners.sort_by(|a, b| a.id.cmp(&b.id));
    for p in owners {
        if p.map_id != room.map_id
            || p.khu != room.khu
            || !crate::systems::social_activities::tam_ma_visible_to(state, room, observer, p, now)
        {
            continue;
        }
        if p.save["satNghiep"].as_f64().unwrap_or(0.0) > 0.0 {
            packet["ac"].as_array_mut().unwrap().push(json!(p.id));
        }
        let Some(dao) = puppets::active_dao(state, p) else {
            continue;
        };
        if let Some(key) = state.world_data["ChinhDao"]["GOI_BAY"][dao].as_str() {
            if let Some(list) = packet.get_mut(key).and_then(Value::as_array_mut) {
                list.push(json!(p.id));
            }
        }
        let n = count(state, p, dao);
        let r: Runtime = serde_json::from_value(p.save[SAVE].clone()).unwrap_or_default();
        if n > 0 && allowed(state, p, dao) && context(p, &r) && r.dao == dao {
            packet["b"]
                .as_array_mut()
                .unwrap()
                .push(native(p, &r, n, dao));
        }
    }
    packet
}

pub(super) fn broadcast(state: &AppState, room: &mut MapRoom, now: i64) {
    let present = room.players.values().any(|p| {
        puppets::active_dao(state, p).is_some() || p.save["satNghiep"].as_f64().unwrap_or(0.0) > 0.0
    });
    let was = room.social_runtime.get("__hon_swarm_visible") == Some(&json!(true));
    if !present && !was {
        return;
    }
    for p in room.players.values() {
        send_to_player(p, &snapshot(state, room, &p.id, now));
    }
    room.social_runtime
        .insert("__hon_swarm_visible".into(), json!(present));
}

pub(super) async fn tick(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    let mut owners: Vec<_> = room.players.keys().cloned().collect();
    owners.sort();
    for owner in owners {
        let p = &room.players[&owner];
        let Some(dao) = puppets::active_dao(state, p).map(str::to_owned) else {
            if let Some(save) = room
                .players
                .get_mut(&owner)
                .and_then(|p| p.save.as_object_mut())
            {
                save.remove(SAVE);
            }
            continue;
        };
        let n = count(state, p, &dao);
        let mut r: Runtime = serde_json::from_value(p.save[SAVE].clone()).unwrap_or_default();
        let before = p.save[SAVE].clone();
        if n == 0 {
            if let Some(save) = room
                .players
                .get_mut(&owner)
                .and_then(|p| p.save.as_object_mut())
            {
                save.remove(SAVE);
            }
            continue;
        }
        if !context(p, &r) || r.dao != dao {
            r.ep = p.map_epoch;
            r.map = p.map_id.clone();
            r.khu = p.khu;
            r.dao = dao.clone();
            r.pending.clear();
            r.m.clear();
            r.mc = false;
        }
        r.next.truncate(n);
        while r.next.len() < n {
            r.next.push(now);
        }
        if !allowed(state, p, &dao) || p.map_id != room.map_id || p.khu != room.khu {
            r.pending.clear();
            r.m.clear();
            r.mc = false;
        } else {
            let selected = if r.focus_until > now {
                [(r.focus.clone(), room.players.contains_key(&r.focus))]
                    .into_iter()
                    .find(|(id, human)| valid_target(state, room, &owner, id, *human, now))
            } else {
                None
            }
            .or_else(|| {
                room.enemies
                    .values()
                    .filter(|e| {
                        e.aggro_target.as_deref() == Some(owner.as_str())
                            && valid_target(state, room, &owner, &e.id, false, now)
                    })
                    .min_by(|a, b| {
                        ((a.x - p.x).hypot(a.y - p.y))
                            .total_cmp(&((b.x - p.x).hypot(b.y - p.y)))
                            .then_with(|| a.id.cmp(&b.id))
                    })
                    .map(|e| (e.id.clone(), false))
            });
            if let Some((target, human)) = selected {
                let damage = (p.atk.max(0.0)
                    * doc_stacks::outgoing_multiplier(state, room, &owner, now)
                    * rule(state, "HE_SO_DAM", 1.5)
                    * if human {
                        rule(state, "HE_SO_NGUOI", 0.5)
                    } else {
                        1.0
                    })
                .floor()
                .max(1.0);
                // Retain each creature's 5s recovery and the shared public
                // NGAN_SACH_DPS ceiling instead of n instant unbounded hits.
                let budget_gap = (damage / (p.atk.max(1.0) * rule(state, "NGAN_SACH_DPS", 1.2))
                    * 1000.0)
                    .ceil() as i64;
                if now >= r.last_launch.saturating_add(budget_gap) {
                    if let Some(index) = r.next.iter().position(|at| *at <= now) {
                        r.next[index] = now + (rule(state, "NHIP_DANH", 5.0) * 1000.0) as i64;
                        r.a = r.a.saturating_add(1);
                        r.m = target.clone();
                        r.mc = human;
                        r.last_launch = now;
                        r.pending.push(Strike {
                            target,
                            player: human,
                            at: now + IMPACT_DELAY,
                            damage,
                        });
                    }
                }
            }
        }
        let mut hits = Vec::new();
        let mut pending = Vec::new();
        for strike in r.pending.drain(..) {
            if strike.at > now {
                pending.push(strike);
            } else if valid_target(state, room, &owner, &strike.target, strike.player, now) {
                hits.push(strike);
            }
        }
        r.pending = pending;
        let after = serde_json::to_value(&r).expect("serializable Dao swarm runtime");
        if before != after {
            room.players.get_mut(&owner).unwrap().save[SAVE] = after;
        }
        for strike in hits {
            let effect = if dao == "doc" {
                json!({"kind":"doc","n":1})
            } else {
                Value::Null
            };
            let power = room.players.get(&owner).map_or(0.0, |p| p.skill_power);
            hit_target(
                state,
                room,
                &owner,
                &strike.target,
                strike.damage,
                &effect,
                power,
                now,
            )
            .await;
        }
    }
}

#[cfg(test)]
#[path = "hon_swarms_tests.rs"]
mod tests;
