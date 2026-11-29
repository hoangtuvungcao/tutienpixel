//! Active public Độc Tu contracts. The catalog supplies costs, timings and
//! coefficients; clients supply an aim only. Absolute state survives reconnects
//! and is committed with the same combat draft as damage and native events.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const SAVE: &str = "svDocSkills";

#[derive(Default, Deserialize, Serialize)]
struct Runtime {
    #[serde(default)]
    ep: u32,
    #[serde(default)]
    map: String,
    #[serde(default)]
    khu: u32,
    #[serde(default)]
    pending: Vec<Value>,
    #[serde(default)]
    marks: Vec<Value>,
    #[serde(default)]
    cloud: Value,
    #[serde(default)]
    trail: Value,
    #[serde(default)]
    bug_groups: BTreeMap<String, Vec<String>>,
}

fn read(p: &OnlinePlayer) -> Runtime {
    serde_json::from_value(p.save[SAVE].clone()).unwrap_or_default()
}
fn context(room: &MapRoom, p: &OnlinePlayer, r: &Runtime) -> bool {
    r.ep == p.map_epoch
        && r.map == p.map_id
        && r.khu == p.khu
        && p.map_id == room.map_id
        && p.khu == room.khu
        && !p.downed
        && !crate::systems::tournament::is_spectator(p)
}
fn current(room: &MapRoom, p: &OnlinePlayer) -> Runtime {
    let r = read(p);
    if context(room, p, &r) {
        r
    } else {
        Runtime {
            ep: p.map_epoch,
            map: p.map_id.clone(),
            khu: p.khu,
            ..Runtime::default()
        }
    }
}
fn store(p: &mut OnlinePlayer, r: &Runtime) {
    if r.pending.is_empty()
        && r.marks.is_empty()
        && r.cloud.is_null()
        && r.trail.is_null()
        && r.bug_groups.is_empty()
    {
        if let Some(o) = p.save.as_object_mut() {
            o.remove(SAVE);
        }
    } else {
        p.save[SAVE] = serde_json::to_value(r).expect("DocTu skill runtime");
    }
}
fn queue(room: &mut MapRoom, owner: &str, fx: Value) {
    let Some(p) = room.players.get(owner) else {
        return;
    };
    let mut r = current(room, p);
    r.pending.push(fx);
    store(room.players.get_mut(owner).unwrap(), &r);
}
fn mark(room: &mut MapRoom, owner: &str, m: Value) {
    let Some(p) = room.players.get(owner) else {
        return;
    };
    let mut r = current(room, p);
    r.marks
        .retain(|old| !(old["kind"] == m["kind"] && old["target"] == m["target"]));
    r.marks.push(m);
    store(room.players.get_mut(owner).unwrap(), &r);
}
fn bug_visits(room: &MapRoom, owner: &str, f: &Value) -> Vec<String> {
    read(&room.players[owner])
        .bug_groups
        .get(f["group"].as_str().unwrap_or(""))
        .cloned()
        .unwrap_or_else(|| {
            f["visited"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
}
fn update_bug_visits(room: &mut MapRoom, owner: &str, f: &Value, visited: &[String]) {
    let mut r = current(room, &room.players[owner]);
    r.bug_groups.insert(
        f["group"].as_str().unwrap_or("").to_owned(),
        visited.to_vec(),
    );
    store(room.players.get_mut(owner).unwrap(), &r);
}
pub(super) fn consumed(room: &mut MapRoom, owner: &str, target: &str) {
    let Some(p) = room.players.get(owner) else {
        return;
    };
    let mut r = read(p);
    for m in &mut r.marks {
        if m["kind"] == "plague" && m["target"] == target {
            m["n"] = json!(0);
        }
    }
    store(room.players.get_mut(owner).unwrap(), &r);
}
pub(super) fn cleanse(room: &mut MapRoom, target: &str) {
    let ids: Vec<_> = room.players.keys().cloned().collect();
    for id in ids {
        let mut r = read(&room.players[&id]);
        r.marks
            .retain(|m| !(m["kind"] == "plague" && m["target"] == target));
        r.pending
            .retain(|f| !(f["kind"] == "bugs" && f["target"] == target));
        store(room.players.get_mut(&id).unwrap(), &r);
    }
}
fn pair(room: &MapRoom, target: &str) -> Value {
    json!([
        if room.players.contains_key(target) {
            "p"
        } else {
            "e"
        },
        target
    ])
}
fn fx(state: &AppState, room: &MapRoom, owner: &str, mut packet: Value, now: i64) {
    packet["op"] = json!("act");
    packet["id"] = json!(owner);
    for p in room.players.values() {
        if room.players.get(owner).is_some_and(|o| {
            crate::systems::social_activities::tam_ma_visible_to(state, room, &p.id, o, now)
        }) {
            let visible = |id: &str| {
                room.players
                    .get(id)
                    .map(|actor| {
                        crate::systems::social_activities::tam_ma_visible_to(
                            state, room, &p.id, actor, now,
                        )
                    })
                    .unwrap_or_else(|| {
                        room.enemies.get(id).is_some_and(|e| {
                            crate::systems::social_activities::enemy_visible(
                                state, room, &p.id, e, now,
                            )
                        })
                    })
            };
            if packet["o"].as_str().is_some_and(|id| !visible(id)) {
                continue;
            }
            if ["tu", "dau", "huy", "tan"].iter().any(|key| {
                packet[*key]
                    .as_array()
                    .and_then(|a| a.get(1))
                    .and_then(Value::as_str)
                    .is_some_and(|id| !visible(id))
            }) {
                continue;
            }
            let mut out = packet.clone();
            for key in ["den", "ds"] {
                if let Some(a) = out[key].as_array_mut() {
                    if a.first().is_some_and(Value::is_array) {
                        a.retain(|entry| entry[1].as_str().is_some_and(visible));
                    } else if a
                        .get(1)
                        .and_then(Value::as_str)
                        .is_some_and(|id| !visible(id))
                    {
                        out[key] = Value::Null;
                    }
                }
            }
            send_to_player(p, &out);
        }
    }
}
fn available(state: &AppState, room: &MapRoom, owner: &str, target: &str, now: i64) -> bool {
    target_position(room, target).is_some()
        && (room.enemies.contains_key(target) || can_pvp(state, room, owner, target, now))
        && if let Some(e) = room.enemies.get(target) {
            crate::systems::social_activities::enemy_visible(state, room, owner, e, now)
        } else {
            room.players.get(target).is_some_and(|p| {
                crate::systems::social_activities::tam_ma_visible_to(state, room, owner, p, now)
            })
        }
}
fn targets(
    state: &AppState,
    room: &MapRoom,
    owner: &str,
    x: f64,
    y: f64,
    r: f64,
    max: usize,
    now: i64,
) -> Vec<String> {
    targets_in_radius(state, room, owner, x, y, r, usize::MAX, now)
        .into_iter()
        .filter(|t| available(state, room, owner, t, now))
        .take(max)
        .collect()
}
fn seconds(v: &Value, k: &str) -> i64 {
    (number(v, k).max(0.0) * 1000.0) as i64
}
fn until(v: &Value) -> i64 {
    v["until"].as_i64().unwrap_or(0)
}
pub(super) fn waiting(room: &MapRoom, p: &OnlinePlayer, skill: &str, now: i64) -> bool {
    let r = read(p);
    context(room, p, &r)
        && r.pending
            .iter()
            .any(|f| f["kind"] == "wait" && f["skill"] == skill && until(f) > now)
}
fn inside(c: &Value, x: f64, y: f64) -> bool {
    (x - number(c, "x")).powi(2) + ((y - number(c, "y")) / 0.45).powi(2) <= number(c, "r").powi(2)
}
pub(super) fn target_visible(room: &MapRoom, observer: &str, target: &str, now: i64) -> bool {
    if observer == target {
        return true;
    }
    let (Some(p), Some(viewer)) = (room.players.get(target), room.players.get(observer)) else {
        return true;
    };
    let r = read(p);
    let c = &r.cloud;
    !(context(room, p, &r)
        && until(c) > now
        && c["reveal"].as_i64().unwrap_or(0) <= now
        && inside(c, p.x, p.y)
        && !inside(c, viewer.x, viewer.y))
}
pub(super) fn reveal(room: &mut MapRoom, owner: &str, now: i64) {
    let Some(p) = room.players.get(owner) else {
        return;
    };
    let mut r = current(room, p);
    if until(&r.cloud) > now {
        r.cloud["reveal"] = json!(now + 1500);
        store(room.players.get_mut(owner).unwrap(), &r);
    }
}
pub(crate) fn snapshots(state: &AppState, room: &MapRoom, observer: &str, now: i64) -> Vec<Value> {
    let mut out = Vec::new();
    for p in room.players.values() {
        let r = read(p);
        if !context(room, p, &r)
            || puppets::active_dao(state, p) != Some("doc")
            || !crate::systems::social_activities::tam_ma_visible_to(state, room, observer, p, now)
        {
            continue;
        }
        if until(&r.cloud) > now {
            out.push(json!({"op":"act","id":p.id,"k":"vung_dong","s":"van_doc_chuong_vu","x":r.cloud["x"],"y":r.cloud["y"],"r":r.cloud["r"],"t":(until(&r.cloud)-now)as f64/1000.0}));
        }
        for m in r
            .marks
            .iter()
            .chain(r.pending.iter().filter(|m| m["kind"] == "shatter"))
        {
            let target = m["target"].as_str().unwrap_or("");
            if !available(state, room, &p.id, target, now)
                || !room
                    .players
                    .get(target)
                    .map(|actor| {
                        crate::systems::social_activities::tam_ma_visible_to(
                            state, room, observer, actor, now,
                        )
                    })
                    .unwrap_or_else(|| {
                        room.enemies.get(target).is_some_and(|e| {
                            crate::systems::social_activities::enemy_visible(
                                state, room, observer, e, now,
                            )
                        })
                    })
            {
                continue;
            }
            if m["kind"] == "plague" && until(m) > now {
                out.push(json!({"op":"act","id":p.id,"k":"doc_lay","dau":pair(room,target),"s":(until(m)-now)as f64/1000.0}));
            }
            if m["kind"] == "shatter" && m["next"].as_i64().unwrap_or(0) > now {
                out.push(json!({"op":"act","id":p.id,"k":"doc_ngoc","o":target,"t":pair(room,target)[0],"v":(m["next"].as_i64().unwrap()-now)as f64/1000.0}));
            }
        }
    }
    out
}
pub(super) fn form_poison(state: &AppState, p: &OnlinePlayer, now: i64) -> u32 {
    if status_active(p, "form", now) {
        let id = p.save[COMBAT_STATUS]["form"]["id"].as_str().unwrap_or("");
        state.game_data["Skills_DEFS"][id]["docTang"]
            .as_u64()
            .unwrap_or(0)
            .min(10) as u32
    } else {
        0
    }
}
pub(super) fn retaliate(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    now: i64,
) {
    let (Some(p), Some(_)) = (room.players.get(target), target_position(room, attacker)) else {
        return;
    };
    if !status_active(p, "form", now) {
        return;
    }
    let id = p.save[COMBAT_STATUS]["form"]["id"].as_str().unwrap_or("");
    let n = state.game_data["Skills_DEFS"][id]["phanDoc"]
        .as_u64()
        .unwrap_or(0) as u32;
    let power = p.skill_power;
    if n > 0 {
        doc_stacks::attach(state, room, target, attacker, n, power, now);
    }
}
fn move_towards(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    tx: f64,
    ty: f64,
    max: f64,
    stop: f64,
) {
    let Some((x, y)) = target_position(room, id) else {
        return;
    };
    if room
        .players
        .get(id)
        .is_some_and(|p| status_active(p, "giuBong", AppState::now_ms()))
    {
        return;
    }
    let d = (tx - x).hypot(ty - y);
    let distance = (d - stop).max(0.0).min(max);
    if distance <= 0.0 {
        return;
    }
    let (mut nx, mut ny) = (x, y);
    for i in 1..=((distance / 4.0).ceil() as usize).max(1) {
        let step = (i as f64 * 4.0).min(distance);
        let (a, b) = (x + (tx - x) / d * step, y + (ty - y) / d * step);
        if point_blocked(state, &room.map_id, a, b, false)
            || crate::systems::formation::blocks_segment(room, x, y, a, b)
        {
            break;
        }
        nx = a;
        ny = b;
    }
    if let Some(p) = room.players.get_mut(id) {
        p.x = nx;
        p.y = ny;
        send_to_player(
            p,
            &json!({"op":"act","k":"day_lui","id":id,"x":nx,"y":ny,"ep":p.map_epoch}),
        );
    }
    if let Some(e) = room.enemies.get_mut(id) {
        e.x = nx;
        e.y = ny;
    }
}

/// Called only after the ordinary cast validator has spent resources in draft.
pub(super) fn begin(
    state: &AppState,
    room: &mut MapRoom,
    owner: &str,
    def: &Value,
    x: f64,
    y: f64,
    target: Option<&str>,
    power: f64,
    now: i64,
) -> bool {
    if def["dao"] != "doc" {
        return false;
    }
    let Some(p) = room.players.get(owner) else {
        return true;
    };
    let (px, py) = (p.x, p.y);
    let id = def["id"].as_str().unwrap_or("");
    if def["shape"] != "self" {
        reveal(room, owner, now);
    }
    let mut base = json!({"skill":id,"x":x,"y":y,"target":target,"targetEp":target.and_then(|t|room.players.get(t).map(|p|p.map_epoch)),"power":power,"next":now+seconds(def,"hitDelay")});
    // The concealment cloud starts at cast time. Other zones are created by
    // the delayed impact and keep their full lifetime from that moment.
    if def["vung"]["che"] == true {
        base["zoneUntil"] = json!(now + seconds(&def["vung"], "time"));
    }
    if def["bienHinh"].is_object() {
        let f = &def["bienHinh"];
        if let Some(p) = room.players.get_mut(owner) {
            if let Some(s) = p.save[COMBAT_STATUS].as_object_mut() {
                s.retain(|k, v| {
                    ![
                        "stun", "freeze", "root", "giuBong", "fear", "me", "ngu", "cam_an",
                        "poison",
                    ]
                    .contains(&k.as_str())
                        && !(k == "burn" && v["ma"] == true)
                });
            }
            put_status(
                p,
                "form",
                json!({"id":id,"until":now+seconds(f,"time"),"guard":p.bp_max*number(f,"giap"),"guardMax":p.bp_max*number(f,"giap"),"speed":number(f,"speed"),"minAttack":number(f,"minAttack")}),
                now,
            );
        }
        doc_stacks::cleanse(state, room, owner, now);
        room.combat_effects.retain(|_, f| {
            !(f["kind"] == "dot"
                && f["targetId"] == owner
                && (f["status"] == "poison" || (f["status"] == "burn" && f["ma"] == true)))
        });
        let shell = &def["thoatXac"];
        if let Some(p) = room.players.get(owner) {
            let (dx, dy) = match p.dir {
                1 => (-1.0, 0.0),
                2 => (1.0, 0.0),
                3 => (0.0, -1.0),
                _ => (0.0, 1.0),
            };
            move_towards(
                state,
                room,
                owner,
                px + dx * number(shell, "luot"),
                py + dy * number(shell, "luot"),
                number(shell, "luot"),
                0.0,
            );
        }
        queue(
            room,
            owner,
            json!({"kind":"shell","skill":id,"x":px,"y":py,"power":power,"next":now+seconds(shell,"xacGiay")}),
        );
    } else if def["cuongThe"].is_object() {
        let r = &def["cuongThe"];
        if let Some(p) = room.players.get_mut(owner) {
            put_status(
                p,
                "doc_vigor",
                json!({"until":now+seconds(r,"giay"),"speed":number(r,"toc"),"slowResist":number(r,"khangCham"),"heal":number(r,"hoi")}),
                now,
            );
        }
        let p = &room.players[owner];
        let mut r = current(room, p);
        r.trail = json!({"skill":id,"x":px,"y":py,"power":power,"until":now+seconds(&def["vetDoc"],"giay")});
        store(room.players.get_mut(owner).unwrap(), &r);
    } else {
        if def["vung"]["che"] == true {
            let mut r = current(room, &room.players[owner]);
            r.cloud = json!({"x":px,"y":py,"r":number(&def["vung"],"r"),"until":now+seconds(&def["vung"],"time"),"reveal":0});
            store(room.players.get_mut(owner).unwrap(), &r);
            base["x"] = json!(px);
            base["y"] = json!(py);
            fx(
                state,
                room,
                owner,
                json!({"k":"vung_dong","s":id,"x":px,"y":py,"r":number(&def["vung"],"r"),"t":number(&def["vung"],"time")}),
                now,
            );
        }
        if def["nhip"].is_array() {
            base["kind"] = json!("beats");
            base["index"] = json!(0);
            base["next"] = json!(now + (def["nhip"][0][0].as_f64().unwrap_or(0.0) * 1000.0) as i64);
            base["ox"] = json!(px);
            base["oy"] = json!(py);
        } else if def["bayTrung"].is_object() {
            base["kind"] = json!(if target.is_some() { "bugs" } else { "wait" });
            base["left"] = def["bayTrung"]["con"].clone();
            base["visited"] = json!(target.into_iter().collect::<Vec<_>>());
            base["group"] = json!(uuid::Uuid::new_v4().simple().to_string());
            update_bug_visits(
                room,
                owner,
                &base,
                &target.into_iter().map(str::to_owned).collect::<Vec<_>>(),
            );
            base["until"] = json!(now + seconds(def, "waitForTarget"));
            if target.is_none() {
                base["next"] = json!(now);
            }
        } else {
            base["kind"] = json!("impact");
        }
        if def["laoTucThi"] == true {
            if let Some(t) = target.and_then(|t| target_position(room, t)) {
                let d = (t.0 - px).hypot(t.1 - py).max(1.0);
                let (tx, ty) = (
                    t.0 + (t.0 - px) / d * number(def, "laoQua"),
                    t.1 + (t.1 - py) / d * number(def, "laoQua"),
                );
                move_towards(state, room, owner, tx, ty, (tx - px).hypot(ty - py), 0.0);
            }
        }
        if def["bongDoc"].is_object() {
            let r = &def["bongDoc"];
            let selected = targets(
                state,
                room,
                owner,
                x,
                y,
                number(r, "r"),
                r["ke"].as_u64().unwrap_or(3) as usize,
                now,
            );
            for t in &selected {
                apply_status_with_passives(
                    state,
                    room,
                    owner,
                    t,
                    &json!({"kind":"giuBong","time":number(r,"giu")}),
                    power,
                    now,
                );
            }
            base["locked"] = json!(selected);
            fx(
                state,
                room,
                owner,
                json!({"k":"doc_bong","ds":base["locked"].as_array().unwrap().iter().filter_map(Value::as_str).map(|t|pair(room,t)).collect::<Vec<_>>(),"s":number(r,"giu"),"x":x,"y":y}),
                now,
            );
        }
        queue(room, owner, base);
    }
    if let Some(p) = room.players.get(owner) {
        send_to_player(p, &json!({"op":"skill_res","s":id,"ok":1,"n":1}));
    }
    true
}

async fn strike(
    state: &Arc<AppState>,
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    def: &Value,
    power: f64,
    coef: f64,
    n: u32,
    now: i64,
) -> bool {
    if !available(state, room, owner, target, now) {
        return false;
    }
    let before = doc_stacks::owned(room, owner, target, now);
    if !hit_target(
        state,
        room,
        owner,
        target,
        (power * coef).round().max(1.0),
        &def["effect"],
        power,
        now,
    )
    .await
    {
        return false;
    }
    if def["kichNo"].is_object() {
        let (count, damage) = doc_stacks::consume(state, room, owner, target, now);
        let stun = if before >= def["kichNo"]["choangTu"].as_u64().unwrap_or(5) as u32 {
            number(&def["kichNo"], "choang")
        } else {
            0.0
        };
        if damage > 0.0 {
            hit_target(
                state,
                room,
                owner,
                target,
                damage.round(),
                &Value::Null,
                power,
                now,
            )
            .await;
        }
        if stun > 0.0 {
            apply_status_with_passives(
                state,
                room,
                owner,
                target,
                &json!({"kind":"stun","time":stun}),
                power,
                now,
            );
        }
        fx(
            state,
            room,
            owner,
            json!({"k":"doc_kich","o":target,"t":pair(room,target)[0],"n":count,"c":stun}),
            now,
        );
    }
    if target_position(room, target).is_none() {
        return true;
    }
    for key in ["docCham", "docDoc"] {
        let r = &def[key];
        if r.is_object() && (key != "docDoc" || before >= r["tu"].as_u64().unwrap_or(5) as u32) {
            apply_status_with_passives(
                state,
                room,
                owner,
                target,
                &json!({"kind":"slow","time":number(r,"time"),"mult":r[if key=="docDoc"{"slow"}else{"mult"}]}),
                power,
                now,
            );
        }
    }
    if def["keoChu"].is_object() {
        let can_pull = room
            .enemies
            .get(target)
            .is_none_or(|e| e.speed > 0.0 && !e.is_boss);
        if can_pull {
            let p = &room.players[owner];
            move_towards(
                state,
                room,
                target,
                p.x,
                p.y,
                number(&def["keoChu"], "px"),
                number(&def["keoChu"], "cach"),
            );
        }
    }
    if def["hoaNgoc"].is_object() {
        let r = &def["hoaNgoc"];
        mark(
            room,
            owner,
            json!({"kind":"crystal","target":target,"targetEp":room.players.get(target).map(|p|p.map_epoch),"until":now+seconds(r,"giay"),"power":power,"skill":def["id"]}),
        );
    }
    doc_stacks::attach(state, room, owner, target, n, power, now);
    if def["onDich"].is_object() {
        let r = &def["onDich"];
        let (hp, max) = health(room, target);
        mark(
            room,
            owner,
            json!({"kind":"plague","target":target,"targetEp":room.players.get(target).map(|p|p.map_epoch),"until":now+seconds(r,"giay"),"hp":hp,"max":max,"n":doc_stacks::owned(room,owner,target,now),"power":power,"skill":def["id"],"x":target_position(room,target).map(|p|p.0),"y":target_position(room,target).map(|p|p.1)}),
        );
        fx(
            state,
            room,
            owner,
            json!({"k":"doc_lay","dau":pair(room,target),"s":number(r,"giay")}),
            now,
        );
    }
    true
}
fn health(room: &MapRoom, target: &str) -> (f64, f64) {
    room.enemies
        .get(target)
        .map(|e| (e.hp, e.hp_max))
        .or_else(|| room.players.get(target).map(|p| (p.hp, p.hp_max)))
        .unwrap_or((0.0, 0.0))
}

pub(super) async fn tick(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    let mut owners: Vec<_> = room.players.keys().cloned().collect();
    owners.sort();
    for owner in owners {
        let p = &room.players[&owner];
        let mut r = read(p);
        if !context(room, p, &r) || puppets::active_dao(state, p) != Some("doc") {
            if let Some(o) = room.players.get_mut(&owner).unwrap().save.as_object_mut() {
                o.remove(SAVE);
            }
            continue;
        }
        if until(&r.cloud) <= now {
            r.cloud = Value::Null;
        }
        let active_groups: Vec<_> = r
            .pending
            .iter()
            .filter(|f| f["kind"] == "bugs" || f["kind"] == "wait")
            .filter_map(|f| f["group"].as_str().map(str::to_owned))
            .collect();
        r.bug_groups.retain(|id, _| active_groups.contains(id));
        if until(&r.trail) > now {
            let (x, y) = (p.x, p.y);
            let (lx, ly) = (number(&r.trail, "x"), number(&r.trail, "y"));
            let d = (x - lx).hypot(y - ly);
            let def = &state.game_data["Skills_DEFS"][r.trail["skill"].as_str().unwrap_or("")];
            let step = number(&def["vetDoc"], "step").max(1.0);
            if d >= step {
                for i in 1..=((d / step) as usize).min(8) {
                    let mut z = r.trail.clone();
                    z["kind"] = json!("trail");
                    z["x"] = json!(lx + (x - lx) / d * step * i as f64);
                    z["y"] = json!(ly + (y - ly) / d * step * i as f64);
                    z["until"] = json!(now + seconds(&def["vetDoc"], "life"));
                    z["next"] = json!(now + seconds(&def["vetDoc"], "nhip"));
                    r.pending.push(z);
                }
                r.trail["x"] = json!(x);
                r.trail["y"] = json!(y);
            }
        } else {
            r.trail = Value::Null;
        }
        let mut due = Vec::new();
        r.pending.retain(|fx| {
            if fx["next"].as_i64().unwrap_or(0) <= now {
                due.push(fx.clone());
                false
            } else {
                true
            }
        });
        let mut checks = Vec::new();
        std::mem::swap(&mut checks, &mut r.marks);
        store(room.players.get_mut(&owner).unwrap(), &r);
        for m in checks {
            tick_mark(state, room, &owner, m, now).await;
        }
        for f in due {
            tick_one(state, room, &owner, f, now).await;
        }
    }
}

async fn tick_mark(state: &Arc<AppState>, room: &mut MapRoom, owner: &str, mut m: Value, now: i64) {
    let target = m["target"].as_str().unwrap_or("").to_owned();
    let def = &state.game_data["Skills_DEFS"][m["skill"].as_str().unwrap_or("")];
    let power = number(&m, "power");
    if room
        .players
        .get(&target)
        .is_some_and(|p| m["targetEp"].as_u64() != Some(p.map_epoch as u64))
    {
        return;
    }
    if m["kind"] == "crystal" {
        if !available(state, room, owner, &target, now) {
            return;
        }
        if until(&m) <= now {
            fx(
                state,
                room,
                owner,
                json!({"k":"doc_vo","o":target,"t":pair(room,&target)[0],"tan":true}),
                now,
            );
            return;
        }
        if doc_stacks::owned(room, owner, &target, now) >= 10 {
            let r = &def["hoaNgoc"];
            apply_status_with_passives(
                state,
                room,
                owner,
                &target,
                &json!({"kind":"stun","time":number(r,"dinh")}),
                power,
                now,
            );
            m["kind"] = json!("shatter");
            m["next"] = json!(now + seconds(r, "dinh"));
            queue(room, owner, m);
            fx(
                state,
                room,
                owner,
                json!({"k":"doc_ngoc","o":target,"t":pair(room,&target)[0],"v":number(r,"dinh")}),
                now,
            );
        } else {
            mark(room, owner, m);
        }
    } else if m["kind"] == "plague" {
        let known_dead = room
            .enemies
            .get(&target)
            .is_some_and(|e| e.dead || e.hp <= 0.0)
            || room
                .players
                .get(&target)
                .is_some_and(|p| p.downed || p.hp <= 0.0);
        if room
            .players
            .get(&target)
            .is_some_and(crate::systems::tournament::is_spectator)
            || (!known_dead && !available(state, room, owner, &target, now))
        {
            return;
        }
        let n = doc_stacks::owned(room, owner, &target, now);
        m["n"] = json!(m["n"].as_u64().unwrap_or(0).max(n as u64));
        let (hp, max) = health(room, &target);
        if until(&m) <= now
            || hp <= 0.0
            || number(&m, "hp") - hp >= max * number(&def["onDich"], "nguong")
        {
            let (x, y) =
                target_position(room, &target).unwrap_or((number(&m, "x"), number(&m, "y")));
            let mut ds = targets(state, room, owner, x, y, 100.0, usize::MAX, now);
            ds.retain(|t| t != &target);
            ds.truncate(2);
            let amount = ((m["n"].as_u64().unwrap_or(0) as f64) * 0.5).ceil() as u32;
            for t in &ds {
                doc_stacks::attach(state, room, owner, t, amount, power, now);
            }
            fx(
                state,
                room,
                owner,
                json!({"k":"doc_lay","tu":pair(room,&target),"den":ds.iter().map(|t|pair(room,t)).collect::<Vec<_>>(),"x":x,"y":y}),
                now,
            );
        } else if available(state, room, owner, &target, now) {
            mark(room, owner, m);
        }
    }
}

async fn tick_one(state: &Arc<AppState>, room: &mut MapRoom, owner: &str, mut f: Value, now: i64) {
    let id = f["skill"].as_str().unwrap_or("").to_owned();
    let def = &state.game_data["Skills_DEFS"][&id];
    let kind = f["kind"].as_str().unwrap_or("").to_owned();
    let power = number(&f, "power");
    let (mut x, mut y) = (number(&f, "x"), number(&f, "y"));
    let target = f["target"].as_str().map(str::to_owned);
    let max = def["maxTargets"].as_u64().unwrap_or(1) as usize;
    if target
        .as_deref()
        .and_then(|t| room.players.get(t))
        .is_some_and(|p| f["targetEp"].as_u64() != Some(p.map_epoch as u64))
    {
        return;
    }
    if kind == "wait" {
        if until(&f) <= now {
            return;
        }
        let p = &room.players[owner];
        let t = targets(
            state,
            room,
            owner,
            p.x,
            p.y,
            number(def, "range"),
            usize::MAX,
            now,
        )
        .into_iter()
        .find(|t| client_target_visible(state, room, owner, t, now));
        if let Some(t) = t {
            f["kind"] = json!("bugs");
            f["target"] = json!(t);
            f["targetEp"] = json!(room.players.get(&t).map(|p| p.map_epoch));
            f["visited"] = json!([t]);
            update_bug_visits(
                room,
                owner,
                &f,
                &f["visited"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            );
            f["next"] = json!(now + seconds(def, "releaseDelay"));
        } else {
            f["next"] = json!(now + 100);
        }
        queue(room, owner, f);
        return;
    }
    if kind == "shatter" {
        let Some(t) = target else { return };
        let Some(pos) = target_position(room, &t) else {
            return;
        };
        let r = &def["hoaNgoc"];
        doc_stacks::consume(state, room, owner, &t, now);
        hit_target(
            state,
            room,
            owner,
            &t,
            (power * number(r, "coef")).round().max(1.0),
            &Value::Null,
            power,
            now,
        )
        .await;
        let mut ds = targets(
            state,
            room,
            owner,
            pos.0,
            pos.1,
            number(r, "r"),
            usize::MAX,
            now,
        );
        ds.retain(|id| id != &t);
        ds.truncate(r["ke"].as_u64().unwrap_or(3) as usize);
        for t in &ds {
            hit_target(
                state,
                room,
                owner,
                t,
                (power * number(r, "manh")).round().max(1.0),
                &Value::Null,
                power,
                now,
            )
            .await;
        }
        fx(
            state,
            room,
            owner,
            json!({"k":"doc_vo","o":t,"t":pair(room,&t)[0],"den":ds.iter().map(|t|pair(room,t)).collect::<Vec<_>>(),"x":pos.0,"y":pos.1}),
            now,
        );
        return;
    }
    if kind == "bugs" {
        let r = &def["bayTrung"];
        let mut left = f["left"].as_u64().unwrap_or(0);
        if left == 0 {
            return;
        }
        let mut visited = bug_visits(room, owner, &f);
        let t = target
            .filter(|t| available(state, room, owner, t, now))
            .or_else(|| {
                targets(state, room, owner, x, y, number(r, "r"), usize::MAX, now)
                    .into_iter()
                    .find(|t| !visited.contains(t))
            });
        let Some(t) = t else {
            fx(
                state,
                room,
                owner,
                json!({"k":"doc_bay","tan":true,"x":x,"y":y}),
                now,
            );
            return;
        };
        if !visited.contains(&t) {
            visited.push(t.clone());
            update_bug_visits(room, owner, &f, &visited);
            f["target"] = json!(t);
            f["targetEp"] = json!(room.players.get(&t).map(|p| p.map_epoch));
            f["visited"] = json!(visited);
            f["next"] = json!(now + seconds(r, "bay"));
            queue(room, owner, f);
            return;
        }
        let pos = target_position(room, &t).unwrap();
        strike(
            state,
            room,
            owner,
            &t,
            def,
            power,
            number(def, "coef"),
            def["docTang"].as_u64().unwrap_or(1) as u32,
            now,
        )
        .await;
        left -= 1;
        if left >= 2 && visited.len() < r["ke"].as_u64().unwrap_or(3) as usize {
            if let Some(other) = targets(
                state,
                room,
                owner,
                pos.0,
                pos.1,
                number(r, "r"),
                usize::MAX,
                now,
            )
            .into_iter()
            .find(|t| !visited.contains(t))
            {
                let share = left / 2;
                left -= share;
                visited.push(other.clone());
                update_bug_visits(room, owner, &f, &visited);
                let mut child = f.clone();
                child["target"] = json!(other);
                child["targetEp"] = json!(room.players.get(&other).map(|p| p.map_epoch));
                child["left"] = json!(share);
                child["visited"] = json!(visited);
                child["next"] = json!(now + seconds(r, "bay"));
                queue(room, owner, child);
                fx(
                    state,
                    room,
                    owner,
                    json!({"k":"doc_bay","tu":pair(room,&t),"den":pair(room,&other),"n":share,"c":left,"x":pos.0,"y":pos.1,"s":number(r,"bay")}),
                    now,
                );
            }
        }
        if left > 0 {
            f["target"] = json!(t);
            f["x"] = json!(pos.0);
            f["y"] = json!(pos.1);
            f["left"] = json!(left);
            f["visited"] = json!(visited);
            f["next"] = json!(now + seconds(r, "nhip"));
            queue(room, owner, f);
        }
        return;
    }
    if kind == "zone" || kind == "trail" || kind == "shell" {
        let r = if kind == "zone" {
            &def["vung"]
        } else if kind == "trail" {
            &def["vetDoc"]
        } else {
            &def["thoatXac"]["no"]
        };
        if kind != "shell" && until(&f) < now {
            return;
        }
        for t in targets(
            state,
            room,
            owner,
            x,
            y,
            number(r, "r"),
            r["ke"].as_u64().unwrap_or(max as u64) as usize,
            now,
        ) {
            if kind == "zone" {
                hit_target(
                    state,
                    room,
                    owner,
                    &t,
                    (power * number(r, "coef")).round().max(1.0),
                    &Value::Null,
                    power,
                    now,
                )
                .await;
            }
            doc_stacks::attach(
                state,
                room,
                owner,
                &t,
                r["doc"].as_u64().unwrap_or(1) as u32,
                power,
                now,
            );
            if number(r, "cham") > 0.0 {
                apply_status_with_passives(
                    state,
                    room,
                    owner,
                    &t,
                    &json!({"kind":"slow","time":number(r,"nhip").max(1.0),"mult":number(r,"cham")}),
                    power,
                    now,
                );
            }
        }
        if kind != "shell" && until(&f) > now {
            f["next"] = json!(now + seconds(r, "nhip").max(100));
            queue(room, owner, f);
        }
        return;
    }
    let mut chosen = if let Some(locked) = f["locked"].as_array() {
        locked
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    } else {
        if let Some(pos) = target.as_deref().and_then(|t| target_position(room, t)) {
            if def["shape"] != "aura" && (kind != "beats" || def["quat"].is_null()) {
                x = pos.0;
                y = pos.1;
            }
        }
        targets(state, room, owner, x, y, number(def, "blastR"), max, now)
    };
    if let Some(t) = &target {
        if !chosen.contains(t) && available(state, room, owner, t, now) {
            chosen.insert(0, t.clone());
            chosen.truncate(max);
        }
    }
    let mut coef = number(def, "coef");
    let mut n = def["docTang"].as_u64().unwrap_or(0) as u32;
    if kind == "beats" {
        let idx = f["index"].as_u64().unwrap_or(0) as usize;
        let Some(beats) = def["nhip"].as_array() else {
            return;
        };
        let Some(beat) = beats.get(idx) else { return };
        // Public bundles redact per-beat coefficients to zero. Preserve the
        // installed total balance and divide it across its actual beat count.
        let weight = beat[1].as_f64().unwrap_or(0.0);
        coef *= if weight > 0.0 {
            weight
        } else {
            1.0 / beats.len().max(1) as f64
        };
        if beat[2] == true {
            n = def["docChinh"].as_u64().unwrap_or(n as u64) as u32;
        }
        if def["quat"].is_object() {
            let (ox, oy) = (number(&f, "ox"), number(&f, "oy"));
            let (dx, dy) = (x - ox, y - oy);
            let len = dx.hypot(dy).max(1.0);
            let min = (number(&def["quat"], "goc") * std::f64::consts::PI / 360.0).cos();
            chosen = targets(
                state,
                room,
                owner,
                ox,
                oy,
                number(def, "blastR"),
                usize::MAX,
                now,
            )
            .into_iter()
            .filter(|t| {
                let (tx, ty) = target_position(room, t).unwrap();
                let d = (tx - ox).hypot(ty - oy);
                d <= 24.0
                    || ((tx - ox) * dx + (ty - oy) * dy) / (len * d) >= min
                    || target.as_deref() == Some(t)
            })
            .take(max)
            .collect();
        }
        if idx + 1 < beats.len() {
            f["index"] = json!(idx + 1);
            let gap = (beats[idx + 1][0].as_f64().unwrap_or(0.0) - beat[0].as_f64().unwrap_or(0.0))
                .max(0.1);
            f["next"] = json!(now + (gap * 1000.0) as i64);
            queue(room, owner, f.clone());
        }
    }
    if def["bongDoc"].is_object() {
        coef *= 1.0
            + (def["bongDoc"]["ke"].as_u64().unwrap_or(3) as usize).saturating_sub(chosen.len())
                as f64
                * number(&def["bongDoc"], "don");
    }
    for t in chosen {
        strike(state, room, owner, &t, def, power, coef, n, now).await;
    }
    if kind == "impact" && def["vung"].is_object() {
        let r = &def["vung"];
        queue(
            room,
            owner,
            json!({"kind":"zone","skill":id,"x":x,"y":y,"power":power,"until":f["zoneUntil"].as_i64().unwrap_or(now+seconds(r,"time")),"next":now+seconds(r,"nhip")}),
        );
    }
}

#[cfg(test)]
#[path = "doc_skills_tests.rs"]
mod tests;
