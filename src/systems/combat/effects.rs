//! Room-owned combat effects. Damage, targets, time and hit ledgers come from
//! the server catalog; packets only supply an aim or a direction.
use super::*;

pub const COMBAT_STATUS: &str = "svCombatStatus";

pub(crate) fn number(value: &Value, key: &str) -> f64 {
    value
        .get(key)
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

fn remaining(value: &Value, now: i64) -> f64 {
    value
        .get("until")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .saturating_sub(now)
        .max(0) as f64
        / 1000.0
}

pub fn status_active(p: &OnlinePlayer, kind: &str, now: i64) -> bool {
    p.save
        .get(COMBAT_STATUS)
        .and_then(|s| s.get(kind))
        .is_some_and(|v| v["ep"].as_u64() == Some(p.map_epoch as u64) && remaining(v, now) > 0.0)
}

pub fn actions_blocked(p: &OnlinePlayer, now: i64) -> bool {
    p.downed
        || crate::systems::social_activities::tam_lo_actions_blocked(p, now)
        || crate::systems::social_competitions::ladder_countdown(p, now)
        || ["stun", "freeze", "ngu", "nhapDinh"]
            .iter()
            .any(|k| status_active(p, k, now))
}

/// Applied by the movement validator as well as dash validation.
pub fn movement_slow_multiplier(p: &OnlinePlayer, now: i64) -> f64 {
    if actions_blocked(p, now) || status_active(p, "root", now) {
        return 0.0;
    }
    if status_active(p, "slow", now) {
        let slow = number(&p.save[COMBAT_STATUS]["slow"], "mult").clamp(0.0, 1.0);
        if status_active(p, "doc_vigor", now) {
            1.0 - (1.0 - slow)
                * (1.0 - number(&p.save[COMBAT_STATUS]["doc_vigor"], "slowResist").clamp(0.0, 1.0))
        } else {
            slow
        }
    } else {
        1.0
    }
}

pub fn movement_multiplier(p: &OnlinePlayer, now: i64) -> f64 {
    let slow = movement_slow_multiplier(p, now);
    let haste = &p.save["svTalismanStatus"]["haste"];
    let speed = if p.fly == 0 && remaining(haste, now) > 0.0 {
        number(haste, "mult").max(1.0)
    } else {
        1.0
    };
    let vigor = if status_active(p, "doc_vigor", now) {
        number(&p.save[COMBAT_STATUS]["doc_vigor"], "speed").max(1.0)
    } else {
        1.0
    };
    slow * speed * vigor * crate::systems::social_activities::tam_lo_movement(p, now)
}

/// Public Phong Hành applies to the authoritative ground movement allowance.
pub fn movement_multiplier_with_passives(state: &AppState, p: &OnlinePlayer, now: i64) -> f64 {
    movement_multiplier(p, now) * passives::movement_bonus(state, p)
}

pub fn allied(a: &OnlinePlayer, b: &OnlinePlayer) -> bool {
    if crate::systems::tournament::is_spectator(a) || crate::systems::tournament::is_spectator(b) {
        return false;
    }
    if a.id == b.id {
        return true;
    }
    if let Some(allowed) = crate::systems::social_activities::activity_allied(a, b) {
        return allowed;
    }
    if crate::systems::tournament::active(a) || crate::systems::tournament::active(b) {
        return crate::systems::tournament::active(a)
            && crate::systems::tournament::active(b)
            && a.map_id == b.map_id
            && a.khu == b.khu
            && a.save["svTournament"]["match"]
                .as_str()
                .is_some_and(|id| b.save["svTournament"]["match"] == id)
            && a.save["svTournament"]["team"]
                .as_u64()
                .is_some_and(|team| b.save["svTournament"]["team"].as_u64() == Some(team));
    }
    if crate::systems::social_competitions::ladder_active(a)
        || crate::systems::social_competitions::ladder_active(b)
    {
        return false;
    }
    a.party_id
        .as_ref()
        .is_some_and(|id| b.party_id.as_ref() == Some(id))
        || a.sect_id
            .as_ref()
            .is_some_and(|id| b.sect_id.as_ref() == Some(id))
        || (!a.co_chien.is_empty() && a.co_chien != "den" && a.co_chien == b.co_chien)
}

pub(crate) fn allied_in_room(
    state: &AppState,
    room: &MapRoom,
    a: &OnlinePlayer,
    b: &OnlinePlayer,
    now: i64,
) -> bool {
    if let Some(allowed) = crate::systems::social_activities::activity_allied(a, b) {
        return allowed;
    }
    if crate::systems::tournament::active(a)
        || crate::systems::tournament::active(b)
        || crate::systems::social_competitions::ladder_active(a)
        || crate::systems::social_competitions::ladder_active(b)
    {
        return allied(a, b);
    }
    crate::systems::social_competitions::territory_allied(state, room, a, b, now)
        .unwrap_or_else(|| allied(a, b))
}

pub fn can_pvp(state: &AppState, room: &MapRoom, attacker: &str, target: &str, now: i64) -> bool {
    // Tâm Ma resolves deaths through its role actions. Generic attacks, duels
    // and carried PvP flags must not bypass that encounter's voting rules.
    if room.map_id == "tam_ma" {
        return false;
    }
    if let Some(allowed) =
        crate::systems::social_activities::activity_pvp(room, attacker, target, now)
    {
        return allowed;
    }
    if let Some(allowed) =
        crate::systems::social_activities::hac_thi_pvp(state, room, attacker, target, now)
    {
        return allowed;
    }
    if let Some(allowed) =
        crate::systems::social_competitions::territory_pvp(state, room, attacker, target, now)
    {
        return allowed;
    }
    if let Some(allowed) =
        crate::systems::social_competitions::ladder_pvp(room, attacker, target, now)
    {
        return allowed;
    }
    let Some((a, b)) = room.players.get(attacker).zip(room.players.get(target)) else {
        return false;
    };
    if attacker == target || a.downed || b.downed {
        return false;
    }
    if let Some(allowed) = crate::systems::tournament::can_attack(a, b, now) {
        return allowed;
    }
    let duel_a = a.duel_target_id.as_deref() == Some(target)
        && a.skill_ready_at.get("_duel").copied().unwrap_or(0) > now;
    let duel_b = b.duel_target_id.as_deref() == Some(attacker)
        && b.skill_ready_at.get("_duel").copied().unwrap_or(0) > now;
    if duel_a && duel_b {
        return true;
    }
    if a.duel_target_id.is_some() || b.duel_target_id.is_some() || allied(a, b) {
        return false;
    }
    let maps = |field: &str| {
        state
            .game_data
            .pointer(&format!("/CONFIG/DO_SAT/{field}"))
            .and_then(Value::as_array)
            .is_some_and(|ids| {
                ids.iter()
                    .any(|id| id.as_str() == Some(room.map_id.as_str()))
            })
    };
    if maps("SAFE_MAPS") {
        return false;
    }
    let flag =
        |p: &OnlinePlayer| ["den", "do", "luc", "lam", "vang"].contains(&p.co_chien.as_str());
    maps("PK_TU_DO_MAPS")
        || (a.do_sat && a.do_sat_until_ms > now)
        || (b.do_sat && b.do_sat_until_ms > now)
        || (flag(a)
            && flag(b)
            && (a.co_chien == "den" || b.co_chien == "den" || a.co_chien != b.co_chien))
}

/// The public status packet is a complete snapshot, so every sender must include
/// both talisman buffs and combat debuffs instead of clearing the other half.
pub fn status_packet(p: &OnlinePlayer, now: i64) -> Value {
    let combat = &p.save[COMBAT_STATUS];
    let talisman = &p.save["svTalismanStatus"];
    let shield = &talisman["shield"];
    let haste = &talisman["haste"];
    let left = |key| {
        if status_active(p, key, now) {
            remaining(&combat[key], now)
        } else {
            0.0
        }
    };
    let mut cds = serde_json::Map::new();
    if let Some(ready) = p.save["svTalismanCds"].as_object() {
        for (id, at) in ready {
            let left = (at.as_i64().unwrap_or(0) - now).max(0) as f64 / 1000.0;
            if left > 0.0 {
                cds.insert(id.clone(), json!(left));
            }
        }
    }
    json!({"op":"status","sh":if remaining(shield,now)>0.0 {number(shield,"hp")}else{0.0},
        "shT":remaining(shield,now),"shL":remaining(shield,now)>0.0 && number(shield,"regen")>0.0,
        "ht":remaining(haste,now),"hm":if remaining(haste,now)>0.0 {number(haste,"mult")}else{1.0},
        "sl":left("slow"),"slm":if left("slow")>0.0 {number(&combat["slow"],"mult")}else{1.0},
        "st":left("stun"),"rt":left("root"),"fz":left("freeze"),"gb":left("giuBong"),
        "fr":left("fear"),"me":left("me"),"mx":if left("me")>0.0 {number(&combat["me"],"mx")}else{p.x},"my":if left("me")>0.0 {number(&combat["me"],"my")}else{p.y},"ng":left("ngu"),"ca":left("cam_an"),
        "bn":left("burn"),"bd":number(&combat["burn"],"dps"),"pn":left("poison"),"pd":number(&combat["poison"],"dps"),
        "wn":left("wound"),"wd":number(&combat["wound"],"dps"),"wh":combat["wound"]["heal"].as_f64().unwrap_or(0.5),
        "hn":left("form"),"hi":combat["form"]["id"],"hg":number(&combat["form"],"guard"),"hgm":number(&combat["form"],"guardMax"),
        "ct":left("doc_vigor"),
        "nd":left("nhapDinh"),"nk":number(&combat["nhapDinh"],"absorbed"),"tcd":cds})
}

pub fn tick_player_status(p: &mut OnlinePlayer, now: i64) {
    let Some(status) = p.save.get_mut(COMBAT_STATUS).and_then(Value::as_object_mut) else {
        return;
    };
    let before = status.len();
    let epoch = p.map_epoch as u64;
    status.retain(|_, v| !p.downed && v["ep"].as_u64() == Some(epoch) && remaining(v, now) > 0.0);
    if before != status.len() {
        send_to_player(p, &status_packet(p, now));
    }
}

pub fn healing_multiplier(p: &OnlinePlayer, now: i64) -> f64 {
    let wound = if status_active(p, "wound", now) {
        p.save[COMBAT_STATUS]["wound"]["heal"]
            .as_f64()
            .unwrap_or(0.5)
            .clamp(0.0, 1.0)
    } else {
        1.0
    };
    wound * shield_healing_multiplier(p, now)
}
pub fn shield_healing_multiplier(p: &OnlinePlayer, now: i64) -> f64 {
    if status_active(p, "doc_vigor", now) {
        number(&p.save[COMBAT_STATUS]["doc_vigor"], "heal").max(1.0)
    } else {
        1.0
    }
}

pub(crate) fn put_status(p: &mut OnlinePlayer, kind: &str, mut status: Value, now: i64) {
    if !p.save.get(COMBAT_STATUS).is_some_and(Value::is_object) {
        p.save[COMBAT_STATUS] = json!({});
    }
    status["ep"] = json!(p.map_epoch);
    if let Some(previous) = p.save[COMBAT_STATUS]
        .get(kind)
        .filter(|v| remaining(v, now) > 0.0 && v["ep"].as_u64() == Some(p.map_epoch as u64))
    {
        status["until"] = json!(previous["until"]
            .as_i64()
            .unwrap_or(0)
            .max(status["until"].as_i64().unwrap_or(0)));
        if kind == "slow" {
            status["mult"] = json!(number(previous, "mult")
                .max(0.0)
                .min(number(&status, "mult")));
        }
        if ["burn", "poison", "wound"].contains(&kind) {
            status["dps"] = json!(number(previous, "dps").max(number(&status, "dps")));
            if kind == "wound" {
                status["heal"] = json!(previous["heal"]
                    .as_f64()
                    .unwrap_or(0.5)
                    .min(status["heal"].as_f64().unwrap_or(0.5)));
            }
        }
    }
    p.save[COMBAT_STATUS][kind] = status;
    send_to_player(p, &status_packet(p, now));
}

pub(crate) fn enqueue(room: &mut MapRoom, owner_id: &str, mut effect: Value) -> String {
    let Some(owner) = room.players.get(owner_id) else {
        return String::new();
    };
    effect["ownerId"] = json!(owner_id);
    effect["ep"] = json!(owner.map_epoch);
    let id = format!("fx_{}", uuid::Uuid::new_v4().simple());
    room.combat_effects.insert(id.clone(), effect);
    id
}

pub(crate) fn effect_fx(
    state: Option<&AppState>,
    room: &MapRoom,
    owner: &str,
    mut fx: Value,
    targets: &[&str],
    now: i64,
) {
    fx["op"] = json!("act");
    fx["id"] = json!(owner);
    let actors: Vec<_> = std::iter::once(owner)
        .chain(targets.iter().copied())
        .collect();
    broadcast_combat(state, room, &fx, &actors, now);
}

pub(crate) fn targets_in_radius(
    state: &AppState,
    room: &MapRoom,
    owner: &str,
    x: f64,
    y: f64,
    radius: f64,
    maximum: usize,
    now: i64,
) -> Vec<String> {
    let mut targets: Vec<_> = room
        .enemies
        .values()
        .filter(|e| !e.dead)
        .map(|e| (e.id.clone(), (e.x - x).hypot(e.y - y)))
        .chain(
            room.players
                .values()
                .filter(|p| can_pvp(state, room, owner, &p.id, now))
                .map(|p| (p.id.clone(), (p.x - x).hypot(p.y - y))),
        )
        .filter(|(id, d)| {
            *d <= radius
                && target_position(room, id).is_some_and(|(tx, ty)| {
                    !crate::systems::formation::blocks_segment(room, x, y, tx, ty)
                })
        })
        .collect();
    targets.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    targets.truncate(maximum);
    targets.into_iter().map(|v| v.0).collect()
}

pub(crate) fn target_position(room: &MapRoom, id: &str) -> Option<(f64, f64)> {
    room.enemies
        .get(id)
        .filter(|e| !e.dead)
        .map(|e| (e.x, e.y))
        .or_else(|| {
            room.players
                .get(id)
                .filter(|p| !p.downed)
                .map(|p| (p.x, p.y))
        })
}

/// Public bolts divide one cast's damage across its shots, and guided shots
/// accelerate and turn instead of dealing damage at cast time.
pub(crate) fn enqueue_skill_bolts(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    def: &Value,
    x: f64,
    y: f64,
    target: Option<&str>,
    damage: f64,
    power: f64,
    now: i64,
) -> usize {
    let Some(caster) = room.players.get(owner) else {
        return 0;
    };
    let hover = if caster.fly > 0 {
        state
            .game_data
            .pointer("/CONFIG/FLY/HOVER")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let base_angle = ((y - 10.0) - (caster.y - 18.0 - hover)).atan2(x - caster.x);
    let (sx, sy) = (
        caster.x + 10.0 * base_angle.cos(),
        caster.y - 18.0 - hover + 6.0 * base_angle.sin(),
    );
    let shots = def["shots"].as_u64().unwrap_or(1).max(1).min(32) as usize;
    let guided = target.is_some() && def["straight"] != true;
    let speed = number(def, "speed").max(1.0);
    let start_speed = speed * if guided { 0.62 } else { 1.0 };
    let range = number(def, "range").max(0.0);
    let life = if guided {
        range / start_speed + 0.65
    } else {
        range / speed + 0.25
    };
    let target_ep = target.and_then(|id| room.players.get(id).map(|p| p.map_epoch));
    let damage = damage.round().max(0.0) as u64;
    let share = damage / shots as u64;
    let remainder = (damage % shots as u64) as usize;
    for index in 0..shots {
        let offset = if shots > 1 {
            index as f64 / (shots - 1) as f64 - 0.5
        } else {
            0.0
        };
        let angle = base_angle
            + number(def, "spread").to_radians() * offset
            + if guided {
                rand::thread_rng().gen_range(0.3..0.62)
                    * if rand::thread_rng().gen::<bool>() {
                        1.0
                    } else {
                        -1.0
                    }
            } else {
                0.0
            };
        let wait = if def["id"] == "bang_thau" {
            (index as f64 * 55.0).round() as i64
        } else {
            0
        };
        enqueue(
            room,
            owner,
            json!({"kind":"skill_bolt","def":def,"x":sx,"y":sy,"damage":share+u64::from(index<remainder),"power":power,
            "targetId":target,"targetEp":target_ep,"guided":guided,"angle":angle,"speedNow":start_speed,"turnRate":rand::thread_rng().gen_range(4.8..7.0),
            "distance":0.0,"maxTravel":range*if guided {1.55} else {1.0},"expiresAt":now+wait+(life*1000.0) as i64,"lastAt":now+wait,"nextAt":now+wait}),
        );
    }
    shots
}

fn projectile_intersection(
    x: f64,
    y: f64,
    nx: f64,
    ny: f64,
    tx: f64,
    ty: f64,
    r: f64,
) -> Option<f64> {
    let (dx, dy) = (nx - x, ny - y);
    let (ox, oy) = (x - tx, y - ty);
    let c = ox * ox + oy * oy - r * r;
    if c <= 0.0 {
        return Some(0.0);
    }
    let a = dx * dx + dy * dy;
    if a <= f64::EPSILON {
        return None;
    }
    let b = 2.0 * (ox * dx + oy * dy);
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return None;
    }
    let t = (-b - discriminant.sqrt()) / (2.0 * a);
    (0.0..=1.0).contains(&t).then_some(t)
}

async fn tick_skill_bolt(
    state: &Arc<AppState>,
    room: &mut MapRoom,
    owner: &str,
    fx: &mut Value,
    now: i64,
) -> bool {
    let def = fx["def"].clone();
    let expiry = fx["expiresAt"].as_i64().unwrap_or(0);
    let mut elapsed =
        (now.min(expiry) - fx["lastAt"].as_i64().unwrap_or(now)).max(0) as f64 / 1000.0;
    elapsed = elapsed.min(0.25);
    let mut x = number(fx, "x");
    let mut y = number(fx, "y");
    let mut angle = number(fx, "angle");
    let mut speed = number(fx, "speedNow");
    let mut distance = number(fx, "distance");
    let mut target = fx["targetId"].as_str().map(str::to_string);
    if target.as_ref().is_some_and(|id| {
        target_position(room, id).is_none()
            || room.players.get(id).is_some_and(|p| {
                fx["targetEp"].as_u64() != Some(p.map_epoch as u64)
                    || !can_pvp(state, room, owner, id, now)
            })
    }) {
        target = None;
    }
    while elapsed > 1e-9 && distance < number(fx, "maxTravel") {
        let dt = elapsed.min(0.025);
        elapsed -= dt;
        if fx["guided"] == true {
            if let Some((tx, ty)) = target.as_ref().and_then(|id| target_position(room, id)) {
                let aim = (ty - 10.0 - y).atan2(tx - x);
                let turn = (aim - angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                angle += turn.clamp(-number(fx, "turnRate") * dt, number(fx, "turnRate") * dt);
                speed = (speed + 2.5 * number(&def, "speed") * dt).min(number(&def, "speed"));
            }
        }
        let step = (speed * dt).min((number(fx, "maxTravel") - distance).max(0.0));
        let nx = x + angle.cos() * step;
        let ny = y + angle.sin() * step;
        if crate::systems::formation::blocks_segment(room, x, y + 10.0, nx, ny + 10.0) {
            return false;
        }
        let candidates: Vec<String> = if let Some(id) = target.as_ref() {
            vec![id.clone()]
        } else {
            room.enemies
                .values()
                .filter(|e| !e.dead)
                .map(|e| e.id.clone())
                .chain(
                    room.players
                        .values()
                        .filter(|p| can_pvp(state, room, owner, &p.id, now))
                        .map(|p| p.id.clone()),
                )
                .collect()
        };
        let mut hit: Option<(String, f64)> = None;
        for id in candidates {
            let Some((tx, ty)) = target_position(room, &id) else {
                continue;
            };
            if let Some(t) =
                projectile_intersection(x, y, nx, ny, tx, ty - 10.0, number(&def, "hitR") + 6.0)
            {
                if hit
                    .as_ref()
                    .is_none_or(|(old, at)| t < *at || (t == *at && id < *old))
                {
                    hit = Some((id, t));
                }
            }
        }
        if let Some((struck, _)) = hit {
            let (hx, hy) = target_position(room, &struck).unwrap();
            let radius = number(&def, "blastR");
            let maximum = def["maxTargets"].as_u64().unwrap_or(u64::MAX) as usize;
            let mut targets = if radius > 0.0 {
                targets_in_radius(state, room, owner, hx, hy, radius, usize::MAX, now)
            } else {
                vec![struck.clone()]
            };
            if radius > 0.0 && def["primaryTarget"] == true {
                targets.retain(|id| id != &struck);
                targets.truncate(maximum);
                targets.insert(0, struck);
            } else {
                targets.truncate(maximum);
            }
            for id in targets {
                let mut damage = number(fx, "damage");
                let chilled = room.enemies.get(&id).is_some_and(|e| e.slow_t > 0.0)
                    || room.players.get(&id).is_some_and(|p| {
                        status_active(p, "slow", now) || status_active(p, "freeze", now)
                    });
                if chilled && number(&def, "shatterBonus") > 0.0 {
                    damage = (damage * (1.0 + number(&def, "shatterBonus"))).round();
                }
                if hit_target(
                    state,
                    room,
                    owner,
                    &id,
                    damage,
                    &def["effect"],
                    number(fx, "power"),
                    now,
                )
                .await
                {
                    if let Some(p) = room.players.get_mut(&id) {
                        let drain = number(&def, "mpDrain");
                        if drain > 0.0 {
                            p.mp = (p.mp - drain).max(0.0);
                            send_to_player(p, &json!({"op":"you","mp":p.mp.round()}));
                        }
                    }
                }
            }
            return false;
        }
        x = nx;
        y = ny;
        distance += step;
    }
    fx["x"] = json!(x);
    fx["y"] = json!(y);
    fx["angle"] = json!(angle);
    fx["speedNow"] = json!(speed);
    fx["distance"] = json!(distance);
    fx["targetId"] = json!(target);
    fx["lastAt"] = json!(now);
    now < expiry && distance < number(fx, "maxTravel")
}

pub(crate) fn realm_amount(state: &AppState, player: &OnlinePlayer, def: &Value) -> f64 {
    let realm = player.save["realm"].as_str().unwrap_or("pham_nhan");
    let index = state.game_data["REALMS"]
        .as_array()
        .and_then(|realms| realms.iter().position(|r| r["id"].as_str() == Some(realm)))
        .unwrap_or(0);
    (number(def, "goc") + number(def, "moiTang") * index as f64)
        .round()
        .max(1.0)
}

pub(crate) fn skill_shield_amount(state: &AppState, player: &OnlinePlayer, def: &Value) -> f64 {
    if number(&def["hoThe"], "goc") > 0.0 {
        realm_amount(state, player, &def["hoThe"])
    } else {
        (player.skill_power * number(def, "coef")).round().max(1.0)
    }
}

pub(super) fn give_skill_shield(p: &mut OnlinePlayer, amount: f64, duration: f64, now: i64) {
    let amount = (amount * shield_healing_multiplier(p, now)).round();
    if amount <= 0.0 || duration <= 0.0 {
        return;
    }
    if !p.save["svTalismanStatus"].is_object() {
        p.save["svTalismanStatus"] = json!({});
    }
    p.save["svTalismanStatus"]["shield"] = json!({"hp":amount,"cap":amount,"until":now+(duration*1000.0) as i64,"lastTick":now,"regen":0,"regenUntil":now});
    send_to_player(p, &status_packet(p, now));
}

/// Public support skills select allies at impact time, and never cause damage.
pub(crate) fn apply_support(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    def: &Value,
    x: f64,
    y: f64,
    now: i64,
) -> usize {
    let Some(caster) = room.players.get(owner).cloned() else {
        return 0;
    };
    if def["hoThe"].is_object() {
        let amount = skill_shield_amount(state, &caster, def);
        give_skill_shield(
            room.players.get_mut(owner).unwrap(),
            amount,
            number(&def["hoThe"], "time"),
            now,
        );
        return 1;
    }
    if def["hoiKhi"].is_object() {
        let p = room.players.get_mut(owner).unwrap();
        p.hp = (p.hp + realm_amount(state, &caster, &def["hoiKhi"]) * healing_multiplier(p, now))
            .min(p.hp_max);
        send_to_player(p, &json!({"op":"you","hp":p.hp.round()}));
        return 1;
    }
    let radius = number(def, "blastR");
    let mut targets: Vec<_> = room
        .players
        .values()
        .filter(|p| {
            !p.downed
                && allied_in_room(state, room, &caster, p, now)
                && (p.x - x).hypot(p.y - y) <= radius
                && !crate::systems::formation::blocks_segment(room, x, y, p.x, p.y)
        })
        .map(|p| (p.id.clone(), (p.x - x).hypot(p.y - y)))
        .collect();
    targets.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    targets.truncate(def["maxTargets"].as_u64().unwrap_or(5) as usize);
    let count = targets.len();
    let cleanse_all = def["thanhChu"].is_object();
    let rule = if cleanse_all {
        &def["thanhChu"]
    } else {
        &def["thanhAn"]
    };
    let shield_mult = rule["heSo"]
        .as_array()
        .and_then(|a| count.checked_sub(1).and_then(|i| a.get(i)))
        .and_then(Value::as_f64)
        .unwrap_or_else(|| number(rule, "quy") / count.max(1) as f64);
    let shield = ((caster.skill_power * number(def, "coef")).round().max(1.0) * shield_mult)
        .round()
        .max(1.0);
    for (id, _) in targets {
        let p = room.players.get_mut(&id).unwrap();
        if let Some(statuses) = p.save[COMBAT_STATUS].as_object_mut() {
            statuses.retain(|kind, _| {
                !["stun", "freeze", "me", "ngu", "fear", "cam_an"].contains(&kind.as_str())
                    && !(cleanse_all
                        && ["root", "giuBong", "slow", "poison", "burn"].contains(&kind.as_str()))
            });
        }
        let immunity = number(rule, "mien");
        if immunity > 0.0 {
            put_status(
                p,
                if cleanse_all {
                    "immune"
                } else {
                    "immune_control"
                },
                json!({"until":now+(immunity*1000.0) as i64}),
                now,
            );
        }
        if cleanse_all {
            let pct = if count == 1 && number(rule, "hoiMot") > 0.0 {
                number(rule, "hoiMot")
            } else {
                number(rule, "hoi")
            };
            p.hp = (p.hp + (p.hp_max * pct * healing_multiplier(p, now)).floor()).min(p.hp_max);
            send_to_player(p, &json!({"op":"you","hp":p.hp.round()}));
        } else if remaining(&p.save["svTalismanStatus"]["shield"], now) <= 0.0
            || number(&p.save["svTalismanStatus"]["shield"], "hp") < shield
        {
            give_skill_shield(p, shield, number(rule, "time"), now);
        }
        send_to_player(p, &status_packet(p, now));
        if cleanse_all {
            doc_stacks::cleanse(state, room, &id, now);
            room.combat_effects.retain(|_, fx| {
                !(fx["kind"] == "dot"
                    && fx["targetId"] == id
                    && ["burn", "poison"].contains(&fx["status"].as_str().unwrap_or("")))
            });
        }
    }
    count
}

pub(crate) fn apply_status(
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    effect: &Value,
    power: f64,
    now: i64,
) {
    apply_status_inner(None, room, owner, target, effect, power, now);
}

pub(crate) fn apply_status_with_passives(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    effect: &Value,
    power: f64,
    now: i64,
) {
    apply_status_inner(Some(state), room, owner, target, effect, power, now);
}

fn apply_status_inner(
    state: Option<&AppState>,
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    effect: &Value,
    power: f64,
    now: i64,
) {
    if room.enemies.get(target).is_some_and(|enemy| {
        enemy.enemy_type.starts_with("tieu_xa_") || enemy.enemy_type == "pd_bia"
    }) {
        return;
    }
    let mut observer_fx = Vec::new();
    let list: Vec<&Value> = effect
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_else(|| vec![effect]);
    for eff in list {
        let kind = eff["kind"].as_str().unwrap_or("");
        if kind == "doc" {
            if let Some(state) = state {
                doc_stacks::attach(
                    state,
                    room,
                    owner,
                    target,
                    eff["n"].as_u64().unwrap_or(1).min(10) as u32,
                    power,
                    now,
                );
            }
            continue;
        }
        if ![
            "burn", "poison", "wound", "slow", "stun", "root", "freeze", "fear", "me", "ngu",
            "cam_an", "giuBong",
        ]
        .contains(&kind)
        {
            continue;
        }
        if let Some(chance) = eff["chance"].as_f64() {
            if rand::thread_rng().gen::<f64>() >= chance.clamp(0.0, 1.0) {
                continue;
            }
        }
        let mut duration = number(eff, "time").max(0.0);
        if duration <= 0.0 {
            continue;
        }
        if room.players.get(target).is_some_and(|p| {
            p.downed
                || status_active(p, "immune", now)
                || (state.is_some_and(|state| doc_stacks::immune(state, p, now))
                    && (kind == "poison" || (kind == "burn" && eff["ma"] == true)))
                || (["stun", "root", "freeze", "fear", "me", "ngu", "cam_an"].contains(&kind)
                    && status_active(p, "immune_control", now))
        }) {
            continue;
        }
        if [
            "slow", "root", "stun", "freeze", "fear", "me", "ngu", "cam_an",
        ]
        .contains(&kind)
        {
            if let (Some(state), Some(p)) = (state, room.players.get_mut(target)) {
                if ["stun", "root"].contains(&kind) {
                    duration *= doc_stacks::control_multiplier(state, p);
                }
                duration = passives::control_duration(state, p, duration, now, &mut observer_fx);
            }
        }
        if room.enemies.contains_key(target)
            && enemy_controls::apply(room, owner, target, kind, duration, now)
        {
            continue;
        }
        let charm_anchor = room.players.get(owner).map(|p| (p.x, p.y));
        let mut dps = eff["dps"]
            .as_f64()
            .unwrap_or_else(|| (power * number(eff, "dpsCoef")).round())
            .max(1.0);
        let until = now.saturating_add((duration * 1000.0) as i64);
        let dot_key = format!("dot:{target}:{kind}");
        let old_dot = room
            .combat_effects
            .get(&dot_key)
            .cloned()
            .filter(|e| e["until"].as_i64().unwrap_or(0) > now);
        let ma = old_dot
            .as_ref()
            .filter(|e| number(e, "dps") > dps)
            .map(|e| e["ma"] == true)
            .unwrap_or(eff["ma"] == true);
        if let Some(previous) = &old_dot {
            dps = dps.max(number(previous, "dps"));
        }
        if let Some(enemy) = room.enemies.get_mut(target) {
            if enemy.dead {
                continue;
            }
            match kind {
                "burn" => {
                    enemy.burn_t = enemy.burn_t.max(duration);
                    enemy.burn_dps = dps;
                }
                "poison" => {
                    enemy.poison_t = enemy.poison_t.max(duration);
                    enemy.poison_dps = dps;
                }
                "slow" => enemy.slow_t = enemy.slow_t.max(duration),
                "stun" | "freeze" => enemy.stun_t = enemy.stun_t.max(duration),
                _ => {}
            }
        } else if let Some(p) = room.players.get_mut(target) {
            let mut status = json!({"until":until,"mult":eff["mult"].as_f64().unwrap_or(0.5),"dps":dps,"heal":eff["heal"].as_f64().unwrap_or(0.5),"ma":ma});
            if kind == "me" {
                let (x, y) = charm_anchor.unwrap_or((p.x, p.y));
                status["mx"] = json!(x);
                status["my"] = json!(y);
            }
            put_status(p, kind, status, now);
            if ["stun", "freeze", "ngu"].contains(&kind) {
                p.meditating = false;
                p.state = "idle".into();
            }
        } else {
            continue;
        }
        if ["burn", "poison", "wound"].contains(&kind) {
            let old_until = old_dot
                .as_ref()
                .and_then(|e| e["until"].as_i64())
                .unwrap_or(0);
            let next_at = old_dot
                .as_ref()
                .and_then(|e| e["nextAt"].as_i64())
                .unwrap_or(now + 1000);
            let owner = old_dot
                .as_ref()
                .filter(|e| {
                    number(e, "dps")
                        > eff["dps"]
                            .as_f64()
                            .unwrap_or_else(|| (power * number(eff, "dpsCoef")).round())
                })
                .and_then(|e| e["ownerId"].as_str())
                .unwrap_or(owner);
            let Some(p) = room.players.get(owner) else {
                continue;
            };
            room.combat_effects.insert(dot_key,json!({"kind":"dot","status":kind,"ownerId":owner,"ep":p.map_epoch,
                "targetId":target,"targetEp":room.players.get(target).map(|p|p.map_epoch),"dps":dps,"ma":ma,"until":until.max(old_until),"nextAt":next_at}));
        } else if kind == "slow" && room.enemies.contains_key(target) {
            let key = format!("enemy_slow:{target}");
            let old = room.combat_effects.get(&key);
            let mult = old
                .filter(|e| e["until"].as_i64().unwrap_or(0) > now)
                .map(|e| number(e, "mult"))
                .unwrap_or(1.0)
                .min(eff["mult"].as_f64().unwrap_or(0.5));
            let until = old
                .and_then(|e| e["until"].as_i64())
                .unwrap_or(0)
                .max(until);
            if let Some(p) = room.players.get(owner) {
                room.combat_effects.insert(key,json!({"kind":"enemy_status","status":"slow","ownerId":owner,"ep":p.map_epoch,"targetId":target,"mult":mult,"until":until}));
            }
        }
    }
    passives::fanout(state, room, observer_fx, now);
}

pub(crate) fn damage_player(
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    damage: f64,
    now: i64,
) -> f64 {
    damage_player_inner(None, room, attacker, target, damage, now, false)
}

/// `over_time` prevents DOT ticks from arming or consuming Ma Khí.
pub(crate) fn damage_player_with_passives(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    damage: f64,
    now: i64,
    over_time: bool,
) -> f64 {
    if room.social_runtime.contains_key(COMBAT_STAGED) {
        return damage_player_inner(Some(state), room, attacker, target, damage, now, over_time);
    }
    if !flush_pending_combat(state, room) {
        return 0.0;
    }
    let mut draft = CombatDraft::new(room);
    let dealt = damage_player_inner(
        Some(state),
        &mut draft.room,
        attacker,
        target,
        damage,
        now,
        over_time,
    );
    if draft.publish(state, room, "player.hurt") {
        dealt
    } else {
        0.0
    }
}

fn damage_player_inner(
    state: Option<&AppState>,
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    damage: f64,
    now: i64,
    over_time: bool,
) -> f64 {
    // Delayed damage, retaliation and environmental callbacks can bypass the
    // initial cast admission. Spectators cannot deal or receive any damage.
    if [attacker, target]
        .into_iter()
        .filter_map(|id| room.players.get(id))
        .any(crate::systems::tournament::is_spectator)
    {
        return 0.0;
    }
    let damage = if state.is_some() {
        let outgoing = room
            .players
            .get(attacker)
            .map(|p| crate::systems::social_activities::tam_lo_outgoing(p, damage, now))
            .unwrap_or(damage);
        room.players
            .get(target)
            .map(|p| crate::systems::social_activities::tam_lo_incoming(p, outgoing, now))
            .unwrap_or(outgoing)
    } else {
        damage
    };
    let damage = crate::systems::social_activities::linh_thu_incoming(room, target, damage, now);
    let attacker_visible = combat_actor_visible_to(state, room, target, attacker, now);
    let Some(p) = room.players.get_mut(target) else {
        return 0.0;
    };
    if p.downed || p.invuln_until_ms > now || !damage.is_finite() || damage <= 0.0 {
        return 0.0;
    }
    p.meditating = false;
    if p.state == "sit" {
        p.state = "idle".into();
    }
    p.last_combat_ms = now;
    let mut observer_fx = Vec::new();
    let damage = state
        .map(|state| passives::reduce_damage(state, p, damage, over_time, now, &mut observer_fx))
        .unwrap_or(damage);
    // Public takeDamage wakes sleep on a positive hit before Nhập Định or any
    // shield absorbs it. Burn/wound DOT use that same path; independent stun
    // remains in force after sleep ends.
    if damage > 0.0 && status_active(p, "ngu", now) {
        if let Some(statuses) = p.save[COMBAT_STATUS].as_object_mut() {
            statuses.remove("ngu");
        }
    }
    if status_active(p, "nhapDinh", now) {
        let value = number(&p.save[COMBAT_STATUS]["nhapDinh"], "absorbed") + damage;
        p.save[COMBAT_STATUS]["nhapDinh"]["absorbed"] = json!(value);
        if state.is_some() {
            passives::send_vitals(p);
        }
        send_to_player(p, &status_packet(p, now));
        passives::fanout(state, room, observer_fx, now);
        return 0.0;
    }
    let mut left = damage;
    if status_active(p, "form", now) {
        let guard = number(&p.save[COMBAT_STATUS]["form"], "guard");
        let absorbed = guard.min(left);
        p.save[COMBAT_STATUS]["form"]["guard"] = json!(guard - absorbed);
        left -= absorbed;
    }
    left = crate::systems::inventory::talisman_shield_absorb(p, left, now);
    left = crate::systems::social_activities::linh_thu_absorb(p, left, now);
    let before = p.hp + p.bp;
    let shielded = p.bp.min(left);
    p.bp -= shielded;
    let hp_damage = left - shielded;
    let (hp_damage, heal, defense) = state
        .map(|state| passives::health_defense(state, p, hp_damage, now))
        .unwrap_or((hp_damage, 0.0, None));
    p.hp = (p.hp - hp_damage).max(0.0);
    // Credit the hit before reactive healing, so a heal cannot erase damage
    // already dealt in a duel or tournament ledger.
    let dealt = (before - p.hp - p.bp).max(0.0);
    let healed = (heal * healing_multiplier(p, now))
        .round()
        .max(0.0)
        .min((p.hp_max - p.hp).max(0.0));
    p.hp += healed;
    if let Some(id) = defense {
        passives::health_defense_fx(
            p,
            id,
            (left - shielded - hp_damage).max(0.0),
            healed,
            &mut observer_fx,
        );
    }
    if let Some(state) = state {
        passives::after_damage(state, p, now, &mut observer_fx);
        passives::send_vitals(p);
    }
    send_to_player(
        p,
        &json!({"op":"hurt","hp":p.hp.round(),"bp":p.bp.round(),"dmg":dealt.round(),"byId":if attacker_visible {Some(attacker)} else {None}}),
    );
    send_to_player(p, &status_packet(p, now));
    if p.hp <= 0.0 {
        knock_down_player(p, now);
    }
    let killed = p.downed;
    if let Some(state) = state.filter(|_| killed) {
        crate::systems::social_activities::hac_thi_knockout(state, room, attacker, target, now);
    }
    if state.is_some() && killed {
        // Keep the score in the same CombatDraft as the fatal HP debit. A
        // rejected save rolls back both, and a repeated hit on a downed actor
        // exits before it can award another kill.
        if let Some(victim) = room.players.get(target).cloned() {
            if let Some(killer) = room.players.get_mut(attacker) {
                crate::systems::social_activities::record_ranking_activity_kill(
                    killer, &victim, now,
                );
            }
        }
    }
    if state.is_some_and(|state| {
        !crate::systems::social_activities::linh_thu_record_damage(
            state, room, attacker, target, dealt, killed, now,
        )
    }) {
        crate::systems::social_activities::record_activity_damage(
            room, attacker, target, dealt, killed, now,
        );
    }
    if !over_time {
        if let Some(state) = state {
            doc_skills::retaliate(state, room, attacker, target, now);
        }
    }
    passives::fanout(state, room, observer_fx, now);
    crate::systems::tournament::record_damage(room, attacker, target, dealt, now);
    crate::systems::multiplayer::record_duel_damage(room, attacker, target, dealt, now);
    broadcast_combat(
        state,
        room,
        &json!({"op":"hit","id":target,"pl":true,"dmg":dealt.round(),"by":attacker}),
        &[attacker, target],
        now,
    );
    dealt
}

pub(crate) async fn hit_target(
    state: &Arc<AppState>,
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    damage: f64,
    effect: &Value,
    power: f64,
    now: i64,
) -> bool {
    if !room.social_runtime.contains_key(COMBAT_STAGED) {
        if !flush_pending_combat(state, room) {
            return false;
        }
        let mut draft = CombatDraft::new(room);
        let hit = hit_target_context(
            state,
            &mut draft.room,
            owner,
            target,
            damage,
            effect,
            power,
            now,
            false,
        )
        .await;
        return draft.publish(state, room, "combat.hit") && hit;
    }
    hit_target_context(
        state, room, owner, target, damage, effect, power, now, false,
    )
    .await
}

pub(super) async fn hit_target_context(
    state: &Arc<AppState>,
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    damage: f64,
    effect: &Value,
    power: f64,
    now: i64,
    over_time: bool,
) -> bool {
    if room.enemies.get(target).is_some_and(|e| !e.dead) {
        if !apply_damage_to_enemy(state, room, owner, target, damage, None).await {
            return false;
        }
        apply_status_with_passives(state, room, owner, target, effect, power, now);
        true
    } else if can_pvp(state, room, owner, target, now)
        && room
            .players
            .get(target)
            .is_some_and(|p| p.invuln_until_ms <= now)
    {
        let refresh = state
            .game_data
            .pointer("/CONFIG/DO_SAT/REFRESH")
            .and_then(Value::as_i64)
            .unwrap_or(60)
            .max(0)
            * 1000;
        for id in [owner, target] {
            if let Some(p) = room.players.get_mut(id) {
                if p.do_sat && p.do_sat_until_ms > now {
                    p.do_sat_until_ms = p.do_sat_until_ms.max(now + refresh);
                }
            }
        }
        damage_player_with_passives(state, room, owner, target, damage, now, over_time);
        apply_status_with_passives(state, room, owner, target, effect, power, now);
        true
    } else {
        false
    }
}

pub(crate) fn point_blocked(state: &AppState, map: &str, x: f64, y: f64, flying: bool) -> bool {
    let Some(map) = state.find_map_def(map) else {
        return true;
    };
    let tile = state
        .game_data
        .pointer("/CONFIG/TILE")
        .and_then(Value::as_f64)
        .unwrap_or(32.0);
    if !x.is_finite()
        || !y.is_finite()
        || x < 0.0
        || y < 0.0
        || x >= number(&map, "width") * tile
        || y >= number(&map, "height") * tile
    {
        return true;
    }
    let cell = map["ground"]
        .as_array()
        .and_then(|a| a.get((y / tile) as usize))
        .and_then(Value::as_str)
        .and_then(|s| s.chars().nth((x / tile) as usize));
    let Some(cell) = cell else {
        return true;
    };
    let terrain = &map["legend"][cell.to_string()];
    if flying {
        terrain["flyBlock"].as_bool().unwrap_or(false)
    } else {
        terrain["block"].as_bool().unwrap_or(false)
    }
}

pub(crate) fn distance_to_segment(px: f64, py: f64, x: f64, y: f64, tx: f64, ty: f64) -> f64 {
    let dx = tx - x;
    let dy = ty - y;
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 {
        ((px - x) * dx + (py - y) * dy) / len
    } else {
        0.0
    }
    .clamp(0.0, 1.0);
    (px - x - dx * t).hypot(py - y - dy * t)
}

/// Prepare a map talisman without mutating resources. A failed target/sweep never
/// consumes a leaf, SP, or a cooldown.
pub(crate) fn prepare_talisman(
    state: &AppState,
    room: &MapRoom,
    owner: &str,
    def: &Value,
    payload: &Value,
    now: i64,
) -> Result<Value, String> {
    let p = room.players.get(owner).ok_or("Chưa có thân thể.")?;
    let id = def["id"].as_str().unwrap_or("");
    let mut plan = json!({"kind":id,"x":p.x,"y":p.y,"ox":p.x,"oy":p.y,"power":p.skill_power,"def":def,"nextAt":now,"lastAt":now});
    if ["han_bang", "loi_dong"].contains(&id) {
        let ax = number(payload, "aimX");
        let ay = number(payload, "aimY");
        let d = (ax - p.x).hypot(ay - p.y);
        let range = number(def, "range");
        let scale = if d > range { range / d } else { 1.0 };
        let x = p.x + (ax - p.x) * scale;
        let y = p.y + (ay - p.y) * scale;
        if point_blocked(state, &p.map_id, x, y, p.fly != 0)
            || crate::systems::formation::blocks_segment(room, p.x, p.y, x, y)
        {
            return Err("Điểm ngắm bị chắn.".into());
        }
        plan["x"] = json!(x);
        plan["y"] = json!(y);
        if id == "han_bang" {
            let Some(target) =
                targets_in_radius(state, room, owner, x, y, number(def, "pickR"), 1, now)
                    .into_iter()
                    .next()
            else {
                return Err("Không có mục tiêu hợp lệ ở điểm ngắm.".into());
            };
            plan["targetId"] = json!(target);
        } else {
            plan["nextAt"] = json!(now + (number(def, "telegraph") * 1000.0) as i64);
        }
    } else if ["hoa_phu", "tho_don", "kim_o"].contains(&id) {
        let dx = number(payload, "dirX");
        let dy = number(payload, "dirY");
        let len = dx.hypot(dy);
        if !len.is_finite() || len <= 1e-4 {
            return Err("Hướng ngắm không hợp lệ.".into());
        }
        let dx = dx / len;
        let dy = dy / len;
        plan["dx"] = json!(dx);
        plan["dy"] = json!(dy);
        if id == "tho_don" {
            if movement_multiplier_with_passives(state, p, now) <= 0.0
                || status_active(p, "giuBong", now)
            {
                return Err("Đang bị giữ chân.".into());
            }
            let step = number(def, "sweepStep").max(1.0);
            let dash = number(def, "dash");
            let mut distance = step;
            let mut last = 0.0;
            while distance <= dash {
                let x = p.x + dx * distance;
                let y = p.y + dy * distance;
                if [(-8.0, -6.0), (8.0, -6.0), (-8.0, 6.0), (8.0, 6.0)]
                    .iter()
                    .any(|(ox, oy)| point_blocked(state, &p.map_id, x + ox, y + oy, p.fly != 0))
                    || crate::systems::formation::blocks_segment(room, p.x, p.y, x, y)
                {
                    break;
                }
                last = distance;
                distance += step;
            }
            if last < number(def, "minDash") {
                return Err("Phía trước không đủ chỗ độn thổ.".into());
            }
            plan["x"] = json!(p.x + dx * last);
            plan["y"] = json!(p.y + dy * last);
        } else {
            let active: Vec<_> = room
                .combat_effects
                .values()
                .filter(|e| e["kind"].as_str() == Some(id))
                .collect();
            let own = active
                .iter()
                .filter(|e| e["ownerId"].as_str() == Some(owner))
                .count();
            let own_limit = if id == "hoa_phu" {
                number(def, "maxBoltsPerChar")
            } else {
                number(def, "maxPerChar")
            };
            let room_limit = number(def, "maxBoltsPerRoom");
            if own >= own_limit.max(1.0) as usize
                || (room_limit > 0.0 && active.len() >= room_limit as usize)
            {
                return Err("Đã có quá nhiều phù đang bay.".into());
            }
            plan["distance"] = json!(0.0);
            plan["hitIds"] = json!([]);
            plan["createdAt"] = json!(now);
        }
    } else {
        return Err("Không phải phù bản đồ.".into());
    }
    Ok(plan)
}

pub(crate) fn commit_talisman(
    state: Option<&AppState>,
    room: &mut MapRoom,
    owner: &str,
    plan: Value,
    now: i64,
) -> Value {
    let id = plan["kind"].as_str().unwrap_or("");
    let mut fx = json!({"k":format!("phu_{id}"),"x":plan["x"],"y":plan["y"],"ox":plan["ox"],"oy":plan["oy"]});
    if id == "tho_don" {
        if let Some(p) = room.players.get_mut(owner) {
            p.x = number(&plan, "x");
            p.y = number(&plan, "y");
            p.last_combat_ms = now;
            p.state = "idle".into();
            send_to_player(p, &json!({"op":"you","x":p.x,"y":p.y,"ep":p.map_epoch}));
        }
        fx["x0"] = plan["ox"].clone();
        fx["y0"] = plan["oy"].clone();
    } else {
        let effect_id = enqueue(room, owner, plan.clone());
        match id {
            "hoa_phu" => {
                fx["k"] = json!("phu_hoa_ban");
                fx["bid"] = json!(effect_id);
                fx["vx"] = json!(number(&plan, "dx") * number(&plan["def"], "speed"));
                fx["vy"] = json!(number(&plan, "dy") * number(&plan["def"], "speed"));
                fx["d"] = plan["def"]["range"].clone();
            }
            "loi_dong" => {
                fx["k"] = json!("phu_loi_bao");
                fx["r"] = plan["def"]["radius"].clone();
                fx["t"] = plan["def"]["telegraph"].clone();
            }
            "kim_o" => {
                fx["dx"] = json!(number(&plan, "dx") * 1000.0);
                fx["dy"] = json!(number(&plan, "dy") * 1000.0);
                fx["d"] = plan["def"]["range"].clone();
            }
            _ => {}
        }
    }
    let targets: Vec<_> = plan["targetId"].as_str().into_iter().collect();
    effect_fx(state, room, owner, fx.clone(), &targets, now);
    fx
}

pub(crate) async fn tick_effects(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    if room.social_runtime.contains_key(COMBAT_STAGED) {
        tick_effects_uncommitted(state, room, now).await;
        return;
    }
    if !flush_pending_combat(state, room) {
        return;
    }
    // Empty effect queues have no timers or entities to advance. Recovery above
    // still owns any packets waiting for a durable acknowledgement.
    if room.combat_effects.is_empty() {
        return;
    }
    let mut draft = CombatDraft::new(room);
    tick_effects_uncommitted(state, &mut draft.room, now).await;
    draft.publish(state, room, "combat.effects");
}

async fn tick_effects_uncommitted(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    let ids: Vec<_> = room.combat_effects.keys().cloned().collect();
    for id in ids {
        let Some(mut fx) = room.combat_effects.remove(&id) else {
            continue;
        };
        let kind = fx["kind"].as_str().unwrap_or("").to_string();
        if kind == "enemy_status" {
            // Already-applied controls belong to the target until expiry.
            // Losing a caster must not lose sleep's independent stun ledger.
            if fx["until"].as_i64().unwrap_or(0) > now
                && target_position(room, fx["targetId"].as_str().unwrap_or("")).is_some()
            {
                room.combat_effects.insert(id, fx);
            } else {
                enemy_controls::expire(room, &fx, now);
            }
            continue;
        }
        let owner = fx["ownerId"].as_str().unwrap_or("").to_string();
        if !room
            .players
            .get(&owner)
            .is_some_and(|p| !p.downed && fx["ep"].as_u64() == Some(p.map_epoch as u64))
        {
            continue;
        }
        if fx["formationId"]
            .as_str()
            .is_some_and(|id| !room.formations.contains_key(id))
        {
            continue;
        }
        if kind == "dot" {
            let target = fx["targetId"].as_str().unwrap_or("").to_string();
            let until = fx["until"].as_i64().unwrap_or(0);
            let next = fx["nextAt"].as_i64().unwrap_or(until + 1);
            if target_position(room, &target).is_none()
                || room
                    .players
                    .get(&target)
                    .is_some_and(|p| fx["targetEp"].as_u64() != Some(p.map_epoch as u64))
            {
                continue;
            }
            if now >= next && next <= until {
                if !hit_target_context(
                    state,
                    room,
                    &owner,
                    &target,
                    number(&fx, "dps"),
                    &Value::Null,
                    0.0,
                    now,
                    true,
                )
                .await
                {
                    room.combat_effects.insert(id, fx);
                    continue;
                }
                // Effects are advanced at 10 Hz, but a slow durable commit may
                // miss several frames. Apply only this tick and schedule the
                // next one from the current time instead of replaying the
                // overdue backlog one tick per frame.
                fx["nextAt"] = json!(now.saturating_add(1000));
            }
            if now < until && target_position(room, &target).is_some() {
                room.combat_effects.insert(id, fx);
            }
            continue;
        }
        if fx["nextAt"].as_i64().unwrap_or(0) > now {
            room.combat_effects.insert(id, fx);
            continue;
        }
        if kind == "skill_bolt" {
            if tick_skill_bolt(state, room, &owner, &mut fx, now).await {
                room.combat_effects.insert(id, fx);
            }
            continue;
        }
        let def = &fx["def"];
        let power = number(&fx, "power");
        let x = number(&fx, "x");
        let y = number(&fx, "y");
        match kind.as_str() {
            "support" => {
                let (x, y) = if def["thanhChu"]["bamThan"] == true {
                    room.players
                        .get(&owner)
                        .map(|p| (p.x, p.y))
                        .unwrap_or((x, y))
                } else {
                    (x, y)
                };
                apply_support(state, room, &owner, def, x, y, now);
            }
            "nhap_release" => {
                let absorbed = room
                    .players
                    .get(&owner)
                    .map(|p| number(&p.save[COMBAT_STATUS]["nhapDinh"], "absorbed"))
                    .unwrap_or(0.0);
                if let Some(p) = room.players.get_mut(&owner) {
                    if let Some(status) = p.save[COMBAT_STATUS].as_object_mut() {
                        status.remove("nhapDinh");
                    }
                    send_to_player(p, &status_packet(p, now));
                }
                let rule = &def["nhapDinh"];
                let targets = targets_in_radius(
                    state,
                    room,
                    &owner,
                    x,
                    y,
                    number(rule, "tam"),
                    def["maxTargets"].as_u64().unwrap_or(3) as usize,
                    now,
                );
                let floor = if targets.len() == 1 && number(rule, "sanMot") > 0.0 {
                    number(rule, "sanMot")
                } else {
                    number(rule, "san")
                };
                let base = (power * number(def, "coef")).round().max(1.0);
                let damage = (base * floor.max(0.0)).max(
                    (absorbed * number(rule, "hoan").max(0.0))
                        .min(base * number(rule, "tran").max(floor)),
                );
                let effect = json!({"kind":"cam_an","time":rule["camAn"]});
                for target in targets {
                    hit_target(state, room, &owner, &target, damage, &effect, power, now).await;
                }
                effect_fx(
                    Some(state),
                    room,
                    &owner,
                    json!({"k":"phan_am","x":x,"y":y,"n":damage}),
                    &[],
                    now,
                );
            }
            "han_bang" => {
                let target = fx["targetId"].as_str().unwrap_or("");
                let eff = json!({"kind":"slow","time":def["slowTime"],"mult":def["slowMult"]});
                hit_target(
                    state,
                    room,
                    &owner,
                    target,
                    number(def, "dmg"),
                    &eff,
                    power,
                    now,
                )
                .await;
            }
            "loi_dong" => {
                let eff = json!({"kind":"stun","time":def["stunTime"]});
                for target in targets_in_radius(
                    state,
                    room,
                    &owner,
                    x,
                    y,
                    number(def, "radius"),
                    usize::MAX,
                    now,
                ) {
                    hit_target(
                        state,
                        room,
                        &owner,
                        &target,
                        number(def, "dmg"),
                        &eff,
                        power,
                        now,
                    )
                    .await;
                }
            }
            "impact" => {
                let maximum = fx["maxTargets"].as_u64().unwrap_or(u64::MAX) as usize;
                let targets = if let Some(target) = fx["targetId"].as_str() {
                    if target_position(room, target)
                        .is_some_and(|(tx, ty)| (tx - x).hypot(ty - y) <= number(&fx, "radius"))
                    {
                        vec![target.to_string()]
                    } else {
                        vec![]
                    }
                } else {
                    targets_in_radius(
                        state,
                        room,
                        &owner,
                        x,
                        y,
                        number(&fx, "radius"),
                        maximum,
                        now,
                    )
                };
                for target in targets {
                    hit_target(
                        state,
                        room,
                        &owner,
                        &target,
                        number(&fx, "damage"),
                        &fx["effect"],
                        power,
                        now,
                    )
                    .await;
                }
            }
            "hoa_phu" => {
                let elapsed = (now - fx["lastAt"].as_i64().unwrap_or(now)).max(0) as f64 / 1000.0;
                let distance = number(&fx, "distance");
                let travel = (number(def, "speed") * elapsed.min(0.25))
                    .min((number(def, "range") - distance).max(0.0));
                let dx = number(&fx, "dx");
                let dy = number(&fx, "dy");
                let steps = (travel / 4.0).ceil().max(1.0) as usize;
                let map = room.map_id.clone();
                let mut impact = None;
                for step in 1..=steps {
                    let t = travel * step as f64 / steps as f64;
                    let px = x + dx * t;
                    let py = y + dy * t;
                    let hit_targets =
                        targets_in_radius(state, room, &owner, px, py, number(def, "hitR"), 1, now);
                    if point_blocked(state, &map, px, py, false)
                        || crate::systems::formation::blocks_segment(room, x, y, px, py)
                        || !hit_targets.is_empty()
                    {
                        impact = Some((px, py, hit_targets));
                        break;
                    }
                }
                if let Some((px, py, hit_targets)) = impact {
                    let targets = targets_in_radius(
                        state,
                        room,
                        &owner,
                        px,
                        py,
                        number(def, "blastR"),
                        usize::MAX,
                        now,
                    );
                    for target in &targets {
                        hit_target(
                            state,
                            room,
                            &owner,
                            target,
                            number(def, "dmg"),
                            &Value::Null,
                            power,
                            now,
                        )
                        .await;
                    }
                    let target_ids: Vec<_> = hit_targets
                        .iter()
                        .chain(targets.iter())
                        .map(String::as_str)
                        .collect();
                    effect_fx(
                        Some(state),
                        room,
                        &owner,
                        json!({"k":"phu_hoa_no","bid":id,"x":px,"y":py,"r":def["blastR"]}),
                        &target_ids,
                        now,
                    );
                } else if distance + travel < number(def, "range") {
                    fx["x"] = json!(x + dx * travel);
                    fx["y"] = json!(y + dy * travel);
                    fx["distance"] = json!(distance + travel);
                    fx["lastAt"] = json!(now);
                    room.combat_effects.insert(id, fx);
                } else {
                    effect_fx(
                        Some(state),
                        room,
                        &owner,
                        json!({"k":"phu_hoa_no","bid":id,"x":x+dx*travel,"y":y+dy*travel,"r":def["blastR"]}),
                        &[],
                        now,
                    );
                }
            }
            "kim_o" => {
                let age = (now - fx["createdAt"].as_i64().unwrap_or(now)).max(0) as f64 / 1000.0
                    - number(def, "delay");
                if age < 0.0 {
                    room.combat_effects.insert(id, fx);
                    continue;
                }
                let Some(profile) = def["profile"].as_array() else {
                    continue;
                };
                let step = number(def, "step").max(0.001);
                let index = age / step;
                let head = if index >= profile.len().saturating_sub(1) as f64 {
                    1.0
                } else {
                    let i = index.floor() as usize;
                    let a = profile[i].as_f64().unwrap_or(0.0);
                    let b = profile[i + 1].as_f64().unwrap_or(1.0);
                    a + (b - a) * index.fract()
                };
                let end = number(def, "range") * head;
                let start = number(&fx, "distance");
                let dx = number(&fx, "dx");
                let dy = number(&fx, "dy");
                let ox = number(&fx, "ox");
                let oy = number(&fx, "oy");
                let mut hit_ids = fx["hitIds"].as_array().cloned().unwrap_or_default();
                let targets = targets_in_radius(
                    state,
                    room,
                    &owner,
                    ox,
                    oy,
                    number(def, "range") + number(def, "width"),
                    usize::MAX,
                    now,
                );
                let eff = json!({"kind":"burn","time":def["burn"]["time"],"dpsCoef":def["burn"]["dpsCoef"]});
                for target in targets {
                    if hit_ids.iter().any(|v| v.as_str() == Some(target.as_str())) {
                        continue;
                    }
                    if target_position(room, &target).is_some_and(|(tx, ty)| {
                        distance_to_segment(
                            tx,
                            ty,
                            ox + dx * start,
                            oy + dy * start,
                            ox + dx * end,
                            oy + dy * end,
                        ) <= number(def, "width") / 2.0
                    }) {
                        hit_target(
                            state,
                            room,
                            &owner,
                            &target,
                            (power * number(def, "coef")).round().max(1.0),
                            &eff,
                            power,
                            now,
                        )
                        .await;
                        hit_ids.push(json!(target));
                    }
                }
                let still_active =
                    age < (profile.len().saturating_sub(1) as f64 * step) + number(def, "tail");
                fx["hitIds"] = json!(hit_ids);
                fx["distance"] = json!(end);
                if still_active {
                    room.combat_effects.insert(id, fx);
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

    fn tournament_player(state: &Arc<AppState>, id: &str, team: u64) -> OnlinePlayer {
        let mut p = test_support::player(state);
        p.id = id.into();
        p.user_id = id.into();
        p.map_id = "dai_hoi_doi".into();
        p.khu = 123;
        p.hp = 20.0;
        p.mp = 0.0;
        p.skill_ready_at.insert("_tournament".into(), 100_000);
        p.save["svTournament"] =
            json!({"match":"team-fixture","team":team,"starts":1000,"ends":100000});
        enroll_combat_player(state, &p);
        p
    }

    #[test]
    fn tournament_teams_override_old_alliances_and_spectators_or_ladder_copies_are_never_allies() {
        let state = test_support::state();
        let mut a = tournament_player(&state, "a", 0);
        let mut teammate = tournament_player(&state, "teammate", 0);
        let mut enemy = tournament_player(&state, "enemy", 1);
        a.party_id = Some("old-party".into());
        a.sect_id = Some("old-sect".into());
        a.co_chien = "lam".into();
        enemy.party_id = a.party_id.clone();
        enemy.sect_id = a.sect_id.clone();
        enemy.co_chien = a.co_chien.clone();
        assert!(allied(&a, &teammate));
        assert!(allied(&teammate, &a));
        assert!(!allied(&a, &enemy));
        teammate.khu += 1;
        assert!(!allied(&a, &teammate));
        teammate.khu = a.khu;
        teammate.save["svTournament"]["match"] = json!("another-match");
        assert!(!allied(&a, &teammate));
        teammate.save["svTournament"]["match"] = json!("team-fixture");
        teammate
            .skill_ready_at
            .insert("_tournament_spectator".into(), 100_000);
        assert!(!allied(&a, &teammate));
        assert!(!allied(&teammate, &teammate));
        a.skill_ready_at.clear();
        enemy.skill_ready_at.clear();
        a.save.as_object_mut().unwrap().remove("svTournament");
        enemy.save.as_object_mut().unwrap().remove("svTournament");
        assert!(allied(&a, &enemy));
        enemy.party_id = None;
        assert!(allied(&a, &enemy));
        enemy.sect_id = None;
        assert!(allied(&a, &enemy));
        enemy.co_chien.clear();
        assert!(!allied(&a, &enemy));
        enemy.party_id = a.party_id.clone();
        a.save["svChienBang"] = json!({"match":"copy-fixture","opponent":"enemy"});
        enemy.save["svChienBang"] = json!({"match":"copy-fixture","opponent":"a"});
        assert!(!allied(&a, &enemy));
        assert!(allied(&a, &a));
    }

    #[tokio::test]
    async fn support_and_mana_formation_use_assigned_team_and_exclude_enemy_old_party_and_spectators(
    ) {
        let state = test_support::state();
        let arc = state.get_or_create_room("dai_hoi_doi", 123);
        let mut room = arc.write().await;
        room.enemies.clear();
        for (id, team) in [
            ("caster", 0),
            ("teammate", 0),
            ("enemy", 1),
            ("spectator", 0),
        ] {
            let mut p = tournament_player(&state, id, team);
            if id != "teammate" {
                p.party_id = Some("old-party".into());
                p.sect_id = Some("old-sect".into());
                p.co_chien = "lam".into();
            }
            if id == "spectator" {
                p.skill_ready_at
                    .insert("_tournament_spectator".into(), 100_000);
            }
            room.players.insert(id.into(), p);
        }
        let support = state.game_data["Skills_DEFS"]
            .as_object()
            .unwrap()
            .values()
            .find(|d| d["thanhChu"].is_object())
            .unwrap()
            .clone();
        let (x, y) = (room.players["caster"].x, room.players["caster"].y);
        assert_eq!(
            apply_support(&state, &mut room, "caster", &support, x, y, 2000),
            2
        );
        assert!(room.players["caster"].hp > 20.0);
        assert!(room.players["teammate"].hp > 20.0);
        assert_eq!(room.players["enemy"].hp, 20.0);
        assert_eq!(room.players["spectator"].hp, 20.0);
        let id = state.game_data["Formations"]["DEFS"]
            .as_object()
            .unwrap()
            .iter()
            .find(|(_, d)| d["effect"] == "restore_mp")
            .unwrap()
            .0
            .clone();
        room.formations.insert(
            "team-mana".into(),
            json!({"id":"team-mana","defId":id,
            "ownerId":"caster","x":x,"y":y,"power":10,"nextEffectAt":2000,"effectIndex":0}),
        );
        crate::systems::formation::tick_effects(&state, &mut room, 2000).await;
        assert!(room.players["caster"].mp > 0.0);
        assert!(room.players["teammate"].mp > 0.0);
        assert_eq!(room.players["enemy"].mp, 0.0);
        assert_eq!(room.players["spectator"].mp, 0.0);
    }

    async fn fixture() -> (Arc<AppState>, Arc<tokio::sync::RwLock<MapRoom>>, String) {
        let state = test_support::state();
        let enemy = state
            .get_or_create_room("thanh_truc_lam", 1)
            .read()
            .await
            .enemies
            .values()
            .next()
            .unwrap()
            .clone();
        let id = enemy.id.clone();
        let room = state.get_or_create_room("tan_vien", 1);
        {
            let mut room = room.write().await;
            room.enemies.clear();
            let mut enemy = enemy;
            enemy.x = 304.0;
            enemy.y = 848.0;
            enemy.hp = 1000.0;
            enemy.hp_max = 1000.0;
            room.enemies.insert(id.clone(), enemy);
            let mut p = test_support::player(&state);
            p.skill_power = 10.0;
            enroll_combat_player(&state, &p);
            room.players.insert(p.id.clone(), p);
        }
        (state, room, id)
    }

    #[tokio::test]
    async fn charm_status_preserves_fixed_caster_anchor_in_native_packets() {
        let (state, arc, _) = fixture().await;
        let mut room = arc.write().await;
        let mut target = test_support::player(&state);
        target.id = "charmed".into();
        target.x = 500.0;
        target.y = 900.0;
        room.players.insert(target.id.clone(), target);
        let owner = room.players.get_mut("test-player").unwrap();
        owner.x = 272.0;
        owner.y = 848.0;
        apply_status_with_passives(
            &state,
            &mut room,
            "test-player",
            "charmed",
            &json!({"kind":"me","time":3.0}),
            10.0,
            1000,
        );
        let packet = status_packet(&room.players["charmed"], 1500);
        assert_eq!(packet["mx"], 272.0);
        assert_eq!(packet["my"], 848.0);
        assert!(packet["me"].as_f64().unwrap() > 0.0);
        room.players.get_mut("test-player").unwrap().x = 350.0;
        let packet = status_packet(&room.players["charmed"], 2000);
        assert_eq!(
            packet["mx"], 272.0,
            "charm anchors at application, not a moving caster"
        );
        assert_eq!(packet["my"], 848.0);
    }

    #[tokio::test]
    async fn enemy_root_blocks_walking_but_preserves_actual_in_range_attacks() {
        let (state, arc, id) = fixture().await;
        let now = AppState::now_ms();
        let (x, y);
        {
            let mut room = arc.write().await;
            let player = room.players.get_mut("test-player").unwrap();
            player.hp = 1000.0;
            player.hp_max = 1000.0;
            player.bp = 0.0;
            player.bp_max = 0.0;
            (x, y) = (player.x, player.y);
            let enemy = room.enemies.get_mut(&id).unwrap();
            enemy.x = x + 20.0;
            enemy.y = y;
            enemy.range = 40.0;
            enemy.atk = 20.0;
            enemy.speed = 80.0;
            enemy.leash_range = 10000.0;
            enemy.last_attack_ms = 0;
            enemy.hit_cooldown_ms = 0;
            enemy.stun_t = 0.0;
            enemy.aggro_target = Some("test-player".into());
            apply_status_with_passives(
                &state,
                &mut room,
                "test-player",
                &id,
                &json!({"kind":"root","time":10.0}),
                10.0,
                now,
            );
            assert_eq!(room.enemies[&id].stun_t, 0.0);
        }
        tick_room(&state, arc.clone(), now + 1, 1.0).await;
        let before;
        {
            let mut room = arc.write().await;
            assert!(
                room.players["test-player"].hp < 1000.0,
                "root does not stun attacks"
            );
            before = room.players["test-player"].hp;
            let enemy = room.enemies.get_mut(&id).unwrap();
            enemy.x = x + 200.0;
            enemy.y = y;
        }
        tick_room(&state, arc.clone(), now + 101, 1.0).await;
        let room = arc.read().await;
        assert_eq!(room.enemies[&id].x, x + 200.0);
        assert_eq!(room.enemies[&id].y, y);
        assert_eq!(room.players["test-player"].hp, before);
    }

    #[tokio::test]
    async fn empty_effect_queue_preserves_state_and_recovers_pending_packets_once() {
        let (state, arc, enemy) = fixture().await;
        let mut room = arc.write().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let player = room.players.get_mut("test-player").unwrap();
        player.tx = tx;
        state
            .transact_player_state(player, |_| (json!({"ok":true}), true))
            .unwrap();
        let committed = player.persisted_save();
        let enemy_hp = room.enemies[&enemy].hp;
        assert!(room.combat_effects.is_empty());

        test_support::fail_writes(&state, true);
        tick_effects(&state, &mut room, 1000).await;
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert_eq!(room.enemies[&enemy].hp, enemy_hp);
        assert!(room.combat_effects.is_empty());
        assert!(room.social_runtime.is_empty());
        assert!(rx.try_recv().is_err());

        let packet = json!({"op":"kill","id":"already-committed","exp":0}).to_string();
        room.social_runtime.insert(
            COMBAT_PENDING.into(),
            json!({"test-player":[packet.clone()]}),
        );
        tick_effects(&state, &mut room, 1001).await;
        assert!(room.social_runtime.contains_key(COMBAT_PENDING));
        assert!(rx.try_recv().is_err());

        test_support::fail_writes(&state, false);
        tick_effects(&state, &mut room, 1002).await;
        assert_eq!(rx.try_recv().unwrap(), packet);
        assert!(!room.social_runtime.contains_key(COMBAT_PENDING));
        tick_effects(&state, &mut room, 1003).await;
        assert!(rx.try_recv().is_err());
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert_eq!(room.enemies[&enemy].hp, enemy_hp);
    }

    #[tokio::test]
    async fn fatal_dot_and_delayed_impact_remain_queued_when_the_reward_save_fails() {
        for dot in [true, false] {
            let (state, arc, enemy) = fixture().await;
            let mut room = arc.write().await;
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let player = room.players.get_mut("test-player").unwrap();
            player.tx = tx;
            state
                .transact_player_state(player, |_| (json!({"ok":true}), true))
                .unwrap();
            let before = player.persisted_save();
            let now = AppState::now_ms();
            let event = if dot {
                json!({"kind":"dot","targetId":enemy,"dps":2000,"nextAt":now,"until":now+3000})
            } else {
                json!({"kind":"impact","targetId":enemy,"damage":2000,"radius":40,
                    "x":304,"y":848,"nextAt":now,"power":10})
            };
            let id = enqueue(&mut room, "test-player", event);
            let pending = room.combat_effects[&id].clone();
            test_support::fail_writes(&state, true);
            tick_effects(&state, &mut room, now).await;
            assert_eq!(room.combat_effects[&id], pending);
            assert_eq!(room.enemies[&enemy].hp, 1000.0);
            assert!(!room.enemies[&enemy].dead);
            assert_eq!(room.players["test-player"].persisted_save(), before);
            assert!(room.loot.is_empty());
            assert!(rx.try_recv().is_err());

            test_support::fail_writes(&state, false);
            tick_effects(&state, &mut room, now).await;
            assert!(!room.combat_effects.contains_key(&id));
            assert!(room.enemies[&enemy].dead);
            assert_eq!(room.loot.len(), 1);
            let committed = room.players["test-player"].persisted_save();
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get("test-player")
                    .unwrap()
                    .save,
                committed
            );
            let mut kills = 0;
            while let Ok(raw) = rx.try_recv() {
                let packet: Value = serde_json::from_str(&raw).unwrap();
                kills += usize::from(packet["op"] == "kill");
            }
            assert_eq!(kills, 1);
            tick_effects(&state, &mut room, now + 1000).await;
            assert_eq!(room.players["test-player"].persisted_save(), committed);
            assert_eq!(room.loot.len(), 1);
            assert!(rx.try_recv().is_err());
        }
    }

    #[tokio::test]
    async fn dot_ticks_skip_overdue_backlog_and_resume_at_one_second_cadence() {
        let (state, arc, enemy) = fixture().await;
        let mut room = arc.write().await;
        let now = AppState::now_ms();
        let id = enqueue(
            &mut room,
            "test-player",
            json!({"kind":"dot","targetId":enemy,"dps":50,
                "nextAt":now+1000,"until":now+10_000}),
        );

        // A stalled interval processes one due tick, not all elapsed ticks.
        tick_effects(&state, &mut room, now + 3500).await;
        let after_stall = room.enemies[&enemy].hp;
        assert!(after_stall < 1000.0);
        assert_eq!(room.combat_effects[&id]["nextAt"], now + 4500);

        // Successive 100 ms room frames must not drain the missed backlog.
        for ms in [3600, 3700, 3800, 3900, 4000, 4100, 4200, 4300, 4400] {
            tick_effects(&state, &mut room, now + ms).await;
            assert_eq!(room.enemies[&enemy].hp, after_stall);
        }

        // The ordinary one-second DOT cadence resumes from the processed tick.
        tick_effects(&state, &mut room, now + 4499).await;
        assert_eq!(room.enemies[&enemy].hp, after_stall);
        tick_effects(&state, &mut room, now + 4500).await;
        assert!(room.enemies[&enemy].hp < after_stall);
        assert_eq!(room.combat_effects[&id]["nextAt"], now + 5500);
    }

    #[tokio::test]
    async fn player_damage_downing_and_observer_packets_roll_back_until_storage_recovers() {
        let state = test_support::state();
        let arc = state.get_or_create_room("tan_vien", 1);
        let mut room = arc.write().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let (observer_tx, mut observer_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut player = test_support::player(&state);
        player.hp = 10.0;
        player.bp = 0.0;
        player.do_sat = true;
        player.do_sat_until_ms = 10_000;
        player.tx = tx;
        enroll_combat_player(&state, &player);
        state
            .transact_player_state(&mut player, |_| (json!({"ok":true}), true))
            .unwrap();
        let before = player.persisted_save();
        room.players.insert(player.id.clone(), player);
        let mut observer = test_support::player(&state);
        observer.id = "observer".into();
        observer.user_id = "observer".into();
        observer.tx = observer_tx;
        enroll_combat_player(&state, &observer);
        room.players.insert(observer.id.clone(), observer);
        test_support::fail_writes(&state, true);
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                1000.0,
                2000,
                false
            ),
            0.0
        );
        assert_eq!(room.players["test-player"].persisted_save(), before);
        assert!(rx.try_recv().is_err());
        assert!(observer_rx.try_recv().is_err());
        test_support::fail_writes(&state, false);
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                1000.0,
                2000,
                false
            ),
            10.0
        );
        assert!(room.players["test-player"].downed);
        assert!(!room.players["test-player"].do_sat);
        let committed = room.players["test-player"].persisted_save();
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get("test-player")
                .unwrap()
                .save,
            committed
        );
        let mut downs = 0;
        while let Ok(raw) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&raw).unwrap();
            downs += usize::from(packet["op"] == "down");
        }
        assert_eq!(downs, 1);
        assert!(observer_rx.try_recv().is_ok());
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                1000.0,
                2001,
                false
            ),
            0.0
        );
        assert_eq!(room.players["test-player"].persisted_save(), committed);
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn pvp_requires_both_duel_members_and_respects_safe_maps_and_parties() {
        let (state, room, _) = fixture().await;
        let mut room = room.write().await;
        let now = AppState::now_ms();
        let mut other = test_support::player(&state);
        other.id = "other".into();
        other.user_id = "other".into();
        enroll_combat_player(&state, &other);
        room.players.insert(other.id.clone(), other);
        assert!(!can_pvp(&state, &room, "test-player", "other", now));
        room.players.get_mut("other").unwrap().do_sat = true;
        room.players.get_mut("other").unwrap().do_sat_until_ms = now + 10000;
        assert!(can_pvp(&state, &room, "test-player", "other", now)); // defending against a red name
        for p in room.players.values_mut() {
            p.party_id = Some("party".into());
        }
        assert!(!can_pvp(&state, &room, "test-player", "other", now));
        room.map_id = "hac_thi".into();
        for (a, b) in [("test-player", "other"), ("other", "test-player")] {
            let p = room.players.get_mut(a).unwrap();
            p.duel_target_id = Some(b.into());
            p.skill_ready_at.insert("_duel".into(), now + 10000);
        }
        assert!(can_pvp(&state, &room, "test-player", "other", now));
        room.map_id = "tam_ma".into();
        assert!(!can_pvp(&state, &room, "test-player", "other", now));
        room.map_id = "hac_thi".into();
        room.players.get_mut("other").unwrap().duel_target_id = None;
        assert!(!can_pvp(&state, &room, "test-player", "other", now));
        room.map_id = "thanh_truc_lam".into();
        for p in room.players.values_mut() {
            p.duel_target_id = None;
            p.party_id = None;
            p.do_sat = true;
            p.do_sat_until_ms = now + 10000;
            p.co_chien = "den".into();
        }
        assert!(can_pvp(&state, &room, "test-player", "other", now));
        room.map_id = "tam_ma".into();
        assert!(!can_pvp(&state, &room, "test-player", "other", now));
    }

    #[test]
    fn status_snapshots_preserve_buffs_and_movement_obeys_root_expiry_and_epoch() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save["svTalismanStatus"] =
            json!({"shield":{"hp":20,"until":9000},"haste":{"mult":1.3,"until":9000}});
        put_status(&mut p, "slow", json!({"until":5000,"mult":0.5}), 1000);
        assert_eq!(movement_multiplier(&p, 1000), 0.65);
        let snapshot = status_packet(&p, 1000);
        assert_eq!(snapshot["sh"], 20.0);
        assert_eq!(snapshot["ht"], 8.0);
        assert_eq!(snapshot["sl"], 4.0);
        put_status(&mut p, "root", json!({"until":2000}), 1000);
        assert_eq!(movement_multiplier(&p, 1500), 0.0);
        assert_eq!(movement_multiplier(&p, 2000), 0.65);
        p.map_epoch += 1;
        assert_eq!(movement_multiplier(&p, 2000), 1.3);
        tick_player_status(&mut p, 2000);
        assert_eq!(p.save[COMBAT_STATUS], json!({}));
    }

    #[tokio::test]
    async fn lightning_telegraph_uses_current_positions_and_stun_is_timed() {
        let (state, room, enemy) = fixture().await;
        let mut room = room.write().await;
        let now = AppState::now_ms();
        let d = &state.game_data["Talismans"]["DEFS"]["loi_dong"];
        let plan = prepare_talisman(
            &state,
            &room,
            "test-player",
            d,
            &json!({"aimX":304,"aimY":848}),
            now,
        )
        .unwrap();
        commit_talisman(Some(&state), &mut room, "test-player", plan, now);
        tick_effects(&state, &mut room, now + 149).await;
        assert_eq!(room.enemies[&enemy].hp, 1000.0);
        tick_effects(&state, &mut room, now + 150).await;
        assert_eq!(room.enemies[&enemy].hp, 995.0);
        assert_eq!(room.enemies[&enemy].stun_t, 0.5);
        let plan = prepare_talisman(
            &state,
            &room,
            "test-player",
            d,
            &json!({"aimX":304,"aimY":848}),
            now + 1000,
        )
        .unwrap();
        commit_talisman(Some(&state), &mut room, "test-player", plan, now + 1000);
        room.enemies.get_mut(&enemy).unwrap().x += 40.0;
        tick_effects(&state, &mut room, now + 1150).await;
        assert_eq!(room.enemies[&enemy].hp, 995.0);
    }

    #[tokio::test]
    async fn fire_projectile_travels_at_catalog_speed_before_exploding_once() {
        let (state, room, enemy) = fixture().await;
        let mut room = room.write().await;
        let now = AppState::now_ms();
        let d = &state.game_data["Talismans"]["DEFS"]["hoa_phu"];
        let plan = prepare_talisman(
            &state,
            &room,
            "test-player",
            d,
            &json!({"dirX":9,"dirY":0}),
            now,
        )
        .unwrap();
        commit_talisman(Some(&state), &mut room, "test-player", plan, now);
        tick_effects(&state, &mut room, now + 50).await;
        assert_eq!(room.enemies[&enemy].hp, 1000.0);
        tick_effects(&state, &mut room, now + 100).await;
        assert_eq!(room.enemies[&enemy].hp, 996.0);
        tick_effects(&state, &mut room, now + 200).await;
        assert_eq!(room.enemies[&enemy].hp, 996.0);
        assert!(room.combat_effects.is_empty());
    }

    #[tokio::test]
    async fn golden_crow_hits_each_target_once_then_burn_can_kill_and_credit_loot() {
        let (state, room, enemy) = fixture().await;
        let mut room = room.write().await;
        room.enemies.get_mut(&enemy).unwrap().hp = 65.0;
        let now = AppState::now_ms();
        let d = &state.game_data["Talismans"]["DEFS"]["kim_o"];
        let plan = prepare_talisman(
            &state,
            &room,
            "test-player",
            d,
            &json!({"dirX":1,"dirY":0}),
            now,
        )
        .unwrap();
        commit_talisman(Some(&state), &mut room, "test-player", plan, now);
        tick_effects(&state, &mut room, now + 699).await;
        assert_eq!(room.enemies[&enemy].hp, 65.0);
        tick_effects(&state, &mut room, now + 700).await;
        assert_eq!(room.enemies[&enemy].hp, 5.0);
        tick_effects(&state, &mut room, now + 800).await;
        assert_eq!(room.enemies[&enemy].hp, 5.0);
        tick_effects(&state, &mut room, now + 1700).await;
        assert!(room.enemies[&enemy].dead);
        assert_eq!(room.players["test-player"].save["totalKills"], 1);
        assert_eq!(room.loot.len(), 1);
        let earned = room.players["test-player"].save["exp"].clone();
        tick_effects(&state, &mut room, now + 2700).await;
        assert_eq!(room.players["test-player"].save["exp"], earned);
    }

    #[tokio::test]
    async fn earth_dash_sweeps_obstacles_and_room_effects_do_not_survive_epoch_change() {
        let (state, room, enemy) = fixture().await;
        let mut room = room.write().await;
        let now = AppState::now_ms();
        let d = &state.game_data["Talismans"]["DEFS"]["tho_don"];
        let plan = prepare_talisman(
            &state,
            &room,
            "test-player",
            d,
            &json!({"dirX":1,"dirY":0}),
            now,
        )
        .unwrap();
        assert_eq!(plan["x"], 304.0);
        commit_talisman(Some(&state), &mut room, "test-player", plan, now);
        assert_eq!(room.players["test-player"].x, 304.0);
        enqueue(
            &mut room,
            "test-player",
            json!({"kind":"impact","x":304,"y":848,"radius":24,"damage":999,"nextAt":now+1}),
        );
        room.players.get_mut("test-player").unwrap().map_epoch += 1;
        tick_effects(&state, &mut room, now + 2).await;
        assert_eq!(room.enemies[&enemy].hp, 1000.0);
        assert!(room.combat_effects.is_empty());
    }

    #[tokio::test]
    async fn ordinary_skill_cast_travels_before_impact_and_can_be_dodged() {
        let (state, room, enemy) = fixture().await;
        {
            let mut r = room.write().await;
            r.enemies.get_mut(&enemy).unwrap().x = 372.0;
            r.players.get_mut("test-player").unwrap().save["learnedSkills"] = json!(["hoa_cau"]);
        }
        crate::systems::combat::handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"hoa_cau","hx":372,"hy":848,"ep":1}),
        )
        .await;
        let mut r = room.write().await;
        assert_eq!(r.enemies[&enemy].hp, 1000.0);
        assert_eq!(r.players["test-player"].mp, 86.0);
        let now = r.combat_effects.values().next().unwrap()["lastAt"]
            .as_i64()
            .unwrap();
        tick_effects(&state, &mut r, now + 100).await;
        assert_eq!(r.enemies[&enemy].hp, 1000.0);
        for ms in (200..=900).step_by(100) {
            tick_effects(&state, &mut r, now + ms).await;
        }
        assert_eq!(r.enemies[&enemy].hp, 982.0);
        assert!(!r
            .combat_effects
            .values()
            .any(|fx| fx["kind"] == "skill_bolt"));

        let (state, room, enemy) = fixture().await;
        let mut r = room.write().await;
        r.enemies.get_mut(&enemy).unwrap().x = 372.0;
        let def = &state.game_data["Skills_DEFS"]["hoa_cau"];
        enqueue_skill_bolts(
            &state,
            &mut r,
            "test-player",
            def,
            372.0,
            848.0,
            None,
            18.0,
            10.0,
            now,
        );
        tick_effects(&state, &mut r, now + 100).await;
        r.enemies.get_mut(&enemy).unwrap().y += 150.0;
        for ms in (200..=1500).step_by(100) {
            tick_effects(&state, &mut r, now + ms).await;
        }
        assert_eq!(r.enemies[&enemy].hp, 1000.0);
        assert!(r.combat_effects.is_empty());
    }

    #[tokio::test]
    async fn guided_multishot_preserves_damage_and_follows_target_past_bystanders() {
        let (state, room, enemy) = fixture().await;
        let mut r = room.write().await;
        r.enemies.get_mut(&enemy).unwrap().x = 372.0;
        let mut bystander = r.enemies[&enemy].clone();
        bystander.id = "bystander".into();
        bystander.x = 308.0;
        r.enemies.insert(bystander.id.clone(), bystander);
        let now = AppState::now_ms();
        let def = &state.game_data["Skills_DEFS"]["phong_nhan"];
        assert_eq!(
            enqueue_skill_bolts(
                &state,
                &mut r,
                "test-player",
                def,
                372.0,
                848.0,
                Some(&enemy),
                17.0,
                10.0,
                now
            ),
            3
        );
        let mut shares: Vec<_> = r
            .combat_effects
            .values()
            .map(|fx| fx["damage"].as_u64().unwrap())
            .collect();
        shares.sort_unstable();
        assert_eq!(shares, vec![5, 6, 6]);
        tick_effects(&state, &mut r, now + 100).await;
        r.enemies.get_mut(&enemy).unwrap().y += 18.0;
        for ms in (200..=1200).step_by(100) {
            tick_effects(&state, &mut r, now + ms).await;
        }
        assert_eq!(r.enemies[&enemy].hp, 983.0);
        assert_eq!(r.enemies["bystander"].hp, 1000.0);
        assert!(r.combat_effects.is_empty());
    }

    #[tokio::test]
    async fn primary_bolt_hits_primary_and_only_the_catalog_number_of_splash_targets() {
        let (state, room, enemy) = fixture().await;
        let mut r = room.write().await;
        r.enemies.get_mut(&enemy).unwrap().x = 372.0;
        for (id, dy) in [("nearest", 10.0), ("further", 20.0)] {
            let mut extra = r.enemies[&enemy].clone();
            extra.id = id.into();
            extra.y += dy;
            r.enemies.insert(extra.id.clone(), extra);
        }
        let now = AppState::now_ms();
        let def = &state.game_data["Skills_DEFS"]["ngu_kiem_thuat"];
        enqueue_skill_bolts(
            &state,
            &mut r,
            "test-player",
            def,
            372.0,
            848.0,
            Some(&enemy),
            19.0,
            10.0,
            now,
        );
        for ms in (100..=1000).step_by(100) {
            tick_effects(&state, &mut r, now + ms).await;
        }
        assert_eq!(r.enemies[&enemy].hp, 981.0);
        assert_eq!(r.enemies["nearest"].hp, 981.0);
        assert_eq!(r.enemies["further"].hp, 1000.0);
        assert!(r.combat_effects.is_empty());
    }

    #[tokio::test]
    async fn ordinary_bolts_stop_at_new_formation_walls_and_cancel_on_owner_epoch_change() {
        let (state, room, enemy) = fixture().await;
        let mut r = room.write().await;
        r.enemies.get_mut(&enemy).unwrap().x = 372.0;
        let now = AppState::now_ms();
        let def = &state.game_data["Skills_DEFS"]["hoa_cau"];
        enqueue_skill_bolts(
            &state,
            &mut r,
            "test-player",
            def,
            372.0,
            848.0,
            None,
            18.0,
            10.0,
            now,
        );
        r.formations.insert(
            "wall".into(),
            json!({"defId":"tu_tuong","hp":100,"x":322,"y":848,"radius":18}),
        );
        for ms in (100..=1000).step_by(100) {
            tick_effects(&state, &mut r, now + ms).await;
        }
        assert_eq!(r.enemies[&enemy].hp, 1000.0);
        assert!(r.combat_effects.is_empty());
        r.formations.clear();
        enqueue_skill_bolts(
            &state,
            &mut r,
            "test-player",
            def,
            372.0,
            848.0,
            None,
            18.0,
            10.0,
            now,
        );
        r.players.get_mut("test-player").unwrap().map_epoch += 1;
        tick_effects(&state, &mut r, now + 500).await;
        assert_eq!(r.enemies[&enemy].hp, 1000.0);
        assert!(r.combat_effects.is_empty());
    }
}
