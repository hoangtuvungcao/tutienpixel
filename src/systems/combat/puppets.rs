//! Server-owned public KhoiLoi lifecycle and combat. All costs, health and
//! deadlines live in the same durable combat draft as their effects/rewards.
use super::*;
use serde::{Deserialize, Serialize};

const SAVE: &str = "svKhoiLoi";

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct Swarm {
    ep: u32,
    map: String,
    khu: u32,
    #[serde(default)]
    l: Vec<Puppet>,
    #[serde(default)]
    focus: String,
    #[serde(default)]
    focus_until: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Puppet {
    i: String,
    k: usize,
    x: f64,
    y: f64,
    d: i32,
    s: i32,
    a: u64,
    hp: f64,
    until: i64,
    last_attack: i64,
    #[serde(default)]
    attack_at: i64,
    #[serde(default)]
    target: String,
    #[serde(default)]
    attack_target: String,
}

fn rules(state: &AppState) -> &Value {
    &state.world_data["KhoiLoi"]
}

fn rule(state: &AppState, key: &str, fallback: f64) -> f64 {
    rules(state)[key]
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(fallback)
}

fn def(state: &AppState, k: usize) -> Option<&Value> {
    rules(state)["DEFS"].as_array()?.get(k)
}

fn definition<'a>(state: &'a AppState, id: &str) -> Option<(usize, &'a Value)> {
    rules(state)["DEFS"]
        .as_array()?
        .iter()
        .enumerate()
        .find(|(_, def)| def["id"] == id)
}

fn dao_allowed(state: &AppState, player: &OnlinePlayer, definition: &Value) -> bool {
    let Some(dao) = definition["dao"].as_str() else {
        return false;
    };
    // Public ChinhDao.dao resolves actual relics in DAO order. A submitted or
    // stale flags.dao cannot grant control of the opposite path's puppet.
    active_dao(state, player) == Some(dao)
}

pub(super) fn active_dao<'a>(state: &'a AppState, player: &OnlinePlayer) -> Option<&'a str> {
    state.world_data["ChinhDao"]["DAO"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .find(|candidate| {
            state.world_data["ChinhDao"]["VAT"][*candidate]
                .as_str()
                .is_some_and(|id| bag_item_count(&player.save, id) > 0)
        })
}

fn banned(state: &AppState, player: &OnlinePlayer) -> bool {
    state
        .find_map_def(&player.map_id)
        .is_none_or(|map| map["scope"] == "match")
        || ["dai_hoi_cho", "tmc_cho", "hac_thi"].contains(&player.map_id.as_str())
        || state.game_data["CONFIG"]["DO_SAT"]["SAFE_MAPS"]
            .as_array()
            .is_some_and(|maps| maps.iter().any(|map| map == &player.map_id))
}

fn eligible(state: &AppState, player: &OnlinePlayer) -> bool {
    !player.downed
        && !crate::systems::tournament::is_spectator(player)
        && !banned(state, player)
        && crate::systems::inventory::realm_at_least(
            player.save["realm"].as_str().unwrap_or("pham_nhan"),
            rules(state)["REALM_MIN"].as_str().unwrap_or("truc_co_1"),
        )
}

fn read(player: &OnlinePlayer) -> Swarm {
    serde_json::from_value(player.save[SAVE].clone()).unwrap_or_default()
}

fn context_matches(player: &OnlinePlayer, swarm: &Swarm) -> bool {
    swarm.ep == player.map_epoch && swarm.map == player.map_id && swarm.khu == player.khu
}

fn active(state: &AppState, player: &OnlinePlayer, puppet: &Puppet, now: i64) -> bool {
    puppet.hp.is_finite()
        && puppet.hp > 0.0
        && puppet.x.is_finite()
        && puppet.y.is_finite()
        && puppet.until > now
        && def(state, puppet.k).is_some_and(|d| {
            dao_allowed(state, player, d)
                && d["id"]
                    .as_str()
                    .is_some_and(|id| bag_item_count(&player.save, id) > 0)
        })
}

fn store(player: &mut OnlinePlayer, swarm: &Swarm) {
    if swarm.l.is_empty() {
        if let Some(save) = player.save.as_object_mut() {
            save.remove(SAVE);
        }
    } else {
        player.save[SAVE] = serde_json::to_value(swarm).expect("serializable puppet runtime");
    }
}

fn native(state: &AppState, owner: &str, puppet: &Puppet, now: i64) -> Value {
    let max_hp = def(state, puppet.k)
        .map(|d| number(d, "hp"))
        .unwrap_or(1.0)
        .max(1.0);
    json!({"i":puppet.i,"o":owner,"k":puppet.k,"x":puppet.x,"y":puppet.y,
        "d":puppet.d,"s":puppet.s,"a":puppet.a,
        "at":if puppet.a > 0 {(now-puppet.last_attack).max(0) as f64/1000.0} else {0.0},
        "h":(puppet.hp/max_hp*100.0).clamp(0.0,100.0)})
}

pub(crate) fn state_packet(state: &AppState, player: &OnlinePlayer, _now: i64) -> Value {
    json!({"op":"khoiloi","act":"phien","sp":player.sp,
        "tran":rule(state,"TRAN",2.0) as u64,
        "cam":if banned(state,player) {json!("Nơi này không dùng được khôi lỗi")} else {Value::Null}})
}

pub(crate) fn snapshot(state: &AppState, room: &MapRoom, observer: &str, now: i64) -> Value {
    let mut list = Vec::new();
    for player in room.players.values() {
        if player.map_id != room.map_id
            || player.khu != room.khu
            || !eligible(state, player)
            || !crate::systems::social_activities::tam_ma_visible_to(
                state, room, observer, player, now,
            )
        {
            continue;
        }
        let swarm = read(player);
        if context_matches(player, &swarm) {
            list.extend(
                swarm
                    .l
                    .iter()
                    .filter(|p| active(state, player, p, now))
                    .map(|p| native(state, &player.id, p, now)),
            );
        }
    }
    list.sort_by(|a, b| a["i"].as_str().cmp(&b["i"].as_str()));
    json!({"op":"khoiloi","act":"bay","l":list})
}

pub(super) fn broadcast(state: &AppState, room: &mut MapRoom, now: i64) {
    let present = room.players.values().any(|p| !read(p).l.is_empty());
    let was_present = room.social_runtime.get("__puppets_visible") == Some(&json!(true));
    if !present && !was_present {
        return;
    }
    for player in room.players.values() {
        send_to_player(player, &snapshot(state, room, &player.id, now));
    }
    room.social_runtime
        .insert("__puppets_visible".into(), json!(present));
}

pub(crate) fn command(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let id = payload["id"].as_str().unwrap_or("");
    let Some((kind, definition)) = definition(state, id) else {
        return json!({"ok":false,"why":"Không có khôi lỗi ấy."});
    };
    let Some(player) = room.players.get_mut(owner) else {
        return json!({"ok":false,"why":"Không tìm thấy nhân vật."});
    };
    let mut swarm = read(player);
    if !context_matches(player, &swarm) {
        swarm = Swarm {
            ep: player.map_epoch,
            map: player.map_id.clone(),
            khu: player.khu,
            ..Default::default()
        };
    }
    swarm.l.retain(|p| active(state, player, p, now));
    if cmd == "khoiloi.thu" {
        let Some(index) = swarm.l.iter().position(|p| p.k == kind) else {
            return json!({"ok":false,"why":"Khôi lỗi này chưa xuất chiến."});
        };
        swarm.l.remove(index);
    } else {
        let why = if !eligible(state, player) {
            Some("Cần Trúc Cơ, còn tỉnh táo và đứng ở nơi cho phép triệu hồi.")
        } else if !dao_allowed(state, player, definition) {
            Some("Đạo Lộ hiện tại không điều khiển được khôi lỗi này.")
        } else if bag_item_count(&player.save, id) == 0 {
            Some("Không có khôi lỗi này trong hành trang.")
        } else if swarm.l.iter().any(|p| p.k == kind) {
            Some("Khôi lỗi này đã xuất chiến.")
        } else if swarm.l.len() >= rule(state, "TRAN", 2.0) as usize {
            Some("Chỉ điều khiển được hai khôi lỗi cùng lúc.")
        } else if !player.sp.is_finite() || player.sp < number(definition, "sp") {
            Some("Không đủ Thần Thức để triệu hồi.")
        } else {
            None
        };
        if let Some(why) = why {
            return json!({"ok":false,"why":why});
        }
        player.sp -= number(definition, "sp");
        swarm.l.push(Puppet {
            i: format!("kl_{}", uuid::Uuid::new_v4().simple()),
            k: kind,
            x: player.x + if swarm.l.len() % 2 == 0 { -26.0 } else { 26.0 },
            y: player.y + 5.0,
            d: player.dir,
            s: 0,
            a: 0,
            hp: number(definition, "hp"),
            until: now + (rule(state, "TON_TAI", 120.0) * 1000.0) as i64,
            last_attack: now - (rule(state, "NHIP_DANH", 1.0) * 1000.0) as i64,
            attack_at: 0,
            target: String::new(),
            attack_target: String::new(),
        });
    }
    store(player, &swarm);
    push_player_state(player, cmd, None);
    let packet = state_packet(state, player, now);
    send_to_player(player, &packet);
    broadcast(state, room, now);
    json!({"ok":true,"kl":packet})
}

pub(super) fn owner_attacked(player: &mut OnlinePlayer, enemy: &str, now: i64) {
    if player.save[SAVE].is_object() {
        player.save[SAVE]["focus"] = json!(enemy);
        player.save[SAVE]["focus_until"] = json!(now + 6000);
    }
}

fn attackable(
    state: &AppState,
    room: &MapRoom,
    owner: &str,
    enemy: &crate::state::EnemyInstance,
    now: i64,
) -> bool {
    !enemy.dead
        && enemy.atk > 0.0
        && enemy.speed > 0.0
        && state.world_data["ENEMY_DEFS"][&enemy.enemy_type]["human"] != true
        && crate::systems::social_activities::enemy_visible(state, room, owner, enemy, now)
}

fn distance(x: f64, y: f64, tx: f64, ty: f64) -> f64 {
    (tx - x).hypot(ty - y)
}

fn destruction(room: &MapRoom, puppet: &Puppet) {
    broadcast_room(
        room,
        &json!({"op":"khoiloi","act":"vo","i":puppet.i,
        "k":puppet.k,"x":puppet.x,"y":puppet.y}),
    );
}

pub(super) fn target_positions(
    state: &AppState,
    room: &MapRoom,
    now: i64,
) -> Vec<(String, (f64, f64, bool))> {
    room.players
        .values()
        .filter(|p| p.map_id == room.map_id && p.khu == room.khu && eligible(state, p))
        .flat_map(|p| {
            let swarm = read(p);
            if !context_matches(p, &swarm) {
                return Vec::new();
            }
            swarm
                .l
                .into_iter()
                .filter(|puppet| active(state, p, puppet, now))
                .map(|puppet| (puppet.i, (puppet.x, puppet.y, false)))
                .collect()
        })
        .collect()
}

pub(super) fn hurt(state: &AppState, room: &mut MapRoom, id: &str, damage: f64, now: i64) -> bool {
    if !id.starts_with("kl_") || !damage.is_finite() || damage <= 0.0 {
        return false;
    }
    let mut broken = None;
    for player in room.players.values_mut() {
        let mut swarm = read(player);
        if let Some(index) = swarm.l.iter().position(|p| p.i == id) {
            if !context_matches(player, &swarm) || !active(state, player, &swarm.l[index], now) {
                return true;
            }
            swarm.l[index].hp = (swarm.l[index].hp - damage).max(0.0);
            if swarm.l[index].hp <= 0.0 {
                broken = Some(swarm.l.remove(index));
            }
            store(player, &swarm);
            if let Some(puppet) = &broken {
                destruction(room, puppet);
            }
            return true;
        }
    }
    // An earlier hit in this tick may already have destroyed the actor.
    true
}

pub(super) async fn tick(state: &Arc<AppState>, room: &mut MapRoom, now: i64, dt: f64) {
    let walls = crate::systems::formation::wall_segments(room);
    let mut owners: Vec<_> = room.players.keys().cloned().collect();
    owners.sort();
    for owner in owners {
        let player = &room.players[&owner];
        let mut swarm = read(player);
        if swarm.l.is_empty() {
            continue;
        }
        let before = swarm.l.clone();
        if !context_matches(player, &swarm) || !eligible(state, player) {
            swarm.l.clear();
        } else {
            swarm.l.retain(|p| active(state, player, p, now));
        }
        for puppet in &before {
            if !swarm.l.iter().any(|p| p.i == puppet.i) && context_matches(player, &swarm) {
                destruction(room, puppet);
            }
        }
        let (px, py) = (player.x, player.y);
        let focus = if swarm.focus_until > now {
            swarm.focus.clone()
        } else {
            String::new()
        };
        let mut hits = Vec::new();
        for (index, puppet) in swarm.l.iter_mut().enumerate() {
            let owner_distance = distance(puppet.x, puppet.y, px, py);
            let candidates = || {
                room.enemies
                    .values()
                    .filter(|e| attackable(state, room, &owner, e, now))
                    .filter(|e| distance(px, py, e.x, e.y) <= rule(state, "TAM_TRA_KE", 360.0))
            };
            let target = if owner_distance > rule(state, "TAM_THEO_CHU", 280.0) {
                None
            } else {
                candidates()
                    .filter(|e| {
                        e.id == focus
                            || e.id == puppet.target
                            || e.aggro_target.as_deref() == Some(&owner)
                            || e.aggro_target.as_deref() == Some(&puppet.i)
                            || distance(px, py, e.x, e.y) <= rule(state, "TAM_HO_CHU", 150.0)
                    })
                    .min_by(|a, b| {
                        let score = |e: &crate::state::EnemyInstance| {
                            distance(puppet.x, puppet.y, e.x, e.y)
                                - if e.id == focus {
                                    10000.0
                                } else if e.aggro_target.as_deref() == Some(&owner) {
                                    1000.0
                                } else {
                                    0.0
                                }
                        };
                        score(a).total_cmp(&score(b)).then_with(|| a.id.cmp(&b.id))
                    })
            };
            puppet.target = target.map(|e| e.id.clone()).unwrap_or_default();
            let (tx, ty, stop, speed) = if let Some(enemy) = target {
                (
                    enemy.x,
                    enemy.y,
                    rule(state, "TAM_DANH", 30.0),
                    rule(state, "TOC_DUOI", 210.0),
                )
            } else {
                (
                    px + if index % 2 == 0 { -26.0 } else { 26.0 },
                    py + 5.0,
                    3.0,
                    rule(state, "TOC_DO", 120.0).max(owner_distance).min(rule(
                        state,
                        "TOC_TOI_DA",
                        520.0,
                    )),
                )
            };
            let dist = distance(puppet.x, puppet.y, tx, ty);
            puppet.s = 0;
            if dist > stop && dist > 0.0 {
                let step = (speed * dt).min(dist - stop);
                let (dx, dy) = ((tx - puppet.x) / dist, (ty - puppet.y) / dist);
                let (nx, ny) = (puppet.x + dx * step, puppet.y + dy * step);
                if !crate::systems::formation::blocks_walls(&walls, puppet.x, puppet.y, nx, ny) {
                    puppet.x = nx;
                    puppet.y = ny;
                    puppet.s = 1;
                }
                puppet.d = if dx.abs() > dy.abs() {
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
            if let Some(enemy) = target {
                if dist <= stop
                    && puppet.attack_at == 0
                    && now - puppet.last_attack >= (rule(state, "NHIP_DANH", 1.0) * 1000.0) as i64
                    && !crate::systems::formation::blocks_walls(
                        &walls, puppet.x, puppet.y, enemy.x, enemy.y,
                    )
                {
                    puppet.a = puppet.a.saturating_add(1);
                    puppet.last_attack = now;
                    puppet.attack_at = now + (rule(state, "VUNG_GIAY", 0.2) * 1000.0) as i64;
                    puppet.attack_target = enemy.id.clone();
                }
            }
            if puppet.attack_at > 0 && now >= puppet.attack_at {
                if let Some(enemy) = room.enemies.get(&puppet.attack_target).filter(|e| {
                    attackable(state, room, &owner, e, now)
                        && distance(puppet.x, puppet.y, e.x, e.y)
                            <= rule(state, "TAM_DANH", 30.0) + 8.0
                        && !crate::systems::formation::blocks_walls(
                            &walls, puppet.x, puppet.y, e.x, e.y,
                        )
                }) {
                    let dmg = def(state, puppet.k)
                        .map(|d| number(d, "dmg"))
                        .unwrap_or(0.0);
                    hits.push((enemy.id.clone(), dmg, puppet.i.clone()));
                }
                puppet.attack_at = 0;
                puppet.attack_target.clear();
            }
        }
        store(room.players.get_mut(&owner).unwrap(), &swarm);
        for (target, damage, puppet_id) in hits {
            if apply_damage_to_enemy(state, room, &owner, &target, damage, None).await {
                if let Some(enemy) = room.enemies.get_mut(&target).filter(|e| !e.dead) {
                    enemy.aggro_target = Some(puppet_id);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "puppets_tests.rs"]
mod tests;
