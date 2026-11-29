//! Authoritative Tranh Đoạt Linh Thụ. Public geometry, scoring, channels,
//! counterplay and comeback rules are retained. Clone navigation and attacks
//! use the explicit local balance in ltBattle; no hidden server is implied.
use crate::state::{AppState, EnemyInstance, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    damage_player_with_passives, put_status, send_to_player, status_packet,
};
use serde_json::{json, Value};
use std::collections::{HashSet, VecDeque};

const SAVE: &str = "svActivity";
const TILE: f64 = 32.;
const VERSION: u32 = 1;
const INTERNAL: &str = "__lt_battle_internal";

fn n(v: &Value, k: &str) -> f64 {
    v[k].as_f64().filter(|x| x.is_finite()).unwrap_or(0.)
}
fn at(v: &Value, k: &str) -> i64 {
    v[k].as_i64().unwrap_or(0)
}
fn rules(state: &AppState) -> &Value {
    &state.world_data["LinhThu"]
}
fn num(state: &AppState, k: &str, d: f64) -> f64 {
    rules(state)[k]
        .as_f64()
        .filter(|x| x.is_finite())
        .unwrap_or(d)
}
fn nested(state: &AppState, k: &str, f: &str, d: f64) -> f64 {
    rules(state)[k][f]
        .as_f64()
        .filter(|x| x.is_finite())
        .unwrap_or(d)
}
fn roster(s: &Value) -> &[Value] {
    s["roster"].as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn ri(s: &Value, id: &str) -> Option<usize> {
    roster(s).iter().position(|r| r["id"] == id)
}
fn side(s: &Value, id: &str) -> Option<usize> {
    ri(s, id)
        .and_then(|i| s["roster"][i]["side"].as_u64())
        .filter(|d| *d < 2)
        .map(|d| d as usize)
}
fn mi(s: &Value, id: &str) -> Option<usize> {
    s["mobs"].as_array()?.iter().position(|m| m["id"] == id)
}
fn team_name(s: &Value, d: usize) -> &str {
    s["teams"][d]["name"].as_str().unwrap_or("Tông môn")
}
fn present(p: &OnlinePlayer, s: &Value) -> bool {
    p.id == p.user_id
        && p.map_id == "linh_thu"
        && s["khu"].as_u64() == Some(p.khu as u64)
        && p.save[SAVE]["id"] == s["id"]
        && p.save[SAVE]["active"] == true
}
fn stat(s: &mut Value, id: &str, k: &str, amount: f64) {
    if let Some(i) = ri(s, id) {
        if !s["roster"][i]["stats"].is_object() {
            s["roster"][i]["stats"] = json!({});
        }
        let old = n(&s["roster"][i]["stats"], k);
        s["roster"][i]["stats"][k] = json!((old + amount).clamp(0., 9e12));
    }
}
fn mark_active(s: &mut Value, id: &str, now: i64, dt: i64) {
    if s["ltBattle"]["activeCredited"][id].as_i64() != Some(now) {
        stat(s, id, "activeMs", dt as f64);
        s["ltBattle"]["activeCredited"][id] = json!(now);
    }
}
fn event(room: &MapRoom, packet: Value) {
    for p in room.players.values() {
        send_to_player(p, &packet);
    }
}
fn emit(room: &MapRoom, mut packet: Value) {
    packet["op"] = json!("linhthu");
    event(room, packet);
}
fn emit_side(room: &MapRoom, s: &Value, d: usize, mut packet: Value) {
    packet["op"] = json!("linhthu");
    for p in room
        .players
        .values()
        .filter(|p| present(p, s) && side(s, &p.id) == Some(d))
    {
        send_to_player(p, &packet);
    }
}
fn vitals(p: &OnlinePlayer) {
    send_to_player(
        p,
        &json!({"op":"you","hp":p.hp,"bp":p.bp,"mp":p.mp,"sp":p.sp}),
    );
}

#[derive(Clone)]
struct Actor {
    id: String,
    side: usize,
    x: f64,
    y: f64,
    hp: f64,
    max: f64,
    clone: bool,
    protected: i64,
}
fn actors(room: &MapRoom, s: &Value) -> Vec<Actor> {
    let mut out = Vec::new();
    for r in roster(s)
        .iter()
        .filter(|r| r["abandoned"] != true && r["alive"] != false)
    {
        let Some(id) = r["id"].as_str() else {
            continue;
        };
        let Some(d) = side(s, id) else {
            continue;
        };
        if r["clone"] == true {
            if let Some(i) = mi(s, id) {
                let m = &s["mobs"][i];
                if m["dead"] != true && n(m, "hp") > 0. {
                    out.push(Actor {
                        id: id.into(),
                        side: d,
                        x: n(m, "x"),
                        y: n(m, "y"),
                        hp: n(m, "hp"),
                        max: n(m, "max"),
                        clone: true,
                        protected: at(m, "protectedUntil"),
                    });
                }
            }
        } else if let Some(p) = room
            .players
            .get(id)
            .filter(|p| present(p, s) && !p.downed && p.hp.is_finite() && p.hp > 0.)
        {
            out.push(Actor {
                id: id.into(),
                side: d,
                x: p.x,
                y: p.y,
                hp: p.hp,
                max: p.hp_max,
                clone: false,
                protected: p.invuln_until_ms,
            });
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}
fn inside(a: &Actor, x: f64, y: f64, r: f64) -> bool {
    (a.x - x).powi(2) + (a.y - y).powi(2) <= r * r
}
fn position(v: &Value, default: (f64, f64)) -> (f64, f64) {
    if v["x"].is_number() && v["y"].is_number() {
        (n(v, "x") * TILE, n(v, "y") * TILE)
    } else {
        (default.0 * TILE, default.1 * TILE)
    }
}
fn facing(dx: f64, dy: f64, fallback: u8) -> u8 {
    if dx.abs() + dy.abs() <= 0.001 {
        fallback
    } else if dx.abs() > dy.abs() {
        if dx < 0. {
            1
        } else {
            2
        }
    } else if dy < 0. {
        3
    } else {
        0
    }
}
fn point(state: &AppState, k: &str, i: usize, default: (f64, f64)) -> (f64, f64) {
    position(&rules(state)[k][i], default)
}
fn tree(state: &AppState) -> (f64, f64, f64) {
    let (x, y) = position(&rules(state)["CAY"], (42., 13.));
    (x, y, nested(state, "CAY", "r", 4.5) * TILE)
}
fn score(s: &mut Value, d: usize, amount: i64) {
    let old = s["scores"][d].as_i64().unwrap_or(0);
    s["scores"][d] = json!(old.saturating_add(amount).clamp(0, 1_000_000));
    if s["scores"][d].as_i64().unwrap_or(0) >= 600 {
        finish(s, d as i64, "diem");
    }
}
fn finish(s: &mut Value, winner: i64, reason: &str) {
    s["done"] = json!(true);
    s["phase"] = json!("done");
    s["winner"] = json!(winner);
    s["won"] = json!(winner >= 0);
    s["reason"] = json!(reason);
}
fn connected(s: &Value, d: usize) -> usize {
    s["ltBattle"]["roots"][d]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["con"] == true)
        .count()
}
fn score_of(s: &Value, d: usize) -> i64 {
    s["scores"][d].as_i64().unwrap_or(0)
}

pub(super) fn initialize(state: &AppState, s: &mut Value, now: i64) {
    if s["ltBattle"]["version"] == VERSION {
        ensure_clones(state, s, now);
        return;
    }
    if !s["scores"].is_array() {
        s["scores"] = json!([0, 0]);
    }
    if !s["mobs"].is_array() {
        s["mobs"] = json!([]);
    }
    let ready = s["readyAt"].as_i64().unwrap_or(now);
    let end = s["end"].as_i64().unwrap_or(ready + 900000);
    s["ltBattle"] = json!({"version":VERSION,"lastTick":now,"tree":{"chu":-1,"tranh":false,"n":[0,0],"toc":0.,"duMs":0.},"fruit":{"chin":false,"den":ready+120000,"doi":-1,"ms":0,"phien":[-1,-1,-1],"holders":[]},"roots":[[{"con":true,"ms":0},{"con":true,"ms":0},{"con":true,"ms":0}],[{"con":true,"ms":0},{"con":true,"ms":0},{"con":true,"ms":0}]],"tam":{"den":end-120000,"co":false,"xong":-1,"ms":[0,0],"ai":["",""],"who":["",""]},"traps":[{"song":0,"hoi":0,"ms":0,"who":"","con":[false,false,false,false]},{"song":0,"hoi":0,"ms":0,"who":"","con":[false,false,false,false]}],"fog":[{"until":0,"cooldown":0,"ms":0,"side":-1,"who":""},{"until":0,"cooldown":0,"ms":0,"side":-1,"who":""}],"beacons":[{"tat":0,"ms":0},{"tat":0,"ms":0}],"anchors":{},"damage":{},"lastHit":{},"revealed":{},"pulse":{},"cloneNext":{},"balance":{"source":"Public LinhThu constants and geometry; explicit local clone combat/navigation replaces unavailable original server AI","clonePower":0.7,"cloneAttackMs":1200,"cloneVisionPx":320,"cloneAttackRangePx":70,"cloneDefaultSpeed":140,"cloneDefenseFormula":"damage * 100 / (100 + defense)","maxTickMs":1000}});
    ensure_clones(state, s, now);
}
fn ensure_clones(state: &AppState, s: &mut Value, now: i64) {
    let ready = s["readyAt"].as_i64().unwrap_or(now);
    let valid: HashSet<_> = roster(s)
        .iter()
        .filter(|r| r["clone"] == true && r["abandoned"] != true)
        .filter_map(|r| r["id"].as_str().map(str::to_owned))
        .collect();
    s["mobs"]
        .as_array_mut()
        .unwrap()
        .retain(|m| m["id"].as_str().is_some_and(|id| valid.contains(id)));
    let entries: Vec<_> = roster(s)
        .iter()
        .enumerate()
        .filter(|(_, r)| r["clone"] == true && r["abandoned"] != true)
        .map(|(i, r)| (i, r.clone()))
        .collect();
    for (i, r) in entries {
        let id = r["id"].as_str().unwrap_or("");
        if id.is_empty() || mi(s, id).is_some() {
            continue;
        }
        let d = side(s, id).unwrap_or(0);
        let index = roster(s)[..i]
            .iter()
            .filter(|r| r["side"].as_u64() == Some(d as u64))
            .count();
        let (x, y) = spawn(state, s, d, index, false);
        let t = &r["template"];
        let max = t["hp"]
            .as_f64()
            .or_else(|| t["hpMax"].as_f64())
            .filter(|x| x.is_finite() && *x > 0.)
            .unwrap_or(1000.)
            * 0.7;
        let atk = t["atk"]
            .as_f64()
            .filter(|x| x.is_finite() && *x > 0.)
            .unwrap_or(100.)
            * 0.7;
        let dead = r["alive"] == false;
        let hp = if dead { 0. } else { max };
        let protected_until = if dead {
            0
        } else {
            r["protectedUntil"].as_i64().unwrap_or(ready + 3000)
        };
        s["mobs"].as_array_mut().unwrap().push(json!({"id":id,"kind":"lt_phan_than","name":r["name"],"side":d,"owner":r["owner"],"x":x,"y":y,"spawnX":x,"spawnY":y,"hp":hp,"max":max,"atk":atk,"def":n(t,"def")*0.7,"speed":t["speed"].as_f64().filter(|x|x.is_finite()&&*x>0.).unwrap_or(140.),"dead":dead,"state":if dead{"dead"}else{"idle"},"dir":if d==1{1}else{2},"protectedUntil":protected_until,"nextAttack":ready,"attackUntil":0,"path":[],"planAt":0,"rootUntil":0,"appearance":r.get("appearance").filter(|v|v.is_object()).unwrap_or(&t["appearance"])}));
    }
}

fn spawn(_state: &AppState, s: &Value, d: usize, index: usize, forward: bool) -> (f64, f64) {
    let count = roster(s)
        .iter()
        .filter(|r| r["side"].as_u64() == Some(d as u64) && r["abandoned"] != true)
        .count()
        .max(1);
    let index = index % count;
    if forward {
        let cols = count.min(3);
        let rows = count.div_ceil(cols);
        let x = if cols > 1 {
            20.6 + (index % cols) as f64 * 2. / (cols - 1) as f64
        } else {
            21.6
        };
        let y = if rows > 1 {
            11. + (index / cols) as f64 * 4.8 / (rows - 1) as f64
        } else {
            13.5
        };
        ((if d == 1 { 84. - x } else { x }) * TILE, y * TILE)
    } else {
        let cols = ((count as f64 / 1.6).sqrt().ceil() as usize).clamp(1, 5);
        let rows = count.div_ceil(cols);
        let x = if cols > 1 {
            5.8 + (index % cols) as f64 * 3.6 / (cols - 1) as f64
        } else {
            7.6
        };
        let y = if rows > 1 {
            10.2 + (index / cols) as f64 * 5.6 / (rows - 1) as f64
        } else {
            13.
        };
        ((if d == 1 { 84. - x } else { x }) * TILE, y * TILE)
    }
}

/// A real, consumable 20% HP shield, separate from equipment BP and forms.
pub(super) fn absorb_player_shield(p: &mut OnlinePlayer, damage: f64, now: i64) -> f64 {
    if p.save[SAVE]["nativeLinhThu"] != true
        || p.save[SAVE]["active"] != true
        || at(&p.save[SAVE]["ltFruitShield"], "until") <= now
    {
        return damage;
    }
    let amount = n(&p.save[SAVE]["ltFruitShield"], "hp").min(damage.max(0.));
    p.save[SAVE]["ltFruitShield"]["hp"] =
        json!((n(&p.save[SAVE]["ltFruitShield"], "hp") - amount).max(0.));
    (damage - amount).max(0.)
}
pub(super) fn incoming_multiplier(room: &MapRoom, s: &Value, target: &str, now: i64) -> f64 {
    let Some(d) = side(s, target) else {
        return 1.;
    };
    if mi(s, target).is_some_and(|i| at(&s["mobs"][i], "protectedUntil") > now) {
        return 0.;
    }
    let all = actors(room, s);
    let counts = [
        all.iter().filter(|a| a.side == 0).count(),
        all.iter().filter(|a| a.side == 1).count(),
    ];
    1. - ((counts[1 - d] as f64 - counts[d] as f64) * 0.06).clamp(0., 0.3)
}

/// Called with actual canonical damage; all credits share the HP transaction.
pub(super) fn record_damage(
    room: &mut MapRoom,
    s: &mut Value,
    a: &str,
    b: &str,
    dealt: f64,
    killed: bool,
    now: i64,
) {
    if s["phase"] != "battle" || s["done"] == true || !dealt.is_finite() {
        return;
    }
    let Some(bi) = ri(s, b) else {
        return;
    };
    if s["roster"][bi]["abandoned"] == true || s["roster"][bi]["alive"] == false {
        return;
    }
    let bd = side(s, b).unwrap_or(0);
    let enemy = side(s, a).is_some_and(|d| d != bd);
    if enemy || a.starts_with("lt:") {
        if s["ltBattle"]["lastHit"][b].as_i64() != Some(now) {
            let name = s["roster"][bi]["name"].clone();
            if s["ltBattle"]["fruit"]["holders"]
                .as_array()
                .is_some_and(|v| v.iter().any(|id| id == b))
            {
                emit(room, json!({"act":"an","k":"dut","ten":name,"d":bd}));
            }
            if s["ltBattle"]["tam"]["who"]
                .as_array()
                .is_some_and(|v| v.iter().any(|id| id == b))
            {
                emit(room, json!({"act":"tam","k":"dut","ten":name,"d":bd}));
            }
        }
        s["ltBattle"]["lastHit"][b] = json!(now);
    }
    if dealt > 0. {
        if enemy {
            let max = room
                .players
                .get(b)
                .map(|p| p.hp_max + p.bp_max)
                .or_else(|| mi(s, b).map(|i| n(&s["mobs"][i], "max")))
                .unwrap_or(1.)
                .max(1.);
            stat(s, a, "sat", dealt / max);
            s["ltBattle"]["damage"][b][a] = json!(now);
            s["ltBattle"]["revealed"][a] = json!(now + 3000);
            s["ltBattle"]["lastAction"][a] = json!(now);
        }
    }
    if !killed {
        return;
    }
    let streak = n(&s["roster"][bi], "streak") as i64;
    s["roster"][bi]["alive"] = json!(false);
    s["roster"][bi]["streak"] = json!(0);
    let delay = if score_of(s, 1 - bd) - score_of(s, bd) >= 40 {
        3000
    } else {
        5000
    };
    s["roster"][bi]["respawnAt"] = json!(now + delay);
    stat(s, b, "chet", 1.);
    if let Some(p) = room.players.get_mut(b) {
        p.downed = true;
        p.hp = 0.;
        p.downed_until_ms = now + delay;
        send_to_player(p, &json!({"op":"linhthu","act":"guc","den":now+delay}));
    }
    if let Some(i) = mi(s, b) {
        s["mobs"][i]["dead"] = json!(true);
        s["mobs"][i]["hp"] = json!(0);
        s["mobs"][i]["state"] = json!("dead");
        s["mobs"][i]["attackUntil"] = json!(0);
    }
    let killer = if enemy {
        Some(a.to_owned())
    } else {
        s["ltBattle"]["damage"][b]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(id, v)| {
                side(s, id).is_some_and(|d| d != bd) && now - v.as_i64().unwrap_or(0) <= 10000
            })
            .max_by_key(|(_, v)| v.as_i64().unwrap_or(0))
            .map(|(id, _)| id.clone())
    };
    if let Some(killer) = killer {
        let kd = side(s, &killer).unwrap_or(1 - bd);
        let points = if streak >= 3 {
            (5 + 3 * streak).min(20)
        } else {
            5
        };
        score(s, kd, points);
        stat(s, &killer, "ha", 1.);
        if let Some(ki) = ri(s, &killer) {
            let chain = at(&s["roster"][ki], "streak") + 1;
            s["roster"][ki]["streak"] = json!(chain);
            if chain == 3 {
                emit(
                    room,
                    json!({"act":"lenh","k":"treo","d":kd,"id":killer,"ten":s["roster"][ki]["name"],"chuoi":chain}),
                );
            }
        }
        let assists: Vec<_> = s["ltBattle"]["damage"][b]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(id, v)| {
                **id != killer && side(s, id) == Some(kd) && now - v.as_i64().unwrap_or(0) <= 10000
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in assists {
            stat(s, &id, "tro", 1.);
        }
        emit(
            room,
            json!({"act":"bao","d":kd,"text":format!("{} hạ {} · +{} điểm",roster(s).iter().find(|r|r["id"]==killer).and_then(|r|r["name"].as_str()).unwrap_or("Đồng môn"),s["roster"][bi]["name"].as_str().unwrap_or("đối thủ"),points)}),
        );
    }
    s["ltBattle"]["damage"][b] = json!({});
}

fn hurt(
    state: &AppState,
    room: &mut MapRoom,
    s: &mut Value,
    a: &str,
    b: &str,
    damage: f64,
    now: i64,
) -> f64 {
    if !damage.is_finite() || damage <= 0. {
        return 0.;
    }
    if let Some(i) = mi(s, b) {
        if s["mobs"][i]["dead"] == true {
            return 0.;
        }
        if at(&s["mobs"][i], "protectedUntil") > now {
            return 0.;
        }
        let mut left = damage * incoming_multiplier(room, s, b, now);
        if at(&s["mobs"][i], "shieldUntil") > now {
            let amount = n(&s["mobs"][i], "shield").min(left);
            s["mobs"][i]["shield"] = json!(n(&s["mobs"][i], "shield") - amount);
            left -= amount;
        }
        let dealt = left.min(n(&s["mobs"][i], "hp")).max(0.);
        if dealt > 0. {
            crate::systems::combat::enemy_controls::wake_positive(room, b, now);
        }
        s["mobs"][i]["hp"] = json!((n(&s["mobs"][i], "hp") - dealt).max(0.));
        let killed = n(&s["mobs"][i], "hp") <= 0.;
        record_damage(room, s, a, b, dealt, killed, now);
        emit_visible(
            room,
            s,
            b,
            json!({"op":"hit","id":b,"dmg":dealt,"by":a}),
            now,
        );
        dealt
    } else {
        room.social_runtime.insert(INTERNAL.into(), json!(true));
        let dealt = damage_player_with_passives(state, room, a, b, damage, now, false);
        room.social_runtime.remove(INTERNAL);
        let killed = room.players.get(b).is_some_and(|p| p.downed);
        record_damage(room, s, a, b, dealt, killed, now);
        dealt
    }
}
pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    s: &mut Value,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> bool {
    let Some(i) = mi(s, enemy) else {
        return false;
    };
    let Some(a) = actors(room, s)
        .into_iter()
        .find(|a| a.id == attacker && !a.clone)
    else {
        return true;
    };
    if s["phase"] != "battle"
        || s["done"] == true
        || side(s, enemy) == Some(a.side)
        || !damage.is_finite()
        || damage <= 0.
        || !visible(room, s, attacker, enemy, now)
        || (a.x - n(&s["mobs"][i], "x")).hypot(a.y - n(&s["mobs"][i], "y")) > 900.
    {
        return true;
    }
    let defense = n(&s["mobs"][i], "def").max(0.);
    hurt(
        state,
        room,
        s,
        attacker,
        enemy,
        damage * 100. / (100. + defense),
        now,
    );
    true
}

fn stationary(s: &Value, id: &str, now: i64) -> bool {
    s["ltBattle"]["anchors"][id].is_object()
        && at(&s["ltBattle"]["anchors"][id], "since") < now
        && s["ltBattle"]["anchors"][id]["hit"] == s["ltBattle"]["lastHit"][id]
}
fn anchors(room: &MapRoom, s: &mut Value, now: i64, dt: i64) {
    for a in actors(room, s) {
        let old = &s["ltBattle"]["anchors"][&a.id];
        let moved = !old.is_object() || (a.x - n(old, "x")).hypot(a.y - n(old, "y")) > 3.;
        let hit = old["hit"] != s["ltBattle"]["lastHit"][&a.id];
        if moved || hit {
            s["ltBattle"]["anchors"][&a.id] =
                json!({"x":a.x,"y":a.y,"since":now,"hit":s["ltBattle"]["lastHit"][&a.id]});
        }
        if moved
            || hit
            || s["ltBattle"]["lastAction"][&a.id].as_i64().unwrap_or(0) > now - 3000
            || s["ltBattle"]["lastHit"][&a.id].as_i64().unwrap_or(0) > now - 3000
        {
            mark_active(s, &a.id, now, dt);
        }
    }
}

fn roots(state: &AppState, room: &MapRoom, s: &mut Value, now: i64, dt: i64) {
    let all = actors(room, s);
    for d in 0..2 {
        for i in 0..3 {
            let fallback = [(21.5, 3.5), (26.2, 13.5), (24., 22.5)][i];
            let (x, y) = position(
                &rules(state)["LINH_CAN"][d][i],
                (
                    if d == 1 { 84. - fallback.0 } else { fallback.0 },
                    fallback.1,
                ),
            );
            let near: Vec<_> = all
                .iter()
                .filter(|a| inside(a, x, y, nested(state, "CAN", "R", 1.2) * TILE))
                .collect();
            let own = near.iter().filter(|a| a.side == d).count();
            let opposing = near.len() - own;
            let mut r = s["ltBattle"]["roots"][d][i].clone();
            let valid = if r["con"] == true {
                opposing > 0 && own == 0
            } else {
                own > 0 && opposing == 0
            };
            let old = at(&r, "ms");
            r["ms"] = json!(if valid {
                old + dt
            } else if !near.is_empty() {
                0
            } else {
                (old - dt).max(0)
            });
            let need = if r["con"] == true {
                nested(state, "CAN", "CAT_MS", 6000.)
            } else {
                nested(state, "CAN", "NOI_MS", 4000.)
            } as i64;
            if at(&r, "ms") >= need {
                r["con"] = json!(r["con"] != true);
                r["ms"] = json!(0);
                let side = if r["con"] == true { d } else { 1 - d };
                for a in near.iter().filter(|a| a.side == side) {
                    stat(s, &a.id, "can", 1.);
                }
                s["ltBattle"]["roots"][d][i] = r.clone();
                emit(
                    room,
                    json!({"act":"can","k":if r["con"]==true{"noi"}else{"cat"},"d":d,"tuyen":(["thuong","trung","ha"][i]),"con":connected(s,d)}),
                );
            }
            if valid {
                for a in &near {
                    mark_active(s, &a.id, now, dt);
                }
            }
            s["ltBattle"]["roots"][d][i] = r;
        }
    }
    let _ = now;
}
fn tree_tick(state: &AppState, room: &MapRoom, s: &mut Value, dt: i64) {
    let (x, y, r) = tree(state);
    let near: Vec<_> = actors(room, s)
        .into_iter()
        .filter(|a| inside(a, x, y, r))
        .collect();
    let counts = [
        near.iter().filter(|a| a.side == 0).count(),
        near.iter().filter(|a| a.side == 1).count(),
    ];
    let contested = counts[0] > 0 && counts[1] > 0;
    let owner = if contested {
        -1
    } else if counts[0] > 0 {
        0
    } else if counts[1] > 0 {
        1
    } else {
        -1
    };
    let old = s["ltBattle"]["tree"].clone();
    let speed = if owner >= 0 {
        let c = counts[owner as usize];
        (if c >= 3 {
            1.
        } else if c == 2 {
            0.5
        } else {
            0.
        }) * connected(s, owner as usize) as f64
            / 3.
    } else {
        0.
    };
    let mut remainder = if old["chu"].as_i64() == Some(owner) && speed > 0. {
        n(&old, "duMs")
    } else {
        0.
    };
    remainder += dt as f64 * speed;
    let points = (remainder / 1000. + 1e-9).floor() as i64;
    remainder -= points as f64 * 1000.;
    s["ltBattle"]["tree"] =
        json!({"chu":owner,"tranh":contested,"n":counts,"toc":speed,"duMs":remainder});
    if old["chu"] != owner || old["tranh"] != contested {
        emit(
            room,
            json!({"act":"cay","chu":owner,"tranh":contested,"ten":if owner>=0{team_name(s,owner as usize)}else{""}}),
        );
    }
    if owner >= 0 && speed > 0. {
        for a in near.iter().filter(|a| a.side == owner as usize) {
            stat(s, &a.id, "giuMs", dt as f64);
            mark_active(s, &a.id, at(&s["ltBattle"], "lastTick"), dt);
        }
        if points > 0 {
            score(s, owner as usize, points);
        }
    }
}

fn fruit(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: i64) {
    let mut f = s["ltBattle"]["fruit"].clone();
    if f["chin"] != true && now >= at(&f, "den") {
        f["chin"] = json!(true);
        emit(room, json!({"act":"an","k":"chin"}));
    }
    if f["chin"] != true {
        s["ltBattle"]["fruit"] = f;
        return;
    }
    let all = actors(room, s);
    let mut holders = Vec::new();
    let mut plates = Vec::new();
    for i in 0..3 {
        let a = [-90_f64, 150., 30.][i].to_radians();
        let fallback = (42. + 5.5 * a.cos(), 13. + 5.5 * a.sin());
        let (x, y) = point(state, "PHIEN", i, fallback);
        let near: Vec<_> = all
            .iter()
            .filter(|a| inside(a, x, y, num(state, "PHIEN_R", 0.8) * TILE))
            .collect();
        let contested = near.iter().any(|a| a.side == 0) && near.iter().any(|a| a.side == 1);
        let chosen = if contested {
            None
        } else {
            near.into_iter().find(|a| stationary(s, &a.id, now))
        };
        plates.push(chosen.map(|a| a.side as i64).unwrap_or(-1));
        holders.push(chosen.map(|a| a.id.clone()).unwrap_or_default());
    }
    let owner = if plates.iter().all(|p| *p == plates[0]) {
        plates[0]
    } else {
        -1
    };
    let uninterrupted = f["doi"].as_i64() == Some(owner) && f["holders"] == json!(holders);
    f["ms"] = json!(if owner >= 0 {
        if uninterrupted {
            at(&f, "ms") + dt
        } else {
            0
        }
    } else {
        0
    });
    f["doi"] = json!(owner);
    f["phien"] = json!(plates);
    f["holders"] = json!(holders);
    if owner >= 0 && at(&f, "ms") >= nested(state, "AN", "NIEM_MS", 5000.) as i64 {
        let d = owner as usize;
        for a in all.iter().filter(|a| a.side == d) {
            if a.clone {
                if let Some(i) = mi(s, &a.id) {
                    s["mobs"][i]["shield"] = json!(a.max * 0.2);
                    s["mobs"][i]["shieldUntil"] = json!(now + 15000);
                }
            } else if let Some(p) = room.players.get_mut(&a.id) {
                p.save[SAVE]["ltFruitShield"] = json!({"hp":p.hp_max*0.2,"until":now+15000});
                vitals(p);
            }
        }
        for id in holders {
            stat(s, &id, "an", 1.);
        }
        f = json!({"chin":false,"den":now+120000,"doi":-1,"ms":0,"phien":[-1,-1,-1],"holders":[]});
        emit(
            room,
            json!({"act":"an","k":"qua","d":d,"ten":team_name(s,d),"khienMs":15000}),
        );
    }
    s["ltBattle"]["fruit"] = f;
}

fn tam(state: &AppState, room: &MapRoom, s: &mut Value, now: i64, dt: i64) {
    let mut t = s["ltBattle"]["tam"].clone();
    if t["xong"].as_i64().unwrap_or(-1) >= 0 {
        return;
    }
    if now >= at(&t, "den") && t["co"] != true {
        t["co"] = json!(true);
        emit(room, json!({"act":"tam","k":"hien","diem":50}));
    }
    if t["co"] != true {
        s["ltBattle"]["tam"] = t;
        return;
    }
    let (x, y, _) = tree(state);
    let all = actors(room, s);
    for d in 0..2 {
        let who = all
            .iter()
            .filter(|a| {
                a.side == d
                    && inside(a, x, y, nested(state, "THU_TAM", "R", 2.2) * TILE)
                    && stationary(s, &a.id, now)
            })
            .min_by(|a, b| a.id.cmp(&b.id));
        let id = who.map(|a| a.id.as_str()).unwrap_or("");
        t["ms"][d] = json!(if id.is_empty() {
            0
        } else if t["who"][d] == id {
            t["ms"][d].as_i64().unwrap_or(0) + dt
        } else {
            0
        });
        t["who"][d] = json!(id);
        t["ai"][d] = json!(ri(s, id)
            .and_then(|i| s["roster"][i]["name"].as_str())
            .unwrap_or(""));
        if t["ms"][d].as_i64().unwrap_or(0) >= 8000 {
            t["co"] = json!(false);
            t["xong"] = json!(d);
            stat(s, id, "tam", 1.);
            score(s, d, 50);
            emit(
                room,
                json!({"act":"tam","k":"xong","d":d,"ai":t["ai"][d],"ten":team_name(s,d),"diem":50}),
            );
            break;
        }
    }
    s["ltBattle"]["tam"] = t;
}

fn channel(room: &MapRoom, s: &Value, x: f64, y: f64, r: f64, now: i64) -> Option<Actor> {
    let all = actors(room, s);
    let near: Vec<_> = all.into_iter().filter(|a| inside(a, x, y, r)).collect();
    if near.iter().any(|a| a.side == 0) && near.iter().any(|a| a.side == 1) {
        None
    } else {
        near.into_iter()
            .filter(|a| stationary(s, &a.id, now))
            .min_by(|a, b| a.id.cmp(&b.id))
    }
}
fn traps(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: i64) {
    for d in 0..2 {
        let mut t = s["ltBattle"]["traps"][d].clone();
        if at(&t, "song") > now {
            for i in 0..4 {
                if t["con"][i] != true {
                    continue;
                }
                let fallback = [(15.5, 22.), (19.5, 19.5), (27., 22.), (31., 20.6)][i];
                let (x, y) = position(
                    &rules(state)["LOI_PHU"][d][i],
                    (
                        if d == 1 { 84. - fallback.0 } else { fallback.0 },
                        fallback.1,
                    ),
                );
                let victims: Vec<_> = actors(room, s)
                    .into_iter()
                    .filter(|a| {
                        a.side != d
                            && inside(a, x, y, nested(state, "BAY", "R", 0.8) * TILE)
                            && a.protected <= now
                    })
                    .collect();
                if !victims.is_empty() {
                    t["con"][i] = json!(false);
                    for a in &victims {
                        hurt(
                            state,
                            room,
                            s,
                            &format!("lt:trap:{d}"),
                            &a.id,
                            a.max * 0.15,
                            now,
                        );
                        s["ltBattle"]["revealed"][&a.id] = json!(now + 5000);
                        if a.clone {
                            if let Some(i) = mi(s, &a.id) {
                                s["mobs"][i]["rootUntil"] = json!(now + 2000);
                            }
                        } else if let Some(p) = room.players.get_mut(&a.id).filter(|p| !p.downed) {
                            put_status(p, "root", json!({"until":now+2000}), now);
                            send_to_player(p, &status_packet(p, now));
                        }
                    }
                    emit(
                        room,
                        json!({"act":"bay","k":"no","d":d,"x":x,"y":y,"ids":victims.iter().map(|a|a.id.as_str()).collect::<Vec<_>>()}),
                    );
                }
            }
        } else {
            t["con"] = json!([false, false, false, false]);
            let (x, y) = point(
                state,
                "TRAN_BAN",
                d,
                (if d == 1 { 73.5 } else { 10.5 }, 17.6),
            );
            let who = channel(
                room,
                s,
                x,
                y,
                nested(state, "BAY", "BAN_R", 0.8) * TILE,
                now,
            )
            .filter(|a| a.side == d && now >= at(&t, "hoi"));
            let id = who.as_ref().map(|a| a.id.as_str()).unwrap_or("");
            t["ms"] = json!(if id.is_empty() {
                0
            } else if t["who"] == id {
                at(&t, "ms") + dt
            } else {
                0
            });
            t["who"] = json!(id);
            if at(&t, "ms") >= 3000 {
                stat(s, id, "bay", 1.);
                t = json!({"song":now+45000,"hoi":now+90000,"ms":0,"who":"","con":[true,true,true,true]});
                emit_side(
                    room,
                    s,
                    d,
                    json!({"act":"bay","k":"bay","d":d,"ten":team_name(s,d)}),
                );
            }
        }
        s["ltBattle"]["traps"][d] = t;
    }
}
fn fog(state: &AppState, room: &MapRoom, s: &mut Value, now: i64, dt: i64) {
    for i in 0..2 {
        let mut f = s["ltBattle"]["fog"][i].clone();
        if now >= at(&f, "until") && now >= at(&f, "cooldown") {
            let (x, y) = point(state, "BANH_XE", i, (if i == 1 { 59.7 } else { 24.3 }, 3.8));
            let who = channel(
                room,
                s,
                x,
                y,
                nested(state, "VU", "R_BANH", 0.8) * TILE,
                now,
            );
            let id = who.as_ref().map(|a| a.id.as_str()).unwrap_or("");
            f["ms"] = json!(if id.is_empty() {
                0
            } else if f["who"] == id {
                at(&f, "ms") + dt
            } else {
                0
            });
            f["who"] = json!(id);
            f["side"] = json!(who.as_ref().map(|a| a.side as i64).unwrap_or(-1));
            if at(&f, "ms") >= 3000 {
                let d = who.as_ref().unwrap().side;
                stat(s, id, "vu", 1.);
                f["until"] = json!(now + 20000);
                f["cooldown"] = json!(now + 60000);
                f["ms"] = json!(0);
                emit(room, json!({"act":"vu","k":"phu","i":i,"d":d}));
            }
        }
        s["ltBattle"]["fog"][i] = f;
    }
}
fn beacons(state: &AppState, room: &MapRoom, s: &mut Value, now: i64, dt: i64) {
    let all = actors(room, s);
    for d in 0..2 {
        let mut b = s["ltBattle"]["beacons"][d].clone();
        if at(&b, "tat") > 0 && now >= at(&b, "tat") {
            b["tat"] = json!(0);
            emit(room, json!({"act":"bia","k":"lai","d":d}));
        }
        if at(&b, "tat") > now {
            b["ms"] = json!(0);
        } else {
            let fallback = (if d == 1 { 62. } else { 22. }, 13.5);
            let (x, y) = position(&rules(state)["BIA"][d]["pha"], fallback);
            let near: Vec<_> = all
                .iter()
                .filter(|a| inside(a, x, y, nested(state, "TIEN_DON", "R", 1.) * TILE))
                .collect();
            let enemy = near.iter().any(|a| a.side != d);
            let own = near.iter().any(|a| a.side == d);
            b["ms"] = json!(if enemy && !own {
                at(&b, "ms") + dt
            } else if enemy || own {
                0
            } else {
                (at(&b, "ms") - dt).max(0)
            });
            if at(&b, "ms") >= 8000 {
                b["tat"] = json!(now + 60000);
                b["ms"] = json!(0);
                for a in near.iter().filter(|a| a.side != d) {
                    stat(s, &a.id, "bia", 1.);
                }
                emit(room, json!({"act":"bia","k":"pha","d":d}));
            }
        }
        s["ltBattle"]["beacons"][d] = b;
    }
}

fn homes(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: i64) {
    for a in actors(room, s) {
        let (hx, hy) = point(
            state,
            "NHA",
            a.side,
            (if a.side == 1 { 76.5 } else { 7.5 }, 13.),
        );
        if inside(&a, hx, hy, 4.5 * TILE) {
            let amount = a.max * num(state, "NHA_HOI", 0.12) * dt as f64 / 1000.;
            if a.clone {
                if let Some(i) = mi(s, &a.id) {
                    s["mobs"][i]["hp"] =
                        json!((n(&s["mobs"][i], "hp") + amount).min(n(&s["mobs"][i], "max")));
                }
            } else if let Some(p) = room.players.get_mut(&a.id) {
                p.hp = (p.hp + amount).min(p.hp_max);
                vitals(p);
            }
        }
        let d = 1 - a.side;
        let (x, y) = point(state, "TRU", d, (if d == 1 { 79.5 } else { 4.5 }, 13.));
        if inside(&a, x, y, num(state, "TRU_TAM", 4.9) * TILE)
            && now >= s["ltBattle"]["pulse"][&a.id].as_i64().unwrap_or(0)
        {
            s["ltBattle"]["pulse"][&a.id] = json!(now + 500);
            emit(room, json!({"act":"ban","d":d,"id":a.id}));
            hurt(
                state,
                room,
                s,
                &format!("lt:tru:{d}"),
                &a.id,
                a.max * num(state, "TRU_SAT", 0.35),
                now,
            );
        }
    }
}

fn revives(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    let ids: Vec<_> = roster(s)
        .iter()
        .enumerate()
        .filter(|(_, r)| r["abandoned"] != true && r["alive"] == false && now >= at(r, "respawnAt"))
        .filter_map(|(i, r)| r["id"].as_str().map(|id| (i, id.to_owned())))
        .collect();
    for (i, id) in ids {
        let d = side(s, &id).unwrap_or(0);
        let forward = s["roster"][i]["bia"] != false
            && score_of(s, 1 - d) - score_of(s, d) >= 40
            && at(&s["ltBattle"]["beacons"][d], "tat") <= now;
        let index = roster(s)[..i]
            .iter()
            .filter(|r| r["side"].as_u64() == Some(d as u64))
            .count();
        let (x, y) = spawn(state, s, d, index, forward);
        if s["roster"][i]["clone"] == true {
            if let Some(j) = mi(s, &id) {
                let m = &mut s["mobs"][j];
                m["hp"] = m["max"].clone();
                m["dead"] = json!(false);
                m["state"] = json!("idle");
                m["x"] = json!(x);
                m["y"] = json!(y);
                m["protectedUntil"] = json!(now + 3000);
                m["shield"] = json!(0);
                m["rootUntil"] = json!(0);
                m["attackUntil"] = json!(0);
                m["dir"] = json!(if d == 1 { 1 } else { 2 });
                m["path"] = json!([]);
            }
        } else {
            let Some(p) = room.players.get_mut(&id).filter(|p| present(p, s)) else {
                continue;
            };
            crate::systems::combat::revive_player(p, 1.);
            p.invuln_until_ms = now + 3000;
            p.x = x;
            p.y = y;
            p.save[SAVE]["ltFruitShield"] = Value::Null;
            send_to_player(p, &json!({"op":"linhthu","act":"hoiSinh","bia":forward}));
            vitals(p);
        }
        s["roster"][i]["alive"] = json!(true);
        s["roster"][i]["respawnAt"] = json!(0);
        s["roster"][i]["protectedUntil"] = json!(now + 3000);
        s["ltBattle"]["anchors"][&id] = Value::Null;
    }
}

fn in_fog(s: &Value, x: f64, y: f64, now: i64) -> Option<usize> {
    for i in 0..2 {
        let (x0, x1) = if i == 0 { (17.5, 35.) } else { (49., 66.5) };
        if at(&s["ltBattle"]["fog"][i], "until") > now
            && x >= x0 * TILE
            && x <= x1 * TILE
            && y >= 1.8 * TILE
            && y <= 9.6 * TILE
        {
            return Some(i);
        }
    }
    None
}
pub(super) fn visible(room: &MapRoom, s: &Value, observer: &str, target: &str, now: i64) -> bool {
    let Some(oi) = ri(s, observer) else {
        return false;
    };
    let Some(ti) = ri(s, target) else {
        return false;
    };
    if s["roster"][oi]["abandoned"] == true || s["roster"][ti]["abandoned"] == true {
        return false;
    }
    if side(s, observer) == side(s, target) || observer == target {
        return true;
    }
    if at(&s["roster"][ti], "streak") >= 3
        || s["ltBattle"]["revealed"][target].as_i64().unwrap_or(0) > now
    {
        return true;
    }
    let all = actors(room, s);
    let Some(target) = all.iter().find(|a| a.id == target) else {
        return true;
    };
    let Some(zone) = in_fog(s, target.x, target.y, now) else {
        return true;
    };
    all.iter()
        .find(|a| a.id == observer)
        .and_then(|a| in_fog(s, a.x, a.y, now))
        == Some(zone)
}
fn emit_visible(room: &MapRoom, s: &Value, target: &str, packet: Value, now: i64) {
    for p in room
        .players
        .values()
        .filter(|p| present(p, s) && visible(room, s, &p.id, target, now))
    {
        send_to_player(p, &packet);
    }
}

fn walkable(state: &AppState, x: i32, y: i32) -> bool {
    let map = &state.world_data["MapData"]["LINH_THU"];
    let Some(row) = map["ground"]
        .as_array()
        .and_then(|r| r.get(y as usize))
        .and_then(Value::as_str)
    else {
        return false;
    };
    let Some(c) = row.as_bytes().get(x as usize) else {
        return false;
    };
    map["legend"][(*c as char).to_string()]["block"] != true
}
fn clear_step(state: &AppState, room: &MapRoom, x: f64, y: f64, tx: f64, ty: f64) -> bool {
    if ![x, y, tx, ty].iter().all(|v| v.is_finite())
        || crate::systems::formation::blocks_segment(room, x, y, tx, ty)
    {
        return false;
    }
    let steps = ((tx - x).hypot(ty - y) / 8.).ceil().clamp(1., 128.) as usize;
    (1..=steps).all(|i| {
        let f = i as f64 / steps as f64;
        walkable(
            state,
            ((x + (tx - x) * f) / TILE).floor() as i32,
            ((y + (ty - y) * f) / TILE).floor() as i32,
        )
    })
}
fn route(state: &AppState, x: f64, y: f64, tx: f64, ty: f64) -> Vec<Value> {
    let w = 84_i32;
    let h = 26_i32;
    let start = ((x / TILE).floor() as i32, (y / TILE).floor() as i32);
    let goal = ((tx / TILE).floor() as i32, (ty / TILE).floor() as i32);
    if start.0 < 0 || start.0 >= w || start.1 < 0 || start.1 >= h {
        return Vec::new();
    }
    let mut goal_cells = HashSet::new();
    for dy in -2..=2 {
        for dx in -2..=2 {
            let q = (goal.0 + dx, goal.1 + dy);
            if q.0 >= 0 && q.0 < w && q.1 >= 0 && q.1 < h && walkable(state, q.0, q.1) {
                goal_cells.insert(q);
            }
        }
    }
    let mut q = VecDeque::from([start]);
    let mut seen = HashSet::from([start]);
    let mut prev = std::collections::HashMap::new();
    let mut found = None;
    while let Some(p) = q.pop_front() {
        if goal_cells.contains(&p) && (p.0 - goal.0).abs() + (p.1 - goal.1).abs() <= 1 {
            found = Some(p);
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (p.0 + dx, p.1 + dy);
            if next.0 >= 0
                && next.0 < w
                && next.1 >= 0
                && next.1 < h
                && !seen.contains(&next)
                && walkable(state, next.0, next.1)
            {
                seen.insert(next);
                prev.insert(next, p);
                q.push_back(next);
            }
        }
    }
    let Some(mut current) = found else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while current != start {
        out.push(json!({"x":(current.0 as f64+0.5)*TILE,"y":(current.1 as f64+0.5)*TILE}));
        let Some(p) = prev.get(&current) else {
            break;
        };
        current = *p;
    }
    out.reverse();
    out
}
fn clone_ai(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: i64) {
    let ids: Vec<_> = s["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["dead"] != true)
        .filter_map(|m| m["id"].as_str().map(str::to_owned))
        .collect();
    for id in ids {
        if s["done"] == true {
            break;
        }
        let Some(i) = mi(s, &id) else {
            continue;
        };
        let m = s["mobs"][i].clone();
        if room.enemies.get(&id).is_some_and(|e| e.stun_t > 0.) {
            s["mobs"][i]["state"] = json!("idle");
            s["mobs"][i]["attackUntil"] = json!(0);
            continue;
        }
        let d = side(s, &id).unwrap_or(0);
        let all = actors(room, s);
        let target = all
            .iter()
            .filter(|a| a.side != d && a.protected <= now && visible(room, s, &id, &a.id, now))
            .filter_map(|a| {
                let distance = (a.x - n(&m, "x")).hypot(a.y - n(&m, "y"));
                (distance <= 320.).then_some((a.clone(), distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let control = crate::systems::combat::enemy_controls::motion(
            room,
            &id,
            n(&m, "x"),
            n(&m, "y"),
            n(&m, "speed"),
            n(&m, "spawnX"),
            n(&m, "spawnY"),
            target
                .as_ref()
                .filter(|(a, _)| !a.clone)
                .map(|(a, _)| (a.x, a.y)),
            now,
            dt as f64 / 1000.,
        );
        let rooted = control.rooted || now < at(&m, "rootUntil");
        if control.suppress_attacks {
            s["mobs"][i]["state"] = json!("idle");
            s["mobs"][i]["attackUntil"] = json!(0);
            s["mobs"][i]["path"] = json!([]);
            s["mobs"][i]["planAt"] = json!(now);
            if let Some((x, y)) = control.forced.filter(|_| !rooted) {
                if clear_step(state, room, n(&m, "x"), n(&m, "y"), x, y) {
                    let moved = (x - n(&m, "x")).hypot(y - n(&m, "y")) > 0.001;
                    s["mobs"][i]["x"] = json!(x);
                    s["mobs"][i]["y"] = json!(y);
                    if moved {
                        s["mobs"][i]["state"] = json!("walk");
                        s["mobs"][i]["dir"] = json!(facing(x - n(&m, "x"), y - n(&m, "y"), 0));
                    }
                }
            }
            continue;
        }
        if let Some((target, distance)) = &target {
            if *distance <= 70. {
                s["mobs"][i]["dir"] = json!(facing(
                    target.x - n(&m, "x"),
                    target.y - n(&m, "y"),
                    m["dir"].as_u64().unwrap_or(if d == 1 { 1 } else { 2 }) as u8
                ));
                if now >= at(&m, "nextAttack") {
                    s["mobs"][i]["nextAttack"] = json!(now + 1200);
                    s["mobs"][i]["attackUntil"] = json!(now + 450);
                    s["mobs"][i]["state"] = json!("attack");
                    hurt(state, room, s, &id, &target.id, n(&m, "atk"), now);
                } else {
                    s["mobs"][i]["state"] = json!(if now < at(&m, "attackUntil") {
                        "attack"
                    } else {
                        "idle"
                    });
                }
                continue;
            }
        }
        if now < at(&m, "attackUntil") {
            s["mobs"][i]["state"] = json!("attack");
            continue;
        }
        if rooted {
            s["mobs"][i]["state"] = json!("idle");
            continue;
        }
        let (tx, ty) = target.as_ref().map(|(a, _)| (a.x, a.y)).unwrap_or_else(|| {
            let index = ri(s, &id).unwrap_or(0);
            let a = index as f64 * 2.39996;
            (42. * TILE + a.cos() * 70., 13. * TILE + a.sin() * 70.)
        });
        let mut path = if now >= at(&m, "planAt") {
            route(state, n(&m, "x"), n(&m, "y"), tx, ty)
        } else {
            m["path"].as_array().cloned().unwrap_or_default()
        };
        if now >= at(&m, "planAt") {
            s["mobs"][i]["planAt"] = json!(now + 1000);
        }
        let mut x = n(&m, "x");
        let mut y = n(&m, "y");
        let mut remaining = control.step;
        while remaining > 0. && !path.is_empty() {
            let p = &path[0];
            let dx = n(p, "x") - x;
            let dy = n(p, "y") - y;
            let distance = dx.hypot(dy);
            let step = distance.min(remaining);
            let nx = x + dx / distance.max(1e-9) * step;
            let ny = y + dy / distance.max(1e-9) * step;
            if !clear_step(state, room, x, y, nx, ny) {
                path.clear();
                break;
            }
            if distance <= remaining {
                x = n(p, "x");
                y = n(p, "y");
                remaining -= distance;
                path.remove(0);
            } else {
                x += dx / distance * remaining;
                y += dy / distance * remaining;
                remaining = 0.;
            }
        }
        s["mobs"][i]["x"] = json!(x);
        s["mobs"][i]["y"] = json!(y);
        s["mobs"][i]["path"] = json!(path);
        let moved = (x - n(&m, "x")).hypot(y - n(&m, "y")) > 0.001;
        s["mobs"][i]["state"] = json!(if !moved {
            "idle"
        } else if target.is_some() {
            "chase"
        } else {
            "walk"
        });
        if moved {
            s["mobs"][i]["dir"] = json!(facing(x - n(&m, "x"), y - n(&m, "y"), 0));
        }
    }
}

pub(super) fn tick(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    initialize(state, s, now);
    if s["done"] == true {
        sync_room(state, room, s);
        return;
    }
    let last = at(&s["ltBattle"], "lastTick");
    if now <= last {
        return;
    }
    let dt = (now - last).clamp(0, 1000);
    s["ltBattle"]["lastTick"] = json!(now);
    if now < at(s, "readyAt") {
        sync_room(state, room, s);
        return;
    }
    if s["phase"] != "battle" {
        s["phase"] = json!("battle");
        emit(room, json!({"act":"khoi"}));
    }
    if s["ltBattle"]["started"] != true {
        s["ltBattle"]["started"] = json!(true);
        let until = at(s, "readyAt") + 3000;
        for r in s["roster"].as_array_mut().into_iter().flatten() {
            r["protectedUntil"] = json!(until);
        }
        for p in room.players.values_mut().filter(|p| present(p, s)) {
            p.invuln_until_ms = p.invuln_until_ms.max(until);
        }
    }
    let down: Vec<_> = room
        .players
        .values()
        .filter(|p| {
            present(p, s)
                && p.downed
                && ri(s, &p.id).is_some_and(|i| s["roster"][i]["alive"] != false)
        })
        .map(|p| p.id.clone())
        .collect();
    for id in down {
        record_damage(room, s, "", &id, 0., true, now);
    }
    revives(state, room, s, now);
    clone_ai(state, room, s, now, dt);
    anchors(room, s, now, dt);
    roots(state, room, s, now, dt);
    tree_tick(state, room, s, dt);
    if s["done"] != true {
        fruit(state, room, s, now, dt);
        tam(state, room, s, now, dt);
        traps(state, room, s, now, dt);
        fog(state, room, s, now, dt);
        beacons(state, room, s, now, dt);
        homes(state, room, s, now, dt);
    }
    if now >= at(s, "end") && s["done"] != true {
        let a = score_of(s, 0);
        let b = score_of(s, 1);
        finish(
            s,
            if a > b {
                0
            } else if b > a {
                1
            } else {
                -1
            },
            "het_gio",
        );
    }
    let all = actors(room, s);
    s["ltBattle"]["counts"] = json!([
        all.iter().filter(|a| a.side == 0).count(),
        all.iter().filter(|a| a.side == 1).count()
    ]);
    sync_room(state, room, s);
}

pub(super) fn status(_state: &AppState, s: &Value, observer: &str, now: i64) -> Value {
    let d = side(s, observer).unwrap_or(0);
    let r = ri(s, observer).map(|i| &s["roster"][i]);
    let count = |d: usize| {
        roster(s)
            .iter()
            .filter(|r| {
                r["side"].as_u64() == Some(d as u64)
                    && r["alive"] != false
                    && r["abandoned"] != true
            })
            .count()
    };
    let counts = [
        s["ltBattle"]["counts"][0]
            .as_u64()
            .map(|n| n as usize)
            .unwrap_or_else(|| count(0)),
        s["ltBattle"]["counts"][1]
            .as_u64()
            .map(|n| n as usize)
            .unwrap_or_else(|| count(1)),
    ];
    let b = &s["ltBattle"];
    let trap = &b["traps"][d];
    let roots: Vec<Vec<_>> = (0..2)
        .map(|d| {
            (0..3)
                .map(|i| json!([b["roots"][d][i]["con"] == true, at(&b["roots"][d][i], "ms")]))
                .collect()
        })
        .collect();
    let fog: Vec<_> = (0..2)
        .map(|i| {
            let f = &b["fog"][i];
            json!([
                at(f, "until"),
                at(f, "cooldown"),
                at(f, "ms"),
                f["side"],
                f["who"]
            ])
        })
        .collect();
    let beacons: Vec<_> = (0..2)
        .map(|d| {
            json!([
                score_of(s, 1 - d) - score_of(s, d) >= 40 && at(&b["beacons"][d], "tat") <= now,
                at(&b["beacons"][d], "tat"),
                at(&b["beacons"][d], "ms")
            ])
        })
        .collect();
    json!({"op":"linhthu","act":"nhip","serverNow":now,"tt":if s["done"]==true{"KET"}else if now<at(s,"readyAt"){"CHUAN_BI"}else{"DANG_DAU"},"t0":s["readyAt"],"het":s["end"],"diem":s["scores"],"cay":b["tree"],"an":{"chin":b["fruit"]["chin"],"den":b["fruit"]["den"],"doi":b["fruit"]["doi"],"ms":b["fruit"]["ms"],"phien":b["fruit"]["phien"]},"can":roots,"tam":b["tam"],"bay":{"song":trap["song"],"hoi":trap["hoi"],"ms":trap["ms"],"ai":trap["who"],"con":trap["con"]},"vu":fog,"bia":beacons,"ab":[((counts[1]as f64-counts[0]as f64)*0.06).clamp(0.,0.3),((counts[0]as f64-counts[1]as f64)*0.06).clamp(0.,0.3)],"hsNhanh":[score_of(s,1)-score_of(s,0)>=40,score_of(s,0)-score_of(s,1)>=40],"hoiSinhDen":r.map(|r|at(r,"respawnAt")).unwrap_or(0),"chonBia":if r.is_some_and(|r|r["bia"]!=false){1}else{0},"khienDen":r.map(|r|at(r,"protectedUntil")).unwrap_or(0)})
}
fn contribution(stats: &Value) -> i64 {
    (n(stats, "giuMs") / 1000.
        + n(stats, "ha") * 10.
        + n(stats, "tro") * 6.
        + n(stats, "sat") * 10.
        + n(stats, "an") * 15.
        + n(stats, "can") * 12.
        + n(stats, "tam") * 30.
        + n(stats, "bay") * 6.
        + n(stats, "vu") * 8.
        + n(stats, "bia") * 12.)
        .round() as i64
}
pub(super) fn roster_status(s: &Value) -> Vec<Value> {
    roster(s).iter().map(|r|json!({"id":r["id"],"than":r["id"],"ten":r["name"],"doi":r["side"],"pt":r["clone"]==true,"song":r["alive"]!=false,"roi":r["abandoned"]==true,"rot":r["disconnected"]==true,"ha":r["stats"]["ha"],"chet":r["stats"]["chet"],"tro":r["stats"]["tro"],"dg":contribution(&r["stats"]),"chuoi":r["streak"]})).collect()
}
pub(super) fn enemy_metadata(s: &Value, id: &str) -> Value {
    mi(s,id).map(|i|{let m=&s["mobs"][i];json!({"nativeLinhThu":true,"pt":true,"side":m["side"],"owner":m["owner"],"name":m["name"],"appearance":m["appearance"],"st":if m["dead"]==true{"dead"}else{m["state"].as_str().unwrap_or("idle")},"dir":m["dir"].as_u64().unwrap_or(if m["side"]==1{1}else{2}),"tg":m["dead"]!=true&&at(m,"attackUntil")>at(&s["ltBattle"],"lastTick")})}).unwrap_or(json!({}))
}

pub(super) fn sync_room(_state: &AppState, room: &mut MapRoom, s: &Value) {
    let ids: HashSet<_> = s["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str())
        .collect();
    room.enemies
        .retain(|id, _| !id.starts_with("ltc:") || ids.contains(id.as_str()));
    for m in s["mobs"].as_array().into_iter().flatten() {
        let Some(id) = m["id"].as_str() else {
            continue;
        };
        let dead = m["dead"] == true;
        if let Some(e) = room.enemies.get_mut(id) {
            e.x = n(m, "x");
            e.y = n(m, "y");
            e.hp = n(m, "hp");
            e.hp_max = n(m, "max");
            e.dead = dead;
            e.dir = m["dir"]
                .as_u64()
                .unwrap_or(if m["side"] == 1 { 1 } else { 2 }) as i32;
            e.state = if dead {
                "dead"
            } else {
                m["state"].as_str().unwrap_or("idle")
            }
            .into();
            e.speed = 0.;
            e.atk = 0.;
            e.aggressive = false;
            e.aggro_target = None;
            e.respawn_at_ms = if dead { i64::MAX } else { 0 };
            continue;
        }
        let e = EnemyInstance {
            id: id.into(),
            enemy_type: "lt_phan_than".into(),
            name: m["name"].as_str().unwrap_or("Phân Thân").into(),
            x: n(m, "x"),
            y: n(m, "y"),
            spawn_x: n(m, "spawnX"),
            spawn_y: n(m, "spawnY"),
            dir: m["dir"]
                .as_u64()
                .unwrap_or(if m["side"] == 1 { 1 } else { 2 }) as i32,
            state: if dead {
                "dead"
            } else {
                m["state"].as_str().unwrap_or("idle")
            }
            .into(),
            hp: n(m, "hp"),
            hp_max: n(m, "max"),
            atk: 0.,
            exp: 0,
            range: 0.,
            speed: 0.,
            aggressive: false,
            is_boss: false,
            natural_spawn: false,
            mutant: false,
            variant_base: None,
            dead,
            respawn_at_ms: if dead { i64::MAX } else { 0 },
            aggro_target: None,
            last_attack_ms: 0,
            burn_t: 0.,
            burn_dps: 0.,
            poison_t: 0.,
            poison_dps: 0.,
            slow_t: 0.,
            stun_t: 0.,
            aggro_range: 0.,
            wander_radius: 0.,
            wander_pause: 86400.,
            leash_range: 0.,
            hit_cooldown_ms: i64::MAX,
            respawn_sec: i64::MAX / 1000,
            wander_x: n(m, "x"),
            wander_y: n(m, "y"),
            next_wander_ms: i64::MAX,
        };
        let mut snap = e.to_snap_json();
        snap.as_object_mut()
            .unwrap()
            .extend(enemy_metadata(s, id).as_object().unwrap().clone());
        emit_visible(
            room,
            s,
            id,
            json!({"op":"spawn","e":snap}),
            at(&s["ltBattle"], "lastTick"),
        );
        room.enemies.insert(id.into(), e);
    }
}

#[cfg(test)]
#[path = "social_linh_thu_battle_tests.rs"]
mod tests;
