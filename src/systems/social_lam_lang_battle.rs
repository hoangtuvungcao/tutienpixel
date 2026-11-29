//! Authoritative public Lãm Làng battlefield. Public geometry, thresholds and
//! warnings are retained. Values hidden by `so_kin` use the explicit local
//! balance stored with the run; they are not presented as recovered secrets.
use crate::state::{AppState, EnemyInstance, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    broadcast_room, damage_player_with_passives, put_status, send_to_player, status_packet,
};
use serde_json::{json, Value};
use std::collections::HashSet;

const SAVE: &str = "svActivity";
const VERSION: u32 = 1;
const MAX_UNITS: usize = 160;
fn n(v: &Value, k: &str) -> f64 {
    v[k].as_f64().filter(|x| x.is_finite()).unwrap_or(0.)
}
fn at(v: &Value, k: &str) -> i64 {
    v[k].as_i64().unwrap_or(0)
}
fn rows(s: &Value) -> &[Value] {
    s["mobs"].as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn rules<'a>(state: &'a AppState) -> &'a Value {
    &state.world_data["LamLang"]
}
fn number(state: &AppState, key: &str, default: f64) -> f64 {
    rules(state)[key]
        .as_f64()
        .filter(|x| x.is_finite())
        .unwrap_or(default)
}
fn nested(state: &AppState, key: &str, field: &str, default: f64) -> f64 {
    rules(state)[key][field]
        .as_f64()
        .filter(|x| x.is_finite())
        .unwrap_or(default)
}
fn map(state: &AppState) -> &Value {
    &state.world_data["MapData"]["LAM_LANG"]
}
fn clear_step(state: &AppState, room: &MapRoom, x: f64, y: f64, tx: f64, ty: f64) -> bool {
    if ![x, y, tx, ty].iter().all(|v| v.is_finite())
        || crate::systems::formation::blocks_segment(room, x, y, tx, ty)
    {
        return false;
    }
    let count = ((tx - x).hypot(ty - y) / 8.).ceil().clamp(1., 128.) as usize;
    (1..=count).all(|i| {
        let f = i as f64 / count as f64;
        let (x, y) = (
            ((x + (tx - x) * f) / 32.).floor(),
            ((y + (ty - y) * f) / 32.).floor(),
        );
        if x < 0. || y < 0. {
            return false;
        }
        map(state)["ground"]
            .as_array()
            .and_then(|r| r.get(y as usize))
            .and_then(Value::as_str)
            .and_then(|r| r.as_bytes().get(x as usize))
            .is_some_and(|c| map(state)["legend"][(*c as char).to_string()]["block"] != true)
    })
}
fn members(s: &Value) -> &[Value] {
    s["members"].as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn member<'a>(s: &'a Value, id: &str) -> Option<&'a Value> {
    members(s).iter().find(|m| m["id"] == id)
}
fn oath<'a>(s: &'a Value, id: &str) -> &'a str {
    member(s, id)
        .and_then(|m| m["oath"].as_str())
        .filter(|x| matches!(*x, "kiem" | "xuan" | "menh"))
        .unwrap_or("kiem")
}
fn valid(p: &OnlinePlayer, s: &Value) -> bool {
    p.id == p.user_id
        && p.map_id == "lam_lang"
        && p.khu as u64 == s["khu"].as_u64().unwrap_or(0)
        && p.save[SAVE]["id"] == s["id"]
        && p.save[SAVE]["active"] == true
        && p.save[SAVE]["spectator"] != true
        && member(s, &p.id).is_some_and(|m| m["abandoned"] != true)
}
fn living(p: &OnlinePlayer, s: &Value) -> bool {
    valid(p, s) && !p.downed && p.hp.is_finite() && p.hp > 0.
}
fn players(room: &MapRoom, s: &Value) -> Vec<String> {
    let mut ids: Vec<_> = room
        .players
        .values()
        .filter(|p| living(p, s))
        .map(|p| p.id.clone())
        .collect();
    ids.sort();
    ids
}
fn is_alive(m: &Value) -> bool {
    m["dead"] != true && n(m, "hp") > 0.
}
fn boss(s: &Value) -> Option<usize> {
    rows(s).iter().position(|m| m["id"] == "ll_ta_soai")
}
fn scale(s: &Value) -> f64 {
    (members(s).len().max(3) as f64 / 8.).clamp(0.375, 1.875)
}
fn sid(s: &Value, suffix: &str) -> String {
    format!("act:{}:ll:{suffix}", s["id"].as_str().unwrap_or(""))
}
fn inside(p: &OnlinePlayer, x: f64, y: f64, r: f64) -> bool {
    (p.x - x).powi(2) + (2. * (p.y - y)).powi(2) <= r * r
}
fn fate(s: &mut Value, amount: f64) {
    s["menh"] = json!((s["menh"].as_f64().unwrap_or(100.) + amount).clamp(0., 100.));
    if n(s, "menh") <= 0. {
        finish(s, false, "tong_menh");
    }
}
fn finish(s: &mut Value, won: bool, reason: &str) {
    s["done"] = json!(true);
    s["won"] = json!(won);
    s["phase"] = json!("xong");
    s["reason"] = json!(reason);
}
fn event(room: &MapRoom, mut packet: Value) {
    packet["op"] = json!("act");
    packet["id"] = packet.get("id").cloned().unwrap_or(json!("ll_ta_soai"));
    broadcast_room(room, &packet);
}
fn banner(room: &MapRoom, text: &str) {
    broadcast_room(room, &json!({"op":"lamlang","k":"banner","text":text}));
}
fn vitals(p: &OnlinePlayer) {
    send_to_player(
        p,
        &json!({"op":"you","hp":p.hp,"mp":p.mp,"sp":p.sp,"bp":p.bp}),
    );
}
fn heal(room: &mut MapRoom, id: &str, ratio: f64) {
    if let Some(p) = room.players.get_mut(id) {
        if !p.downed {
            p.hp = (p.hp + p.hp_max * ratio).min(p.hp_max);
            vitals(p);
        }
    }
}
fn hurt(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    by: &str,
    amount: f64,
    now: i64,
    root: f64,
) -> f64 {
    let dealt = damage_player_with_passives(state, room, by, id, amount, now, false);
    if dealt > 0. && root > 0. {
        if let Some(p) = room.players.get_mut(id) {
            put_status(p, "stun", json!({"until":now+(root*1000.)as i64}), now);
            send_to_player(p, &status_packet(p, now));
        }
    }
    dealt
}
fn add_unit(
    state: &AppState,
    s: &Value,
    id: &str,
    ty: &str,
    x: f64,
    y: f64,
    hp: f64,
    now: i64,
) -> Value {
    let name = state.world_data["ENEMY_DEFS"][ty]["name"]
        .as_str()
        .unwrap_or(ty);
    json!({"id":id,"kind":ty,"name":name,"x":x,"y":y,"spawnX":x,"spawnY":y,"hp":hp,"max":hp,"dead":false,"state":"idle","activeAt":now,"nextAttack":now,"boss":id=="ll_ta_soai","static":ty=="ta_mach_tru"||ty=="ll_quy_phien","atk":44.*scale(s)})
}
fn append(
    state: &AppState,
    s: &mut Value,
    id: &str,
    ty: &str,
    x: f64,
    y: f64,
    hp: f64,
    now: i64,
    until: i64,
) {
    if rows(s).len() >= MAX_UNITS {
        return;
    }
    let mut m = add_unit(state, s, id, ty, x, y, hp, now);
    m["until"] = json!(until);
    s["mobs"].as_array_mut().unwrap().push(m);
}

pub(super) fn initialize(state: &AppState, s: &mut Value, now: i64) {
    if s["llBattle"]["version"] == VERSION {
        return;
    }
    let start = at(s, "start").max(1);
    let gather = s["gatherEnd"].as_i64().unwrap_or(start + 60_000);
    let groups = &map(state)["lamLangQuai"];
    let mut mobs = Vec::new();
    let mut objectives = Vec::new();
    for group in ["lao_1", "lao_2", "lao_3", "tru_1", "tru_2"] {
        for q in groups[group].as_array().into_iter().flatten() {
            let id = q["id"].as_str().unwrap_or("");
            let ty = q["type"].as_str().unwrap_or("lam_lang_ta_tu");
            let hp = if ty == "ta_mach_tru" { 12_000. } else { 2400. } * scale(s);
            let mut m = add_unit(
                state,
                s,
                id,
                ty,
                (n(q, "tx") + 0.5) * 32.,
                (n(q, "ty") + 1.) * 32. - 2.,
                hp,
                gather,
            );
            m["group"] = json!(group);
            mobs.push(m);
        }
    }
    // The authoritative catalog contains the same objects used by the client.
    for (i, cage) in rules(state)["LAO"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let id = cage["id"].as_str().unwrap_or("");
        let prop = map(state)["props"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| p["id"] == id);
        let (tx, ty) = prop
            .map(|p| (n(p, "tx"), n(p, "ty")))
            .unwrap_or(([47., 50., 46.][i.min(2)], [17., 25., 33.][i.min(2)]));
        let group = cage["nhom"].as_str().unwrap_or("");
        let guards: Vec<_> = mobs
            .iter()
            .filter(|m| m["group"] == group)
            .map(|m| m["id"].clone())
            .collect();
        objectives.push(json!({"id":id,"x":(tx+0.5)*32.,"y":(ty+1.)*32.-2.,"guards":guards,"done":false,"dead":false,"tt":"giam","channel":2000,"sacrificeAt":start+cage["huyetTeMs"].as_i64().unwrap_or(150_000),"het":start+cage["huyetTeMs"].as_i64().unwrap_or(150_000)}));
    }
    s["mobs"] = json!(mobs);
    s["objectives"] = json!(objectives);
    if !s["menh"].is_number() {
        s["menh"] = json!(100);
    }
    let mut runtime = json!({"version":VERSION,"lastTick":now,"scale":scale(s),"gatherEnd":gather,"nextTaTran":gather+60_000,"pending":[],"mechanic":null,"an":[],"xich":null,"marks":0,"serial":0,"nextExtreme":0,"bossSpawnAt":s["bossAt"].as_i64().unwrap_or(start+420_000),"bossAnnounced":false,"armor":0.,"resist":0.,"weakUntil":0,"stunUntil":0});
    runtime["balance"] = json!({"source":"Public LamLang geometry, health scaling, warning times, shared mechanics and oaths; explicit local replacements for unpublished so_kin values","guardHp":2400,"pillarHp":12000,"guardSpeed":65,"guardAttackMs":1600,"guardPlayerPct":0.05,"bossPlayerPct":0.10,"bossAttackMs":1600,"damageCountFactor":0.35,"taTranPct":0.20,"shadowLifeMs":45000,"shadowHealPct":0.01,"shadowResistance":0.04,"maxResistance":0.60,"extremeHp":0.25,"extremeSummonMs":20000});
    s["llBattle"] = runtime;
}

fn pillar_count(s: &Value) -> usize {
    rows(s)
        .iter()
        .filter(|m| m["kind"] == "ta_mach_tru" && is_alive(m))
        .count()
}
fn lines(s: &Value) -> (bool, bool) {
    (
        s["objectives"]
            .as_array()
            .is_some_and(|a| a.iter().all(|o| o["done"] == true || o["dead"] == true)),
        pillar_count(s) == 0,
    )
}
fn armor(state: &AppState, s: &Value) -> f64 {
    rules(state)["GIAP"][pillar_count(s).min(2)]
        .as_f64()
        .unwrap_or([0., 0.5, 0.8][pillar_count(s).min(2)])
}
fn shadow_count(s: &Value) -> usize {
    rows(s)
        .iter()
        .filter(|m| m["shadow"] == true && is_alive(m))
        .count()
}
fn resistance(s: &Value) -> f64 {
    (shadow_count(s) as f64 * 0.04).min(0.60)
}
fn boss_heal(s: &mut Value, ratio: f64) {
    if let Some(i) = boss(s) {
        if is_alive(&s["mobs"][i]) {
            s["mobs"][i]["hp"] = json!((n(&s["mobs"][i], "hp") + n(&s["mobs"][i], "max") * ratio)
                .min(n(&s["mobs"][i], "max")));
        }
    }
}
fn queue(s: &mut Value, hazard: Value) {
    s["llBattle"]["pending"]
        .as_array_mut()
        .unwrap()
        .push(hazard);
}
fn queue_telegraph(s: &mut Value, room: &MapRoom, mut hazard: Value, packet: Value) {
    hazard["telegraph"] = packet.clone();
    queue(s, hazard);
    event(room, packet);
}
fn sequence(s: &mut Value) -> u64 {
    let i = s["llBattle"]["serial"].as_u64().unwrap_or(0) + 1;
    s["llBattle"]["serial"] = json!(i);
    i
}
fn next_id(s: &mut Value, prefix: &str) -> String {
    let sequence = sequence(s);
    sid(s, &format!("{prefix}-{sequence}"))
}
fn spawn_boss(state: &AppState, room: &MapRoom, s: &mut Value, now: i64) {
    let q = &map(state)["lamLangTeDan"];
    let x = (n(q, "tx") + 0.5) * 32.;
    let y = (n(q, "ty") + 1.) * 32. - 2.;
    append(
        state,
        s,
        "ll_ta_soai",
        "hoang_cuu_bao",
        x,
        y,
        number(state, "BOSS_MAU_CHUAN", 96_000.) * scale(s),
        now,
        0,
    );
    s["phase"] = json!("quyet_chien");
    s["llBattle"]["bossStartedAt"] = json!(now);
    s["llBattle"]["weapon"] = json!(
        [
            "bang_linh_kiem",
            "huyet_kiem",
            "bich_nguc_ta_dao",
            "hoa_kim_thuong"
        ][(at(s, "start").unsigned_abs() % 4) as usize]
    );
    for (key, first) in [
        ("quy_phien", 12000),
        ("ta_hoa", 8000),
        ("kim_kiem", 17000),
        ("phi_long", 23000),
        ("tu_anh", 29000),
        ("kim_cuong", 35000),
        ("khoi_loi", 40000),
        ("bi_tich", 45000),
        ("huyet_an", 18000),
        ("xich", 27000),
    ] {
        s["llBattle"][format!("next_{key}")] = json!(now + first);
    }
    banner(
        room,
        "Tà Soái Hoàng Cửu Bảo đã hiện! Hợp lực giữ Linh Mạch.",
    );
}

pub(super) fn rescue(
    state: &AppState,
    room: &mut MapRoom,
    s: &mut Value,
    player: &str,
    objective: &str,
    now: i64,
) -> Value {
    let Some(i) = s["objectives"]
        .as_array()
        .and_then(|a| a.iter().position(|o| o["id"] == objective))
    else {
        return json!({"ok":false,"why":"Không có lồng này."});
    };
    let o = &s["objectives"][i];
    if s["done"] == true || s["phase"] == "tap_hop" || now < at(s, "gatherEnd") {
        return json!({"ok":false,"why":"Chờ Song Tuyến bắt đầu."});
    }
    if o["done"] == true || o["dead"] == true || now >= at(o, "sacrificeAt") {
        return json!({"ok":false,"why":"Lồng này đã kết thúc."});
    }
    if !room
        .players
        .get(player)
        .is_some_and(|p| living(p, s) && (p.x - n(o, "x")).hypot(p.y - n(o, "y")) <= 72.)
    {
        return json!({"ok":false,"why":"Đứng sát lồng và còn sống mới cứu được."});
    }
    if o["guards"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|id| rows(s).iter().any(|m| m["id"] == *id && is_alive(m)))
    {
        return json!({"ok":false,"why":"Hạ hết Tà Tu canh lồng trước."});
    }
    s["objectives"][i]["done"] = json!(true);
    s["objectives"][i]["tt"] = json!("cuu");
    fate(s, nested(state, "MENH", "CUU_PHAM_DAN", 4.));
    if lines(s).0 && s["llBattle"]["cageBonus"] != true {
        s["llBattle"]["cageBonus"] = json!(true);
        fate(s, nested(state, "MENH", "XONG_CONG_DONG", 20.));
    }
    json!({"ok":true,"rescued":objective})
}

fn kill_unit(state: &AppState, room: &MapRoom, s: &mut Value, i: usize, attacker: &str, now: i64) {
    let m = s["mobs"][i].clone();
    s["mobs"][i]["dead"] = json!(true);
    s["mobs"][i]["hp"] = json!(0.);
    s["mobs"][i]["deadAt"] = json!(now);
    s["mobs"][i]["state"] = json!("dead");
    broadcast_room(
        room,
        &json!({"op":"kill","id":m["id"],"by":attacker,"exp":0}),
    );
    if m["id"] == "ll_ta_soai" {
        finish(s, true, "ta_soai");
    } else if m["kind"] == "ta_mach_tru" {
        fate(s, nested(state, "MENH", "PHA_TRU", 5.));
        s["llBattle"]["weakUntil"] = json!(now + number(state, "SUY_YEU_MS", 10000.) as i64);
    } else if m["shadow"] == true {
        fate(
            s,
            nested(state, "MENH", "DIET_BONG_TAN", 5.)
                + if oath(s, attacker) == "menh" { 3. } else { 0. },
        );
    }
}

/// All owned enemy ids are consumed, even rejected hits, so natural loot,
/// experience and ordinary quest deaths cannot be generated by this arena.
pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    s: &mut Value,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> bool {
    let Some(i) = rows(s).iter().position(|m| m["id"] == enemy) else {
        return false;
    };
    if s["done"] == true
        || s["phase"] == "tap_hop"
        || now < at(s, "gatherEnd")
        || now >= at(s, "end")
        || !damage.is_finite()
        || damage <= 0.
        || !is_alive(&s["mobs"][i])
    {
        return true;
    }
    let Some(p) = room.players.get(attacker).filter(|p| living(p, s)) else {
        return true;
    };
    if (p.x - n(&s["mobs"][i], "x")).hypot(p.y - n(&s["mobs"][i], "y")) > 900. {
        return true;
    }
    let is_boss = enemy == "ll_ta_soai";
    let mut dealt = damage
        * if oath(s, attacker) == "kiem" {
            1.15
        } else {
            1.
        };
    if is_boss {
        dealt *= 1. - armor(state, s);
        dealt *= 1. - resistance(s);
        if at(&s["llBattle"], "kimCuongUntil") > now {
            dealt *= 0.7;
        }
        if lines(s).1 {
            dealt *= 1. + number(state, "KET_GIOI_VO_THEM", 0.2);
        }
        if at(&s["llBattle"], "weakUntil") > now {
            dealt *= 1. + number(state, "SUY_YEU_THEM", 0.5);
        }
        if at(&s["llBattle"], "mechanicWeakUntil") > now {
            dealt *= 1. + number(state, "YEU_THEM", 0.35);
        }
    }
    dealt = dealt.min(n(&s["mobs"][i], "hp"));
    if dealt > 0. {
        crate::systems::combat::enemy_controls::wake_positive(room, enemy, now);
    }
    s["mobs"][i]["hp"] = json!((n(&s["mobs"][i], "hp") - dealt).max(0.));
    broadcast_room(
        room,
        &json!({"op":"hit","id":enemy,"by":attacker,"dmg":dealt.round()}),
    );
    if is_boss && s["llBattle"]["mechanic"]["kind"] == "pha_the" {
        let m = &mut s["llBattle"]["mechanic"];
        m["damage"] = json!(n(m, "damage") + dealt);
        event(
            room,
            json!({"k":"ll_hl_pt_cn","d":m["damage"],"can":m["need"]}),
        );
    }
    if n(&s["mobs"][i], "hp") <= 0. {
        kill_unit(state, room, s, i, attacker, now);
    }
    if let Some(e) = room.enemies.get_mut(enemy) {
        e.hp = n(&s["mobs"][i], "hp");
        e.dead = s["mobs"][i]["dead"] == true;
        e.state = if e.dead { "dead" } else { "hurt" }.into();
        if e.dead {
            e.respawn_at_ms = i64::MAX;
        }
    }
    true
}

fn point(p: &OnlinePlayer) -> Value {
    json!({"x":p.x,"y":p.y})
}
fn schedule_area(
    s: &mut Value,
    room: &MapRoom,
    key: &str,
    pts: Vec<Value>,
    r: f64,
    warning: i64,
    pct: f64,
    root: f64,
    now: i64,
) {
    let first = pts.first().cloned().unwrap_or(json!({"x":0,"y":0}));
    queue_telegraph(
        s,
        room,
        json!({"kind":"area","at":now+warning,"pts":pts,"r":r,"pct":pct,"root":root,"by":"ll_ta_soai"}),
        json!({"k":key,"pts":pts,"r":r,"w":warning,"tx":first["x"],"ty":first["y"]}),
    );
}
fn due(s: &mut Value, key: &str, now: i64, interval: i64) -> bool {
    let field = format!("next_{key}");
    if now < at(&s["llBattle"], &field) {
        return false;
    }
    s["llBattle"][field] = json!(now + interval);
    true
}
fn spawn_shadow(state: &AppState, s: &mut Value, x: f64, y: f64, now: i64) {
    let id = next_id(s, "shadow");
    append(
        state,
        s,
        &id,
        "lam_lang_ta_tu",
        x,
        y,
        3200. * scale(s),
        now,
        now + 45000,
    );
    if let Some(m) = s["mobs"].as_array_mut().unwrap().last_mut() {
        m["shadow"] = json!(true);
        m["name"] = json!("Bóng Tàn");
    }
}

fn start_coop(state: &AppState, room: &MapRoom, s: &mut Value, kind: &str, now: i64) {
    let ids = players(room, s);
    if ids.is_empty() {
        return;
    }
    let Some(b) = boss(s) else {
        return;
    };
    let (x, y, max) = (
        n(&s["mobs"][b], "x"),
        n(&s["mobs"][b], "y"),
        n(&s["mobs"][b], "max"),
    );
    if kind == "pha_the" {
        let need = (max
            * nested(state, "PHA_THE", "NGUONG", 0.045)
            * (1. - armor(state, s)).max(nested(state, "PHA_THE", "GIAP_SAN", 0.25)))
        .round()
        .max(1.);
        s["llBattle"]["mechanic"] = json!({"kind":kind,"until":now+10000,"damage":0.,"need":need});
        event(room, json!({"k":"ll_hl_pt","w":10000,"can":need,"d":0}));
    } else {
        let count = if ids.len() < 2 {
            1
        } else {
            ids.len().div_ceil(2).clamp(2, 4)
        };
        let pts: Vec<_> = (0..count)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / count as f64;
                json!({"x":(x+a.cos()*200.).clamp(32.,1759.),"y":(y+a.sin()*104.).clamp(32.,1279.)})
            })
            .collect();
        s["llBattle"]["mechanic"] = json!({"kind":"tran_nhan","until":now+32000,"progress":0,"points":pts,"nextSoldier":now+8000});
        event(
            room,
            json!({"k":"ll_hl_tn","w":32000,"pts":pts,"r":56,"giu":6500}),
        );
    }
}

fn coop(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: i64) {
    let ids = players(room, s);
    if ids.is_empty() {
        return;
    }
    let Some(b) = boss(s) else {
        return;
    };
    if !is_alive(&s["mobs"][b]) {
        return;
    }
    // Health milestones are durable; a large burst cannot skip earlier tests.
    if s["llBattle"]["mechanic"].is_null() {
        let index = s["llBattle"]["marks"].as_u64().unwrap_or(0) as usize;
        let public = &rules(state)["MOC_DONG_TAM"][index];
        if public.is_object()
            && n(&s["mobs"][b], "hp") / n(&s["mobs"][b], "max").max(1.) <= n(public, "mau")
        {
            s["llBattle"]["marks"] = json!(index + 1);
            start_coop(
                state,
                room,
                s,
                public["kieu"].as_str().unwrap_or("pha_the"),
                now,
            );
        }
    }
    let mut m = s["llBattle"]["mechanic"].clone();
    if !m.is_null() {
        let pt = m["kind"] == "pha_the";
        let mut ok = pt && n(&m, "damage") >= n(&m, "need");
        if !pt {
            let counts: Vec<_> = m["points"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|q| {
                    ids.iter()
                        .filter(|id| inside(&room.players[*id], n(q, "x"), n(q, "y"), 56.))
                        .count()
                })
                .collect();
            let occupied = counts.iter().all(|c| *c > 0);
            m["progress"] = json!(if occupied {
                at(&m, "progress") + dt
            } else {
                (at(&m, "progress") - (dt as f64 * 0.6) as i64).max(0)
            });
            ok = at(&m, "progress") >= 6500;
            event(
                room,
                json!({"k":"ll_hl_tn_cn","p":counts.iter().map(|_|at(&m,"progress")as f64/6500.).collect::<Vec<_>>(),"c":counts,"con":(at(&m,"until")-now).max(0)}),
            );
            if now >= at(&m, "nextSoldier") && !ok {
                m["nextSoldier"] = json!(now + 8000);
                let q = &m["points"][0];
                let id = next_id(s, "tn");
                append(
                    state,
                    s,
                    &id,
                    "lam_lang_ta_tu",
                    n(q, "x"),
                    n(q, "y"),
                    2400. * scale(s),
                    now,
                    now + 25000,
                );
            }
        }
        if ok || now >= at(&m, "until") {
            event(
                room,
                json!({"k":if pt{"ll_hl_pt_kq"}else{"ll_hl_tn_kq"},"ok":ok,"d":m["damage"]}),
            );
            if ok {
                fate(s, if pt { 3. } else { 4. });
                s["llBattle"]["mechanicWeakUntil"] = json!(now + if pt { 8000 } else { 9000 });
                s["llBattle"]["stunUntil"] = json!(now + if pt { 5000 } else { 6000 });
            } else {
                fate(s, -8.);
                for id in &ids {
                    let max = room.players[id].hp_max;
                    hurt(state, room, id, "ll_ta_soai", max * 0.5, now, 0.);
                }
                boss_heal(s, if pt { 0.0075 } else { 0.01 });
            }
            s["llBattle"]["mechanic"] = Value::Null;
        } else {
            s["llBattle"]["mechanic"] = m;
        }
    }
    // Huyết Ấn follows the marked player's current position at resolution.
    if due(s, "huyet_an", now, 35000) {
        let id = &ids[(sequence(s) as usize) % ids.len()];
        let p = &room.players[id];
        let can = if ids.len() < 2 {
            1
        } else {
            ((ids.len() as f64 * 0.6).ceil() as usize).clamp(2, 5)
        };
        let a = json!({"target":id,"until":now+3600,"need":can,"x":p.x,"y":p.y,"players":ids.len(),"max":p.hp_max+p.bp_max});
        s["llBattle"]["an"].as_array_mut().unwrap().push(a);
        event(
            room,
            json!({"k":"ll_hl_an","t":id,"tx":p.x,"ty":p.y,"w":3600,"r":92,"can":can}),
        );
    }
    let pending = s["llBattle"]["an"].as_array().cloned().unwrap_or_default();
    s["llBattle"]["an"] = json!([]);
    for a in pending {
        if now < at(&a, "until") {
            s["llBattle"]["an"].as_array_mut().unwrap().push(a);
            continue;
        }
        let Some(target) = a["target"]
            .as_str()
            .and_then(|id| room.players.get(id))
            .filter(|p| living(p, s))
        else {
            event(room, json!({"k":"ll_hl_an_kq","huy":true}));
            continue;
        };
        let (x, y) = (target.x, target.y);
        let shared: Vec<_> = ids
            .iter()
            .filter(|id| inside(&room.players[*id], x, y, 92.))
            .cloned()
            .collect();
        let ok = shared.len() >= a["need"].as_u64().unwrap_or(1) as usize;
        let amount = (n(&a, "max") * (0.2 + 0.25 * n(&a, "players")) / shared.len().max(1) as f64)
            .round()
            .max(1.);
        for id in &shared {
            hurt(
                state,
                room,
                id,
                "ll_ta_soai",
                amount * if oath(s, id) == "menh" { 0.65 } else { 1. },
                now,
                0.,
            );
        }
        if ok {
            let xuan = shared.iter().any(|id| oath(s, id) == "xuan");
            if xuan {
                for id in &shared {
                    heal(room, id, 0.12);
                }
            }
        }
        event(
            room,
            json!({"k":"ll_hl_an_kq","x":x,"y":y,"ok":ok,"n":shared.len(),"can":a["need"]}),
        );
    }
    if s["llBattle"]["xich"].is_null() && due(s, "xich", now, 42000) {
        let pairs = if ids.len() < 2 {
            0
        } else {
            (ids.len() / 4).clamp(1, 3)
        };
        let cap: Vec<_> = (0..pairs)
            .map(|i| json!({"a":ids[2*i],"b":ids[2*i+1]}))
            .collect();
        if !cap.is_empty() {
            s["llBattle"]["xich"] = json!({"until":now+7000,"pairs":cap});
            event(room, json!({"k":"ll_hl_xich","cap":cap,"w":7000,"xa":190}));
        }
    }
    if !s["llBattle"]["xich"].is_null() {
        let chain = s["llBattle"]["xich"].clone();
        if now >= at(&chain, "until") {
            let mut results = Vec::new();
            for p in chain["pairs"].as_array().into_iter().flatten() {
                let a = p["a"].as_str().unwrap_or("");
                let b = p["b"].as_str().unwrap_or("");
                let ok = room
                    .players
                    .get(a)
                    .zip(room.players.get(b))
                    .is_some_and(|(a, b)| {
                        living(a, s)
                            && living(b, s)
                            && ((a.x - b.x).powi(2) + 4. * (a.y - b.y).powi(2)).sqrt() <= 190.
                    });
                if !ok {
                    for id in [a, b] {
                        if let Some(p) = room.players.get(id).filter(|p| living(p, s)) {
                            let damage = (p.hp_max + p.bp_max) * 0.3;
                            hurt(state, room, id, "ll_ta_soai", damage, now, 2.5);
                        }
                    }
                    boss_heal(s, 0.1);
                }
                results.push(json!({"a":a,"b":b,"ok":ok}));
            }
            event(room, json!({"k":"ll_hl_xich_kq","cap":results}));
            s["llBattle"]["xich"] = Value::Null;
        }
    }
}

fn boss_spells(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    let Some(b) = boss(s) else {
        return;
    };
    if !is_alive(&s["mobs"][b]) || at(&s["llBattle"], "stunUntil") > now {
        return;
    }
    let ids = players(room, s);
    if ids.is_empty() {
        return;
    }
    let (bx, by) = (n(&s["mobs"][b], "x"), n(&s["mobs"][b], "y"));
    if due(s, "quy_phien", now, 30000) {
        for i in 0..2 {
            let a = std::f64::consts::PI * i as f64;
            let id = next_id(s, "phien");
            append(
                state,
                s,
                &id,
                "ll_quy_phien",
                bx + a.cos() * 150.,
                by + a.sin() * 70.,
                6000. * scale(s),
                now,
                now + 20000,
            );
        }
    }
    if due(s, "khoi_loi", now, 40000) {
        let count = rows(s)
            .iter()
            .filter(|m| m["puppet"] == true && is_alive(m))
            .count();
        for i in 0..2.min(6usize.saturating_sub(count)) {
            let id = next_id(s, "puppet");
            append(
                state,
                s,
                &id,
                ["ll_khoi_loi_moc", "ll_khoi_loi_thiet", "ll_khoi_loi_cot"][i % 3],
                bx + (i as f64 * 2. - 1.) * 100.,
                by + 60.,
                4000. * scale(s),
                now,
                now + 25000,
            );
            if let Some(m) = s["mobs"].as_array_mut().unwrap().last_mut() {
                m["puppet"] = json!(true);
            }
        }
    }
    if due(s, "ta_hoa", now, 14000) {
        let count = (2 + ids.len().saturating_sub(8) / 4).min(ids.len());
        let pts = ids
            .iter()
            .take(count)
            .map(|id| point(&room.players[id]))
            .collect();
        schedule_area(s, room, "ll_ta_hoa", pts, 72., 1600, 0.28, 0., now);
    }
    for (key, interval, warning, pct, root) in [
        ("kim_kiem", 26000, 2200, 0.35, 0.),
        ("phi_long", 32000, 1800, 0.25, 0.),
        ("tu_anh", 38000, 1500, 0.22, 2.5),
    ] {
        if due(s, key, now, interval) {
            let id = &ids[(sequence(s) as usize) % ids.len()];
            let p = &room.players[id];
            let pts = if key == "phi_long" {
                ids.iter()
                    .take(3)
                    .map(|id| point(&room.players[id]))
                    .collect()
            } else {
                vec![point(p)]
            };
            queue_telegraph(
                s,
                room,
                json!({"kind":"area","at":now+warning,"pts":pts,"r":if key=="kim_kiem"{44.}else{60.},"pct":pct,"root":root,"by":"ll_ta_soai"}),
                json!({"k":format!("ll_{key}"),"w":warning,"t":id,"tx":p.x,"ty":p.y,"pts":pts,"ts":ids.iter().take(3).collect::<Vec<_>>() }),
            );
        }
    }
    if due(s, "kim_cuong", now, 45000) {
        s["llBattle"]["kimCuongUntil"] = json!(now + 8000);
        event(room, json!({"k":"ll_kim_cuong","w":8000}));
    }
    if due(s, "bi_tich", now, 17000) {
        let serial = sequence(s) as usize;
        let order = &rules(state)["BI_TICH"]["THU_TU"];
        let Some(c) = order
            .as_array()
            .and_then(|v| v.get(serial % v.len().max(1)))
            .and_then(Value::as_str)
        else {
            return;
        };
        let def = &rules(state)["BI_TICH"]["CHIEU"][c];
        let id = &ids[serial % ids.len()];
        let p = &room.players[id];
        let pts = vec![if def["quanh"] == true {
            json!({"x":bx,"y":by})
        } else {
            point(p)
        }];
        let warning = at(def, "bao").max(500);
        queue_telegraph(
            s,
            room,
            json!({"kind":"area","at":now+warning,"pts":pts,"r":n(def,"r").max(40.),"pct":0.3,"root":0.,"by":"ll_ta_soai"}),
            json!({"k":"ll_bi_tich","c":c,"tn":def["ten"],"pts":pts,"w":warning,"r":def["r"],"bx":bx,"by":by}),
        );
    }
    if n(&s["mobs"][b], "hp") / n(&s["mobs"][b], "max").max(1.) <= 0.25 {
        s["llBattle"]["extreme"] = json!(true);
        if now >= at(&s["llBattle"], "nextExtreme") {
            s["llBattle"]["nextExtreme"] = json!(now + 2000);
            fate(s, nested(state, "MENH", "CUC_HAN", -1.));
        }
        if due(s, "extreme_summon", now, 20000) {
            let id = next_id(s, "extreme");
            append(
                state,
                s,
                &id,
                "lam_lang_ta_ve",
                bx + 120.,
                by,
                3200. * scale(s),
                now,
                now + 25000,
            );
        }
    }
}

fn hazard_tick(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    let pending = s["llBattle"]["pending"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    s["llBattle"]["pending"] = json!([]);
    for h in pending {
        if at(&h, "at") > now {
            s["llBattle"]["pending"].as_array_mut().unwrap().push(h);
            continue;
        }
        for id in players(room, s) {
            let Some(p) = room.players.get(&id) else {
                continue;
            };
            let hit = if let Some(target) = h["target"].as_str() {
                target == id && (p.x - n(&h, "x")).hypot(p.y - n(&h, "y")) <= 260.
            } else {
                h["pts"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|q| inside(p, n(q, "x"), n(q, "y"), n(&h, "r")))
            };
            if hit {
                let amount = if h["absolute"].is_number() {
                    n(&h, "absolute")
                } else {
                    p.hp_max * n(&h, "pct")
                };
                hurt(
                    state,
                    room,
                    &id,
                    h["by"].as_str().unwrap_or("ll_ta_soai"),
                    amount,
                    now,
                    n(&h, "root"),
                );
            }
        }
        if h["fate"].is_number() {
            fate(s, n(&h, "fate"));
        }
    }
}

fn ai(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64, dt: f64) {
    let ids = players(room, s);
    for i in 0..rows(s).len() {
        if s["done"] == true {
            break;
        }
        let mut m = s["mobs"][i].clone();
        if !is_alive(&m) || now < at(&m, "activeAt") {
            continue;
        }
        let eid = m["id"].as_str().unwrap_or("").to_owned();
        let is_boss = eid == "ll_ta_soai";
        if is_boss && at(&s["llBattle"], "stunUntil") > now {
            continue;
        }
        if room.enemies.get(&eid).is_some_and(|e| e.stun_t > 0.) {
            s["mobs"][i]["state"] = json!("idle");
            continue;
        }
        let range = if m["kind"] == "ta_mach_tru" {
            220.
        } else if m["kind"] == "ll_quy_phien" {
            360.
        } else {
            52.
        };
        let target = ids
            .iter()
            .filter_map(|id| {
                room.players
                    .get(id)
                    .filter(|p| living(p, s) && p.invuln_until_ms <= now)
                    .map(|p| (id, (p.x - n(&m, "x")).hypot(p.y - n(&m, "y"))))
            })
            .filter(|(_, d)| *d <= if m["static"] == true { range } else { 420. })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let control = crate::systems::combat::enemy_controls::motion(
            room,
            &eid,
            n(&m, "x"),
            n(&m, "y"),
            if m["static"] == true { 0. } else { 65. },
            n(&m, "spawnX"),
            n(&m, "spawnY"),
            target
                .as_ref()
                .and_then(|(id, _)| room.players.get(*id))
                .map(|p| (p.x, p.y)),
            now,
            dt,
        );
        if control.suppress_attacks {
            m["state"] = json!("idle");
            m["focusHits"] = json!(0);
            if let Some((x, y)) = control.forced.filter(|_| !control.rooted) {
                if clear_step(state, room, n(&m, "x"), n(&m, "y"), x, y) {
                    if (x - n(&m, "x")).hypot(y - n(&m, "y")) > 0.001 {
                        m["state"] = json!("walk");
                    }
                    m["x"] = json!(x);
                    m["y"] = json!(y);
                }
            }
            s["mobs"][i] = m;
            continue;
        }
        if let Some((id, distance)) = target {
            let p = &room.players[id];
            if distance <= range {
                m["state"] = json!("attack");
                if now >= at(&m, "nextAttack") {
                    m["nextAttack"] = json!(
                        now + if m["kind"] == "ta_mach_tru" {
                            1200
                        } else {
                            1600
                        }
                    );
                    let amount = if m["kind"] == "ta_mach_tru" {
                        let hits = if m["focus"].as_str() == Some(id.as_str()) {
                            at(&m, "focusHits") + 1
                        } else {
                            1
                        };
                        m["focus"] = json!(id);
                        m["focusHits"] = json!(hits);
                        44. * (1. + ((hits - 1) as f64 * 0.4).min(1.2))
                            * (1. + (scale(s) - 1.) * 0.35)
                    } else {
                        p.hp_max * if is_boss { 0.10 } else { 0.05 }
                    };
                    if m["kind"] == "ta_mach_tru" {
                        queue_telegraph(
                            s,
                            room,
                            json!({"kind":"shot","at":now+300,"target":id,"x":p.x,"y":p.y,"absolute":amount,"by":eid}),
                            json!({"k":"ll_tru_ban","id":eid,"t":id,"x":m["x"],"y":m["y"],"tx":p.x,"ty":p.y,"bay":300,"mau":if eid=="ll_tru_1"{"xanh"}else{"do"}}),
                        );
                    } else {
                        let dealt = hurt(state, room, id, &eid, amount, now, 0.);
                        if m["kind"] == "ll_quy_phien" && dealt > 0. {
                            boss_heal(s, 0.005);
                        }
                    }
                }
            } else if m["static"] != true && !control.rooted {
                let (dx, dy) = (p.x - n(&m, "x"), p.y - n(&m, "y"));
                let step = control.step.min(distance);
                let x = n(&m, "x") + dx / distance.max(1.) * step;
                let y = n(&m, "y") + dy / distance.max(1.) * step;
                if clear_step(state, room, n(&m, "x"), n(&m, "y"), x, y) {
                    m["x"] = json!(x);
                    m["y"] = json!(y);
                    m["state"] = json!("chase");
                } else {
                    m["state"] = json!("idle");
                }
            } else {
                m["state"] = json!("idle");
            }
        } else {
            m["state"] = json!("idle");
            m["focusHits"] = json!(0);
        }
        if is_alive(&s["mobs"][i]) {
            s["mobs"][i] = m;
        }
    }
}

/// Call inside the wrapper's CombatDraft; no independently published mutation.
pub(super) fn tick(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    initialize(state, s, now);
    if s["done"] == true {
        sync_room(state, room, s);
        return;
    }
    let last = at(&s["llBattle"], "lastTick");
    if now <= last {
        return;
    }
    let dt = now.saturating_sub(last).min(1000);
    s["llBattle"]["lastTick"] = json!(now);
    if now >= at(s, "end") {
        finish(s, false, "het_gio");
        sync_room(state, room, s);
        return;
    }
    if now < at(s, "gatherEnd") {
        sync_room(state, room, s);
        return;
    }
    let factor = scale(s);
    let previous = n(&s["llBattle"], "scale").max(0.375);
    if (factor - previous).abs() > 1e-9 {
        for m in s["mobs"].as_array_mut().unwrap() {
            m["hp"] = json!(n(m, "hp") * factor / previous);
            m["max"] = json!(n(m, "max") * factor / previous);
        }
        s["llBattle"]["scale"] = json!(factor);
    }
    if s["phase"] == "tap_hop" {
        s["phase"] = json!("song_tuyen");
    }
    // A citizen is sacrificed exactly once; the escaped remnant is a real enemy.
    let sacrifices: Vec<_> = s["objectives"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter(|(_, o)| o["done"] != true && o["dead"] != true && now >= at(o, "sacrificeAt"))
        .map(|(i, o)| (i, n(o, "x"), n(o, "y")))
        .collect();
    for (i, x, y) in sacrifices {
        s["objectives"][i]["dead"] = json!(true);
        s["objectives"][i]["tt"] = json!("chet");
        fate(s, nested(state, "MENH", "PHAM_DAN_CHET", -10.));
        spawn_shadow(state, s, x, y, now);
    }
    // Timed summons expire without kill credit or fate rewards.
    for m in s["mobs"].as_array_mut().unwrap() {
        if at(m, "until") > 0 && now >= at(m, "until") && is_alive(m) {
            m["hp"] = json!(0.);
            m["dead"] = json!(true);
            m["deadAt"] = json!(now);
        }
    }
    s["mobs"].as_array_mut().unwrap().retain(|m| {
        at(m, "until") == 0 || is_alive(m) || now.saturating_sub(at(m, "deadAt")) < 10000
    });
    let (cages, pillars) = lines(s);
    if boss(s).is_none() {
        let scheduled = at(&s["llBattle"], "bossSpawnAt");
        if cages && pillars && scheduled > now + 5000 {
            s["llBattle"]["bossSpawnAt"] = json!(now + 5000);
        }
        let at = at(&s["llBattle"], "bossSpawnAt");
        if now >= at - 5000 && s["llBattle"]["bossAnnounced"] != true {
            s["llBattle"]["bossAnnounced"] = json!(true);
            banner(room, "Tà Soái sẽ hiện sau 5 giây!");
        }
        if now >= at {
            spawn_boss(state, room, s, now);
        }
    }
    if now >= at(&s["llBattle"], "nextTaTran") {
        s["llBattle"]["nextTaTran"] = json!(now + 60000);
        let pts: Vec<_> = players(room, s)
            .iter()
            .take(3)
            .map(|id| point(&room.players[id]))
            .collect();
        queue_telegraph(
            s,
            room,
            json!({"kind":"area","at":now+3000,"pts":pts,"r":120.,"pct":0.20,"root":0.,"fate":-5,"by":"ll.ta_tran"}),
            json!({"k":"ll_ta_hoa","pts":pts,"r":120,"w":3000}),
        );
    }
    let healers: Vec<_> = members(s)
        .iter()
        .enumerate()
        .filter(|(_, m)| m["oath"] == "xuan" && now >= at(m, "healAt"))
        .filter_map(|(i, m)| m["id"].as_str().map(|id| (i, id.to_owned())))
        .collect();
    for (i, id) in healers {
        s["members"][i]["healAt"] = json!(now + 3000);
        if room.players.get(&id).is_some_and(|p| living(p, s)) {
            heal(room, &id, 0.03);
        }
    }
    if shadow_count(s) > 0 && boss(s).is_some() {
        boss_heal(s, shadow_count(s) as f64 * 0.01 * dt as f64 / 1000.);
    }
    coop(state, room, s, now, dt);
    boss_spells(state, room, s, now);
    hazard_tick(state, room, s, now);
    ai(state, room, s, now, dt as f64 / 1000.);
    if n(s, "menh") <= 0. {
        finish(s, false, "tong_menh");
    }
    sync_room(state, room, s);
}

pub(super) fn status(state: &AppState, s: &Value, now: i64) -> Value {
    let (a, b) = lines(s);
    let boss=boss(s).map(|i|{let m=&s["mobs"][i];json!({"id":m["id"],"hp":m["hp"],"hpMax":m["max"],"dead":m["dead"],"suyYeuDen":at(&s["llBattle"],"weakUntil").max(at(&s["llBattle"],"mechanicWeakUntil")),"cucHan":s["llBattle"]["extreme"]==true,"weapon":s["llBattle"]["weapon"]})}).unwrap_or(Value::Null);
    json!({"lao":s["objectives"],"tru":rows(s).iter().filter(|m|m["kind"]=="ta_mach_tru").map(|m|json!({"id":m["id"],"vo":m["dead"]==true})).collect::<Vec<_>>(),"tuyen1":a,"tuyen2":b,"boss":boss,"giap":armor(state,s),"khang":resistance(s),"bongTan":shadow_count(s),"bossLuc":s["llBattle"]["bossSpawnAt"],"coChe":{"hopLuc":s["llBattle"]["mechanic"],"huyetAn":s["llBattle"]["an"],"xich":s["llBattle"]["xich"],"kimCuong":at(&s["llBattle"],"kimCuongUntil")>now}})
}

/// Supplement every native snapshot, including the reconnect snapshot.
pub(super) fn enemy_metadata(s: &Value, enemy: &EnemyInstance) -> Value {
    if enemy.id == "ll_ta_soai" && rows(s).iter().any(|m| m["id"] == enemy.id) {
        json!({"vk":s["llBattle"]["weapon"]})
    } else {
        json!({})
    }
}

fn replay_packets(room: &MapRoom, s: &Value, now: i64) -> Vec<Value> {
    if s["done"] == true {
        return Vec::new();
    }
    let mut packets = Vec::new();
    let runtime = &s["llBattle"];
    let m = &runtime["mechanic"];
    if at(m, "until") > now {
        if m["kind"] == "pha_the" {
            packets.push(
                json!({"k":"ll_hl_pt","w":at(m,"until")-now,"can":m["need"],"d":m["damage"]}),
            );
        } else if m["kind"] == "tran_nhan" {
            packets.push(
                json!({"k":"ll_hl_tn","w":at(m,"until")-now,"pts":m["points"],"r":56,"giu":6500}),
            );
            let counts: Vec<_> = m["points"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|q| {
                    players(room, s)
                        .iter()
                        .filter(|id| inside(&room.players[*id], n(q, "x"), n(q, "y"), 56.))
                        .count()
                })
                .collect();
            packets.push(json!({"k":"ll_hl_tn_cn","p":counts.iter().map(|_|at(m,"progress")as f64/6500.).collect::<Vec<_>>(),"c":counts,"con":at(m,"until")-now}));
        }
    }
    for a in runtime["an"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| at(a, "until") > now)
    {
        let target = a["target"].as_str().and_then(|id| room.players.get(id));
        packets.push(json!({"k":"ll_hl_an","t":a["target"],"tx":target.map(|p|p.x).unwrap_or(n(a,"x")),"ty":target.map(|p|p.y).unwrap_or(n(a,"y")),"w":at(a,"until")-now,"r":92,"can":a["need"]}));
    }
    let chain = &runtime["xich"];
    if at(chain, "until") > now {
        packets.push(
            json!({"k":"ll_hl_xich","cap":chain["pairs"],"w":at(chain,"until")-now,"xa":190}),
        );
    }
    if at(runtime, "kimCuongUntil") > now {
        packets.push(json!({"k":"ll_kim_cuong","w":at(runtime,"kimCuongUntil")-now}));
    }
    for h in runtime["pending"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|h| at(h, "at") > now)
    {
        let mut packet = h["telegraph"].clone();
        // Old durable runs predate stored telegraphs; retain a truthful area
        // warning instead of inventing their original spell identity.
        if !packet.is_object() && h["kind"] == "area" {
            packet = json!({"k":"ll_ta_hoa","pts":h["pts"],"r":h["r"]});
        }
        if !packet.is_object() {
            continue;
        }
        if packet["k"] == "ll_tru_ban" {
            packet["bay"] = json!(at(h, "at") - now);
        } else {
            packet["w"] = json!(at(h, "at") - now);
        }
        packets.push(packet);
    }
    for p in &mut packets {
        p["op"] = json!("act");
        if p["id"].is_null() {
            p["id"] = json!("ll_ta_soai");
        }
        p["replay"] = json!(true);
    }
    packets
}

/// Replay only outstanding warnings to one returning member. No clock,
/// damage, fate, or progress is advanced by reconnecting.
pub(super) fn replay(_state: &AppState, room: &MapRoom, s: &Value, player: &str, now: i64) {
    let Some(p) = room.players.get(player).filter(|p| valid(p, s)) else {
        return;
    };
    if let Some(enemy) = room.enemies.get("ll_ta_soai").filter(|e| !e.dead) {
        let mut snap = enemy.to_snap_json();
        snap.as_object_mut()
            .unwrap()
            .extend(enemy_metadata(s, enemy).as_object().unwrap().clone());
        send_to_player(p, &json!({"op":"spawn","e":snap}));
    }
    for packet in replay_packets(room, s, now) {
        send_to_player(p, &packet);
    }
}

pub(super) fn sync_room(state: &AppState, room: &mut MapRoom, s: &Value) {
    let owned: HashSet<_> = rows(s)
        .iter()
        .filter(|m| at(m, "activeAt") <= at(&s["llBattle"], "lastTick") && s["phase"] != "tap_hop")
        .filter_map(|m| m["id"].as_str())
        .collect();
    let prefix = format!("act:{}:ll:", s["id"].as_str().unwrap_or(""));
    room.enemies.retain(|id, _| {
        (!id.starts_with("ll_") && !id.starts_with(&prefix)) || owned.contains(id.as_str())
    });
    for m in rows(s)
        .iter()
        .filter(|m| owned.contains(m["id"].as_str().unwrap_or("")))
    {
        let id = m["id"].as_str().unwrap();
        let dead = m["dead"] == true;
        if let Some(e) = room.enemies.get_mut(id) {
            e.x = n(m, "x");
            e.y = n(m, "y");
            e.hp = n(m, "hp");
            e.hp_max = n(m, "max");
            e.dead = dead;
            e.state = if dead {
                "dead"
            } else {
                m["state"].as_str().unwrap_or("idle")
            }
            .into();
            e.aggressive = false;
            e.speed = 0.;
            e.range = 0.;
            e.aggro_target = None;
            e.respawn_at_ms = if dead { i64::MAX } else { 0 };
            continue;
        }
        let e = EnemyInstance {
            id: id.into(),
            enemy_type: m["kind"].as_str().unwrap_or("lam_lang_ta_tu").into(),
            name: m["name"].as_str().unwrap_or("Tà Tu").into(),
            x: n(m, "x"),
            y: n(m, "y"),
            spawn_x: n(m, "spawnX"),
            spawn_y: n(m, "spawnY"),
            dir: 0,
            state: if dead { "dead" } else { "idle" }.into(),
            hp: n(m, "hp"),
            hp_max: n(m, "max"),
            atk: 0.,
            exp: 0,
            range: 0.,
            speed: 0.,
            aggressive: false,
            is_boss: m["boss"] == true,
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
        if id == "ll_ta_soai" {
            snap["vk"] = s["llBattle"]["weapon"].clone();
        }
        broadcast_room(room, &json!({"op":"spawn","e":snap}));
        room.enemies.insert(id.into(), e);
    }
    let _ = state;
}

#[cfg(test)]
#[path = "social_lam_lang_battle_tests.rs"]
mod tests;
