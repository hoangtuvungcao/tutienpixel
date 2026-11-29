//! Native two-team Tam Lo battlefield. Geometry, waves, objective clocks,
//! health factors and public buffs follow recovered TamLo module #44.
//! Public attack/speed tables are `so_kin`: the explicit local balance below
//! is persisted in the session, rather than pretending to recover those values.
use crate::state::{AppState, EnemyInstance, MapRoom};
use crate::systems::combat::{damage_player_with_passives, send_to_player};
use serde_json::{json, Value};
use std::collections::HashSet;

const O: f64 = 32.0;
const MAX_UNITS: usize = 512;
const MAX_HIT_DISTANCE: f64 = 900.0;
const VERSION: u32 = 1;

#[derive(Clone, Copy)]
struct Rule {
    range: f64,
    cadence: i64,
    speed: f64,
    damage: f64,
    player: f64,
}

fn rule(kind: &str) -> Rule {
    match kind {
        "linh_can" => Rule {
            range: 42.,
            cadence: 1200,
            speed: 90.,
            damage: 0.45,
            player: 0.012,
        },
        "linh_xa" => Rule {
            range: 190.,
            cadence: 1600,
            speed: 90.,
            damage: 0.55,
            player: 0.014,
        },
        "linh_phao" => Rule {
            range: 240.,
            cadence: 2000,
            speed: 80.,
            damage: 1.0,
            player: 0.024,
        },
        "linh_sieu" => Rule {
            range: 52.,
            cadence: 1300,
            speed: 90.,
            damage: 1.4,
            player: 0.03,
        },
        "tru" => Rule {
            range: 330.,
            cadence: 1000,
            speed: 0.,
            damage: 2.4,
            player: 0.08,
        },
        "nha" => Rule {
            range: 0.,
            cadence: 0,
            speed: 0.,
            damage: 0.,
            player: 0.,
        },
        "rong" => Rule {
            range: 95.,
            cadence: 1500,
            speed: 65.,
            damage: 1.8,
            player: 0.04,
        },
        "baron" => Rule {
            range: 125.,
            cadence: 1600,
            speed: 50.,
            damage: 2.5,
            player: 0.06,
        },
        "lam_tuong" | "xich_tuong" => Rule {
            range: 62.,
            cadence: 1500,
            speed: 65.,
            damage: 0.9,
            player: 0.028,
        },
        _ => Rule {
            range: 48.,
            cadence: 1500,
            speed: 75.,
            damage: 0.45,
            player: 0.014,
        },
    }
}

fn n(v: &Value, key: &str) -> f64 {
    v[key].as_f64().filter(|n| n.is_finite()).unwrap_or(0.)
}
fn ms(v: &Value, key: &str) -> i64 {
    v[key].as_i64().unwrap_or(0)
}
fn side(v: &Value) -> i64 {
    v["side"].as_i64().unwrap_or(-1)
}
fn kind(v: &Value) -> &str {
    v["kind"]
        .as_str()
        .unwrap_or("")
        .strip_prefix("tl_")
        .unwrap_or("")
}
fn alive(v: &Value, now: i64) -> bool {
    v["dead"] != true && n(v, "hp") > 0. && ms(v, "spawnAt") <= now
}
fn structure(v: &Value) -> bool {
    matches!(kind(v), "tru" | "nha")
}
fn minion(v: &Value) -> bool {
    kind(v).starts_with("linh_")
}
fn public<'a>(state: &'a AppState, key: &str) -> &'a Value {
    &state.world_data["TamLo"][key]
}
fn clock(state: &AppState, key: &str, default: i64) -> i64 {
    public(state, key)
        .as_i64()
        .filter(|n| *n > 0)
        .unwrap_or(default)
}
fn power(s: &Value) -> f64 {
    s["power"]
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.)
        .unwrap_or(20.)
        .clamp(1., 1e7)
}
fn rows(s: &Value) -> &[Value] {
    s["mobs"].as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn roster(s: &Value, id: &str) -> Option<usize> {
    s["roster"].as_array()?.iter().position(|r| r["id"] == id)
}
fn team(s: &Value, id: &str) -> Option<i64> {
    roster(s, id)
        .map(|i| side(&s["roster"][i]))
        .filter(|n| matches!(*n, 0 | 1))
}
fn active_member(s: &Value, id: &str) -> bool {
    roster(s, id)
        .is_some_and(|i| s["roster"][i]["abandoned"] != true && s["roster"][i]["alive"] != false)
}
fn id(s: &Value, suffix: &str) -> String {
    format!("act:{}:tl:{suffix}", s["id"].as_str().unwrap_or(""))
}

/// Pixel coordinates along the actual public polyline, not a straight shortcut.
fn lane_point(state: &AppState, lane: usize, f: f64) -> (f64, f64, f64) {
    let Some(points) = public(state, "DUONG")[lane]["pts"].as_array() else {
        return (0., 0., 1.);
    };
    let segments: Vec<_> = points
        .windows(2)
        .map(|p| {
            let (x, y) = (
                p[0][0].as_f64().unwrap_or(0.),
                p[0][1].as_f64().unwrap_or(0.),
            );
            let (dx, dy) = (
                p[1][0].as_f64().unwrap_or(0.) - x,
                p[1][1].as_f64().unwrap_or(0.) - y,
            );
            (x, y, dx, dy, dx.hypot(dy))
        })
        .collect();
    let total = segments.iter().map(|p| p.4).sum::<f64>().max(1.);
    let mut left = f.clamp(0., 1.) * total;
    for (i, (x, y, dx, dy, len)) in segments.iter().enumerate() {
        if left <= *len || i + 1 == segments.len() {
            let t = (left / len.max(1e-9)).clamp(0., 1.);
            return ((x + dx * t) * O, (y + dy * t) * O, total * O);
        }
        left -= len;
    }
    (0., 0., total * O)
}

/// Preserve route progress after a minion detours toward a combat target.
fn lane_fraction(state: &AppState, lane: usize, x: f64, y: f64) -> f64 {
    let Some(points) = public(state, "DUONG")[lane]["pts"].as_array() else {
        return 0.;
    };
    let mut total = 0.;
    let mut closest = f64::INFINITY;
    let mut along = 0.;
    for pair in points.windows(2) {
        let ax = pair[0][0].as_f64().unwrap_or(0.) * O;
        let ay = pair[0][1].as_f64().unwrap_or(0.) * O;
        let dx = pair[1][0].as_f64().unwrap_or(0.) * O - ax;
        let dy = pair[1][1].as_f64().unwrap_or(0.) * O - ay;
        let length = dx.hypot(dy);
        let fraction =
            (((x - ax) * dx + (y - ay) * dy) / (length * length).max(1e-9)).clamp(0., 1.);
        let distance = (x - ax - dx * fraction).hypot(y - ay - dy * fraction);
        if distance < closest {
            closest = distance;
            along = total + length * fraction;
        }
        total += length;
    }
    (along / total.max(1.)).clamp(0., 1.)
}

fn unit(
    state: &AppState,
    s: &Value,
    suffix: &str,
    ty: &str,
    side: i64,
    x: f64,
    y: f64,
    at: i64,
) -> Value {
    let r = rule(ty);
    let hp = public(state, "LOAI")[ty]["hit"]
        .as_f64()
        .filter(|n| *n > 0.)
        .unwrap_or(10.)
        * power(s);
    json!({"id":id(s,suffix),"kind":format!("tl_{ty}"),"side":side,"x":x,"y":y,
        "spawnX":x,"spawnY":y,"spawnAt":at,"active":false,"hp":hp,"max":hp,"baseMax":hp,
        "dead":false,"atk":r.damage*power(s),"range":r.range,"speed":r.speed,
        "nextAttack":at,"lastHit":0,"lastAttacker":"","aggro":"","state":"idle"})
}

pub(super) fn initialize(state: &AppState, s: &mut Value, now: i64) {
    if s["battle"]["version"] == VERSION {
        return;
    }
    let ready = ms(s, "readyAt").max(now);
    let mut mobs = Vec::new();
    for t in 0..2 {
        for lane in 0..3 {
            for tier in 1..=3 {
                let f = public(state, "TRU_F")[tier - 1]
                    .as_f64()
                    .unwrap_or([0.38, 0.23, 0.11][tier - 1]);
                let (x, y, _) = lane_point(state, lane, if t == 0 { f } else { 1. - f });
                let mut m = unit(
                    state,
                    s,
                    &format!("tru_{t}_{lane}_{tier}"),
                    "tru",
                    t,
                    x,
                    y,
                    ready,
                );
                let scale = public(state, "TRU_HE_SO_MAU")[tier.to_string()]
                    .as_f64()
                    .unwrap_or(1.);
                m["hp"] = json!(n(&m, "hp") * scale);
                m["max"] = m["hp"].clone();
                m["baseMax"] = m["hp"].clone();
                m["lane"] = json!(lane);
                m["tier"] = json!(tier);
                m["active"] = json!(true);
                mobs.push(m);
            }
        }
        for k in 0..2 {
            let p = &public(state, "TRU_NHA")[t as usize][k];
            let mut m = unit(
                state,
                s,
                &format!("tru_{t}_nha_{k}"),
                "tru",
                t,
                n(p, "x") * O,
                n(p, "y") * O,
                ready,
            );
            let scale = public(state, "TRU_HE_SO_MAU")["4"].as_f64().unwrap_or(1.47);
            m["hp"] = json!(n(&m, "hp") * scale);
            m["max"] = m["hp"].clone();
            m["baseMax"] = m["hp"].clone();
            m["lane"] = json!(-1);
            m["tier"] = json!(4);
            m["active"] = json!(true);
            mobs.push(m);
        }
        let p = &public(state, "NHA")[t as usize];
        let mut m = unit(
            state,
            s,
            &format!("nha_{t}"),
            "nha",
            t,
            n(p, "x") * O,
            n(p, "y") * O,
            ready,
        );
        m["lane"] = json!(-1);
        m["tier"] = json!(5);
        m["active"] = json!(true);
        mobs.push(m);
    }
    let camp_at = ready + clock(state, "BAI_RA_SAU", 12_000);
    let mut camps = serde_json::Map::new();
    for camp in public(state, "BAI").as_array().into_iter().flatten() {
        let key = camp["id"].as_str().unwrap_or("");
        camps.insert(
            key.into(),
            json!({"spawnAt":camp_at,"respawn":camp["hoiSinh"],"buff":camp["buff"]}),
        );
        for q in camp["quai"].as_array().into_iter().flatten() {
            let mut m = unit(
                state,
                s,
                q["id"].as_str().unwrap_or(""),
                q["loai"].as_str().unwrap_or("soi_lon"),
                -1,
                n(q, "x") * O,
                n(q, "y") * O,
                camp_at,
            );
            m["camp"] = json!(key);
            m["buff"] = camp["buff"].clone();
            mobs.push(m);
        }
    }
    s["mobs"] = json!(mobs);
    s["battle"] = json!({"version":VERSION,"lastTick":ready,"fountainAt":ready,"nextWave":ready+clock(state,"LINH_DAU",15_000),"wave":0,
        "camps":camps,"destroyed":[0,0],"kills":[0,0],"dragon":{"spawnAt":ready+clock(state,"RONG_DAU",180_000),"kills":0,"dd":[0,0]},
        "baron":{"spawnAt":ready+clock(state,"BARON_DAU",480_000),"den":[0,0]},"assists":{},
        "balance":{"source":"Public TamLo map, health factors, waves, objective clocks and buffs; local replacement for unpublished so_kin attack tables",
        "unitSpeedPx":90,"minionPlayerHitPct":[0.012,0.014,0.024,0.03],"towerPlayerHitPct":0.08,"towerRampPct":0.04,"towerCapPct":0.4,
        "baseTowerPlayerHitPct":0.10,"baseTowerRampPct":0.05,"baseTowerCapPct":0.45,"neutralLeashPx":320,"hitMaxPx":MAX_HIT_DISTANCE}});
}

fn protected(s: &Value, m: &Value) -> bool {
    if !structure(m) {
        return false;
    }
    let t = side(m);
    let tier = ms(m, "tier");
    if tier >= 4 {
        if tier == 5 {
            return rows(s)
                .iter()
                .any(|v| side(v) == t && ms(v, "tier") == 4 && v["dead"] != true);
        }
        // Breaching any one lane opens both base towers.
        return (0..3).all(|lane| {
            rows(s).iter().any(|v| {
                side(v) == t && ms(v, "lane") == lane && ms(v, "tier") == 3 && v["dead"] != true
            })
        });
    }
    tier > 1
        && rows(s).iter().any(|v| {
            side(v) == t && v["lane"] == m["lane"] && ms(v, "tier") == tier - 1 && v["dead"] != true
        })
}

fn buff(s: &Value, id: &str, key: &str, now: i64) -> bool {
    roster(s, id).is_some_and(|i| ms(&s["roster"][i]["buffs"], key) > now)
}
fn dragon(s: &Value, id: &str) -> f64 {
    team(s, id)
        .map(|t| {
            s["battle"]["dragon"]["dd"][t as usize]
                .as_u64()
                .unwrap_or(0)
                .min(4) as f64
        })
        .unwrap_or(0.)
}
pub(super) fn damage_multiplier(s: &Value, id: &str, now: i64) -> f64 {
    let d = dragon(s, id);
    let t = team(s, id).unwrap_or(0) as usize;
    let stacks = roster(s, id)
        .filter(|_| buff(s, id, "satKhiUntil", now))
        .map(|i| n(&s["roster"][i]["buffs"], "satKhi").min(3.))
        .unwrap_or(0.);
    1. + d * 0.04
        + if d >= 4. { 0.06 } else { 0. }
        + if buff(s, id, "xich", now) { 0.18 } else { 0. }
        + if s["battle"]["baron"]["den"][t].as_i64().unwrap_or(0) > now {
            0.15
        } else {
            0.
        }
        + stacks * 0.07
}
pub(super) fn damage_reduction(s: &Value, id: &str, now: i64) -> f64 {
    let d = dragon(s, id);
    let t = team(s, id).unwrap_or(0) as usize;
    (d * 0.04
        + if d >= 4. { 0.06 } else { 0. }
        + if s["battle"]["baron"]["den"][t].as_i64().unwrap_or(0) > now {
            0.15
        } else {
            0.
        })
    .min(0.65)
}
pub(super) fn movement_multiplier(s: &Value, id: &str, now: i64) -> f64 {
    if buff(s, id, "lam", now) {
        1.12
    } else {
        1.
    }
}

/// Called once by the wrapper's authoritative PvP damage hook.
pub(super) fn record_player_damage(
    s: &mut Value,
    attacker: &str,
    victim: &str,
    dealt: f64,
    killed: bool,
    now: i64,
) {
    let (Some(a), Some(v)) = (roster(s, attacker), roster(s, victim)) else {
        return;
    };
    if side(&s["roster"][a]) == side(&s["roster"][v]) || !(dealt.is_finite() && dealt > 0.) {
        return;
    }
    if !s["battle"]["assists"][victim].is_object() {
        s["battle"]["assists"][victim] = json!({});
    }
    s["battle"]["assists"][victim][attacker] = json!(now);
    if killed {
        record_player_kill(s, attacker, victim, now);
    }
}

pub(super) fn record_player_kill(s: &mut Value, killer: &str, victim: &str, now: i64) {
    let (Some(a), Some(v)) = (roster(s, killer), roster(s, victim)) else {
        return;
    };
    if s["roster"][v]["alive"] == false || side(&s["roster"][a]) == side(&s["roster"][v]) {
        return;
    }
    if s["battle"]["killBuffAt"][victim].as_i64() == Some(now) {
        return;
    }
    if !s["battle"]["killBuffAt"].is_object() {
        s["battle"]["killBuffAt"] = json!({});
    }
    s["battle"]["killBuffAt"][victim] = json!(now);
    let stolen = s["roster"][v]["buffs"].clone();
    let t = side(&s["roster"][a]) as usize;
    s["roster"][v]["buffs"] = json!({});
    if !s["roster"][a]["buffs"].is_object() {
        s["roster"][a]["buffs"] = json!({});
    }
    for key in ["lam", "xich"] {
        if ms(&stolen, key) > now {
            s["roster"][a]["buffs"][key] = stolen[key].clone();
        }
    }
    let previous = if buff(s, killer, "satKhiUntil", now) {
        ms(&s["roster"][a]["buffs"], "satKhi")
    } else {
        0
    };
    s["roster"][a]["buffs"]["satKhi"] = json!((previous + 1).min(3));
    s["roster"][a]["buffs"]["satKhiUntil"] = json!(now + 60_000);
    s["roster"][a]["healPending"] = json!(n(&s["roster"][a], "healPending") + 0.25);
    let assists: Vec<_> = s["battle"]["assists"][victim]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(id, at)| {
            id.as_str() != killer && now.saturating_sub(at.as_i64().unwrap_or(0)) <= 10_000
        })
        .filter_map(|(id, _)| roster(s, id))
        .filter(|i| side(&s["roster"][*i]) == t as i64)
        .collect();
    for i in assists {
        s["roster"][i]["healPending"] = json!(n(&s["roster"][i], "healPending") + 0.12);
    }
    s["battle"]["assists"][victim] = Value::Null;
}

fn death(state: &AppState, s: &mut Value, index: usize, killer: &str, killer_side: i64, now: i64) {
    let m = s["mobs"][index].clone();
    let ty = kind(&m);
    if structure(&m) && matches!(killer_side, 0 | 1) {
        let i = killer_side as usize;
        if ty == "nha" {
            s["winner"] = json!(i);
            s["done"] = json!(true);
            s["phase"] = json!("result");
            s["reason"] = json!("nha");
            s["finishedAt"] = json!(now);
        } else {
            s["battle"]["destroyed"][i] =
                json!(s["battle"]["destroyed"][i].as_u64().unwrap_or(0) + 1);
        }
    }
    if ty == "rong" && matches!(killer_side, 0 | 1) {
        let k = s["battle"]["dragon"]["kills"].as_u64().unwrap_or(0) + 1;
        s["battle"]["dragon"]["kills"] = json!(k);
        s["battle"]["dragon"]["dd"][killer_side as usize] = json!(
            s["battle"]["dragon"]["dd"][killer_side as usize]
                .as_u64()
                .unwrap_or(0)
                + 1
        );
        s["battle"]["dragon"]["spawnAt"] = json!(if k < 4 {
            now + clock(state, "RONG_HOI", 240_000)
        } else {
            i64::MAX
        });
    } else if ty == "baron" && matches!(killer_side, 0 | 1) {
        s["battle"]["baron"]["den"][killer_side as usize] = json!(now + 180_000);
        s["battle"]["baron"]["spawnAt"] = json!(now + clock(state, "BARON_HOI", 360_000));
    } else if matches!(ty, "lam_tuong" | "xich_tuong") {
        if let Some(i) = roster(s, killer) {
            if !s["roster"][i]["buffs"].is_object() {
                s["roster"][i]["buffs"] = json!({});
            }
            s["roster"][i]["buffs"][if ty == "lam_tuong" { "lam" } else { "xich" }] =
                json!(now + 90_000);
        }
    }
    if let Some(camp) = m["camp"].as_str() {
        if rows(s)
            .iter()
            .filter(|v| v["camp"] == camp)
            .all(|v| v["dead"] == true)
        {
            let wait = ms(&s["battle"]["camps"][camp], "respawn").max(1) * 1000;
            s["battle"]["camps"][camp]["spawnAt"] = json!(now + wait);
        }
    }
    if let Some(i) = roster(s, killer) {
        let key = if minion(&m) {
            "minions"
        } else if !structure(&m) {
            "monsters"
        } else {
            "structures"
        };
        s["roster"][i][key] = json!(ms(&s["roster"][i], key) + 1);
    }
}

fn hurt_unit(
    state: &AppState,
    room: &mut MapRoom,
    s: &mut Value,
    index: usize,
    attacker: &str,
    by_side: i64,
    damage: f64,
    now: i64,
) {
    let old = s["mobs"][index].clone();
    if !alive(&old, now) || protected(s, &old) || !damage.is_finite() || damage <= 0. {
        return;
    }
    let actual = damage.min(n(&old, "hp"));
    let hp = (n(&old, "hp") - actual).max(0.);
    let target = old["id"].as_str().unwrap_or("").to_owned();
    if actual > 0. {
        crate::systems::combat::enemy_controls::wake_positive(room, &target, now);
    }
    s["mobs"][index]["hp"] = json!(hp);
    s["mobs"][index]["lastHit"] = json!(now);
    s["mobs"][index]["lastAttacker"] = json!(attacker);
    if side(&old) == -1 {
        s["mobs"][index]["aggro"] = json!(attacker);
    }
    emit_visible(
        state,
        room,
        s,
        &target,
        &json!({"op":"hit","id":target,"dmg":actual.round(),"by":attacker}),
    );
    if hp <= 0. {
        s["mobs"][index]["dead"] = json!(true);
        s["mobs"][index]["deadAt"] = json!(now);
        s["mobs"][index]["state"] = json!("dead");
        death(state, s, index, attacker, by_side, now);
        emit_visible(
            state,
            room,
            s,
            &target,
            &json!({"op":"kill","id":target,"by":attacker,"exp":0}),
        );
    }
    if let Some(native) = room.enemies.get_mut(&target) {
        native.hp = hp;
        native.dead = hp <= 0.;
        if native.dead {
            native.state = "dead".into();
            native.respawn_at_ms = i64::MAX;
        }
    }
}

/// Return true for every owned unit, including a rejected attack, to prevent
/// the generic monster pipeline from awarding ordinary loot or quest kills.
pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    s: &mut Value,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> bool {
    let Some(index) = rows(s).iter().position(|v| v["id"] == enemy) else {
        return false;
    };
    let Some(t) = team(s, attacker) else {
        return true;
    };
    let Some(p) = room.players.get(attacker) else {
        return true;
    };
    let m = &s["mobs"][index];
    if s["done"] == true
        || s["phase"] != "battle"
        || now < ms(s, "readyAt")
        || now >= ms(s, "battleEnd")
        || !active_member(s, attacker)
        || p.downed
        || p.id != p.user_id
        || p.map_id != "tam_lo"
        || p.khu as u64 != s["khu"].as_u64().unwrap_or(0)
        || side(m) == t
        || !alive(m, now)
        || p.save["svActivity"]["id"] != s["id"]
        || p.save["svActivity"]["spectator"] == true
        || (p.x - n(m, "x")).hypot(p.y - n(m, "y")) > MAX_HIT_DISTANCE
        || protected(s, m)
        || !damage.is_finite()
        || damage <= 0.
    {
        return true;
    }
    let actual = damage * damage_multiplier(s, attacker, now);
    let before = n(m, "hp");
    hurt_unit(state, room, s, index, attacker, t, actual, now);
    if buff(s, attacker, "xich", now) {
        if let Some(p) = room.players.get_mut(attacker) {
            p.hp = (p.hp + (before - n(&s["mobs"][index], "hp")).max(0.) * 0.08).min(p.hp_max);
        }
    }
    true
}

fn spawn_wave(state: &AppState, s: &mut Value, now: i64) {
    let wave = s["battle"]["wave"].as_u64().unwrap_or(0) + 1;
    s["battle"]["wave"] = json!(wave);
    s["battle"]["nextWave"] = json!(now + clock(state, "LINH_CACH", 30_000));
    let mut add = Vec::new();
    for t in 0..2 {
        for lane in 0..3 {
            let super_minion = rows(s).iter().any(|v| {
                side(v) == 1 - t
                    && ms(v, "lane") == lane as i64
                    && ms(v, "tier") == 3
                    && v["dead"] == true
            });
            let mut types = vec!["linh_can"; 3];
            types.extend(["linh_xa"; 2]);
            if wave % 3 == 0 {
                types.push("linh_phao");
            }
            if super_minion {
                types.push("linh_sieu");
            }
            for (j, ty) in types.into_iter().enumerate() {
                let (x, y, _) = lane_point(state, lane, if t == 0 { 0. } else { 1. });
                let mut m = unit(
                    state,
                    s,
                    &format!("w{wave}_{t}_{lane}_{j}"),
                    ty,
                    t,
                    x,
                    y,
                    now + j as i64 * 900,
                );
                let scale = 1. + (0.025 * (wave - 1) as f64).min(1.);
                m["hp"] = json!(n(&m, "hp") * scale);
                m["max"] = m["hp"].clone();
                m["baseMax"] = m["hp"].clone();
                m["lane"] = json!(lane);
                m["f"] = json!(if t == 0 { 0. } else { 1. });
                m["wave"] = json!(wave);
                add.push(m);
            }
        }
    }
    if let Some(mobs) = s["mobs"].as_array_mut() {
        let available = MAX_UNITS.saturating_sub(mobs.len());
        mobs.extend(add.into_iter().take(available));
    }
}

fn objective_spawns(state: &AppState, s: &mut Value, now: i64) {
    let camps: Vec<_> = s["battle"]["camps"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| (k.clone(), ms(v, "spawnAt")))
        .collect();
    for (key, at) in camps {
        if at > now
            || !rows(s).iter().any(|v| v["camp"] == key)
            || !rows(s)
                .iter()
                .filter(|v| v["camp"] == key)
                .all(|v| v["dead"] == true)
        {
            continue;
        }
        for m in s["mobs"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .filter(|v| v["camp"] == key)
        {
            m["hp"] = m["max"].clone();
            m["dead"] = json!(false);
            m["spawnAt"] = json!(now);
            m["nextAttack"] = json!(now + 1000);
            m["aggro"] = json!("");
            m["x"] = m["spawnX"].clone();
            m["y"] = m["spawnY"].clone();
            m["state"] = json!("idle");
        }
    }
    for (key, place, ty) in [
        ("dragon", "HO_RONG", "rong"),
        ("baron", "HO_BARON", "baron"),
    ] {
        if ms(&s["battle"][key], "spawnAt") > now
            || rows(s).iter().any(|v| kind(v) == ty && v["dead"] != true)
        {
            continue;
        }
        let pos = public(state, place);
        let m = unit(state, s, ty, ty, -1, n(pos, "x") * O, n(pos, "y") * O, now);
        if let Some(i) = rows(s).iter().position(|v| kind(v) == ty) {
            s["mobs"][i] = m;
        } else {
            s["mobs"].as_array_mut().unwrap().push(m);
        }
    }
}

#[derive(Clone)]
struct Target {
    id: String,
    player: bool,
    side: i64,
    x: f64,
    y: f64,
    minion: bool,
    building: bool,
}
fn targets(room: &MapRoom, s: &Value, now: i64) -> Vec<Target> {
    let mut out: Vec<_> = rows(s)
        .iter()
        .filter(|m| alive(m, now))
        .map(|m| Target {
            id: m["id"].as_str().unwrap_or("").into(),
            player: false,
            side: side(m),
            x: n(m, "x"),
            y: n(m, "y"),
            minion: minion(m),
            building: structure(m),
        })
        .collect();
    out.extend(
        room.players
            .values()
            .filter(|p| {
                !p.downed
                    && p.invuln_until_ms <= now
                    && active_member(s, &p.id)
                    && p.save["svActivity"]["id"] == s["id"]
                    && p.save["svActivity"]["spectator"] != true
            })
            .filter_map(|p| {
                team(s, &p.id).map(|side| Target {
                    id: p.id.clone(),
                    player: true,
                    side,
                    x: p.x,
                    y: p.y,
                    minion: false,
                    building: false,
                })
            }),
    );
    out
}

fn move_towards(m: &mut Value, x: f64, y: f64, distance: f64) {
    let (dx, dy) = (x - n(m, "x"), y - n(m, "y"));
    let len = dx.hypot(dy);
    if len > 0.001 {
        let step = distance.min(len);
        m["x"] = json!(n(m, "x") + dx / len * step);
        m["y"] = json!(n(m, "y") + dy / len * step);
        m["dir"] = json!(if dx.abs() > dy.abs() {
            if dx < 0. {
                1
            } else {
                2
            }
        } else if dy < 0. {
            3
        } else {
            0
        });
        m["state"] = json!("chase");
    }
}
fn clear_step(state: &AppState, room: &MapRoom, x: f64, y: f64, tx: f64, ty: f64) -> bool {
    if ![x, y, tx, ty].iter().all(|v| v.is_finite())
        || crate::systems::formation::blocks_segment(room, x, y, tx, ty)
    {
        return false;
    }
    let map = &state.world_data["MapData"]["TAM_LO"];
    let count = ((tx - x).hypot(ty - y) / 8.).ceil().clamp(1., 128.) as usize;
    (1..=count).all(|i| {
        let f = i as f64 / count as f64;
        let (x, y) = (
            ((x + (tx - x) * f) / O).floor(),
            ((y + (ty - y) * f) / O).floor(),
        );
        if x < 0. || y < 0. {
            return false;
        }
        map["ground"]
            .as_array()
            .and_then(|r| r.get(y as usize))
            .and_then(Value::as_str)
            .and_then(|r| r.as_bytes().get(x as usize))
            .is_some_and(|c| map["legend"][(*c as char).to_string()]["block"] != true)
    })
}
fn move_clear(state: &AppState, room: &MapRoom, m: &mut Value, x: f64, y: f64, distance: f64) {
    let (dx, dy) = (x - n(m, "x"), y - n(m, "y"));
    let len = dx.hypot(dy);
    if len <= 0.001 || distance <= 0. {
        m["state"] = json!("idle");
        return;
    }
    let step = distance.min(len);
    let (tx, ty) = (n(m, "x") + dx / len * step, n(m, "y") + dy / len * step);
    if clear_step(state, room, n(m, "x"), n(m, "y"), tx, ty) {
        move_towards(m, x, y, distance);
    } else {
        m["state"] = json!("idle");
    }
}

fn hurts_player(
    state: &AppState,
    room: &mut MapRoom,
    s: &mut Value,
    attacker: &str,
    target: &str,
    amount: f64,
    now: i64,
) {
    // The wrapper's `incoming` hook runs inside the canonical damage helper.
    damage_player_with_passives(state, room, attacker, target, amount, now, false);
    let _ = s; // Wrapper owns death counters, native respawn and buff clearing.
}

fn fight(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: f64) {
    let snapshot = targets(room, s, now);
    let count = rows(s).len();
    for i in 0..count {
        if s["done"] == true {
            break;
        }
        let mut m = s["mobs"][i].clone();
        if !alive(&m, now) || kind(&m) == "nha" {
            continue;
        }
        let eid = m["id"].as_str().unwrap_or("").to_owned();
        if room.enemies.get(&eid).is_some_and(|e| e.stun_t > 0.) {
            s["mobs"][i]["state"] = json!("idle");
            s["mobs"][i]["attackAt"] = json!(0);
            continue;
        }
        let r = rule(kind(&m));
        let t = side(&m);
        let neutral = t < 0;
        let wanted = m["aggro"].as_str().unwrap_or("");
        let mut options: Vec<_> = snapshot
            .iter()
            .filter(|v| {
                if v.id == eid || v.side == t {
                    return false;
                }
                if neutral {
                    return v.player
                        && v.id == wanted
                        && (v.x - n(&m, "spawnX")).hypot(v.y - n(&m, "spawnY")) <= 320.;
                }
                if v.side < 0 {
                    return false;
                }
                let d = (v.x - n(&m, "x")).hypot(v.y - n(&m, "y"));
                if d > if kind(&m) == "tru" { r.range } else { 260. } {
                    return false;
                }
                if !v.player {
                    if let Some(unit) = rows(s).iter().find(|u| u["id"] == v.id) {
                        if !alive(unit, now) || protected(s, unit) {
                            return false;
                        }
                    }
                }
                true
            })
            .cloned()
            .collect();
        options.sort_by(|a, b| {
            let rank = |v: &Target| {
                if kind(&m) == "tru" {
                    if v.minion {
                        0
                    } else if v.player {
                        1
                    } else {
                        2
                    }
                } else if v.minion {
                    0
                } else if v.player {
                    1
                } else {
                    2
                }
            };
            rank(a).cmp(&rank(b)).then_with(|| {
                (a.x - n(&m, "x"))
                    .hypot(a.y - n(&m, "y"))
                    .total_cmp(&(b.x - n(&m, "x")).hypot(b.y - n(&m, "y")))
            })
        });
        let control = crate::systems::combat::enemy_controls::motion(
            room,
            &eid,
            n(&m, "x"),
            n(&m, "y"),
            r.speed,
            n(&m, "spawnX"),
            n(&m, "spawnY"),
            options.first().filter(|t| t.player).map(|t| (t.x, t.y)),
            now,
            dt,
        );
        if control.suppress_attacks {
            m["state"] = json!("idle");
            m["attackAt"] = json!(0);
            m["focusHits"] = json!(0);
            if let Some((x, y)) = control.forced.filter(|_| !control.rooted) {
                move_clear(state, room, &mut m, x, y, control.step);
                if minion(&m) {
                    let lane = ms(&m, "lane").clamp(0, 2) as usize;
                    m["f"] = json!(lane_fraction(state, lane, n(&m, "x"), n(&m, "y")));
                }
            }
            s["mobs"][i] = m;
            continue;
        }
        if let Some(target) = options.first() {
            let distance = (target.x - n(&m, "x")).hypot(target.y - n(&m, "y"));
            if distance <= r.range + if target.building { 24. } else { 12. } {
                m["state"] = json!("attack");
                if now >= ms(&m, "nextAttack") {
                    m["nextAttack"] = json!(now + r.cadence);
                    m["attackAt"] = json!(now);
                    if target.player {
                        if let Some(p) = room.players.get(&target.id) {
                            let mut pct = r.player;
                            if kind(&m) == "tru" {
                                let repeat = if m["focus"] == target.id {
                                    ms(&m, "focusHits") + 1
                                } else {
                                    0
                                };
                                m["focus"] = json!(target.id);
                                m["focusHits"] = json!(repeat);
                                pct = if ms(&m, "tier") == 4 {
                                    (0.10 + 0.05 * repeat as f64).min(0.45)
                                } else {
                                    (0.08 + 0.04 * repeat as f64).min(0.4)
                                };
                            }
                            let damage = p.hp_max * pct;
                            s["mobs"][i] = m.clone();
                            hurts_player(state, room, s, &eid, &target.id, damage, now);
                        }
                    } else if let Some(j) = rows(s).iter().position(|v| v["id"] == target.id) {
                        m["focusHits"] = json!(0);
                        m["focus"] = json!(target.id);
                        let empowered = m["empowered"] == true;
                        hurt_unit(
                            state,
                            room,
                            s,
                            j,
                            &eid,
                            t,
                            r.damage * power(s) * if empowered { 1.35 } else { 1. },
                            now,
                        );
                    }
                }
            } else if r.speed > 0. && !control.rooted {
                move_clear(state, room, &mut m, target.x, target.y, control.step);
                if minion(&m) {
                    let lane = ms(&m, "lane").clamp(0, 2) as usize;
                    m["f"] = json!(lane_fraction(state, lane, n(&m, "x"), n(&m, "y")));
                }
            } else {
                m["state"] = json!("idle");
            }
        } else if minion(&m) && !control.rooted {
            let lane = ms(&m, "lane").clamp(0, 2) as usize;
            let (_, _, length) = lane_point(state, lane, 0.);
            let current = lane_fraction(state, lane, n(&m, "x"), n(&m, "y"));
            let f =
                (current + (if t == 0 { 1. } else { -1. }) * control.step / length).clamp(0., 1.);
            let (x, y, _) = lane_point(state, lane, f);
            move_clear(state, room, &mut m, x, y, control.step);
            m["f"] = json!(lane_fraction(state, lane, n(&m, "x"), n(&m, "y")));
        } else if neutral && !control.rooted {
            m["aggro"] = json!("");
            move_clear(
                state,
                room,
                &mut m,
                n(&s["mobs"][i], "spawnX"),
                n(&s["mobs"][i], "spawnY"),
                control.step,
            );
            if (n(&m, "x") - n(&m, "spawnX")).hypot(n(&m, "y") - n(&m, "spawnY")) < 3.
                && now.saturating_sub(ms(&m, "lastHit")) > 8000
            {
                m["hp"] = m["max"].clone();
                m["state"] = json!("idle");
            }
        } else {
            m["state"] = json!("idle");
            m["focusHits"] = json!(0);
        }
        // Do not overwrite a unit killed as the target of an earlier attack.
        if s["mobs"][i]["dead"] != true {
            s["mobs"][i] = m;
        }
    }
}

fn regeneration(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: f64) {
    let fountain_due =
        now.saturating_sub(ms(&s["battle"], "fountainAt")) >= clock(state, "SUOI_NHIP_MS", 500);
    if fountain_due {
        s["battle"]["fountainAt"] = json!(now);
    }
    let ids: Vec<_> = s["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r["id"].as_str().map(String::from))
        .collect();
    for id in ids {
        let Some(t) = team(s, &id) else { continue };
        let Some(i) = roster(s, &id) else { continue };
        let blue = buff(s, &id, "lam", now);
        let baron = s["battle"]["baron"]["den"][t as usize]
            .as_i64()
            .unwrap_or(0)
            > now;
        let pending = n(&s["roster"][i], "healPending");
        s["roster"][i]["healPending"] = json!(0);
        let was_inside = s["roster"][i]["insideFountain"] == true;
        let Some(p) = room.players.get_mut(&id) else {
            continue;
        };
        if p.downed || !active_member(s, &id) {
            continue;
        }
        let own = &public(state, "SUOI")[t as usize];
        let enemy = &public(state, "SUOI")[(1 - t) as usize];
        let radius = public(state, "SUOI_R").as_f64().unwrap_or(4.6) * O;
        let inside = (p.x - n(own, "x") * O).hypot(p.y - n(own, "y") * O) <= radius;
        let hostile = (p.x - n(enemy, "x") * O).hypot(p.y - n(enemy, "y") * O) <= radius;
        s["roster"][i]["insideFountain"] = json!(inside);
        let heal = (if blue { 0.02 } else { 0. } + if baron { 0.01 } else { 0. }) * dt
            + if inside && fountain_due { 0.12 } else { 0. }
            + pending;
        if heal > 0. {
            p.hp = (p.hp + p.hp_max * heal).min(p.hp_max);
            if inside && fountain_due {
                p.mp = (p.mp + p.mp_max * 0.12).min(p.mp_max);
                p.sp = (p.sp + p.sp_max * 0.12).min(p.sp_max);
                p.bp = (p.bp + p.bp_max * 0.12).min(p.bp_max);
            }
            send_to_player(
                p,
                &json!({"op":"you","hp":p.hp,"bp":p.bp,"mp":p.mp,"sp":p.sp}),
            );
        }
        if inside || was_inside {
            p.invuln_until_ms = p
                .invuln_until_ms
                .max(now + clock(state, "KHIEN_RA_SUOI_MS", 2000));
        }
        if hostile && fountain_due {
            let damage = p.hp_max * 0.35;
            hurts_player(state, room, s, "tamlo.fountain", &id, damage, now);
        }
    }
}

/// Must be called in the wrapper's CombatDraft, which atomically journals the
/// resulting shared battlefield, player HP and packets before publication.
pub(super) fn tick(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    initialize(state, s, now);
    if s["done"] == true || now < ms(s, "readyAt") || s["phase"] != "battle" {
        sync_room(state, room, s);
        return;
    }
    let last = ms(&s["battle"], "lastTick");
    if now <= last {
        return;
    }
    let dt = now.saturating_sub(last).min(1000) as f64 / 1000.;
    s["battle"]["lastTick"] = json!(now);
    if let Some(mobs) = s["mobs"].as_array_mut() {
        mobs.retain(|m| {
            !minion(m) || m["dead"] != true || now.saturating_sub(ms(m, "deadAt")) < 10_000
        });
    }
    if now >= ms(&s["battle"], "nextWave") {
        spawn_wave(state, s, now);
    }
    objective_spawns(state, s, now);
    let baron = s["battle"]["baron"]["den"].clone();
    for m in s["mobs"].as_array_mut().unwrap() {
        m["active"] = json!(ms(m, "spawnAt") <= now);
        if minion(m) {
            let empowered = baron[side(m).max(0) as usize].as_i64().unwrap_or(0) > now;
            if (m["empowered"] == true) != empowered {
                let new_max = n(m, "baseMax") * if empowered { 1.35 } else { 1. };
                m["hp"] = json!((n(m, "hp") / n(m, "max").max(1.) * new_max).max(0.));
                m["max"] = json!(new_max);
                m["empowered"] = json!(empowered);
            }
        }
    }
    fight(state, room, s, now, dt);
    regeneration(state, room, s, now, dt);
    if now >= ms(s, "battleEnd") && s["done"] != true {
        let tower = |t: usize| s["battle"]["destroyed"][t].as_u64().unwrap_or(0);
        let kills = |t: usize| {
            s["roster"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|r| side(r) == t as i64)
                .map(|r| ms(r, "kills"))
                .sum::<i64>()
        };
        let nexus = |t: i64| {
            rows(s)
                .iter()
                .find(|m| kind(m) == "nha" && side(m) == t)
                .map(|m| n(m, "hp") / n(m, "max").max(1.))
                .unwrap_or(0.)
        };
        let winner = if tower(0) != tower(1) {
            if tower(0) > tower(1) {
                0
            } else {
                1
            }
        } else if kills(0) != kills(1) {
            if kills(0) > kills(1) {
                0
            } else {
                1
            }
        } else if (nexus(0) - nexus(1)).abs() > 0.02 {
            if nexus(0) > nexus(1) {
                0
            } else {
                1
            }
        } else {
            -1
        };
        s["winner"] = json!(winner);
        s["done"] = json!(true);
        s["phase"] = json!("result");
        s["reason"] = json!("het_gio");
        s["finishedAt"] = json!(now);
    }
    sync_room(state, room, s);
}

pub(super) fn enemy_metadata(s: &Value, enemy: &str) -> Value {
    rows(s)
        .iter()
        .find(|m| m["id"] == enemy)
        .map(
            |m| json!({"tm":side(m),"tg2":m["tier"],"kh":protected(s,m),"cl":m["empowered"]==true}),
        )
        .unwrap_or(Value::Null)
}

pub(super) fn visible(
    state: &AppState,
    room: &MapRoom,
    s: &Value,
    observer: &str,
    enemy: &str,
) -> bool {
    let Some(p) = room.players.get(observer) else {
        return false;
    };
    if p.save["svActivity"]["spectator"] == true && p.save["svActivity"]["id"] == s["id"] {
        return true;
    }
    if p.save["svActivity"]["id"] != s["id"]
        || p.save["svActivity"]["active"] != true
        || roster(s, observer).is_some_and(|i| s["roster"][i]["abandoned"] == true)
    {
        return false;
    }
    let Some(t) = team(s, observer) else {
        return false;
    };
    let Some(target) = rows(s).iter().find(|m| m["id"] == enemy) else {
        return false;
    };
    if side(target) == t {
        return true;
    }
    let (x, y) = (n(target, "x"), n(target, "y"));
    room.players
        .values()
        .filter(|p| !p.downed && active_member(s, &p.id) && team(s, &p.id) == Some(t))
        .any(|p| (p.x - x).hypot(p.y - y) <= 240.)
        || rows(s)
            .iter()
            .filter(|m| side(m) == t && alive(m, ms(&s["battle"], "lastTick")))
            .any(|m| {
                let key = if structure(m) { kind(m) } else { "linh" };
                let r = public(state, "TAM_NHIN")[key].as_f64().unwrap_or(190.);
                (n(m, "x") - x).hypot(n(m, "y") - y) <= r
            })
}

fn emit_visible(state: &AppState, room: &MapRoom, s: &Value, enemy: &str, packet: &Value) {
    for player in room.players.values() {
        if visible(state, room, s, &player.id, enemy) {
            send_to_player(player, packet);
        }
    }
}

pub(super) fn sync_room(state: &AppState, room: &mut MapRoom, s: &Value) {
    let prefix = format!("act:{}:tl:", s["id"].as_str().unwrap_or(""));
    let ids: HashSet<_> = rows(s)
        .iter()
        .filter(|m| m["active"] == true || structure(m))
        .filter_map(|m| m["id"].as_str())
        .collect();
    room.enemies
        .retain(|id, _| !id.starts_with(&prefix) || ids.contains(id.as_str()));
    for m in rows(s)
        .iter()
        .filter(|m| m["active"] == true || structure(m))
    {
        let Some(id) = m["id"].as_str() else { continue };
        let dead = m["dead"] == true;
        if let Some(e) = room.enemies.get_mut(id) {
            e.x = n(m, "x");
            e.y = n(m, "y");
            e.hp = n(m, "hp");
            e.hp_max = n(m, "max");
            e.dead = dead;
            e.state = m["state"].as_str().unwrap_or("idle").into();
            e.dir = ms(m, "dir") as i32;
            e.aggressive = false;
            e.speed = 0.;
            e.range = 0.;
            e.aggro_target = None;
            e.respawn_at_ms = if dead { i64::MAX } else { 0 };
            continue;
        }
        let e = EnemyInstance {
            id: id.into(),
            enemy_type: m["kind"].as_str().unwrap_or("tl_linh_can").into(),
            name: public(state, "LOAI")[kind(m)]["ten"]
                .as_str()
                .unwrap_or("Tam Lộ")
                .into(),
            x: n(m, "x"),
            y: n(m, "y"),
            spawn_x: n(m, "spawnX"),
            spawn_y: n(m, "spawnY"),
            dir: ms(m, "dir") as i32,
            state: m["state"].as_str().unwrap_or("idle").into(),
            hp: n(m, "hp"),
            hp_max: n(m, "max"),
            atk: 0.,
            exp: 0,
            range: 0.,
            speed: 0.,
            aggressive: false,
            is_boss: matches!(kind(m), "rong" | "baron"),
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
            wander_pause: 86_400.,
            leash_range: 0.,
            hit_cooldown_ms: i64::MAX,
            respawn_sec: i64::MAX / 1000,
            wander_x: n(m, "x"),
            wander_y: n(m, "y"),
            next_wander_ms: i64::MAX,
        };
        let mut packet = e.to_snap_json();
        if let Some(obj) = packet.as_object_mut() {
            obj.extend(enemy_metadata(s, id).as_object().unwrap().clone());
        }
        emit_visible(state, room, s, id, &json!({"op":"spawn","e":packet}));
        room.enemies.insert(id.into(), e);
    }
}

#[cfg(test)]
#[path = "social_tam_lo_battle_tests.rs"]
mod tests;
