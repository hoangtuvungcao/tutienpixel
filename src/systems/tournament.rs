//! Đại Hội Tu Tiên: public schedule, brackets and authoritative match results.
//! Source: Tournament/DaiHoiUI in public game.d72f502f81ee.js.
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{add_bag_item, add_stones, push_player_state, send_to_player};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
const VN: i64 = 7 * HOUR;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TournamentRegistry {
    #[serde(default)]
    current: Option<Session>,
    #[serde(default)]
    previous: Option<Session>,
    #[serde(default)]
    rewards: Vec<Reward>,
    #[serde(default)]
    spectators: HashMap<String, String>,
    #[serde(default)]
    warps: HashMap<String, Value>,
}

impl TournamentRegistry {
    /// The caller holds the tournament mutex until the account removal has
    /// committed, so neither rollover nor a match result can queue a reward
    /// for a participant after the account disappears.
    pub(crate) fn blocks_account_deletion(&self, user_id: &str) -> bool {
        self.rewards.iter().any(|reward| reward.player == user_id)
            || self
                .current
                .iter()
                .chain(self.previous.iter())
                .any(|session| {
                    session.brackets.values().any(|bracket| {
                        bracket.entrants.iter().any(|entrant| {
                            entrant.id == user_id
                                && !matches!(entrant.status.as_str(), "BI_LOAI" | "VO_DICH")
                        })
                    })
                })
    }

    #[cfg(test)]
    pub fn load(state: &AppState) -> anyhow::Result<Self> {
        Ok(state
            .runtime_document("tournaments")
            .map(serde_json::from_value)
            .transpose()?
            .unwrap_or_default())
    }

    fn persist(&self, state: &AppState) -> anyhow::Result<()> {
        state.save_runtime_document("tournaments", &serde_json::to_value(self)?)
    }
    fn ensure(&mut self, now: i64) {
        let next = schedule(now);
        if self
            .current
            .as_ref()
            .is_some_and(|s| s.schedule.id == next.id)
        {
            return;
        }
        if let Some(mut old) = self.current.take() {
            for (bracket, b) in &mut old.brackets {
                let entrants = b.entrants.iter().filter(|e| !e.reserve).count();
                for e in &mut b.entrants {
                    if !matches!(e.status.as_str(), "BI_LOAI" | "VO_DICH") {
                        e.status = "BI_LOAI".into();
                        queue_reward(
                            &mut self.rewards,
                            &old.schedule,
                            bracket,
                            e,
                            false,
                            entrants,
                        );
                    }
                }
                b.done = true;
            }
            self.previous = Some(old);
        }
        for (id, _) in self.spectators.drain() {
            self.warps.insert(id, warp("tan_vien", 1, 8.0, 26.0));
        }
        self.current = Some(Session {
            schedule: next,
            brackets: BTreeMap::from([
                ("luyen_khi".into(), Bracket::default()),
                ("truc_co".into(), Bracket::default()),
            ]),
        });
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Schedule {
    id: String,
    slot: usize,
    opens: i64,
    lobby: i64,
    begins: i64,
    ends: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Session {
    schedule: Schedule,
    brackets: BTreeMap<String, Bracket>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Bracket {
    entrants: Vec<Entrant>,
    rounds: Vec<Vec<Match>>,
    next_round: i64,
    done: bool,
    champion: Option<String>,
    #[serde(default)]
    teams: BTreeMap<String, Vec<String>>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entrant {
    id: String,
    name: String,
    realm: String,
    status: String,
    wins: u32,
    rank: u32,
    participated: bool,
    #[serde(default)]
    cl: f64,
    #[serde(default)]
    bac: u32,
    #[serde(default)]
    reserve: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Match {
    id: String,
    round: u32,
    a: String,
    b: Option<String>,
    status: String,
    winner: Option<String>,
    loser: Option<String>,
    why: String,
    enter_by: i64,
    starts: i64,
    ends: i64,
    damage: HashMap<String, f64>,
    missing: HashMap<String, i64>,
    khu: u32,
    #[serde(skip)]
    health: HashMap<String, f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Reward {
    receipt: String,
    player: String,
    bracket: String,
    wins: u32,
    champion: bool,
    rank: u32,
    participated: bool,
    day: i64,
    #[serde(default)]
    team_mode: bool,
    #[serde(default)]
    ranking_wins: u32,
    #[serde(default)]
    ranking_entrants: usize,
    #[serde(default)]
    ranking_at: i64,
}

fn schedule(now: i64) -> Schedule {
    let local_day = (now + VN).div_euclid(DAY);
    for offset in 0..=2 {
        let day = local_day + offset;
        let weekday = (day + 4).rem_euclid(7);
        for (slot, hour) in [9, 13, 17, 20].into_iter().enumerate() {
            if hour == 20 && [2, 4, 6].contains(&weekday) {
                continue;
            }
            let begins = day * DAY + hour * HOUR + 16 * 60_000 - VN;
            if now < begins + 1_800_000 {
                return Schedule {
                    id: format!("dai_hoi:{begins}"),
                    slot,
                    opens: begins - 960_000,
                    lobby: begins - 60_000,
                    begins,
                    ends: begins + 1_800_000,
                };
            }
        }
    }
    unreachable!("the public daily schedule always contains a slot")
}

fn phase(s: &Schedule, now: i64) -> &'static str {
    if now < s.opens {
        "CHUA_MO"
    } else if now < s.lobby {
        "DANG_KY"
    } else if now < s.begins {
        "PHONG_CHO"
    } else {
        "DANG_DAU"
    }
}

fn team_slot(s: &Schedule) -> bool {
    s.slot == 2 && [0, 6].contains(&((s.begins + VN).div_euclid(DAY) + 4).rem_euclid(7))
}

fn eligible(realm: &str, s: &Schedule) -> Result<&'static str, String> {
    if let Some(tier) = realm
        .strip_prefix("luyen_khi_")
        .and_then(|s| s.parse::<u32>().ok())
    {
        return if (7..=13).contains(&tier) {
            Ok("luyen_khi")
        } else {
            Err("Đại Hội dành cho Luyện Khí tầng 7 đến tầng 13.".into())
        };
    }
    if realm.starts_with("truc_co_")
        || realm == "gia_dan"
        || realm
            .strip_prefix("ket_dan_")
            .is_some_and(|n| n.parse::<u32>().is_ok())
    {
        if s.slot == 0 || (s.slot == 2 && !team_slot(s)) {
            return Err("Bảng Trúc Cơ chỉ mở kỳ 13:16, 20:16 và 17:16 cuối tuần.".into());
        }
        return Ok("truc_co");
    }
    Err("Chưa đủ tư cách dự Đại Hội: cần Luyện Khí tầng 7 đến tầng 13 hoặc Trúc Cơ.".into())
}

fn queue_reward(
    rewards: &mut Vec<Reward>,
    s: &Schedule,
    bracket: &str,
    e: &Entrant,
    champion: bool,
    entrants: usize,
) {
    let receipt = format!("{}:{bracket}:{}", s.id, e.id);
    if rewards.iter().any(|r| r.receipt == receipt) {
        return;
    }
    rewards.push(Reward {
        receipt,
        player: e.id.clone(),
        bracket: bracket.into(),
        wins: 0,
        champion,
        rank: e.rank,
        participated: e.participated,
        day: (s.begins + VN).div_euclid(DAY),
        team_mode: bracket == "truc_co" && team_slot(s),
        ranking_wins: e.wins,
        ranking_entrants: entrants,
        ranking_at: s.begins,
    });
}

// Tournament.chiaDoi: stratify by combat strength, then improve the strongest/weakest
// team with pair swaps. Combat strength uses the public TamLo.chienLuc export.
fn split_teams(entrants: &[Entrant]) -> (Vec<Vec<String>>, Vec<String>) {
    let count = entrants.len() / 3;
    if count == 0 {
        return (Vec::new(), entrants.iter().map(|e| e.id.clone()).collect());
    }
    let used = &entrants[..count * 3];
    let positive: Vec<_> = used
        .iter()
        .filter(|e| e.cl > 0.0 && e.cl.is_finite())
        .collect();
    let mean = if positive.is_empty() {
        1.0
    } else {
        positive.iter().map(|e| e.cl).sum::<f64>() / positive.len() as f64
    };
    let min_bac = used
        .iter()
        .map(|e| e.bac)
        .filter(|n| *n > 0)
        .min()
        .unwrap_or(0);
    let score: HashMap<_, _> = used
        .iter()
        .map(|e| {
            (
                e.id.clone(),
                (if e.cl > 0.0 && e.cl.is_finite() {
                    e.cl
                } else {
                    mean
                }) / mean
                    + 0.5 * e.bac.saturating_sub(min_bac) as f64,
            )
        })
        .collect();
    let mut ids: Vec<_> = used.iter().map(|e| e.id.clone()).collect();
    ids.shuffle(&mut rand::thread_rng());
    ids.sort_by(|a, b| score[b].total_cmp(&score[a]));
    let mut teams = vec![Vec::new(); count];
    for band in ids.chunks(count) {
        let mut band = band.to_vec();
        band.shuffle(&mut rand::thread_rng());
        for (i, id) in band.into_iter().enumerate() {
            teams[i].push(id);
        }
    }
    let mut totals: Vec<f64> = teams
        .iter()
        .map(|team| team.iter().map(|id| score[id]).sum())
        .collect();
    for _ in 0..count * 3 * 8 {
        let high = (0..count)
            .max_by(|a, b| totals[*a].total_cmp(&totals[*b]))
            .unwrap();
        let low = (0..count)
            .min_by(|a, b| totals[*a].total_cmp(&totals[*b]))
            .unwrap();
        if totals[high] - totals[low] <= 0.05 {
            break;
        }
        let mut swapped = balance_swap(&mut teams, &mut totals, &score, high, low);
        if !swapped {
            for other in 0..count {
                if other != high && other != low {
                    swapped = balance_swap(&mut teams, &mut totals, &score, high, other)
                        || balance_swap(&mut teams, &mut totals, &score, other, low);
                    if swapped {
                        break;
                    }
                }
            }
        }
        if !swapped {
            break;
        }
    }
    teams.shuffle(&mut rand::thread_rng());
    (
        teams,
        entrants[count * 3..].iter().map(|e| e.id.clone()).collect(),
    )
}

fn balance_swap(
    teams: &mut [Vec<String>],
    totals: &mut [f64],
    score: &HashMap<String, f64>,
    high: usize,
    low: usize,
) -> bool {
    let gap = totals[high] - totals[low];
    let mut best = gap - 1e-9;
    let mut swap = None;
    for i in 0..3 {
        for j in 0..3 {
            let delta = score[&teams[high][i]] - score[&teams[low][j]];
            let next = (gap - 2.0 * delta).abs();
            if delta > 0.0 && next < best {
                best = next;
                swap = Some((i, j, delta));
            }
        }
    }
    if let Some((i, j, delta)) = swap {
        let old = teams[high][i].clone();
        teams[high][i] = teams[low][j].clone();
        teams[low][j] = old;
        totals[high] -= delta;
        totals[low] += delta;
        true
    } else {
        false
    }
}

fn unit_members(b: &Bracket, id: &str) -> Vec<String> {
    b.teams.get(id).cloned().unwrap_or_else(|| vec![id.into()])
}
fn unit_for<'a>(b: &'a Bracket, id: &'a str) -> &'a str {
    b.teams
        .iter()
        .find(|(_, members)| members.iter().any(|m| m == id))
        .map(|(key, _)| key.as_str())
        .unwrap_or(id)
}
fn unit_name(b: &Bracket, id: &str) -> String {
    if let Some(members) = b.teams.get(id) {
        members
            .iter()
            .filter_map(|id| {
                b.entrants
                    .iter()
                    .find(|e| &e.id == id)
                    .map(|e| e.name.as_str())
            })
            .collect::<Vec<_>>()
            .join(" · ")
    } else {
        b.entrants
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.name.clone())
            .unwrap_or_default()
    }
}

fn new_round(
    ids: &[String],
    round: u32,
    prefix: &str,
    now: i64,
    khu_counter: &mut u32,
) -> Vec<Match> {
    if ids.is_empty() {
        return Vec::new();
    }
    let size = ids.len().next_power_of_two();
    let byes = size - ids.len();
    let count = (size / 2).max(1);
    let mut cursor = 0;
    let mut matches = Vec::new();
    for index in 0..count {
        let Some(a) = ids.get(cursor).cloned() else {
            break;
        };
        cursor += 1;
        let b = if index < byes || ids.len() == 1 {
            None
        } else {
            let b = ids.get(cursor).cloned();
            cursor += 1;
            b
        };
        *khu_counter = khu_counter.saturating_add(1);
        matches.push(Match {
            id: format!("{prefix}:v{round}:t{}", index + 1),
            round,
            a: a.clone(),
            status: if b.is_none() { "XONG" } else { "CHO_VAO" }.into(),
            winner: b.is_none().then_some(a),
            loser: None,
            why: if b.is_none() { "MIEN_DAU" } else { "" }.into(),
            b,
            enter_by: now + 60_000,
            starts: 0,
            ends: 0,
            damage: HashMap::new(),
            missing: HashMap::new(),
            khu: *khu_counter,
            health: HashMap::new(),
        });
    }
    matches
}

fn warp(map: &str, khu: u32, tx: f64, ty: f64) -> Value {
    json!({"map":map,"khu":khu,"tx":tx,"ty":ty})
}

fn matches_player(b: &Bracket, m: &Match, id: &str) -> bool {
    let unit = unit_for(b, id);
    m.a == unit || m.b.as_deref() == Some(unit)
}

fn packet(reg: &TournamentRegistry, id: &str, now: i64, why: &str, map: &str) -> Value {
    let s = reg.current.as_ref().unwrap();
    let own = s
        .brackets
        .iter()
        .find_map(|(key, b)| b.entrants.iter().find(|e| e.id == id).map(|e| (key, b, e)));
    let current_match =
        own.and_then(|(_, b, _)| b.rounds.last()?.iter().find(|m| matches_player(b, m, id)));
    let opponent = current_match.and_then(|m| {
        if own.is_some_and(|(_, b, _)| m.a == unit_for(b, id)) {
            m.b.as_ref()
        } else {
            Some(&m.a)
        }
    });
    let opponent_name = own.and_then(|(_, b, _)| opponent.map(|other| unit_name(b, other)));
    let counts: serde_json::Map<String, Value> = s
        .brackets
        .iter()
        .map(|(key, b)| (key.clone(), json!(b.entrants.len())))
        .collect();
    let champions: serde_json::Map<String, Value> = s
        .brackets
        .iter()
        .map(|(key, b)| {
            (
                key.clone(),
                json!(b.champion.as_deref().map(|id| unit_name(b, id))),
            )
        })
        .collect();
    let damage = |unit: &str, b: &Bracket, m: &Match| {
        unit_members(b, unit)
            .iter()
            .map(|id| m.damage.get(id).copied().unwrap_or(0.0))
            .sum::<f64>()
    };
    let team=own.filter(|(_,b,_)|!b.teams.is_empty()).and_then(|(_,b,_)|{
        let own_unit=unit_for(b,id);let own_members=b.teams.get(own_unit)?;
        let members=|ids:&[String]|ids.iter().filter_map(|id|b.entrants.iter().find(|e|&e.id==id).map(|e|json!({"id":e.id,"ten":e.name,"guc":current_match.is_some_and(|m|m.health.get(&e.id).is_some_and(|hp|*hp<=0.0))}))).collect::<Vec<_>>();
        Some(json!({"id":own_unit,"ten":unit_name(b,own_unit),"ben":current_match.map(|m|usize::from(m.a!=own_unit)),"minh":members(own_members),"dichTen":opponent_name,"dich":opponent.map(|id|members(&unit_members(b,id)))}))
    });
    let spectator=reg.spectators.get(id).and_then(|match_id|s.brackets.iter().find_map(|(key,b)|b.rounds.iter().flatten().find(|m|&m.id==match_id).map(|m|{
        let side=|unit:&str|{let members=unit_members(b,unit);let hp=members.iter().map(|id|m.health.get(id).copied().unwrap_or(100.0)).sum::<f64>()/members.len().max(1) as f64;json!({"id":unit,"ten":unit_name(b,unit),"hp":hp,"sat":damage(unit,b,m)})};
        json!({"tran":m.id,"tt":m.status,"vong":m.round,"bang":if key=="truc_co"{"Trúc Cơ"}else{"Luyện Khí"},"demNguoc":if m.status=="DEM_NGUOC"{m.starts}else{0},"het":m.ends,"thang":m.winner,"a":side(&m.a),"b":side(m.b.as_deref().unwrap_or(""))})
    })));
    json!({"op":"daihoi","lich":{"id":s.schedule.id,"thuTu":s.schedule.slot,"giaiDoan":phase(&s.schedule,now),"moDangKyLuc":s.schedule.opens,"moPhongChoLuc":s.schedule.lobby,"batDauLuc":s.schedule.begins,"ketThucLuc":s.schedule.ends,"bayGio":now},
        "toiDa":256,"tangToiThieu":7,"tangToiDa":13,"soNguoi":s.brackets.values().map(|b|b.entrants.len()).sum::<usize>(),"soNguoiBang":counts,
        "daGhiDanh":own.is_some(),"trangThai":own.map(|(_,_,e)|e.status.as_str()),"bang":own.map(|(k,_,_)|k),"tenBang":own.map(|(k,_,_)|if k=="truc_co"{"Trúc Cơ"}else{"Luyện Khí"}),"thangMayVong":own.map(|(_,_,e)|e.wins).unwrap_or(0),"kyXong":own.is_some_and(|(_,b,_)|b.done),
        "vong":current_match.map(|m|m.round).unwrap_or(0),"dangDau":current_match.is_some_and(|m|matches!(m.status.as_str(),"DEM_NGUOC"|"DANG_DAU")),"doiThu":opponent_name,"tranVaoHan":current_match.filter(|m|m.status=="CHO_VAO").map(|m|m.enter_by).unwrap_or(0),"tranDemNguoc":current_match.filter(|m|m.status=="DEM_NGUOC").map(|m|m.starts).unwrap_or(0),"tranHet":current_match.filter(|m|m.status=="DANG_DAU").map(|m|m.ends).unwrap_or(0),"vongSauLuc":own.map(|(_,b,_)|b.next_round).unwrap_or(0),
        "satMinh":own.zip(current_match).map(|((_,b,_),m)|damage(unit_for(b,id),b,m)).unwrap_or(0.0),"satDoiThu":own.zip(current_match).and_then(|((_,b,_),m)|opponent.map(|id|damage(id,b,m))).unwrap_or(0.0),"doi":team,"duBi":own.is_some_and(|(_,_,e)|e.reserve),"xem":spectator,
        "trongDai":map.starts_with("dai_hoi_"),"voDich":champions.get("luyen_khi").cloned().unwrap_or(Value::Null),"voDichBang":champions,"nhanhDau":bracket_packet(s),"nhanhDauTruoc":reg.previous.as_ref().map(bracket_packet),"nhanhVer":s.schedule.id,"why":why})
}

fn bracket_packet(s: &Session) -> Value {
    let rows:serde_json::Map<String,Value>=s.brackets.iter().map(|(key,b)| {
        let name=|id:&str|unit_name(b,id);
        let people=if b.teams.is_empty(){b.entrants.iter().map(|e|json!({"id":e.id,"ten":e.name})).collect::<Vec<_>>()}else{b.teams.keys().map(|id|json!({"id":id,"ten":name(id),"tv":unit_members(b,id).iter().filter_map(|id|b.entrants.iter().find(|e|&e.id==id).map(|e|e.name.clone())).collect::<Vec<_>>().join(", ")})).collect::<Vec<_>>()};
        (key.clone(),json!({"ten":if key=="truc_co"{"Trúc Cơ"}else{"Luyện Khí"},"doi3":key=="truc_co"&&team_slot(&s.schedule),"daChia":!b.teams.is_empty(),"soNguoi":if b.teams.is_empty(){b.entrants.len()}else{b.teams.len()},"nguoi":people,"vong":b.rounds.len(),"xong":b.done,"voDich":b.champion.as_deref().map(name),"vongSauLuc":b.next_round,
            "cacVong":b.rounds.iter().map(|round|round.iter().map(|m|json!({"id":m.id,"ai":m.a,"bi":m.b,"a":name(&m.a),"b":m.b.as_deref().map(name),"thang":m.winner,"tt":m.status,"viSao":m.why,"xem":matches!(m.status.as_str(),"DEM_NGUOC"|"DANG_DAU")})).collect::<Vec<_>>()).collect::<Vec<_>>() }))
    }).collect();
    Value::Object(rows)
}

pub async fn handle(
    state: &Arc<AppState>,
    room: &Arc<RwLock<MapRoom>>,
    id: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let Some(player) = room.read().await.players.get(id).cloned() else {
        return json!({"op":"daihoi","why":"Nhân vật không còn trong phòng."});
    };
    let mut reg = state.tournament.lock().await;
    let before = reg.clone();
    reg.ensure(now);
    let mut why = String::new();
    match payload["act"].as_str().unwrap_or("xem") {
        "xem" | "nhanh" => {}
        "ghi_danh" => {
            let s = reg.current.as_mut().unwrap();
            if phase(&s.schedule, now) != "DANG_KY" {
                why = "Chưa mở sổ hoặc đã chốt ghi danh kỳ này.".into();
            } else if player.downed || player.hp <= 0.0 || player.duel_target_id.is_some() {
                why = "Không thể ghi danh khi gục ngã hoặc đang giao đấu.".into();
            } else if s
                .brackets
                .values()
                .any(|b| b.entrants.iter().any(|e| e.id == id))
            {
                why = "Đạo hữu đã ghi danh kỳ này.".into();
            } else {
                match eligible(
                    player.save["realm"].as_str().unwrap_or("pham_nhan"),
                    &s.schedule,
                ) {
                    Err(error) => why = error,
                    Ok(bracket) => {
                        let b = s.brackets.get_mut(bracket).unwrap();
                        if bracket == "luyen_khi"
                            && player.save["flags"]["dai_hoi_vo_dich_luyen_khi"]
                                .as_u64()
                                .unwrap_or(0)
                                >= 3
                        {
                            why="Đã vô địch bảng Luyện Khí ba lần; hãy nhường chỗ cho đạo hữu khác.".into();
                        } else if b.entrants.len() >= 256 {
                            why = "Bảng đấu đã đủ 256 đạo hữu.".into();
                        } else {
                            let realm = player.save["realm"].as_str().unwrap_or("");
                            let bac = state.game_data["REALMS"]
                                .as_array()
                                .and_then(|realms| realms.iter().position(|r| r["id"] == realm))
                                .unwrap_or(0) as u32;
                            let cl = ((2.0 * player.skill_power + player.atk.max(0.0))
                                * (player.hp_max + player.bp_max).max(1.0))
                            .sqrt()
                            .round()
                            .max(1.0);
                            b.entrants.push(Entrant {
                                id: id.into(),
                                name: player.name.clone(),
                                realm: realm.into(),
                                status: "GHI_DANH".into(),
                                wins: 0,
                                rank: 0,
                                participated: false,
                                cl,
                                bac,
                                reserve: false,
                            });
                        }
                    }
                }
            }
        }
        "huy" => {
            let s = reg.current.as_mut().unwrap();
            if phase(&s.schedule, now) != "DANG_KY" {
                why = "Đã chốt sổ, không thể rút tên kỳ này.".into();
            } else {
                for b in s.brackets.values_mut() {
                    b.entrants.retain(|e| e.id != id);
                }
            }
        }
        "roi" => {
            reg.spectators.remove(id);
            let mut s = reg.current.take().unwrap();
            for (bracket, b) in &mut s.brackets {
                let entrants = b.entrants.iter().filter(|e| !e.reserve).count();
                if let Some(e) = b.entrants.iter_mut().find(|e| e.id == id) {
                    if !matches!(e.status.as_str(), "BI_LOAI" | "VO_DICH") {
                        e.status = "BI_LOAI".into();
                        e.rank = 0;
                        queue_reward(&mut reg.rewards, &s.schedule, bracket, e, false, entrants);
                    }
                }
            }
            reg.current = Some(s);
            reg.warps.insert(id.into(), warp("tan_vien", 1, 8.0, 26.0));
        }
        "xem_tran" => {
            let s = reg.current.as_ref().unwrap();
            if player.downed
                || player.hp <= 0.0
                || player.duel_target_id.is_some()
                || s.brackets.values().any(|b| {
                    b.entrants
                        .iter()
                        .any(|e| e.id == id && !matches!(e.status.as_str(), "BI_LOAI" | "VO_DICH"))
                })
            {
                why =
                    "Đạo hữu chưa thể vào khán đài khi đang giao đấu hoặc chờ lượt Đại Hội.".into();
            } else if let Some((map, khu, match_id)) =
                payload["tran"].as_str().and_then(|match_id| {
                    s.brackets.values().find_map(|b| {
                        b.rounds
                            .iter()
                            .flatten()
                            .find(|m| {
                                m.id == match_id
                                    && matches!(m.status.as_str(), "DEM_NGUOC" | "DANG_DAU")
                            })
                            .map(|m| {
                                (
                                    if b.teams.is_empty() {
                                        "dai_hoi_dau"
                                    } else {
                                        "dai_hoi_doi"
                                    },
                                    m.khu,
                                    m.id.clone(),
                                )
                            })
                    })
                })
            {
                reg.spectators.insert(id.into(), match_id);
                reg.warps.insert(id.into(), warp(map, khu, 17.0, 18.0));
            } else {
                why = "Trận đã khép lại hoặc chưa mở khán đài.".into();
            }
        }
        "to_cao" => why = "Kỳ này không áp dụng phạt treo máy.".into(),
        _ => why = "Lệnh Đại Hội không hợp lệ.".into(),
    }
    let changed = serde_json::to_value(&*reg).ok() != serde_json::to_value(&before).ok();
    if let Err(error) = if changed { reg.persist(state) } else { Ok(()) } {
        *reg = before;
        reg.ensure(now);
        why = format!("Không thể lưu sổ Đại Hội: {error}");
    }
    packet(&reg, id, now, &why, &player.map_id)
}

pub async fn tick(state: &Arc<AppState>, now: i64) {
    let room_arcs: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    let mut players = HashMap::new();
    for room in &room_arcs {
        for (id, p) in &room.read().await.players {
            players.insert(id.clone(), p.clone());
        }
    }
    let reg_snapshot = {
        let mut reg = state.tournament.lock().await;
        let before = reg.clone();
        reg.ensure(now);
        let mut session = reg.current.take().unwrap();
        let mut khu_counter = 100;
        for b in session.brackets.values() {
            for m in b.rounds.iter().flatten() {
                khu_counter = khu_counter.max(m.khu);
            }
        }
        let TournamentRegistry { warps, rewards, .. } = &mut *reg;
        for (bracket, b) in &mut session.brackets {
            advance_bracket(
                b,
                bracket,
                &session.schedule,
                &players,
                warps,
                rewards,
                now,
                &mut khu_counter,
            );
        }
        let finished: Vec<_> = reg
            .spectators
            .iter()
            .filter(|(_, match_id)| {
                !session.brackets.values().any(|b| {
                    b.rounds
                        .iter()
                        .flatten()
                        .any(|m| &m.id == *match_id && m.status != "XONG")
                })
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in finished {
            reg.spectators.remove(&id);
            reg.warps.insert(id, warp("dai_hoi_cho", 1, 18.0, 18.0));
        }
        reg.current = Some(session);
        recover_warps(&mut reg, &players, now);
        let changed = serde_json::to_value(&*reg).ok() != serde_json::to_value(&before).ok();
        if let Err(error) = if changed { reg.persist(state) } else { Ok(()) } {
            tracing::error!(%error,"Cannot persist tournament tick");
            *reg = before;
            return;
        }
        reg.clone()
    };
    for room in room_arcs {
        let mut room = room.write().await;
        for (id, p) in &mut room.players {
            sync_combat(&reg_snapshot, p, now);
            if p.map_id.starts_with("dai_hoi_")
                || reg_snapshot
                    .current
                    .as_ref()
                    .unwrap()
                    .brackets
                    .values()
                    .any(|b| b.entrants.iter().any(|e| &e.id == id))
            {
                if now
                    - p.skill_ready_at
                        .get("_tournament_packet")
                        .copied()
                        .unwrap_or(0)
                    >= 500
                {
                    p.skill_ready_at.insert("_tournament_packet".into(), now);
                    send_to_player(p, &packet(&reg_snapshot, id, now, "", &p.map_id));
                }
            }
        }
    }
    settle_rewards(state).await;
}

pub fn record_damage(room: &mut MapRoom, attacker: &str, target: &str, damage: f64, now: i64) {
    if !damage.is_finite() || damage <= 0.0 {
        return;
    }
    let allowed = room
        .players
        .get(attacker)
        .zip(room.players.get(target))
        .is_some_and(|(a, b)| can_attack(a, b, now) == Some(true));
    if allowed {
        if let Some(p) = room.players.get_mut(attacker) {
            let previous = p.save["svTournament"]["damage"].as_f64().unwrap_or(0.0);
            p.save["svTournament"]["damage"] = json!((previous + damage).min(1e18));
        }
    }
}
pub async fn pending_warp(state: &AppState, id: &str) -> Option<Value> {
    state.tournament.lock().await.warps.get(id).cloned()
}

/// Consume only after the transport has durably saved the destination account.
/// Compare the full intent so acknowledging an old frame cannot erase a newer
/// match assignment or a result/withdrawal exit queued in the meantime.
pub async fn ack_warp(state: &AppState, id: &str, expected: &Value) -> bool {
    let mut reg = state.tournament.lock().await;
    if reg.warps.get(id) != Some(expected) {
        return false;
    }
    let warp = reg.warps.remove(id).unwrap();
    if let Err(error) = reg.persist(state) {
        reg.warps.insert(id.into(), warp);
        tracing::error!(%error,"Cannot acknowledge tournament warp");
        return false;
    }
    true
}

fn same_destination(p: &OnlinePlayer, w: &Value) -> bool {
    w["map"].as_str() == Some(p.map_id.as_str()) && w["khu"].as_u64() == Some(p.khu as u64)
}

fn match_warp(reg: &TournamentRegistry, id: &str) -> Option<Value> {
    let session = reg.current.as_ref()?;
    for b in session.brackets.values() {
        let spectator = reg.spectators.get(id);
        let entrant = b
            .entrants
            .iter()
            .find(|e| e.id == id && e.status != "BI_LOAI");
        for m in b.rounds.last().into_iter().flatten() {
            let watching = spectator.is_some_and(|wanted| wanted == &m.id)
                && matches!(m.status.as_str(), "DEM_NGUOC" | "DANG_DAU");
            let fighting = entrant.is_some()
                && matches_player(b, m, id)
                && m.b.is_some()
                && matches!(m.status.as_str(), "CHO_VAO" | "DEM_NGUOC" | "DANG_DAU");
            if !watching && !fighting {
                continue;
            }
            let map = if b.teams.is_empty() {
                "dai_hoi_dau"
            } else {
                "dai_hoi_doi"
            };
            if watching {
                return Some(warp(map, m.khu, 17.0, 18.0));
            }
            let side = usize::from(unit_for(b, id) != m.a);
            let index = unit_members(b, unit_for(b, id))
                .iter()
                .position(|member| member == id)
                .unwrap_or(0);
            let (tx, ty) = if b.teams.is_empty() {
                (if side == 0 { 15.0 } else { 18.0 }, 12.0)
            } else {
                (
                    if side == 0 { 16.0 } else { 23.0 },
                    12.0 + index as f64 * 2.0,
                )
            };
            return Some(warp(map, m.khu, tx, ty));
        }
    }
    None
}

/// Active match ownership reconstructs a missing intent on the next tick;
/// finished private instances reconstruct an exit instead of stale re-entry.
fn recover_warps(reg: &mut TournamentRegistry, players: &HashMap<String, OnlinePlayer>, now: i64) {
    let private_map = |map: &str| matches!(map, "dai_hoi_dau" | "dai_hoi_doi");
    let keys = reg.warps.keys().cloned().collect::<Vec<_>>();
    for id in keys {
        if reg
            .warps
            .get(&id)
            .and_then(|w| w["map"].as_str())
            .is_some_and(private_map)
        {
            if let Some(expected) = match_warp(reg, &id) {
                reg.warps.insert(id, expected);
            } else {
                reg.warps.remove(&id);
            }
        }
    }
    let return_to = if reg
        .current
        .as_ref()
        .is_some_and(|s| now >= s.schedule.lobby && now < s.schedule.ends)
    {
        warp("dai_hoi_cho", 1, 18.0, 18.0)
    } else {
        warp("tan_vien", 1, 8.0, 26.0)
    };
    for (id, p) in players {
        if let Some(expected) = match_warp(reg, id) {
            if !same_destination(p, &expected) {
                reg.warps.insert(id.clone(), expected);
            } else if reg.warps.get(id).is_some_and(|w| !same_destination(p, w)) {
                // A live new match supersedes any older result/lobby intent.
                reg.warps.remove(id);
            }
        } else if private_map(&p.map_id) {
            reg.warps
                .entry(id.clone())
                .or_insert_with(|| return_to.clone());
        } else if !p.map_id.starts_with("dai_hoi_")
            && reg.warps.get(id).is_some_and(|w| w["map"] == "dai_hoi_cho")
        {
            let waiting = reg.current.as_ref().is_some_and(|s| {
                s.brackets.values().any(|b| {
                    b.entrants
                        .iter()
                        .any(|e| e.id == *id && !matches!(e.status.as_str(), "BI_LOAI" | "VO_DICH"))
                })
            });
            if !waiting {
                reg.warps.remove(id);
            }
        }
    }
}
pub fn active(player: &OnlinePlayer) -> bool {
    player.skill_ready_at.contains_key("_tournament") || player.skill_ready_at.contains_key("_tournament_spectator")
}
pub fn is_spectator(player: &OnlinePlayer) -> bool {
    player.skill_ready_at.contains_key("_tournament_spectator")
        || (player.save["svActivity"]["active"] == true && player.save["svActivity"]["spectator"] == true)
}

pub fn can_attack(a: &OnlinePlayer, b: &OnlinePlayer, now: i64) -> Option<bool> {
    if !active(a) && !active(b) {
        return None;
    }
    Some(
        active(a)
            && active(b)
            && !is_spectator(a)
            && !is_spectator(b)
            && matches!(a.map_id.as_str(), "dai_hoi_dau" | "dai_hoi_doi")
            && a.map_id == b.map_id
            && a.khu == b.khu
            && a.save["svTournament"]["match"]
                .as_str()
                .is_some_and(|id| b.save["svTournament"]["match"] == id)
            && a.save["svTournament"]["enemies"]
                .as_array()
                .is_some_and(|ids| ids.iter().any(|id| id == &b.id))
            && b.save["svTournament"]["enemies"]
                .as_array()
                .is_some_and(|ids| ids.iter().any(|id| id == &a.id))
            && now
                >= a.save["svTournament"]["starts"]
                    .as_i64()
                    .unwrap_or(i64::MAX)
            && now < a.save["svTournament"]["ends"].as_i64().unwrap_or(0),
    )
}

#[allow(clippy::too_many_arguments)]
fn advance_bracket(
    b: &mut Bracket,
    bracket: &str,
    s: &Schedule,
    players: &HashMap<String, OnlinePlayer>,
    warps: &mut HashMap<String, Value>,
    rewards: &mut Vec<Reward>,
    now: i64,
    khu_counter: &mut u32,
) {
    if b.done {
        return;
    }
    let entrants = b.entrants.iter().filter(|e| !e.reserve).count();
    if now >= s.lobby && now < s.begins {
        for e in &mut b.entrants {
            if e.status == "GHI_DANH" {
                e.status = "CHO".into();
            }
            if e.status == "CHO"
                && players
                    .get(&e.id)
                    .is_some_and(|p| p.map_id != "dai_hoi_cho")
            {
                warps
                    .entry(e.id.clone())
                    .or_insert_with(|| warp("dai_hoi_cho", 1, 18.0, 18.0));
            }
        }
        return;
    }
    if now < s.begins {
        return;
    }
    if b.rounds.is_empty() {
        let mut ids: Vec<_> = b
            .entrants
            .iter()
            .filter(|e| e.status != "BI_LOAI")
            .map(|e| e.id.clone())
            .collect();
        let team_mode = bracket == "truc_co" && team_slot(s);
        if ids.len() < if team_mode { 6 } else { 2 } {
            b.done = true;
            for e in &mut b.entrants {
                e.status = "BI_LOAI".into();
                queue_reward(rewards, s, bracket, e, false, entrants);
            }
            return;
        }
        if team_mode {
            let eligible: Vec<_> = b
                .entrants
                .iter()
                .filter(|e| e.status != "BI_LOAI")
                .cloned()
                .collect();
            let (teams, reserves) = split_teams(&eligible);
            for (i, members) in teams.into_iter().enumerate() {
                b.teams.insert(format!("doi_{}", i + 1), members);
            }
            for id in reserves {
                if let Some(e) = b.entrants.iter_mut().find(|e| e.id == id) {
                    e.reserve = true;
                    e.status = "BI_LOAI".into();
                    queue_reward(rewards, s, bracket, e, false, entrants);
                }
            }
            ids = b.teams.keys().cloned().collect();
        } else {
            ids.shuffle(&mut rand::thread_rng());
        }
        b.rounds.push(new_round(
            &ids,
            1,
            &format!("{}:{bracket}", s.id),
            now,
            khu_counter,
        ));
    }
    let team_lookup = b.teams.clone();
    let members = |unit: &str| {
        team_lookup
            .get(unit)
            .cloned()
            .unwrap_or_else(|| vec![unit.into()])
    };
    let map = if team_lookup.is_empty() {
        "dai_hoi_dau"
    } else {
        "dai_hoi_doi"
    };
    let round_len = b.rounds.last().unwrap().len();
    for m in b.rounds.last_mut().unwrap() {
        if m.status == "XONG" {
            continue;
        }
        let Some(other) = m.b.clone() else {
            continue;
        };
        let units = [m.a.clone(), other.clone()];
        let sides = [members(&units[0]), members(&units[1])];
        let match_khu = m.khu;
        let present = |id: &str| {
            players
                .get(id)
                .filter(|p| p.map_id == map && p.khu == match_khu)
        };
        let withdrawn: Vec<_> = b
            .entrants
            .iter()
            .filter(|e| e.status == "BI_LOAI")
            .map(|e| e.id.clone())
            .collect();
        let withdrew = |id: &str| withdrawn.iter().any(|e| e == id);
        let mut result: Option<(Option<String>, String)> = None;
        let withdrew_side = [
            sides[0].iter().all(|id| withdrew(id)),
            sides[1].iter().all(|id| withdrew(id)),
        ];
        if withdrew_side[0] || withdrew_side[1] {
            let winner = match withdrew_side {
                [true, false] => Some(units[1].clone()),
                [false, true] => Some(units[0].clone()),
                _ => None,
            };
            result = Some((winner, "RUT_TEN".into()));
        }
        for (side, ids) in sides.iter().enumerate() {
            for (index, id) in ids.iter().enumerate() {
                if let Some(p) = present(id) {
                    m.health.insert(
                        id.clone(),
                        if p.downed {
                            0.0
                        } else {
                            (p.hp / p.hp_max.max(1.0) * 100.0).clamp(0.0, 100.0)
                        },
                    );
                    if let Some(e) = b.entrants.iter_mut().find(|e| &e.id == id) {
                        e.participated = true;
                    }
                    if p.save["svTournament"]["match"] == m.id {
                        if let Some(damage) = p.save["svTournament"]["damage"]
                            .as_f64()
                            .filter(|n| n.is_finite() && *n >= 0.0)
                        {
                            m.damage.insert(id.clone(), damage);
                        }
                    }
                } else if players.contains_key(id) && !withdrew(id) {
                    let (tx, ty) = if team_lookup.is_empty() {
                        (if side == 0 { 15.0 } else { 18.0 }, 12.0)
                    } else {
                        (
                            if side == 0 { 16.0 } else { 23.0 },
                            12.0 + index as f64 * 2.0,
                        )
                    };
                    warps
                        .entry(id.clone())
                        .or_insert_with(|| warp(map, m.khu, tx, ty));
                }
            }
        }
        if m.status == "CHO_VAO" && result.is_none() {
            let entered = [
                sides[0]
                    .iter()
                    .any(|id| present(id).is_some() && !withdrew(id)),
                sides[1]
                    .iter()
                    .any(|id| present(id).is_some() && !withdrew(id)),
            ];
            let all_entered = sides
                .iter()
                .flatten()
                .all(|id| present(id).is_some() || withdrew(id));
            if entered[0] && entered[1] && (all_entered || now >= m.enter_by) {
                m.status = "DEM_NGUOC".into();
                m.starts = now + 3000;
                m.ends = m.starts + 90_000;
                for id in sides.iter().flatten() {
                    if let Some(e) = b.entrants.iter_mut().find(|e| &e.id == id) {
                        if e.status != "BI_LOAI" {
                            e.status = "DANG_DAU".into();
                        }
                    }
                }
            } else if now >= m.enter_by {
                let winner = match entered {
                    [true, false] => Some(units[0].clone()),
                    [false, true] => Some(units[1].clone()),
                    _ => None,
                };
                result = Some((winner, "KHONG_VAO".into()));
            }
        }
        if matches!(m.status.as_str(), "DEM_NGUOC" | "DANG_DAU")
            && now >= m.starts
            && result.is_none()
        {
            m.status = "DANG_DAU".into();
            let mut defeated = [false, false];
            for (index, ids) in sides.iter().enumerate() {
                defeated[index] = ids.iter().all(|id| {
                    if withdrew(id) {
                        return true;
                    }
                    if let Some(p) = present(id) {
                        m.missing.remove(id);
                        p.save["svTournament"]["match"] == m.id && (p.downed || p.hp <= 0.0)
                    } else {
                        let missing = *m.missing.entry(id.clone()).or_insert(now);
                        now - missing >= 20_000
                    }
                });
            }
            if defeated[0] || defeated[1] {
                let winner = match defeated {
                    [true, false] => Some(units[1].clone()),
                    [false, true] => Some(units[0].clone()),
                    _ => None,
                };
                result = Some((winner, "GUC_NGA_HOAC_ROI_DAI".into()));
            } else if now >= m.ends {
                let a: f64 = sides[0]
                    .iter()
                    .map(|id| m.damage.get(id).copied().unwrap_or(0.0))
                    .sum();
                let other: f64 = sides[1]
                    .iter()
                    .map(|id| m.damage.get(id).copied().unwrap_or(0.0))
                    .sum();
                result = Some((
                    if a > other {
                        Some(units[0].clone())
                    } else if other > a {
                        Some(units[1].clone())
                    } else {
                        None
                    },
                    if a == other {
                        "HOA_SAT_THUONG"
                    } else {
                        "HET_GIO"
                    }
                    .into(),
                ));
            }
        }
        if let Some((winner, why)) = result {
            m.status = "XONG".into();
            m.winner = winner.clone();
            m.why = why;
            m.loser = winner.as_ref().map(|w| {
                if w == &units[0] {
                    units[1].clone()
                } else {
                    units[0].clone()
                }
            });
            for (side, ids) in sides.iter().enumerate() {
                for id in ids {
                    if let Some(e) = b.entrants.iter_mut().find(|e| &e.id == id) {
                        if withdrew(id) {
                            continue;
                        }
                        if winner.as_ref() == Some(&units[side]) {
                            e.wins = e.wins.saturating_add(1);
                            e.status = "CHO".into();
                            let receipt = format!("{}:{}:win", m.id, e.id);
                            if !rewards.iter().any(|r| r.receipt == receipt) {
                                rewards.push(Reward {
                                    receipt,
                                    player: e.id.clone(),
                                    bracket: bracket.into(),
                                    wins: 1,
                                    champion: false,
                                    rank: 0,
                                    participated: e.participated,
                                    day: (s.begins + VN).div_euclid(DAY),
                                    team_mode: !team_lookup.is_empty(),
                                    ranking_wins: 1,
                                    ranking_entrants: entrants,
                                    ranking_at: s.begins,
                                });
                            }
                        } else {
                            e.status = "BI_LOAI".into();
                            e.rank = round_len as u32 + 1;
                            queue_reward(rewards, s, bracket, e, false, entrants);
                        }
                    }
                    warps.insert(id.clone(), warp("dai_hoi_cho", 1, 18.0, 18.0));
                }
            }
        }
    }
    if b.rounds.last().unwrap().iter().all(|m| m.status == "XONG") {
        let winners: Vec<_> = b
            .rounds
            .last()
            .unwrap()
            .iter()
            .filter_map(|m| m.winner.clone())
            .collect();
        if winners.len() <= 1 {
            b.done = true;
            b.champion = winners.first().cloned();
            b.next_round = 0;
            if let Some(id) = &b.champion {
                for member in members(id) {
                    if let Some(e) = b
                        .entrants
                        .iter_mut()
                        .find(|e| e.id == member && e.status != "BI_LOAI")
                    {
                        e.status = "VO_DICH".into();
                        e.rank = 1;
                        queue_reward(rewards, s, bracket, e, true, entrants);
                    }
                }
            }
        } else if b.next_round == 0 {
            b.next_round = now + 12_000;
        } else if now >= b.next_round {
            let round = b.rounds.len() as u32 + 1;
            b.rounds.push(new_round(
                &winners,
                round,
                &format!("{}:{bracket}", s.id),
                now,
                khu_counter,
            ));
            b.next_round = 0;
        }
    }
}

fn sync_combat(reg: &TournamentRegistry, p: &mut OnlinePlayer, now: i64) {
    let s = reg.current.as_ref().unwrap();
    if let Some((b, m)) = reg.spectators.get(&p.id).and_then(|id| {
        s.brackets.values().find_map(|b| {
            b.rounds
                .iter()
                .flatten()
                .find(|m| &m.id == id && m.status != "XONG")
                .map(|m| (b, m))
        })
    }) {
        if p.map_id
            == if b.teams.is_empty() {
                "dai_hoi_dau"
            } else {
                "dai_hoi_doi"
            }
            && p.khu == m.khu
        {
            p.skill_ready_at
                .insert("_tournament_spectator".into(), s.schedule.ends);
            p.duel_target_id = None;
            p.do_sat = false;
            p.do_sat_until_ms = 0;
            return;
        }
    }
    p.skill_ready_at.remove("_tournament_spectator");
    let own = s
        .brackets
        .values()
        .find_map(|b| b.entrants.iter().find(|e| e.id == p.id).map(|e| (b, e)));
    let m = own.and_then(|(b, e)| {
        b.rounds
            .last()?
            .iter()
            .find(|m| {
                e.status != "BI_LOAI"
                    && matches_player(b, m, &p.id)
                    && matches!(m.status.as_str(), "DEM_NGUOC" | "DANG_DAU")
            })
            .map(|m| (b, m))
    });
    if let Some((b, m)) = m.filter(|(b, m)| {
        p.map_id
            == if b.teams.is_empty() {
                "dai_hoi_dau"
            } else {
                "dai_hoi_doi"
            }
            && p.khu == m.khu
    }) {
        let unit = unit_for(b, &p.id);
        let enemy_unit = if m.a == unit {
            m.b.clone().unwrap_or_default()
        } else {
            m.a.clone()
        };
        let enemies = unit_members(b, &enemy_unit);
        let opponent = enemies.first().cloned().unwrap_or_default();
        if p.save["svTournament"]["match"] != m.id {
            p.save["svTournament"] = json!({"match":m.id,"starts":m.starts,"ends":m.ends,"opponent":opponent,"enemies":enemies,"team":usize::from(m.a!=unit),"damage":m.damage.get(&p.id).copied().unwrap_or(0.0)});
            p.hp = p.hp_max;
            p.mp = p.mp_max;
            p.sp = p.sp_max;
            p.bp = p.bp_max;
            p.downed = false;
            p.downed_until_ms = 0;
            p.meditating = false;
            p.fly = 0;
            p.invuln_until_ms = m.starts;
            p.skill_ready_at.retain(|key, _| key.starts_with('_'));
            send_to_player(
                p,
                &json!({"op":"duel","act":"start","id":opponent,"tournament":true,"endsAt":m.ends,"damage":0,"foeDamage":0}),
            );
        }
        p.duel_target_id = Some(opponent);
        p.skill_ready_at.insert("_tournament".into(), m.ends);
        p.skill_ready_at.insert("_duel".into(), m.ends);
    } else if active(p) || p.save["svTournament"].is_object() {
        if p.save["svTournament"].is_object() {
            send_to_player(
                p,
                &json!({"op":"duel","act":"end","tournament":true,"why":"Đã có kết quả trận Đại Hội."}),
            );
        }
        if p.save["svTournament"].is_object() {
            p.hp = p.hp_max;
            p.mp = p.mp_max;
            p.sp = p.sp_max;
            p.bp = p.bp_max;
            p.downed = false;
            p.downed_until_ms = 0;
            p.invuln_until_ms = now + 3000;
        }
        p.duel_target_id = None;
        p.skill_ready_at.remove("_tournament");
        p.skill_ready_at.remove("_duel");
        p.skill_ready_at.remove("_duel_damage");
        if let Some(save) = p.save.as_object_mut() {
            save.remove("svTournament");
        }
    }
    if let Some((_, e)) = own {
        if e.participated {
            if !p.save["flags"].is_object() {
                p.save["flags"] = json!({});
            }
            if p.save["flags"]["svDaiHoiParticipated"].as_str() != Some(s.schedule.id.as_str()) {
                p.save["flags"]["svDaiHoiParticipated"] = json!(s.schedule.id);
                p.save["flags"]["dai_hoi_ngay"] = json!((now + VN).div_euclid(DAY));
                if p.save["stage"].as_u64() == Some(21) && p.save["flags"]["dai_hoi_thang"] != true
                {
                    let count = p.save["flags"]["dai_hoi_tham_gia"]
                        .as_u64()
                        .unwrap_or(0)
                        .saturating_add(1)
                        .min(3);
                    p.save["flags"]["dai_hoi_tham_gia"] = json!(count);
                    if count >= 3 {
                        p.save["flags"]["dai_hoi_thang"] = json!(true);
                    }
                }
            }
        }
        if e.wins > 0 && p.save["stage"].as_u64() == Some(21) {
            p.save["flags"]["dai_hoi_thang"] = json!(true);
        }
    }
}

fn reward_items(reward: &Reward, already_daily: bool) -> Vec<Value> {
    let tc = reward.bracket == "truc_co";
    let mut stones = reward.wins as i64 * if tc { 100 } else { 50 };
    let gifts = if reward.team_mode {
        if reward.champion {
            vec![
                json!({"id":"linh_thach","n":1000}),
                json!({"id":"manh_yeu_dan_cap_3","n":2}),
                json!({"id":"luc_tinh_thach","n":7}),
                json!({"id":"yeu_dan_cap_1","n":1}),
                json!({"id":"linh_lang_tan_do","n":1,"khoa":true,"moiKy":true}),
            ]
        } else if reward.rank == 2 {
            vec![
                json!({"id":"linh_thach","n":500}),
                json!({"id":"manh_yeu_dan_cap_3","n":1}),
            ]
        } else if (3..=4).contains(&reward.rank) {
            vec![
                json!({"id":"linh_thach","n":200}),
                json!({"id":"phu_hoa","n":1}),
            ]
        } else {
            Vec::new()
        }
    } else if reward.champion {
        if tc {
            vec![
                json!({"id":"linh_thach","n":1000}),
                json!({"id":"yeu_dan_cap_4","n":1}),
                json!({"id":"luc_tinh_thach","n":20}),
                json!({"id":"yeu_dan_cap_1","n":3}),
                json!({"id":"linh_lang_tan_do","n":1,"khoa":true,"moiKy":true}),
            ]
        } else {
            vec![
                json!({"id":"linh_thach","n":500}),
                json!({"id":"yeu_dan_cap_3","n":1}),
                json!({"id":"truc_co_thao","n":2}),
                json!({"id":"dia_linh_qua","n":2}),
            ]
        }
    } else if reward.rank == 2 {
        vec![
            json!({"id":"linh_thach","n":if tc{400}else{200}}),
            json!({"id":if tc{"phu_loi_dong"}else{"phu_han_bang"},"n":if tc{2}else{3}}),
            json!({"id":"manh_yeu_dan_cap_3","n":1}),
        ]
    } else if (3..=4).contains(&reward.rank) {
        vec![
            json!({"id":"linh_thach","n":if tc{200}else{100}}),
            json!({"id":if tc{"phu_hoa"}else{"phu_toc_hanh"},"n":2}),
            json!({"id":"manh_yeu_dan_cap_3","n":1}),
        ]
    } else {
        Vec::new()
    };
    let mut out = Vec::new();
    for item in gifts {
        if already_daily && item["moiKy"] != true {
            continue;
        }
        if item["id"] == "linh_thach" {
            stones += item["n"].as_i64().unwrap_or(0);
        } else {
            out.push(item);
        }
    }
    if stones > 0 {
        out.insert(0, json!({"id":"linh_thach","n":stones}));
    }
    out
}

fn apply_reward(save: &mut Value, reward: &Reward) -> bool {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if save["flags"]["svDaiHoiRewards"]
        .as_object()
        .is_some_and(|r| r.contains_key(&reward.receipt))
    {
        return false;
    }
    let flag = if reward.champion {
        "dai_hoi_vo_dich_ngay"
    } else {
        "dai_hoi_top_ngay"
    };
    let already = save["flags"][flag].as_i64() == Some(reward.day);
    for item in reward_items(reward, already) {
        let id = item["id"].as_str().unwrap();
        let n = item["n"].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32;
        if id == "linh_thach" {
            add_stones(save, n as i64);
        } else {
            add_bag_item(save, id, n);
            if item["khoa"] == true {
                if !save["bound"].is_object() {
                    save["bound"] = json!({});
                }
                save["bound"][id] = json!(save["bound"][id]
                    .as_u64()
                    .unwrap_or(0)
                    .saturating_add(n as u64));
            }
        }
    }
    save["flags"]["dai_hoi_diem"] = json!(save["flags"]["dai_hoi_diem"]
        .as_u64()
        .unwrap_or(0)
        .saturating_add(reward.wins as u64));
    if reward.champion {
        save["flags"][flag] = json!(reward.day);
        if reward.bracket == "luyen_khi" {
            save["flags"]["dai_hoi_vo_dich_luyen_khi"] = json!(save["flags"]
                ["dai_hoi_vo_dich_luyen_khi"]
                .as_u64()
                .unwrap_or(0)
                .saturating_add(1));
        }
    } else if (2..=4).contains(&reward.rank) {
        save["flags"][flag] = json!(reward.day);
    }
    if reward.wins > 0 && save["stage"].as_u64() == Some(21) {
        save["flags"]["dai_hoi_thang"] = json!(true);
    }
    if reward.participated {
        save["flags"]["dai_hoi_ngay"] = json!(reward.day);
    }
    if reward.ranking_at > 0 {
        crate::systems::social_activities::record_ranking_tournament_result(
            save,
            &reward.receipt,
            &reward.bracket,
            if reward.rank == 0 {
                reward.wins
            } else {
                reward.ranking_wins
            },
            reward.rank,
            reward.champion,
            reward.team_mode,
            reward.ranking_entrants,
            reward.ranking_at,
        );
    }
    if !save["flags"]["svDaiHoiRewards"].is_object() {
        save["flags"]["svDaiHoiRewards"] = json!({});
    }
    save["flags"]["svDaiHoiRewards"][&reward.receipt] = json!(true);
    true
}

async fn settle_rewards(state: &Arc<AppState>) {
    let rewards = state.tournament.lock().await.rewards.clone();
    if rewards.is_empty() {
        return;
    }
    let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    let mut settled = Vec::new();
    for reward in rewards {
        let mut online = false;
        for room in &rooms {
            let mut room = room.write().await;
            if room
                .formation_disconnects
                .values()
                .any(|p| p.user_id == reward.player)
                || (room.social_runtime.contains_key("__combat_commit_pending")
                    && room.players.contains_key(&reward.player))
            {
                // A retained player or pending combat draft still owns a full
                // save and could overwrite an independent offline award.
                online = true;
                break;
            }
            if let Some(p) = room.players.get_mut(&reward.player) {
                online = true;
                let mut changed = false;
                match state.transact_player_state(p, |p| {
                    changed = apply_reward(&mut p.save, &reward);
                    (json!({"ok":true}), changed)
                }) {
                    Ok(_) => {
                        settled.push(reward.receipt.clone());
                        if changed {
                            push_player_state(p, "daihoi", None);
                        }
                    }
                    Err(error) => {
                        if error.published && changed {
                            push_player_state(p, "daihoi", None);
                        }
                        tracing::error!(%error,"Cannot persist tournament reward");
                    }
                }
                break;
            }
        }
        if !online {
            if state.active_sessions.contains_key(&reward.player)
                || state.online_users.contains_key(&reward.player)
            {
                continue;
            }
            match state.update_account_durable(&reward.player, |account| {
                if state.active_sessions.contains_key(&reward.player)
                    || state.online_users.contains_key(&reward.player)
                {
                    return Err(crate::state::AccountCommitError::Stale);
                }
                apply_reward(&mut account.save, &reward);
                Ok(())
            }) {
                Ok(()) => settled.push(reward.receipt.clone()),
                Err(error) => {
                    tracing::error!(?error, "Cannot persist offline tournament reward");
                }
            }
        }
    }
    if !settled.is_empty() {
        let mut reg = state.tournament.lock().await;
        let old = reg.rewards.clone();
        reg.rewards.retain(|r| !settled.contains(&r.receipt));
        if reg.persist(state).is_err() {
            reg.rewards = old;
        }
    }
}

pub fn exchange(state: &AppState, p: &mut OnlinePlayer, payload: &Value) -> Value {
    crate::systems::social_activities::commit_gameplay(state, p, "daihoi.doi", payload, |p| {
        exchange_player(state, p, payload)
    })
}

fn exchange_player(state: &AppState, p: &mut OnlinePlayer, payload: &Value) -> Value {
    let near = state
        .find_map_def(&p.map_id)
        .and_then(|m| m["props"].as_array().cloned())
        .is_some_and(|props| {
            props.iter().any(|npc| {
                npc["id"] == "chap_su_dai_hoi"
                    && ((npc["tx"].as_f64().unwrap_or(-1000.0) * 32.0 + 16.0) - p.x)
                        .hypot((npc["ty"].as_f64().unwrap_or(-1000.0) * 32.0 + 16.0) - p.y)
                        <= 80.0
            })
        });
    if !near || p.downed {
        return json!({"ok":false,"why":"Hãy đến gần Chấp Sự Đại Hội khi còn tỉnh táo."});
    }
    let Some(id) = payload["id"].as_str() else {
        return json!({"ok":false,"why":"Không có món ấy ở quầy."});
    };
    let Some(item) = state.world_data["Tournament"]["QUAY_DOI"]
        .as_array()
        .and_then(|a| a.iter().find(|item| item["id"] == id))
    else {
        return json!({"ok":false,"why":"Không có món ấy ở quầy."});
    };
    let n = payload["n"].as_u64().unwrap_or(1);
    if !(1..=99).contains(&n) {
        return json!({"ok":false,"why":"Số lượng không hợp lệ."});
    }
    let def = &state.game_data["ITEMS"][id];
    let qty = p.save["bag"][id].as_u64().unwrap_or(0);
    if def["slot"].as_str().is_some() {
        let equipped = p.save["equipment"]
            .as_object()
            .is_some_and(|slots| slots.values().any(|v| v == id));
        if n > 1 || qty > 0 || equipped {
            return json!({"ok":false,"why":"Trang bị chỉ đổi từng món và không đổi món đã có."});
        }
        if def["requireGender"]
            .as_str()
            .is_some_and(|g| p.appearance["gender"].as_str().unwrap_or("male") != g)
        {
            return json!({"ok":false,"why":"Trang bị không phù hợp giới tính."});
        }
    }
    let points = p.save["flags"]["dai_hoi_diem"].as_u64().unwrap_or(0);
    let price = item["gia"].as_u64().unwrap_or(u64::MAX).saturating_mul(n);
    if points < price || qty.saturating_add(n) > 9999 {
        return json!({"ok":false,"why":"Không đủ điểm Đại Hội hoặc túi đã đầy món này."});
    }
    if !p.save["flags"].is_object() {
        p.save["flags"] = json!({});
    }
    p.save["flags"]["dai_hoi_diem"] = json!(points - price);
    add_bag_item(&mut p.save, id, n as u32);
    if item["khoa"] == true {
        if !p.save["bound"].is_object() {
            p.save["bound"] = json!({});
        }
        p.save["bound"][id] = json!(p.save["bound"][id].as_u64().unwrap_or(0).saturating_add(n));
    }
    json!({"ok":true,"id":id,"n":n,"gia":price,"con":points-price,"diem":points-price})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ServerConfig;
    use crate::state::test_support;

    fn at(value: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(value)
            .unwrap()
            .timestamp_millis()
    }
    fn entrant(id: &str) -> Entrant {
        Entrant {
            id: id.into(),
            name: id.into(),
            realm: "luyen_khi_7".into(),
            status: "CHO".into(),
            wins: 0,
            rank: 0,
            participated: false,
            cl: 100.0,
            bac: 7,
            reserve: false,
        }
    }
    fn player(state: &Arc<AppState>, id: &str) -> OnlinePlayer {
        let mut p = test_support::player(state);
        p.id = id.into();
        p.user_id = id.into();
        p.name = id.into();
        p.save["realm"] = json!("luyen_khi_7");
        p.save["stones"] = json!(0);
        p.save["bag"] = json!({});
        p.save["stage"] = json!(21);
        p
    }
    fn registry(s: Schedule, b: Bracket) -> TournamentRegistry {
        TournamentRegistry {
            current: Some(Session {
                schedule: s,
                brackets: BTreeMap::from([("luyen_khi".into(), b)]),
            }),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn disconnected_entrant_and_pending_reward_block_deletion_until_settlement() {
        let state = test_support::state();
        let account = state.create_or_get_guest("delete-tournament", &Default::default());
        let time = at("2026-11-29T09:00:00+07:00");
        let s = schedule(time);
        let mut e = entrant(&account.user_id);
        e.status = "GHI_DANH".into();
        let b = Bracket {
            entrants: vec![e.clone()],
            ..Default::default()
        };
        *state.tournament.lock().await = registry(s.clone(), b);
        assert!(matches!(
            state.delete_verified_account_durable(&account),
            Err(crate::state::AccountCommitError::DeletionBlocked(_))
        ));
        assert!(state.accounts.contains_key(&account.user_id));
        {
            let mut reg = state.tournament.lock().await;
            reg.current
                .as_mut()
                .unwrap()
                .brackets
                .get_mut("luyen_khi")
                .unwrap()
                .entrants[0]
                .status = "BI_LOAI".into();
            e.status = "BI_LOAI".into();
            e.participated = true;
            queue_reward(&mut reg.rewards, &s, "luyen_khi", &e, false, 1);
            assert!(!reg.rewards.is_empty());
            reg.persist(&state).unwrap();
        }
        assert!(matches!(
            state.delete_verified_account_durable(&account),
            Err(crate::state::AccountCommitError::DeletionBlocked(_))
        ));
        // A durable queue survives a restart and still protects its recipient.
        let restarted = test_support::restart(&state);
        assert!(matches!(
            restarted.delete_verified_account_durable(&account),
            Err(crate::state::AccountCommitError::DeletionBlocked(_))
        ));
        settle_rewards(&restarted).await;
        assert!(restarted.tournament.lock().await.rewards.is_empty());
        assert!(
            restarted.accounts.get(&account.user_id).unwrap().save["flags"]["svDaiHoiRewards"]
                .as_object()
                .is_some_and(|receipts| !receipts.is_empty())
        );
        restarted.delete_verified_account_durable(&account).unwrap();
        assert!(!restarted.accounts.contains_key(&account.user_id));
    }

    #[tokio::test]
    async fn rewards_wait_for_admission_retained_disconnect_and_pending_combat_owners() {
        let state = test_support::state();
        let account = state.create_or_get_guest("tournament-save-owner", &Default::default());
        let p = player(&state, &account.user_id);
        state.accounts.get_mut(&account.user_id).unwrap().save = p.persisted_save();
        state.try_save_accounts().unwrap();
        let before = state.accounts.get(&account.user_id).unwrap().save.clone();
        {
            let mut reg = state.tournament.lock().await;
            reg.rewards.push(Reward {
                receipt: "save-owner-prize".into(),
                player: account.user_id.clone(),
                bracket: "luyen_khi".into(),
                wins: 1,
                champion: false,
                rank: 0,
                participated: true,
                day: 20_000,
                team_mode: false,
                ranking_wins: 0,
                ranking_entrants: 2,
                ranking_at: 0,
            });
            reg.persist(&state).unwrap();
        }
        state
            .active_sessions
            .insert(account.user_id.clone(), "admitting".into());
        settle_rewards(&state).await;
        assert_eq!(state.accounts.get(&account.user_id).unwrap().save, before);
        state.active_sessions.remove(&account.user_id);
        state
            .online_users
            .insert(account.user_id.clone(), ("tan_vien".into(), 1));
        settle_rewards(&state).await;
        assert_eq!(state.accounts.get(&account.user_id).unwrap().save, before);
        state.online_users.remove(&account.user_id);
        let room = state.get_or_create_room("tan_vien", 1);
        room.write()
            .await
            .formation_disconnects
            .insert(account.user_id.clone(), p);
        settle_rewards(&state).await;
        assert_eq!(state.accounts.get(&account.user_id).unwrap().save, before);
        {
            let mut room = room.write().await;
            let mut p = room.formation_disconnects.remove(&account.user_id).unwrap();
            state
                .transact_player_state(&mut p, |_| (json!({"ok":true}), true))
                .unwrap();
            room.players.insert(account.user_id.clone(), p);
            room.social_runtime
                .insert("__combat_commit_pending".into(), json!(true));
        }
        settle_rewards(&state).await;
        assert_eq!(state.accounts.get(&account.user_id).unwrap().save, before);
        assert_eq!(state.tournament.lock().await.rewards.len(), 1);
        room.write()
            .await
            .social_runtime
            .remove("__combat_commit_pending");
        settle_rewards(&state).await;
        assert!(state.tournament.lock().await.rewards.is_empty());
        let received = state.accounts.get(&account.user_id).unwrap().save.clone();
        assert_eq!(received["stones"], 50);
        assert_eq!(
            received["flags"]["svDaiHoiRewards"]["save-owner-prize"],
            true
        );
        assert_eq!(
            room.read().await.players[&account.user_id].persisted_save(),
            received
        );
        settle_rewards(&state).await;
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.accounts.get(&account.user_id).unwrap().save,
            received
        );
    }

    #[tokio::test]
    async fn reward_settlement_is_atomic_for_online_and_offline_accounts_and_replays_once() {
        let state = test_support::state();
        let ranking_at = at("2026-11-29T20:00:00+07:00");
        let online = state.create_or_get_guest("reward-online", &Default::default());
        let offline = state.create_or_get_guest("reward-offline", &Default::default());
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut p = player(&state, &online.user_id);
        p.tx = tx;
        for id in [&online.user_id, &offline.user_id] {
            let candidate = player(&state, id);
            state.accounts.get_mut(id).unwrap().save = candidate.persisted_save();
        }
        state.try_save_accounts().unwrap();
        let room = state.get_or_create_room("tan_vien", 1);
        room.write().await.players.insert(p.id.clone(), p);
        let rewards: Vec<_> = [&online.user_id, &offline.user_id]
            .into_iter()
            .enumerate()
            .map(|(i, id)| Reward {
                receipt: format!("atomic-tournament-{i}"),
                player: id.clone(),
                bracket: "truc_co".into(),
                wins: 2,
                champion: true,
                rank: 1,
                participated: true,
                day: 20_000,
                team_mode: false,
                ranking_wins: 2,
                ranking_entrants: 16,
                ranking_at,
            })
            .collect();
        state.tournament.lock().await.rewards = rewards.clone();
        test_support::fail_writes(&state, true);
        settle_rewards(&state).await;
        assert_eq!(room.read().await.players[&online.user_id].save["stones"], 0);
        assert_eq!(
            state.accounts.get(&offline.user_id).unwrap().save["stones"],
            0
        );
        assert_eq!(state.tournament.lock().await.rewards.len(), 2);
        for id in [&online.user_id, &offline.user_id] {
            assert!(state.accounts.get(id).unwrap().save["flags"]["svRankings"].is_null());
        }
        assert!(rx.try_recv().is_err());
        test_support::fail_writes(&state, false);
        test_support::fail_document(&state, "tournaments", true);
        settle_rewards(&state).await;
        let balances: Vec<_> = [&online.user_id, &offline.user_id]
            .into_iter()
            .map(|id| {
                state.accounts.get(id).unwrap().save["stones"]
                    .as_i64()
                    .unwrap()
            })
            .collect();
        assert!(balances.iter().all(|balance| *balance > 0));
        for id in [&online.user_id, &offline.user_id] {
            let account = state.accounts.get(id).unwrap();
            assert_eq!(
                account.save["flags"]["svRankings"]["daihoi"]["current"]["score"],
                100.0
            );
            assert_eq!(
                account.save["flags"]["svRankings"]["daihoi"]["current"]["vd"],
                1
            );
        }
        assert_eq!(state.tournament.lock().await.rewards.len(), 2);
        test_support::fail_document(&state, "tournaments", false);
        settle_rewards(&state).await;
        assert!(state.tournament.lock().await.rewards.is_empty());
        let after: Vec<_> = [&online.user_id, &offline.user_id]
            .into_iter()
            .map(|id| {
                state.accounts.get(id).unwrap().save["stones"]
                    .as_i64()
                    .unwrap()
            })
            .collect();
        assert_eq!(after, balances);
        let restarted = test_support::restart(&state);
        for reward in rewards {
            assert_eq!(
                restarted.accounts.get(&reward.player).unwrap().save["flags"]["svRankings"]
                    ["daihoi"]["current"]["score"],
                100.0
            );
            assert_eq!(
                restarted.accounts.get(&reward.player).unwrap().save["flags"]["svDaiHoiRewards"]
                    [reward.receipt],
                true
            );
        }
    }

    #[test]
    fn legacy_reward_without_ranking_metadata_never_invents_historical_points() {
        let reward: Reward = serde_json::from_value(json!({"receipt":"old-queued-reward","player":"p","bracket":"truc_co","wins":2,"champion":true,"rank":1,"participated":true,"day":20000})).unwrap();
        let mut save = json!({"flags":{},"bag":{},"stones":0});
        assert!(apply_reward(&mut save, &reward));
        assert!(save["flags"]["svRankings"].is_null());
        let before = save.clone();
        assert!(!apply_reward(&mut save, &reward));
        assert_eq!(save, before);
    }

    #[tokio::test]
    async fn postgres_persistence_does_not_fall_back_to_legacy_json() {
        let mut state = test_support::state();
        std::sync::Arc::get_mut(&mut state).unwrap().db_pool = Some(
            sqlx::postgres::PgPoolOptions::new()
                .connect_lazy("postgres://test:test@127.0.0.1:1/test")
                .unwrap(),
        );

        let error = TournamentRegistry::default().persist(&state).unwrap_err();
        assert!(error.to_string().contains("document writer is unavailable"));
        assert!(state.runtime_document("tournaments").is_none());
    }

    fn apply_warps(
        players: &mut HashMap<String, OnlinePlayer>,
        warps: &mut HashMap<String, Value>,
    ) {
        for (id, w) in warps.drain() {
            if let Some(p) = players.get_mut(&id) {
                p.map_id = w["map"].as_str().unwrap().into();
                p.khu = w["khu"].as_u64().unwrap() as u32;
                p.x = w["tx"].as_f64().unwrap() * 32.0 + 16.0;
                p.y = w["ty"].as_f64().unwrap() * 32.0 + 16.0;
            }
        }
    }

    #[tokio::test]
    async fn durable_warp_peek_requires_matching_ack_and_storage_failure_retains_it() {
        let state = test_support::state();
        let queued = warp("tan_vien", 1, 8.0, 26.0);
        {
            let mut reg = state.tournament.lock().await;
            reg.warps.insert("a".into(), queued.clone());
            reg.persist(&state).unwrap();
        }
        let restarted = TournamentRegistry::load(&state).unwrap();
        assert_eq!(restarted.warps.get("a"), Some(&queued));
        *state.tournament.lock().await = restarted;
        assert_eq!(pending_warp(&state, "a").await, Some(queued.clone()));
        assert_eq!(pending_warp(&state, "a").await, Some(queued.clone()));
        assert!(!ack_warp(&state, "a", &warp("dai_hoi_cho", 1, 18.0, 18.0)).await);
        assert_eq!(
            TournamentRegistry::load(&state).unwrap().warps.get("a"),
            Some(&queued)
        );
        crate::state::test_support::fail_document(&state, "tournaments", true);
        assert!(!ack_warp(&state, "a", &queued).await);
        assert_eq!(pending_warp(&state, "a").await, Some(queued.clone()));
        crate::state::test_support::fail_document(&state, "tournaments", false);
        let newer = warp("dai_hoi_dau", 107, 15.0, 12.0);
        {
            let mut reg = state.tournament.lock().await;
            reg.warps.insert("a".into(), newer.clone());
            reg.persist(&state).unwrap();
        }
        assert!(!ack_warp(&state, "a", &queued).await);
        assert_eq!(pending_warp(&state, "a").await, Some(newer.clone()));
        assert!(ack_warp(&state, "a", &newer).await);
        assert!(pending_warp(&state, "a").await.is_none());
        assert!(TournamentRegistry::load(&state).unwrap().warps.is_empty());
        let legacy: TournamentRegistry = serde_json::from_value(
            json!({"current":null,"previous":null,"rewards":[],"spectators":{}}),
        )
        .unwrap();
        assert!(legacy.warps.is_empty());
    }

    #[test]
    fn restart_recovers_active_entry_and_spectators_but_never_reenters_finished_matches() {
        let state = test_support::state();
        let s = schedule(at("2026-11-27T09:00:00+07:00"));
        let mut khu = 100;
        let mut b = Bracket {
            entrants: vec![entrant("a"), entrant("b")],
            rounds: vec![new_round(
                &["a".into(), "b".into()],
                1,
                "recovery",
                s.begins,
                &mut khu,
            )],
            ..Default::default()
        };
        b.rounds[0][0].status = "DANG_DAU".into();
        b.rounds[0][0].starts = s.begins;
        b.rounds[0][0].ends = s.begins + 90_000;
        let match_id = b.rounds[0][0].id.clone();
        let mut reg = registry(s.clone(), b);
        reg.spectators.insert("viewer".into(), match_id);
        let mut players = HashMap::from([
            ("a".into(), player(&state, "a")),
            ("viewer".into(), player(&state, "viewer")),
        ]);
        recover_warps(&mut reg, &players, s.begins + 1);
        assert_eq!(reg.warps["a"]["map"], "dai_hoi_dau");
        assert_eq!(reg.warps["a"]["khu"], 101);
        assert_eq!(reg.warps["viewer"]["khu"], 101);
        reg.persist(&state).unwrap();
        let mut restored = TournamentRegistry::load(&state).unwrap();
        assert_eq!(restored.warps, reg.warps);
        restored.warps.clear(); // legacy/missing delivery intents also reconstruct.
        recover_warps(&mut restored, &players, s.begins + 2);
        assert_eq!(restored.warps.len(), 2);
        apply_warps(&mut players, &mut restored.warps);
        recover_warps(&mut restored, &players, s.begins + 3);
        assert!(restored.warps.is_empty()); // live matched destination needs no new intent.
        {
            let b = restored
                .current
                .as_mut()
                .unwrap()
                .brackets
                .get_mut("luyen_khi")
                .unwrap();
            b.done = true;
            b.rounds[0][0].status = "XONG".into();
            for e in &mut b.entrants {
                e.status = "BI_LOAI".into();
            }
        }
        restored.spectators.clear();
        restored
            .warps
            .insert("a".into(), warp("dai_hoi_dau", 101, 15.0, 12.0));
        restored
            .warps
            .insert("offline".into(), warp("dai_hoi_dau", 101, 15.0, 12.0));
        recover_warps(&mut restored, &players, s.begins + 4);
        assert_eq!(restored.warps["a"]["map"], "dai_hoi_cho");
        assert_eq!(restored.warps["viewer"]["map"], "dai_hoi_cho");
        assert!(!restored.warps.contains_key("offline"));
        players.get_mut("a").unwrap().map_id = "tan_vien".into();
        players.get_mut("a").unwrap().khu = 1;
        recover_warps(&mut restored, &players, s.begins + 5);
        assert!(!restored.warps.contains_key("a")); // no stale finished return drags them back.
        restored.ensure(s.ends + 1);
        restored.warps.clear();
        recover_warps(&mut restored, &players, s.ends + 1);
        assert_eq!(restored.warps["viewer"]["map"], "tan_vien");
    }

    #[test]
    fn public_schedule_boundaries_weekend_team_and_realm_gates() {
        let s = schedule(at("2026-11-27T09:00:00+07:00"));
        assert_eq!(s.begins, at("2026-11-27T09:16:00+07:00"));
        assert_eq!(phase(&s, s.opens - 1), "CHUA_MO");
        assert_eq!(phase(&s, s.opens), "DANG_KY");
        assert_eq!(phase(&s, s.lobby), "PHONG_CHO");
        assert_eq!(phase(&s, s.begins), "DANG_DAU");
        assert_eq!(eligible("luyen_khi_7", &s).unwrap(), "luyen_khi");
        assert!(eligible("luyen_khi_6", &s).is_err());
        assert!(eligible("luyen_khi_14", &s).is_err());
        assert!(eligible("truc_co_1", &s).is_err());
        let team = schedule(at("2026-11-28T17:00:00+07:00"));
        assert!(team_slot(&team));
        assert_eq!(eligible("truc_co_3", &team).unwrap(), "truc_co");
        assert!(eligible("gia_dan", &team).is_ok());
        let weekday = schedule(at("2026-11-27T17:00:00+07:00"));
        assert!(!team_slot(&weekday));
        assert!(eligible("truc_co_1", &weekday).is_err());
        assert_eq!(
            schedule(at("2026-11-28T19:00:00+07:00")).begins,
            at("2026-11-29T09:16:00+07:00")
        );
        assert_eq!(schedule(at("2026-11-27T20:16:00+07:00")).slot, 3);
        assert_ne!(schedule(s.ends).id, s.id);
    }

    #[test]
    fn bracket_byes_preserve_all_entrants_and_private_match_instances() {
        for count in [2_usize, 3, 4, 31, 32, 129, 256] {
            let ids: Vec<_> = (0..count).map(|n| format!("p{n}")).collect();
            let mut khu = 100;
            let round = new_round(&ids, 1, "fixture", 1000, &mut khu);
            assert_eq!(round.len(), count.next_power_of_two() / 2);
            let mut seen = Vec::new();
            let mut rooms = std::collections::HashSet::new();
            for m in &round {
                seen.push(m.a.clone());
                seen.extend(m.b.clone());
                assert!(rooms.insert(m.khu));
                assert!(m.khu > 100);
                assert_eq!(m.enter_by, 61_000);
                if m.b.is_none() {
                    assert_eq!(m.winner.as_deref(), Some(m.a.as_str()));
                    assert_eq!(m.why, "MIEN_DAU");
                }
            }
            seen.sort();
            let mut expected = ids;
            expected.sort();
            assert_eq!(seen, expected);
        }
    }

    #[tokio::test]
    async fn registration_cancel_caps_restart_and_failed_persistence_are_authoritative() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let p = player(&state, "entrant");
        room.write().await.players.insert(p.id.clone(), p);
        let now = at("2026-11-27T09:00:00+07:00");
        let first = handle(&state, &room, "entrant", &json!({"act":"ghi_danh"}), now).await;
        assert_eq!(first["op"], "daihoi");
        assert_eq!(first["daGhiDanh"], true);
        let duplicate = handle(
            &state,
            &room,
            "entrant",
            &json!({"act":"ghi_danh"}),
            now + 1,
        )
        .await;
        assert_eq!(duplicate["soNguoi"], 1);
        assert!(!duplicate["why"].as_str().unwrap().is_empty());
        let restarted = TournamentRegistry::load(&state).unwrap();
        assert_eq!(
            restarted.current.unwrap().brackets["luyen_khi"]
                .entrants
                .len(),
            1
        );
        assert_eq!(
            handle(&state, &room, "entrant", &json!({"act":"huy"}), now + 2).await["daGhiDanh"],
            false
        );
        room.write().await.players.get_mut("entrant").unwrap().save["flags"]
            ["dai_hoi_vo_dich_luyen_khi"] = json!(3);
        assert_eq!(
            handle(
                &state,
                &room,
                "entrant",
                &json!({"act":"ghi_danh"}),
                now + 3
            )
            .await["daGhiDanh"],
            false
        );
        room.write().await.players.get_mut("entrant").unwrap().save["flags"]
            ["dai_hoi_vo_dich_luyen_khi"] = json!(0);
        let mut reg = state.tournament.lock().await;
        reg.current
            .as_mut()
            .unwrap()
            .brackets
            .get_mut("luyen_khi")
            .unwrap()
            .entrants = (0..256).map(|n| entrant(&format!("other{n}"))).collect();
        drop(reg);
        let full = handle(
            &state,
            &room,
            "entrant",
            &json!({"act":"ghi_danh"}),
            now + 4,
        )
        .await;
        assert_eq!(full["daGhiDanh"], false);
        assert!(full["why"].as_str().unwrap().contains("256"));
        let failed = test_support::state();
        crate::state::test_support::fail_document(&failed, "tournaments", true);
        let r = failed.get_or_create_room("tan_vien", 1);
        r.write()
            .await
            .players
            .insert("entrant".into(), player(&failed, "entrant"));
        let result = handle(&failed, &r, "entrant", &json!({"act":"ghi_danh"}), now).await;
        assert_eq!(result["daGhiDanh"], false);
        assert!(result["why"].as_str().unwrap().contains("Không thể lưu"));
    }

    #[test]
    fn solo_real_damage_countdown_timeout_rewards_and_reconnect() {
        let state = test_support::state();
        let s = schedule(at("2026-11-27T09:00:00+07:00"));
        let now = s.begins;
        let mut b = Bracket {
            entrants: vec![entrant("a"), entrant("b")],
            ..Default::default()
        };
        let mut players = HashMap::from([
            ("a".into(), player(&state, "a")),
            ("b".into(), player(&state, "b")),
        ]);
        let mut warps = HashMap::new();
        let mut rewards = Vec::new();
        let mut khu = 100;
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            now,
            &mut khu,
        );
        assert_eq!(warps.len(), 2);
        apply_warps(&mut players, &mut warps);
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            now + 100,
            &mut khu,
        );
        let m = b.rounds[0][0].clone();
        assert_eq!(m.status, "DEM_NGUOC");
        let reg = registry(s.clone(), b.clone());
        for p in players.values_mut() {
            sync_combat(&reg, p, now + 100);
        }
        assert_eq!(
            can_attack(&players["a"], &players["b"], m.starts - 1),
            Some(false)
        );
        assert_eq!(
            can_attack(&players["a"], &players["b"], m.starts),
            Some(true)
        );
        let room = state.get_or_create_room("dai_hoi_dau", m.khu);
        let mut r = room.try_write().unwrap();
        r.players = players;
        record_damage(&mut r, "a", "b", 900.0, m.starts - 1);
        assert_eq!(r.players["a"].save["svTournament"]["damage"], 0.0);
        record_damage(&mut r, "a", "b", 17.5, m.starts);
        record_damage(&mut r, "a", "b", f64::INFINITY, m.starts);
        record_damage(&mut r, "b", "a", 10.0, m.starts);
        r.players.get_mut("a").unwrap().hp = 47.0;
        sync_combat(&reg, r.players.get_mut("a").unwrap(), m.starts + 100);
        assert_eq!(r.players["a"].hp, 47.0);
        assert_eq!(r.players["a"].save["svTournament"]["damage"], 17.5);
        let players = r.players.clone();
        drop(r);
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            m.ends,
            &mut khu,
        );
        assert!(b.done);
        assert_eq!(b.champion.as_deref(), Some("a"));
        assert_eq!(b.entrants.iter().find(|e| e.id == "a").unwrap().wins, 1);
        let mut save = player(&state, "a").save;
        for reward in rewards.iter().filter(|r| r.player == "a") {
            assert!(apply_reward(&mut save, reward));
            assert!(!apply_reward(&mut save, reward));
        }
        assert_eq!(save["stones"], 550);
        assert_eq!(save["flags"]["dai_hoi_diem"], 1);
        assert_eq!(save["flags"]["dai_hoi_thang"], true);
        assert_eq!(save["bag"]["yeu_dan_cap_3"], 1);
    }

    #[test]
    fn missing_players_get_twenty_seconds_to_rejoin_then_forfeit() {
        let state = test_support::state();
        let s = schedule(at("2026-11-27T13:00:00+07:00"));
        let mut khu = 100;
        let mut b = Bracket {
            entrants: vec![entrant("a"), entrant("b")],
            rounds: vec![new_round(
                &["a".into(), "b".into()],
                1,
                "reconnect",
                s.begins,
                &mut khu,
            )],
            ..Default::default()
        };
        let m = &mut b.rounds[0][0];
        m.status = "DANG_DAU".into();
        m.starts = s.begins;
        m.ends = s.begins + 90_000;
        let room_khu = m.khu;
        let mut p = player(&state, "a");
        p.map_id = "dai_hoi_dau".into();
        p.khu = room_khu;
        let mut players = HashMap::from([("a".into(), p)]);
        let mut warps = HashMap::new();
        let mut rewards = Vec::new();
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            s.begins + 1000,
            &mut khu,
        );
        assert!(!b.done);
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            s.begins + 20_999,
            &mut khu,
        );
        assert!(!b.done);
        let mut other = player(&state, "b");
        other.map_id = "dai_hoi_dau".into();
        other.khu = room_khu;
        players.insert("b".into(), other);
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            s.begins + 21_000,
            &mut khu,
        );
        assert!(!b.done);
        assert!(!b.rounds[0][0].missing.contains_key("b"));
        players.remove("b");
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            s.begins + 22_000,
            &mut khu,
        );
        advance_bracket(
            &mut b,
            "luyen_khi",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            s.begins + 42_000,
            &mut khu,
        );
        assert_eq!(b.champion.as_deref(), Some("a"));
    }

    #[test]
    fn team_three_vs_three_balances_reserves_friendly_fire_and_team_elimination() {
        let state = test_support::state();
        let s = schedule(at("2026-11-28T17:00:00+07:00"));
        let mut entrants: Vec<_> = (0..7)
            .map(|i| {
                let mut e = entrant(&format!("p{i}"));
                e.realm = "truc_co_1".into();
                e.cl = 100.0 + i as f64 * 50.0;
                e
            })
            .collect();
        let (teams, reserves) = split_teams(&entrants);
        assert_eq!(teams.len(), 2);
        assert!(teams.iter().all(|t| t.len() == 3));
        assert_eq!(reserves, vec!["p6"]);
        let mut all = teams.into_iter().flatten().collect::<Vec<_>>();
        all.sort();
        assert_eq!(all, (0..6).map(|i| format!("p{i}")).collect::<Vec<_>>());
        let mut b = Bracket {
            entrants: std::mem::take(&mut entrants),
            ..Default::default()
        };
        let mut players: HashMap<_, _> = (0..7)
            .map(|i| {
                let id = format!("p{i}");
                (id.clone(), player(&state, &id))
            })
            .collect();
        let mut warps = HashMap::new();
        let mut rewards = Vec::new();
        let mut khu = 100;
        advance_bracket(
            &mut b,
            "truc_co",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            s.begins,
            &mut khu,
        );
        assert_eq!(b.teams.len(), 2);
        assert_eq!(warps.len(), 6);
        assert!(b.entrants.iter().find(|e| e.id == "p6").unwrap().reserve);
        apply_warps(&mut players, &mut warps);
        advance_bracket(
            &mut b,
            "truc_co",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            s.begins + 100,
            &mut khu,
        );
        let m = b.rounds[0][0].clone();
        let reg = TournamentRegistry {
            current: Some(Session {
                schedule: s.clone(),
                brackets: BTreeMap::from([("truc_co".into(), b.clone())]),
            }),
            ..Default::default()
        };
        for p in players.values_mut() {
            sync_combat(&reg, p, m.starts);
        }
        let team_a = b.teams[&m.a].clone();
        let team_b = b.teams[m.b.as_ref().unwrap()].clone();
        assert_eq!(
            can_attack(&players[&team_a[0]], &players[&team_a[1]], m.starts),
            Some(false)
        );
        assert_eq!(
            can_attack(&players[&team_a[0]], &players[&team_b[2]], m.starts),
            Some(true)
        );
        players.get_mut(&team_b[0]).unwrap().downed = true;
        advance_bracket(
            &mut b,
            "truc_co",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            m.starts + 10,
            &mut khu,
        );
        assert!(!b.done);
        for id in &team_b {
            players.get_mut(id).unwrap().downed = true;
        }
        advance_bracket(
            &mut b,
            "truc_co",
            &s,
            &players,
            &mut warps,
            &mut rewards,
            m.starts + 20,
            &mut khu,
        );
        assert_eq!(b.champion.as_deref(), Some(m.a.as_str()));
        for id in team_a {
            let mut save = player(&state, &id).save;
            for reward in rewards.iter().filter(|r| r.player == id) {
                apply_reward(&mut save, reward);
            }
            assert_eq!(save["stones"], 1100);
            assert_eq!(save["bag"]["manh_yeu_dan_cap_3"], 2);
            assert_eq!(save["bag"]["luc_tinh_thach"], 7);
            assert_eq!(save["bound"]["linh_lang_tan_do"], 1);
            assert_eq!(save["flags"]["dai_hoi_diem"], 1);
        }
        let view = packet(&reg, &team_b[0], m.starts, "", "dai_hoi_doi");
        assert_eq!(view["doi"]["minh"].as_array().unwrap().len(), 3);
        assert_eq!(view["nhanhDau"]["truc_co"]["cacVong"][0][0]["xem"], true);
    }

    #[tokio::test]
    async fn spectator_cannot_fight_and_stale_restart_markers_clear() {
        let state = test_support::state();
        let s = schedule(at("2026-11-27T09:00:00+07:00"));
        let mut khu = 100;
        let mut b = Bracket {
            entrants: vec![entrant("a"), entrant("b")],
            rounds: vec![new_round(
                &["a".into(), "b".into()],
                1,
                "spectate",
                s.begins,
                &mut khu,
            )],
            ..Default::default()
        };
        let m = &mut b.rounds[0][0];
        m.status = "DANG_DAU".into();
        m.starts = s.begins;
        m.ends = s.begins + 90_000;
        let match_id = m.id.clone();
        let private_khu = m.khu;
        *state.tournament.lock().await = registry(s.clone(), b);
        let room = state.get_or_create_room("tan_vien", 1);
        room.write()
            .await
            .players
            .insert("viewer".into(), player(&state, "viewer"));
        let response = handle(
            &state,
            &room,
            "viewer",
            &json!({"act":"xem_tran","tran":match_id}),
            s.begins + 1,
        )
        .await;
        assert!(response["why"].as_str().unwrap().is_empty());
        assert!(response["xem"].is_object());
        let warp = pending_warp(&state, "viewer").await.unwrap();
        assert_eq!(warp["khu"], private_khu);
        let mut p = player(&state, "viewer");
        p.map_id = "dai_hoi_dau".into();
        p.khu = private_khu;
        let snapshot = state.tournament.lock().await.clone();
        sync_combat(&snapshot, &mut p, s.begins + 1);
        assert!(is_spectator(&p));
        assert_eq!(
            can_attack(&p, &player(&state, "outsider"), s.begins + 1),
            Some(false)
        );
        let mut stale = player(&state, "stale");
        stale.skill_ready_at.insert("_tournament".into(), i64::MAX);
        stale.duel_target_id = Some("missing".into());
        stale.save["svTournament"] = json!({"match":"old"});
        stale.downed = true;
        sync_combat(&snapshot, &mut stale, s.begins + 1);
        assert!(!active(&stale));
        assert!(stale.duel_target_id.is_none());
        assert!(stale.save.get("svTournament").is_none());
        assert!(!stale.downed);
        let restarted = TournamentRegistry::load(&state).unwrap();
        assert_eq!(restarted.spectators.get("viewer"), Some(&match_id));
    }

    #[test]
    fn daily_gifts_keep_per_session_bound_tan_do_and_win_points_idempotent() {
        let state = test_support::state();
        let mut save = player(&state, "rewarded").save;
        let reward = Reward {
            receipt: "first".into(),
            player: "rewarded".into(),
            bracket: "truc_co".into(),
            wins: 2,
            champion: true,
            rank: 1,
            participated: true,
            day: 20_000,
            team_mode: false,
            ranking_wins: 0,
            ranking_entrants: 0,
            ranking_at: 0,
        };
        assert!(apply_reward(&mut save, &reward));
        assert!(!apply_reward(&mut save, &reward));
        assert_eq!(save["stones"], 1200);
        assert_eq!(save["flags"]["dai_hoi_diem"], 2);
        let mut second = reward.clone();
        second.receipt = "second".into();
        second.wins = 1;
        assert!(apply_reward(&mut save, &second));
        assert_eq!(save["stones"], 1300);
        assert_eq!(save["bag"]["yeu_dan_cap_4"], 1);
        assert_eq!(save["bag"]["linh_lang_tan_do"], 2);
        assert_eq!(save["bound"]["linh_lang_tan_do"], 2);
        assert_eq!(save["flags"]["dai_hoi_diem"], 3);
        second.receipt = "third".into();
        second.day += 1;
        apply_reward(&mut save, &second);
        assert_eq!(save["bag"]["yeu_dan_cap_4"], 2);
    }

    #[test]
    fn exchange_binds_items_checks_gender_ownership_quantity_and_durable_payment() {
        let state = test_support::state();
        let account = state.create_or_get_guest("tournament-exchange", &ServerConfig::default());
        let mut p = player(&state, &account.user_id);
        p.x = 20.0 * 32.0 + 16.0;
        p.y = 11.0 * 32.0 + 16.0;
        p.save["flags"]["dai_hoi_diem"] = json!(100);
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"pha_canh_dan","n":2}))["ok"],
            true
        );
        assert_eq!(p.save["flags"]["dai_hoi_diem"], 80);
        assert_eq!(p.save["bag"]["pha_canh_dan"], 2);
        assert_eq!(p.save["bound"]["pha_canh_dan"], 2);
        assert_eq!(
            state.accounts.get(&p.user_id).unwrap().save["flags"]["dai_hoi_diem"],
            80
        );
        let unchanged = p.save.clone();
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"pha_canh_dan","n":0}))["ok"],
            false
        );
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"pha_canh_dan","n":100}))["ok"],
            false
        );
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"not-an-item"}))["ok"],
            false
        );
        assert_eq!(p.save, unchanged);
        p.appearance["gender"] = json!("female");
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"long_tuong_y"}))["ok"],
            false
        );
        p.appearance["gender"] = json!("male");
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"long_tuong_y"}))["ok"],
            true
        );
        let points = p.save["flags"]["dai_hoi_diem"].clone();
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"long_tuong_y"}))["ok"],
            false
        );
        assert_eq!(p.save["flags"]["dai_hoi_diem"], points);
        p.x = 10.0;
        assert_eq!(
            exchange(&state, &mut p, &json!({"id":"pha_canh_dan"}))["ok"],
            false
        );
    }

    #[test]
    fn exchange_replays_transport_receipt_once_and_rejects_conflicting_rid() {
        let state = test_support::state();
        let account =
            state.create_or_get_guest("tournament-exchange-receipt", &ServerConfig::default());
        let mut p = player(&state, &account.user_id);
        p.x = 20.0 * 32.0 + 16.0;
        p.y = 11.0 * 32.0 + 16.0;
        p.save["flags"]["dai_hoi_diem"] = json!(100);
        state
            .active_sessions
            .insert(p.user_id.clone(), "exchange-session".into());

        let request = json!({"id":"pha_canh_dan","n":2,"rid":1});
        let first = exchange(&state, &mut p, &request);
        assert_eq!(first["ok"], true);
        let after = p.save.clone();
        assert_eq!(after["flags"]["dai_hoi_diem"], 80);
        assert_eq!(after["bag"]["pha_canh_dan"], 2);

        assert_eq!(exchange(&state, &mut p, &request), first);
        assert_eq!(p.save, after);

        let conflicting = exchange(&state, &mut p, &json!({"id":"pha_canh_dan","n":1,"rid":1}));
        assert_eq!(conflicting["ok"], false);
        assert_eq!(p.save, after);
        assert_eq!(
            state.accounts.get(&p.user_id).unwrap().save["bag"]["pha_canh_dan"],
            2
        );
    }

    #[test]
    fn exchange_without_account_does_not_mutate_player() {
        let state = test_support::state();
        let mut orphan = player(&state, "missing-tournament-account");
        orphan.x = 20.0 * 32.0 + 16.0;
        orphan.y = 11.0 * 32.0 + 16.0;
        orphan.save["flags"]["dai_hoi_diem"] = json!(100);
        let before = orphan.clone();

        let result = exchange(&state, &mut orphan, &json!({"id":"pha_canh_dan","n":2}));

        assert_eq!(result["ok"], false);
        assert_eq!(orphan.save, before.save);
        assert_eq!(
            (orphan.x, orphan.y, orphan.state_q),
            (before.x, before.y, before.state_q)
        );
    }
}
