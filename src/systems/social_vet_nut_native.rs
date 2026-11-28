//! Native five-layout Vết Nứt. Geometry and public timers come from the
//! evaluated public client. Unpublished choices use the finite policy in
//! docs/local-vet-nut-native.md; all claims are backed by one durable ledger.
use super::*;
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
// Public UI names top-three boss damage as a separate currency source. Its
// amounts and tie rules are unpublished; this finite schedule is local policy.
const BOSS_STONES: [u64; 3] = [300, 200, 100];
const MAPS: [&str; 5] = [
    "vet_nut_1",
    "vet_nut_2",
    "vet_nut_3",
    "vet_nut_4",
    "vet_nut_5",
];
const KEYS: &[&str] = &[
    "nativeRift",
    "human",
    "phase",
    "roster",
    "readyAt",
    "moDen",
    "battleEnd",
    "homDen",
    "finishedAt",
    "doors",
    "walls",
    "wallEpoch",
    "wallWarning",
    "cracks",
    "lanes",
    "trueLane",
    "riftLoot",
    "bossRewards",
    "chestChannel",
    "chestOpenedBy",
    "eclipses",
    "eclipsePhase",
    "nextAmbush",
    "ambushSerial",
    "heartbeat",
];

fn data() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/vetnut_public.json"))
            .expect("checked public Vết Nứt asset")
    })
}
pub(super) fn map_definition(map: &str) -> Option<Value> {
    data()["maps"]
        .as_array()?
        .iter()
        .find(|m| m["id"] == map)
        .cloned()
}
fn geometry(s: &Value) -> &'static Value {
    data()["maps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == s["map"])
        .unwrap_or(&data()["maps"][0])
}
fn hash(s: &str) -> u64 {
    let digest = Sha256::digest(s.as_bytes());
    u64::from_le_bytes(digest[..8].try_into().unwrap())
}
fn roll(s: &Value, label: &str) -> u64 {
    hash(&format!("{}:{label}", s["id"].as_str().unwrap_or("")))
}
fn calendar(now: i64) -> Value {
    let day = (now + 7 * HOUR).div_euclid(DAY);
    let start = day * DAY - 7 * HOUR + 22 * HOUR;
    json!({"id":format!("vn:{start}"),"start":start,"day":day,"map":MAPS[day.rem_euclid(5) as usize],
        "entrance":(["thach_phong_thung_lung","long_uyen"][day.rem_euclid(2) as usize]),
        "moDen":start+600_000,"readyAt":start+610_000,"battleEnd":start+1_810_000,"end":start+2_418_000})
}
fn key(id: &Value) -> Option<String> {
    let stamp = id.as_str()?.strip_prefix("vn:")?.parse::<u64>().ok()?;
    Some(format!("vetnut_native_{stamp}"))
}
pub(super) fn managed(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["nativeRift"] == true && p.save[SAVE]["kind"] == "vetnut"
}
fn mi(s: &Value, id: &str) -> Option<usize> {
    s["roster"].as_array()?.iter().position(|m| m["id"] == id)
}
fn member<'a>(s: &'a Value, id: &str) -> Option<&'a Value> {
    mi(s, id).map(|i| &s["roster"][i])
}
fn latest(state: &AppState, room: &MapRoom, id: &Value) -> Option<Value> {
    let mut found = key(id)
        .and_then(|k| state.runtime_document(&k))
        .filter(|s| s["nativeRift"] == true && s["id"] == *id);
    for s in room
        .players
        .values()
        .map(|p| p.save[SAVE].clone())
        .chain(state.accounts.iter().map(|a| a.save[SAVE].clone()))
    {
        if s["nativeRift"] == true
            && s["id"] == *id
            && found
                .as_ref()
                .is_none_or(|r| r["revision"].as_u64() < s["revision"].as_u64())
        {
            found = Some(s);
        }
    }
    found
}
/// Rejoin reads the canonical event before transport applies its private-room
/// deadline check. Inventory ownership is projected, never re-awarded here.
pub(super) fn recover_save(state: &AppState, save: &mut Value, id: &str, _now: i64) {
    if let Err(error) = crate::systems::combat::recover_vetnut_owned(state, save, id) {
        tracing::error!(%error, player=id, "Cannot recover durable Rift ownership at login");
        return;
    }
    if save[SAVE]["nativeRift"] != true {
        return;
    }
    let event = save[SAVE]["id"].clone();
    let Some(s) = key(&event)
        .and_then(|k| state.runtime_document(&k))
        .filter(|s| s["nativeRift"] == true && s["id"] == event && member(s, id).is_some())
    else {
        return;
    };
    if s["revision"].as_u64().unwrap_or(0) >= save[SAVE]["revision"].as_u64().unwrap_or(0) {
        project_save(save, id, &s);
    }
}
pub(super) fn project_save(save: &mut Value, id: &str, s: &Value) {
    if s["nativeRift"] != true {
        return;
    }
    if !save[SAVE].is_object() {
        save[SAVE] = json!({});
    }
    for k in SHARED.iter().chain(KEYS) {
        save[SAVE][*k] = s[*k].clone();
    }
    let Some(m) = member(s, id) else {
        return;
    };
    save[SAVE]["active"] =
        json!(s["done"] != true && m["left"] != true && m["lives"].as_u64().unwrap_or(0) > 0);
    save[SAVE]["done"] = json!(s["done"] == true || m["left"] == true || m["lives"] == 0);
    save[SAVE]["won"] = json!(s["chestOpenedBy"] == id);
    save[SAVE]["training"] = json!(false);
    save[SAVE]["spectator"] = json!(false);
    save[SAVE]["lives"] = m["lives"].clone();
    save[SAVE]["damage"] = m["contribution"].clone();
    save[SAVE]["kills"] = m["kills"].clone();
    save[SAVE]["me"] = json!(id);
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if !save["flags"]["vetnutOwned"].is_object() {
        save["flags"]["vetnutOwned"] = json!({});
    }
    for l in s["riftLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .chain(s["bossRewards"].as_array().into_iter().flatten())
        .filter(|l| l["owner"] == id)
    {
        if let Some(lid) = l["id"].as_str() {
            save["flags"]["vetnutOwned"][lid] = json!({"id":l["item"],"n":l["n"],"event":s["id"]});
        }
    }
}
fn sync(room: &mut MapRoom, s: &Value) {
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == s["id"])
    {
        project_save(&mut p.save, &p.id, s);
    }
}
fn revision(room: &mut MapRoom, s: &mut Value) {
    let expected = s["revision"].as_u64().unwrap_or(0);
    let guard = room
        .social_runtime
        .entry("__combat_activity_revision_guard".into())
        .or_insert_with(|| json!({"id":s["id"],"revision":expected}));
    let base = guard["revision"].as_u64().unwrap_or(expected);
    s["revision"] = json!(base + 1);
    if let Some(k) = key(&s["id"]) {
        room.social_runtime.insert(
            "__combat_activity_document".into(),
            json!({"key":k,"value":s,"expectedRevision":base}),
        );
    }
    sync(room, s);
}
fn entrance(state: &AppState, ky: &Value) -> Value {
    let map = ky["entrance"].as_str().unwrap();
    let def = state.find_map_def(map).unwrap_or(Value::Null);
    let x = (def["spawn"]["tx"].as_f64().unwrap_or(8.0) + 0.5) * 32.0;
    let y = (def["spawn"]["ty"].as_f64().unwrap_or(8.0) + 1.0) * 32.0;
    json!({"map":map,"ten":def["name"],"x":x,"y":y,"tu":ky["start"],"den":ky["moDen"],"so":0,"toiDa":169})
}
fn status(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now: i64) -> Value {
    let ky = calendar(now);
    let mut nut = entrance(state, &ky);
    if let Some(s) = latest(state, room, &ky["id"]) {
        nut["so"] = json!(s["roster"].as_array().map(Vec::len).unwrap_or(0));
    }
    let admitted = usage(p, "vetnut", now) > 0
        || latest(state, room, &ky["id"]).is_some_and(|s| mi(&s, &p.id).is_some());
    let warning =
        now >= ky["start"].as_i64().unwrap() - 300_000 && now < ky["start"].as_i64().unwrap();
    if warning {
        if let Some(o) = nut.as_object_mut() {
            o.remove("x");
            o.remove("y");
        }
    }
    json!({"op":"vetnut","act":"st","serverNow":now,"nut":if now>=ky["start"].as_i64().unwrap()-300_000&&now<ky["moDen"].as_i64().unwrap(){nut}else{Value::Null},"daVao":admitted,"vao":managed(p)&&p.save[SAVE]["active"]==true,"homNay":ky["start"],"keTiep":ky["start"].as_i64().unwrap()+DAY})
}
pub(super) fn catalog(_state: &AppState, p: &OnlinePlayer, now: i64) -> Option<Value> {
    let ky = calendar(now);
    Some(
        json!({"id":"vetnut","name":"Vết Nứt Không Gian","realm":"luyen_khi_13","minutes":20,"daily":1,"used":usage(p,"vetnut",now),"fee":0,"group":true,"minimum":1,"sealMinimum":3,"recommendedMinimum":3,"maximum":169,"human":true,"training":false,"queue":null,"nativeRift":true,"ticket":"hu_khong_lenh","start":ky["start"],"admissionEnd":ky["moDen"],"readyAt":ky["readyAt"],"calendar":"22:00 Asia/Ho_Chi_Minh","maximumPerIp":3,"minimumProtocol":18}),
    )
}
pub(super) fn current(_state: &AppState, p: &OnlinePlayer, now: i64) -> Option<Value> {
    if !managed(p) {
        return None;
    }
    let s = &p.save[SAVE];
    Some(
        json!({"active":s["active"],"id":s["id"],"kind":"vetnut","name":"Vết Nứt Không Gian","nativeRift":true,"human":true,"training":false,"phase":s["phase"],"stage":1,"stageName":"Mê cung năm lối","map":s["map"],"end":s["end"],"serverNow":now,"lives":s["lives"],"damage":s["damage"],"kills":s["kills"],"done":s["done"],"won":s["won"],"rewarded":true,"doors":s["doors"],"queue":null}),
    )
}
fn valid(p: &OnlinePlayer, now: i64) -> bool {
    let s = &p.save[SAVE];
    managed(p)
        && p.id == p.user_id
        && s["active"] == true
        && s["done"] != true
        && s["map"] == p.map_id
        && s["khu"].as_u64() == Some(p.khu as u64)
        && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
        && now < s["end"].as_i64().unwrap_or(0)
        && member(s, &p.id).is_some_and(|m| {
            m["left"] != true
                && m["lives"].as_u64().unwrap_or(0) > 0
                && m["pullUntil"].as_i64().unwrap_or(0) <= now
        })
}
fn alive(p: &OnlinePlayer) -> bool {
    !p.downed && p.hp.is_finite() && p.hp > 0.0
}
fn region(map: &Value, x: f64, y: f64) -> u64 {
    if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 || x >= 4096.0 || y >= 4096.0 {
        return 0;
    }
    map["vn"]["vung"][(y / 32.0).floor() as usize * 128 + (x / 32.0).floor() as usize]
        .as_u64()
        .unwrap_or(0)
}
pub(super) fn activity_allied(a: &OnlinePlayer, b: &OnlinePlayer) -> Option<bool> {
    if !managed(a) && !managed(b) {
        return None;
    }
    Some(
        a.id == b.id
            || (managed(a)
                && managed(b)
                && a.save[SAVE]["id"] == b.save[SAVE]["id"]
                && ((a.sect_id.is_some() && a.sect_id == b.sect_id)
                    || (a.party_id.is_some() && a.party_id == b.party_id))),
    )
}
pub(super) fn activity_pvp(room: &MapRoom, a: &str, b: &str, now: i64) -> Option<bool> {
    let (a, b) = room.players.get(a).zip(room.players.get(b))?;
    if !managed(a) && !managed(b) && !MAPS.contains(&room.map_id.as_str()) {
        return None;
    }
    Some(
        valid(a, now)
            && valid(b, now)
            && alive(a)
            && alive(b)
            && a.id != b.id
            && a.save[SAVE]["id"] == b.save[SAVE]["id"]
            && a.save[SAVE]["phase"] == "HOM"
            && b.save[SAVE]["phase"] == "HOM"
            && a.map_id == room.map_id
            && b.map_id == room.map_id
            && a.khu == room.khu
            && b.khu == room.khu
            && a.invuln_until_ms <= now
            && b.invuln_until_ms <= now
            && region(geometry(&a.save[SAVE]), a.x, a.y) == 7
            && region(geometry(&b.save[SAVE]), b.x, b.y) == 7
            && activity_allied(a, b) == Some(false),
    )
}
fn carried(s: &Value, id: &str) -> bool {
    s["riftLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|l| l["carrier"] == id && l["owner"].is_null())
}
/// The transport overlays these exact cells on its ordinary terrain before
/// checking the full hitbox and swept path. Endpoint-only checks are too weak.
pub(super) fn terrain_overrides(
    save: &Value,
    map: &str,
    now: i64,
) -> Option<Vec<(usize, usize, bool)>> {
    let m = data()["maps"].as_array()?.iter().find(|m| m["id"] == map)?;
    let s = &save[SAVE];
    let authorized = s["nativeRift"] == true
        && s["map"] == map
        && s["active"] == true
        && s["done"] != true
        && now < s["end"].as_i64().unwrap_or(0);
    let carrying = carried(s, s["me"].as_str().unwrap_or(""));
    let mut cells = Vec::new();
    for k in 0..5 {
        for c in m["vn"]["cuaSanh"][k]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            cells.push((
                (c % 128) as usize,
                (c / 128) as usize,
                !authorized || s["doors"]["sanh"][k] != 1,
            ));
        }
        for c in m["vn"]["cuaAn"][k]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            cells.push((
                (c % 128) as usize,
                (c / 128) as usize,
                !authorized || s["doors"]["an"][k] != 1 || carrying,
            ));
        }
    }
    for w in m["vn"]["bien"].as_array().into_iter().flatten() {
        let blocked = !authorized || s["walls"][w["id"].as_str().unwrap_or("")] != true;
        for c in w["cells"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            cells.push(((c % 128) as usize, (c / 128) as usize, blocked));
        }
    }
    Some(cells)
}
/// Public NHIN.nhinThay: region radius, bush limit, then exact tile DDA.
pub(super) fn visible(
    _state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &OnlinePlayer,
    now: i64,
) -> Option<bool> {
    if !MAPS.contains(&room.map_id.as_str()) {
        return None;
    }
    let Some(observer) = room.players.get(observer) else {
        return Some(false);
    };
    if observer.id == target.id {
        return Some(true);
    }
    if !managed(observer)
        || !managed(target)
        || observer.save[SAVE]["id"] != target.save[SAVE]["id"]
        || observer.map_id != room.map_id
        || target.map_id != room.map_id
        || observer.khu != room.khu
        || target.khu != room.khu
    {
        return Some(false);
    }
    point_visible(room, observer, target.x, target.y, now)
}
pub(super) fn enemy_visible(
    _state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &EnemyInstance,
    now: i64,
) -> Option<bool> {
    if !MAPS.contains(&room.map_id.as_str()) {
        return None;
    }
    let Some(observer) = room.players.get(observer) else {
        return Some(false);
    };
    let s = &observer.save[SAVE];
    if !managed(observer)
        || observer.id != observer.user_id
        || observer.map_id != room.map_id
        || observer.khu != room.khu
        || s["map"] != room.map_id
        || s["khu"].as_u64() != Some(room.khu as u64)
        || s["active"] != true
        || s["done"] == true
        || now >= s["end"].as_i64().unwrap_or(0)
        || !member(s, &observer.id)
            .is_some_and(|m| m["left"] != true && m["lives"].as_u64().unwrap_or(0) > 0)
        || !room.enemies.contains_key(&target.id)
    {
        return Some(false);
    }
    point_visible(room, observer, target.x, target.y, now)
}
fn point_visible(
    room: &MapRoom,
    observer: &OnlinePlayer,
    target_x: f64,
    target_y: f64,
    now: i64,
) -> Option<bool> {
    let s = &observer.save[SAVE];
    let m = geometry(s);
    let reg = region(m, observer.x, observer.y);
    let elapsed = now - s["readyAt"].as_i64().unwrap_or(now);
    let dark = s["eclipses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_i64)
        .any(|t| elapsed >= t && elapsed < t + 20_000);
    let radius = if dark && reg != 6 {
        64.0
    } else if reg == 7 {
        288.0
    } else if reg == 6 {
        256.0
    } else {
        192.0
    };
    if !observer.x.is_finite()
        || !observer.y.is_finite()
        || !target_x.is_finite()
        || !target_y.is_finite()
    {
        return Some(false);
    }
    let distance = (observer.x - target_x).hypot(observer.y - target_y);
    if distance > radius {
        return Some(false);
    }
    let tx = (target_x / 32.0).floor() as i64;
    let ty = (target_y / 32.0).floor() as i64;
    if !(0..128).contains(&tx) || !(0..128).contains(&ty) {
        return Some(false);
    }
    if m["vn"]["nhin"][(ty * 128 + tx) as usize] == 2 && distance > 44.0 {
        return Some(false);
    }
    let overrides: std::collections::HashMap<_, _> =
        terrain_overrides(&observer.save, &room.map_id, now)
            .unwrap_or_default()
            .into_iter()
            .map(|(x, y, b)| ((y * 128 + x) as i64, b))
            .collect();
    let blocked = |x: i64, y: i64| -> bool {
        if !(0..128).contains(&x) || !(0..128).contains(&y) {
            return true;
        }
        overrides
            .get(&(y * 128 + x))
            .copied()
            .unwrap_or(m["vn"]["nhin"][(y * 128 + x) as usize] == 1)
    };
    let (ax, ay, bx, by) = (
        observer.x / 32.0,
        (observer.y - 8.0) / 32.0,
        target_x / 32.0,
        (target_y - 8.0) / 32.0,
    );
    let (mut x, mut y) = (ax.floor() as i64, ay.floor() as i64);
    let (endx, endy) = (bx.floor() as i64, by.floor() as i64);
    if x == endx && y == endy {
        return Some(true);
    }
    let (dx, dy) = (bx - ax, by - ay);
    let (sx, sy) = (if dx > 0.0 { 1 } else { -1 }, if dy > 0.0 { 1 } else { -1 });
    let (stepx, stepy) = (
        if dx != 0.0 { (1.0 / dx).abs() } else { 1e30 },
        if dy != 0.0 { (1.0 / dy).abs() } else { 1e30 },
    );
    let mut nx = if dx > 0.0 {
        (x as f64 + 1.0 - ax) * stepx
    } else if dx < 0.0 {
        (ax - x as f64) * stepx
    } else {
        1e30
    };
    let mut ny = if dy > 0.0 {
        (y as f64 + 1.0 - ay) * stepy
    } else if dy < 0.0 {
        (ay - y as f64) * stepy
    } else {
        1e30
    };
    for _ in 0..256 {
        if x == endx && y == endy {
            return Some(true);
        }
        if nx < ny {
            x += sx;
            nx += stepx;
        } else if ny < nx {
            y += sy;
            ny += stepy;
        } else {
            if blocked(x + sx, y) && blocked(x, y + sy) {
                return Some(false);
            }
            x += sx;
            y += sy;
            nx += stepx;
            ny += stepy;
        }
        if (x != endx || y != endy) && blocked(x, y) {
            return Some(false);
        }
    }
    Some(false)
}
pub(super) fn movement_allowed(save: &Value, map: &str, x: f64, y: f64, now: i64) -> Option<bool> {
    if !MAPS.contains(&map) {
        return None;
    }
    let s = &save[SAVE];
    if s["nativeRift"] != true
        || s["map"] != map
        || s["active"] != true
        || s["done"] == true
        || now >= s["end"].as_i64().unwrap_or(0)
    {
        return Some(false);
    }
    if member(s, s["me"].as_str().unwrap_or(""))
        .is_some_and(|m| m["pullUntil"].as_i64().unwrap_or(0) > now)
    {
        return Some(false);
    }
    let m = geometry(s);
    if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 || x >= 4096.0 || y >= 4096.0 {
        return Some(false);
    }
    let tx = (x / 32.0).floor() as usize;
    let ty = (y / 32.0).floor() as usize;
    let cell = ty * 128 + tx;
    let mut block = m["ground"][ty]
        .as_str()
        .and_then(|r| r.as_bytes().get(tx))
        .and_then(|b| m["legend"][(*b as char).to_string()]["block"].as_bool())
        .unwrap_or(true);
    for k in 0..5 {
        if m["vn"]["cuaSanh"][k]
            .as_array()
            .is_some_and(|a| a.iter().any(|c| c.as_u64() == Some(cell as u64)))
        {
            block = s["doors"]["sanh"][k] != 1;
        }
        if m["vn"]["cuaAn"][k]
            .as_array()
            .is_some_and(|a| a.iter().any(|c| c.as_u64() == Some(cell as u64)))
        {
            block = s["doors"]["an"][k] != 1 || carried(s, s["me"].as_str().unwrap_or(""));
        }
    }
    for w in m["vn"]["bien"].as_array().into_iter().flatten() {
        if w["cells"]
            .as_array()
            .is_some_and(|a| a.iter().any(|c| c.as_u64() == Some(cell as u64)))
        {
            block = s["walls"][w["id"].as_str().unwrap_or("")] != true;
        }
    }
    Some(!block && (!carried(s, s["me"].as_str().unwrap_or("")) || region(m, x, y) == 7))
}
fn spawn_point(s: &Value) -> (f64, f64) {
    let m = geometry(s);
    (
        (m["spawn"]["tx"].as_f64().unwrap() + 0.5) * 32.0,
        (m["spawn"]["ty"].as_f64().unwrap() + 1.0) * 32.0,
    )
}
fn add_mob(state: &AppState, s: &mut Value, kind: &str, x: f64, y: f64, lane: usize, role: &str) {
    let def = &state.world_data["ENEMY_DEFS"][kind];
    let max = def["hp"].as_f64().unwrap_or(100.0).max(1.0);
    let atk = def["atk"].as_f64().unwrap_or(10.0).max(1.0);
    let serial = s["mobs"].as_array().map(Vec::len).unwrap_or(0);
    let id = format!("act:{}:{serial}", s["id"].as_str().unwrap());
    s["mobs"].as_array_mut().unwrap().push(json!({"id":id,"kind":kind,"x":x,"y":y,"hp":max,"max":max,"atk":atk,"boss":role!="mob"&&role!="ambush","dead":false,"lane":lane,"role":role,"damage":{}}));
}
fn new_session(state: &AppState, ky: &Value) -> Value {
    let mut s = json!({"id":ky["id"],"kind":"vetnut","nativeRift":true,"human":true,"active":true,"training":false,"done":false,"won":false,"phase":"MO","stage":1,"stageName":"Mê cung năm lối","map":ky["map"],"khu":800_000_000+ky["day"].as_i64().unwrap().rem_euclid(100_000),"start":ky["start"],"moDen":ky["moDen"],"readyAt":ky["readyAt"],"battleEnd":ky["battleEnd"],"end":ky["battleEnd"],"homDen":0,"revision":0,"roster":[],"members":[],"mobs":[],"objectives":[],"doors":{"sanh":[0,0,0,0,0],"an":[0,0,0,0,0],"lo":[0,0,0,0,0]},"walls":{},"wallEpoch":0,"wallWarning":[],"cracks":[],"lanes":[],"riftLoot":[],"chestChannel":null,"chestOpenedBy":null,"eclipsePhase":"","eclipses":[],"nextAmbush":ky["readyAt"].as_i64().unwrap()+45_000,"ambushSerial":0,"heartbeat":ky["start"]});
    s["bossRewards"] = json!([]);
    s["trueLane"] = json!(roll(&s, "true-lane") % 5);
    let m = geometry(&s);
    for w in m["vn"]["bien"].as_array().unwrap() {
        s["walls"][w["id"].as_str().unwrap()] = json!(roll(&s, w["id"].as_str().unwrap()) % 10 < 3);
    }
    let mut cracks = m["vn"]["khe"].as_array().unwrap().clone();
    cracks.sort_by_key(|c| roll(&s, &format!("crack:{c}")));
    cracks.truncate(16);
    s["cracks"] = json!(cracks);
    let bosses = data()["constants"]["BOSS"].as_array().unwrap();
    let ordinary = data()["constants"]["QUAI"].as_array().unwrap();
    for k in 0..5 {
        let lane = &m["vn"]["lo"][k];
        s["lanes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"sealSince":0,"sealPeople":[],"resolved":false}));
        let door = m["vn"]["cuaSanh"][k].as_array().unwrap();
        let cell = door[0].as_u64().unwrap();
        let guard = if roll(&s, &format!("guard:{k}")) % 9 == 8 {
            "nhen_bach_ngoc"
        } else {
            bosses[(roll(&s, &format!("guard:{k}")) % 8) as usize]
                .as_str()
                .unwrap()
        };
        add_mob(
            state,
            &mut s,
            guard,
            (cell % 128) as f64 * 32.0 + door.len() as f64 * 16.0,
            (cell / 128) as f64 * 32.0 + 115.2,
            k,
            "guard",
        );
        let boss = bosses[(roll(&s, &format!("boss:{k}")) % 8) as usize]
            .as_str()
            .unwrap();
        add_mob(
            state,
            &mut s,
            boss,
            lane["boss"]["x"].as_f64().unwrap(),
            lane["boss"]["y"].as_f64().unwrap(),
            k,
            "boss",
        );
        let mut points = lane["o"].as_array().unwrap().clone();
        points.sort_by_key(|p| roll(&s, &format!("spawn:{k}:{p}")));
        for (g, p) in points.iter().take(6).enumerate() {
            let count = 2 + roll(&s, &format!("group:{k}:{g}")) % 2;
            for j in 0..count {
                let kind = ordinary[(roll(&s, &format!("mob:{k}:{g}:{j}")) % 5) as usize]
                    .as_str()
                    .unwrap();
                add_mob(
                    state,
                    &mut s,
                    kind,
                    p["x"].as_f64().unwrap(),
                    p["y"].as_f64().unwrap(),
                    k,
                    "mob",
                );
            }
        }
    }
    let mut times = vec![180_000 + (roll(&s, "eclipse:0") % 301) * 1000];
    if roll(&s, "eclipse-count") % 2 == 1 {
        times.push((times[0] + 240_000 + (roll(&s, "eclipse:1") % 301) * 1000).min(1_020_000));
    }
    s["eclipses"] = json!(times);
    s
}

fn grant_owned(state: &AppState, p: &mut OnlinePlayer) {
    if p.id != p.user_id || !state.accounts.contains_key(&p.user_id) {
        return;
    }
    if let Err(error) = crate::systems::combat::recover_vetnut_owned(state, &mut p.save, &p.id) {
        tracing::error!(%error, player=%p.id, "Cannot recover durable Rift ownership");
        return;
    }
    let owned = p.save["flags"]["vetnutOwned"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    if owned.is_empty() {
        return;
    }
    if !p.save["flags"]["vetnutClaimed"].is_object() {
        p.save["flags"]["vetnutClaimed"] = json!({});
    }
    for (id, row) in owned {
        if p.save["flags"]["vetnutClaimed"][&id] == true {
            continue;
        }
        let item = row["id"].as_str().unwrap_or("");
        let n = row["n"].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32;
        if n == 0 {
            continue;
        }
        if item == "linh_thach" {
            add_stones(&mut p.save, n as i64);
        } else if crate::systems::inventory::can_add_bag_items(state, &p.save, &[(item, n)]) {
            super::super::public_rules::add_bound(&mut p.save, item, n);
        } else {
            continue;
        }
        p.save["flags"]["vetnutClaimed"][&id] = json!(true);
        send_to_player(
            p,
            &json!({"op":"vetnut","act":"nhat","text":format!("{n} {item}"),"lon":item!="linh_thach"}),
        );
    }
}
fn enter(state: &AppState, room: &mut MapRoom, id: &str, now: i64) -> Value {
    let p = &room.players[id];
    let ky = calendar(now);
    if p.id != p.user_id || !state.accounts.contains_key(&p.user_id) {
        return fail("Chỉ nhân vật người chơi thật được tham dự.");
    }
    if managed(p) && p.save[SAVE]["id"] == ky["id"] && p.save[SAVE]["active"] == true {
        return json!({"ok":true});
    }
    if now < ky["start"].as_i64().unwrap() || now >= ky["moDen"].as_i64().unwrap() {
        return fail("Vết nứt chưa mở hoặc đã đóng cửa.");
    }
    let con = room
        .social_runtime
        .get("__vetnut_connections")
        .and_then(|v| v.get(id))
        .cloned()
        .unwrap_or(Value::Null);
    let Some(ip) = con["ip"].as_str().filter(|v| !v.is_empty()) else {
        return fail("Chưa xác minh được kết nối mạng.");
    };
    if con["protocol"].as_u64().unwrap_or(0) < 18 {
        return fail("Bản game cũ — cập nhật để vào Vết Nứt.");
    }
    let network = format!("{:x}", Sha256::digest(ip.as_bytes()));
    let nut = entrance(state, &ky);
    if p.map_id != nut["map"].as_str().unwrap_or("")
        || (p.x - nut["x"].as_f64().unwrap()).hypot(p.y - nut["y"].as_f64().unwrap()) > 72.0
    {
        return fail("Lại gần vết nứt hơn nữa.");
    }
    if !crate::systems::inventory::realm_at_least(
        p.save["realm"].as_str().unwrap_or(""),
        "luyen_khi_13",
    ) {
        return fail("Cần Luyện Khí tầng 13 trở lên.");
    }
    if !alive(p)
        || p.duel_target_id.is_some()
        || (p.last_combat_ms > 0 && now - p.last_combat_ms < 30_000)
    {
        return fail("Đang trọng thương hoặc giao chiến.");
    }
    if p.save[SAVE]["active"] == true {
        return fail("Đang ở trận khác.");
    }
    if let Err(why) = allowed(state, p, spec("vetnut").unwrap(), now) {
        return fail(why);
    }
    let mut s = latest(state, room, &ky["id"]).unwrap_or_else(|| new_session(state, &ky));
    if mi(&s, id).is_some() {
        return fail("Hôm nay đã vào lượt này rồi.");
    }
    if s["roster"].as_array().unwrap().len() >= 169 {
        return fail("Vết nứt đã đủ 169 người.");
    }
    if s["roster"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["network"] == network)
        .count()
        >= 3
    {
        return fail("Cùng địa chỉ mạng đã có 3 người vào.");
    }
    if crate::systems::combat::bag_item_count(&p.save, "hu_khong_lenh") == 0 {
        return fail("Cần một Hư Không Lệnh.");
    }
    let p = room.players.get_mut(id).unwrap();
    grant_owned(state, p);
    crate::systems::combat::remove_bag_item(&mut p.save, "hu_khong_lenh", 1);
    if !p.save["flags"].is_object() {
        p.save["flags"] = json!({});
    }
    if !p.save["flags"]["activity_daily"].is_object() {
        p.save["flags"]["activity_daily"] = json!({});
    }
    p.save["flags"]["activity_daily"]["vetnut"] = json!({"day":day(now),"n":1,"event":s["id"]});
    let side = sect_id(state, p);
    s["roster"].as_array_mut().unwrap().push(json!({"id":id,"name":p.name,"side":side,"network":network,"lives":3,"left":false,"contribution":0,"bossDamage":0,"kills":0,"deaths":0,"lastDown":0,"respawnAt":0,"pullUntil":0,"lastSeen":now,"x":p.x,"y":p.y,"lastPickup":0,"channel":null}));
    s["members"] = json!(s["roster"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| json!({"id":m["id"],"name":m["name"]}))
        .collect::<Vec<_>>());
    p.save[SAVE] = json!({"id":s["id"],"return":{"mapId":p.map_id,"khu":p.khu,"tx":(p.x/32.0).floor(),"ty":(p.y/32.0).floor()},"rewarded":true});
    p.fly = 0;
    p.do_sat = false;
    p.invuln_until_ms = now + 4000;
    revision(room, &mut s);
    let p = room.players.get_mut(id).unwrap();
    let (x, y) = spawn_point(&s);
    p.save[SAVE]["pendingWarp"] =
        json!({"mapId":s["map"],"khu":s["khu"],"tx":(x/32.0).floor(),"ty":(y/32.0).floor()});
    entry_packet(p, &s, now);
    json!({"ok":true})
}
fn carriers(s: &Value) -> Value {
    let mut out = json!({});
    for l in s["riftLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| l["owner"].is_null())
    {
        if let Some(id) = l["carrier"].as_str() {
            if !out[id].is_array() {
                out[id] = json!([]);
            }
            out[id].as_array_mut().unwrap().push(json!({"id":l["id"],"item":l["item"],"n":l["n"],"den":l["heldAt"].as_i64().unwrap_or(0)+20_000}));
        }
    }
    out
}
fn entry_packet(p: &OnlinePlayer, s: &Value, now: i64) {
    let m = member(s, &p.id).cloned().unwrap_or(Value::Null);
    let eclipse_end = s["eclipsePhase"]
        .as_str()
        .and_then(|p| p.strip_prefix("toi:"))
        .and_then(|t| t.parse::<i64>().ok())
        .map(|t| s["readyAt"].as_i64().unwrap_or(0) + t + 20_000)
        .filter(|t| *t > now);
    send_to_player(
        p,
        &json!({"op":"vetnut","act":"vao","serverNow":now,"map":s["map"],"tt":s["phase"],"t0":s["readyAt"],"den":s["battleEnd"],"homDen":s["homDen"],"moDen":s["moDen"],"mang":m["lives"],"vao":s["roster"].as_array().map(Vec::len).unwrap_or(0),"cua":s["doors"],"bien":s["walls"],"khe":s["cracks"],"homVan":s["chestChannel"],"hoiSinhDen":m["respawnAt"],"khienDen":p.invuln_until_ms,"cam":carriers(s),"nt":eclipse_end.map(|den|json!({"den":den}))}),
    );
}
fn drop_carried(s: &mut Value, id: &str, x: f64, y: f64, now: i64) {
    for l in s["riftLoot"].as_array_mut().into_iter().flatten() {
        if l["carrier"] == id && l["owner"].is_null() {
            l["carrier"] = Value::Null;
            l["heldAt"] = Value::Null;
            l["x"] = json!(x);
            l["y"] = json!(y);
            l["hotUntil"] = json!(now + 1200);
        }
        if let Some(e) = l["entries"].as_object_mut() {
            e.remove(id);
        }
    }
    if let Some(i) = mi(s, id) {
        s["roster"][i]["channel"] = Value::Null;
    }
}
fn record_down(s: &mut Value, p: &mut OnlinePlayer, now: i64) -> bool {
    let Some(i) = mi(s, &p.id) else {
        return false;
    };
    if alive(p)
        || s["roster"][i]["respawnAt"].as_i64().unwrap_or(0) > 0
        || s["roster"][i]["lives"].as_u64().unwrap_or(0) == 0
    {
        return false;
    }
    let lives = s["roster"][i]["lives"]
        .as_u64()
        .unwrap_or(0)
        .saturating_sub(1);
    s["roster"][i]["lives"] = json!(lives);
    s["roster"][i]["deaths"] = json!(s["roster"][i]["deaths"].as_u64().unwrap_or(0) + 1);
    s["roster"][i]["respawnAt"] = json!(now + 8000);
    p.downed = true;
    p.downed_until_ms = now + 8000;
    drop_carried(s, &p.id, p.x, p.y, now);
    send_to_player(
        p,
        &json!({"op":"vetnut","act":if lives==0{"het"}else{"guc"},"den":now+8000,"mang":lives}),
    );
    true
}
pub(super) fn record_activity_damage(
    room: &mut MapRoom,
    a: &str,
    b: &str,
    dealt: f64,
    killed: bool,
    now: i64,
) {
    if !dealt.is_finite() || dealt <= 0.0 {
        return;
    }
    let Some(p) = room.players.get(a) else {
        return;
    };
    if !managed(p) {
        return;
    }
    let mut s = p.save[SAVE].clone();
    if !room
        .players
        .get(b)
        .is_some_and(|p| p.save[SAVE]["id"] == s["id"])
    {
        return;
    }
    if killed && record_down(&mut s, room.players.get_mut(b).unwrap(), now) {
        if let Some(i) = mi(&s, a) {
            s["roster"][i]["kills"] = json!(s["roster"][i]["kills"].as_u64().unwrap_or(0) + 1);
        }
    }
    revision(room, &mut s);
}
pub(super) fn record_enemy_damage(s: &mut Value, id: &str, kind: &str, loss: f64, now: i64) {
    if s["nativeRift"] != true || !loss.is_finite() || loss <= 0.0 {
        return;
    }
    if let Some(i) = mi(s, id) {
        s["roster"][i]["contribution"] =
            json!((s["roster"][i]["contribution"].as_f64().unwrap_or(0.0) + loss).min(1e15));
    }
    super::super::rank::record_encounter_hit(s, id, kind, loss, now);
}
fn settle_boss(state: &AppState, room: &mut MapRoom, s: &mut Value, index: usize) {
    let mob = s["mobs"][index].clone();
    if mob["role"] != "boss" || mob["dead"] != true || mob["bossSettled"] == true {
        return;
    }
    s["mobs"][index]["bossSettled"] = json!(true);
    let mut ranked: Vec<_> = mob["damage"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(id, damage)| {
            let damage = damage.as_f64()?;
            (damage.is_finite()
                && damage > 0.0
                && member(s, id).is_some_and(|m| m["left"] != true)
                && state.accounts.contains_key(id))
            .then(|| (id.clone(), damage))
        })
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if !s["bossRewards"].is_array() {
        s["bossRewards"] = json!([]);
    }
    for (rank, (id, damage)) in ranked.into_iter().take(BOSS_STONES.len()).enumerate() {
        let receipt = format!("{}:top:{}", mob["id"].as_str().unwrap(), rank + 1);
        let n = BOSS_STONES[rank];
        s["bossRewards"].as_array_mut().unwrap().push(json!({"id":receipt,"item":"linh_thach","n":n,"owner":id,"boss":mob["id"],"damage":damage,"rank":rank+1}));
        let row = json!({"id":"linh_thach","n":n,"event":s["id"]});
        // Every winner has a durable, pointer-independent inbox, including an
        // online exhausted player who started another activity before death.
        let inboxes = room
            .social_runtime
            .entry("__combat_vetnut_inboxes".into())
            .or_insert_with(|| json!({}));
        if !inboxes[&id].is_object() {
            inboxes[&id] = json!({});
        }
        if !inboxes[&id]["vetnutOwned"].is_object() {
            inboxes[&id]["vetnutOwned"] = json!({});
        }
        inboxes[&id]["vetnutOwned"][&receipt] = row.clone();
        // The combat transaction merges these inbox entries under the account
        // lock; a whole offline save must never replace unrelated progress.
        if !room.players.contains_key(&id) && !state.online_users.contains_key(&id) {
            let staged = room
                .social_runtime
                .entry("__combat_offline_saves".into())
                .or_insert_with(|| json!({}));
            if !staged[&id].is_object() {
                staged[&id] = json!({});
            }
            if !staged[&id]["vetnutOwned"].is_object() {
                staged[&id]["vetnutOwned"] = json!({});
            }
            staged[&id]["vetnutOwned"][&receipt] = row;
        }
    }
}
fn hit_inner(state: &AppState, room: &mut MapRoom, a: &str, e: &str, damage: f64, now: i64) {
    let Some(p) = room.players.get(a) else {
        return;
    };
    if !valid(p, now) || !alive(p) || !damage.is_finite() || damage <= 0.0 {
        return;
    }
    let mut s = latest(state, room, &p.save[SAVE]["id"]).unwrap_or_else(|| p.save[SAVE].clone());
    let Some(i) = s["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .position(|m| m["id"] == e && m["dead"] != true)
    else {
        return;
    };
    if !room.enemies.get(e).is_some_and(|e| !e.dead) {
        return;
    }
    let m = s["mobs"][i].clone();
    let lane = m["lane"].as_u64().unwrap_or(0) as usize;
    if m["role"] != "guard" && s["doors"]["sanh"][lane] != 1 {
        return;
    }
    let before = m["hp"].as_f64().unwrap_or(0.0);
    let loss = before.min(damage).max(0.0);
    if loss <= 0.0 {
        return;
    }
    let hp = before - loss;
    s["mobs"][i]["hp"] = json!(hp);
    s["mobs"][i]["dead"] = json!(hp <= 0.0);
    s["mobs"][i]["damage"][a] = json!(s["mobs"][i]["damage"][a].as_f64().unwrap_or(0.0) + loss);
    record_enemy_damage(&mut s, a, m["kind"].as_str().unwrap_or(""), loss, now);
    if m["boss"] == true {
        if let Some(pi) = mi(&s, a) {
            s["roster"][pi]["bossDamage"] =
                json!(s["roster"][pi]["bossDamage"].as_f64().unwrap_or(0.0) + loss);
        }
    }
    if hp <= 0.0 && m["role"] == "guard" {
        s["doors"]["sanh"][lane] = json!(1);
        broadcast_room(
            room,
            &json!({"op":"vetnut","act":"cua","sanh":s["doors"]["sanh"],"an":s["doors"]["an"],"lo":s["doors"]["lo"]}),
        );
    }
    if let Some(target) = room.enemies.get_mut(e) {
        target.hp = hp;
        target.dead = hp <= 0.0;
        if target.dead {
            target.state = "dead".into();
            target.respawn_at_ms = i64::MAX;
        }
    }
    broadcast_room(
        room,
        &json!({"op":"hit","id":e,"dmg":loss.round() as i64,"by":a}),
    );
    if hp <= 0.0 {
        broadcast_room(room, &json!({"op":"kill","id":e,"by":a,"exp":0}));
        settle_boss(state, room, &mut s, i);
    }
    revision(room, &mut s);
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == s["id"])
    {
        grant_owned(state, p);
    }
}
pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    a: &str,
    e: &str,
    damage: f64,
    now: i64,
) -> Option<bool> {
    if !room.players.get(a).is_some_and(managed) {
        return None;
    }
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        hit_inner(state, room, a, e, damage, now);
        return Some(true);
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(true);
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    hit_inner(state, &mut draft.room, a, e, damage, now);
    draft.publish(state, room, "vetnut.hit");
    Some(true)
}
pub(super) fn reward_rows(_state: &AppState, s: &Value) -> Option<Vec<Value>> {
    (s["nativeRift"] == true).then(Vec::new)
}
pub(super) fn complete_stage(_state: &AppState, s: &mut Value, _now: i64) -> bool {
    s["nativeRift"] == true
}

fn loot_action(room: &mut MapRoom, id: &str, loot: &str, now: i64) -> Value {
    let p = &room.players[id];
    if !valid(p, now) || !alive(p) || p.save[SAVE]["phase"] != "HOM" {
        return fail("Lúc này không nhặt được.");
    }
    let mut s = p.save[SAVE].clone();
    let Some(pi) = mi(&s, id) else {
        return fail("Không có trong danh sách.");
    };
    if s["roster"][pi]["contribution"].as_f64().unwrap_or(0.0) <= 0.0 {
        return fail("Chưa góp sức trong lượt này.");
    }
    let Some(li) = s["riftLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .position(|l| {
            l["id"] == loot && l["owner"].is_null() && l["carrier"].is_null() && l["drawn"] != true
        })
    else {
        return fail("Món đồ không còn trên đất.");
    };
    let l = s["riftLoot"][li].clone();
    if l["sealed"] == true {
        return fail("Đứng trong vòng sáng để có tên bốc thăm.");
    }
    if now < l["hotUntil"].as_i64().unwrap_or(i64::MAX) {
        return fail("Quang Cầu còn nóng.");
    }
    if now - s["roster"][pi]["lastPickup"].as_i64().unwrap_or(0) < 350 {
        return fail("Chậm tay một chút.");
    }
    if (p.x - l["x"].as_f64().unwrap_or(0.0)).hypot(p.y - l["y"].as_f64().unwrap_or(0.0)) > 40.0
        || region(geometry(&s), p.x, p.y) != 7
    {
        return fail("Đứng sát món đồ hơn nữa.");
    }
    s["roster"][pi]["lastPickup"] = json!(now);
    if l["item"] == "linh_thach" {
        if p.state != "idle" {
            return fail("Cần đứng yên vận Linh Thạch.");
        }
        if currency_channel_valid(room, &s, &s["roster"][pi], now) {
            return fail("Đang vận.");
        }
        if s["roster"].as_array().into_iter().flatten().any(|m| {
            m["id"] != id && m["channel"]["id"] == loot && currency_channel_valid(room, &s, m, now)
        }) {
            return fail("Người khác đang vận đống này.");
        }
        // Retire invalid locks before assigning this pile. A mover must not
        // regain an old lock by returning before the next world tick.
        let stale: Vec<_> = s["roster"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                m["channel"].is_object()
                    && (m["id"] == id || m["channel"]["id"] == loot)
                    && !currency_channel_valid(room, &s, m, now)
            })
            .map(|(i, _)| i)
            .collect();
        for i in stale {
            if let Some(p) = s["roster"][i]["id"]
                .as_str()
                .and_then(|id| room.players.get(id))
            {
                send_to_player(
                    p,
                    &json!({"op":"vetnut","act":"vanHuy","why":"Đã ngừng vận."}),
                );
            }
            s["roster"][i]["channel"] = Value::Null;
        }
        s["roster"][pi]["channel"] = json!({"id":loot,"since":now,"x":p.x,"y":p.y});
        send_to_player(
            p,
            &json!({"op":"vetnut","act":"van","pileId":loot,"ms":1000}),
        );
    } else {
        s["riftLoot"][li]["carrier"] = json!(id);
        s["riftLoot"][li]["heldAt"] = json!(now);
        send_to_player(
            p,
            &json!({"op":"vetnut","act":"camMoi","text":l["item"],"lon":false,"dau":true}),
        );
    }
    revision(room, &mut s);
    publish_channels(room, &s, now);
    json!({"ok":true})
}
fn currency_channel_valid(room: &MapRoom, s: &Value, m: &Value, now: i64) -> bool {
    let c = &m["channel"];
    let Some(id) = m["id"].as_str() else {
        return false;
    };
    let Some(p) = room.players.get(id) else {
        return false;
    };
    s["phase"] == "HOM"
        && m["left"] != true
        && m["lives"].as_u64().unwrap_or(0) > 0
        && c["id"].is_string()
        && valid(p, now)
        && alive(p)
        && p.state == "idle"
        && p.save[SAVE]["id"] == s["id"]
        && (p.x - c["x"].as_f64().unwrap_or(f64::INFINITY))
            .hypot(p.y - c["y"].as_f64().unwrap_or(f64::INFINITY))
            <= 6.0
        && s["riftLoot"].as_array().into_iter().flatten().any(|l| {
            l["id"] == c["id"]
                && l["item"] == "linh_thach"
                && l["owner"].is_null()
                && l["carrier"].is_null()
                && l["drawn"] != true
        })
}
fn publish_channels(room: &mut MapRoom, s: &Value, now: i64) {
    let old = room
        .social_runtime
        .get("vetnut_channel_view")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let mut next = json!({});
    for observer in room.players.values().filter(|p| valid(p, now)) {
        let mut view = json!({});
        for m in s["roster"].as_array().into_iter().flatten() {
            let Some(id) = m["id"].as_str() else { continue };
            if id == observer.id || !currency_channel_valid(room, s, m, now) {
                continue;
            }
            let target = &room.players[id];
            if observer.save[SAVE]["id"] != s["id"]
                || observer.map_id != room.map_id
                || target.map_id != room.map_id
                || observer.khu != room.khu
                || target.khu != room.khu
                || point_visible(room, observer, target.x, target.y, now) != Some(true)
            {
                continue;
            }
            view[id] = m["channel"]["since"].clone();
            if old[&observer.id][id] != view[id] {
                let remaining = (m["channel"]["since"].as_i64().unwrap_or(now) + 1000 - now).max(1);
                send_to_player(
                    observer,
                    &json!({"op":"vetnut","act":"vanNguoi","id":id,"ms":remaining}),
                );
            }
        }
        if let Some(previous) = old[&observer.id].as_object() {
            for id in previous.keys().filter(|id| view.get(*id).is_none()) {
                send_to_player(
                    observer,
                    &json!({"op":"vetnut","act":"vanNguoi","id":id,"ms":0}),
                );
            }
        }
        next[&observer.id] = view;
    }
    room.social_runtime
        .insert("vetnut_channel_view".into(), next);
}
fn add_loot(s: &mut Value, item: &str, n: u64, sealed: bool, x: f64, y: f64, now: i64) {
    let i = s["riftLoot"].as_array().unwrap().len();
    let id = format!("{}:loot:{i}", s["id"].as_str().unwrap());
    let angle = i as f64 * 2.399963229728653;
    let radius = 32.0 + (i % 4) as f64 * 24.0;
    let (mut lx, mut ly) = (x + angle.cos() * radius, y + angle.sin() * radius);
    if region(geometry(s), lx, ly) != 7 {
        lx = x;
        ly = y;
    }
    s["riftLoot"].as_array_mut().unwrap().push(json!({"id":id,"item":item,"n":n,"x":lx,"y":ly,"owner":null,"carrier":null,"sealed":sealed,"hotUntil":now+1200,"drawAt":now+9000+(i as i64%4)*4500,"entries":{},"drawn":false}));
}
fn chest_loot(s: &mut Value, now: i64) {
    if !s["riftLoot"].as_array().unwrap().is_empty() {
        return;
    }
    let m = geometry(s);
    let x = m["vn"]["ruong"]["x"].as_f64().unwrap();
    let y = m["vn"]["ruong"]["y"].as_f64().unwrap();
    let pool = &data()["constants"]["HOM_CONG_BO"];
    for item in pool["moiKy"].as_array().unwrap() {
        add_loot(s, item.as_str().unwrap(), 1, true, x, y, now);
    }
    for item in pool["coThe"].as_array().unwrap() {
        if roll(s, &format!("optional:{item}")) % 4 == 0 {
            add_loot(s, item.as_str().unwrap(), 1, true, x, y, now);
        }
    }
    if roll(s, "rare") % 1000 == 0 {
        add_loot(s, "van_xich_nhat_tuyen", 1, true, x, y, now);
    }
    // One event per VN day: its finite 5..10 global herb budget lives here,
    // never in individual saves or repeated per entrant.
    let herbs = 5 + roll(s, "daily-herbs") % 6;
    for _ in 0..herbs {
        add_loot(s, "toai_khong_linh_chi", 1, true, x, y, now);
    }
    for i in 0..12 {
        let n = 50 + roll(s, &format!("stones:{i}")) % 101;
        add_loot(s, "linh_thach", n, false, x, y, now);
    }
    for item in ["phong_song_duc", "bao_menh_phu", "yeu_huyet_cap_4"] {
        add_loot(s, item, 1, false, x, y, now);
    }
}
fn loot_tick(room: &mut MapRoom, s: &mut Value, now: i64) {
    let count = s["riftLoot"].as_array().map(Vec::len).unwrap_or(0);
    for li in 0..count {
        let l = s["riftLoot"][li].clone();
        if !l["owner"].is_null() || l["drawn"] == true {
            continue;
        }
        if let Some(id) = l["carrier"].as_str() {
            let p = room.players.get(id);
            if p.is_none_or(|p| !alive(p) || !valid(p, now) || region(geometry(s), p.x, p.y) != 7) {
                let m = member(s, id);
                let x = m
                    .and_then(|m| m["x"].as_f64())
                    .unwrap_or(l["x"].as_f64().unwrap_or(0.0));
                let y = m
                    .and_then(|m| m["y"].as_f64())
                    .unwrap_or(l["y"].as_f64().unwrap_or(0.0));
                drop_carried(s, id, x, y, now);
            } else if now >= l["heldAt"].as_i64().unwrap_or(i64::MAX) + 20_000 {
                s["riftLoot"][li]["owner"] = json!(id);
                s["riftLoot"][li]["carrier"] = Value::Null;
            }
            continue;
        }
        if l["sealed"] != true {
            continue;
        }
        let mut nearby: Vec<_> = room
            .players
            .values()
            .filter(|p| {
                valid(p, now)
                    && alive(p)
                    && p.state == "idle"
                    && p.save[SAVE]["id"] == s["id"]
                    && region(geometry(s), p.x, p.y) == 7
                    && (p.x - l["x"].as_f64().unwrap()).hypot(p.y - l["y"].as_f64().unwrap())
                        <= 72.0
                    && member(s, &p.id)
                        .is_some_and(|m| m["contribution"].as_f64().unwrap_or(0.0) > 0.0)
            })
            .map(|p| (p.id.clone(), p.x, p.y))
            .collect();
        nearby.sort_by(|a, b| a.0.cmp(&b.0));
        let ids: std::collections::HashSet<_> = nearby.iter().map(|p| p.0.clone()).collect();
        if let Some(e) = s["riftLoot"][li]["entries"].as_object_mut() {
            e.retain(|id, _| ids.contains(id));
        }
        for (id, x, y) in nearby {
            let entry = s["riftLoot"][li]["entries"][&id].clone();
            if entry.is_null()
                || (x - entry["x"].as_f64().unwrap_or(x))
                    .hypot(y - entry["y"].as_f64().unwrap_or(y))
                    > 6.0
            {
                s["riftLoot"][li]["entries"][&id] = json!({"since":now,"x":x,"y":y});
            }
        }
        if now >= l["drawAt"].as_i64().unwrap_or(i64::MAX) {
            let mut candidates: Vec<_> = s["riftLoot"][li]["entries"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, e)| now - e["since"].as_i64().unwrap_or(now) >= 3000)
                .filter_map(|(id, _)| {
                    member(s, id)
                        .and_then(|m| m["contribution"].as_f64())
                        .filter(|n| n.is_finite() && *n > 0.0)
                        .map(|n| (id.clone(), n))
                })
                .collect();
            candidates.sort_by(|a, b| a.0.cmp(&b.0));
            let total: f64 = candidates.iter().map(|c| c.1).sum();
            let mut cursor = (roll(s, l["id"].as_str().unwrap()) as f64 / u64::MAX as f64) * total;
            let mut winner = None;
            for (id, w) in candidates {
                cursor -= w;
                if cursor <= 0.0 {
                    winner = Some(id);
                    break;
                }
            }
            if let Some(id) = winner {
                s["riftLoot"][li]["carrier"] = json!(id);
                s["riftLoot"][li]["heldAt"] = json!(now);
                broadcast_room(
                    room,
                    &json!({"op":"vetnut","act":"phongBoc","id":l["id"],"ten":id,"so":ids.len()}),
                );
                if let Some(p) = room.players.get(&id) {
                    send_to_player(
                        p,
                        &json!({"op":"vetnut","act":"phongBoc","id":l["id"],"ten":p.name,"so":ids.len(),"trung":true}),
                    );
                }
            } else {
                s["riftLoot"][li]["drawAt"] = json!(now + 4500);
            }
        }
    }
    let ids: Vec<_> = s["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["channel"].is_object())
        .filter_map(|m| m["id"].as_str().map(str::to_owned))
        .collect();
    for id in ids {
        let Some(pi) = mi(s, &id) else {
            continue;
        };
        let c = s["roster"][pi]["channel"].clone();
        let Some(lid) = c["id"].as_str() else {
            continue;
        };
        let li = s["riftLoot"]
            .as_array()
            .unwrap()
            .iter()
            .position(|l| l["id"] == lid && l["owner"].is_null() && l["carrier"].is_null());
        let ok = currency_channel_valid(room, s, &s["roster"][pi], now);
        if !ok {
            s["roster"][pi]["channel"] = Value::Null;
            if let Some(p) = room.players.get(&id) {
                send_to_player(
                    p,
                    &json!({"op":"vetnut","act":"vanHuy","why":"Đã ngừng vận."}),
                );
            }
        } else if now >= c["since"].as_i64().unwrap_or(i64::MAX) + 1000 {
            s["riftLoot"][li.unwrap()]["owner"] = json!(id);
            s["roster"][pi]["channel"] = Value::Null;
            send_to_player(&room.players[&id], &json!({"op":"vetnut","act":"vanXong"}));
        }
    }
}
fn seals_and_chest(room: &mut MapRoom, s: &mut Value, now: i64) {
    if s["phase"] != "DANG" {
        return;
    }
    let map = geometry(s);
    for k in 0..5 {
        if s["lanes"][k]["resolved"] == true {
            continue;
        }
        let boss_dead = s["mobs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["lane"] == k && m["role"] == "boss" && m["dead"] == true);
        if !boss_dead {
            continue;
        }
        let mut used = std::collections::HashSet::new();
        let mut people = Vec::new();
        for pile in map["vn"]["lo"][k]["tru"].as_array().unwrap() {
            let mut ids: Vec<_> = room
                .players
                .values()
                .filter(|p| {
                    valid(p, now)
                        && alive(p)
                        && p.state == "idle"
                        && p.save[SAVE]["id"] == s["id"]
                        && !used.contains(&p.id)
                        && (p.x - pile["x"].as_f64().unwrap())
                            .hypot(p.y - pile["y"].as_f64().unwrap())
                            <= 24.0
                })
                .map(|p| p.id.clone())
                .collect();
            ids.sort();
            if let Some(id) = ids.first() {
                used.insert(id.clone());
                people.push(id.clone());
            }
        }
        let since = s["lanes"][k]["sealSince"].as_i64().unwrap_or(0);
        let changed = s["lanes"][k]["sealPeople"] != json!(people)
            || people.iter().any(|id| {
                let o = &s["lanes"][k]["sealOrigins"][id];
                room.players.get(id).is_none_or(|p| {
                    o["x"]
                        .as_f64()
                        .zip(o["y"].as_f64())
                        .is_none_or(|(x, y)| (p.x - x).hypot(p.y - y) > 6.0)
                })
            });
        if people.len() != 3 || changed {
            s["lanes"][k]["sealSince"] = json!(if people.len() == 3 { now } else { 0 });
            s["lanes"][k]["sealPeople"] = json!(people);
            s["lanes"][k]["sealOrigins"] = json!({});
            for id in &people {
                let p = &room.players[id];
                s["lanes"][k]["sealOrigins"][id] = json!({"x":p.x,"y":p.y});
            }
        }
        let elapsed = if since > 0 && !changed && people.len() == 3 {
            now - since
        } else {
            0
        };
        broadcast_room(
            room,
            &json!({"op":"vetnut","act":"an","k":k,"so":people.len(),"pt":(elapsed as f64/3000.0).clamp(0.0,1.0)}),
        );
        if elapsed >= 3000 {
            s["lanes"][k]["resolved"] = json!(true);
            let pass = s["trueLane"] == k;
            s["doors"]["an"][k] = json!(if pass { 1 } else { 2 });
            s["doors"]["lo"][k] = json!(if pass { 1 } else { 2 });
            broadcast_room(
                room,
                &json!({"op":"vetnut","act":"lo","k":k,"kq":if pass{"thong"}else{"cut"}}),
            );
            if !pass {
                let mut added = Vec::new();
                for cut in map["vn"]["lo"][k]["cut"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .take(28)
                {
                    let cell = cut["ty"].as_u64().unwrap() * 128 + cut["tx"].as_u64().unwrap();
                    if !s["cracks"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|c| c.as_u64() == Some(cell))
                    {
                        s["cracks"].as_array_mut().unwrap().push(json!(cell));
                        added.push(cell);
                    }
                }
                broadcast_room(room, &json!({"op":"vetnut","act":"khe","them":added}));
            }
            broadcast_room(
                room,
                &json!({"op":"vetnut","act":"cua","sanh":s["doors"]["sanh"],"an":s["doors"]["an"],"lo":s["doors"]["lo"]}),
            );
        }
    }
    let chest = &map["vn"]["ruong"];
    let eligible = |p: &OnlinePlayer| {
        valid(p, now)
            && alive(p)
            && p.state == "idle"
            && p.save[SAVE]["id"] == s["id"]
            && s["doors"]["an"].as_array().unwrap().iter().any(|v| v == 1)
            && region(map, p.x, p.y) == 7
            && (p.x - chest["x"].as_f64().unwrap()).hypot(p.y - chest["y"].as_f64().unwrap())
                <= 60.0
            && member(s, &p.id).is_some_and(|m| m["contribution"].as_f64().unwrap_or(0.0) > 0.0)
    };
    let c = s["chestChannel"].clone();
    if let Some(id) = c["id"].as_str() {
        if !room.players.get(id).is_some_and(|p| {
            eligible(p)
                && (p.x - c["x"].as_f64().unwrap()).hypot(p.y - c["y"].as_f64().unwrap()) <= 6.0
        }) {
            s["chestChannel"] = Value::Null;
            broadcast_room(
                room,
                &json!({"op":"vetnut","act":"hom","huy":true,"id":id,"why":"Đã ngừng mở Hòm."}),
            );
        } else if now >= c["den"].as_i64().unwrap_or(i64::MAX) {
            s["chestOpenedBy"] = json!(id);
            s["chestChannel"] = Value::Null;
            s["phase"] = json!("HOM");
            s["homDen"] = json!(now + 600_000);
            s["end"] = json!(now + 600_000);
            chest_loot(s, now);
            broadcast_room(
                room,
                &json!({"op":"vetnut","act":"hom","mo":true,"x":chest["x"],"y":chest["y"],"homDen":s["homDen"]}),
            );
        }
    } else {
        let mut players: Vec<_> = room
            .players
            .values()
            .filter(|p| eligible(p))
            .map(|p| p.id.clone())
            .collect();
        players.sort();
        if let Some(id) = players.first() {
            let p = &room.players[id];
            s["chestChannel"] = json!({"id":id,"ten":p.name,"den":now+8000,"x":p.x,"y":p.y});
            broadcast_room(
                room,
                &json!({"op":"vetnut","act":"hom","id":id,"ten":p.name,"den":now+8000}),
            );
        }
    }
}
fn walls_tick(room: &mut MapRoom, s: &mut Value, now: i64) {
    let ready = s["readyAt"].as_i64().unwrap();
    let epoch = ((now - ready).max(0) / 90_000) as u64;
    let warn = ready + (epoch as i64 + 1) * 90_000 - 5000;
    let map = geometry(s);
    if epoch > s["wallEpoch"].as_u64().unwrap_or(0) {
        for w in map["vn"]["bien"].as_array().unwrap() {
            let id = w["id"].as_str().unwrap();
            let occupied = room.players.values().any(|p| {
                w["cells"].as_array().unwrap().iter().any(|c| {
                    c.as_u64()
                        == Some((p.y / 32.0).floor() as u64 * 128 + (p.x / 32.0).floor() as u64)
                })
            });
            s["walls"][id] = json!(occupied || roll(s, &format!("wall:{epoch}:{id}")) % 10 < 3);
        }
        s["wallEpoch"] = json!(epoch);
        s["wallWarning"] = json!([]);
        broadcast_room(
            room,
            &json!({"op":"vetnut","act":"bien","mo":s["walls"],"canh":[],"den":0}),
        );
    }
    if now >= warn && s["wallWarning"].as_array().is_some_and(Vec::is_empty) {
        s["wallWarning"] = json!(map["vn"]["bien"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["id"].clone())
            .collect::<Vec<_>>());
        broadcast_room(
            room,
            &json!({"op":"vetnut","act":"bien","mo":s["walls"],"canh":s["wallWarning"],"den":warn+5000}),
        );
    }
}
fn environment_tick(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    let elapsed = now - s["readyAt"].as_i64().unwrap();
    let mut phase = String::new();
    let mut until = 0;
    for t in s["eclipses"].as_array().unwrap() {
        let t = t.as_i64().unwrap();
        if elapsed >= t - 5000 && elapsed < t {
            phase = format!("canh:{t}");
            until = s["readyAt"].as_i64().unwrap() + t;
        } else if elapsed >= t && elapsed < t + 20_000 {
            phase = format!("toi:{t}");
            until = s["readyAt"].as_i64().unwrap() + t + 20_000;
        }
    }
    if s["eclipsePhase"] != phase {
        let before = s["eclipsePhase"].as_str().unwrap_or("");
        let act = if phase.starts_with("canh") {
            "canh"
        } else if phase.starts_with("toi") {
            "toi"
        } else {
            "het"
        };
        if !phase.is_empty() || !before.is_empty() {
            broadcast_room(
                room,
                &json!({"op":"vetnut","act":"thuc","pha":act,"bat":until,"den":until}),
            );
        }
        s["eclipsePhase"] = json!(phase);
    }
    let dark = s["eclipsePhase"]
        .as_str()
        .is_some_and(|p| p.starts_with("toi"));
    if now >= s["nextAmbush"].as_i64().unwrap_or(i64::MAX) && s["phase"] == "DANG" {
        let serial = s["ambushSerial"].as_u64().unwrap_or(0) + 1;
        s["ambushSerial"] = json!(serial);
        s["nextAmbush"] =
            json!(now + 45_000 + (roll(s, &format!("ambush-wait:{serial}")) % 30_001) as i64);
        let living = s["mobs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["dead"] != true && m["role"] == "ambush")
            .count();
        let mut budget = 120usize.saturating_sub(living);
        let map = geometry(s);
        let mut players: Vec<_> = room
            .players
            .values()
            .filter(|p| {
                valid(p, now)
                    && alive(p)
                    && region(map, p.x, p.y) >= 1
                    && region(map, p.x, p.y) <= 5
            })
            .map(|p| (p.id.clone(), p.x, p.y))
            .collect();
        players.sort_by_key(|p| roll(s, &format!("ambush-player:{serial}:{}", p.0)));
        players.truncate(12);
        for (id, x, y) in players {
            let lane = region(map, x, y).saturating_sub(1) as usize;
            let mut points: Vec<_> = map["vn"]["lo"][lane]["o"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| {
                    let d = (p["x"].as_f64().unwrap() - x).hypot(p["y"].as_f64().unwrap() - y);
                    (192.0..=320.0).contains(&d)
                })
                .collect();
            points.sort_by_key(|p| roll(s, &format!("ambush-point:{serial}:{id}:{p}")));
            let n = (2 + roll(s, &format!("ambush-count:{serial}:{id}")) % 2) as usize
                * if dark { 2 } else { 1 };
            for p in points.into_iter().take(n.min(budget)) {
                let i = roll(s, &format!("ambush-kind:{serial}:{id}:{p}")) % 5;
                let kind = data()["constants"]["QUAI"][i as usize].as_str().unwrap();
                add_mob(
                    state,
                    s,
                    kind,
                    p["x"].as_f64().unwrap(),
                    p["y"].as_f64().unwrap(),
                    lane,
                    "ambush",
                );
                budget = budget.saturating_sub(1);
            }
        }
    }
    for enemy in room.enemies.values_mut() {
        let base = &state.world_data["ENEMY_DEFS"][&enemy.enemy_type];
        enemy.speed = base["speed"].as_f64().unwrap_or(65.0) * if dark { 1.3 } else { 1.0 };
    }
}
fn publish_loot(room: &mut MapRoom, s: &Value) {
    let current_cam = carriers(s);
    if room.social_runtime.get("vetnut_carrier_view") != Some(&current_cam) {
        let mut packet = current_cam.clone();
        if let Some(old) = room
            .social_runtime
            .get("vetnut_carrier_view")
            .and_then(Value::as_object)
        {
            for id in old.keys() {
                if packet.get(id).is_none() {
                    packet[id] = json!([]);
                }
            }
        }
        broadcast_room(room, &json!({"op":"vetnut","act":"cam","ng":packet}));
        room.social_runtime
            .insert("vetnut_carrier_view".into(), current_cam);
    }
    let drops:Vec<_>=s["riftLoot"].as_array().into_iter().flatten().filter(|l|l["owner"].is_null()&&l["carrier"].is_null()&&l["drawn"]!=true).map(|l|json!({"id":l["id"],"item":if l["item"]=="linh_thach"{json!("linh_thach")}else{json!("vn_quang_cau")},"n":if l["item"]=="linh_thach"{l["n"].clone()}else{json!(1)},"x":l["x"],"y":l["y"],"khoa":true,"vn":if l["item"]=="linh_thach"{1000}else{0},"cam":l["item"]!="linh_thach","an":l["item"]!="linh_thach","age":2,"pa":if l["sealed"]==true{json!([l["drawAt"],72])}else{Value::Null}})).collect();
    let next = json!(drops);
    if room.social_runtime.get("vetnut_loot_view") == Some(&next) {
        return;
    }
    let old = room
        .social_runtime
        .get("vetnut_loot_view")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for l in old {
        broadcast_room(room, &json!({"op":"loot_gone","id":l["id"]}));
    }
    if !drops.is_empty() {
        broadcast_room(room, &json!({"op":"loot","l":drops}));
    }
    let sealed: Vec<_> = s["riftLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| l["sealed"] == true && l["owner"].is_null() && l["carrier"].is_null())
        .map(|l| json!([l["id"], 3000, l["drawAt"]]))
        .collect();
    broadcast_room(room, &json!({"op":"vetnut","act":"phong","ds":sealed}));
    room.social_runtime.insert("vetnut_loot_view".into(), next);
}
fn finish(room: &mut MapRoom, s: &mut Value, now: i64) {
    s["phase"] = json!("KET");
    s["done"] = json!(true);
    s["active"] = json!(false);
    s["finishedAt"] = json!(now);
    for p in room
        .players
        .values()
        .filter(|p| p.save[SAVE]["id"] == s["id"])
    {
        let m = member(s, &p.id).cloned().unwrap_or(Value::Null);
        let owned: Vec<_> = s["riftLoot"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|l| l["owner"] == p.id)
            .collect();
        let stones: u64 = owned
            .iter()
            .filter(|l| l["item"] == "linh_thach")
            .map(|l| l["n"].as_u64().unwrap_or(0))
            .sum();
        let helpers = owned
            .iter()
            .filter(|l| l["item"] != "linh_thach" && l["sealed"] != true)
            .count();
        let large = owned.iter().filter(|l| l["sealed"] == true).count();
        send_to_player(
            p,
            &json!({"op":"vetnut","act":"ket","lyDo":if s["chestOpenedBy"].is_null(){"sup"}else{"het"},"hom":!s["chestOpenedBy"].is_null(),"moiRuong":member(s,s["chestOpenedBy"].as_str().unwrap_or("")).map(|m|m["name"].clone()),"nhat":{"linh_thach":stones,"phu":helpers,"lon":large},"sat":m["contribution"],"guc":m["deaths"],"ve":8000}),
        );
    }
}
fn tick_inner(state: &AppState, room: &mut MapRoom, now: i64) {
    let ids: std::collections::BTreeSet<_> = room
        .players
        .values()
        .filter(|p| {
            managed(p)
                && (p.save[SAVE]["active"] == true
                    || p.save[SAVE]["pendingWarp"].is_object()
                    || (p.save[SAVE]["map"] == p.map_id
                        && p.save[SAVE]["khu"].as_u64() == Some(p.khu as u64)))
        })
        .filter_map(|p| p.save[SAVE]["id"].as_str().map(str::to_owned))
        .collect();
    for event in ids {
        let Some(mut s) = latest(state, room, &json!(event)) else {
            continue;
        };
        let before = s.clone();
        if now - s["heartbeat"].as_i64().unwrap_or(now) > 1500 {
            s["chestChannel"] = Value::Null;
            for member in s["roster"].as_array_mut().into_iter().flatten() {
                member["channel"] = Value::Null;
            }
            for lane in s["lanes"].as_array_mut().into_iter().flatten() {
                lane["sealSince"] = json!(0);
                lane["sealPeople"] = json!([]);
                lane["sealOrigins"] = json!({});
            }
            for loot in s["riftLoot"].as_array_mut().into_iter().flatten() {
                loot["entries"] = json!({});
            }
        }
        sync(room, &s);
        let native_room = s["map"] == room.map_id && s["khu"].as_u64() == Some(room.khu as u64);
        if s["done"] != true && now >= s["end"].as_i64().unwrap_or(0) {
            finish(room, &mut s, now);
        }
        if s["done"] != true && now >= s["moDen"].as_i64().unwrap() && s["phase"] == "MO" {
            s["phase"] = json!("DEM");
            broadcast_room(
                room,
                &json!({"op":"vetnut","act":"dem","t0":s["readyAt"],"vao":s["roster"].as_array().unwrap().len()}),
            );
        }
        if s["done"] != true
            && now >= s["readyAt"].as_i64().unwrap()
            && matches!(s["phase"].as_str(), Some("MO" | "DEM"))
        {
            s["phase"] = json!("DANG");
        }
        let players: Vec<_> = room
            .players
            .values()
            .filter(|p| p.save[SAVE]["id"] == s["id"])
            .map(|p| p.id.clone())
            .collect();
        for id in &players {
            let Some(i) = mi(&s, id) else {
                continue;
            };
            let p = room.players.get_mut(id).unwrap();
            if native_room && now - s["roster"][i]["lastSeen"].as_i64().unwrap_or(now) > 1500 {
                let x = s["roster"][i]["x"].as_f64().unwrap_or(p.x);
                let y = s["roster"][i]["y"].as_f64().unwrap_or(p.y);
                drop_carried(&mut s, id, x, y, now);
            }
            if s["done"] != true && native_room && p.save[SAVE]["pendingWarp"].is_null() {
                record_down(&mut s, p, now);
            }
            if s["done"] == true {
                if now >= s["finishedAt"].as_i64().unwrap_or(0) + 8000 {
                    p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                    if !alive(p) {
                        crate::systems::combat::revive_player(p, 0.7);
                    }
                    send_to_player(p, &json!({"op":"vetnut","act":"ra","why":"ket"}));
                }
                continue;
            }
            if s["roster"][i]["lives"] == 0 {
                if now >= s["roster"][i]["respawnAt"].as_i64().unwrap_or(0) {
                    p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                    crate::systems::combat::revive_player(p, 0.7);
                }
                continue;
            }
            if p.downed && now >= s["roster"][i]["respawnAt"].as_i64().unwrap_or(i64::MAX) {
                crate::systems::combat::revive_player(p, 0.7);
                let (x, y) = spawn_point(&s);
                p.x = x;
                p.y = y;
                p.invuln_until_ms = now + 3000;
                s["roster"][i]["respawnAt"] = json!(0);
                send_to_player(
                    p,
                    &json!({"op":"vetnut","act":"hoiSinh","mang":s["roster"][i]["lives"]}),
                );
                broadcast_room(room, &json!({"op":"pos","id":id,"x":x,"y":y}));
            }
            let p = room.players.get_mut(id).unwrap();
            if native_room && alive(p) {
                s["roster"][i]["lastSeen"] = json!(now);
                s["roster"][i]["x"] = json!(p.x);
                s["roster"][i]["y"] = json!(p.y);
                let until = s["roster"][i]["pullUntil"].as_i64().unwrap_or(0);
                if until > 0 && now >= until {
                    let (x, y) = spawn_point(&s);
                    p.x = x;
                    p.y = y;
                    s["roster"][i]["pullUntil"] = json!(0);
                    p.invuln_until_ms = now + 3000;
                    send_to_player(p, &json!({"op":"pos","id":id,"x":x,"y":y}));
                } else if until == 0 && now >= s["readyAt"].as_i64().unwrap() {
                    let hit = s["cracks"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(Value::as_u64)
                        .any(|c| {
                            (p.x - ((c % 128) as f64 + 0.5) * 32.0)
                                .hypot(p.y - ((c / 128) as f64 + 0.5) * 32.0)
                                <= 13.0
                        });
                    if hit {
                        let (x, y) = spawn_point(&s);
                        s["roster"][i]["pullUntil"] = json!(now + 1800);
                        drop_carried(&mut s, id, p.x, p.y, now);
                        send_to_player(
                            p,
                            &json!({"op":"vetnut","act":"hut","x":p.x,"y":p.y,"tx":x,"ty":y,"ms":1800}),
                        );
                    }
                }
            }
        }
        if native_room && s["done"] != true && now >= s["readyAt"].as_i64().unwrap() {
            walls_tick(room, &mut s, now);
            environment_tick(state, room, &mut s, now);
            seals_and_chest(room, &mut s, now);
            if s["phase"] == "HOM" {
                loot_tick(room, &mut s, now);
            }
        }
        let absent: Vec<_> = s["roster"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| {
                !room.players.contains_key(m["id"].as_str().unwrap_or(""))
                    && !state
                        .online_users
                        .contains_key(m["id"].as_str().unwrap_or(""))
                    && now - m["lastSeen"].as_i64().unwrap_or(now) > 1500
            })
            .cloned()
            .collect();
        for m in absent {
            drop_carried(
                &mut s,
                m["id"].as_str().unwrap(),
                m["x"].as_f64().unwrap_or(0.0),
                m["y"].as_f64().unwrap_or(0.0),
                now,
            );
        }
        let pulse = now - s["heartbeat"].as_i64().unwrap_or(0) >= 1000;
        if pulse {
            s["heartbeat"] = json!(now);
        }
        if s != before {
            revision(room, &mut s);
        } else {
            sync(room, &s);
        }
        for id in &players {
            let p = room.players.get_mut(id).unwrap();
            grant_owned(state, p);
            if pulse {
                send_to_player(
                    p,
                    &json!({"op":"vetnut","act":"nhip","serverNow":now,"tt":s["phase"],"t0":s["readyAt"],"den":s["battleEnd"],"homDen":s["homDen"],"moDen":s["moDen"],"so":s["roster"].as_array().unwrap().iter().filter(|m|m["left"]!=true&&m["lives"].as_u64().unwrap_or(0)>0).count(),"vao":s["roster"].as_array().unwrap().len(),"mang":p.save[SAVE]["lives"],"lo":s["doors"]["lo"],"an":s["doors"]["an"],"hoiSinhDen":member(&s,id).map(|m|m["respawnAt"].clone()),"khienDen":p.invuln_until_ms}),
                );
            }
        }
        if native_room {
            let tag = json!([s["id"], s["mobs"].as_array().unwrap().len()]);
            if room.social_runtime.get("vetnut_loaded") != Some(&tag) {
                room.social_runtime.remove("activity_loaded");
                load_stage(state, room, &s);
                room.social_runtime.insert("vetnut_loaded".into(), tag);
            }
            // The public capture exposes names and values, not its private AI
            // consumer. Locally map tam to aggro and xich to spawn leash only.
            for m in s["mobs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| m["role"] == "guard")
            {
                if let Some(enemy) = m["id"].as_str().and_then(|id| room.enemies.get_mut(id)) {
                    enemy.aggro_range = data()["constants"]["HO_MON"]["tam"]
                        .as_f64()
                        .unwrap_or(190.0);
                    enemy.leash_range = data()["constants"]["HO_MON"]["xich"]
                        .as_f64()
                        .unwrap_or(170.0);
                }
            }
            publish_channels(room, &s, now);
            publish_loot(room, &s);
        }
    }
}
/// Global entrance pulses run inside the main world CombatDraft so a failed
/// world commit cannot publish packets or advance the status timestamp.
pub(super) fn tick_status(state: &AppState, room: &mut MapRoom, now: i64) {
    for p in room
        .players
        .values_mut()
        .filter(|p| p.id == p.user_id && state.accounts.contains_key(&p.user_id))
    {
        // The durable per-account inbox can appear while this online player
        // is in another activity and has no owned rows in the live save yet.
        grant_owned(state, p);
    }
    if room.players.is_empty()
        || room
            .social_runtime
            .get("vetnut_status_at")
            .and_then(Value::as_i64)
            .is_some_and(|at| now.saturating_sub(at) < 5000)
    {
        return;
    }
    for p in room.players.values() {
        send_to_player(p, &status(state, room, p, now));
    }
    room.social_runtime
        .insert("vetnut_status_at".into(), json!(now));
}
pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    if !room.players.values().any(managed) {
        return;
    }
    if room
        .social_runtime
        .get("vetnut_tick_at")
        .and_then(Value::as_i64)
        .is_some_and(|at| now >= at && now - at < 250)
    {
        return;
    }
    room.social_runtime
        .insert("vetnut_tick_at".into(), json!(now));
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        tick_inner(state, room, now);
        return;
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return;
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    tick_inner(state, &mut draft.room, now);
    draft.publish(state, room, "vetnut.tick");
}
pub(super) fn handle(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    kind: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if kind != "vetnut" {
        return None;
    }
    if action == "muaVe" {
        return None;
    }
    if !room.players.contains_key(id) {
        return Some(fail("Không có nhân vật."));
    }
    if !matches!(action, "vao" | "roi" | "xem" | "nhat") {
        return Some(fail("Thao tác Vết Nứt không hợp lệ."));
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(fail("Đang đồng bộ lượt trước."));
    }
    let receipt = match pvp::command_receipt(state, &room.players[id], kind, action, payload) {
        Ok(r) => r,
        Err(v) => return Some(v),
    };
    if action == "vao" {
        let retained = super::retain_before_replace(state, room, id);
        if retained["ok"] != true {
            return Some(retained);
        }
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    if managed(&draft.room.players[id]) {
        let event = draft.room.players[id].save[SAVE]["id"].clone();
        if let Some(s) = latest(state, &draft.room, &event) {
            sync(&mut draft.room, &s);
        }
    }
    let mut out = match action {
        "vao" => enter(state, &mut draft.room, id, now),
        "xem" => {
            if managed(&draft.room.players[id]) {
                let s = draft.room.players[id].save[SAVE].clone();
                entry_packet(&draft.room.players[id], &s, now);
            }
            send_to_player(
                &draft.room.players[id],
                &status(state, &draft.room, &draft.room.players[id], now),
            );
            grant_owned(state, draft.room.players.get_mut(id).unwrap());
            json!({"ok":true})
        }
        "roi" => {
            if !managed(&draft.room.players[id]) {
                fail("Không ở trong Vết Nứt.")
            } else {
                let p = &draft.room.players[id];
                let (x, y) = (p.x, p.y);
                let mut s = p.save[SAVE].clone();
                drop_carried(&mut s, id, x, y, now);
                if let Some(i) = mi(&s, id) {
                    s["roster"][i]["left"] = json!(true);
                }
                revision(&mut draft.room, &mut s);
                let p = draft.room.players.get_mut(id).unwrap();
                p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                if !alive(p) {
                    crate::systems::combat::revive_player(p, 0.7);
                }
                grant_owned(state, p);
                send_to_player(p, &json!({"op":"vetnut","act":"ra","why":"roi"}));
                json!({"ok":true})
            }
        }
        "nhat" => loot_action(
            &mut draft.room,
            id,
            payload["id"].as_str().unwrap_or(""),
            now,
        ),
        _ => unreachable!(),
    };
    if out["ok"] != true {
        return Some(out);
    }
    if managed(&draft.room.players[id]) {
        let s = draft.room.players[id].save[SAVE].clone();
        publish_channels(&mut draft.room, &s, now);
    }
    if let Some(r) = receipt {
        pvp::remember_command(draft.room.players.get_mut(id).unwrap(), r, &out);
    }
    push_player_state(
        draft.room.players.get_mut(id).unwrap(),
        "vetnut.command",
        None,
    );
    if !draft.publish(state, room, "vetnut.command") {
        return Some(fail("Chưa xác nhận lưu trữ; hãy đồng bộ rồi thử lại."));
    }
    out["vn"] = status(state, room, &room.players[id], now);
    Some(out)
}

#[cfg(test)]
#[path = "social_vet_nut_native_tests.rs"]
mod tests;
