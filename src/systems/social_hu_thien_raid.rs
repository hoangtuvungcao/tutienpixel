//! One real-account, opposing-sect Sỹ Sách Điện raid per public calendar.
//! The roster and loot are authoritative server state. Private spawn/drop
//! tables are intentionally replaced by the finite, documented local pool.
use super::*;

const JOURNAL: &str = "huthien_roster_journal";
const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const MAPS: [&str; 4] = ["hu_thien_1", "hu_thien_2", "hu_thien_3", "hu_thien_4"];
// The public boss exposes a 2s / 170px fire telegraph, but hides its
// activation/cadence/damage. These balance values are explicit local policy.
const APEX_FIRE_HP: f64 = 0.2;
const APEX_FIRE_RADIUS: f64 = 170.0;
const APEX_FIRE_WINDUP: i64 = 2000;
const APEX_FIRE_COOLDOWN: i64 = 6000;
const APEX_FIRE_WARNING: &str = "huthien_apex_fire_warning";
const KEYS: &[&str] = &[
    "human",
    "phase",
    "roster",
    "readyAt",
    "finishedAt",
    "raidFloors",
    "raidLoot",
    "raidTeams",
    "raidLock",
    "raidAdmissionEnd",
    "raidHeartbeat",
    "raidSnapshotAt",
];

pub(super) fn managed(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["human"] == true && p.save[SAVE]["kind"] == "huthien"
}

fn calendar(now: i64) -> Value {
    let today = (now + 7 * HOUR).div_euclid(DAY);
    for offset in 0..8 {
        let day = today + offset;
        if (day + 4).rem_euclid(7) != 4 {
            continue;
        }
        let start = day * DAY - 7 * HOUR + 20 * HOUR + 16 * 60_000;
        if now < start + 30 * 60_000 {
            return json!({"id":format!("htd:{start}"),"ngay":crate::state::vn_day(start),
                "baoLuc":start-16*60_000,"batDauLuc":start,
                "dongCuaLuc":start+20*60_000,"ketThucLuc":start+30*60_000});
        }
    }
    unreachable!()
}

fn minimum_age(at: Option<i64>, cutoff: i64) -> bool {
    at.is_some_and(|at| at > 0 && cutoff.saturating_sub(at) >= 3 * HOUR)
}

fn lock_roster(state: &AppState, now: i64) -> anyhow::Result<Value> {
    let ky = calendar(now);
    let cutoff = ky["baoLuc"].as_i64().unwrap();
    if now < cutoff {
        return Ok(Value::Null);
    }
    state.prepare_account_independent_document(JOURNAL, |before| {
        if let Some(before) = before.filter(|v| v["id"] == ky["id"]) { return Ok(before); }
        let mut sects: Vec<_> = state.sects.iter().map(|s|s.value().clone()).collect();
        sects.sort_by(|a,b|a.id.cmp(&b.id));
        let mut teams = Vec::new();
        let mut identities = std::collections::HashSet::new();
        for sect in sects {
            if !minimum_age(sect.co["taoLuc"].as_i64(),cutoff) { continue; }
            let mut ids: Vec<_> = sect.thanh_vien.iter().filter_map(|m| {
                let id=m["id"].as_str()?;
                minimum_age(m["vaoLuc"].as_i64(),cutoff).then(||id.to_owned())
            }).collect();
            ids.sort(); ids.dedup();
            ids.retain(|id| state.accounts.get(id).is_some_and(|a| {
                let realm=a.save["realm"].as_str().unwrap_or("");
                a.has_char && state.game_data["REALMS"].as_array().is_some_and(|r|r.iter().any(|r|r["id"]==realm))
                    && crate::systems::inventory::realm_at_least(realm,"luyen_khi_7")
            }) && !identities.contains(id));
            if ids.len()<3 { continue; }
            identities.extend(ids.iter().cloned());
            teams.push(json!({"id":sect.id,"name":sect.ten,"eligible":ids,"tokens":0,"open":false,"kills":0}));
        }
        Ok(json!({"id":ky["id"],"ky":ky,"lockedAt":cutoff,"observedAt":now,
            "postponed":teams.len()<2,"teams":teams}))
    })
}

fn member_index(s: &Value, id: &str) -> Option<usize> {
    s["roster"].as_array()?.iter().position(|m| m["id"] == id)
}
fn member<'a>(s: &'a Value, id: &str) -> Option<&'a Value> {
    member_index(s, id).map(|i| &s["roster"][i])
}
fn team_index(s: &Value, side: &str) -> Option<usize> {
    s["raidTeams"]
        .as_array()?
        .iter()
        .position(|m| m["id"] == side)
}
fn own_stage(s: &Value, id: &str) -> usize {
    member(s, id)
        .and_then(|m| m["stage"].as_u64())
        .unwrap_or(1)
        .clamp(1, 4) as usize
}

fn document_key(id: &Value) -> Option<String> {
    let stamp = id.as_str()?.strip_prefix("htd:")?.parse::<u64>().ok()?;
    Some(format!("huthien_raid_{stamp}"))
}

fn latest(state: &AppState, room: &MapRoom, id: &Value) -> Option<Value> {
    let mut result = document_key(id)
        .and_then(|key| state.runtime_document(&key))
        .filter(|s| s["id"] == *id && s["human"] == true && s["kind"] == "huthien");
    for s in room.players.values().map(|p| &p.save[SAVE]) {
        if s["id"] == *id
            && s["human"] == true
            && s["kind"] == "huthien"
            && result
                .as_ref()
                .is_none_or(|r| r["revision"].as_u64() < s["revision"].as_u64())
        {
            result = Some(s.clone());
        }
    }
    for a in state.accounts.iter() {
        let s = &a.save[SAVE];
        if s["id"] == *id
            && s["human"] == true
            && s["kind"] == "huthien"
            && result
                .as_ref()
                .is_none_or(|r| r["revision"].as_u64() < s["revision"].as_u64())
        {
            result = Some(s.clone());
        }
    }
    result
}

fn personal(s: &Value, id: &str) -> Value {
    let mut view = s.clone();
    let stage = own_stage(s, id);
    view["stage"] = json!(stage);
    view["map"] = json!(MAPS[stage - 1]);
    view["stageName"] = json!(stage_name("huthien", stage as u64));
    view["mobs"] = s["raidFloors"][stage - 1]["mobs"].clone();
    view["objectives"] = json!(s["raidLoot"].as_array().into_iter().flatten()
        .filter(|l|l["stage"].as_u64()==Some(stage as u64)&&l["owner"].is_null()&&l["carrier"].is_null()&&l["drawn"]!=true)
        .map(|l|json!({"id":l["id"],"name":if l["sealed"]==true{"Quang Cầu Phong Ấn"}else{"Bảo vật Sỹ Sách Đỉnh"},
            "x":l["x"],"y":l["y"],"done":false,"channel":if l["sealed"]==true{3000}else{0}})).collect::<Vec<_>>());
    view
}

/// Recover the shared revision and owned inbox before transport validates a
/// private-map reconnect. This projects ownership; it never delivers items.
pub(super) fn recover_save(state: &AppState, save: &mut Value, id: &str, now: i64) {
    if save[SAVE]["human"] != true || save[SAVE]["kind"] != "huthien" {
        return;
    }
    let event = save[SAVE]["id"].clone();
    let Some(session) = document_key(&event)
        .and_then(|key| state.runtime_document(&key))
        .filter(|s| {
            s["id"] == event
                && s["human"] == true
                && s["kind"] == "huthien"
                && member(s, id).is_some()
        })
    else {
        return;
    };
    if session["revision"].as_u64().unwrap_or(0) >= save[SAVE]["revision"].as_u64().unwrap_or(0) {
        project_save(save, id, &session);
        if now >= session["end"].as_i64().unwrap_or(0) {
            save[SAVE]["active"] = json!(false);
            save[SAVE]["done"] = json!(true);
        }
    }
}

pub(super) fn project_save(save: &mut Value, id: &str, session: &Value) {
    if session["human"] != true || session["kind"] != "huthien" {
        return;
    }
    if !save[SAVE].is_object() {
        save[SAVE] = json!({});
    }
    let view = personal(session, id);
    for key in SHARED.iter().chain(KEYS) {
        save[SAVE][*key] = view[*key].clone();
    }
    let Some(m) = member(session, id) else {
        return;
    };
    save[SAVE]["active"] = json!(session["done"] != true && m["left"] != true);
    save[SAVE]["done"] = json!(session["done"] == true || m["left"] == true);
    save[SAVE]["won"] = json!(m["contribution"].as_f64().unwrap_or(0.0) > 0.0);
    save[SAVE]["training"] = json!(false);
    save[SAVE]["spectator"] = json!(false);
    save[SAVE]["abandoned"] = json!(m["left"] == true);
    save[SAVE]["lives"] = json!(u32::MAX);
    save[SAVE]["kills"] = m["kills"].clone();
    save[SAVE]["damage"] = m["contribution"].clone();
    save[SAVE]["raidSide"] = m["side"].clone();
    save[SAVE]["me"] = json!(id);
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if !save["flags"]["huthienOwned"].is_object() {
        save["flags"]["huthienOwned"] = json!({});
    }
    for loot in session["raidLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| l["owner"] == id && l["token"] != true)
    {
        if let Some(key) = loot["id"].as_str() {
            save["flags"]["huthienOwned"][key] =
                json!({"id":loot["item"],"n":loot["n"],"event":session["id"]});
        }
    }
}

fn sync(room: &mut MapRoom, s: &Value) {
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == s["id"])
    {
        let previous = p.save[SAVE]["map"].clone();
        project_save(&mut p.save, &p.id, s);
        super::super::rank::record_encounter_damage(&mut p.save, &p.id, s);
        if previous != p.save[SAVE]["map"] && p.save[SAVE]["active"] == true {
            p.save[SAVE]["pendingWarp"] = stage_warp(&p.save[SAVE], &p.id);
        }
    }
}
fn stage_warp(s: &Value, id: &str) -> Value {
    let stage = own_stage(s, id);
    let arrival = member(s, id)
        .filter(|m| m["arrival"]["stage"].as_u64() == Some(stage as u64))
        .map(|m| &m["arrival"])
        .unwrap_or(&s["raidFloors"][stage - 1]["spawn"]);
    json!({"mapId":MAPS[stage - 1],"khu":s["khu"],
        "tx":arrival["tx"].as_f64().unwrap_or(7.0),"ty":arrival["ty"].as_f64().unwrap_or(20.0)})
}
fn revision(room: &mut MapRoom, s: &mut Value) {
    let expected = s["revision"].as_u64().unwrap_or(0);
    // CombatDraft checks this under the account transaction barrier. A stale
    // second floor must retry rather than overwrite another floor's loot.
    let guard = room
        .social_runtime
        .entry("__combat_activity_revision_guard".into())
        .or_insert_with(|| json!({"id":s["id"],"revision":expected}));
    let base = guard["revision"].as_u64().unwrap_or(expected);
    s["revision"] = json!(base + 1);
    if let Some(key) = document_key(&s["id"]) {
        room.social_runtime.insert(
            "__combat_activity_document".into(),
            json!({"key":key,"value":s,"expectedRevision":base}),
        );
    }
    sync(room, s);
}

fn valid(p: &OnlinePlayer, now: i64) -> bool {
    let s = &p.save[SAVE];
    managed(p)
        && p.id == p.user_id
        && s["active"] == true
        && s["done"] != true
        && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
        && now < s["end"].as_i64().unwrap_or(0)
        && s["map"] == p.map_id
        && s["khu"].as_u64() == Some(p.khu as u64)
        && member(s, &p.id).is_some_and(|m| m["left"] != true && m["entered"] == true)
}

fn in_rect(rect: &Value, x: f64, y: f64) -> bool {
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
        rect["tx0"].as_i64(),
        rect["tx1"].as_i64(),
        rect["ty0"].as_i64(),
        rect["ty1"].as_i64(),
    ) else {
        return false;
    };
    let tx = (x / 32.0).floor() as i64;
    let ty = ((y - 1.0) / 32.0).floor() as i64;
    tx >= x0 && tx <= x1 && ty >= y0 && ty <= y1
}

pub(super) fn movement_allowed(save: &Value, map: &str, x: f64, y: f64, now: i64) -> Option<bool> {
    let Some(stage) = MAPS.iter().position(|m| *m == map).map(|i| i + 1) else {
        return None;
    };
    let s = &save[SAVE];
    let id = s["me"].as_str().unwrap_or("");
    let floor = &s["raidFloors"][stage - 1];
    Some(
        s["human"] == true
            && s["kind"] == "huthien"
            && s["active"] == true
            && s["done"] != true
            && s["map"] == map
            && own_stage(s, id) == stage
            && member(s, id).is_some_and(|m| m["entered"] == true && m["left"] != true)
            && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
            && now < s["end"].as_i64().unwrap_or(0)
            && x.is_finite()
            && y.is_finite()
            && x >= 0.0
            && y > 0.0
            && x < floor["width"].as_f64().unwrap_or(0.0) * 32.0
            && y <= floor["height"].as_f64().unwrap_or(0.0) * 32.0
            && (stage != 2 || floor["cleared"] == true || !in_rect(&floor["barrier"], x, y)),
    )
}

fn fog_cell(map: &Value, x: i64, y: i64) -> Option<u64> {
    let width = map["width"].as_i64()?;
    let height = map["height"].as_i64()?;
    if x < 0 || y < 0 || x >= width || y >= height {
        return None;
    }
    let index = (y * width + x) as usize;
    map["htNhin"]
        .get(index)
        .or_else(|| map["htNhin"].get(index.to_string().as_str()))
        .and_then(Value::as_u64)
}

/// Exact public VetNut.NHIN.thong ray convention, reused by HuThien.nhinThay:
/// a diagonal corner blocks only when both side cells block, and the target
/// cell is not treated as an intermediate wall.
fn fog_ray(map: &Value, ax: f64, ay: f64, bx: f64, by: f64) -> bool {
    let (mut x, mut y) = ((ax / 32.0).floor() as i64, (ay / 32.0).floor() as i64);
    let (end_x, end_y) = ((bx / 32.0).floor() as i64, (by / 32.0).floor() as i64);
    if x == end_x && y == end_y {
        return true;
    }
    let (dx, dy) = (bx - ax, by - ay);
    let (sx, sy) = (
        if dx > 0.0 {
            1
        } else if dx < 0.0 {
            -1
        } else {
            0
        },
        if dy > 0.0 {
            1
        } else if dy < 0.0 {
            -1
        } else {
            0
        },
    );
    let step_x = if sx == 0 {
        f64::INFINITY
    } else {
        32.0 / dx.abs()
    };
    let step_y = if sy == 0 {
        f64::INFINITY
    } else {
        32.0 / dy.abs()
    };
    let mut next_x = if sx == 0 {
        f64::INFINITY
    } else {
        ((x + i64::from(sx > 0)) as f64 * 32.0 - ax) / dx
    };
    let mut next_y = if sy == 0 {
        f64::INFINITY
    } else {
        ((y + i64::from(sy > 0)) as f64 * 32.0 - ay) / dy
    };
    let blocked = |x, y| fog_cell(map, x, y).is_none_or(|cell| cell == 1);
    for _ in 0..256 {
        if next_x < next_y {
            x += sx;
            next_x += step_x;
        } else if next_y < next_x {
            y += sy;
            next_y += step_y;
        } else {
            if blocked(x + sx, y) && blocked(x, y + sy) {
                return false;
            }
            x += sx;
            y += sy;
            next_x += step_x;
            next_y += step_y;
        }
        if x == end_x && y == end_y {
            return true;
        }
        if blocked(x, y) {
            return false;
        }
    }
    true
}

pub(super) fn visible(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &OnlinePlayer,
    now: i64,
) -> Option<bool> {
    if room.map_id != MAPS[2] {
        return None;
    }
    if observer == target.id {
        return Some(true);
    }
    let Some(viewer) = room.players.get(observer) else {
        return Some(false);
    };
    if !valid(viewer, now)
        || !valid(target, now)
        || viewer.map_id != room.map_id
        || target.map_id != room.map_id
        || viewer.khu != room.khu
        || target.khu != room.khu
        || viewer.save[SAVE]["id"] != target.save[SAVE]["id"]
    {
        return Some(false);
    }
    if activity_allied(viewer, target) == Some(true) {
        return Some(true);
    }
    Some(fog_visible_at(state, viewer, target.x, target.y))
}

pub(super) fn enemy_visible(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &EnemyInstance,
    now: i64,
) -> Option<bool> {
    if room.map_id != MAPS[2] {
        return None;
    }
    let Some(viewer) = room.players.get(observer) else {
        return Some(false);
    };
    Some(
        valid(viewer, now)
            && viewer.map_id == room.map_id
            && viewer.khu == room.khu
            && fog_visible_at(state, viewer, target.x, target.y),
    )
}

/// The generic activity status is also available without a world snapshot.
/// Apply the same floor-three sight rule before publishing its mob positions.
pub(super) fn status_enemy_visible(
    state: &AppState,
    viewer: &OnlinePlayer,
    target: &Value,
    now: i64,
) -> bool {
    if !managed(viewer)
        || (viewer.map_id != MAPS[2] && own_stage(&viewer.save[SAVE], &viewer.id) != 3)
    {
        return true;
    }
    valid(viewer, now)
        && viewer.map_id == MAPS[2]
        && fog_visible_at(
            state,
            viewer,
            target["x"].as_f64().unwrap_or(f64::NAN),
            target["y"].as_f64().unwrap_or(f64::NAN),
        )
}

fn fog_visible_at(state: &AppState, viewer: &OnlinePlayer, x: f64, y: f64) -> bool {
    if !viewer.x.is_finite() || !viewer.y.is_finite() || !x.is_finite() || !y.is_finite() {
        return false;
    }
    // Snapshot filtering runs for every viewer/target pair. Borrow the
    // immutable public map instead of cloning its large sight grid per pair.
    let Some(map) = state.world_data["MapData"]
        .as_object()
        .and_then(|maps| maps.values().find(|map| map["id"] == MAPS[2]))
    else {
        return false;
    };
    if map["htSuong"] != true {
        return true;
    }
    let distance = (viewer.x - x).hypot(viewer.y - y);
    let radius = state.world_data["HuThien"]["SUONG"]["TAM"]
        .as_f64()
        .unwrap_or(224.0);
    let bush_range = state.world_data["HuThien"]["SUONG"]["BUI_GAN"]
        .as_f64()
        .unwrap_or(52.0);
    if distance > radius
        || (distance > bush_range
            && fog_cell(
                map,
                (x / 32.0).floor() as i64,
                ((y - 1.0) / 32.0).floor() as i64,
            ) == Some(2))
    {
        return false;
    }
    fog_ray(map, viewer.x, viewer.y - 8.0, x, y - 8.0)
}

pub(super) fn activity_allied(a: &OnlinePlayer, b: &OnlinePlayer) -> Option<bool> {
    if !(managed(a) && a.save[SAVE]["active"] == true)
        && !(managed(b) && b.save[SAVE]["active"] == true)
    {
        return None;
    }
    Some(
        a.id == b.id
            || (managed(a)
                && managed(b)
                && a.save[SAVE]["id"] == b.save[SAVE]["id"]
                && member(&a.save[SAVE], &a.id)
                    .and_then(|m| m["side"].as_str())
                    .zip(member(&a.save[SAVE], &b.id).and_then(|m| m["side"].as_str()))
                    .is_some_and(|(a, b)| a == b)),
    )
}

pub(super) fn activity_pvp(room: &MapRoom, a: &str, b: &str, now: i64) -> Option<bool> {
    let (Some(a), Some(b)) = (room.players.get(a), room.players.get(b)) else {
        return None;
    };
    if !managed(a) && !managed(b) && !MAPS.contains(&room.map_id.as_str()) {
        return None;
    }
    let stage = own_stage(&a.save[SAVE], &a.id);
    Some(
        valid(a, now)
            && valid(b, now)
            && a.id != b.id
            && a.save[SAVE]["id"] == b.save[SAVE]["id"]
            && a.map_id == room.map_id
            && b.map_id == room.map_id
            && a.khu == room.khu
            && b.khu == room.khu
            && stage >= 3
            && !a.downed
            && !b.downed
            && a.hp.is_finite()
            && b.hp.is_finite()
            && a.hp > 0.0
            && b.hp > 0.0
            && a.invuln_until_ms <= now
            && b.invuln_until_ms <= now
            && activity_allied(a, b) == Some(false),
    )
}

fn new_session(state: &AppState, lock: &Value, p: &OnlinePlayer) -> Value {
    let start = lock["ky"]["batDauLuc"].as_i64().unwrap();
    let khu = 700_000_000 + (start.div_euclid(DAY).rem_euclid(10_000) as u32);
    let mut s = json!({"id":lock["id"],"kind":"huthien","human":true,"training":false,
        "active":true,"done":false,"won":false,"phase":"raid","start":start,
        "end":lock["ky"]["ketThucLuc"],"readyAt":start,"raidAdmissionEnd":lock["ky"]["dongCuaLuc"],
        "raidLock":lock["lockedAt"],"raidSnapshotAt":lock["observedAt"],"khu":khu,
        "power":p.atk.max(10.0)*6.0,"vitality":p.hp_max.max(100.0),
        "roster":[],"members":[],"raidTeams":lock["teams"],"raidFloors":[],"raidLoot":[],
        "revision":0,"raidHeartbeat":start});
    let mut floors = Vec::new();
    for stage in 1..=4 {
        let mut floor = s.clone();
        create_stage(state, &mut floor, if stage == 4 { 3 } else { stage });
        let map = state
            .find_map_def(MAPS[stage as usize - 1])
            .unwrap_or(Value::Null);
        if stage == 1 {
            let template = floor["mobs"][0].clone();
            floor["mobs"] = json!(map["htThuVe"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(i, pos)| {
                    let mut m = template.clone();
                    m["id"] = json!(format!("act:{}:1:{i}", s["id"].as_str().unwrap()));
                    m["x"] = json!((pos["tx"].as_f64().unwrap_or(20.0) + 0.5) * 32.0);
                    m["y"] = json!((pos["ty"].as_f64().unwrap_or(18.0) + 1.0) * 32.0);
                    m
                })
                .collect::<Vec<_>>());
        }
        if stage == 2 {
            for (m, pos) in floor["mobs"]
                .as_array_mut()
                .into_iter()
                .flatten()
                .zip(map["htTranNhan"].as_array().into_iter().flatten())
            {
                m["x"] = json!((pos["tx"].as_f64().unwrap_or(20.0) + 0.5) * 32.0);
                m["y"] = json!((pos["ty"].as_f64().unwrap_or(18.0) + 1.0) * 32.0);
            }
        }
        if stage == 3 {
            for m in floor["mobs"].as_array_mut().into_iter().flatten() {
                m["kind"] = json!("htd_dinh");
                m["static"] = json!(true);
            }
        }
        if stage == 4 {
            for m in floor["mobs"].as_array_mut().into_iter().flatten() {
                m["id"] = json!(format!("act:{}:4:0", s["id"].as_str().unwrap()));
                m["kind"] = json!("htd_loi_thu");
                m["x"] = json!((map["htLoiThu"]["tx"].as_f64().unwrap_or(16.0) + 0.5) * 32.0);
                m["y"] = json!((map["htLoiThu"]["ty"].as_f64().unwrap_or(9.0) + 1.0) * 32.0);
            }
        }
        floors.push(
            json!({"mobs":floor["mobs"],"cleared":false,"safe":map["htSanh"],
            "spawn":map["spawn"],"width":map["width"],"height":map["height"],
            "barrier":map["htRao"],"corridor":map["htCamChe"]}),
        );
    }
    s["raidFloors"] = json!(floors);
    s["stage"] = json!(1);
    s["map"] = json!(MAPS[0]);
    s
}

fn at_npc(state: &AppState, p: &OnlinePlayer) -> bool {
    if p.map_id != "dong_mach_ngam" {
        return false;
    }
    state
        .find_map_def(&p.map_id)
        .and_then(|m| m["props"].as_array().cloned())
        .is_some_and(|props| {
            props
                .iter()
                .find(|m| m["id"] == "hu_thien_cuc_lac")
                .is_some_and(|m| {
                    m["tx"]
                        .as_f64()
                        .zip(m["ty"].as_f64())
                        .is_some_and(|(x, y)| {
                            (p.x - (x + 0.5) * 32.0).hypot(p.y - (y + 1.0) * 32.0) <= 128.0
                        })
                })
        })
}

fn enter(state: &AppState, room: &mut MapRoom, id: &str, lock: &Value, now: i64) -> Value {
    let p = &room.players[id];
    if p.id != p.user_id || !state.accounts.contains_key(&p.user_id) {
        return fail("Chỉ nhân vật người chơi thật được tham dự.");
    }
    let start = lock["ky"]["batDauLuc"].as_i64().unwrap_or(i64::MAX);
    if lock["postponed"] == true || now < start {
        return fail("Chưa mở hoặc chưa đủ hai tông môn trong danh sách chốt.");
    }
    if now >= lock["ky"]["dongCuaLuc"].as_i64().unwrap_or(0) {
        return fail("Đã qua giờ nhận người mới.");
    }
    if !at_npc(state, p) {
        return fail("Hãy tới cạnh Thủ Điện Sỹ Sách.");
    }
    let mut free = p.clone();
    if managed(p) && p.save[SAVE]["id"] == lock["id"] {
        free.save[SAVE] = Value::Null;
    }
    if let Err(why) = allowed(state, &free, spec("huthien").unwrap(), now) {
        return fail(why);
    }
    if p.duel_target_id.is_some()
        || (p.last_combat_ms > 0 && now.saturating_sub(p.last_combat_ms) < 30_000)
    {
        return fail("Vừa giao chiến hoặc đang tỉ thí.");
    }
    let Some(team) = lock["teams"].as_array().into_iter().flatten().find(|t| {
        t["eligible"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == id))
    }) else {
        return fail("Không thuộc danh sách đã chốt của kỳ này.");
    };
    if sect_id(state, p).as_deref() != team["id"].as_str() {
        return fail("Đã đổi tông môn sau khi chốt danh sách.");
    }
    let mut s = latest(state, room, &lock["id"]).unwrap_or_else(|| new_session(state, lock, p));
    release_missing(state, room, &mut s, now);
    let side = team["id"].as_str().unwrap();
    let ti = team_index(&s, side).unwrap();
    if now >= start + 900_000 && s["raidTeams"][ti]["open"] != true {
        return fail("Ải 1 đã đóng và tông chưa mở cửa.");
    }
    let stage = if s["raidTeams"][ti]["open"] == true {
        2
    } else {
        1
    };
    if s["done"] == true {
        return fail("Kỳ này đã kết thúc.");
    }
    if s["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["side"] == side && m["left"] != true && m["id"] != id)
        .count()
        >= 20
    {
        return fail("Tông môn đã đủ hai mươi người trong điện.");
    }
    if let Some(i) = member_index(&s, id) {
        let old_stage = own_stage(&s, id);
        let spawn = &s["raidFloors"][old_stage - 1]["spawn"];
        let x = s["roster"][i]["lastX"]
            .as_f64()
            .unwrap_or((spawn["tx"].as_f64().unwrap_or(7.0) + 0.5) * 32.0);
        let y = s["roster"][i]["lastY"]
            .as_f64()
            .unwrap_or((spawn["ty"].as_f64().unwrap_or(20.0) + 1.0) * 32.0);
        // Arriving at the outside NPC proves the previous custody ended even
        // if no other participant remained online to observe the disconnect.
        drop_carried(&mut s, id, x, y, old_stage, now);
        s["roster"][i]["left"] = json!(false);
        s["roster"][i]["stage"] = json!(stage);
        s["roster"][i]["arrival"] = Value::Null;
        s["roster"][i]["lastSeen"] = json!(now);
    } else {
        if s["roster"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["side"] == side && m["left"] != true)
            .count()
            >= 20
        {
            return fail("Tông môn đã đủ hai mươi người trong điện.");
        }
        s["roster"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":id,"name":p.name,"side":side,
            "entered":true,"left":false,"stage":stage,"tokens":0,"kills":0,"deaths":0,
            "contribution":0,"bossDamage":0,"lastSeen":now,"lives":u32::MAX}));
    }
    s["members"] = json!(s["roster"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| json!({"id":m["id"],"name":m["name"]}))
        .collect::<Vec<_>>());
    let p = room.players.get_mut(id).unwrap();
    if !p.save[SAVE].is_object() || p.save[SAVE]["id"] != s["id"] {
        p.save[SAVE] = json!({"return":{"mapId":p.map_id,"khu":p.khu,"tx":(p.x/32.0).floor(),"ty":(p.y/32.0).floor()},"rewarded":false});
    }
    p.save[SAVE]["id"] = s["id"].clone();
    p.sect_id = Some(side.to_owned());
    p.fly = 0;
    p.do_sat = false;
    revision(room, &mut s);
    let p = room.players.get_mut(id).unwrap();
    p.save[SAVE]["pendingWarp"] = warp(state, MAPS[stage - 1], s["khu"].as_u64().unwrap() as u32);
    json!({"ok":true,"toast":"Đã vào bản chung Sỹ Sách Điện."})
}

fn drop_carried(s: &mut Value, id: &str, x: f64, y: f64, stage: usize, now: i64) {
    for l in s["raidLoot"].as_array_mut().into_iter().flatten() {
        if l["carrier"] == id && l["owner"].is_null() {
            l["carrier"] = Value::Null;
            l["heldAt"] = Value::Null;
            l["x"] = json!(x);
            l["y"] = json!(y);
            l["stage"] = json!(stage);
            l["hotUntil"] = json!(now + 1200);
        }
        if let Some(entries) = l["entries"].as_object_mut() {
            entries.remove(id);
        }
    }
    if let Some(i) = member_index(s, id) {
        let tokens = s["roster"][i]["tokens"].as_u64().unwrap_or(0);
        if tokens > 0 {
            if let Some(t) = s["roster"][i]["side"]
                .as_str()
                .and_then(|side| team_index(s, side))
            {
                s["raidTeams"][t]["tokens"] = json!(s["raidTeams"][t]["tokens"]
                    .as_u64()
                    .unwrap_or(0)
                    .saturating_sub(tokens));
            }
            s["roster"][i]["tokens"] = json!(0);
            let key = format!(
                "{}:tokens:{}:{}",
                s["id"].as_str().unwrap_or(""),
                id,
                s["raidLoot"].as_array().map(Vec::len).unwrap_or(0)
            );
            s["raidLoot"].as_array_mut().unwrap().push(json!({"id":key,"item":"htd_ngoc_phu","n":tokens,
                "token":true,"stage":stage,"x":x,"y":y,"owner":null,"carrier":null,"hotUntil":now+1200}));
        }
    }
}

fn record_down(s: &mut Value, p: &mut OnlinePlayer, now: i64) -> bool {
    let Some(i) = member_index(s, &p.id) else {
        return false;
    };
    if !p.downed || s["roster"][i]["lastDown"].as_i64() == Some(p.downed_until_ms) {
        return false;
    }
    let deaths = s["roster"][i]["deaths"].as_u64().unwrap_or(0) + 1;
    let death_stamp = p.downed_until_ms;
    let until = now + (deaths * 10).min(90) as i64 * 1000;
    p.downed_until_ms = until;
    p.save[SAVE]["channel"] = Value::Null;
    s["roster"][i]["deaths"] = json!(deaths);
    s["roster"][i]["lastDown"] = json!(until);
    s["roster"][i]["deathStamp"] = json!(death_stamp);
    let stage = own_stage(s, &p.id);
    drop_carried(s, &p.id, p.x, p.y, stage, now);
    send_to_player(
        p,
        &json!({"op":"huthien","act":"hs","serverNow":now,"den":until,"lan":deaths,"cho":until-now}),
    );
    true
}

fn release_missing(state: &AppState, room: &MapRoom, s: &mut Value, now: i64) {
    let count = s["roster"].as_array().map(Vec::len).unwrap_or(0);
    for i in 0..count {
        let id = s["roster"][i]["id"].as_str().unwrap_or("").to_owned();
        if s["roster"][i]["left"] == true || room.players.contains_key(&id) {
            continue;
        }
        let online = state.online_users.get(&id).is_some_and(|p| {
            MAPS.contains(&p.0.as_str()) && p.1 as u64 == s["khu"].as_u64().unwrap_or(0)
        });
        if online || now.saturating_sub(s["roster"][i]["lastSeen"].as_i64().unwrap_or(now)) <= 1500
        {
            continue;
        }
        let stage = own_stage(s, &id);
        let spawn = &s["raidFloors"][stage - 1]["spawn"];
        let x = s["roster"][i]["lastX"]
            .as_f64()
            .unwrap_or((spawn["tx"].as_f64().unwrap_or(7.0) + 0.5) * 32.0);
        let y = s["roster"][i]["lastY"]
            .as_f64()
            .unwrap_or((spawn["ty"].as_f64().unwrap_or(20.0) + 1.0) * 32.0);
        drop_carried(s, &id, x, y, stage, now);
        s["roster"][i]["left"] = json!(true);
        s["roster"][i]["disconnectedAt"] = json!(now);
    }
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
    let Some((attacker, victim)) = room.players.get(a).zip(room.players.get(b)) else {
        return;
    };
    if !valid(attacker, now)
        || !valid(victim, now)
        || attacker.save[SAVE]["id"] != victim.save[SAVE]["id"]
        || activity_allied(attacker, victim) != Some(false)
        || own_stage(&attacker.save[SAVE], a) < 3
    {
        return;
    }
    let mut s = attacker.save[SAVE].clone();
    let Some(i) = member_index(&s, a) else {
        return;
    };
    s["roster"][i]["contribution"] =
        json!((s["roster"][i]["contribution"].as_f64().unwrap_or(0.0) + dealt).min(1e15));
    if killed && record_down(&mut s, room.players.get_mut(b).unwrap(), now) {
        s["roster"][i]["kills"] = json!(s["roster"][i]["kills"].as_u64().unwrap_or(0) + 1);
        if let Some(t) = s["roster"][i]["side"]
            .as_str()
            .and_then(|side| team_index(&s, side))
        {
            s["raidTeams"][t]["kills"] =
                json!(s["raidTeams"][t]["kills"].as_u64().unwrap_or(0) + 1);
        }
    }
    revision(room, &mut s);
}

pub(super) fn record_enemy_damage(
    s: &mut Value,
    attacker: &str,
    _kind: &str,
    loss: f64,
    _now: i64,
) {
    if s["human"] != true || s["kind"] != "huthien" || !loss.is_finite() || loss <= 0.0 {
        return;
    }
    if let Some(i) = member_index(s, attacker) {
        s["roster"][i]["contribution"] =
            json!((s["roster"][i]["contribution"].as_f64().unwrap_or(0.0) + loss).min(1e15));
    }
}

pub(super) fn complete_stage(_state: &AppState, s: &mut Value, _now: i64) -> bool {
    s["human"] == true && s["kind"] == "huthien"
}

fn pool(s: &mut Value, stage: usize, now: i64) {
    if s["raidFloors"][stage - 1]["lootCreated"] == true {
        return;
    }
    s["raidFloors"][stage - 1]["lootCreated"] = json!(true);
    // Explicit finite local pool: not the weekly ranking prize and never
    // multiplied by the number of participants. No hidden drop rate guessed.
    let items: &[(&str, u64, bool)] = match stage {
        3 => &[
            ("manh_yeu_dan_cap_3", 2, false),
            ("truc_co_dan", 1, false),
            ("phu_kim_giap", 1, true),
        ],
        4 => &[("yeu_dan_cap_2", 1, true), ("tu_khi_dan", 1, true)],
        _ => &[],
    };
    for (i, (item, n, sealed)) in items.iter().enumerate() {
        let id = format!("{}:loot:{stage}:{i}", s["id"].as_str().unwrap_or(""));
        s["raidLoot"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":id,"item":item,"n":n,
                "stage":stage,"x":if stage==4{528.0+i as f64*24.0}else{880.0+i as f64*24.0},"y":if stage==4{336.0}else{624.0},"owner":null,"carrier":null,
            "sealed":sealed,"hotUntil":now+1200,"drawAt":now+12_000+i as i64*4500,"entries":{}}));
    }
}

fn hit_inner(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> bool {
    let Some(p) = room.players.get(attacker) else {
        return true;
    };
    if !valid(p, now)
        || p.downed
        || !p.hp.is_finite()
        || p.hp <= 0.0
        || !damage.is_finite()
        || damage <= 0.0
    {
        return true;
    }
    let mut s = latest(state, room, &p.save[SAVE]["id"]).unwrap_or_else(|| p.save[SAVE].clone());
    let stage = own_stage(&s, attacker);
    if p.map_id != MAPS[stage - 1] || p.khu != room.khu || p.map_id != room.map_id {
        return true;
    }
    let Some(index) = s["raidFloors"][stage - 1]["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .position(|m| m["id"] == enemy && m["dead"] != true)
    else {
        return true;
    };
    if !room.enemies.get(enemy).is_some_and(|e| !e.dead) {
        return true;
    }
    let before = s["raidFloors"][stage - 1]["mobs"][index]["hp"]
        .as_f64()
        .unwrap_or(0.0);
    let loss = damage.min(before).max(0.0);
    let hp = (before - loss).max(0.0);
    if loss <= 0.0 {
        return true;
    }
    let kind = s["raidFloors"][stage - 1]["mobs"][index]["kind"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    s["raidFloors"][stage - 1]["mobs"][index]["hp"] = json!(hp);
    s["raidFloors"][stage - 1]["mobs"][index]["dead"] = json!(hp <= 0.0);
    let old = s["raidFloors"][stage - 1]["mobs"][index]["damage"][attacker]
        .as_f64()
        .unwrap_or(0.0);
    s["raidFloors"][stage - 1]["mobs"][index]["damage"][attacker] = json!(old + loss);
    record_enemy_damage(&mut s, attacker, &kind, loss, now);
    s["stage"] = json!(stage);
    super::super::rank::record_encounter_hit(&mut s, attacker, &kind, loss, now);
    if stage == 3 {
        if let Some(i) = member_index(&s, attacker) {
            s["roster"][i]["bossDamage"] =
                json!(s["roster"][i]["bossDamage"].as_f64().unwrap_or(0.0) + loss);
        }
    }
    if hp <= 0.0 && stage == 1 {
        let owner = s["raidFloors"][0]["mobs"][index]["damage"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(id, _)| {
                member(&s, id)
                    .is_some_and(|m| m["left"] != true && m["tokens"].as_u64().unwrap_or(0) < 3)
            })
            .max_by(|(a, x), (b, y)| {
                x.as_f64()
                    .unwrap_or(0.0)
                    .total_cmp(&y.as_f64().unwrap_or(0.0))
                    .then_with(|| b.cmp(a))
            })
            .map(|(id, _)| id.clone());
        if let Some(owner) = owner {
            let i = member_index(&s, &owner).unwrap();
            let side = s["roster"][i]["side"].as_str().unwrap().to_owned();
            let t = team_index(&s, &side).unwrap();
            s["roster"][i]["tokens"] = json!(s["roster"][i]["tokens"].as_u64().unwrap_or(0) + 1);
            let tokens = s["raidTeams"][t]["tokens"].as_u64().unwrap_or(0) + 1;
            s["raidTeams"][t]["tokens"] = json!(tokens);
            if tokens >= 3 {
                s["raidTeams"][t]["open"] = json!(true);
            }
        }
    }
    let clear = s["raidFloors"][stage - 1]["mobs"]
        .as_array()
        .is_some_and(|m| !m.is_empty() && m.iter().all(|m| m["dead"] == true));
    if clear {
        s["raidFloors"][stage - 1]["cleared"] = json!(true);
        if stage >= 3 {
            pool(&mut s, stage, now);
        }
    }
    if stage == 3 && hp <= 0.0 {
        reset_apex_fire(&mut s);
    }
    revision(room, &mut s);
    if let Some(e) = room.enemies.get_mut(enemy) {
        e.hp = hp;
        e.dead = hp <= 0.0;
        if e.dead {
            e.state = "dead".into();
            e.respawn_at_ms = i64::MAX;
        }
    }
    broadcast_room(
        room,
        &json!({"op":"hit","id":enemy,"dmg":loss.round() as i64,"by":attacker}),
    );
    if hp <= 0.0 {
        broadcast_room(room, &json!({"op":"kill","id":enemy,"by":attacker,"exp":0}));
    }
    true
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
    if !e.starts_with("act:") {
        return Some(true);
    }
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        return Some(hit_inner(state, room, a, e, damage, now));
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(true);
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    hit_inner(state, &mut draft.room, a, e, damage, now);
    draft.publish(state, room, "huthien.hit");
    Some(true)
}

fn claim_owned(state: &AppState, p: &mut OnlinePlayer) -> Value {
    let owned = p.save["flags"]["huthienOwned"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    let mut proposed = p.save.clone();
    let mut rows = Vec::new();
    if !proposed["flags"]["huthienClaimed"].is_object() {
        proposed["flags"]["huthienClaimed"] = json!({});
    }
    for (key, row) in owned {
        if proposed["flags"]["huthienClaimed"][&key] == true {
            continue;
        }
        let item = row["id"].as_str().unwrap_or("");
        let n = row["n"].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32;
        if n == 0 {
            continue;
        }
        if !super::super::can_add_item(state, &proposed, item, n) {
            return fail("Túi đầy; quyền sở hữu đã lưu, dọn túi rồi nhận lại.");
        }
        super::super::public_rules::add_bound(&mut proposed, item, n);
        proposed["flags"]["huthienClaimed"][&key] = json!(true);
        rows.push(json!({"id":item,"n":n}));
    }
    p.save = proposed;
    json!({"ok":true,"qua":rows})
}

fn loot_action(room: &mut MapRoom, id: &str, key: &str, now: i64) -> Value {
    let p = &room.players[id];
    if !valid(p, now) || p.downed || p.hp <= 0.0 {
        return fail("Không thể nhặt lúc này.");
    }
    let mut s = p.save[SAVE].clone();
    let stage = own_stage(&s, id);
    if stage != 1
        && member(&s, id)
            .and_then(|m| m["contribution"].as_f64())
            .unwrap_or(0.0)
            <= 0.0
    {
        return fail("Chưa góp sức trong kỳ này.");
    }
    let Some(i) = s["raidLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .position(|l| l["id"] == key)
    else {
        return fail("Bảo vật không tồn tại.");
    };
    let l = &s["raidLoot"][i];
    if l["owner"] == id {
        return json!({"ok":true,"owned":true});
    }
    if !l["owner"].is_null() || l["stage"].as_u64() != Some(stage as u64) {
        return fail("Bảo vật đã có chủ.");
    }
    if now < l["hotUntil"].as_i64().unwrap_or(i64::MAX) {
        return fail("Quang cầu vừa văng ra.");
    }
    let x = l["x"].as_f64().unwrap_or(0.0);
    let y = l["y"].as_f64().unwrap_or(0.0);
    if (p.x - x).hypot(p.y - y) > if l["sealed"] == true { 72.0 } else { 48.0 } {
        return fail("Hãy đứng sát bảo vật.");
    }
    if l["token"] == true {
        let mi = member_index(&s, id).unwrap();
        let ti = s["roster"][mi]["side"]
            .as_str()
            .and_then(|side| team_index(&s, side))
            .unwrap();
        if s["raidTeams"][ti]["open"] == true {
            return fail("Tông đã mở cửa Ải 1.");
        }
        let held = s["roster"][mi]["tokens"].as_u64().unwrap_or(0);
        let count = s["raidLoot"][i]["n"]
            .as_u64()
            .unwrap_or(0)
            .min(3_u64.saturating_sub(held));
        if count == 0 {
            return fail("Mỗi người mang tối đa ba Ngọc Phù.");
        }
        s["roster"][mi]["tokens"] = json!(held + count);
        let total = s["raidTeams"][ti]["tokens"].as_u64().unwrap_or(0) + count;
        s["raidTeams"][ti]["tokens"] = json!(total);
        if total >= 3 {
            s["raidTeams"][ti]["open"] = json!(true);
        }
        let left = s["raidLoot"][i]["n"].as_u64().unwrap_or(0) - count;
        s["raidLoot"][i]["n"] = json!(left);
        if left == 0 {
            s["raidLoot"][i]["owner"] = json!(id);
        }
        revision(room, &mut s);
        return json!({"ok":true,"tokens":count});
    }
    if l["sealed"] == true {
        if l["drawn"] == true {
            return fail("Bốc thăm đã kết thúc.");
        }
        if now >= l["drawAt"].as_i64().unwrap_or(0) {
            return fail("Đã chốt lượt bốc thăm.");
        }
        let entry = &l["entries"][id];
        if entry["since"].is_null() {
            s["raidLoot"][i]["entries"][id] = json!({"since":now,"x":p.x,"y":p.y,"ready":false});
        }
    } else {
        if !l["carrier"].is_null() {
            return if l["carrier"] == id {
                json!({"ok":true,"carrying":true})
            } else {
                fail("Có người đang giữ món này.")
            };
        }
        if s["raidLoot"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|l| l["carrier"] == id && l["owner"].is_null())
        {
            return fail("Đang giữ một bảo vật khác.");
        }
        s["raidLoot"][i]["carrier"] = json!(id);
        s["raidLoot"][i]["heldAt"] = json!(now);
    }
    revision(room, &mut s);
    json!({"ok":true,"carrying":true})
}

pub(super) fn reward_rows(_state: &AppState, s: &Value) -> Option<Vec<Value>> {
    if s["kind"] == "huthien" {
        Some(Vec::new())
    } else {
        None
    }
}

pub(super) fn legacy_status(state: &AppState, p: &OnlinePlayer, now: i64) -> Option<Value> {
    let ky = calendar(now);
    let lock = state
        .runtime_document(JOURNAL)
        .filter(|l| l["id"] == ky["id"])
        .unwrap_or(Value::Null);
    let s = &p.save[SAVE];
    let active = managed(p) && s["active"] == true;
    let m = member(s, &p.id).cloned().unwrap_or(Value::Null);
    let teams = if managed(p) {
        s["raidTeams"].as_array().cloned().unwrap_or_default()
    } else {
        lock["teams"].as_array().cloned().unwrap_or_default()
    };
    let mut rows = Vec::new();
    for t in teams {
        let roster: Vec<_> = s["roster"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["side"] == t["id"] && m["left"] != true)
            .collect();
        rows.push(json!({"key":t["id"],"ten":t["name"],"moAi1":t["open"]==true,"ngocPhu":t["tokens"].as_u64().unwrap_or(0),"can":3,
            "haSat":t["kills"].as_u64().unwrap_or(0),"dung":roster.len(),"soNguoi":roster.len()}));
    }
    let own = rows
        .iter()
        .find(|t| t["key"] == m["side"])
        .cloned()
        .unwrap_or(Value::Null);
    let phase = if now < ky["baoLuc"].as_i64().unwrap() {
        "NGHI"
    } else if now < ky["batDauLuc"].as_i64().unwrap() {
        "BAO"
    } else {
        "MO"
    };
    let ready = phase == "MO" && !lock.is_null() && lock["postponed"] != true;
    let mut top: Vec<_> = s["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["bossDamage"].as_f64().unwrap_or(0.0) > 0.0)
        .map(|m| json!({"id":m["id"],"ten":m["name"],"dmg":m["bossDamage"]}))
        .collect();
    top.sort_by(|a, b| {
        b["dmg"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(&a["dmg"].as_f64().unwrap_or(0.0))
    });
    top.truncate(10);
    let boss = s["raidFloors"][2]["mobs"]
        .as_array()
        .and_then(|m| m.first())
        .cloned()
        .unwrap_or(Value::Null);
    let rules = &state.world_data["HuThien"];
    let eligibility = if active {
        Ok(())
    } else {
        allowed(state, p, spec("huthien").unwrap(), now)
    };
    let guild_id = sect_id(state, p);
    let guild_name = guild_id
        .as_ref()
        .and_then(|id| state.sects.get(id).map(|s| s.ten.clone()));
    let mut cam = json!({});
    for l in s["raidLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| l["owner"].is_null())
    {
        if let Some(id) = l["carrier"].as_str() {
            if !cam[id].is_array() {
                cam[id] = json!([]);
            }
            cam[id].as_array_mut().unwrap().push(json!([
                l["id"],
                l["heldAt"].as_i64().unwrap_or(now) + 30_000
            ]));
        }
    }
    let luat = json!({"pk":rules["PK_AI"],"pkDinh":1,"canNgocPhu":3,"ngocPhuToiDa":3,"camMs":30_000,
        "tuoiTongMs":3*HOUR,"tuoiThanhVienMs":3*HOUR,"tongToiThieu":3,"tongToiThieuKy":2,"canCanhGioi":"luyen_khi_7"});
    let mut ht = json!({"serverNow":now,"ky":ky,"gd":phase,"chiDoc":false,"local":true,"moCua":ready,
        "conNhan":ready&&now<ky["dongCuaLuc"].as_i64().unwrap(),"coBang":!lock.is_null(),"hoan":lock["postponed"]==true,
        "thu":false,"bang":rows,"daVao":active,"dangTrong":active&&MAPS.contains(&p.map_id.as_str()),
        "ai":own_stage(s,&p.id),"map":p.map_id,"doi":own,"toiDaMoiTong":20,"ai1DongPhut":15,
        "pk":rules["PK_AI"],"pkDinh":1,"hoiSinh":{"dau":10,"moiLan":10,"toiDa":90},"luat":luat,
        "cam":cam,"toi":{"coTong":guild_id.is_some(),"tongId":guild_id,"tongTen":guild_name,"banId":"chung",
            "duDieuKienCoBan":eligibility.is_ok(),"ly":eligibility.err(),"lyText":eligibility.err().unwrap_or(""),
            "hoiSinhDen":if p.downed{p.downed_until_ms}else{0},"haSat":m["kills"].as_u64().unwrap_or(0),"chet":m["deaths"].as_u64().unwrap_or(0),"ngocPhu":m["tokens"].as_u64().unwrap_or(0)},
        "ai1":{"dongLuc":ky["batDauLuc"].as_i64().unwrap()+900_000,"daDong":now>=ky["batDauLuc"].as_i64().unwrap()+900_000},
        "ai2":{"rao":s["raidFloors"][1]["cleared"]==true,"tru":s["raidFloors"][1]["mobs"].as_array().into_iter().flatten()
            .map(|m|json!({"mau":if m["kind"]=="htd_tru_bang"{"xanh"}else{"do"},"song":m["dead"]!=true,
                "hp":100.0*m["hp"].as_f64().unwrap_or(0.0)/m["max"].as_f64().unwrap_or(1.0).max(1.0)})).collect::<Vec<_>>(),
            "xoay":if s["raidFloors"][2]["cleared"]==true{json!({"tx":26,"ty":18,"den":s["end"]})}else{Value::Null}},
        "dinh":{"song":!boss.is_null()&&boss["dead"]!=true,"hp":100.0*boss["hp"].as_f64().unwrap_or(0.0)/boss["max"].as_f64().unwrap_or(1.0).max(1.0),"top":top,"toiDmg":m["bossDamage"].as_f64().unwrap_or(0.0)},
        "doiMinh":s["roster"].as_array().into_iter().flatten().filter(|r|r["side"]==m["side"]).map(|r|r["id"].clone()).collect::<Vec<_>>(),
        "tenBan":"Bản chung","session":if active{current(state,p,now)}else{Value::Null}});
    if active {
        let mut st = ht.clone();
        st.as_object_mut().unwrap().remove("session");
        ht["st"] = st;
    }
    ht["bang"] = json!([{"id":"chung","ten":"Bản chung","ds":lock["teams"].as_array().into_iter().flatten()
        .map(|t|json!({"id":t["id"],"ten":t["name"],"so":t["eligible"].as_array().map(Vec::len).unwrap_or(0),
            "laToi":t["id"]==ht["toi"]["tongId"]})).collect::<Vec<_>>()}]);
    Some(ht)
}

fn send_status(state: &AppState, p: &OnlinePlayer, now: i64) {
    let mut packet = legacy_status(state, p, now).unwrap();
    if packet["st"].is_object() {
        packet = packet["st"].clone();
    }
    packet["op"] = json!("huthien");
    packet["act"] = json!("st");
    send_to_player(p, &packet);
}

fn handle_inner(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    payload: &Value,
    lock: &Value,
    now: i64,
) -> Value {
    // Restore the previous event's durable inbox before a new encounter can
    // replace its final witness. Ownership is not contingent on bag capacity.
    if managed(&room.players[id]) {
        if let Some(old) = latest(state, room, &room.players[id].save[SAVE]["id"]) {
            project_save(&mut room.players.get_mut(id).unwrap().save, id, &old);
        }
    }
    if matches!(action, "vao" | "mo" | "ghiDanh") {
        return enter(state, room, id, lock, now);
    }
    let p = &room.players[id];
    if matches!(action, "nhan" | "nhanThuong" | "thuong") {
        return claim_owned(state, room.players.get_mut(id).unwrap());
    }
    if !managed(p) && p.save[SAVE]["kind"] == "huthien" && matches!(action, "roi" | "huy") {
        let p = room.players.get_mut(id).unwrap();
        p.save[SAVE]["active"] = json!(false);
        p.save[SAVE]["done"] = json!(true);
        p.save[SAVE]["abandoned"] = json!(true);
        p.save[SAVE]["rewarded"] = json!(true);
        p.save[SAVE]["rewards"] = json!([]);
        p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
        return json!({"ok":true});
    }
    if !managed(p) {
        return fail("Chưa tham gia Sỹ Sách Điện.");
    }
    let mut s = latest(state, room, &p.save[SAVE]["id"]).unwrap_or_else(|| p.save[SAVE].clone());
    sync(room, &s);
    if matches!(action, "roi" | "huy") {
        let p = &room.players[id];
        let stage = own_stage(&s, id);
        drop_carried(&mut s, id, p.x, p.y, stage, now);
        if let Some(i) = member_index(&s, id) {
            s["roster"][i]["left"] = json!(true);
            s["roster"][i]["tokens"] = json!(0);
        }
        revision(room, &mut s);
        let p = room.players.get_mut(id).unwrap();
        p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
        if p.downed {
            crate::systems::combat::revive_player(p, 0.7);
        }
        let _ = claim_owned(state, p);
        return json!({"ok":true});
    }
    if action == "nhat" || action == "interact" {
        return loot_action(room, id, payload["id"].as_str().unwrap_or(""), now);
    }
    if action == "hoiSinh" {
        return fail("Hồi sinh tự động theo đồng hồ máy chủ.");
    }
    fail("Thao tác không hợp lệ trong bản chung.")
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
    if kind != "huthien" {
        return None;
    }
    if !room.players.contains_key(id) {
        return Some(fail("Không có nhân vật."));
    }
    let lock = match lock_roster(state, now) {
        Ok(lock) => lock,
        Err(e) => {
            tracing::error!(%e,"Cannot freeze Sỹ Sách roster");
            return Some(fail("Chưa lưu được danh sách kỳ này."));
        }
    };
    if matches!(action, "xem" | "bang" | "bxh") {
        return Some(json!({"ok":true,"ht":legacy_status(state,&room.players[id],now)}));
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(fail("Đang đồng bộ lượt trước."));
    }
    if matches!(action, "vao" | "mo" | "ghiDanh") {
        let retained = super::retain_before_replace(state, room, id);
        if retained["ok"] != true {
            return Some(retained);
        }
    }
    let receipt = match pvp::command_receipt(state, &room.players[id], kind, action, payload) {
        Ok(r) => r,
        Err(v) => return Some(v),
    };
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let mut out = handle_inner(state, &mut draft.room, id, action, payload, &lock, now);
    if out["ok"] != true {
        return Some(out);
    }
    if let Some(r) = receipt {
        pvp::remember_command(draft.room.players.get_mut(id).unwrap(), r, &out);
    }
    send_status(state, &draft.room.players[id], now);
    push_player_state(
        draft.room.players.get_mut(id).unwrap(),
        "huthien.command",
        None,
    );
    if !draft.publish(state, room, "huthien.command") {
        return Some(fail("Chưa xác nhận lưu trữ; hãy đồng bộ rồi thử lại."));
    }
    out["ht"] = legacy_status(state, &room.players[id], now).unwrap();
    Some(out)
}

fn gate(s: &Value, id: &str, from: usize, to: usize, now: i64) -> bool {
    if !(1..=4).contains(&to) || to == from {
        return false;
    }
    if s["raidLoot"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|l| l["carrier"] == id && l["owner"].is_null())
    {
        return false;
    }
    if to < from {
        return true;
    }
    match (from, to) {
        (1, 2) => member(s, id)
            .and_then(|m| m["side"].as_str())
            .and_then(|side| team_index(s, side))
            .is_some_and(|i| s["raidTeams"][i]["open"] == true),
        (2, 3) => s["raidFloors"][1]["cleared"] == true,
        (2, 4) | (3, 4) => {
            s["raidFloors"][2]["cleared"] == true && now < s["end"].as_i64().unwrap_or(0)
        }
        _ => false,
    }
}

fn reset_apex_fire(s: &mut Value) {
    for boss in s["raidFloors"][2]["mobs"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .filter(|m| m["kind"] == "htd_dinh" && m["fire"].is_object())
    {
        // Retain the monotonic sequence through cancellation. A new raid
        // receives a fresh boss instead of inheriting a previous fire phase.
        boss["fire"] = json!({"sequence":boss["fire"]["sequence"].as_u64().unwrap_or(0)});
    }
}

fn fire_target(p: &OnlinePlayer, s: &Value, room: &MapRoom, now: i64) -> bool {
    valid(p, now)
        && p.save[SAVE]["id"] == s["id"]
        && own_stage(s, &p.id) == 3
        && p.map_id == room.map_id
        && p.khu == room.khu
        && p.save[SAVE]["pendingWarp"].is_null()
        && !p.downed
        && p.hp.is_finite()
        && p.hp > 0.0
        && p.x.is_finite()
        && p.y.is_finite()
}

fn fire_recipient(state: &AppState, p: &OnlinePlayer) -> Value {
    json!({"epoch":p.map_epoch,
        "session":state.active_sessions.get(&p.user_id).map(|v|v.value().clone())})
}

fn tick_apex_fire(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    // Other floors may commit the same canonical raid. They must neither
    // resolve its fire nor consume the floor-three room's warning sequence.
    if room.map_id != MAPS[2] || s["khu"].as_u64() != Some(room.khu as u64) {
        return;
    }
    let Some(index) = s["raidFloors"][2]["mobs"]
        .as_array()
        .and_then(|mobs| mobs.iter().position(|m| m["kind"] == "htd_dinh"))
    else {
        return;
    };
    let boss = s["raidFloors"][2]["mobs"][index].clone();
    let hp = boss["hp"].as_f64().unwrap_or(0.0);
    let max = boss["max"].as_f64().unwrap_or(0.0);
    if s["done"] == true
        || boss["dead"] == true
        || !hp.is_finite()
        || !max.is_finite()
        || hp <= 0.0
        || max <= 0.0
        || hp / max > APEX_FIRE_HP
    {
        reset_apex_fire(s);
        return;
    }
    let mut fire = if boss["fire"].is_object() {
        boss["fire"].clone()
    } else {
        json!({"sequence":0})
    };
    if let Some(impact) = fire["impactAt"].as_i64() {
        if now >= impact {
            let x = fire["x"].as_f64().unwrap_or(f64::NAN);
            let y = fire["y"].as_f64().unwrap_or(f64::NAN);
            // Expired warnings never turn a paused room/restart into a
            // backlog of surprise hits. At most this one pending cast may
            // resolve, with a fresh cooldown starting at the current tick.
            if now.saturating_sub(impact) <= 1000 {
                let targets: Vec<_> = room
                    .players
                    .values()
                    .filter(|p| fire_target(p, s, room, now))
                    .filter(|p| (p.x - x).hypot(p.y - y) <= APEX_FIRE_RADIUS)
                    .filter(|p| {
                        // A reconnect/new arrival that has not received this
                        // cast's warning cannot take an unannounced hit.
                        room.social_runtime.get(APEX_FIRE_WARNING).is_some_and(|v| {
                            v["cast"] == json!([s["id"], fire["sequence"]])
                                && v["players"][&p.id]["connection"] == fire_recipient(state, p)
                                && v["players"][&p.id]["at"]
                                    .as_i64()
                                    .is_some_and(|at| impact.saturating_sub(at) >= 300)
                        })
                    })
                    .map(|p| (p.id.clone(), p.hp_max.max(0.0) * 0.2))
                    .collect();
                for (id, damage) in targets {
                    crate::systems::combat::damage_player_with_passives(
                        state,
                        room,
                        "huthien.apex_fire",
                        &id,
                        damage,
                        now,
                        false,
                    );
                }
            }
            fire["impactAt"] = Value::Null;
            fire["resolvedAt"] = json!(now);
            fire["nextAt"] = json!(now.saturating_add(APEX_FIRE_COOLDOWN));
            s["raidFloors"][2]["mobs"][index]["fire"] = fire;
            return;
        }
    } else if now >= fire["nextAt"].as_i64().unwrap_or(0) {
        let x = boss["x"].as_f64().unwrap_or(f64::NAN);
        let y = boss["y"].as_f64().unwrap_or(f64::NAN);
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        fire["sequence"] = json!(fire["sequence"].as_u64().unwrap_or(0).saturating_add(1));
        fire["impactAt"] = json!(now.saturating_add(APEX_FIRE_WINDUP));
        fire["x"] = json!(x);
        fire["y"] = json!(y);
    } else {
        return;
    }
    let sequence = json!([s["id"], fire["sequence"]]);
    let key = APEX_FIRE_WARNING;
    if room
        .social_runtime
        .get(key)
        .is_none_or(|v| v["cast"] != sequence)
    {
        room.social_runtime
            .insert(key.into(), json!({"cast":sequence,"players":{}}));
    }
    let x = fire["x"].as_f64().unwrap();
    let y = fire["y"].as_f64().unwrap();
    let warned: Vec<_> = room
        .players
        .values()
        .filter(|p| fire_target(p, s, room, now))
        .filter(|p| {
            // An affected player gets the ground warning even across a
            // sight-blocking shelf. Far hidden bosses/players are not sent.
            (p.x - x).hypot(p.y - y) <= APEX_FIRE_RADIUS || fog_visible_at(state, p, x, y)
        })
        .filter(|p| {
            room.social_runtime[key]["players"][&p.id]["connection"] != fire_recipient(state, p)
        })
        .map(|p| p.id.clone())
        .collect();
    let packet = json!({"op":"act","k":"long_luu_tinh","pts":[{"x":x,"y":y}],
        "w":fire["impactAt"].as_i64().unwrap().saturating_sub(now),
        "r":APEX_FIRE_RADIUS,"mau":"xanh_tim"});
    for id in warned {
        // Deliberately omit boss/source IDs and projectile origin: this is
        // a ground hazard warning, not an enemy-visibility exception.
        send_to_player(&room.players[&id], &packet);
        room.social_runtime.get_mut(key).unwrap()["players"][&id] =
            json!({"at":now,"connection":fire_recipient(state,&room.players[&id])});
    }
    s["raidFloors"][2]["mobs"][index]["fire"] = fire;
}

fn tick_inner(state: &AppState, room: &mut MapRoom, now: i64) {
    let ids: std::collections::BTreeSet<_> = room
        .players
        .values()
        .filter(|p| managed(p) && p.save[SAVE]["active"] == true)
        .filter_map(|p| p.save[SAVE]["id"].as_str().map(str::to_owned))
        .collect();
    for event in ids {
        let Some(mut s) = latest(state, room, &json!(event)) else {
            continue;
        };
        let before = s.clone();
        let present: Vec<_> = room
            .players
            .values()
            .filter(|p| p.save[SAVE]["id"] == event)
            .map(|p| p.id.clone())
            .collect();
        if now >= s["end"].as_i64().unwrap_or(0) {
            // Closing is checked before maturation: a delayed first tick
            // cannot award custody or an overdue sealed draw after the raid.
            s["done"] = json!(true);
            s["phase"] = json!("done");
            s["finishedAt"] = s["end"].clone();
            reset_apex_fire(&mut s);
            for loot in s["raidLoot"].as_array_mut().into_iter().flatten() {
                if loot["owner"].is_null() {
                    loot["carrier"] = Value::Null;
                    loot["entries"] = json!({});
                    loot["drawn"] = json!(true);
                }
            }
            if s != before {
                revision(room, &mut s);
            } else {
                sync(room, &s);
            }
            for id in &present {
                let p = room.players.get_mut(id).unwrap();
                let _ = claim_owned(state, p);
                p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                if p.downed {
                    crate::systems::combat::revive_player(p, 0.7);
                }
                send_status(state, p, now);
            }
            publish_loot(room, &s);
            continue;
        }
        tick_apex_fire(state, room, &mut s, now);
        for id in &present {
            let Some(i) = member_index(&s, id) else {
                continue;
            };
            // The recovered client names a permanently burning corridor but
            // exposes no private damage table. Local rule: one native hit of
            // 7.5% maximum HP each second, including while flying.
            let corridor = room
                .players
                .get(id)
                .filter(|p| {
                    valid(p, now)
                        && !p.downed
                        && p.save[SAVE]["pendingWarp"].is_null()
                        && own_stage(&s, id) == 2
                        && in_rect(&s["raidFloors"][1]["corridor"], p.x, p.y)
                        && now.saturating_sub(s["roster"][i]["corridorAt"].as_i64().unwrap_or(0))
                            >= 1000
                })
                .map(|p| p.hp_max.max(0.0) * 0.075);
            if let Some(damage) = corridor {
                s["roster"][i]["corridorAt"] = json!(now);
                crate::systems::combat::damage_player_with_passives(
                    state,
                    room,
                    "huthien.corridor",
                    id,
                    damage,
                    now,
                    true,
                );
            }
            let p = room.players.get_mut(id).unwrap();
            record_down(&mut s, p, now);
            if p.downed && now >= p.downed_until_ms && s["done"] != true {
                crate::systems::combat::revive_player(p, 0.7);
                p.invuln_until_ms = now + 3000;
            }
            if now - s["roster"][i]["lastSeen"].as_i64().unwrap_or(0) >= 1000 {
                s["roster"][i]["lastSeen"] = json!(now);
            }
            if p.save[SAVE]["pendingWarp"].is_object() || p.downed {
                continue;
            }
            let stage = own_stage(&s, id);
            if p.map_id != MAPS[stage - 1] || p.khu as u64 != s["khu"].as_u64().unwrap_or(0) {
                continue;
            }
            s["roster"][i]["lastX"] = json!(p.x);
            s["roster"][i]["lastY"] = json!(p.y);
            if stage == 1
                && now >= s["start"].as_i64().unwrap_or(now) + 900_000
                && member(&s, id)
                    .and_then(|m| m["side"].as_str())
                    .and_then(|side| team_index(&s, side))
                    .is_some_and(|t| s["raidTeams"][t]["open"] != true)
            {
                s["roster"][i]["left"] = json!(true);
                drop_carried(&mut s, id, p.x, p.y, stage, now);
                p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                continue;
            }
            if stage == 2 && gate(&s, id, 2, 4, now) && (p.x - 848.0).hypot(p.y - 592.0) <= 48.0 {
                s["roster"][i]["stage"] = json!(4);
                s["roster"][i]["arrival"] = Value::Null;
                continue;
            }
            if let Some(map) = state.find_map_def(&p.map_id) {
                for portal in map["portals"].as_array().into_iter().flatten() {
                    let Some(to) = portal["toMap"]
                        .as_str()
                        .and_then(|to| MAPS.iter().position(|m| *m == to))
                        .map(|i| i + 1)
                    else {
                        continue;
                    };
                    if gate(&s, id, stage, to, now)
                        && portal["tx"]
                            .as_f64()
                            .zip(portal["ty"].as_f64())
                            .is_some_and(|(x, y)| {
                                (p.x - (x + 0.5) * 32.0).hypot(p.y - (y + 0.5) * 32.0) <= 64.0
                            })
                    {
                        s["roster"][i]["stage"] = json!(to);
                        s["roster"][i]["arrival"] = json!({"stage":to,
                            "tx":portal["targetSpawn"]["tx"],"ty":portal["targetSpawn"]["ty"]});
                        break;
                    }
                }
            }
        }
        release_missing(state, room, &mut s, now);
        let loot_count = s["raidLoot"].as_array().map(Vec::len).unwrap_or(0);
        for li in 0..loot_count {
            if s["raidLoot"][li]["stage"]
                .as_u64()
                .and_then(|stage| MAPS.get(stage.saturating_sub(1) as usize))
                .is_none_or(|map| *map != room.map_id)
                || s["raidLoot"][li]["drawn"] == true
            {
                continue;
            }
            if !s["raidLoot"][li]["owner"].is_null() {
                continue;
            }
            if let Some(carrier) = s["raidLoot"][li]["carrier"].as_str().map(str::to_owned) {
                if room
                    .players
                    .get(&carrier)
                    .is_some_and(|p| !p.downed && p.hp > 0.0 && p.hp.is_finite())
                    && now >= s["raidLoot"][li]["heldAt"].as_i64().unwrap_or(i64::MAX) + 30_000
                {
                    s["raidLoot"][li]["owner"] = json!(carrier);
                    s["raidLoot"][li]["carrier"] = Value::Null;
                }
            }
            if s["raidLoot"][li]["sealed"] != true {
                continue;
            }
            let entries = s["raidLoot"][li]["entries"]
                .as_object()
                .cloned()
                .unwrap_or_default();
            for (id, entry) in entries {
                let valid = room.players.get(&id).is_some_and(|p| {
                    !p.downed
                        && p.hp > 0.0
                        && p.hp.is_finite()
                        && own_stage(&s, &id) as u64
                            == s["raidLoot"][li]["stage"].as_u64().unwrap_or(0)
                        && (p.x - entry["x"].as_f64().unwrap_or(0.0))
                            .hypot(p.y - entry["y"].as_f64().unwrap_or(0.0))
                            <= 8.0
                        && (p.x - s["raidLoot"][li]["x"].as_f64().unwrap_or(0.0))
                            .hypot(p.y - s["raidLoot"][li]["y"].as_f64().unwrap_or(0.0))
                            <= 72.0
                });
                if valid {
                    if now >= entry["since"].as_i64().unwrap_or(i64::MAX) + 3000 {
                        s["raidLoot"][li]["entries"][&id]["ready"] = json!(true);
                    }
                } else if let Some(entries) = s["raidLoot"][li]["entries"].as_object_mut() {
                    entries.remove(&id);
                }
            }
            if now >= s["raidLoot"][li]["drawAt"].as_i64().unwrap_or(i64::MAX) {
                let candidates: Vec<_> = s["raidLoot"][li]["entries"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter(|(_, v)| v["ready"] == true)
                    .filter_map(|(id, _)| {
                        member(&s, id)
                            .and_then(|m| m["contribution"].as_f64())
                            .filter(|v| v.is_finite() && *v > 0.0)
                            .map(|w| (id.clone(), w))
                    })
                    .collect();
                let total: f64 = candidates.iter().map(|(_, w)| w).sum();
                if total > 0.0 {
                    let mut draw = rand::random::<f64>() * total;
                    for (id, weight) in candidates {
                        draw -= weight;
                        if draw <= 0.0 {
                            s["raidLoot"][li]["owner"] = json!(id);
                            break;
                        }
                    }
                }
                s["raidLoot"][li]["drawn"] = json!(true);
            }
        }
        if now >= s["end"].as_i64().unwrap_or(0) {
            s["done"] = json!(true);
            s["phase"] = json!("done");
            s["finishedAt"] = json!(now);
        }
        if s != before {
            revision(room, &mut s);
        } else {
            sync(room, &s);
        }
        for id in &present {
            let p = room.players.get_mut(id).unwrap();
            let _ = claim_owned(state, p);
            if s["done"] == true {
                p.save[SAVE]["active"] = json!(false);
                p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                if p.downed {
                    crate::systems::combat::revive_player(p, 0.7);
                }
            }
            if now - s["raidHeartbeat"].as_i64().unwrap_or(0) >= 1000 {
                send_status(state, p, now);
            }
        }
        if let Some(seed) = room
            .players
            .values()
            .find(|p| p.save[SAVE]["id"] == event && p.map_id == room.map_id && p.khu == room.khu)
        {
            if MAPS.contains(&room.map_id.as_str()) {
                let view = personal(&s, &seed.id);
                load_stage(state, room, &view);
            }
        }
        publish_loot(room, &s);
    }
}

fn publish_loot(room: &mut MapRoom, s: &Value) {
    let drops:Vec<_>=s["raidLoot"].as_array().into_iter().flatten().filter(|l|
        l["stage"].as_u64().and_then(|stage|MAPS.get(stage.saturating_sub(1) as usize)).is_some_and(|map|*map==room.map_id)
        &&l["owner"].is_null()&&l["carrier"].is_null()&&l["drawn"]!=true)
        .map(|l|json!({"id":l["id"],"item":if l["sealed"]==true{json!("vn_quang_cau")}else{l["item"].clone()},
            "n":if l["sealed"]==true{json!(1)}else{l["n"].clone()},"x":l["x"],"y":l["y"],"ht":true,"khoa":true,
            "vn":if l["sealed"]==true{3000}else{0},"cam":l["sealed"]!=true,"an":l["sealed"]==true,"age":2,
            "pa":Value::Null})).collect();
    let current = json!(drops);
    if room.social_runtime.get("huthien_loot_view") == Some(&current) {
        return;
    }
    let old = room
        .social_runtime
        .get("huthien_loot_view")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for l in old {
        broadcast_room(room, &json!({"op":"loot_gone","id":l["id"]}));
    }
    if !drops.is_empty() {
        broadcast_room(room, &json!({"op":"loot","l":drops}));
    }
    room.social_runtime
        .insert("huthien_loot_view".into(), current);
}

pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    // Calendar snapshots are independent facts, never reward receipts.
    let ky = calendar(now);
    if now >= ky["baoLuc"].as_i64().unwrap()
        && state
            .runtime_document(JOURNAL)
            .is_none_or(|v| v["id"] != ky["id"])
    {
        if let Err(e) = lock_roster(state, now) {
            tracing::error!(%e,"Cannot checkpoint Hư Thiên roster");
            return;
        }
    }
    if !room
        .players
        .values()
        .any(|p| managed(p) && p.save[SAVE]["active"] == true)
    {
        return;
    }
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
    draft.publish(state, room, "huthien.tick");
}

#[cfg(test)]
#[path = "social_hu_thien_raid_tests.rs"]
mod tests;
