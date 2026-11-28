//! Phong Địa registration, escrow, territory ownership and beacon combat.
use crate::state::{AppState, EnemyInstance, MapRoom, OnlinePlayer, SectRecord};
use crate::systems::combat::{broadcast_room, send_to_player};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;

const MAP: &str = "phong_dia";
const RUNTIME: &str = "phong-dia";
const DAY: i64 = 86_400_000;
const WEEK: i64 = 7 * DAY;

#[derive(Debug)]
struct TerritoryCommitError {
    published: bool,
    error: anyhow::Error,
}

impl std::fmt::Display for TerritoryCommitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.error, f)
    }
}

impl From<anyhow::Error> for TerritoryCommitError {
    fn from(error: anyhow::Error) -> Self {
        Self {
            published: false,
            error,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Schedule {
    starts: i64,
    locks: i64,
    ends: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Signup {
    sect: String,
    name: String,
    receipt: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Owner {
    sect: String,
    name: String,
    until: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SectOp {
    receipt: String,
    sect: String,
    stones: i64,
    rank: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Session {
    schedule: Schedule,
    #[serde(default)]
    entries: BTreeMap<u32, Vec<Signup>>,
    #[serde(default)]
    beacons: BTreeMap<u32, Value>,
    #[serde(default)]
    started: bool,
    #[serde(default)]
    finished: bool,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TerritoryRegistry {
    #[serde(default)]
    current: Option<Session>,
    #[serde(default)]
    owners: BTreeMap<u32, Owner>,
    #[serde(default)]
    operations: Vec<SectOp>,
    #[serde(default)]
    history: Vec<Value>,
    #[serde(default)]
    counter: u64,
    #[serde(default)]
    warps: HashMap<String, Value>,
    #[serde(skip)]
    last_send: i64,
}

impl TerritoryRegistry {
    #[cfg(test)]
    pub fn load(state: &AppState) -> anyhow::Result<Self> {
        Ok(state
            .runtime_document("territory")
            .map(serde_json::from_value)
            .transpose()?
            .unwrap_or_default())
    }

    fn persist(&self, state: &AppState) -> Result<(), TerritoryCommitError> {
        let document = serde_json::to_value(self).map_err(anyhow::Error::from)?;
        state
            .save_runtime_document("territory", &document)
            .map_err(|error| TerritoryCommitError {
                published: state.runtime_document("territory").as_ref() == Some(&document),
                error,
            })
    }
    fn ensure(&mut self, now: i64) {
        if self
            .current
            .as_ref()
            .is_none_or(|s| s.finished && now >= s.schedule.ends)
        {
            self.current = Some(Session {
                schedule: schedule(now),
                entries: BTreeMap::new(),
                beacons: BTreeMap::new(),
                started: false,
                finished: false,
            });
        }
    }
    fn log(&mut self, kind: &str, khu: u32, name: &str, old: &str, now: i64) {
        self.history.insert(
            0,
            json!({"loai":kind,"khu":khu,"ten":name,"tuTen":old,"luc":now}),
        );
        self.history.truncate(80);
    }
}

fn schedule(now: i64) -> Schedule {
    let today = (now + 25_200_000).div_euclid(DAY);
    for offset in 0..8 {
        let day = today + offset;
        if (day + 4).rem_euclid(7) != 4 {
            continue;
        }
        let starts = day * DAY - 25_200_000 + 21 * 3_600_000;
        if starts + 1_800_000 > now {
            return Schedule {
                starts,
                locks: starts - 1_800_000,
                ends: starts + 1_800_000,
            };
        }
    }
    unreachable!("a Thursday exists within eight days")
}
fn number(v: &Value, k: &str) -> f64 {
    v[k].as_f64().filter(|n| n.is_finite()).unwrap_or(0.0)
}
fn rule(state: &AppState, k: &str) -> f64 {
    number(&state.world_data["PhongDia"]["LUAT"], k)
}
fn fail(state: &AppState, code: &str) -> Value {
    json!({"ok":false,"ma":code,"why":state.world_data["PhongDia"]["LOI"][code].as_str().unwrap_or("Chưa thực hiện được.")})
}
fn member(state: &AppState, id: &str) -> Option<SectRecord> {
    state
        .sects
        .iter()
        .find(|s| s.chu_id == id || s.thanh_vien.iter().any(|m| m["id"] == id))
        .map(|s| s.value().clone())
}
fn joined(s: &SectRecord, id: &str) -> Option<i64> {
    s.thanh_vien
        .iter()
        .find(|m| m["id"] == id)
        .and_then(|m| m["vaoLuc"].as_i64())
        .filter(|t| *t > 0)
        .or_else(|| {
            (s.chu_id == id)
                .then(|| s.co["taoLuc"].as_i64())
                .flatten()
                .filter(|t| *t > 0)
        })
}
fn can_register(s: &SectRecord, id: &str) -> bool {
    s.chu_id == id
        || s.thanh_vien.iter().any(|m| {
            m["id"] == id
                && ["truong_lao", "Trưởng Lão", "Hộ Pháp"]
                    .contains(&m["chuc"].as_str().unwrap_or(""))
        })
}
fn rank(khu: u32) -> &'static str {
    if khu <= 4 {
        "thuong"
    } else if khu <= 16 {
        "trung"
    } else {
        "ha"
    }
}
pub fn khu_count(map: &str) -> u32 {
    if map == MAP {
        40
    } else {
        5
    }
}
pub fn exp_multiplier(map: &str, khu: u32) -> f64 {
    if map != MAP || !(1..=40).contains(&khu) {
        1.0
    } else if khu <= 4 {
        2.0
    } else if khu <= 16 {
        1.5
    } else {
        1.0
    }
}
pub fn enemy_snapshot(room: &MapRoom, enemy: &EnemyInstance, now: i64) -> Value {
    let mut value = enemy.to_snap_json();
    if enemy.enemy_type == "pd_bia" {
        let b = room.social_runtime.get(RUNTIME).unwrap_or(&Value::Null);
        value["bs"] = json!(b["seq"].as_u64().unwrap_or(0));
        value["tg"] = json!(b["blastAt"].as_i64().is_some_and(|at| at > now));
    }
    value
}

fn stage_operations(sects: &mut [SectRecord], ops: &[SectOp]) -> anyhow::Result<()> {
    for op in ops {
        let Some(sect) = sects.iter_mut().find(|sect| sect.id == op.sect) else {
            // A dissolved sect has no treasury or territory to pay back into.
            continue;
        };
        let already = sect.co["phongDiaReceipts"]
            .as_array()
            .is_some_and(|a| a.iter().any(|r| r.as_str() == Some(&op.receipt)));
        if !already {
            if !sect.co.is_object() {
                sect.co = json!({});
            }
            if op.stones < 0 {
                let debit = op
                    .stones
                    .checked_neg()
                    .ok_or_else(|| anyhow::anyhow!("Cọc Phong Địa vượt giới hạn."))?;
                if sect.quy < debit {
                    anyhow::bail!("Quỹ tông không đủ trả cọc đã ghi nhận.");
                }
            }
            sect.quy = sect
                .quy
                .checked_add(op.stones)
                .ok_or_else(|| anyhow::anyhow!("Quỹ tông vượt giới hạn."))?;
            if let Some(rank) = &op.rank {
                if !sect.co["phongDia"].is_object() {
                    sect.co["phongDia"] = json!({});
                }
                let total = sect.co["phongDia"][rank]
                    .as_u64()
                    .unwrap_or(0)
                    .saturating_add(1);
                sect.co["phongDia"][rank] = json!(total);
            }
            let mut receipts = sect.co["phongDiaReceipts"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            receipts.push(json!(op.receipt));
            sect.co["phongDiaReceipts"] = json!(receipts);
        }
    }
    Ok(())
}

/// Caller holds territory and market locks. The registry, treasury changes and
/// replay receipts become visible together, including legacy journal recovery.
fn apply_operations(
    state: &AppState,
    reg: &mut TerritoryRegistry,
) -> Result<(), TerritoryCommitError> {
    let mut committed = reg.clone();
    committed.operations.clear();
    let document = serde_json::to_value(&committed).map_err(anyhow::Error::from)?;
    match state.transact_sect_document_state(
        "territory",
        &document,
        |sects| match stage_operations(sects, &reg.operations) {
            Ok(()) => (json!({"ok":true}), true),
            Err(error) => (json!({"ok":false,"why":error.to_string()}), false),
        },
    ) {
        Ok(result) if result["ok"] == true => {
            *reg = committed;
            Ok(())
        }
        Ok(result) => Err(anyhow::anyhow!(
            "{}",
            result["why"].as_str().unwrap_or("Không lưu được quỹ tông.")
        )
        .into()),
        Err(error) => {
            if error.published {
                *reg = committed;
            }
            Err(TerritoryCommitError {
                published: error.published,
                error: anyhow::anyhow!(error),
            })
        }
    }
}

fn entry_code(
    state: &AppState,
    reg: &TerritoryRegistry,
    p: &OnlinePlayer,
    khu: u32,
    now: i64,
) -> Option<&'static str> {
    if !(1..=40).contains(&khu) {
        return Some("khong_co");
    }
    let sect = member(state, &p.id);
    if let Some(s) = reg
        .current
        .as_ref()
        .filter(|s| s.started && !s.finished && now >= s.schedule.starts && now < s.schedule.ends)
    {
        if let Some(entries) = s.entries.get(&khu).filter(|entries| entries.len() >= 2) {
            let Some(sect) = sect else {
                return Some("dang_tranh");
            };
            if !entries.iter().any(|e| e.sect == sect.id) {
                return Some("dang_tranh");
            }
            if joined(&sect, &p.id).is_none_or(|at| at > s.schedule.starts - DAY) {
                return Some("moi_vao");
            }
            return None;
        }
    }
    if let Some(owner) = reg
        .owners
        .get(&khu)
        .filter(|o| o.until > now && state.sects.contains_key(&o.sect))
    {
        let Some(sect) = sect.filter(|s| s.id == owner.sect) else {
            return Some("chu_khac");
        };
        if joined(&sect, &p.id).is_none_or(|at| now - at < DAY) {
            return Some("moi_vao");
        }
    }
    None
}
pub async fn entry_error(
    state: &Arc<AppState>,
    p: &OnlinePlayer,
    map: &str,
    khu: u32,
    now: i64,
) -> Option<String> {
    if map != MAP {
        return None;
    }
    let reg = state.territory.lock().await;
    entry_code(state, &reg, p, khu, now).map(|code| {
        state.world_data["PhongDia"]["LOI"][code]
            .as_str()
            .unwrap_or("Không vào được khu.")
            .into()
    })
}
/// Public `khuNenVao`: a registered battle, own land, then vacant land backwards.
/// Like entry_error, call without holding a room guard (registry precedes rooms).
pub async fn suggested_khu(state: &Arc<AppState>, p: &OnlinePlayer, now: i64) -> Option<u32> {
    let reg = state.territory.lock().await;
    let sect = member(state, &p.id);
    let contested = |khu: u32| {
        reg.current.as_ref().is_some_and(|s| {
            s.started
                && !s.finished
                && now >= s.schedule.starts
                && now < s.schedule.ends
                && s.entries
                    .get(&khu)
                    .is_some_and(|entries| entries.len() >= 2)
        })
    };
    let owned = |khu: u32| {
        reg.owners
            .get(&khu)
            .filter(|o| o.until > now && state.sects.contains_key(&o.sect))
    };
    if let Some(sect) = sect {
        if let Some(khu) =
            (1..=40).find(|&khu| contested(khu) && entry_code(state, &reg, p, khu, now).is_none())
        {
            return Some(khu);
        }
        if let Some(khu) = (1..=40).find(|&khu| {
            owned(khu).is_some_and(|o| o.sect == sect.id)
                && entry_code(state, &reg, p, khu, now).is_none()
        }) {
            return Some(khu);
        }
    }
    (1..=40)
        .rev()
        .find(|&khu| !contested(khu) && owned(khu).is_none())
}
fn packet(state: &AppState, reg: &TerritoryRegistry, p: &OnlinePlayer, now: i64) -> Value {
    let timetable = reg
        .current
        .as_ref()
        .map(|s| s.schedule.clone())
        .unwrap_or_else(|| schedule(now));
    let sect = member(state, &p.id);
    let rows:Vec<_>=(1..=40).map(|khu|{
        let entries=reg.current.as_ref().and_then(|s|s.entries.get(&khu));
        let battle=reg.current.as_ref().and_then(|s|s.beacons.get(&khu)).filter(|_|now>=timetable.starts&&now<timetable.ends);
        let owner=reg.owners.get(&khu).filter(|o|o.until>now&&state.sects.contains_key(&o.sect));
        json!({"k":khu,"chu":owner.map(|o|o.name.as_str()),"minh":owner.is_some_and(|o|sect.as_ref().is_some_and(|s|s.id==o.sect)),
            "ghi":entries.map(Vec::len).unwrap_or(0),"toiGhi":entries.is_some_and(|e|e.iter().any(|e|sect.as_ref().is_some_and(|s|s.id==e.sect))),
            "toiTranh":battle.is_some()&&entries.is_some_and(|e|e.iter().any(|e|sect.as_ref().is_some_and(|s|s.id==e.sect))),
            "tranh":battle.map(|b|b["names"].clone()),"giu":battle.and_then(|b|b["holderName"].as_str()),
            "baoHo":battle.map(|b|(b["protectedUntil"].as_i64().unwrap_or(0)-now).max(0)).unwrap_or(0),
            "cam":entry_code(state,reg,p,khu,now).is_some()})
    }).collect();
    let history: Vec<_> = reg
        .history
        .iter()
        .take(10)
        .map(|h| {
            let mut h = h.clone();
            h["truoc"] = json!((now - h["luc"].as_i64().unwrap_or(now)).max(0));
            h
        })
        .collect();
    json!({"bayGio":now,"conKhoa":(timetable.locks-now).max(0),"conTranh":(timetable.starts-now).max(0),"conHet":(timetable.ends-now).max(0),
        "tong":sect.as_ref().map(|s|json!({"id":s.id,"ten":s.ten,"quy":s.quy,"ghiDuoc":can_register(s,&p.id)})),"khu":rows,"nhatKy":history,
        "khuNay":if p.map_id==MAP{p.khu}else{0}})
}

pub async fn handle(
    state: &Arc<AppState>,
    room: &Arc<RwLock<MapRoom>>,
    id: &str,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Value {
    tick(state, now).await;
    let mut reg = state.territory.lock().await;
    reg.ensure(now);
    let Some(p) = room.read().await.players.get(id).cloned() else {
        return fail(state, "khong_tong");
    };
    if cmd == "phongdia.xem" {
        return json!({"ok":true,"st":packet(state,&reg,&p,now)});
    }
    if !["phongdia.ghiDanh", "phongdia.huy"].contains(&cmd) {
        return fail(state, "khong_co");
    }
    // All treasury users share this lock; reserve the deposit before another
    // sect action can spend the balance checked below.
    let _treasury_guard = state.market_lock.lock().await;
    if !reg.operations.is_empty() {
        if let Err(error) = apply_operations(state, &mut reg) {
            return json!({"ok":false,"applied":error.published,"pending":error.published,
                "why":format!("Cọc đang chờ lưu bền vững: {error}")});
        }
    }
    let Some(sect) = member(state, id) else {
        return fail(state, "khong_tong");
    };
    if !can_register(&sect, id) {
        return fail(state, "chuc");
    }
    let khu = payload["khu"]
        .as_u64()
        .filter(|n| (1..=40).contains(n))
        .unwrap_or(0) as u32;
    if khu == 0 {
        return fail(state, "khong_co");
    }
    let session = reg.current.as_ref().unwrap();
    if now >= session.schedule.locks {
        return fail(state, "da_khoa");
    }
    let found = session
        .entries
        .get(&khu)
        .is_some_and(|v| v.iter().any(|e| e.sect == sect.id));
    let count = session
        .entries
        .values()
        .filter(|v| v.iter().any(|e| e.sect == sect.id))
        .count();
    if cmd == "phongdia.ghiDanh" {
        if found {
            return fail(state, "da_ghi");
        }
        if count >= 2 {
            return fail(state, "du_khu");
        }
        if sect.quy < 20_000 {
            return fail(state, "thieu_quy");
        }
    } else if !found {
        return fail(state, "chua_ghi");
    }
    let before = reg.clone();
    reg.counter = reg.counter.saturating_add(1);
    let receipt = format!(
        "pd:{}:{}:{}:{}",
        session_start(&reg),
        khu,
        reg.counter,
        if cmd.ends_with("huy") {
            "refund"
        } else {
            "deposit"
        }
    );
    if cmd == "phongdia.ghiDanh" {
        reg.current
            .as_mut()
            .unwrap()
            .entries
            .entry(khu)
            .or_default()
            .push(Signup {
                sect: sect.id.clone(),
                name: sect.ten.clone(),
                receipt: receipt.clone(),
            });
    } else {
        reg.current
            .as_mut()
            .unwrap()
            .entries
            .get_mut(&khu)
            .unwrap()
            .retain(|e| e.sect != sect.id);
    }
    reg.operations.push(SectOp {
        receipt,
        sect: sect.id,
        stones: if cmd.ends_with("huy") {
            20_000
        } else {
            -20_000
        },
        rank: None,
    });
    if let Err(error) = apply_operations(state, &mut reg) {
        if !error.published {
            *reg = before;
        }
        return json!({"ok":false,"applied":error.published,"pending":error.published,
            "why":if error.published {"Thao tác đã ghi nhận; đang đồng bộ lưu trữ. Hãy mở lại Phong Địa.".to_owned()}
                else {format!("Không lưu được cọc Phong Địa: {error}")},
            "st":packet(state,&reg,&p,now)});
    }
    json!({"ok":true,"toast":if cmd.ends_with("huy"){"Đã rút và hoàn đủ cọc."}else{"Đã ghi danh Phong Địa."},"st":packet(state,&reg,&p,now)})
}
fn session_start(reg: &TerritoryRegistry) -> i64 {
    reg.current.as_ref().map(|s| s.schedule.starts).unwrap_or(0)
}

fn new_beacon(state: &AppState, s: &Schedule, entries: &[Signup]) -> Value {
    let hp = rule(state, "HP");
    json!({"session":s.starts,"starts":s.starts,"ends":s.ends,"entries":entries.iter().map(|e|e.sect.clone()).collect::<Vec<_>>(),
        "names":entries.iter().map(|e|e.name.clone()).collect::<Vec<_>>(),"holder":null,"holderName":null,"protectedUntil":0,
        "hp":hp,"hm":hp,"breaks":0,"ledger":[],"buckets":{},"lastTick":s.starts,"blastNext":s.starts+5000,
        "blastAt":0,"blastLeft":0,"seq":0,"history":[]})
}
fn beacon_enemy(state: &AppState, runtime: &Value) -> EnemyInstance {
    let x = (number(&state.world_data["PhongDia"]["BIA_O"], "tx") + 0.5) * 32.0;
    let y = (number(&state.world_data["PhongDia"]["BIA_O"], "ty") + 0.5) * 32.0;
    EnemyInstance {
        id: "pd_bia".into(),
        enemy_type: "pd_bia".into(),
        name: "Bia Phong Địa".into(),
        x,
        y,
        spawn_x: x,
        spawn_y: y,
        dir: 0,
        state: "idle".into(),
        hp: number(runtime, "hp"),
        hp_max: number(runtime, "hm"),
        atk: 0.0,
        exp: 0,
        range: 0.0,
        speed: 0.0,
        aggressive: false,
        is_boss: false,
        natural_spawn: false,
        mutant: false,
        variant_base: None,
        dead: false,
        respawn_at_ms: 0,
        aggro_target: None,
        last_attack_ms: 0,
        burn_t: 0.0,
        burn_dps: 0.0,
        poison_t: 0.0,
        poison_dps: 0.0,
        slow_t: 0.0,
        stun_t: 0.0,
        aggro_range: 0.0,
        wander_radius: 0.0,
        wander_pause: 99.0,
        leash_range: 0.0,
        hit_cooldown_ms: 99_000,
        respawn_sec: 0,
        wander_x: x,
        wander_y: y,
        next_wander_ms: i64::MAX,
    }
}
fn participant(state: &AppState, p: &OnlinePlayer, b: &Value) -> Option<SectRecord> {
    let s = member(state, &p.id)?;
    if p.downed
        || p.hp <= 0.0
        || !b["entries"]
            .as_array()?
            .iter()
            .any(|v| v.as_str() == Some(&s.id))
        || joined(&s, &p.id).is_none_or(|at| at > b["starts"].as_i64().unwrap_or(0) - DAY)
    {
        return None;
    }
    Some(s)
}
pub fn pvp(state: &AppState, room: &MapRoom, a: &str, b: &str, now: i64) -> Option<bool> {
    if room.map_id != MAP {
        return None;
    }
    let beacon = room.social_runtime.get(RUNTIME)?;
    if now < beacon["starts"].as_i64().unwrap_or(i64::MAX)
        || now >= beacon["ends"].as_i64().unwrap_or(0)
    {
        return None;
    }
    let players = room.players.get(a).zip(room.players.get(b));
    Some(
        players
            .and_then(|(a, b)| participant(state, a, beacon).zip(participant(state, b, beacon)))
            .is_some_and(|(a, b)| a.id != b.id),
    )
}

pub fn allied(
    state: &AppState,
    room: &MapRoom,
    a: &OnlinePlayer,
    b: &OnlinePlayer,
    now: i64,
) -> Option<bool> {
    if room.map_id != MAP {
        return None;
    }
    let beacon = room.social_runtime.get(RUNTIME)?;
    if now < beacon["starts"].as_i64().unwrap_or(i64::MAX)
        || now >= beacon["ends"].as_i64().unwrap_or(0)
    {
        return None;
    }
    Some(
        participant(state, a, beacon)
            .zip(participant(state, b, beacon))
            .is_some_and(|(a, b)| a.id == b.id),
    )
}

pub fn hit_beacon(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    id: &str,
    damage: f64,
    now: i64,
) -> bool {
    if !room
        .enemies
        .get(id)
        .is_some_and(|e| e.enemy_type == "pd_bia")
    {
        return false;
    }
    let Some(mut b) = room.social_runtime.get(RUNTIME).cloned() else {
        return true;
    };
    if room.map_id != MAP
        || now < b["starts"].as_i64().unwrap_or(i64::MAX)
        || now >= b["ends"].as_i64().unwrap_or(0)
        || now < b["protectedUntil"].as_i64().unwrap_or(0)
        || !damage.is_finite()
        || damage <= 0.0
    {
        return true;
    }
    let Some(sect) = room
        .players
        .get(attacker)
        .and_then(|p| participant(state, p, &b))
    else {
        return true;
    };
    if b["holder"].as_str() == Some(&sect.id) {
        return true;
    }
    let rate = rule(state, "KEP_DPS");
    let burst = rate * rule(state, "KEP_BURST_S");
    let bucket = &b["buckets"][attacker];
    let last = bucket["at"].as_i64().unwrap_or(now);
    let tokens = if bucket.is_object() {
        (number(bucket, "tokens") + rate * (now - last).max(0) as f64 / 1000.0).min(burst)
    } else {
        burst
    };
    let amount = damage.min(tokens).min(number(&b, "hp"));
    if amount <= 0.0 {
        return true;
    }
    b["buckets"][attacker] = json!({"at":now,"tokens":tokens-amount});
    let window = rule(state, "CUA_SO_MS") as i64;
    let slot = now.div_euclid((rule(state, "BUCKET_MS") as i64).max(1));
    let mut ledger = b["ledger"].as_array().cloned().unwrap_or_default();
    ledger.retain(|v| v["last"].as_i64().unwrap_or(0) > now - window);
    if let Some(row) = ledger
        .iter_mut()
        .find(|v| v["by"] == attacker && v["sect"] == sect.id && v["slot"] == slot)
    {
        row["damage"] = json!(number(row, "damage") + amount);
        row["last"] = json!(now);
    } else {
        ledger.push(json!({"by":attacker,"sect":sect.id,"name":sect.ten,"damage":amount,"first":now,"last":now,"slot":slot}));
    }
    let hp = (number(&b, "hp") - amount).max(0.0);
    b["hp"] = json!(hp);
    b["ledger"] = json!(ledger);
    broadcast_room(
        room,
        &json!({"op":"hit","id":id,"by":attacker,"dmg":amount}),
    );
    if hp <= 0.0 {
        let mut totals: BTreeMap<String, (f64, i64, Vec<String>, String)> = BTreeMap::new();
        for row in b["ledger"].as_array().into_iter().flatten() {
            let Some(sid) = row["sect"].as_str() else {
                continue;
            };
            let by = row["by"].as_str().unwrap_or("");
            if !member(state, by).is_some_and(|s| {
                s.id == sid
                    && joined(&s, by)
                        .is_some_and(|at| at <= b["starts"].as_i64().unwrap_or(0) - DAY)
            }) {
                continue;
            }
            let total = totals.entry(sid.into()).or_insert((
                0.0,
                i64::MAX,
                Vec::new(),
                row["name"].as_str().unwrap_or("").into(),
            ));
            total.0 += number(row, "damage");
            total.1 = total.1.min(row["first"].as_i64().unwrap_or(now));
            if !total.2.iter().any(|p| p == by) {
                total.2.push(by.into());
            }
        }
        let winner = totals
            .into_iter()
            .filter(|(_, v)| {
                v.0 >= rule(state, "SAT_THUONG_TOI_THIEU")
                    && v.2.len() >= rule(state, "NGUOI_TOI_THIEU") as usize
            })
            .max_by(|(ai, a), (bi, b)| {
                a.0.total_cmp(&b.0)
                    .then_with(|| b.1.cmp(&a.1))
                    .then_with(|| bi.cmp(ai))
            });
        let previous = b["holderName"].as_str().unwrap_or("").to_string();
        if let Some((winner, total)) = winner {
            b["holder"] = json!(winner);
            b["holderName"] = json!(total.3);
            let mut log = b["history"].as_array().cloned().unwrap_or_default();
            log.push(json!({"loai":"giu","ten":total.3,"tuTen":previous,"luc":now,"khu":room.khu}));
            b["history"] = json!(log);
        } else {
            b["holder"] = Value::Null;
            b["holderName"] = Value::Null;
        }
        let breaks = b["breaks"].as_u64().unwrap_or(0).saturating_add(1);
        let hm = rule(state, "HP")
            * (1.0 + rule(state, "TANG_MOI_SAP") * breaks as f64).min(rule(state, "TANG_TOI_DA"));
        b["breaks"] = json!(breaks);
        b["hm"] = json!(hm.round());
        b["hp"] = json!(hm.round());
        b["protectedUntil"] = json!(now + rule(state, "BAO_HO_MS") as i64);
        // A warning belongs to the previous holder. Never release a stale
        // pulse as soon as the new holder's protection expires.
        b["blastAt"] = json!(0);
        b["blastLeft"] = json!(0);
        b["blastNext"] = b["protectedUntil"].clone();
        b["ledger"] = json!([]);
        b["buckets"] = json!({});
        broadcast_room(
            room,
            &json!({"op":"toast","text":format!("{} giữ Bia Khu {}",b["holderName"].as_str().unwrap_or("Chưa tông nào"),room.khu)}),
        );
    }
    if let Some(e) = room.enemies.get_mut(id) {
        e.hp = number(&b, "hp");
        e.hp_max = number(&b, "hm");
    }
    room.social_runtime.insert(RUNTIME.into(), b);
    true
}

fn update_beacon(state: &AppState, room: &mut MapRoom, b: &mut Value, now: i64) {
    let until = now.min(b["ends"].as_i64().unwrap_or(now));
    let last = b["lastTick"].as_i64().unwrap_or(until);
    let seconds = (until - last).max(0) as f64 / 1000.0;
    let (x, y) = room
        .enemies
        .get("pd_bia")
        .map(|e| (e.x, e.y))
        .unwrap_or((624.0, 464.0));
    let defenders = room
        .players
        .values()
        .filter(|p| {
            (p.x - x).hypot(p.y - y) <= rule(state, "HOI_TAM")
                && participant(state, p, b).is_some_and(|s| b["holder"] == s.id)
        })
        .count();
    let heal = rule(state, "HOI_NEN")
        + (defenders as f64 * rule(state, "HOI_THU_NGUOI")).min(rule(state, "HOI_THU_TOI_DA"));
    b["hp"] = json!((number(b, "hp") + heal * seconds).min(number(b, "hm")));
    b["lastTick"] = json!(until);
    // Public Phong Địa Chấn: 2-second warning, 1–2 pulses, six nearest enemies.
    if now >= b["starts"].as_i64().unwrap_or(i64::MAX)
        && now < b["ends"].as_i64().unwrap_or(0)
        && now >= b["protectedUntil"].as_i64().unwrap_or(0)
    {
        if b["blastAt"].as_i64().unwrap_or(0) == 0
            && now >= b["blastNext"].as_i64().unwrap_or(i64::MAX)
        {
            let targets = room.players.values().any(|p| {
                (p.x - x).hypot(p.y - y) <= rule(state, "DON_BAN_KINH")
                    && participant(state, p, b).is_some_and(|s| b["holder"] != s.id)
            });
            if targets {
                b["blastAt"] = json!(now + 2000);
                b["blastLeft"] = json!(rand::thread_rng().gen_range(1..=2));
                broadcast_room(
                    room,
                    &json!({"op":"toast","text":"Phong Địa Chấn — rời khỏi Bia!"}),
                );
            } else {
                b["blastNext"] = json!(now + 500);
            }
        }
        if b["blastAt"].as_i64().is_some_and(|at| at > 0 && now >= at) {
            let mut targets: Vec<_> = room
                .players
                .values()
                .filter(|p| {
                    p.invuln_until_ms <= now
                        && (p.x - x).hypot(p.y - y) <= rule(state, "DON_BAN_KINH")
                        && participant(state, p, b).is_some_and(|s| b["holder"] != s.id)
                })
                .map(|p| (p.id.clone(), (p.x - x).hypot(p.y - y)))
                .collect();
            targets.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
            for (id, _) in targets
                .into_iter()
                .take(rule(state, "DON_TOI_DA_NGUOI") as usize)
            {
                crate::systems::combat::damage_player_with_passives(
                    state,
                    room,
                    "pd_bia",
                    &id,
                    rule(state, "DON_DAME"),
                    now,
                    false,
                );
            }
            b["seq"] = json!(b["seq"].as_u64().unwrap_or(0).saturating_add(1));
            let left = b["blastLeft"].as_u64().unwrap_or(1).saturating_sub(1);
            b["blastLeft"] = json!(left);
            b["blastAt"] = json!(if left > 0 { now + 600 } else { 0 });
            if left == 0 {
                b["blastNext"] = json!(now + (rule(state, "DON_HOI_CHIEU") * 1000.0) as i64);
            }
        }
    }
    if let Some(e) = room.enemies.get_mut("pd_bia") {
        e.hp = number(b, "hp");
        e.hp_max = number(b, "hm");
    }
}

fn award(
    reg: &mut TerritoryRegistry,
    sect: &str,
    name: &str,
    khu: u32,
    starts: i64,
    now: i64,
    kind: &str,
) {
    reg.owners.insert(
        khu,
        Owner {
            sect: sect.into(),
            name: name.into(),
            until: starts + WEEK,
        },
    );
    reg.operations.push(SectOp {
        receipt: format!("pd:award:{starts}:{khu}:{sect}"),
        sect: sect.into(),
        stones: 0,
        rank: Some(rank(khu).into()),
    });
    reg.log(kind, khu, name, "", now);
}
fn home_warp(state: &AppState) -> Value {
    let map = state.find_map_def(MAP).unwrap_or(Value::Null);
    let portal = map["portals"]
        .as_array()
        .and_then(|a| a.iter().find(|p| p["toMap"] == "mieu_hoang"));
    let (tx, ty) = portal
        .map(|p| {
            (
                number(&p["targetSpawn"], "tx"),
                number(&p["targetSpawn"], "ty"),
            )
        })
        .unwrap_or_else(|| {
            let home = state.find_map_def("mieu_hoang").unwrap_or(Value::Null);
            let spawn = &home["spawn"];
            (number(spawn, "tx"), number(spawn, "ty"))
        });
    json!({"map":"mieu_hoang","khu":1,"tx":tx,"ty":ty})
}
pub async fn pending_warp(state: &Arc<AppState>, id: &str) -> Option<Value> {
    state.territory.lock().await.warps.get(id).cloned()
}
pub async fn ack_warp(state: &Arc<AppState>, id: &str, expected: &Value) -> bool {
    let mut reg = state.territory.lock().await;
    if reg.warps.get(id) != Some(expected) {
        return false;
    }
    let warp = reg.warps.remove(id).unwrap();
    if let Err(error) = reg.persist(state) {
        if !error.published {
            reg.warps.insert(id.into(), warp);
        }
        return false;
    }
    true
}
pub async fn tick(state: &Arc<AppState>, now: i64) {
    let mut reg = state.territory.lock().await;
    // A journalled signup cannot take part until its debit is durable.
    if !reg.operations.is_empty() {
        let _treasury_guard = state.market_lock.lock().await;
        if let Err(error) = apply_operations(state, &mut reg) {
            tracing::error!(%error,"Cannot replay Phong Địa escrow");
            return;
        }
    }
    let before = reg.clone();
    let mut committed_history = Vec::new();
    reg.ensure(now);
    if let Some(mut s) = reg.current.clone() {
        if now >= s.schedule.starts && !s.started {
            s.started = true;
            reg.owners.clear();
            for (khu, entries) in &mut s.entries {
                entries.retain(|e| state.sects.contains_key(&e.sect));
                if entries.len() == 1 {
                    let one = &entries[0];
                    award(
                        &mut reg,
                        &one.sect,
                        &one.name,
                        *khu,
                        s.schedule.starts,
                        now,
                        "nhan",
                    );
                } else if entries.len() >= 2 {
                    s.beacons
                        .insert(*khu, new_beacon(state, &s.schedule, entries));
                }
            }
            reg.current = Some(s.clone());
        }
        if s.started && !s.finished {
            for (khu, saved) in &mut s.beacons {
                let arc = state.get_or_create_room(MAP, *khu);
                let mut room = arc.write().await;
                let mut runtime = room
                    .social_runtime
                    .get(RUNTIME)
                    .filter(|b| b["session"] == s.schedule.starts)
                    .cloned()
                    .unwrap_or_else(|| saved.clone());
                if !room.enemies.contains_key("pd_bia") {
                    let e = beacon_enemy(state, &runtime);
                    broadcast_room(&room, &json!({"op":"spawn","e":e.to_snap_json()}));
                    room.enemies.insert(e.id.clone(), e);
                }
                update_beacon(state, &mut room, &mut runtime, now);
                let history = runtime["history"].as_array().cloned().unwrap_or_default();
                for log in &history {
                    reg.history.insert(0, log.clone());
                }
                reg.history.truncate(80);
                room.social_runtime.insert(RUNTIME.into(), runtime.clone());
                // Keep the authoritative runtime and its history intact until
                // the registry commit succeeds; a failed close must be retryable.
                committed_history.push((arc.clone(), history));
                runtime["history"] = json!([]);
                *saved = runtime;
            }
            if now >= s.schedule.ends {
                s.finished = true;
                for (khu, b) in &s.beacons {
                    let holder = b["holder"]
                        .as_str()
                        .filter(|id| state.sects.contains_key(*id));
                    if let Some(holder) = holder {
                        award(
                            &mut reg,
                            holder,
                            b["holderName"].as_str().unwrap_or(""),
                            *khu,
                            s.schedule.starts,
                            now,
                            "thang",
                        );
                    } else {
                        reg.log("trong", *khu, "", "", now);
                    }
                    for entry in s
                        .entries
                        .get(khu)
                        .into_iter()
                        .flatten()
                        .filter(|e| Some(e.sect.as_str()) != holder)
                    {
                        reg.operations.push(SectOp {
                            receipt: format!("pd:loss:{}:{khu}:{}", s.schedule.starts, entry.sect),
                            sect: entry.sect.clone(),
                            stones: 10_000,
                            rank: None,
                        });
                    }
                }
            }
            reg.current = Some(s);
        }
    }
    reg.owners
        .retain(|_, o| o.until > now && state.sects.contains_key(&o.sect));
    let rooms: Vec<_> = state
        .rooms
        .iter()
        .filter(|r| r.key().starts_with("phong_dia:"))
        .map(|r| r.value().clone())
        .collect();
    for arc in &rooms {
        let room = arc.read().await;
        for p in room.players.values() {
            if entry_code(state, &reg, p, room.khu, now).is_some() {
                reg.warps
                    .entry(p.id.clone())
                    .or_insert_with(|| home_warp(state));
            }
        }
    }
    if serde_json::to_string(&*reg).ok() != serde_json::to_string(&before).ok() {
        let _treasury_guard = state.market_lock.lock().await;
        if let Err(error) = apply_operations(state, &mut reg) {
            if !error.published {
                *reg = before;
            }
            tracing::error!(%error,"Cannot persist Phong Địa state");
            return;
        }
    }
    for (arc, history) in committed_history {
        let mut room = arc.write().await;
        if let Some(runtime) = room.social_runtime.get_mut(RUNTIME) {
            if let Some(pending) = runtime["history"].as_array_mut() {
                pending.retain(|log| !history.contains(log));
            }
        }
    }
    for arc in &rooms {
        let mut room = arc.write().await;
        let active = reg
            .current
            .as_ref()
            .is_some_and(|s| s.started && !s.finished && s.beacons.contains_key(&room.khu));
        if !active {
            room.social_runtime.remove(RUNTIME);
            let inert = json!({"hp":rule(state,"HP"),"hm":rule(state,"HP")});
            room.enemies
                .insert("pd_bia".into(), beacon_enemy(state, &inert));
        }
    }
    if now - reg.last_send >= 1000 {
        reg.last_send = now;
        for arc in rooms {
            let room = arc.read().await;
            for p in room.players.values() {
                send_to_player(
                    p,
                    &json!({"op":"phongdia","act":"st","gon":true,"st":packet(state,&reg,p,now)}),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    #[test]
    fn exp_multiplier_matches_public_territory_ranges_only() {
        for (khu, expected) in [
            (0, 1.0),
            (1, 2.0),
            (4, 2.0),
            (5, 1.5),
            (16, 1.5),
            (17, 1.0),
            (40, 1.0),
            (41, 1.0),
            (u32::MAX, 1.0),
        ] {
            assert_eq!(exp_multiplier(MAP, khu), expected, "khu {khu}");
            assert_eq!(exp_multiplier("tan_vien", khu), 1.0);
        }
    }

    fn at(s: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(s)
            .unwrap()
            .timestamp_millis()
    }
    fn before() -> i64 {
        at("2026-12-03T20:00:00+07:00")
    }
    fn sect(id: &str, player: &str, when: i64) -> SectRecord {
        SectRecord {
            id: id.into(),
            ten: format!("Tông {id}"),
            phe: "chinh_dao".into(),
            chu_id: player.into(),
            chu_ten: player.into(),
            cap: 1,
            quy: 100_000,
            thong_bao: String::new(),
            co: json!({"taoLuc":when-2*DAY}),
            thanh_vien: vec![
                json!({"id":player,"ten":player,"chuc":"tong_chu","vaoLuc":when-2*DAY}),
            ],
            don_xin: vec![],
        }
    }
    fn player(state: &Arc<AppState>, id: &str, sid: Option<&str>) -> OnlinePlayer {
        let mut p = test_support::player(state);
        p.id = id.into();
        p.user_id = id.into();
        p.map_id = MAP.into();
        p.khu = 1;
        p.x = 650.0;
        p.y = 464.0;
        p.sect_id = sid.map(str::to_owned);
        p.sect_name = sid.map(|id| format!("Tông {id}"));
        p.save["stones"] = json!(0);
        p.save["bag"] = json!({});
        p
    }
    async fn ready() -> (Arc<AppState>, Arc<RwLock<MapRoom>>) {
        let state = test_support::state();
        let room = state.get_or_create_room(MAP, 1);
        state
            .sects
            .insert("alpha".into(), sect("alpha", "test-player", before()));
        state
            .sects
            .insert("beta".into(), sect("beta", "rival", before()));
        {
            let mut r = room.write().await;
            r.enemies.retain(|_, e| e.enemy_type == "pd_bia");
            r.players.insert(
                "test-player".into(),
                player(&state, "test-player", Some("alpha")),
            );
            r.players
                .insert("rival".into(), player(&state, "rival", Some("beta")));
            r.players
                .insert("outsider".into(), player(&state, "outsider", None));
            for p in r.players.values() {
                state.accounts.insert(
                    p.user_id.clone(),
                    crate::state::AccountRecord {
                        user_id: p.user_id.clone(),
                        username: p.name.clone(),
                        email: String::new(),
                        linked_email: None,
                        linked_email_verified: false,
                        recovery_code: None,
                        password_hash: String::new(),
                        token: format!("territory-test-{}", p.id),
                        guest: true,
                        has_char: true,
                        appearance: p.appearance.clone(),
                        save: p.persisted_save(),
                        map_id: p.map_id.clone(),
                        khu: p.khu,
                        x: p.x,
                        y: p.y,
                        dir: p.dir,
                    },
                );
            }
        }
        (state, room)
    }
    async fn register(
        state: &Arc<AppState>,
        room: &Arc<RwLock<MapRoom>>,
        id: &str,
        khu: u32,
    ) -> Value {
        handle(
            state,
            room,
            id,
            "phongdia.ghiDanh",
            &json!({"khu":khu,"gia":1,"thuong":999999}),
            before(),
        )
        .await
    }
    async fn battle() -> (Arc<AppState>, Arc<RwLock<MapRoom>>, Schedule) {
        let (s, r) = ready().await;
        assert_eq!(register(&s, &r, "test-player", 1).await["ok"], true);
        assert_eq!(register(&s, &r, "rival", 1).await["ok"], true);
        let times = schedule(before());
        tick(&s, times.starts).await;
        (s, r, times)
    }
    fn set_hp(room: &mut MapRoom, hp: f64) {
        room.social_runtime.get_mut(RUNTIME).unwrap()["hp"] = json!(hp);
        room.enemies.get_mut("pd_bia").unwrap().hp = hp;
    }
    fn capture(state: &Arc<AppState>, room: &mut MapRoom, times: &Schedule) {
        set_hp(room, 400.0);
        for i in 0..10 {
            assert!(hit_beacon(
                state,
                room,
                "test-player",
                "pd_bia",
                99999.0,
                times.starts + 1000 * i
            ));
        }
        for i in 0..10 {
            assert!(hit_beacon(
                state,
                room,
                "rival",
                "pd_bia",
                99999.0,
                times.starts + 10_000 + 1000 * i
            ));
        }
    }

    #[test]
    fn public_vn_schedule_khu_and_cultivation_multipliers_match_boundaries() {
        let s = schedule(before());
        assert_eq!(s.starts, at("2026-12-03T21:00:00+07:00"));
        assert_eq!(s.locks, at("2026-12-03T20:30:00+07:00"));
        assert_eq!(s.ends, at("2026-12-03T21:30:00+07:00"));
        assert_eq!(schedule(s.ends - 1).starts, s.starts);
        assert_eq!(schedule(s.ends).starts, s.starts + WEEK);
        assert_eq!(khu_count(MAP), 40);
        assert_eq!(khu_count("tan_vien"), 5);
        assert_eq!(exp_multiplier(MAP, 4), 2.0);
        assert_eq!(exp_multiplier(MAP, 5), 1.5);
        assert_eq!(exp_multiplier(MAP, 16), 1.5);
        assert_eq!(exp_multiplier(MAP, 17), 1.0);
        assert_eq!(exp_multiplier("tan_vien", 1), 1.0);
    }

    #[tokio::test]
    async fn escrow_permissions_two_khu_full_refund_and_deadline_are_authoritative() {
        let (state, room) = ready().await;
        assert_eq!(
            register(&state, &room, "outsider", 1).await["ma"],
            "khong_tong"
        );
        let view = handle(
            &state,
            &room,
            "test-player",
            "phongdia.xem",
            &json!({}),
            before(),
        )
        .await;
        assert_eq!(view["st"]["khu"].as_array().unwrap().len(), 40);
        for khu in [1, 40] {
            assert_eq!(
                register(&state, &room, "test-player", khu).await["ok"],
                true
            );
        }
        assert_eq!(state.sects.get("alpha").unwrap().quy, 60_000);
        assert_eq!(
            register(&state, &room, "test-player", 1).await["ma"],
            "da_ghi"
        );
        assert_eq!(
            register(&state, &room, "test-player", 39).await["ma"],
            "du_khu"
        );
        assert_eq!(
            register(&state, &room, "test-player", 41).await["ma"],
            "khong_co"
        );
        assert_eq!(
            handle(
                &state,
                &room,
                "test-player",
                "phongdia.huy",
                &json!({"khu":40}),
                before() + 1
            )
            .await["ok"],
            true
        );
        assert_eq!(state.sects.get("alpha").unwrap().quy, 80_000);
        assert_eq!(
            handle(
                &state,
                &room,
                "test-player",
                "phongdia.huy",
                &json!({"khu":40}),
                before() + 2
            )
            .await["ma"],
            "chua_ghi"
        );
        let lock = schedule(before()).locks;
        assert_eq!(
            handle(
                &state,
                &room,
                "test-player",
                "phongdia.huy",
                &json!({"khu":1}),
                lock
            )
            .await["ma"],
            "da_khoa"
        );
        assert_eq!(state.sects.get("alpha").unwrap().quy, 80_000);
        let persisted: Vec<SectRecord> = crate::state::test_support::saved_sects(&state);
        assert_eq!(
            persisted.iter().find(|s| s.id == "alpha").unwrap().quy,
            80_000
        );
        assert!(TerritoryRegistry::load(&state)
            .unwrap()
            .operations
            .is_empty());
    }

    #[tokio::test]
    async fn simultaneous_registration_is_serialized_and_storage_error_never_debits() {
        let (state, room) = ready().await;
        let payload = json!({"khu":1});
        let (a, b) = tokio::join!(
            handle(
                &state,
                &room,
                "test-player",
                "phongdia.ghiDanh",
                &payload,
                before()
            ),
            handle(
                &state,
                &room,
                "test-player",
                "phongdia.ghiDanh",
                &payload,
                before()
            )
        );
        assert_ne!(a["ok"], b["ok"]);
        assert_eq!(state.sects.get("alpha").unwrap().quy, 80_000);
        let (broken, room) = ready().await;
        crate::state::test_support::fail_document(&broken, "territory", true);
        assert_eq!(
            register(&broken, &room, "test-player", 1).await["ok"],
            false
        );
        assert_eq!(broken.sects.get("alpha").unwrap().quy, 100_000);
        assert!(broken.territory.lock().await.operations.is_empty());
    }

    #[tokio::test]
    async fn signup_and_cancellation_commit_registry_treasury_and_receipt_together() {
        for fail_snapshot in [true, false] {
            let (state, room) = ready().await;
            tick(&state, before()).await;
            state.try_save_sects().unwrap();
            let original_registry = state.runtime_document("territory").unwrap();
            let fail = |enabled| {
                if fail_snapshot {
                    test_support::fail_writes(&state, enabled);
                } else {
                    test_support::fail_document(&state, "territory", enabled);
                }
            };
            fail(true);
            let rejected = register(&state, &room, "test-player", 1).await;
            assert_eq!(rejected["ok"], false, "{rejected}");
            assert_eq!(rejected["applied"], false);
            assert_eq!(state.sects.get("alpha").unwrap().quy, 100_000);
            assert!(state.sects.get("alpha").unwrap().co["phongDiaReceipts"].is_null());
            assert_eq!(
                state.runtime_document("territory"),
                Some(original_registry.clone())
            );
            assert_eq!(
                serde_json::to_value(&*state.territory.lock().await).unwrap(),
                original_registry
            );
            let restarted = test_support::restart(&state);
            assert_eq!(restarted.sects.get("alpha").unwrap().quy, 100_000);
            assert!(restarted
                .territory
                .lock()
                .await
                .current
                .as_ref()
                .unwrap()
                .entries
                .is_empty());

            fail(false);
            assert_eq!(register(&state, &room, "test-player", 1).await["ok"], true);
            let registered = state.runtime_document("territory").unwrap();
            assert_eq!(state.sects.get("alpha").unwrap().quy, 80_000);
            assert_eq!(
                state.sects.get("alpha").unwrap().co["phongDiaReceipts"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            fail(true);
            let rejected = handle(
                &state,
                &room,
                "test-player",
                "phongdia.huy",
                &json!({"khu":1}),
                before(),
            )
            .await;
            assert_eq!(rejected["ok"], false, "{rejected}");
            assert_eq!(rejected["applied"], false);
            assert_eq!(state.sects.get("alpha").unwrap().quy, 80_000);
            assert_eq!(
                state.runtime_document("territory"),
                Some(registered.clone())
            );
            assert_eq!(
                serde_json::to_value(&*state.territory.lock().await).unwrap(),
                registered
            );
            let restarted = test_support::restart(&state);
            assert_eq!(restarted.sects.get("alpha").unwrap().quy, 80_000);
            assert_eq!(
                restarted
                    .territory
                    .lock()
                    .await
                    .current
                    .as_ref()
                    .unwrap()
                    .entries[&1]
                    .len(),
                1
            );

            fail(false);
            assert_eq!(
                handle(
                    &state,
                    &room,
                    "test-player",
                    "phongdia.huy",
                    &json!({"khu":1}),
                    before(),
                )
                .await["ok"],
                true
            );
            let restarted = test_support::restart(&state);
            assert_eq!(restarted.sects.get("alpha").unwrap().quy, 100_000);
            assert!(restarted
                .territory
                .lock()
                .await
                .current
                .as_ref()
                .unwrap()
                .entries[&1]
                .is_empty());
            assert_eq!(
                restarted.sects.get("alpha").unwrap().co["phongDiaReceipts"]
                    .as_array()
                    .unwrap()
                    .len(),
                2
            );
        }
    }

    #[tokio::test]
    async fn legacy_escrow_batch_failure_never_publishes_partial_treasury_or_receipts() {
        let (state, _) = ready().await;
        state.try_save_sects().unwrap();
        let mut reg = TerritoryRegistry::default();
        reg.ensure(before());
        reg.operations = vec![
            SectOp {
                receipt: "legacy-credit".into(),
                sect: "alpha".into(),
                stones: 10_000,
                rank: Some("thuong".into()),
            },
            SectOp {
                receipt: "legacy-debit".into(),
                sect: "beta".into(),
                stones: -20_000,
                rank: None,
            },
        ];
        reg.persist(&state).unwrap();
        let before = serde_json::to_value(&reg).unwrap();
        test_support::fail_writes(&state, true);
        assert!(!apply_operations(&state, &mut reg).unwrap_err().published);
        assert_eq!(serde_json::to_value(&reg).unwrap(), before);
        assert_eq!(state.runtime_document("territory"), Some(before.clone()));
        for id in ["alpha", "beta"] {
            assert_eq!(state.sects.get(id).unwrap().quy, 100_000);
            assert!(state.sects.get(id).unwrap().co["phongDiaReceipts"].is_null());
        }
        test_support::fail_writes(&state, false);
        let restarted = test_support::restart(&state);
        let mut recovered = TerritoryRegistry::load(&restarted).unwrap();
        apply_operations(&restarted, &mut recovered).unwrap();
        assert!(recovered.operations.is_empty());
        assert_eq!(restarted.sects.get("alpha").unwrap().quy, 110_000);
        assert_eq!(
            restarted.sects.get("alpha").unwrap().co["phongDia"]["thuong"],
            1
        );
        assert_eq!(restarted.sects.get("beta").unwrap().quy, 80_000);
        // A stale registry from before the successful commit can safely replay.
        apply_operations(&restarted, &mut reg).unwrap();
        assert_eq!(restarted.sects.get("alpha").unwrap().quy, 110_000);
        assert_eq!(
            restarted.sects.get("alpha").unwrap().co["phongDia"]["thuong"],
            1
        );
        assert_eq!(restarted.sects.get("beta").unwrap().quy, 80_000);
        assert!(TerritoryRegistry::load(&restarted)
            .unwrap()
            .operations
            .is_empty());
    }

    #[tokio::test]
    async fn invalid_legacy_debit_rolls_back_the_entire_staged_batch() {
        for invalid in [-100_001, i64::MIN, 1] {
            let (state, _) = ready().await;
            if invalid == 1 {
                state.sects.get_mut("beta").unwrap().quy = i64::MAX;
            }
            state.try_save_sects().unwrap();
            let baseline = test_support::saved_sects(&state);
            let mut reg = TerritoryRegistry::default();
            reg.operations = vec![
                SectOp {
                    receipt: "staged-credit".into(),
                    sect: "alpha".into(),
                    stones: 10_000,
                    rank: Some("ha".into()),
                },
                SectOp {
                    receipt: "invalid-amount".into(),
                    sect: "beta".into(),
                    stones: invalid,
                    rank: None,
                },
            ];
            reg.persist(&state).unwrap();
            let before = serde_json::to_value(&reg).unwrap();
            assert!(!apply_operations(&state, &mut reg).unwrap_err().published);
            assert_eq!(serde_json::to_value(&reg).unwrap(), before);
            assert_eq!(state.runtime_document("territory"), Some(before));
            for expected in baseline {
                assert_eq!(
                    serde_json::to_value(state.sects.get(&expected.id).unwrap().value()).unwrap(),
                    serde_json::to_value(expected).unwrap()
                );
            }
        }
    }

    #[tokio::test]
    async fn snapshot_failure_at_settlement_preserves_owner_rank_refund_and_retry() {
        let (state, room, times) = battle().await;
        {
            let mut r = room.write().await;
            capture(&state, &mut r, &times);
        }
        let registry = state.runtime_document("territory").unwrap();
        let sects = test_support::saved_sects(&state);
        test_support::fail_writes(&state, true);
        tick(&state, times.ends).await;
        assert_eq!(state.runtime_document("territory"), Some(registry.clone()));
        assert_eq!(
            serde_json::to_value(&*state.territory.lock().await).unwrap(),
            registry
        );
        for expected in sects {
            assert_eq!(
                serde_json::to_value(state.sects.get(&expected.id).unwrap().value()).unwrap(),
                serde_json::to_value(expected).unwrap()
            );
        }
        {
            let r = room.read().await;
            assert_eq!(r.social_runtime[RUNTIME]["holder"], "alpha");
            assert_eq!(
                r.social_runtime[RUNTIME]["history"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
        }
        let restarted = test_support::restart(&state);
        assert_eq!(restarted.sects.get("beta").unwrap().quy, 80_000);
        assert!(restarted.sects.get("alpha").unwrap().co["phongDia"]["thuong"].is_null());
        assert!(
            !restarted
                .territory
                .lock()
                .await
                .current
                .as_ref()
                .unwrap()
                .finished
        );

        test_support::fail_writes(&state, false);
        tick(&state, times.ends + 1).await;
        tick(&state, times.ends + 2).await;
        let restarted = test_support::restart(&state);
        assert_eq!(restarted.sects.get("alpha").unwrap().quy, 80_000);
        assert_eq!(restarted.sects.get("beta").unwrap().quy, 90_000);
        assert_eq!(
            restarted.sects.get("alpha").unwrap().co["phongDia"]["thuong"],
            1
        );
        let reg = restarted.territory.lock().await;
        assert_eq!(reg.owners[&1].sect, "alpha");
        assert!(reg.current.as_ref().unwrap().schedule.starts > times.ends);
        assert!(reg.operations.is_empty());
        assert_eq!(
            reg.history.iter().filter(|h| h["loai"] == "thang").count(),
            1
        );
    }

    #[tokio::test]
    async fn uncontested_territory_awards_once_and_entry_rechecks_actual_membership_age() {
        let (state, room) = ready().await;
        assert_eq!(register(&state, &room, "test-player", 1).await["ok"], true);
        let times = schedule(before());
        tick(&state, times.starts).await;
        tick(&state, times.starts + 1).await;
        let reg = state.territory.lock().await;
        assert_eq!(reg.owners[&1].sect, "alpha");
        assert_eq!(reg.owners[&1].until, times.starts + WEEK);
        assert!(reg.current.as_ref().unwrap().beacons.is_empty());
        drop(reg);
        assert_eq!(
            state.sects.get("alpha").unwrap().co["phongDia"]["thuong"],
            1
        );
        let p = room.read().await.players["test-player"].clone();
        assert!(entry_error(&state, &p, MAP, 1, times.starts)
            .await
            .is_none());
        let outsider = room.read().await.players["outsider"].clone();
        assert!(entry_error(&state, &outsider, MAP, 1, times.starts)
            .await
            .is_some());
        assert!(entry_error(&state, &outsider, MAP, 40, times.starts)
            .await
            .is_none());
        state
            .sects
            .get_mut("alpha")
            .unwrap()
            .thanh_vien
            .push(json!({"id":"recent","vaoLuc":times.starts-DAY+1}));
        let recent = player(&state, "recent", Some("alpha"));
        assert!(entry_error(&state, &recent, MAP, 1, times.starts)
            .await
            .is_some());
        let warp = pending_warp(&state, "outsider").await.unwrap();
        assert_eq!(warp["map"], "mieu_hoang");
        assert_eq!(warp["tx"], 1.0);
        assert!(ack_warp(&state, "outsider", &warp).await);
        assert!(pending_warp(&state, "outsider").await.is_none());
        state.sects.remove("alpha");
        tick(&state, times.starts + 2).await;
        assert!(entry_error(&state, &outsider, MAP, 1, times.starts + 2)
            .await
            .is_none());
    }

    #[tokio::test]
    async fn contested_pvp_is_between_registered_old_members_and_beacon_blocks_all_outside_war() {
        let (state, room, times) = battle().await;
        let mut r = room.write().await;
        assert_eq!(
            pvp(&state, &r, "test-player", "rival", times.starts),
            Some(true)
        );
        assert_eq!(
            pvp(&state, &r, "test-player", "outsider", times.starts),
            Some(false)
        );
        assert_eq!(
            pvp(&state, &r, "test-player", "test-player", times.starts),
            Some(false)
        );
        state
            .sects
            .get_mut("alpha")
            .unwrap()
            .thanh_vien
            .push(json!({"id":"recent","vaoLuc":times.starts-DAY+1}));
        r.players
            .insert("recent".into(), player(&state, "recent", Some("alpha")));
        assert_eq!(
            pvp(&state, &r, "recent", "rival", times.starts),
            Some(false)
        );
        let hp = r.enemies["pd_bia"].hp;
        for (id, when) in [
            ("test-player", times.starts - 1),
            ("test-player", times.ends),
            ("outsider", times.starts),
            ("recent", times.starts),
        ] {
            assert!(hit_beacon(&state, &mut r, id, "pd_bia", 999999.0, when));
            assert_eq!(r.enemies["pd_bia"].hp, hp);
        }
        assert_eq!(r.enemies["pd_bia"].exp, 0);
    }

    #[tokio::test]
    async fn capped_recent_sect_damage_selects_holder_not_last_hit_and_bia_never_drops_loot() {
        let (state, room, times) = battle().await;
        let mut r = room.write().await;
        let before = r.players["test-player"].save.clone();
        set_hp(&mut r, 400.0);
        hit_beacon(
            &state,
            &mut r,
            "test-player",
            "pd_bia",
            999999.0,
            times.starts,
        );
        assert!((r.enemies["pd_bia"].hp - 368.95).abs() < 0.0001);
        hit_beacon(
            &state,
            &mut r,
            "test-player",
            "pd_bia",
            999999.0,
            times.starts,
        );
        assert!((r.enemies["pd_bia"].hp - 368.95).abs() < 0.0001);
        for i in 1..10 {
            hit_beacon(
                &state,
                &mut r,
                "test-player",
                "pd_bia",
                99999.0,
                times.starts + i * 1000,
            );
        }
        for i in 0..10 {
            hit_beacon(
                &state,
                &mut r,
                "rival",
                "pd_bia",
                99999.0,
                times.starts + 10_000 + i * 1000,
            );
        }
        assert_eq!(r.social_runtime[RUNTIME]["holder"], "alpha");
        assert_eq!(r.social_runtime[RUNTIME]["breaks"], 1);
        assert_eq!(r.enemies["pd_bia"].hp_max, 4050.0);
        assert_eq!(r.enemies["pd_bia"].hp, 4050.0);
        assert_eq!(r.players["test-player"].save, before);
        assert!(r.loot.is_empty());
        assert!(!r.enemies["pd_bia"].dead);
        let protect = r.social_runtime[RUNTIME]["protectedUntil"]
            .as_i64()
            .unwrap();
        hit_beacon(&state, &mut r, "rival", "pd_bia", 99999.0, protect - 1);
        assert_eq!(r.enemies["pd_bia"].hp, 4050.0);
        hit_beacon(&state, &mut r, "test-player", "pd_bia", 99999.0, protect);
        assert_eq!(r.enemies["pd_bia"].hp, 4050.0);
        hit_beacon(&state, &mut r, "rival", "pd_bia", 99999.0, protect);
        assert!(r.enemies["pd_bia"].hp < 4050.0);
    }

    #[tokio::test]
    async fn holder_regeneration_caps_defenders_and_shockwaves_warn_then_damage_only_attackers() {
        let (state, room, times) = battle().await;
        let mut r = room.write().await;
        capture(&state, &mut r, &times);
        let mut b = r.social_runtime[RUNTIME].clone();
        b["hp"] = json!(1000.0);
        b["lastTick"] = json!(times.starts + 20_000);
        b["protectedUntil"] = json!(times.starts + 120_000);
        for i in 0..10 {
            let id = format!("guard-{i}");
            state
                .sects
                .get_mut("alpha")
                .unwrap()
                .thanh_vien
                .push(json!({"id":id,"vaoLuc":before()-2*DAY}));
            r.players
                .insert(id.clone(), player(&state, &id, Some("alpha")));
        }
        update_beacon(&state, &mut r, &mut b, times.starts + 21_000);
        assert_eq!(b["hp"], 1135.0); // Public 63 base + at most 72 from defenders.
        b["protectedUntil"] = json!(0);
        b["blastAt"] = json!(0);
        b["blastNext"] = json!(times.starts + 22_000);
        let attacker = r.players["rival"].hp + r.players["rival"].bp;
        let defender = r.players["test-player"].hp + r.players["test-player"].bp;
        update_beacon(&state, &mut r, &mut b, times.starts + 22_000);
        assert_eq!(b["blastAt"], times.starts + 24_000);
        assert_eq!(r.players["rival"].hp + r.players["rival"].bp, attacker);
        r.social_runtime.insert(RUNTIME.into(), b.clone());
        assert_eq!(
            enemy_snapshot(&r, &r.enemies["pd_bia"], times.starts + 23_000)["tg"],
            true
        );
        update_beacon(&state, &mut r, &mut b, times.starts + 24_000);
        assert_eq!(
            r.players["rival"].hp + r.players["rival"].bp,
            attacker - 90.0
        );
        assert_eq!(
            r.players["test-player"].hp + r.players["test-player"].bp,
            defender
        );
        assert_eq!(b["seq"], 1);
    }

    #[tokio::test]
    async fn holding_until_close_awards_rank_once_and_only_loser_gets_half_deposit_back() {
        let (state, room, times) = battle().await;
        {
            let mut r = room.write().await;
            capture(&state, &mut r, &times);
        }
        tick(&state, times.ends).await;
        tick(&state, times.ends + 1).await;
        assert_eq!(state.sects.get("alpha").unwrap().quy, 80_000);
        assert_eq!(state.sects.get("beta").unwrap().quy, 90_000);
        assert_eq!(
            state.sects.get("alpha").unwrap().co["phongDia"]["thuong"],
            1
        );
        let registry = TerritoryRegistry::load(&state).unwrap();
        assert_eq!(registry.owners[&1].sect, "alpha");
        assert!(registry.operations.is_empty());
        assert!(entry_error(
            &state,
            &room.read().await.players["rival"].clone(),
            MAP,
            1,
            times.ends + 1
        )
        .await
        .is_some());
        assert!(room.read().await.social_runtime.get(RUNTIME).is_none());
        assert_eq!(room.read().await.enemies["pd_bia"].hp, 3240.0); // Inert monument remains visible.
    }

    #[tokio::test]
    async fn no_holder_refunds_all_losers_and_persistent_treasury_receipts_prevent_replay() {
        let (state, _room, times) = battle().await;
        tick(&state, times.ends).await;
        assert_eq!(state.sects.get("alpha").unwrap().quy, 90_000);
        assert_eq!(state.sects.get("beta").unwrap().quy, 90_000);
        let mut reg = TerritoryRegistry::load(&state).unwrap();
        assert!(!reg.owners.contains_key(&1));
        let receipt = format!("pd:loss:{}:1:alpha", times.starts);
        reg.operations.push(SectOp {
            receipt,
            sect: "alpha".into(),
            stones: 10_000,
            rank: None,
        });
        reg.persist(&state).unwrap();
        let mut recovered = TerritoryRegistry::load(&state).unwrap();
        apply_operations(&state, &mut recovered).unwrap();
        assert_eq!(state.sects.get("alpha").unwrap().quy, 90_000);
        assert!(recovered.operations.is_empty());
    }

    #[tokio::test]
    async fn automatic_khu_selection_prefers_registered_battle_then_owned_then_last_vacant() {
        let (state, room) = ready().await;
        let p = room.read().await.players["test-player"].clone();
        let outsider = room.read().await.players["outsider"].clone();
        assert_eq!(suggested_khu(&state, &p, before()).await, Some(40));
        register(&state, &room, "test-player", 40).await;
        let times = schedule(before());
        tick(&state, times.starts).await;
        assert_eq!(suggested_khu(&state, &p, times.starts).await, Some(40));
        assert_eq!(
            suggested_khu(&state, &outsider, times.starts).await,
            Some(39)
        );
        {
            let mut reg = state.territory.lock().await;
            for khu in 1..=39 {
                reg.owners.insert(
                    khu,
                    Owner {
                        sect: "beta".into(),
                        name: "Tông beta".into(),
                        until: times.starts + WEEK,
                    },
                );
            }
        }
        assert_eq!(suggested_khu(&state, &outsider, times.starts).await, None);
        let (state, room, times) = battle().await;
        let p = room.read().await.players["test-player"].clone();
        assert_eq!(suggested_khu(&state, &p, times.starts).await, Some(1));
    }

    #[tokio::test]
    async fn registration_rechecks_treasury_after_a_concurrent_sect_spend() {
        let (state, room) = ready().await;
        let treasury_guard = state.market_lock.lock().await;
        let task_state = state.clone();
        let task_room = room.clone();
        let registration =
            tokio::spawn(async move { register(&task_state, &task_room, "test-player", 1).await });
        tokio::task::yield_now().await;
        state.sects.get_mut("alpha").unwrap().quy = 19_999;
        drop(treasury_guard);
        assert_eq!(registration.await.unwrap()["ma"], "thieu_quy");
        let reg = state.territory.lock().await;
        assert!(reg.operations.is_empty());
        assert!(reg.current.as_ref().unwrap().entries.is_empty());
        assert_eq!(state.sects.get("alpha").unwrap().quy, 19_999);
    }

    #[tokio::test]
    async fn capture_cancels_previous_warning_and_restarts_it_after_protection() {
        let (state, room, times) = battle().await;
        let mut r = room.write().await;
        r.social_runtime.get_mut(RUNTIME).unwrap()["blastAt"] = json!(times.starts + 2_000);
        r.social_runtime.get_mut(RUNTIME).unwrap()["blastLeft"] = json!(2);
        capture(&state, &mut r, &times);
        let mut b = r.social_runtime[RUNTIME].clone();
        assert_eq!(b["blastAt"], 0);
        assert_eq!(b["blastLeft"], 0);
        let protect = b["protectedUntil"].as_i64().unwrap();
        let hp = r.players["rival"].hp + r.players["rival"].bp;
        update_beacon(&state, &mut r, &mut b, protect);
        assert_eq!(b["blastAt"], protect + 2_000);
        assert_eq!(b["seq"], 0);
        assert_eq!(r.players["rival"].hp + r.players["rival"].bp, hp);
    }

    #[tokio::test]
    async fn failed_close_keeps_latest_capture_and_history_until_commit_is_retried() {
        let (state, room, times) = battle().await;
        {
            let mut r = room.write().await;
            capture(&state, &mut r, &times);
            assert_eq!(r.social_runtime[RUNTIME]["holder"], "alpha");
        }
        crate::state::test_support::fail_document(&state, "territory", true);
        tick(&state, times.ends).await;
        {
            let r = room.read().await;
            assert_eq!(r.social_runtime[RUNTIME]["holder"], "alpha");
            assert_eq!(
                r.social_runtime[RUNTIME]["history"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
        }
        assert_eq!(state.sects.get("beta").unwrap().quy, 80_000);
        crate::state::test_support::fail_document(&state, "territory", false);
        tick(&state, times.ends + 1).await;
        tick(&state, times.ends + 2).await;
        let reg = TerritoryRegistry::load(&state).unwrap();
        assert_eq!(reg.owners[&1].sect, "alpha");
        assert_eq!(reg.history.iter().filter(|h| h["loai"] == "giu").count(), 1);
        assert_eq!(
            reg.history.iter().filter(|h| h["loai"] == "thang").count(),
            1
        );
        assert_eq!(
            state.sects.get("alpha").unwrap().co["phongDia"]["thuong"],
            1
        );
        assert_eq!(state.sects.get("beta").unwrap().quy, 90_000);
    }

    #[tokio::test]
    async fn territory_exit_replays_after_crash_and_ack_failure_retains_the_queue() {
        let (state, _room) = ready().await;
        let warp = home_warp(&state);
        {
            let mut reg = state.territory.lock().await;
            reg.warps.insert("outsider".into(), warp.clone());
            reg.persist(&state).unwrap();
        }
        assert_eq!(pending_warp(&state, "outsider").await, Some(warp.clone()));
        *state.territory.lock().await = TerritoryRegistry::load(&state).unwrap();
        assert_eq!(pending_warp(&state, "outsider").await, Some(warp.clone()));
        assert!(!ack_warp(&state, "outsider", &json!({"map":"wrong"})).await);
        crate::state::test_support::fail_document(&state, "territory", true);
        assert!(!ack_warp(&state, "outsider", &warp).await);
        assert_eq!(pending_warp(&state, "outsider").await, Some(warp.clone()));
        crate::state::test_support::fail_document(&state, "territory", false);
        assert!(ack_warp(&state, "outsider", &warp).await);
        assert!(pending_warp(&state, "outsider").await.is_none());
        assert!(TerritoryRegistry::load(&state).unwrap().warps.is_empty());
    }

    #[tokio::test]
    async fn contested_territory_allies_use_eligible_roster_not_enemy_flags_or_party() {
        let (state, room, times) = battle().await;
        state
            .sects
            .get_mut("alpha")
            .unwrap()
            .thanh_vien
            .push(json!({"id":"teammate","vaoLuc":times.starts-2*DAY}));
        let mut r = room.write().await;
        r.players.insert(
            "teammate".into(),
            player(&state, "teammate", Some("stale-wrong-sect")),
        );
        for id in ["test-player", "rival", "outsider"] {
            let p = r.players.get_mut(id).unwrap();
            p.party_id = Some("old-party".into());
            p.co_chien = "lam".into();
        }
        let a = &r.players["test-player"];
        let friend = &r.players["teammate"];
        let enemy = &r.players["rival"];
        let outsider = &r.players["outsider"];
        assert!(crate::systems::combat::allied(a, enemy));
        assert!(crate::systems::combat::allied_in_room(
            &state,
            &r,
            a,
            friend,
            times.starts
        ));
        assert!(!crate::systems::combat::allied_in_room(
            &state,
            &r,
            a,
            enemy,
            times.starts
        ));
        assert!(!crate::systems::combat::allied_in_room(
            &state,
            &r,
            a,
            outsider,
            times.starts
        ));
        // Outside the active contest the ordinary alliance rules still apply.
        assert!(crate::systems::combat::allied_in_room(
            &state, &r, a, enemy, times.ends
        ));
    }
}
