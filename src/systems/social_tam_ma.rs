//! Server-owned Huyền Không Cổ Viện social-deduction matches.
//!
//! Match secrets and votes never enter account saves or a shared state packet.
//! Only admission/return travel uses durable player transactions; this mode has
//! no item/currency award and cannot turn a transient result into account money.
use crate::state::{AppState, MapRoom, OnlinePlayer};
use rand::seq::SliceRandom;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

const MAP: &str = "tam_ma";
const RETURN_MAP: &str = "bat_quai_thach_phan";
const MIN: usize = 5;
const MAX: usize = 15;
const MAX_ROOMS: usize = 128;
const LOBBY_MS: i64 = 180_000;
const MATCH_MS: i64 = 1_200_000;
const OFFLINE_MS: i64 = 60_000;
const TASK_MS: i64 = 1_300;
const INSPECT_LOOKBACK_MS: i64 = 30_000;
const INSPECT_RANGE: f64 = 80.0;
// Exact public TamMa.HUYEN_HINH and TamMa.KINH constants.
const DISGUISE_TASKS: u8 = 2;
const DISGUISE_MS: i64 = 20_000;
const DISGUISE_COOLDOWN_MS: i64 = 40_000;
const MIRROR_RANGE: f64 = 48.0;

#[derive(Clone)]
struct Disguise {
    mask: usize,
    until: i64,
}

#[derive(Default)]
pub struct TamMaRegistry {
    games: HashMap<String, Game>,
    membership: HashMap<String, String>,
    receipts: VecDeque<Receipt>,
    latest: HashMap<(String, String), (u64, i64)>,
    last_sweep: i64,
}

struct Receipt {
    player: String,
    session: String,
    rid: u64,
    intent: Value,
    reply: Value,
    at: i64,
}

#[derive(Clone)]
struct Task {
    id: String,
    step: usize,
    done: bool,
    opened: Option<(i64, f64, f64)>,
}

#[derive(Clone)]
struct Member {
    id: String,
    name: String,
    mask: usize,
    ma: bool,
    berserk: bool,
    secondary: Option<&'static str>,
    guardian_used: bool,
    guardian_shield: bool,
    talisman: Option<&'static str>,
    talisman_shield: bool,
    inspect_charges: u8,
    ma_khi: u8,
    disguise: Option<Disguise>,
    disguise_at: i64,
    observed: HashSet<usize>,
    mirror: bool,
    summon_used: bool,
    food_used: bool,
    boat_seat: Option<usize>,
    boat_after: i64,
    position_dirty: bool,
    alive: bool,
    left: bool,
    in_room: bool,
    x: f64,
    y: f64,
    last_online: i64,
    admitted: i64,
    kill_at: i64,
    vent_at: i64,
    last_vent: Option<i64>,
    bell_used: bool,
    hold: Option<(String, i64)>,
    chat_at: i64,
    tasks: Vec<Task>,
    completion_pending: bool,
    tx: mpsc::UnboundedSender<String>,
}

struct Meeting {
    kind: &'static str,
    caller: usize,
    corpse: i64,
    phase: &'static str,
    until: i64,
    votes: HashMap<String, i64>,
    chat: Vec<Value>,
    result: Option<Value>,
}

struct Sabotage {
    kind: String,
    until: i64,
    bridge: Option<usize>,
}

struct Game {
    khu: u32,
    host: String,
    random: bool,
    members: Vec<Member>,
    phase: &'static str,
    created: i64,
    started: i64,
    until: i64,
    deadline: i64,
    auto_start: i64,
    last_tick: i64,
    ma_count: usize,
    setting_ma: usize,
    discussion_sec: i64,
    secondary_mode: String,
    reveal_sealed: bool,
    advanced: bool,
    incense: bool,
    hound_enabled: bool,
    ferry: Option<advanced::Ferry>,
    hound: Option<advanced::Hound>,
    environment: environment::Environment,
    sabotage_at: i64,
    bell_at: i64,
    sabotage: Option<Sabotage>,
    meeting: Option<Meeting>,
    corpses: Vec<Value>,
    journal: Vec<Value>,
    result: Option<Value>,
}

fn packet(kind: &str, now: i64) -> Value {
    json!({"op":"sect","act":"tamma","k":kind,"serverNow":now})
}

fn deny(code: &str, why: &str) -> Value {
    json!({"ok":false,"ma":code,"code":code,"why":why})
}

fn return_warp() -> Value {
    json!({"map":RETURN_MAP,"khu":1,"tx":13,"ty":20})
}

fn map_def<'a>(state: &'a AppState, map: &str) -> Option<&'a Value> {
    let maps = state.world_data["MapData"].as_object()?;
    maps.get(map)
        .or_else(|| maps.get(map.to_uppercase().as_str()))
        .or_else(|| maps.values().find(|def| def["id"].as_str() == Some(map)))
}

fn map_point(state: &AppState, name: &str) -> Option<(f64, f64)> {
    let def = map_def(state, MAP)?;
    let point = &def["tm"]["diem"][name];
    Some((point["x"].as_f64()?, point["y"].as_f64()?))
}

fn repair_point(state: &AppState, name: &str) -> Option<((f64, f64), f64)> {
    if let Some(name) = name.strip_prefix("bridge:") {
        let (index, end) = name.split_once(':')?;
        if !["dauA", "dauB"].contains(&end) {
            return None;
        }
        let point = &map_def(state, MAP)?["tm"]["cau"][index.parse::<usize>().ok()?][end];
        return Some(((point["x"].as_f64()?, point["y"].as_f64()?), 64.0));
    }
    Some((map_point(state, name)?, 48.0))
}

fn task_point(id: &str) -> Option<&'static str> {
    Some(match id {
        "thap_dang" => "hon_dang",
        "luyen_dan" => "luyen_dan",
        "chep_kinh" => "chep_kinh",
        "noi_mach" => "noi_mach",
        "tuoi_thao" => "tuoi_thao",
        "quet_tuyet" => "quet_tuyet",
        "lau_kinh" => "lau_kinh",
        "thap_huong" => "thap_huong",
        "quay_toi" => "toi_tay",
        "ganh_thuy" => "gieng",
        _ => return None,
    })
}

fn task_current_point(task: &Task) -> Option<&'static str> {
    if task.id == "ganh_thuy" {
        ["gieng", "do_dan", "do_vien"].get(task.step).copied()
    } else {
        task_point(&task.id)
    }
}

impl Member {
    fn role(&self) -> &'static str {
        if self.ma {
            "ma"
        } else if self.berserk {
            "tau_hoa"
        } else {
            "de_tu"
        }
    }
}

fn near(p: &Member, point: (f64, f64), range: f64) -> bool {
    p.in_room && p.x.is_finite() && p.y.is_finite() && (p.x - point.0).hypot(p.y - point.1) <= range
}

impl Game {
    fn new(khu: u32, random: bool, host: &str, now: i64) -> Self {
        Self {
            khu,
            random,
            host: host.into(),
            members: Vec::new(),
            phase: "cho",
            created: now,
            started: 0,
            until: now + LOBBY_MS,
            deadline: now + MATCH_MS,
            auto_start: 0,
            last_tick: 0,
            ma_count: 0,
            setting_ma: 0,
            discussion_sec: 60,
            secondary_mode: "tat".into(),
            reveal_sealed: true,
            advanced: false,
            incense: false,
            hound_enabled: false,
            ferry: None,
            hound: None,
            environment: environment::Environment::default(),
            sabotage_at: 0,
            bell_at: 0,
            sabotage: None,
            meeting: None,
            corpses: Vec::new(),
            journal: Vec::new(),
            result: None,
        }
    }

    fn active_count(&self) -> usize {
        self.members.iter().filter(|p| !p.left).count()
    }

    fn settings(&self) -> Value {
        json!({"soMa":self.setting_ma,"banGiay":self.discussion_sec,"loVai":self.reveal_sealed,
            "huong":self.incense,"vaiPhu":self.secondary_mode,"khuyen":self.hound_enabled,"nangCao":self.advanced})
    }

    fn names(&self) -> Value {
        let names: serde_json::Map<_, _> = self
            .members
            .iter()
            .map(|p| (p.mask.to_string(), json!(p.name)))
            .collect();
        Value::Object(names)
    }

    fn own(&self, p: &Member) -> Value {
        let fellows: Vec<_> = if p.ma {
            self.members
                .iter()
                .filter(|m| m.ma && m.id != p.id && !m.left)
                .map(|m| m.mask)
                .collect()
        } else {
            Vec::new()
        };
        let tasks: Vec<_> = p
            .tasks
            .iter()
            .map(|t| json!({"id":t.id,"buoc":t.step,"xong":t.done}))
            .collect();
        json!({"mat":p.mask,"vai":p.role(),"song":p.alive && !p.left,
            "viec":tasks,"dong":fellows,"pheSau":p.kill_at,"donSau":p.vent_at,
            "daChuong":p.bell_used,"phu":p.secondary,"hoPhapDung":p.guardian_used,
            "linhPhu":p.talisman,"khienThan":p.alive && p.talisman_shield,
            "chieuAnhCon":if p.alive {p.inspect_charges} else {0},
            "maKhi":if p.ma {p.ma_khi} else {0},"huyenSau":p.disguise_at,
            "huyen":p.disguise.as_ref().map(|d|json!({"mat":d.mask,"het":d.until})),
            "daThay":p.observed.iter().copied().collect::<Vec<_>>(),
            "soi":p.mirror,"chieuHonDung":p.summon_used,"banhBaoDung":p.food_used,
            "thuyen":p.boat_seat.is_some(),"thuyenSo":p.boat_seat,"thuyenSau":p.boat_after})
    }

    fn progress(&self) -> usize {
        let tasks: Vec<_> = self
            .members
            .iter()
            .filter(|p| !p.ma && !p.berserk && !p.left)
            .flat_map(|p| &p.tasks)
            .collect();
        if tasks.is_empty() {
            0
        } else {
            tasks.iter().filter(|t| t.done).count() * 100 / tasks.len()
        }
    }

    fn view(&self, id: &str, now: i64) -> Value {
        let mut out = packet("st", now);
        self.environment_fields(&mut out, now);
        out["gd"] = json!(self.phase);
        out["cai"] = self.settings();
        out["caiHoTro"] =
            json!(["soMa", "banGiay", "vaiPhu", "loVai", "nangCao", "huong", "khuyen"]);
        out["lenhHoTro"] = json!([
            "huyen",
            "soi",
            "chieuHon",
            "doan_kieu",
            "duc_kinh",
            "ket_thuyen",
            "thuyen",
            "banhBao"
        ]);
        out["thuyen"] = self.ferry.as_ref().map_or(Value::Null, |f| f.view());
        out["ten"] = self.names();
        out["so"] = json!(self.active_count());
        out["toiThieu"] = json!(MIN);
        out["chu"] = json!(self.host == id);
        out["chuTen"] = self
            .members
            .iter()
            .find(|p| p.id == self.host)
            .map(|p| json!(p.name))
            .unwrap_or(Value::Null);
        out["cho"] = json!(self
            .members
            .iter()
            .filter(|p| !p.left)
            .map(|p| json!({"ten":p.name,"chu":p.id == self.host}))
            .collect::<Vec<_>>());
        out["catCau"] = json!(self
            .sabotage
            .as_ref()
            .and_then(|s| s.bridge)
            .map_or(-1, |i| i as i64));
        out["gon"] = json!(self.phase == "dem" && self.members.iter().any(|p| p.mirror && !p.left));
        out["tienDo"] = json!(self.progress());
        out["chuongSau"] = json!(self.bell_at);
        out["kiepSau"] = json!(self.sabotage_at);
        out["ghep"] = json!(self.random);
        out["du"] = json!(10);
        out["tuKhaiLuc"] = json!(self.auto_start);
        out["toi"] = self
            .members
            .iter()
            .find(|p| p.id == id)
            .map(|p| self.own(p))
            .unwrap_or(Value::Null);
        out["kiep"] = self.sabotage.as_ref().map(|s| {
            let held = |side: &str| self.members.iter().any(|m|m.alive && !m.left &&
                m.hold.as_ref().is_some_and(|(point,_)|point == side));
            json!({"loai":s.kind,"het":s.until,"cau":s.bridge,"tay":held("tran_nhan_tay"),"dong":held("tran_nhan_dong")})
        }).unwrap_or(Value::Null);
        if let Some(h) = &self.meeting {
            let ghost = self
                .members
                .iter()
                .find(|p| p.id == id)
                .is_some_and(|p| !p.alive);
            out["hop"] = json!({"loai":h.kind,"boi":h.caller,"xacMat":h.corpse,
                "pha":h.phase,"het":h.until,"phieuCuaToi":h.votes.get(id),"ketQua":h.result,
                "ds":self.members.iter().map(|p|json!({"mat":p.mask,"song":p.alive && !p.left,
                    "roi":p.left,"daPhieu":h.votes.contains_key(&p.id)})).collect::<Vec<_>>(),
                "noi":h.chat.iter().filter(|line| line["hon"] != true || ghost).collect::<Vec<_>>()});
        }
        out
    }

    fn send(&self, id: &str, value: &Value) {
        if let Some(p) = self.members.iter().find(|p| p.id == id && !p.left) {
            let _ = p.tx.send(value.to_string());
        }
    }

    fn broadcast(&self, value: &Value) {
        let text = value.to_string();
        for p in self.members.iter().filter(|p| !p.left) {
            let _ = p.tx.send(text.clone());
        }
    }

    fn publish(&self, state: &AppState, now: i64) {
        for p in self.members.iter().filter(|p| !p.left) {
            self.send(&p.id, &self.view(&p.id, now));
            if let Some(footprints) = self.footprint_packet(state, p, now) {
                self.send(&p.id, &footprints);
            }
            if let Some(lamps) = self.lamps(state, p, now) {
                self.send(&p.id, &lamps);
            }
            if p.mirror {
                if let Some(mirror) = self.mirror_packet(state, now) {
                    self.send(&p.id, &mirror);
                }
            }
            if self.phase == "dem" {
                if let Some(hound) = &self.hound {
                    self.send(&p.id, &hound.packet(now));
                }
            }
        }
    }

    fn lamps(&self, state: &AppState, p: &Member, now: i64) -> Option<Value> {
        if self.phase != "dem" || !p.in_room {
            return None;
        }
        let nearby = map_point(state, "hon_dang").is_some_and(|point| near(p, point, 88.0));
        if !nearby && !(p.secondary == Some("chuong_dang") && p.alive) {
            return None;
        }
        Some(self.lamp_packet(now))
    }

    fn lamp_packet(&self, now: i64) -> Value {
        let lit: Vec<_> = self
            .members
            .iter()
            .filter(|p| p.tasks.iter().any(|t| t.id == "thap_dang" && t.done))
            .collect();
        let mut out = packet("den", now);
        out["co"] = json!(lit.iter().map(|p| p.mask).collect::<Vec<_>>());
        out["tat"] = json!(lit
            .iter()
            .filter(|p| !p.alive || p.left)
            .map(|p| p.mask)
            .collect::<Vec<_>>());
        out
    }

    fn send_role(&self, id: &str, now: i64) {
        if self.phase == "cho" {
            return;
        }
        let Some(p) = self.members.iter().find(|p| p.id == id && !p.left) else {
            return;
        };
        let mut value = packet("vai", now);
        let own = self.own(p);
        for key in ["mat", "vai", "dong", "phu"] {
            value[key] = own[key].clone();
        }
        value["ten"] = self.names();
        value["so"] = json!(self.members.len());
        value["soMa"] = json!(self.ma_count);
        self.send(id, &value);
    }

    fn log(&mut self, mut value: Value, now: i64) {
        value["t"] = json!((now - self.started).max(0) / 1000);
        if self.journal.len() < 256 {
            self.journal.push(value);
        }
    }

    fn start(&mut self, now: i64) -> Value {
        if self.phase != "cho" {
            return deny("sai_luc", "Ván đã bắt đầu.");
        }
        let mut players: Vec<_> = self
            .members
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.left)
            .map(|(i, _)| i)
            .collect();
        if players.len() < MIN {
            return deny("thieu_nguoi", "Cần ít nhất 5 người.");
        }
        if players.iter().any(|i| !self.members[*i].in_room) {
            return deny("dang_tran", "Chờ mọi người vào phòng hoàn tất.");
        }
        players.shuffle(&mut rand::thread_rng());
        let auto = if players.len() <= 6 {
            1
        } else if players.len() <= 10 {
            2
        } else {
            3
        };
        self.ma_count = (if self.setting_ma == 0 {
            auto
        } else {
            self.setting_ma
        })
        .min((players.len() - 1) / 2)
        .max(1);
        let role_count = players.len();
        let secondary_enabled =
            self.secondary_mode == "luon" || (self.secondary_mode == "tu" && role_count >= 9);
        let mut secondaries = ["ho_phap", "van_hon", "chuong_dang"].into_iter();
        for (order, index) in players.into_iter().enumerate() {
            let p = &mut self.members[index];
            p.ma = order < self.ma_count;
            // Private assignment probability is unavailable. Advanced local
            // matches contain exactly one shuffled neutral non-Ma.
            p.berserk = self.advanced && order == self.ma_count;
            p.secondary = if !p.ma && !p.berserk && secondary_enabled {
                secondaries.next()
            } else {
                None
            };
            p.guardian_used = false;
            p.guardian_shield = false;
            p.talisman = None;
            p.talisman_shield = false;
            p.inspect_charges = 0;
            p.ma_khi = 0;
            p.disguise = None;
            p.disguise_at = now;
            p.observed.clear();
            p.observed.insert(p.mask);
            p.mirror = false;
            p.summon_used = false;
            p.food_used = false;
            p.boat_seat = None;
            p.boat_after = 0;
            p.position_dirty = false;
            p.alive = true;
            p.bell_used = false;
            p.kill_at = now + 12_000;
            p.vent_at = now;
            p.last_vent = None;
            p.hold = None;
            let mut ids = [
                "luyen_dan",
                "chep_kinh",
                "noi_mach",
                "tuoi_thao",
                "quet_tuyet",
                "lau_kinh",
                "quay_toi",
            ];
            ids.shuffle(&mut rand::thread_rng());
            let proof = self.advanced && self.incense && !p.ma && !p.berserk;
            p.tasks = std::iter::once("thap_dang")
                .chain(
                    ids.into_iter()
                        .filter(|id| self.advanced || *id != "quay_toi")
                        .take(if proof { 2 } else { 3 }),
                )
                .chain(proof.then_some("thap_huong"))
                .chain(self.advanced.then_some("ganh_thuy"))
                .map(|id| Task {
                    id: id.into(),
                    step: 0,
                    done: false,
                    opened: None,
                })
                .collect();
        }
        self.phase = "lo_vai";
        self.started = now;
        self.until = now + 4_000;
        self.deadline = now + MATCH_MS;
        self.auto_start = 0;
        self.bell_at = now + 15_000;
        self.sabotage_at = now + 20_000;
        self.result = None;
        self.corpses.clear();
        self.journal.clear();
        self.ferry = self.advanced.then(|| advanced::Ferry::new(now + 4_000));
        self.hound = None;
        self.environment = environment::Environment::default();
        for p in &self.members {
            self.send_role(&p.id, now);
        }
        json!({"ok":true})
    }

    fn finish(&mut self, winner: &str, why: &str, now: i64) {
        if self.phase == "cho" || self.phase == "xong" {
            return;
        }
        self.phase = "xong";
        self.until = now + 14_000;
        self.meeting = None;
        self.sabotage = None;
        self.environment = environment::Environment::default();
        for p in self.members.iter_mut().filter(|p| !p.left) {
            p.completion_pending = true;
            p.disguise = None;
            p.mirror = false;
        }
        self.log(json!({"loai":"ket","thang":winner}), now);
        let mut result = packet("ket", now);
        result["thang"] = json!(winner);
        result["lyDo"] = json!(why);
        result["ds"] = json!(self
            .members
            .iter()
            .map(|p| json!({"mat":p.mask,"ten":p.name,
            "vai":p.role(),"phu":p.secondary,"song":p.alive,"roi":p.left}))
            .collect::<Vec<_>>());
        result["nhatKy"] = json!(self.journal);
        self.result = Some(result.clone());
        self.broadcast(&result);
    }

    fn check_win(&mut self, now: i64) {
        if !["lo_vai", "dem", "hop"].contains(&self.phase) {
            return;
        }
        let ma = self
            .members
            .iter()
            .filter(|p| p.ma && p.alive && !p.left)
            .count();
        let students = self
            .members
            .iter()
            .filter(|p| !p.ma && p.alive && !p.left)
            .count();
        if ma == 0 {
            self.finish("de_tu", "Mọi Tâm Ma đã bị phong ấn.", now);
        } else if ma >= students {
            self.finish("ma", "Số Tâm Ma đã bằng số Đệ Tử còn sống.", now);
        } else if self.progress() == 100 {
            self.finish(
                "de_tu",
                "Tông Vụ đã hoàn thành, Hộ Sơn Đại Trận được khôi phục.",
                now,
            );
        } else if now >= self.deadline {
            self.finish(
                "ma",
                "Hộ Sơn Đại Trận không được khôi phục trước khi đêm kết thúc.",
                now,
            );
        }
    }

    fn leave(&mut self, id: &str, now: i64) {
        if let Some(p) = self.members.iter_mut().find(|p| p.id == id && !p.left) {
            p.left = true;
            p.alive = false;
            p.hold = None;
            p.disguise = None;
            p.mirror = false;
            p.boat_seat = None;
            p.tasks.iter_mut().for_each(|t| t.opened = None);
            let mask = p.mask;
            self.log(json!({"loai":"roi","mat":mask}), now);
        }
        if let Some(h) = self.meeting.as_mut() {
            h.votes.remove(id);
        }
        if self.host == id {
            self.host = self
                .members
                .iter()
                .find(|p| !p.left)
                .map(|p| p.id.clone())
                .unwrap_or_default();
        }
        self.check_win(now);
    }

    fn begin_meeting(&mut self, index: usize, kind: &'static str, corpse: i64, now: i64) {
        let mask = self.members[index].mask;
        self.meeting = Some(Meeting {
            kind,
            caller: mask,
            corpse,
            phase: "ban",
            until: now + self.discussion_sec * 1000,
            votes: HashMap::new(),
            chat: Vec::new(),
            result: None,
        });
        self.sabotage = None;
        self.corpses.clear();
        self.phase = "hop";
        for p in &mut self.members {
            p.hold = None;
            p.guardian_shield = false;
            p.disguise = None;
            p.mirror = false;
            p.tasks.iter_mut().for_each(|t| t.opened = None);
        }
        self.log(
            json!({"loai":"hop","boi":mask,"kieu":kind,"xacMat":corpse}),
            now,
        );
    }

    fn tally(&mut self, now: i64) {
        let Some(h) = self.meeting.as_mut() else {
            return;
        };
        let mut counts = HashMap::<i64, usize>::new();
        for p in self.members.iter().filter(|p| p.alive && !p.left) {
            let vote = h.votes.get(&p.id).copied().unwrap_or(-1);
            let valid = vote == -1
                || self
                    .members
                    .iter()
                    .any(|m| m.mask as i64 == vote && m.alive && !m.left);
            *counts.entry(if valid { vote } else { -1 }).or_default() += 1;
        }
        let max = counts.values().copied().max().unwrap_or(0);
        let best: Vec<_> = counts
            .iter()
            .filter(|(_, n)| **n == max)
            .map(|(m, _)| *m)
            .collect();
        let sealed = if best.len() == 1 { best[0] } else { -1 };
        let public_counts: serde_json::Map<_, _> = counts
            .iter()
            .filter(|(m, _)| **m >= 0)
            .map(|(m, n)| (m.to_string(), json!(n)))
            .collect();
        h.phase = "ket";
        h.until = now + 6_000;
        h.result = Some(
            json!({"an":sealed,"bo":counts.get(&-1).copied().unwrap_or(0),"phieu":public_counts}),
        );
        if let Some(p) = self
            .members
            .iter_mut()
            .find(|p| p.mask as i64 == sealed && p.alive && !p.left)
        {
            p.alive = false;
            p.hold = None;
            let (mask, role, id, berserk) = (p.mask, p.role(), p.id.clone(), p.berserk);
            if self.reveal_sealed {
                if let Some(result) = self.meeting.as_mut().and_then(|h| h.result.as_mut()) {
                    result["vai"] = json!(role);
                }
            }
            let mut event = packet("chet", now);
            event["boi"] = json!("phong_an");
            self.send(&id, &event);
            self.log(json!({"loai":"an","mat":mask,"vai":role}), now);
            if berserk {
                self.finish(
                    "tau_hoa",
                    "Tẩu Hỏa Đệ Tử đã bị phong ấn và một mình đắc đạo.",
                    now,
                );
            }
        }
    }

    fn advance(&mut self, state: &AppState, now: i64) {
        self.advance_advanced(state, now);
        if self.phase == "lo_vai" && now >= self.until {
            self.phase = "dem";
        }
        if self.phase == "dem" {
            for p in &mut self.members {
                for task in &mut p.tasks {
                    if task
                        .opened
                        .is_some_and(|(_, x, y)| (p.x - x).hypot(p.y - y) > 40.0 || !p.in_room)
                    {
                        task.opened = None;
                    }
                }
                if let Some((point, _)) = &p.hold {
                    let valid = p.alive
                        && !p.left
                        && repair_point(state, point)
                            .is_some_and(|(pos, range)| near(p, pos, range));
                    if !valid {
                        p.hold = None;
                    }
                }
            }
            if let Some(s) = &self.sabotage {
                let held_for = |side: &str, ms: i64| {
                    self.members.iter().any(|p| {
                        p.hold
                            .as_ref()
                            .is_some_and(|(point, at)| point == side && now - *at >= ms)
                    })
                };
                let fixed = match s.kind.as_str() {
                    "am_vu" => held_for("den_linh_quang", 3_000),
                    "tran_nhan" => {
                        held_for("tran_nhan_tay", 1_000) && held_for("tran_nhan_dong", 1_000)
                    }
                    "duc_kinh" => held_for("lau_kinh", 3_000) || now >= s.until,
                    "ket_thuyen" => now >= s.until,
                    "doan_kieu" => {
                        s.bridge.is_some_and(|bridge| {
                            let a = format!("bridge:{bridge}:dauA");
                            let b = format!("bridge:{bridge}:dauB");
                            held_for(&a, 12_000) || held_for(&b, 12_000)
                            // Private two-person timing is unavailable. Local
                            // policy shares the existing one-second joint hold.
                            || (held_for(&a, 1_000) && held_for(&b, 1_000))
                        }) || now >= s.until
                    }
                    _ => false,
                };
                if fixed {
                    self.sabotage = None;
                    self.sabotage_at = now + 30_000;
                    for p in &mut self.members {
                        p.hold = None;
                    }
                } else if s.kind == "tran_nhan" && now >= s.until {
                    self.finish(
                        "ma",
                        "Trận Nhãn đã vỡ vì không được hoá giải kịp thời.",
                        now,
                    );
                }
            }
        }
        if self.phase == "hop" {
            let expired = self.meeting.as_ref().is_some_and(|h| now >= h.until);
            if expired {
                match self.meeting.as_ref().map(|h| h.phase) {
                    Some("ban") => {
                        let h = self.meeting.as_mut().unwrap();
                        h.phase = "phieu";
                        h.until = now + 30_000;
                    }
                    Some("phieu") => self.tally(now),
                    Some("ket") => {
                        self.meeting = None;
                        self.phase = "dem";
                        self.bell_at = now + 15_000;
                        for p in &mut self.members {
                            p.kill_at = now + 12_000;
                            p.guardian_used = false;
                        }
                    }
                    _ => {}
                }
            }
        }
        self.check_win(now);
        if self.phase == "xong" && now >= self.until {
            self.members.retain(|p| !p.left);
            for (i, p) in self.members.iter_mut().enumerate() {
                p.mask = i;
                p.ma = false;
                p.berserk = false;
                p.secondary = None;
                p.guardian_used = false;
                p.guardian_shield = false;
                p.talisman = None;
                p.talisman_shield = false;
                p.inspect_charges = 0;
                p.ma_khi = 0;
                p.disguise = None;
                p.disguise_at = 0;
                p.observed.clear();
                p.mirror = false;
                p.summon_used = false;
                p.food_used = false;
                p.boat_seat = None;
                p.boat_after = 0;
                p.position_dirty = false;
                p.last_vent = None;
                p.alive = true;
                p.bell_used = false;
                p.hold = None;
                p.tasks.clear();
            }
            self.phase = "cho";
            self.created = now;
            self.until = now + LOBBY_MS;
            self.result = None;
            self.corpses.clear();
            self.journal.clear();
            self.meeting = None;
            self.ferry = None;
            self.hound = None;
            self.environment = environment::Environment::default();
        }
        if self.phase == "cho" && self.random {
            if self.active_count() >= 10 {
                if self.auto_start == 0 {
                    self.auto_start = now + 10_000;
                }
                if now >= self.auto_start {
                    let _ = self.start(now);
                }
            } else {
                self.auto_start = 0;
            }
        }
        self.advance_environment(state, now);
    }

    fn apply(&mut self, state: &AppState, id: &str, cmd: &str, args: &Value, now: i64) -> Value {
        let Some(i) = self.members.iter().position(|p| p.id == id && !p.left) else {
            return deny("khong_trong", "Không ở trong Huyền Không Cổ Viện.");
        };
        if cmd == "tamma.caiDat" {
            if self.phase != "cho" {
                return deny("sai_luc", "Chỉ đổi luật trong phòng chờ.");
            }
            if self.host != id || self.random {
                return deny("khong_chu", "Chỉ chủ phòng được đổi luật.");
            }
            let allowed = |key: &str| {
                [
                    "soMa", "banGiay", "vaiPhu", "loVai", "nangCao", "huong", "khuyen", "rid",
                    "cmd", "op",
                ]
                .contains(&key)
            };
            if args
                .as_object()
                .is_none_or(|o| o.keys().any(|key| !allowed(key)))
            {
                return deny("nang_cao", "Tùy chọn này chưa được hỗ trợ trong phòng.");
            }
            let ma = if let Some(n) = args.get("soMa") {
                let Some(n) = n.as_u64().filter(|n| *n <= 3) else {
                    return deny("sai_luc", "Số Ma phải từ 0 đến 3.");
                };
                n as usize
            } else {
                self.setting_ma
            };
            let discussion = if let Some(n) = args.get("banGiay") {
                let Some(n) = n.as_i64().filter(|n| [45, 60, 90].contains(n)) else {
                    return deny("sai_luc", "Thời gian bàn bạc phải là 45, 60 hoặc 90 giây.");
                };
                n
            } else {
                self.discussion_sec
            };
            let secondary = if let Some(value) = args.get("vaiPhu") {
                let Some(mode) = value.as_str().filter(|s| ["tat", "tu", "luon"].contains(s))
                else {
                    return deny("sai_luc", "Vai phụ phải là Tắt, Từ 9 người hoặc Luôn.");
                };
                mode.to_string()
            } else {
                self.secondary_mode.clone()
            };
            let reveal = if let Some(value) = args.get("loVai") {
                let Some(reveal) = value.as_bool() else {
                    return deny("sai_luc", "Lộ vai phải là Có hoặc Không.");
                };
                reveal
            } else {
                self.reveal_sealed
            };
            let advanced = if let Some(value) = args.get("nangCao") {
                let Some(enabled) = value.as_bool() else {
                    return deny("sai_luc", "Nâng cao phải là Có hoặc Không.");
                };
                enabled
            } else {
                self.advanced
            };
            let incense = match args.get("huong") {
                Some(v) => match v.as_bool() {
                    Some(v) => v,
                    None => return deny("sai_luc", "Thắp Hương phải là Có hoặc Không."),
                },
                None => self.incense,
            };
            let hound = match args.get("khuyen") {
                Some(v) => match v.as_bool() {
                    Some(v) => v,
                    None => return deny("sai_luc", "Linh Khuyển phải là Có hoặc Không."),
                },
                None => self.hound_enabled,
            };
            self.setting_ma = ma;
            self.discussion_sec = discussion;
            self.secondary_mode = secondary;
            self.reveal_sealed = reveal;
            self.advanced = advanced;
            self.incense = incense;
            self.hound_enabled = hound;
            return json!({"ok":true});
        }
        if cmd == "tamma.khai" {
            return if self.host != id {
                deny("khong_chu", "Chỉ chủ phòng được Khai Kiếp.")
            } else if self.random {
                deny("ghep_tu_khai", "Phòng ghép tự bắt đầu khi đủ 10 người.")
            } else {
                self.start(now)
            };
        }
        if cmd == "tamma.noi" {
            return self.chat(i, args, now);
        }
        if self.phase == "hop" && cmd == "tamma.phieu" {
            if !self.members[i].alive {
                return deny("da_chet", "Du Hồn chỉ được xem nghị sự.");
            }
            let Some(mat) = args["mat"].as_i64().filter(|m| *m >= -1 && *m < MAX as i64) else {
                return deny("khong_muc_tieu", "Phiếu không hợp lệ.");
            };
            if mat >= 0
                && !self
                    .members
                    .iter()
                    .any(|p| p.mask as i64 == mat && p.alive && !p.left)
            {
                return deny("khong_muc_tieu", "Người này không còn trong cuộc bỏ phiếu.");
            }
            let h = self.meeting.as_mut().unwrap();
            if h.phase != "phieu" {
                return deny("sai_luc", "Chỉ bỏ phiếu sau khi hết thời gian bàn bạc.");
            }
            h.votes.insert(id.into(), mat);
            if h.phase == "phieu"
                && self
                    .members
                    .iter()
                    .filter(|p| p.alive && !p.left)
                    .all(|p| h.votes.contains_key(&p.id))
            {
                h.until = h.until.min(now + 5_000);
            }
            return json!({"ok":true});
        }
        if self.phase != "dem" {
            return deny("sai_luc", "Chưa đến lúc thực hiện thao tác này.");
        }
        if !self.members[i].in_room {
            return deny("khong_trong", "Hãy đợi vào Cổ Viện hoàn tất.");
        }
        if cmd == "tamma.lam" {
            return self.task(state, i, args, now);
        }
        if [
            "tamma.huyen",
            "tamma.soi",
            "tamma.chieuHon",
            "tamma.thuyen",
            "tamma.banhBao",
        ]
        .contains(&cmd)
        {
            return self.advanced_action(state, i, cmd, args, now);
        }
        if self.members[i].boat_seat.is_some() && !["tamma.phe", "tamma.bao"].contains(&cmd) {
            return deny("tren_thuyen", "Đang trên Linh Thuyền.");
        }
        if !self.members[i].alive {
            return deny("da_chet", "Du Hồn chỉ làm Tông Vụ và nói với Du Hồn.");
        }
        match cmd {
            "tamma.linhPhu" => {
                if self.members[i].ma || self.members[i].berserk {
                    return deny("khong_phai_de_tu", "Chỉ Đệ Tử được nhận Linh Phù.");
                }
                match self.members[i].talisman {
                    Some("chon") => {}
                    Some(_) => return deny("da_chon", "Mỗi ván chỉ chọn một Linh Phù."),
                    None => return deny("chua_xong", "Hãy hoàn thành Tông Vụ của mình trước."),
                }
                let Some(kind) = args["loai"]
                    .as_str()
                    .filter(|kind| ["ho_than", "chieu_anh"].contains(kind))
                else {
                    return deny("khong_phu", "Hãy chọn Hộ Thân Phù hoặc Chiếu Ảnh Phù.");
                };
                let kind = if kind == "ho_than" {
                    "ho_than"
                } else {
                    "chieu_anh"
                };
                let p = &mut self.members[i];
                p.talisman = Some(kind);
                p.talisman_shield = kind == "ho_than";
                p.inspect_charges = u8::from(kind == "chieu_anh");
                json!({"ok":true})
            }
            "tamma.chieuAnh" => {
                if self.members[i].ma
                    || self.members[i].talisman != Some("chieu_anh")
                    || self.members[i].inspect_charges == 0
                {
                    return deny("khong_phu", "Không còn Chiếu Ảnh Phù.");
                }
                let Some(target) = args["id"].as_str().and_then(|id| {
                    self.members.iter().position(|p| {
                        p.id == id && p.id != self.members[i].id && p.alive && !p.left && p.in_room
                    })
                }) else {
                    return deny("khong_muc_tieu", "Không có người còn sống để chiếu ảnh.");
                };
                if !near(
                    &self.members[i],
                    (self.members[target].x, self.members[target].y),
                    INSPECT_RANGE,
                ) {
                    return deny("xa", "Đứng gần người cần chiếu ảnh hơn.");
                }
                let vented = self.members[target]
                    .last_vent
                    .is_some_and(|at| at <= now && now - at <= INSPECT_LOOKBACK_MS);
                self.members[i].inspect_charges -= 1;
                let mut event = packet("chieu", now);
                event["x"] = json!(self.members[target].x);
                event["y"] = json!(self.members[target].y);
                self.broadcast(&event);
                json!({"ok":true,"mat":self.members[target].mask,"co":vented})
            }
            "tamma.hoPhap" => {
                if self.members[i].secondary != Some("ho_phap") {
                    return deny("khong_vai", "Đạo hữu không phải Hộ Pháp.");
                }
                if self.members[i].guardian_used {
                    return deny("da_dung", "Kim Cang Phù đã dùng trong vòng này.");
                }
                let Some(target) = args["id"].as_str().and_then(|id| {
                    self.members.iter().position(|p| {
                        p.id == id && p.id != self.members[i].id && p.alive && !p.left && p.in_room
                    })
                }) else {
                    return deny("khong_muc_tieu", "Không có người còn sống để hộ pháp.");
                };
                if !near(
                    &self.members[i],
                    (self.members[target].x, self.members[target].y),
                    96.0,
                ) {
                    return deny("xa", "Đứng gần người cần hộ pháp hơn.");
                }
                if self.members[target].guardian_shield {
                    return deny("da_co_phu", "Người này đã có Kim Cang Phù.");
                }
                self.members[i].guardian_used = true;
                self.members[target].guardian_shield = true;
                json!({"ok":true,"mat":self.members[target].mask})
            }
            "tamma.vanHon" => {
                if self.members[i].secondary != Some("van_hon") {
                    return deny("khong_vai", "Đạo hữu không phải Vấn Hồn Sư.");
                }
                let corpse = self
                    .corpses
                    .iter()
                    .filter(|c| {
                        c["x"]
                            .as_f64()
                            .zip(c["y"].as_f64())
                            .is_some_and(|point| near(&self.members[i], point, 80.0))
                    })
                    .min_by(|a, b| {
                        let distance = |c: &Value| {
                            (self.members[i].x - c["x"].as_f64().unwrap())
                                .hypot(self.members[i].y - c["y"].as_f64().unwrap())
                        };
                        distance(a).total_cmp(&distance(b))
                    });
                let Some(corpse) = corpse else {
                    return deny("xa", "Hãy đứng cạnh một thi thể.");
                };
                json!({"ok":true,"mat":corpse["mat"],"giay":(now-corpse["serverNow"].as_i64().unwrap_or(now)).max(0)/1000})
            }
            "tamma.phe" => {
                if !self.members[i].ma {
                    return deny("khong_phai_ma", "Đạo hữu không phải Tâm Ma.");
                }
                if now < self.members[i].kill_at {
                    return deny("dang_hoi", "Giết đang hồi.");
                }
                let Some(target) = args["id"].as_str().and_then(|id| {
                    self.members
                        .iter()
                        .position(|p| p.id == id && p.alive && !p.left && !p.ma)
                }) else {
                    return deny("khong_muc_tieu", "Không có mục tiêu hợp lệ.");
                };
                if !near(
                    &self.members[i],
                    (self.members[target].x, self.members[target].y),
                    56.0,
                ) || !self.members[target].in_room
                    || self.members[i].boat_seat.is_some()
                        != self.members[target].boat_seat.is_some()
                    || (self.advanced
                        && !self.environment_sees(
                            state,
                            &self.members[i],
                            &self.members[target],
                            now,
                        ))
                {
                    return deny("xa", "Đứng gần mục tiêu hơn.");
                }
                self.break_disguise(i, now);
                let cooldown = self.kill_cooldown(now);
                if self.members[target].guardian_shield || self.members[target].talisman_shield {
                    // A round-bound guardian shield absorbs before the
                    // personal match-bound talisman; never consume both.
                    if self.members[target].guardian_shield {
                        self.members[target].guardian_shield = false;
                    } else {
                        self.members[target].talisman_shield = false;
                    }
                    self.members[i].kill_at = now + cooldown;
                    let mut event = packet("doi", now);
                    event["x"] = json!(self.members[target].x);
                    event["y"] = json!(self.members[target].y);
                    self.broadcast(&event);
                    self.log(json!({"loai":"doi","ke":self.members[i].mask,"nan":self.members[target].mask}), now);
                    return json!({"ok":true,"duocChe":true});
                }
                let victim = &mut self.members[target];
                victim.alive = false;
                victim.hold = None;
                victim.disguise = None;
                victim.mirror = false;
                victim.tasks.iter_mut().for_each(|t| t.opened = None);
                let (victim_id, mask, x, y) = (victim.id.clone(), victim.mask, victim.x, victim.y);
                self.members[i].kill_at = now + cooldown;
                let mut corpse = packet("xac", now);
                corpse["id"] = json!(victim_id);
                corpse["mat"] = json!(mask);
                corpse["x"] = json!(x);
                corpse["y"] = json!(y);
                if let Some(seat) = self.members[target].boat_seat {
                    corpse["thuyen"] = json!(true);
                    corpse["thuyenSo"] = json!(seat);
                }
                self.corpses.push(corpse.clone());
                self.broadcast(&corpse);
                let mut event = packet("chet", now);
                event["boi"] = json!("tam_ma");
                self.send(&victim_id, &event);
                self.log(
                    json!({"loai":"phe","ke":self.members[i].mask,"nan":mask}),
                    now,
                );
                self.check_win(now);
                json!({"ok":true})
            }
            "tamma.bao" => {
                let corpse = self.corpses.iter().find(|c| {
                    near(
                        &self.members[i],
                        (
                            c["x"].as_f64().unwrap_or(-1e9),
                            c["y"].as_f64().unwrap_or(-1e9),
                        ),
                        80.0,
                    )
                });
                let Some(mat) = corpse.and_then(|c| c["mat"].as_i64()) else {
                    return deny("xa", "Không có xác đủ gần để Báo Tang.");
                };
                self.begin_meeting(i, "bao", mat, now);
                json!({"ok":true})
            }
            "tamma.chuong" => {
                if self.members[i].bell_used {
                    return deny("da_goi", "Mỗi người chỉ gõ chuông một lần trong ván.");
                }
                if now < self.bell_at {
                    return deny("dang_hoi", "Chuông Nghị Sự đang hồi.");
                }
                if self.sabotage.is_some() {
                    return deny("dang_kiep", "Cần hoá giải kiếp nạn trước khi gõ chuông.");
                }
                if !map_point(state, "chuong").is_some_and(|p| near(&self.members[i], p, 64.0)) {
                    return deny("xa", "Hãy tới gần Chuông Nghị Sự.");
                }
                self.members[i].bell_used = true;
                self.begin_meeting(i, "chuong", -1, now);
                json!({"ok":true})
            }
            "tamma.kiep" => {
                if !self.members[i].ma {
                    return deny("khong_phai_ma", "Đạo hữu không phải Tâm Ma.");
                }
                if self.blood_moon_active(now) {
                    return deny("huyet_nguyet", "Huyết Nguyệt — không phá được.");
                }
                if self.sabotage.is_some() {
                    return deny("dang_kiep", "Đang có kiếp nạn.");
                }
                if now < self.sabotage_at {
                    return deny("dang_hoi", "Phá đang hồi.");
                }
                let Some(kind) = args["loai"].as_str().filter(|s| {
                    ["am_vu", "tran_nhan", "doan_kieu", "duc_kinh", "ket_thuyen"].contains(s)
                }) else {
                    return deny("nang_cao", "Kiếp nạn này chưa được hỗ trợ.");
                };
                if !self.advanced && !["am_vu", "tran_nhan"].contains(&kind) {
                    return deny("nang_cao", "Hãy bật luật nâng cao trong phòng chờ.");
                }
                let bridge = if kind == "doan_kieu" {
                    let Some(bridge) = args["cau"]
                        .as_u64()
                        .and_then(|i| usize::try_from(i).ok())
                        .filter(|i| {
                            map_def(state, MAP)
                                .and_then(|m| m["tm"]["cau"].as_array())
                                .is_some_and(|bridges| bridges.get(*i).is_some())
                        })
                    else {
                        return deny("khong_muc_tieu", "Cầu không hợp lệ.");
                    };
                    Some(bridge)
                } else {
                    None
                };
                if kind == "ket_thuyen" && !self.ferry.as_mut().is_some_and(|f| f.pause(now)) {
                    return deny("thuyen_di", "Chỉ bày được khi đò đang bay.");
                }
                self.sabotage = Some(Sabotage {
                    kind: kind.into(),
                    until: match kind {
                        "tran_nhan" => now + 45_000,
                        "doan_kieu" => now + 25_000,
                        "duc_kinh" => now + 40_000,
                        "ket_thuyen" => now + 15_000,
                        _ => 0,
                    },
                    bridge,
                });
                self.sabotage_at = now + 30_000;
                self.log(
                    json!({"loai":"kiep","ke":self.members[i].mask,"kiep":kind}),
                    now,
                );
                json!({"ok":true})
            }
            "tamma.giu" => {
                if args["bat"] == false {
                    self.members[i].hold = None;
                    return json!({"ok":true});
                }
                if args["bat"] != true {
                    return deny("sai_luc", "Thao tác giữ không hợp lệ.");
                }
                let Some(s) = &self.sabotage else {
                    return deny("sai_luc", "Không có kiếp nạn cần hoá giải.");
                };
                let points: Vec<String> = match s.kind.as_str() {
                    "am_vu" => vec!["den_linh_quang".into()],
                    "tran_nhan" => vec!["tran_nhan_tay".into(), "tran_nhan_dong".into()],
                    "duc_kinh" => vec!["lau_kinh".into()],
                    "doan_kieu" => s
                        .bridge
                        .map(|bridge| {
                            vec![
                                format!("bridge:{bridge}:dauA"),
                                format!("bridge:{bridge}:dauB"),
                            ]
                        })
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
                let Some(point) = points.into_iter().find(|name| {
                    repair_point(state, name)
                        .is_some_and(|(p, range)| near(&self.members[i], p, range))
                }) else {
                    return deny("xa", "Hãy đứng cạnh nơi hoá giải.");
                };
                if !self.members[i]
                    .hold
                    .as_ref()
                    .is_some_and(|(old, _)| old == &point)
                {
                    self.members[i].hold = Some((point, now));
                }
                json!({"ok":true})
            }
            "tamma.don" => {
                if !self.members[i].ma {
                    return deny("khong_phai_ma", "Đạo hữu không phải Tâm Ma.");
                }
                if now < self.members[i].vent_at {
                    return deny("dang_hoi", "Độn đang hồi.");
                }
                let Some(def) = map_def(state, MAP) else {
                    return deny("sai_luc", "Không tìm thấy Cổ Viện.");
                };
                let marks = def["tm"]["maAn"].as_array();
                let Some(mark) = marks.and_then(|marks| {
                    marks.iter().find(|mark| {
                        mark["x"]
                            .as_f64()
                            .zip(mark["y"].as_f64())
                            .is_some_and(|pos| near(&self.members[i], pos, 36.0))
                    })
                }) else {
                    return deny("xa", "Phải đứng trên Ma Ấn.");
                };
                let Some(target) = mark["toi"].as_u64().and_then(|n| marks?.get(n as usize)) else {
                    return deny("sai_luc", "Ma Ấn chưa nối.");
                };
                let Some((x, y)) = target["x"].as_f64().zip(target["y"].as_f64()) else {
                    return deny("sai_luc", "Ma Ấn chưa nối.");
                };
                self.members[i].vent_at = now + 2_000;
                self.members[i].last_vent = Some(now);
                json!({"ok":true,"_tamMaPosition":{"x":x,"y":y}})
            }
            _ => deny(
                "nang_cao",
                "Phòng dùng luật cơ bản: Tông Vụ, Báo Tang, nghị sự, Ma Ấn và hai kiếp nạn.",
            ),
        }
    }

    fn task(&mut self, state: &AppState, i: usize, args: &Value, now: i64) -> Value {
        if self.members[i].ma && !self.members[i].alive {
            return deny("da_chet", "Tâm Ma đã bị phong ấn.");
        }
        let Some(index) = args["viec"]
            .as_str()
            .and_then(|id| self.members[i].tasks.iter().position(|t| t.id == id))
        else {
            return deny("khong_viec", "Tông Vụ này không được giao.");
        };
        if args["pha"] == "huy" {
            self.members[i].tasks[index].opened = None;
            return json!({"ok":true});
        }
        if self.members[i].tasks[index].done {
            return deny("da_xong", "Tông Vụ đã hoàn thành.");
        }
        let id = self.members[i].tasks[index].id.clone();
        if self.members[i].boat_seat.is_some() {
            return deny("tren_thuyen", "Đang trên Linh Thuyền.");
        }
        let Some(point) =
            task_current_point(&self.members[i].tasks[index]).and_then(|key| map_point(state, key))
        else {
            return deny("khong_viec", "Không có nơi làm Tông Vụ.");
        };
        if !near(&self.members[i], point, 48.0) {
            self.members[i].tasks[index].opened = None;
            return deny("xa", "Hãy đứng gần nơi làm Tông Vụ.");
        }
        if args["pha"] == "mo" {
            // A new task replaces an abandoned minigame; one client cannot
            // open all tasks in parallel and later finish them instantly.
            for t in &mut self.members[i].tasks {
                t.opened = None;
            }
            let (x, y) = (self.members[i].x, self.members[i].y);
            self.members[i].tasks[index].opened = Some((now, x, y));
            return json!({"ok":true});
        }
        if args["pha"] != "xong" {
            return deny("sai_luc", "Bước Tông Vụ không hợp lệ.");
        }
        let Some((at, x, y)) = self.members[i].tasks[index].opened else {
            return deny("chua_xong", "Hãy mở Tông Vụ tại đây trước.");
        };
        if (self.members[i].x - x).hypot(self.members[i].y - y) > 40.0 || now - at > 120_000 {
            self.members[i].tasks[index].opened = None;
            return deny("chua_xong", "Tông Vụ bị gián đoạn; hãy làm lại.");
        }
        let duration = match id.as_str() {
            "thap_huong" => 2_600,
            "quay_toi" => 3_600,
            "ganh_thuy" => 1_700,
            _ => TASK_MS,
        };
        if now - at < duration {
            return deny("chua_xong", "Chưa xong.");
        }
        let task = &mut self.members[i].tasks[index];
        task.step += 1;
        task.done = task.id != "ganh_thuy" || task.step >= 3;
        self.members[i].tasks[index].opened = None;
        if !self.members[i].tasks[index].done {
            return json!({"ok":true});
        }
        if id == "thap_huong" && !self.members[i].ma && !self.members[i].berserk {
            let mut proof = packet("tin", now);
            proof["text"] = json!(format!("{} đã thắp Hương Tổ Sư.", self.members[i].name));
            self.broadcast(&proof);
            self.log(json!({"loai":"huong","mat":self.members[i].mask}), now);
        }
        // Public client exposes the unlock threshold, not its accrual. Local
        // match policy earns one Ma Khí per verified fake task, capped at two.
        if self.advanced && self.members[i].ma && self.members[i].alive {
            self.members[i].ma_khi = self.members[i].ma_khi.saturating_add(1).min(DISGUISE_TASKS);
        }
        self.check_win(now);
        let p = &mut self.members[i];
        // Local match policy: a living student earns one choice after their
        // personal tasks, only while there is still a night to use it.
        if self.phase == "dem"
            && p.alive
            && !p.ma
            && !p.berserk
            && p.talisman.is_none()
            && p.tasks.iter().all(|task| task.done)
        {
            p.talisman = Some("chon");
        }
        json!({"ok":true})
    }

    fn chat(&mut self, i: usize, args: &Value, now: i64) -> Value {
        let p = &mut self.members[i];
        if p.alive && self.phase != "hop" && self.phase != "cho" {
            return deny("sai_luc", "Chỉ nói trong nghị sự hoặc phòng chờ.");
        }
        let text = args["text"].as_str().unwrap_or("").trim();
        if text.is_empty() || text.chars().count() > 120 || text.chars().any(|c| c.is_control()) {
            return deny("sai_luc", "Lời nói phải từ 1 đến 120 ký tự.");
        }
        if now - p.chat_at < 700 {
            return deny("nhanh_qua", "Nói chậm thôi.");
        }
        p.chat_at = now;
        let ghost = !p.alive;
        let mut line = packet("noi", now);
        line["mat"] = json!(p.mask);
        line["text"] = json!(text);
        line["hon"] = json!(ghost);
        if let Some(h) = self.meeting.as_mut() {
            if h.chat.len() < 128 {
                h.chat.push(line.clone());
            }
        }
        let text = line.to_string();
        for member in self
            .members
            .iter()
            .filter(|p| !p.left && (!ghost || !p.alive))
        {
            let _ = member.tx.send(text.clone());
        }
        json!({"ok":true})
    }
}

fn sect_for(state: &AppState, id: &str) -> Option<String> {
    state
        .sects
        .iter()
        .find(|s| s.thanh_vien.iter().any(|p| p["id"].as_str() == Some(id)))
        .map(|s| s.id.clone())
}

fn preview(state: &AppState, reg: &TamMaRegistry, id: &str) -> Value {
    let own = reg.membership.get(id).and_then(|key| reg.games.get(key));
    let sect = sect_for(state, id);
    let game = own.or_else(|| {
        sect.as_ref()
            .and_then(|sid| reg.games.get(&format!("sect:{sid}")))
    });
    let random = reg.games.values().find(|g| g.random && g.phase == "cho");
    json!({"dong":false,"coBan":true,"nangCao":true,
        "van":game.map(|g|json!({"gd":g.phase,"so":g.active_count(),"laThanhVien":reg.membership.contains_key(id)})),
        "ghep":{"mo":true,"du":10,"so":random.map_or(0,Game::active_count),"dangTrong":own.is_some_and(|g|g.random)}})
}

async fn refresh(state: &AppState, game: &mut Game, now: i64) {
    // Clone room references before awaiting; never hold a DashMap guard while
    // waiting for the room's lock. Registry -> room is the only lock order.
    let rooms: HashMap<_, _> = game
        .members
        .iter()
        .filter(|p| !p.left)
        .filter_map(|p| {
            let (map, khu) = state.online_users.get(&p.id)?.value().clone();
            let key = format!("{map}:{khu}");
            let room = state.rooms.get(&key)?.value().clone();
            Some((key, room))
        })
        .collect();
    let mut reconnects = Vec::new();
    for p in &mut game.members {
        p.in_room = false;
    }
    for room in rooms.values() {
        let room = room.read().await;
        for m in game.members.iter_mut().filter(|p| !p.left) {
            if let Some(p) = room.players.get(&m.id) {
                let reconnected = !m.tx.same_channel(&p.tx);
                m.tx = p.tx.clone();
                m.last_online = now;
                m.in_room = p.map_id == MAP && p.khu == game.khu;
                if m.in_room {
                    m.x = p.x;
                    m.y = p.y;
                }
                if reconnected {
                    reconnects.push(m.id.clone());
                }
            }
        }
    }
    for id in reconnects {
        game.send(&id, &game.view(&id, now));
        game.send_role(&id, now);
        for corpse in &game.corpses {
            game.send(&id, corpse);
        }
        if let Some(result) = &game.result {
            game.send(&id, result);
        }
    }
}

async fn queue_return(state: &AppState, id: &str, now: i64, completed: bool) -> bool {
    let Some((map, khu)) = state.online_users.get(id).map(|p| p.value().clone()) else {
        return false;
    };
    let Some(room) = state
        .rooms
        .get(&format!("{map}:{khu}"))
        .map(|r| r.value().clone())
    else {
        return false;
    };
    let mut room = room.write().await;
    let Some(p) = room.players.get_mut(id) else {
        return false;
    };
    if p.save["svActivity"]["kind"] != "tamma" {
        return true;
    }
    if p.save["svActivity"]["active"] != true && p.save["svActivity"]["pendingWarp"].is_object() {
        return true;
    }
    if p.save["svActivity"]["active"] != true && p.map_id != MAP {
        return true;
    }
    let result = state.transact_player_state(p, |p| {
        if completed {
            crate::systems::inventory::record_tam_ma_completion(&mut p.save);
        }
        p.save["svActivity"] =
            json!({"kind":"tamma","active":false,"end":now,"pendingWarp":return_warp()});
        (json!({"ok":true}), true)
    });
    result.is_ok() || result.is_err_and(|e| e.published)
}

async fn mark_room(state: &AppState, game: &mut Game) {
    game.settle_passengers(state);
    if let Some(room) = state
        .rooms
        .get(&format!("{MAP}:{}", game.khu))
        .map(|r| r.value().clone())
    {
        let mut room = room.write().await;
        for member in game
            .members
            .iter_mut()
            .filter(|p| p.position_dirty && !p.left)
        {
            if let Some(p) = room.players.get_mut(&member.id) {
                p.x = member.x;
                p.y = member.y;
                p.state = "idle".into();
                member.position_dirty = false;
            }
        }
        let disguises: serde_json::Map<_, _> = game
            .members
            .iter()
            .filter(|p| p.alive && !p.left && game.phase == "dem")
            .filter_map(|p| {
                let disguise = p.disguise.as_ref()?;
                let target = game
                    .members
                    .iter()
                    .find(|target| target.mask == disguise.mask)?;
                let target = room.players.get(&target.id)?;
                Some((
                    p.id.clone(),
                    json!({"name":target.name,"cfg":target.appearance}),
                ))
            })
            .collect();
        let map = map_def(state, MAP);
        let cut = game
            .sabotage
            .as_ref()
            .and_then(|s| s.bridge)
            .and_then(|bridge| map.and_then(|map| map["tm"]["cau"][bridge]["cat"].as_array()))
            .cloned()
            .unwrap_or_default();
        room.social_runtime.insert("tamma".into(),json!({"phase":game.phase,
            "environment":game.environment_runtime(),
            "dead":game.members.iter().filter(|p|!p.alive||p.left).map(|p|p.id.clone()).collect::<Vec<_>>(),
            "disguises":disguises,"cutTiles":cut,
            "passengers":game.members.iter().filter(|p|!p.left && p.boat_seat.is_some()).map(|p|p.id.clone()).collect::<Vec<_>>(),
            "mapWidth":map.and_then(|map|map["width"].as_u64()),
            "mapHeight":map.and_then(|map|map["height"].as_u64())}));
        for member in game
            .members
            .iter_mut()
            .filter(|p| p.completion_pending && !p.left)
        {
            let Some(p) = room.players.get_mut(&member.id).filter(|p| {
                p.save["svActivity"]["kind"] == "tamma"
                    && p.save["svActivity"]["active"] == true
                    && p.save["svActivity"]["khu"] == game.khu
            }) else {
                continue;
            };
            // Do not drop this pending result on a failed write or when the next
            // lobby begins. A return also folds the flag into its own transaction.
            let saved = state.transact_player_state(p, |p| {
                let changed = crate::systems::inventory::record_tam_ma_completion(&mut p.save);
                (json!({"ok":true}), changed)
            });
            if saved.is_ok() || saved.is_err_and(|e| e.published) {
                member.completion_pending = false;
            }
        }
    }
    for member in game
        .members
        .iter_mut()
        .filter(|p| p.completion_pending && !p.left)
    {
        if state.online_users.contains_key(&member.id)
            || state.active_sessions.contains_key(&member.id)
        {
            continue;
        }
        // A participant in the reconnect grace can finish while offline. Use
        // the durable account only while no transport can own a newer save;
        // recheck after acquiring the account commit barrier.
        let saved = state.update_account_durable(&member.id, |account| {
            if state.online_users.contains_key(&member.id)
                || state.active_sessions.contains_key(&member.id)
            {
                return Ok(false);
            }
            if account.save["svActivity"]["kind"] == "tamma"
                && account.save["svActivity"]["active"] == true
                && account.save["svActivity"]["khu"] == game.khu
            {
                crate::systems::inventory::record_tam_ma_completion(&mut account.save);
            }
            Ok(true)
        });
        if saved.as_ref().is_ok_and(|settled| *settled)
            || saved.as_ref().is_err_and(|error| error.published())
        {
            member.completion_pending = false;
        }
    }
}

async fn sweep(state: &AppState, reg: &mut TamMaRegistry, now: i64) {
    if now - reg.last_sweep < 100 {
        return;
    }
    reg.last_sweep = now;
    let keys: Vec<_> = reg.games.keys().cloned().collect();
    for key in keys {
        let Some(mut game) = reg.games.remove(&key) else {
            continue;
        };
        if now - game.last_tick < if game.advanced { 300 } else { 1_000 } {
            reg.games.insert(key, game);
            continue;
        }
        game.last_tick = now;
        refresh(state, &mut game, now).await;
        let offline: Vec<_> = game
            .members
            .iter()
            .filter(|p| {
                !p.left
                    && (now - p.last_online >= OFFLINE_MS
                        || (!p.in_room && now - p.admitted >= OFFLINE_MS))
            })
            .map(|p| p.id.clone())
            .collect();
        for id in offline {
            game.leave(&id, now);
            reg.membership.remove(&id);
        }
        game.advance(state, now);
        if game.phase == "cho" && now >= game.until {
            let ids: Vec<_> = game
                .members
                .iter()
                .filter(|p| !p.left)
                .map(|p| p.id.clone())
                .collect();
            for id in ids {
                let completed = game
                    .members
                    .iter()
                    .any(|p| p.id == id && p.completion_pending);
                if queue_return(state, &id, now, completed).await {
                    game.send(&id, &packet("roi", now));
                    game.leave(&id, now);
                    reg.membership.remove(&id);
                }
            }
        }
        mark_room(state, &mut game).await;
        if game.active_count() > 0 {
            game.publish(state, now);
            reg.games.insert(key, game);
        } else {
            // The ordinary world loop removes empty physical rooms. Dropping
            // the registry releases all role secrets, channels and votes.
            for p in &game.members {
                reg.membership.remove(&p.id);
            }
        }
    }
    while reg.receipts.front().is_some_and(|r| now - r.at > 180_000) {
        reg.receipts.pop_front();
    }
    reg.latest.retain(|_, (_, at)| now - *at <= 180_000);
}

fn entry_error(state: &AppState, p: &OnlinePlayer, now: i64) -> Option<Value> {
    if p.downed || p.hp <= 0.0 {
        return Some(deny("trong_thuong", "Đang trọng thương."));
    }
    if p.party_id.is_some() {
        return Some(deny("co_doi", "Rời tổ đội trước khi vào Cổ Viện."));
    }
    if p.duel_target_id.is_some()
        || super::activity_active(p)
        || crate::systems::tournament::active(p)
        || crate::systems::social_competitions::ladder_active(p)
    {
        return Some(deny("dang_tran", "Hãy kết thúc hoạt động hiện tại trước."));
    }
    if p.last_combat_ms > 0 && now - p.last_combat_ms < 10_000 {
        return Some(deny("dang_giao_chien", "Vừa giao chiến — chờ một chút."));
    }
    if p.map_id == "lao_phong" {
        return Some(deny("dang_giam", "Đang bị giam."));
    }
    let pk = state
        .game_data
        .pointer("/CONFIG/DO_SAT/PK_TU_DO_MAPS")
        .and_then(Value::as_array)
        .is_some_and(|ids| ids.iter().any(|v| v.as_str() == Some(p.map_id.as_str())));
    if pk || p.do_sat {
        return Some(deny("dat_pk", "Hãy trở về đất an toàn và tắt Đồ Sát."));
    }
    if map_def(state, MAP).is_none() || map_def(state, RETURN_MAP).is_none() {
        return Some(deny("sai_luc", "Bản đồ Cổ Viện chưa sẵn sàng."));
    }
    None
}

pub(super) async fn handle(
    state: &Arc<AppState>,
    room_arc: &Arc<RwLock<MapRoom>>,
    id: &str,
    cmd: &str,
    args: &Value,
) -> Value {
    let now = AppState::now_ms();
    let mut reg = state.tam_ma.lock().await;
    sweep(state, &mut reg, now).await;
    let session = state
        .active_sessions
        .get(id)
        .map(|s| s.value().clone())
        .unwrap_or_default();
    let rid = args["rid"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= 9_007_199_254_740_991);
    if !session.is_empty() && rid.is_none() {
        return deny("request", "Mã yêu cầu không hợp lệ.");
    }
    let mut intent = args.clone();
    if let Some(o) = intent.as_object_mut() {
        o.remove("rid");
    }
    intent = json!({"cmd":cmd,"args":intent});
    if cmd != "tamma.xem" {
        if let Some(r) = reg
            .receipts
            .iter()
            .rev()
            .find(|r| r.player == id && r.session == session && Some(r.rid) == rid)
        {
            if r.intent != intent {
                return deny("request", "Mã yêu cầu đã dùng cho thao tác khác.");
            }
            if ["tamma.mo", "tamma.vao", "tamma.tim"].contains(&cmd)
                && !reg.membership.contains_key(id)
            {
                return deny(
                    "request",
                    "Phòng của yêu cầu cũ đã kết thúc. Hãy mở lại phòng.",
                );
            }
            if cmd == "tamma.roi" && reg.membership.contains_key(id) {
                return deny("request", "Yêu cầu rời thuộc phòng cũ; hãy thử lại.");
            }
            let mut reply = r.reply.clone();
            if let Some(warp) = reply.get("_serverWarp") {
                let room = room_arc.read().await;
                if !room
                    .players
                    .get(id)
                    .is_some_and(|p| &p.save["svActivity"]["pendingWarp"] == warp)
                {
                    // Travel is an acknowledged mutation. A retry may finish
                    // pending travel, but cannot teleport after it was acked.
                    reply.as_object_mut().unwrap().remove("_serverWarp");
                }
            }
            return reply;
        }
        if rid.is_some_and(|rid| {
            reg.latest
                .get(&(id.into(), session.clone()))
                .is_some_and(|(last, _)| rid <= *last)
        }) {
            return deny("request", "Yêu cầu đã cũ; hãy mở lại bảng hoạt động.");
        }
    }
    let reply = handle_inner(state, room_arc, &mut reg, id, cmd, args, now).await;
    if cmd != "tamma.xem" {
        if let Some(rid) = rid {
            reg.latest.insert((id.into(), session.clone()), (rid, now));
            reg.receipts.push_back(Receipt {
                player: id.into(),
                session,
                rid,
                intent,
                reply: reply.clone(),
                at: now,
            });
            while reg.receipts.len() > 1024 {
                reg.receipts.pop_front();
            }
        }
    }
    reply
}

async fn handle_inner(
    state: &Arc<AppState>,
    room_arc: &Arc<RwLock<MapRoom>>,
    reg: &mut TamMaRegistry,
    id: &str,
    cmd: &str,
    args: &Value,
    now: i64,
) -> Value {
    if cmd == "tamma.xem" {
        return json!({"ok":true,"tm":preview(state,reg,id)});
    }
    if ["tamma.mo", "tamma.vao", "tamma.tim"].contains(&cmd) {
        if let Some(key) = reg.membership.get(id).cloned() {
            if let Some(game) = reg.games.get_mut(&key) {
                refresh(state, game, now).await;
                game.send(id, &game.view(id, now));
                return json!({"ok":true,"tm":preview(state,reg,id)});
            }
            reg.membership.remove(id);
        }
        let random = cmd == "tamma.tim";
        let sect = if random { None } else { sect_for(state, id) };
        if !random && sect.is_none() {
            return deny("khong_o_tong", "Chưa vào tông môn.");
        }
        let key = if random {
            reg.games
                .iter()
                .find(|(_, g)| g.random && g.phase == "cho" && g.active_count() < MAX)
                .map(|(k, _)| k.clone())
                .unwrap_or_else(|| format!("random:{}", uuid::Uuid::new_v4()))
        } else {
            format!("sect:{}", sect.as_deref().unwrap())
        };
        let existing = reg.games.get(&key);
        if cmd == "tamma.vao" && existing.is_none() {
            return deny("chua_mo", "Tông chưa mở phòng Huyền Không Cổ Viện.");
        }
        if existing.is_some_and(|g| g.phase != "cho") {
            return deny("da_bat_dau", "Ván đang chơi — chờ ván sau.");
        }
        if existing.is_some_and(|g| g.active_count() >= MAX) {
            return deny("het_cho", "Phòng đã đủ 15 người.");
        }
        if existing.is_none() && reg.games.len() >= MAX_ROOMS {
            return deny("het_cho", "Các Cổ Viện đang kín. Hãy thử lại sau.");
        }
        let newly_created = existing.is_none();
        let khu = existing.map(|g| g.khu).unwrap_or_else(|| loop {
            let candidate = 2_000_000 + (uuid::Uuid::new_v4().as_u128() % 1_000_000_000) as u32;
            if !state.rooms.contains_key(&format!("{MAP}:{candidate}"))
                && !reg.games.values().any(|g| g.khu == candidate)
            {
                break candidate;
            }
        });
        let mut room = room_arc.write().await;
        let Some(p) = room.players.get_mut(id) else {
            return deny("khong_trong", "Không tìm thấy người chơi.");
        };
        if let Some(error) = entry_error(state, p, now) {
            return error;
        }
        if !random {
            let close = map_def(state, &p.map_id)
                .and_then(|def| def["props"].as_array())
                .is_some_and(|props| {
                    props.iter().any(|npc| {
                        npc["id"] == "tong_mon_quan_su"
                            && npc["tx"]
                                .as_f64()
                                .zip(npc["ty"].as_f64())
                                .is_some_and(|(x, y)| {
                                    (p.x - (x * 32.0 + 16.0)).hypot(p.y - (y * 32.0 + 16.0))
                                        <= 128.0
                                })
                    })
                });
            if !close {
                return deny("xa_quan_su", "Hãy tới gần Tông Môn Quản Sự.");
            }
        }
        let def = map_def(state, MAP).unwrap();
        let warp = json!({"map":MAP,"khu":khu,"tx":def["spawn"]["tx"],"ty":def["spawn"]["ty"]});
        let result = super::commit_gameplay(state, p, cmd, args, |p| {
            p.do_sat = false;
            p.do_sat_until_ms = 0;
            p.co_chien.clear();
            p.save["svActivity"] = json!({"kind":"tamma","active":true,"map":MAP,"khu":khu,"end":now+86_400_000,
                "pendingWarp":warp,"returnWarp":return_warp()});
            json!({"ok":true,"_serverWarp":warp})
        });
        if result["ok"] != true && result["applied"] != true {
            return result;
        }
        // Durable receipts outlive the bounded runtime book. Replaying a
        // successful admission after leaving must not recreate its old room.
        if p.save["svActivity"]["kind"] != "tamma"
            || p.save["svActivity"]["active"] != true
            || p.save["svActivity"]["khu"] != json!(khu)
        {
            return deny(
                "request",
                "Phòng của yêu cầu cũ đã kết thúc. Hãy mở lại phòng.",
            );
        }
        let member = Member {
            id: id.into(),
            name: p.name.clone(),
            mask: 0,
            ma: false,
            berserk: false,
            secondary: None,
            guardian_used: false,
            guardian_shield: false,
            talisman: None,
            talisman_shield: false,
            inspect_charges: 0,
            ma_khi: 0,
            disguise: None,
            disguise_at: 0,
            observed: HashSet::new(),
            mirror: false,
            summon_used: false,
            food_used: false,
            boat_seat: None,
            boat_after: 0,
            position_dirty: false,
            alive: true,
            left: false,
            in_room: false,
            x: p.x,
            y: p.y,
            last_online: now,
            admitted: now,
            kill_at: 0,
            vent_at: 0,
            last_vent: None,
            bell_used: false,
            hold: None,
            chat_at: 0,
            tasks: Vec::new(),
            completion_pending: false,
            tx: p.tx.clone(),
        };
        drop(room);
        let game = reg
            .games
            .entry(key.clone())
            .or_insert_with(|| Game::new(khu, random, id, now));
        // Lobby departures free mask slots rather than exhausting the palette.
        game.members.retain(|p| !p.left);
        let used: HashSet<_> = game.members.iter().map(|p| p.mask).collect();
        let mut member = member;
        member.mask = (0..MAX).find(|m| !used.contains(m)).unwrap();
        game.members.push(member);
        reg.membership.insert(id.into(), key);
        game.publish(state, now);
        if newly_created {
            if let Some(sect) = sect.as_ref().and_then(|sid| state.sects.get(sid)) {
                let ids: HashSet<_> = sect
                    .thanh_vien
                    .iter()
                    .filter_map(|p| p["id"].as_str().map(str::to_owned))
                    .collect();
                let mut invite = packet("moi", now);
                invite["tongTen"] = json!(sect.ten);
                invite["moBoi"] = json!(game.members[0].name);
                invite["moLuc"] = json!(now);
                drop(sect);
                let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
                for room in rooms {
                    let room = room.read().await;
                    for p in room
                        .players
                        .values()
                        .filter(|p| p.id != id && ids.contains(&p.id))
                    {
                        let _ = p.tx.send(invite.to_string());
                    }
                }
            }
        }
        let mut reply = result;
        reply["tm"] = preview(state, reg, id);
        return reply;
    }
    let Some(key) = reg.membership.get(id).cloned() else {
        return if cmd == "tamma.roi" {
            if queue_return(state, id, now, false).await {
                if let Some(p) = room_arc.read().await.players.get(id) {
                    let _ = p.tx.send(packet("roi", now).to_string());
                }
                json!({"ok":true})
            } else {
                deny(
                    "persistence_unavailable",
                    "Chưa lưu được đường về; hãy thử lại.",
                )
            }
        } else {
            deny("khong_trong", "Không ở trong Huyền Không Cổ Viện.")
        };
    };
    let Some(game) = reg.games.get_mut(&key) else {
        reg.membership.remove(id);
        return deny("khong_trong", "Phòng đã đóng.");
    };
    refresh(state, game, now).await;
    game.advance(state, now);
    if cmd == "tamma.roi" {
        let mut room = room_arc.write().await;
        let Some(p) = room.players.get_mut(id) else {
            return deny("khong_trong", "Không tìm thấy người chơi.");
        };
        let completed = game
            .members
            .iter()
            .any(|m| m.id == id && !m.left && m.completion_pending);
        let result = super::commit_gameplay(state, p, cmd, args, |p| {
            if completed {
                crate::systems::inventory::record_tam_ma_completion(&mut p.save);
            }
            p.save["svActivity"] =
                json!({"kind":"tamma","active":false,"end":now,"pendingWarp":return_warp()});
            json!({"ok":true,"_serverWarp":return_warp()})
        });
        if result["ok"] == true || result["applied"] == true {
            // An old return receipt cannot remove membership in a later game.
            if p.save["svActivity"]["active"] == true
                || p.save["svActivity"]["pendingWarp"] != return_warp()
            {
                return deny("request", "Yêu cầu rời thuộc phòng cũ; hãy thử lại.");
            }
            if let Some(member) = game.members.iter_mut().find(|m| m.id == id) {
                member.completion_pending = false;
            }
            game.send(id, &packet("roi", now));
            game.leave(id, now);
            reg.membership.remove(id);
            drop(room);
            game.publish(state, now);
            mark_room(state, game).await;
        }
        return result;
    }
    let mut result = game.apply(state, id, cmd, args, now);
    if let Some(pos) = result
        .as_object_mut()
        .and_then(|o| o.remove("_tamMaPosition"))
    {
        let mut room = room_arc.write().await;
        if let Some(p) = room
            .players
            .get_mut(id)
            .filter(|p| p.map_id == MAP && p.khu == game.khu)
        {
            p.x = pos["x"].as_f64().unwrap();
            p.y = pos["y"].as_f64().unwrap();
            p.state = "idle".into();
            if let Some(member) = game.members.iter_mut().find(|m| m.id == id) {
                member.x = p.x;
                member.y = p.y;
            }
            let mut event = packet("dat", now);
            event["x"] = json!(p.x);
            event["y"] = json!(p.y);
            game.send(id, &event);
        }
    }
    game.advance(state, now);
    game.publish(state, now);
    mark_room(state, game).await;
    result
}

pub(super) async fn tick(state: &Arc<AppState>, id: &str) {
    // This hook runs for every authenticated websocket on the transport
    // heartbeat. Most characters are in ordinary maps; avoid serializing all
    // of those sessions behind the global activity registry mutex. A player
    // still carrying the durable map marker (including after a restart) takes
    // the original path below so stale admissions are returned safely.
    if !state.online_users.get(id).is_some_and(|p| p.0 == MAP) {
        return;
    }

    let now = AppState::now_ms();
    let mut reg = state.tam_ma.lock().await;
    sweep(state, &mut reg, now).await;
    if reg.membership.contains_key(id) {
        return;
    }
    // On restart the in-memory match is intentionally discarded; its durable
    // admission marker cannot leave a reconnecting player trapped in a map.
    let _ = queue_return(state, id, now, false).await;
}

/// Generic chat must enter the same role-aware channel as the dedicated UI.
pub(super) async fn chat(state: &Arc<AppState>, id: &str, text: &str) -> bool {
    let now = AppState::now_ms();
    let mut reg = state.tam_ma.lock().await;
    let Some(key) = reg.membership.get(id).cloned() else {
        // A stale/restoring admission must not briefly enable a bypass through
        // ordinary world chat before the return warp completes.
        return state.online_users.get(id).is_some_and(|p| p.0 == MAP);
    };
    let Some(game) = reg.games.get_mut(&key) else {
        return false;
    };
    let result = game.apply(state, id, "tamma.noi", &json!({"text":text}), now);
    if result["ok"] != true {
        game.send(id, &json!({"op":"err","msg":result["why"]}));
    }
    true
}

/// All recipients share one ordinary-world baseline. Ghosts keep their local
/// character to finish tasks but are removed from every remote-world roster.
pub(super) fn visible_in_world(room: &MapRoom, p: &OnlinePlayer) -> bool {
    room.map_id != MAP
        || !room
            .social_runtime
            .get("tamma")
            .and_then(|v| v["dead"].as_array())
            .is_some_and(|dead| dead.iter().any(|id| id.as_str() == Some(p.id.as_str())))
}

#[path = "social_tam_ma_advanced.rs"]
mod advanced;
pub(super) use advanced::{cut_tiles, transport_locked, world_player};

#[path = "social_tam_ma_environment.rs"]
mod environment;
pub(super) use environment::visible_to;

#[cfg(test)]
#[path = "social_tam_ma_tests.rs"]
mod tests;
