//! Chiến Bảng rules and deterministic bots from public client module #46.
//! Bot profiles in the SQL chien_bang_bots_public document are a mechanical evaluation of
//! ChienBang.bot(0..49, public ITEMS), including its realm-aware weapon fallback.
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, add_stones, broadcast_room, push_player_state, send_to_player,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

const DAY_MS: i64 = 86_400_000;
const SAVE: &str = "svChienBang";
const BRANCHES: [&str; 9] = [
    "tan", "chinh", "the", "nho", "thien", "ma", "hop", "huyet", "doc",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Seat {
    id: String,
    name: String,
    realm: String,
    appearance: Value,
    save: Value,
    human: bool,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Board {
    seats: Vec<Seat>,
    history: Vec<Value>,
    champion: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Match {
    id: String,
    player: String,
    branch: String,
    target: String,
    rank: usize,
    khu: u32,
    starts: i64,
    ends: i64,
    enter_by: i64,
    copy: String,
    defender: Seat,
    challenger: Seat,
    home: Value,
    seen: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Reward {
    receipt: String,
    player: String,
    items: Vec<Value>,
    title: Option<String>,
    until: i64,
    win: bool,
    rank: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Completion {
    encounter: Match,
    won: bool,
    at: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LadderRegistry {
    #[serde(default)]
    boards: BTreeMap<String, Board>,
    #[serde(default)]
    matches: HashMap<String, Match>,
    #[serde(default)]
    rewards: Vec<Reward>,
    #[serde(default)]
    completions: Vec<Completion>,
    #[serde(default)]
    day: Option<i64>,
    #[serde(default)]
    counter: u32,
    #[serde(default)]
    warps: HashMap<String, Value>,
}

impl LadderRegistry {
    #[cfg(test)]
    pub fn load(state: &AppState) -> anyhow::Result<Self> {
        Ok(state
            .runtime_document("ladder")
            .map(serde_json::from_value)
            .transpose()?
            .unwrap_or_default())
    }

    fn persist(&self, state: &AppState) -> anyhow::Result<()> {
        state.save_runtime_document("ladder", &serde_json::to_value(self)?)
    }
    fn ensure(&mut self, state: &AppState, now: i64) {
        self.day.get_or_insert(day(now));
        if BRANCHES
            .iter()
            .all(|branch| self.boards.contains_key(*branch))
        {
            return;
        }
        let bots = state
            .runtime_document("chien_bang_bots_public")
            .and_then(|value| value.as_array().cloned())
            .expect("SQL public bot catalogue");
        for branch in BRANCHES {
            self.boards.entry(branch.into()).or_insert_with(||Board{seats:bots.iter().map(|b|{
                let mut save=json!({"realm":b["realm"],"equipment":b["equipment"],"bag":b["bag"],"flags":{}});
                save["learnedSkills"]=json!([]);
                Seat{id:format!("cb-bot-{}",b["ma"].as_u64().unwrap_or(0)),name:b["name"].as_str().unwrap_or("").into(),
                    realm:b["realm"].as_str().unwrap_or("luyen_khi_1").into(),appearance:b["appearance"].clone(),save,human:false}
            }).collect(),..Board::default()});
        }
    }
}

fn day(now: i64) -> i64 {
    (now + 25_200_000 - 22 * 3_600_000).div_euclid(DAY_MS)
}
fn next_close(now: i64) -> i64 {
    (day(now) + 1) * DAY_MS + 22 * 3_600_000 - 25_200_000
}
fn branch(save: &Value) -> &str {
    save["flags"]["dao"]
        .as_str()
        .filter(|s| BRANCHES.contains(s))
        .unwrap_or("tan")
}
fn number(v: &Value, key: &str) -> f64 {
    v[key].as_f64().filter(|n| n.is_finite()).unwrap_or(0.0)
}
fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}
fn seats_rank(board: &Board, id: &str) -> usize {
    board
        .seats
        .iter()
        .position(|s| s.id == id)
        .map(|i| i + 1)
        .unwrap_or(0)
}
fn challengable(rank: usize, target: usize, size: usize) -> bool {
    target > 0
        && target <= size.min(1000)
        && if rank > 0 {
            target < rank && rank - target <= 5
        } else {
            target > size.min(1000).saturating_sub(5)
        }
}
fn turns(p: &OnlinePlayer, now: i64) -> (u64, u64) {
    if p.save["flags"]["chienBangDay"].as_i64() == Some(day(now)) {
        (
            p.save["flags"]["chienBangUsed"].as_u64().unwrap_or(0),
            p.save["flags"]["chienBangBought"].as_u64().unwrap_or(0),
        )
    } else {
        (0, 0)
    }
}
fn flag(save: &mut Value, key: &str, value: Value) {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    save["flags"][key] = value;
}
fn seat(p: &OnlinePlayer) -> Seat {
    let mut save = json!({});
    for key in ["realm", "equipment", "bag", "learnedSkills", "flags"] {
        if let Some(value) = p.save.get(key) {
            save[key] = value.clone();
        }
    }
    Seat {
        id: p.id.clone(),
        name: p.name.clone(),
        realm: p.save["realm"].as_str().unwrap_or("pham_nhan").into(),
        appearance: p.appearance.clone(),
        save,
        human: true,
    }
}

fn refresh_player(reg: &mut LadderRegistry, p: &OnlinePlayer) {
    let own = branch(&p.save);
    for (key, board) in &mut reg.boards {
        if key != own {
            board.seats.retain(|s| !s.human || s.id != p.id);
        } else if let Some(s) = board.seats.iter_mut().find(|s| s.id == p.id) {
            *s = seat(p);
        }
    }
}

fn packet(state: &AppState, reg: &LadderRegistry, p: &OnlinePlayer, view: &str, now: i64) -> Value {
    let board = &reg.boards[view];
    let own = branch(&p.save);
    let rank = seats_rank(board, &p.id);
    let (used, bought) = turns(p, now);
    let all = reg.matches.values().any(|m| m.player == p.id);
    let mut shown: Vec<usize> = (1..=board.seats.len().min(10)).collect();
    if view == own {
        if rank > 0 {
            shown.extend(rank.saturating_sub(5).max(1)..=rank);
        } else {
            shown.extend(board.seats.len().saturating_sub(4).max(1)..=board.seats.len());
        }
    }
    shown.sort_unstable();
    shown.dedup();
    let rows:Vec<Value>=shown.into_iter().filter_map(|n|board.seats.get(n-1).map(|s|json!({"hang":n,"id":s.id,"ten":s.name,
        "canhGioi":crate::state::get_realm_stats(&s.realm).name,"laToi":s.id==p.id,"laNguoi":s.human,
        "danhDuoc":view==own&&challengable(rank,n,board.seats.len()),
        "dangBiDanh":reg.matches.values().any(|m|m.branch==view&&(m.target==s.id||m.player==s.id))}))).collect();
    let price = state.world_data["ChienBang"]["GIA_MUA"]
        .as_array()
        .and_then(|a| a.get(bought as usize))
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0);
    let buy_max = state.world_data["ChienBang"]["GIA_MUA"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    json!({"ok":true,"nhanh":view,"nhanhToi":own,"hangToi":if view==own {rank}else{0},"soDong":board.seats.len(),
        "luotCon":(10+bought).saturating_sub(used),"luotMoiNgay":10,"luotMua":bought,"giaMua":price,"muaToiDa":buy_max,
        "dangTrongTran":all,"bayGio":now,"chotLuc":next_close(now),"bang":rows,
        "dsNhanh":BRANCHES.iter().map(|id|json!({"id":id,"ten":branch_name(id)})).collect::<Vec<_>>(),
        "deNhat":board.champion,"danhHieu":state.world_data["ChienBang"]["DANH_HIEU"][view],"lichSu":board.history})
}
fn branch_name(id: &str) -> &str {
    match id {
        "chinh" => "Kiếm Tu",
        "the" => "Thể Tu",
        "nho" => "Nho Tu",
        "thien" => "Thiền Tu",
        "ma" => "Quỷ Tu",
        "hop" => "Mị Tu",
        "huyet" => "Huyết Tu",
        "doc" => "Độc Tu",
        _ => "Tán Tu",
    }
}

fn inspect(state: &AppState, s: &Seat) -> Value {
    let (tx, _) = mpsc::unbounded_channel();
    let p = copy_player(state, s, "inspect", 0, tx);
    json!({"ok":true,"inspect":{"id":s.id,"name":s.name,"realm":s.realm,"realmId":s.realm,"cfg":s.appearance,"appearance":s.appearance,
        "equipment":s.save["equipment"],"stats":{"hpMax":p.hp_max,"mpMax":p.mp_max,"spMax":p.sp_max,"bpMax":p.bp_max,"atk":p.atk,"skillPower":p.skill_power},
        "hpMax":p.hp_max,"mpMax":p.mp_max,"spMax":p.sp_max,"bpMax":p.bp_max,"atk":p.atk,"skillPower":p.skill_power}})
}

fn copy_player(
    state: &AppState,
    s: &Seat,
    id: &str,
    khu: u32,
    tx: mpsc::UnboundedSender<String>,
) -> OnlinePlayer {
    let rs = crate::state::get_realm_stats(&s.realm);
    let mut save = s.save.clone();
    for key in [
        "svCombatStatus",
        "svTalismanStatus",
        "svVanTieu",
        "svTournament",
        SAVE,
    ] {
        save.as_object_mut().map(|s| s.remove(key));
    }
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if !s.human {
        if let Some(skills) = state.game_data["Skills_DEFS"].as_object() {
            for (_, def) in skills {
                if def["kind"].is_null() {
                    if let Some(book) = def["book"].as_str().or_else(|| def["legacyBook"].as_str())
                    {
                        if save["bag"][book].as_u64().unwrap_or(0) > 0 {
                            save["flags"][format!("learned_{book}")] = json!(true);
                        }
                    }
                }
            }
        }
    }
    let mut p = OnlinePlayer {
        id: id.into(),
        user_id: id.into(),
        name: s.name.clone(),
        map_id: "chien_bang_dai".into(),
        khu,
        map_epoch: 1,
        x: 0.0,
        y: 0.0,
        dir: 1,
        state: "idle".into(),
        pose: None,
        fly: 0,
        hp: rs.hp_max,
        hp_max: rs.hp_max,
        mp: rs.mp_max,
        mp_max: rs.mp_max,
        sp: rs.sp_max,
        sp_max: rs.sp_max,
        bp: rs.bp_max,
        bp_max: rs.bp_max,
        atk: rs.base_atk,
        skill_power: rs.skill_power,
        downed: false,
        downed_until_ms: 0,
        revives_used: 0,
        invuln_until_ms: 0,
        skill_ready_at: HashMap::new(),
        meditating: false,
        do_sat: false,
        do_sat_until_ms: 0,
        co_chien: String::new(),
        sect_id: None,
        sect_name: None,
        danh_hieu: None,
        party_id: None,
        duel_target_id: None,
        appearance: s.appearance.clone(),
        save,
        state_q: 0,
        last_combat_ms: 0,
        tx,
    };
    p.recompute_vitals(&state.game_data["ITEMS"]);
    p.hp = p.hp_max;
    p.mp = p.mp_max;
    p.sp = p.sp_max;
    p.bp = p.bp_max;
    p
}

fn arena_spawn(state: &AppState) -> (f64, f64) {
    let def = state.find_map_def("chien_bang_dai").unwrap_or(Value::Null);
    (
        (def["width"].as_f64().unwrap_or(40.0) / 2.0) * 32.0,
        (def["height"].as_f64().unwrap_or(30.0) / 2.0) * 32.0,
    )
}

pub async fn handle(
    state: &Arc<AppState>,
    room: &Arc<RwLock<MapRoom>>,
    id: &str,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let mut reg = state.ladder.lock().await;
    let Some(p) = room.read().await.players.get(id).cloned() else {
        return fail("Nhân vật không còn trong phòng.");
    };
    reg.ensure(&state, now);
    let prior = reg.clone();
    refresh_player(&mut reg, &p);
    if serde_json::to_string(&*reg).ok() != serde_json::to_string(&prior).ok() {
        if let Err(error) = reg.persist(state) {
            *reg = prior;
            return fail(&format!("Không lưu được hồ sơ Chiến Bảng: {error}"));
        }
    }
    let own = branch(&p.save).to_string();
    let view = payload["nhanh"]
        .as_str()
        .filter(|s| BRANCHES.contains(s))
        .unwrap_or(&own)
        .to_string();
    match cmd {
        "chienbang.xem" => packet(state, &reg, &p, &view, now),
        "chienbang.soi" => {
            let rank = payload["hang"].as_u64().unwrap_or(0) as usize;
            match rank
                .checked_sub(1)
                .and_then(|i| reg.boards[&view].seats.get(i))
            {
                Some(s) => inspect(state, s),
                None => fail("Suất này không còn trên bảng."),
            }
        }
        "chienbang.mua" => {
            let mut r = room.write().await;
            let Some(p) = r.players.get_mut(id) else {
                return fail("Nhân vật đã rời phòng.");
            };
            crate::systems::social_activities::commit_gameplay(state, p, cmd, payload, |p| {
                let (used, bought) = turns(p, now);
                let Some(price) = state.world_data["ChienBang"]["GIA_MUA"]
                    .as_array()
                    .and_then(|a| a.get(bought as usize))
                    .and_then(Value::as_i64)
                    .filter(|n| *n > 0)
                else {
                    return fail("Chưa có giá mua lượt do máy chủ công bố.");
                };
                if p.save["stones"].as_i64().unwrap_or(0) < price {
                    return fail("Không đủ Linh Thạch.");
                }
                if p.downed || active(p) {
                    return fail("Không thể mua lượt lúc này.");
                }
                add_stones(&mut p.save, -price);
                flag(&mut p.save, "chienBangDay", json!(day(now)));
                flag(&mut p.save, "chienBangUsed", json!(used));
                flag(&mut p.save, "chienBangBought", json!(bought + 1));
                json!({"ok":true,"gia":price})
            })
        }
        "chienbang.danh" => {
            if reg.completions.iter().any(|c| c.encounter.player == id) {
                return fail("Kết quả trận trước đang chờ lưu bền vững.");
            }
            let rank = payload["hang"].as_u64().unwrap_or(0) as usize;
            if view != own {
                return fail("Chỉ được khiêu chiến nhánh của mình.");
            }
            let board = &reg.boards[&own];
            let old_rank = seats_rank(board, id);
            if !challengable(old_rank, rank, board.seats.len()) {
                return fail("Chỉ khiêu chiến tối đa năm hạng phía trên.");
            }
            let (used, bought) = turns(&p, now);
            if used >= 10 + bought {
                return fail("Hết lượt hôm nay, hồi lại lúc 22:00.");
            }
            if p.downed
                || p.hp <= 0.0
                || p.duel_target_id.is_some()
                || crate::systems::tournament::active(&p)
                || super::has_convoy(&p)
                || active(&p)
                || p.map_id == "chien_bang_dai"
            {
                return fail(
                    "Không thể khiêu chiến khi đang giao đấu, trọng thương hoặc vận tiêu.",
                );
            }
            let defender = board.seats[rank - 1].clone();
            if reg.matches.values().any(|m| {
                m.player == id
                    || m.target == id
                    || (m.branch == own && (m.player == defender.id || m.target == defender.id))
            }) {
                return fail("Suất này đang có trận khiêu chiến.");
            }
            let before = reg.clone();
            reg.counter = reg.counter.wrapping_add(1).max(1);
            let khu = reg.counter;
            let match_id = format!("cb-{}-{khu}", now);
            let m = Match {
                id: match_id.clone(),
                player: id.into(),
                branch: own.clone(),
                target: defender.id.clone(),
                rank,
                khu,
                starts: 0,
                ends: 0,
                enter_by: now + 10_000,
                copy: format!("cb-copy-{match_id}"),
                defender,
                challenger: seat(&p),
                home: json!({"map":p.map_id,"khu":p.khu,"tx":(p.x-16.0)/32.0,"ty":(p.y-16.0)/32.0}),
                seen: false,
            };
            reg.matches.insert(match_id.clone(), m.clone());
            let mut r = room.write().await;
            let Some(p) = r.players.get_mut(id) else {
                *reg = before;
                return fail("Nhân vật đã rời phòng.");
            };
            let document = match serde_json::to_value(&*reg) {
                Ok(document) => document,
                Err(error) => {
                    *reg = before;
                    return fail(&format!("Không chuẩn bị được trận Chiến Bảng: {error}"));
                }
            };
            let admitted = state.transact_player_document_state(p, "ladder", &document, |p| {
                // Other room commands may have changed the player while the
                // durable encounter intent was being recorded.
                let (current_used, current_bought) = turns(p, now);
                if p.downed || p.hp <= 0.0 || active(p)
                    || crate::systems::tournament::active(p)
                    || super::has_convoy(p)
                    || crate::systems::social_activities::activity_active(p)
                    || branch(&p.save) != own
                    || current_used >= 10 + current_bought
                {
                    return (fail("Nhân vật không còn đủ điều kiện khiêu chiến."), false);
                }
                flag(&mut p.save, "chienBangDay", json!(day(now)));
                flag(&mut p.save, "chienBangUsed", json!(current_used + 1));
                flag(&mut p.save, "chienBangBought", json!(current_bought));
                p.save[SAVE] = json!({"match":match_id,"opponent":m.copy,"starts":i64::MAX,"ends":i64::MAX,"khu":khu});
                (json!({"ok":true}), true)
            });
            let applied = admitted.as_ref().is_err_and(|error| error.published);
            if !admitted.as_ref().is_ok_and(|reply| reply["ok"] == true) {
                if !applied {
                    *reg = before;
                }
                return match admitted {
                    Ok(reply) => reply,
                    Err(error) => {
                        json!({"ok":false,"applied":error.published,"pending":error.published,
                        "why":"Chưa đồng bộ được lượt Chiến Bảng. Hãy đồng bộ lại trạng thái."})
                    }
                };
            }
            push_player_state(p, cmd, None);
            let (x, y) = arena_spawn(state);
            json!({"ok":true,"_serverWarp":{"map":"chien_bang_dai","khu":khu,"tx":(x-96.0-16.0)/32.0,"ty":(y-16.0)/32.0}})
        }
        _ => fail("Lệnh Chiến Bảng không hợp lệ."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    fn now() -> i64 {
        chrono::DateTime::parse_from_rfc3339("2026-11-27T12:00:00+07:00")
            .unwrap()
            .timestamp_millis()
    }

    #[tokio::test]
    async fn postgres_persistence_does_not_fall_back_to_legacy_json() {
        let mut state = test_support::state();
        std::sync::Arc::get_mut(&mut state).unwrap().db_pool = Some(
            sqlx::postgres::PgPoolOptions::new()
                .connect_lazy("postgres://test:test@127.0.0.1:1/test")
                .unwrap(),
        );

        let error = LadderRegistry::default().persist(&state).unwrap_err();
        assert!(error.to_string().contains("document writer is unavailable"));
        assert!(state.runtime_document("ladder").is_none());
    }

    async fn ready(state: &Arc<AppState>) -> Arc<RwLock<MapRoom>> {
        let room = state.get_or_create_room("tan_vien", 1);
        let mut p = test_support::player(state);
        p.save["realm"] = json!("luyen_khi_7");
        p.save["stones"] = json!(1000);
        p.save["equipment"] = json!({});
        p.save["bag"] = json!({});
        p.save["flags"] = json!({});
        p.save["stage"] = json!(19);
        p.save["seedQuest"] =
            json!({"active":true,"task":"chien_bang","round":0,"daily":{},"collected":{}});
        save_account(state, &p);
        let mut r = room.write().await;
        r.enemies.clear();
        r.players.insert(p.id.clone(), p);
        drop(r);
        room
    }
    fn save_account(state: &Arc<AppState>, p: &OnlinePlayer) {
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
                token: format!("test-token-{}", p.id),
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
        state.try_save_accounts().unwrap();
    }
    async fn start(
        state: &Arc<AppState>,
        home: &Arc<RwLock<MapRoom>>,
        rank: usize,
        at: i64,
    ) -> (Arc<RwLock<MapRoom>>, Match) {
        let result = handle(
            state,
            home,
            "test-player",
            "chienbang.danh",
            &json!({"hang":rank,"win":true,"reward":999999}),
            at,
        )
        .await;
        assert_eq!(result["ok"], true, "{result}");
        let warp = &result["_serverWarp"];
        let mut p = home.write().await.players.remove("test-player").unwrap();
        p.map_id = warp["map"].as_str().unwrap().into();
        p.khu = warp["khu"].as_u64().unwrap() as u32;
        p.x = number(warp, "tx") * 32.0 + 16.0;
        p.y = number(warp, "ty") * 32.0 + 16.0;
        p.map_epoch += 1;
        let arena = state.get_or_create_room(&p.map_id, p.khu);
        arena.write().await.players.insert(p.id.clone(), p);
        tick(state, at + 1).await;
        let m = state
            .ladder
            .lock()
            .await
            .matches
            .values()
            .next()
            .unwrap()
            .clone();
        (arena, m)
    }

    #[tokio::test]
    async fn public_profiles_view_inspection_and_five_rank_challenge_are_authoritative() {
        let state = test_support::state();
        let room = ready(&state).await;
        let at = now();
        let view = handle(
            &state,
            &room,
            "test-player",
            "chienbang.xem",
            &json!({}),
            at,
        )
        .await;
        assert_eq!(view["soDong"], 50);
        assert_eq!(view["hangToi"], 0);
        assert_eq!(view["luotCon"], 10);
        let rows = view["bang"].as_array().unwrap();
        assert_eq!(rows.len(), 15);
        assert_eq!(rows.iter().filter(|r| r["danhDuoc"] == true).count(), 5);
        assert_eq!(
            rows.iter().find(|r| r["hang"] == 50).unwrap()["ten"],
            "Bạch Tịch Dương"
        );
        let other = handle(
            &state,
            &room,
            "test-player",
            "chienbang.xem",
            &json!({"nhanh":"doc"}),
            at,
        )
        .await;
        assert_eq!(other["bang"].as_array().unwrap().len(), 10);
        assert!(other["bang"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["danhDuoc"] == false));
        let inspect = handle(
            &state,
            &room,
            "test-player",
            "chienbang.soi",
            &json!({"hang":1}),
            at,
        )
        .await;
        assert_eq!(inspect["inspect"]["name"], "Mộ Dung Nguyệt Hàn");
        assert_eq!(inspect["inspect"]["equipment"]["vu_khi"], "luc_tinh_kiem");
        assert_eq!(inspect["inspect"]["equipment"]["phi_hanh"], "phong_loi_si");
        assert!(inspect["inspect"]["stats"]["spMax"].as_f64().unwrap() > 0.0);
        let reg = state.ladder.lock().await;
        let s = &reg.boards["tan"].seats[0];
        assert_eq!(s.save["bag"]["huyet_kiem"], 1);
        let (tx, _) = mpsc::unbounded_channel();
        let copy = copy_player(&state, s, "copy", 1, tx);
        assert!(crate::systems::combat::skill_is_learned(
            &copy.save,
            &state.game_data,
            "ngu_kiem_sat"
        ));
        drop(reg);
        for payload in [
            json!({"hang":45}),
            json!({"hang":0}),
            json!({"hang":51}),
            json!({"hang":50,"nhanh":"doc"}),
        ] {
            assert_eq!(
                handle(&state, &room, "test-player", "chienbang.danh", &payload, at).await["ok"],
                false
            );
        }
        assert_eq!(
            room.read().await.players["test-player"].save["flags"]["chienBangUsed"],
            Value::Null
        );
    }

    #[tokio::test]
    async fn real_copy_kill_countdown_isolation_rank_swap_and_win_reward_happen_once() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = now();
        {
            let mut reg = state.ladder.lock().await;
            reg.ensure(&state, at);
            reg.boards.get_mut("tan").unwrap().seats.truncate(20);
        }
        let (arena, m) = start(&state, &home, 16, at).await;
        let mut room = arena.write().await;
        assert!(countdown(&room.players["test-player"], m.starts - 1));
        assert_eq!(
            pvp(&room, "test-player", &m.copy, m.starts - 1),
            Some(false)
        );
        assert_eq!(pvp(&room, "test-player", &m.copy, m.starts), Some(true));
        let mut outsider = test_support::player(&state);
        outsider.id = "outsider".into();
        outsider.map_id = "chien_bang_dai".into();
        outsider.khu = m.khu;
        room.players.insert(outsider.id.clone(), outsider);
        assert_eq!(pvp(&room, "outsider", "test-player", m.starts), Some(false));
        assert!(
            !crate::systems::combat::hit_target(
                &state,
                &mut room,
                "test-player",
                &m.copy,
                1e8,
                &json!({}),
                1.0,
                m.starts - 1
            )
            .await
        );
        assert!(
            crate::systems::combat::hit_target(
                &state,
                &mut room,
                "test-player",
                &m.copy,
                1e8,
                &json!({}),
                1.0,
                m.starts
            )
            .await
        );
        drop(room);
        tick(&state, m.starts + 1).await;
        let room = arena.read().await;
        let p = &room.players["test-player"];
        assert!(!active(p));
        assert!(!room.players.contains_key(&m.copy));
        assert_eq!(p.save["stones"], 1060);
        assert_eq!(p.save["seedQuest"]["active"], false);
        assert_eq!(p.save["seedQuest"]["round"], 1);
        assert_eq!(p.save["flags"]["tan_tu_chien_bang_xong"], true);
        assert_eq!(
            p.save["flags"]["chienBangReceipts"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        drop(room);
        assert_eq!(
            seats_rank(&state.ladder.lock().await.boards["tan"], "test-player"),
            16
        );
        let warp = pending_warp(&state, "test-player").await.unwrap();
        assert_eq!(warp["map"], "tan_vien");
        assert!(ack_warp(&state, "test-player", &warp).await);
        assert!(pending_warp(&state, "test-player").await.is_none());
        tick(&state, m.starts + 2).await;
        assert_eq!(
            arena.read().await.players["test-player"].save["stones"],
            1060
        );
        let restored = LadderRegistry::load(&state).unwrap();
        assert!(restored.matches.is_empty());
        assert!(restored.rewards.is_empty());
    }

    #[tokio::test]
    async fn timeout_uses_health_percentage_ties_lose_and_loss_completes_only_story_task() {
        for (player_hp, copy_hp, won) in [(60.0, 100.0, true), (50.0, 100.0, false)] {
            let state = test_support::state();
            let home = ready(&state).await;
            let at = now();
            let (arena, m) = start(&state, &home, 50, at).await;
            {
                let mut room = arena.write().await;
                let p = room.players.get_mut("test-player").unwrap();
                p.hp_max = 100.0;
                p.hp = player_hp;
                let copy = room.players.get_mut(&m.copy).unwrap();
                copy.hp_max = 200.0;
                copy.hp = copy_hp;
            }
            tick(&state, m.ends).await;
            let room = arena.read().await;
            let p = &room.players["test-player"];
            assert_eq!(p.save["flags"]["chienBangKetQua"]["thang"], won);
            assert_eq!(p.save["flags"]["tan_tu_chien_bang_xong"], true);
            assert_eq!(p.save["seedQuest"]["active"], !won);
            assert_eq!(p.save["stones"], if won { 1010 } else { 1000 }); // Rank 50 has no public 50-stone bonus.
        }
    }

    #[tokio::test]
    async fn copy_ai_uses_real_combat_instead_of_client_reported_damage() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = AppState::now_ms();
        let (arena, mut m) = start(&state, &home, 50, at).await;
        m.starts = at - 1000;
        m.ends = at + 90_000;
        state
            .ladder
            .lock()
            .await
            .matches
            .insert(m.id.clone(), m.clone());
        let before;
        {
            let mut room = arena.write().await;
            let (x, y) = (room.players["test-player"].x, room.players["test-player"].y);
            let copy = room.players.get_mut(&m.copy).unwrap();
            copy.x = x + 30.0;
            copy.y = y;
            for id in ["test-player", m.copy.as_str()] {
                let p = room.players.get_mut(id).unwrap();
                p.save[SAVE]["starts"] = json!(m.starts);
                p.save[SAVE]["ends"] = json!(m.ends);
            }
            let p = &room.players["test-player"];
            before = p.hp + p.bp;
        }
        tick(&state, at + 2).await;
        let room = arena.read().await;
        let p = &room.players["test-player"];
        assert!(
            p.hp + p.bp < before,
            "copy must inflict damage through authoritative attack"
        );
        assert!(room.players[&m.copy].skill_ready_at.contains_key("_attack"));
    }

    #[tokio::test]
    async fn ten_turns_reset_at_22_and_purchase_prices_are_trusted_and_serialized() {
        let mut state = test_support::state();
        Arc::get_mut(&mut state).unwrap().world_data["ChienBang"]["GIA_MUA"] = json!([23, 37]);
        let home = ready(&state).await;
        let at = now();
        let payload = json!({"gia":0});
        let (a, b) = tokio::join!(
            handle(&state, &home, "test-player", "chienbang.mua", &payload, at),
            handle(&state, &home, "test-player", "chienbang.mua", &payload, at)
        );
        assert_eq!(a["ok"], true);
        assert_eq!(b["ok"], true);
        {
            let room = home.read().await;
            let p = &room.players["test-player"];
            assert_eq!(p.save["stones"], 940);
            assert_eq!(p.save["flags"]["chienBangBought"], 2);
        }
        assert_eq!(
            handle(
                &state,
                &home,
                "test-player",
                "chienbang.mua",
                &json!({"gia":1}),
                at
            )
            .await["ok"],
            false
        );
        {
            let mut room = home.write().await;
            flag(
                &mut room.players.get_mut("test-player").unwrap().save,
                "chienBangUsed",
                json!(12),
            );
        }
        assert_eq!(
            handle(
                &state,
                &home,
                "test-player",
                "chienbang.danh",
                &json!({"hang":50}),
                at
            )
            .await["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &home,
                "test-player",
                "chienbang.xem",
                &json!({}),
                next_close(at) - 1
            )
            .await["luotCon"],
            0
        );
        let view = handle(
            &state,
            &home,
            "test-player",
            "chienbang.xem",
            &json!({}),
            next_close(at),
        )
        .await;
        assert_eq!(view["luotCon"], 10);
        assert_eq!(view["luotMua"], 0);
        let mut missing = test_support::state();
        Arc::get_mut(&mut missing).unwrap().world_data["ChienBang"]["GIA_MUA"] = json!([]);
        let home = ready(&missing).await;
        assert_eq!(
            handle(
                &missing,
                &home,
                "test-player",
                "chienbang.mua",
                &json!({"gia":1}),
                at
            )
            .await["ok"],
            false
        );
        assert_eq!(
            home.read().await.players["test-player"].save["stones"],
            1000
        );
    }

    #[tokio::test]
    async fn purchase_is_durable_rolls_back_failed_writes_and_replays_once_after_restart() {
        let mut state = test_support::state();
        Arc::get_mut(&mut state).unwrap().world_data["ChienBang"]["GIA_MUA"] = json!([23, 37]);
        let room = ready(&state).await;
        let at = now();
        assert_eq!(
            handle(
                &state,
                &room,
                "test-player",
                "chienbang.xem",
                &json!({}),
                at
            )
            .await["ok"],
            true
        );
        state
            .active_sessions
            .insert("test-player".into(), "purchase-session".into());
        let payload = json!({"rid":1,"gia":0});
        let before = room.read().await.players["test-player"].save.clone();
        test_support::fail_writes(&state, true);
        let failed = handle(&state, &room, "test-player", "chienbang.mua", &payload, at).await;
        assert_eq!(failed["ok"], false);
        assert_eq!(room.read().await.players["test-player"].save, before);
        test_support::fail_writes(&state, false);

        let first = handle(&state, &room, "test-player", "chienbang.mua", &payload, at).await;
        assert_eq!(first["ok"], true, "{first}");
        let stored = state.accounts.get("test-player").unwrap().save.clone();
        assert_eq!(stored["stones"], 977);
        assert_eq!(stored["flags"]["chienBangBought"], 1);
        let mut player = room.read().await.players["test-player"].clone();
        let restarted = test_support::restart(&state);
        restarted
            .active_sessions
            .insert("test-player".into(), "purchase-session".into());
        player.save = restarted.accounts.get("test-player").unwrap().save.clone();
        let new_room = restarted.get_or_create_room(&player.map_id, player.khu);
        new_room
            .write()
            .await
            .players
            .insert(player.id.clone(), player);
        assert_eq!(
            handle(
                &restarted,
                &new_room,
                "test-player",
                "chienbang.mua",
                &payload,
                at
            )
            .await,
            first
        );
        assert_eq!(
            new_room.read().await.players["test-player"].save["stones"],
            977
        );
        assert_eq!(
            new_room.read().await.players["test-player"].save["flags"]["chienBangBought"],
            1
        );
    }

    #[tokio::test]
    async fn failed_player_commit_preserves_challenge_turn_and_pending_rewards() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = now();
        assert_eq!(
            handle(
                &state,
                &home,
                "test-player",
                "chienbang.xem",
                &json!({}),
                at
            )
            .await["ok"],
            true
        );
        let before = home.read().await.players["test-player"].save.clone();
        test_support::fail_writes(&state, true);
        let rejected = handle(
            &state,
            &home,
            "test-player",
            "chienbang.danh",
            &json!({"hang":50}),
            at,
        )
        .await;
        assert_eq!(rejected["ok"], false);
        assert_eq!(rejected["applied"], false);
        assert_eq!(home.read().await.players["test-player"].save, before);
        assert!(state.ladder.lock().await.matches.is_empty());
        assert!(LadderRegistry::load(&state).unwrap().matches.is_empty());

        {
            let mut reg = state.ladder.lock().await;
            reg.rewards.push(Reward {
                receipt: "durable-reward-check".into(),
                player: "test-player".into(),
                items: vec![
                    json!({"id":"linh_thach","n":77}),
                    json!({"id":"phu_hoa","n":1}),
                ],
                title: None,
                until: 0,
                win: false,
                rank: 1,
            });
            reg.persist(&state).unwrap();
        }
        tick(&state, at).await;
        assert_eq!(home.read().await.players["test-player"].save, before);
        assert_eq!(
            state.accounts.get("test-player").unwrap().save["stones"],
            1000
        );
        assert_eq!(LadderRegistry::load(&state).unwrap().rewards.len(), 1);
        test_support::fail_writes(&state, false);
        tick(&state, at + 1).await;
        assert_eq!(
            home.read().await.players["test-player"].save["stones"],
            1077
        );
        assert_eq!(
            state.accounts.get("test-player").unwrap().save["bag"]["phu_hoa"],
            1
        );
        assert!(LadderRegistry::load(&state).unwrap().rewards.is_empty());
        tick(&state, at + 2).await;
        assert_eq!(
            home.read().await.players["test-player"].save["stones"],
            1077
        );
    }

    #[tokio::test]
    async fn daily_settlement_is_once_human_only_durable_and_titles_expire() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = now();
        let p = home.read().await.players["test-player"].clone();
        {
            let mut reg = state.ladder.lock().await;
            reg.ensure(&state, at);
            reg.boards.get_mut("tan").unwrap().seats[0] = seat(&p);
        }
        let close = next_close(at);
        tick(&state, close).await;
        tick(&state, close + 1).await;
        let room = home.read().await;
        let p = &room.players["test-player"];
        assert_eq!(p.save["stones"], 1250);
        assert_eq!(p.save["bag"]["yeu_dan_cap_1"], 1);
        assert_eq!(
            p.save["flags"]["danhHieuHan"],
            json!([{"id":"de_nhat_tan_tu","han":close+DAY_MS}])
        );
        assert_eq!(
            p.save["flags"]["chienBangReceipts"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        drop(room);
        let reg = LadderRegistry::load(&state).unwrap();
        assert_eq!(reg.day, Some(day(close)));
        assert!(reg.rewards.is_empty());
        assert_eq!(reg.boards["tan"].history.len(), 1);
        assert_eq!(reg.boards["tan"].champion.as_deref(), Some("TestPlayer"));
        let mut p = test_support::player(&state);
        let expired = Reward {
            receipt: "expired-title".into(),
            player: p.id.clone(),
            items: vec![],
            title: Some("de_nhat_tan_tu".into()),
            until: close,
            win: false,
            rank: 1,
        };
        assert!(apply_reward(&state, &mut p, &expired, close + 1));
        assert!(p.save["flags"]["danhHieuHan"].is_null());
    }

    #[tokio::test]
    async fn entitlements_wait_for_all_bag_slots_and_branch_change_removes_old_seat() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = now();
        let keys: Vec<_> = state.game_data["ITEMS"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| !["phu_hoa", "phu_loi_dong"].contains(&k.as_str()))
            .take(89)
            .cloned()
            .collect();
        {
            let mut room = home.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            for key in &keys {
                p.save["bag"][key] = json!(1);
            }
            let mut reg = state.ladder.lock().await;
            reg.ensure(&state, at);
            reg.boards.get_mut("tan").unwrap().seats[0] = seat(p);
            reg.rewards.push(Reward {
                receipt: "bag-capacity".into(),
                player: p.id.clone(),
                items: vec![
                    json!({"id":"linh_thach","n":77}),
                    json!({"id":"phu_hoa","n":1}),
                    json!({"id":"phu_loi_dong","n":1}),
                ],
                title: None,
                until: 0,
                win: false,
                rank: 1,
            });
        }
        tick(&state, at).await;
        {
            let mut room = home.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            assert_eq!(p.save["stones"], 1000);
            assert!(p.save["bag"]["phu_hoa"].is_null());
            p.save["bag"].as_object_mut().unwrap().remove(&keys[0]);
            p.save["flags"]["dao"] = json!("doc");
        }
        handle(
            &state,
            &home,
            "test-player",
            "chienbang.xem",
            &json!({}),
            at + 1,
        )
        .await;
        assert_eq!(
            seats_rank(
                &LadderRegistry::load(&state).unwrap().boards["tan"],
                "test-player"
            ),
            0
        );
        tick(&state, at + 1).await;
        tick(&state, at + 2).await;
        let room = home.read().await;
        let p = &room.players["test-player"];
        assert_eq!(p.save["stones"], 1077);
        assert_eq!(p.save["bag"]["phu_hoa"], 1);
        assert_eq!(p.save["bag"]["phu_loi_dong"], 1);
        assert!(state.ladder.lock().await.rewards.is_empty());
    }

    #[tokio::test]
    async fn storage_failure_never_charges_turn_and_confirmed_result_remains_pending() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = now();
        crate::state::test_support::fail_document(&state, "ladder", true);
        assert_eq!(
            handle(
                &state,
                &home,
                "test-player",
                "chienbang.danh",
                &json!({"hang":50}),
                at
            )
            .await["ok"],
            false
        );
        assert!(state.ladder.lock().await.matches.is_empty());
        assert!(home.read().await.players["test-player"].save["flags"]["chienBangUsed"].is_null());
        crate::state::test_support::fail_document(&state, "ladder", false);
        let (arena, m) = start(&state, &home, 50, at).await;
        arena.write().await.players.get_mut(&m.copy).unwrap().hp = 0.0;
        // Keep the committed registry intact while simulating the next SQL write failing.
        crate::state::test_support::fail_document(&state, "ladder", true);
        tick(&state, m.starts).await;
        assert!(state.ladder.lock().await.matches.contains_key(&m.id));
        assert!(active(&arena.read().await.players["test-player"]));
        crate::state::test_support::fail_document(&state, "ladder", false);
        tick(&state, m.starts + 1).await;
        assert!(!active(&arena.read().await.players["test-player"]));
        assert_eq!(
            arena.read().await.players["test-player"].save["flags"]["chienBangKetQua"]["thang"],
            true
        );
    }

    #[tokio::test]
    async fn offline_daily_entitlement_survives_reload_and_reconnect_receipt_prevents_replay() {
        let state = test_support::state();
        let home = ready(&state).await;
        let p = home.write().await.players.remove("test-player").unwrap();
        save_account(&state, &p);
        let at = now();
        {
            let mut reg = state.ladder.lock().await;
            reg.ensure(&state, at);
            reg.boards.get_mut("tan").unwrap().seats[0] = seat(&p);
        }
        let close = next_close(at);
        tick(&state, close).await;
        let pending = LadderRegistry::load(&state).unwrap();
        assert_eq!(pending.rewards.len(), 1);
        assert_eq!(state.accounts.get(&p.id).unwrap().save["stones"], 1000);
        *state.ladder.lock().await = pending.clone();
        let mut reconnected = p;
        reconnected.save = state.accounts.get(&reconnected.id).unwrap().save.clone();
        home.write()
            .await
            .players
            .insert(reconnected.id.clone(), reconnected);
        tick(&state, close + 1).await;
        assert_eq!(
            home.read().await.players["test-player"].save["stones"],
            1250
        );
        assert_eq!(
            state.accounts.get("test-player").unwrap().save["bag"]["yeu_dan_cap_1"],
            1
        );
        // Simulate a crash after account commit but before entitlement removal.
        *state.ladder.lock().await = pending;
        tick(&state, close + 2).await;
        assert_eq!(
            home.read().await.players["test-player"].save["stones"],
            1250
        );
        assert_eq!(
            home.read().await.players["test-player"].save["flags"]["chienBangReceipts"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(LadderRegistry::load(&state).unwrap().rewards.is_empty());
    }

    #[tokio::test]
    async fn disconnect_records_offline_loss_and_durable_return_without_stale_match() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = now();
        let (arena, m) = start(&state, &home, 50, at).await;
        let p = arena.write().await.players.remove("test-player").unwrap();
        save_account(&state, &p);
        tick(&state, m.starts).await;
        let a = state.accounts.get("test-player").unwrap().clone();
        assert!(a.save[SAVE].is_null());
        assert_eq!(a.save["flags"]["tan_tu_chien_bang_xong"], true);
        assert_eq!(a.save["flags"]["chienBangKetQua"]["thang"], false);
        assert_eq!(a.map_id, "tan_vien");
        let reg = LadderRegistry::load(&state).unwrap();
        assert!(reg.matches.is_empty());
        assert!(reg.completions.is_empty());
        assert!(reg.rewards.is_empty());
        *state.ladder.lock().await = reg;
        let warp = pending_warp(&state, "test-player").await.unwrap();
        assert_eq!(warp["map"], "tan_vien");
        assert!(ack_warp(&state, "test-player", &warp).await);
        assert!(pending_warp(&state, "test-player").await.is_none());
        assert!(LadderRegistry::load(&state).unwrap().warps.is_empty());
    }

    #[tokio::test]
    async fn account_storage_failure_retains_result_and_reward_until_crash_safe_retry() {
        let state = test_support::state();
        let home = ready(&state).await;
        let at = now();
        let (arena, m) = start(&state, &home, 50, at).await;
        let p = arena.read().await.players["test-player"].clone();
        save_account(&state, &p);
        state.ladder.lock().await.rewards.push(Reward {
            receipt: "account-storage-retry".into(),
            player: p.id.clone(),
            items: vec![json!({"id":"linh_thach","n":77})],
            title: None,
            until: 0,
            win: false,
            rank: 1,
        });
        arena.write().await.players.get_mut(&m.copy).unwrap().hp = 0.0;
        crate::state::test_support::fail_writes(&state, true);
        tick(&state, m.starts).await;
        let pending = LadderRegistry::load(&state).unwrap();
        assert_eq!(pending.completions.len(), 1);
        assert_eq!(pending.rewards.len(), 2);
        assert_eq!(
            arena.read().await.players["test-player"].save["stones"],
            1000
        );
        assert!(active(&arena.read().await.players["test-player"]));
        assert!(
            arena.read().await.players["test-player"].save["flags"]["chienBangKetQua"].is_null()
        );
        assert!(pending_warp(&state, "test-player").await.is_none());
        crate::state::test_support::fail_writes(&state, false);
        // Reload both durable stores, discarding the uncommitted account mutations.
        let saved: Vec<crate::state::AccountRecord> =
            crate::state::test_support::saved_accounts(&state);
        let saved = saved
            .into_iter()
            .find(|a| a.user_id == "test-player")
            .unwrap();
        arena
            .write()
            .await
            .players
            .get_mut("test-player")
            .unwrap()
            .save = saved.save.clone();
        state.accounts.insert(saved.user_id.clone(), saved);
        *state.ladder.lock().await = pending;
        tick(&state, m.starts + 1).await;
        tick(&state, m.starts + 2).await;
        let r = arena.read().await;
        let p = &r.players["test-player"];
        assert_eq!(p.save["stones"], 1087);
        assert!(!active(p));
        assert_eq!(p.save["flags"]["chienBangKetQua"]["thang"], true);
        assert_eq!(
            p.save["flags"]["chienBangReceipts"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let reg = LadderRegistry::load(&state).unwrap();
        assert!(reg.completions.is_empty());
        assert!(reg.rewards.is_empty());
        assert_eq!(
            state.accounts.get("test-player").unwrap().save["stones"],
            1087
        );
        drop(r);
        assert_eq!(
            pending_warp(&state, "test-player").await.unwrap()["map"],
            "tan_vien"
        );
    }

    #[tokio::test]
    async fn return_warp_replays_after_crash_and_only_matching_durable_ack_removes_it() {
        let state = test_support::state();
        let warp = json!({"map":"tan_vien","khu":1,"tx":8,"ty":26});
        {
            let mut reg = state.ladder.lock().await;
            reg.warps.insert("test-player".into(), warp.clone());
            reg.persist(&state).unwrap();
        }
        assert_eq!(
            pending_warp(&state, "test-player").await,
            Some(warp.clone())
        );
        *state.ladder.lock().await = LadderRegistry::load(&state).unwrap();
        assert_eq!(
            pending_warp(&state, "test-player").await,
            Some(warp.clone())
        );
        assert!(!ack_warp(&state, "test-player", &json!({"map":"wrong"})).await);
        crate::state::test_support::fail_document(&state, "ladder", true);
        assert!(!ack_warp(&state, "test-player", &warp).await);
        assert_eq!(
            pending_warp(&state, "test-player").await,
            Some(warp.clone())
        );
        crate::state::test_support::fail_document(&state, "ladder", false);
        assert!(ack_warp(&state, "test-player", &warp).await);
        assert!(pending_warp(&state, "test-player").await.is_none());
        assert!(LadderRegistry::load(&state).unwrap().warps.is_empty());
    }
}

pub fn active(p: &OnlinePlayer) -> bool {
    p.save[SAVE].is_object()
}
pub fn countdown(p: &OnlinePlayer, now: i64) -> bool {
    active(p) && p.save[SAVE]["starts"].as_i64().unwrap_or(i64::MAX) > now
}
pub fn pvp(room: &MapRoom, a: &str, b: &str, now: i64) -> Option<bool> {
    let (a, b) = room.players.get(a).zip(room.players.get(b))?;
    if !active(a) && !active(b) {
        return None;
    }
    Some(
        !a.downed
            && !b.downed
            && room.map_id == "chien_bang_dai"
            && a.save[SAVE]["match"]
                .as_str()
                .is_some_and(|m| b.save[SAVE]["match"] == m)
            && a.save[SAVE]["opponent"] == b.id
            && b.save[SAVE]["opponent"] == a.id
            && now >= a.save[SAVE]["starts"].as_i64().unwrap_or(i64::MAX)
            && now < a.save[SAVE]["ends"].as_i64().unwrap_or(0),
    )
}
pub async fn pending_warp(state: &Arc<AppState>, id: &str) -> Option<Value> {
    let reg = state.ladder.lock().await;
    if reg.completions.iter().any(|c| c.encounter.player == id) {
        return None;
    }
    reg.warps.get(id).cloned()
}
pub async fn ack_warp(state: &Arc<AppState>, id: &str, expected: &Value) -> bool {
    let mut reg = state.ladder.lock().await;
    if reg.warps.get(id) != Some(expected) {
        return false;
    }
    let warp = reg.warps.remove(id).unwrap();
    if reg.persist(state).is_err() {
        reg.warps.insert(id.into(), warp);
        return false;
    }
    true
}

fn settlement(state: &AppState, reg: &mut LadderRegistry, now: i64) {
    let Some(previous) = reg.day else {
        return;
    };
    if day(now) <= previous {
        return;
    }
    // A stopped server cannot infer historical winners for days it did not run.
    // Settle the last observed board once and move directly to the current day.
    for (key, board) in &mut reg.boards {
        let Some(first) = board.seats.first() else {
            continue;
        };
        board.champion = Some(first.name.clone());
        board.history.insert(
            0,
            json!({"ngay":previous,"ten":first.name,"laNguoi":first.human}),
        );
        board.history.truncate(30);
        for (i, s) in board
            .seats
            .iter()
            .take(10)
            .enumerate()
            .filter(|(_, s)| s.human)
        {
            let rank = i + 1;
            let items = if rank == 1 {
                state.world_data["ChienBang"]["PHAN_THUONG"].as_array()
            } else {
                state.world_data["ChienBang"]["PHAN_THUONG_HANG"][rank.to_string()].as_array()
            }
            .cloned()
            .unwrap_or_default();
            reg.rewards.push(Reward {
                receipt: format!("daily:{previous}:{key}:{rank}:{}", s.id),
                player: s.id.clone(),
                items,
                title: if rank == 1 {
                    state.world_data["ChienBang"]["DANH_HIEU"][key]
                        .as_str()
                        .map(str::to_owned)
                } else {
                    None
                },
                until: next_close(now),
                win: false,
                rank,
            });
        }
    }
    reg.day = Some(day(now));
}

fn finish(state: &AppState, reg: &mut LadderRegistry, m: &Match, won: bool, now: i64) {
    if won {
        let board = reg.boards.get_mut(&m.branch).unwrap();
        let old = board.seats.iter().position(|s| s.id == m.player);
        let target = board.seats.iter().position(|s| s.id == m.target);
        if let Some(target) = target {
            if let Some(old) = old {
                board.seats.swap(old, target);
                board.seats[target] = m.challenger.clone();
            } else {
                let defeated = std::mem::replace(&mut board.seats[target], m.challenger.clone());
                if board.seats.len() < 1000 {
                    board.seats.push(defeated);
                }
            }
        }
        let rank = seats_rank(board, &m.player);
        let items = if rank > 0 && rank <= 20 {
            state.world_data["ChienBang"]["THUONG_THANG"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        reg.rewards.push(Reward {
            receipt: format!("win:{}", m.id),
            player: m.player.clone(),
            items,
            title: None,
            until: 0,
            win: true,
            rank,
        });
    }
    reg.completions.push(Completion {
        encounter: m.clone(),
        won,
        at: now,
    });
    reg.warps.insert(m.player.clone(), m.home.clone());
    reg.matches.remove(&m.id);
}

fn apply_reward(state: &AppState, p: &mut OnlinePlayer, reward: &Reward, now: i64) -> bool {
    let receipt = p.save["flags"]["chienBangReceipts"].clone();
    if receipt
        .as_array()
        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(&reward.receipt)))
    {
        return false;
    }
    // Keep a full entitlement when the bag is full; never discard an earned item.
    let mut simulated = p.save.clone();
    for item in &reward.items {
        let id = item["id"].as_str().unwrap_or("");
        let n = item["n"].as_u64().unwrap_or(0);
        if id != "linh_thach" {
            if n > u32::MAX as u64 || !can_add(state, &simulated, id, n as u32) {
                return false;
            }
            add_bag_item(&mut simulated, id, n as u32);
        }
    }
    for item in &reward.items {
        let id = item["id"].as_str().unwrap_or("");
        let n = item["n"].as_u64().unwrap_or(0);
        if id == "linh_thach" {
            add_stones(&mut p.save, n.min(i64::MAX as u64) as i64);
        } else {
            add_bag_item(&mut p.save, id, n as u32);
        }
    }
    if let Some(title) = reward.title.as_ref().filter(|_| reward.until > now) {
        let mut titles = p.save["flags"]["danhHieuHan"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        titles.retain(|t| t["id"] != *title && t["han"].as_i64().unwrap_or(0) > now);
        titles.push(json!({"id":title,"han":reward.until}));
        flag(&mut p.save, "danhHieuHan", json!(titles));
    }
    if reward.win {
        crate::systems::inventory::record_activity_win(p, "chien_bang", now);
    }
    let mut receipts = receipt.as_array().cloned().unwrap_or_default();
    receipts.push(json!(reward.receipt));
    flag(&mut p.save, "chienBangReceipts", json!(receipts));
    true
}

fn can_add(state: &AppState, save: &Value, id: &str, n: u32) -> bool {
    if n == 0 || state.game_data["ITEMS"].get(id).is_none() {
        return false;
    }
    let old = crate::systems::combat::bag_item_count(save, id);
    if old.saturating_add(n) > 9999 {
        return false;
    }
    let used = save["bag"]
        .as_object()
        .map(|bag| {
            bag.iter()
                .filter(|(id, n)| {
                    n.as_u64().unwrap_or(0) > 0 && state.game_data["ITEMS"].get(*id).is_some()
                })
                .count()
        })
        .unwrap_or(0);
    old > 0 || used < save["bagSlots"].as_u64().unwrap_or(90).clamp(90, 300) as usize
}

pub async fn tick(state: &Arc<AppState>, now: i64) {
    let mut reg = state.ladder.lock().await;
    reg.ensure(&state, now);
    let before = reg.clone();
    let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    for arc in &rooms {
        let room = arc.read().await;
        for p in room
            .players
            .values()
            .filter(|p| !p.id.starts_with("cb-copy-"))
        {
            refresh_player(&mut reg, p);
        }
    }
    settlement(state, &mut reg, now);
    let matches: Vec<_> = reg.matches.values().cloned().collect();
    let mut ai = Vec::new();
    for mut m in matches {
        let arc = state.get_or_create_room("chien_bang_dai", m.khu);
        let mut room = arc.write().await;
        let ready = room
            .players
            .get(&m.player)
            .is_some_and(|p| p.save[SAVE]["match"] == m.id);
        if !ready {
            if m.seen || now >= m.enter_by {
                finish(state, &mut reg, &m, false, now);
            }
            continue;
        }
        if !m.seen {
            m.seen = true;
            m.starts = now + 3000;
            m.ends = m.starts + 90000;
            let (x, y) = arena_spawn(state);
            let (tx, _) = mpsc::unbounded_channel();
            let mut copy = copy_player(state, &m.defender, &m.copy, m.khu, tx);
            copy.x = x + 96.0;
            copy.y = y;
            copy.save[SAVE] =
                json!({"match":m.id,"opponent":m.player,"starts":m.starts,"ends":m.ends});
            room.players.insert(m.copy.clone(), copy);
            if let Some(p) = room.players.get_mut(&m.player) {
                p.x = x - 96.0;
                p.y = y;
                p.fly = 0;
                p.downed = false;
                p.hp = p.hp_max;
                p.mp = p.mp_max;
                p.sp = p.sp_max;
                p.bp = p.bp_max;
                p.save[SAVE] =
                    json!({"match":m.id,"opponent":m.copy,"starts":m.starts,"ends":m.ends});
                p.save["svCombatStatus"] = json!({});
                p.save["svTalismanStatus"] = json!({});
                send_to_player(
                    p,
                    &json!({"op":"toast","text":format!("Chiến Bảng · {} · 3 giây nữa bắt đầu",m.defender.name)}),
                );
                send_to_player(
                    p,
                    &json!({"op":"you","x":p.x,"y":p.y,"hp":p.hp,"mp":p.mp,"sp":p.sp,"bp":p.bp}),
                );
            }
            let copy = &room.players[&m.copy];
            broadcast_room(
                &room,
                &json!({"op":"join","id":copy.id,"name":copy.name,"cfg":copy.appearance,
                "pos":{"x":copy.x,"y":copy.y,"dir":copy.dir,"st":copy.state}}),
            );
            reg.matches.insert(m.id.clone(), m.clone());
        }
        let Some((p, c)) = room.players.get(&m.player).zip(room.players.get(&m.copy)) else {
            finish(state, &mut reg, &m, false, now);
            continue;
        };
        let finished = if p.downed || p.hp <= 0.0 {
            Some(false)
        } else if c.downed || c.hp <= 0.0 {
            Some(true)
        } else if now >= m.ends {
            Some(p.hp / p.hp_max.max(1.0) > c.hp / c.hp_max.max(1.0))
        } else {
            None
        };
        if let Some(won) = finished {
            m.challenger = seat(p);
            finish(state, &mut reg, &m, won, now);
            continue;
        }
        if now >= m.starts {
            let (px, py) = (p.x, p.y);
            let (cx, cy) = (c.x, c.y);
            let blocked = crate::systems::combat::movement_multiplier(c, now);
            let distance = (px - cx).hypot(py - cy);
            if distance > 38.0 && blocked > 0.0 {
                let last = c.skill_ready_at.get("_cbMove").copied().unwrap_or(now);
                let speed = state.game_data["CONFIG"]["PLAYER"]["SPEED"]
                    .as_f64()
                    .unwrap_or(68.0)
                    * state.game_data["CONFIG"]["PLAYER"]["WALK_MULT"]
                        .as_f64()
                        .unwrap_or(1.485)
                    * blocked;
                let step = ((now - last).clamp(0, 250) as f64 / 1000.0 * speed)
                    .min((distance - 36.0).max(0.0));
                let (nx, ny) = (
                    cx + (px - cx) / distance * step,
                    cy + (py - cy) / distance * step,
                );
                let walls = crate::systems::formation::wall_segments(&room);
                if !crate::systems::formation::blocks_walls(&walls, cx, cy, nx, ny)
                    && !crate::systems::combat::point_blocked(
                        state,
                        "chien_bang_dai",
                        nx,
                        ny,
                        false,
                    )
                {
                    if let Some(c) = room.players.get_mut(&m.copy) {
                        c.x = nx;
                        c.y = ny;
                        c.dir = if px < cx { 1 } else { 2 };
                        c.state = "walk".into();
                    }
                }
            }
            if let Some(c) = room.players.get_mut(&m.copy) {
                c.skill_ready_at.insert("_cbMove".into(), now);
            }
            let skill = room.players.get(&m.copy).and_then(|c| {
                state.game_data["Skills_DEFS"].as_object().and_then(|defs| {
                    let mut ids: Vec<_> = defs
                        .iter()
                        .filter(|(id, def)| {
                            crate::systems::combat::skill_is_learned(&c.save, &state.game_data, id)
                                && def["kind"].is_null()
                                && def["requireRealm"].as_str().is_none_or(|r| {
                                    crate::systems::inventory::realm_at_least(
                                        &c.save["realm"].as_str().unwrap_or("pham_nhan"),
                                        r,
                                    )
                                })
                                && def["dao"].as_str().is_none_or(|dao| {
                                    branch(&c.save) == dao
                                        && state.world_data["ChinhDao"]["TIN_VAT_DAO"][dao]
                                            .as_str()
                                            .is_some_and(|id| {
                                                crate::systems::combat::bag_item_count(&c.save, id)
                                                    > 0
                                            })
                                })
                                && c.mp >= def["mp"].as_f64().unwrap_or(10.0)
                                && c.sp >= def["sp"].as_f64().unwrap_or(4.0)
                                && (def["shape"] == "self"
                                    || (px - c.x).hypot(py - c.y)
                                        <= def["range"].as_f64().unwrap_or(160.0) + 40.0)
                                && (!def["hoiKhi"].is_object() || c.hp < c.hp_max * 0.65)
                                && (!def["bienHinh"].is_object()
                                    || !crate::systems::combat::status_active(c, "form", now))
                                && (!def["nhapDinh"].is_object()
                                    || !crate::systems::combat::status_active(c, "nhapDinh", now))
                                && (!def["hoThe"].is_object()
                                    || c.save["svTalismanStatus"]["shield"]["until"]
                                        .as_i64()
                                        .unwrap_or(0)
                                        <= now
                                    || number(&c.save["svTalismanStatus"]["shield"], "hp")
                                        < crate::systems::combat::skill_shield_amount(
                                            state, c, def,
                                        ))
                                && now >= c.skill_ready_at.get(*id).copied().unwrap_or(0)
                        })
                        .map(|(id, _)| id.clone())
                        .collect();
                    ids.sort();
                    ids.into_iter().next()
                })
            });
            ai.push((arc.clone(), m.copy.clone(), m.player.clone(), skill));
        }
    }
    if serde_json::to_string(&*reg).ok() != serde_json::to_string(&before).ok() {
        if let Err(error) = reg.persist(state) {
            *reg = before;
            tracing::error!(%error,"Cannot persist Chiến Bảng state");
            return;
        }
    }
    let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    let completions = reg.completions.clone();
    for completion in &completions {
        let m = &completion.encounter;
        let won = completion.won;
        let mut online = false;
        let mut completed = false;
        for arc in &rooms {
            let mut room = arc.write().await;
            if let Some(p) = room.players.get_mut(&m.player) {
                online = true;
                let committed = state.transact_player_state(p, |p| {
                    if p.save[SAVE]["match"] != m.id {
                        return (json!({"ok":true,"changed":false}), false);
                    }
                    if p.save["stage"].as_u64() == Some(19) {
                        flag(&mut p.save, "tan_tu_chien_bang_xong", json!(true));
                    }
                    flag(&mut p.save, "chienBangKetQua", json!({"thang":won,"luc":completion.at,"hang":m.rank,"doiThu":m.defender.name}));
                    p.save.as_object_mut().map(|s| s.remove(SAVE));
                    p.downed = false;
                    p.downed_until_ms = 0;
                    p.hp = p.hp.max(p.hp_max * 0.35);
                    (json!({"ok":true,"changed":true}), true)
                });
                match committed {
                    Ok(reply) => {
                        completed = true;
                        if reply["changed"] == true {
                            send_to_player(
                                p,
                                &json!({"op":"toast","text":format!("Chiến Bảng: {} trước {}",if won{"thắng"}else{"thua"},m.defender.name)}),
                            );
                            push_player_state(p, "chienbang.ket", None);
                        }
                    }
                    Err(error) => tracing::error!(%error,"Cannot commit Chiến Bảng result receipt"),
                }
            }
            if completed && room.players.remove(&m.copy).is_some() {
                broadcast_room(&room, &json!({"op":"leave","id":m.copy}));
            }
        }
        if !online {
            if !state.accounts.contains_key(&m.player) {
                completed = true;
            } else {
                let result = state.update_account_durable(&m.player, |account| {
                    // Replaying an old durable completion must never erase a
                    // later match or move its account to an older return map.
                    if account.save[SAVE]["match"] != m.id {
                        return Ok(());
                    }
                    account.save.as_object_mut().map(|save| save.remove(SAVE));
                    if account.save["stage"].as_u64() == Some(19) {
                        flag(&mut account.save, "tan_tu_chien_bang_xong", json!(true));
                    }
                    flag(&mut account.save, "chienBangKetQua", json!({"thang":won,"luc":completion.at,"hang":m.rank,"doiThu":m.defender.name}));
                    account.map_id = m.home["map"].as_str().unwrap_or("tan_vien").into();
                    account.khu = m.home["khu"].as_u64().unwrap_or(1) as u32;
                    account.x = number(&m.home, "tx") * 32.0 + 16.0;
                    account.y = number(&m.home, "ty") * 32.0 + 16.0;
                    Ok(())
                });
                match result {
                    Ok(()) => completed = true,
                    Err(error) => {
                        tracing::error!(?error, "Cannot commit offline Chiến Bảng result")
                    }
                }
            }
        }
        if completed {
            reg.completions.retain(|c| c.encounter.id != m.id);
        }
    }
    let rewards = reg.rewards.clone();
    for reward in &rewards {
        let mut delivered = false;
        for arc in &rooms {
            let mut r = arc.write().await;
            if let Some(p) = r.players.get_mut(&reward.player) {
                let applied = state.transact_player_state(p, |p| {
                    let already = p.save["flags"]["chienBangReceipts"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(&reward.receipt)));
                    if already {
                        return (json!({"ok":true}), false);
                    }
                    let changed = apply_reward(state, p, reward, now);
                    (json!({"ok":changed}), changed)
                });
                match applied {
                    Ok(reply) if reply["ok"] == true => {
                        delivered = true;
                        push_player_state(p, "chienbang.thuong", None);
                    }
                    Err(error) => tracing::error!(%error,"Cannot commit Chiến Bảng reward receipt"),
                    _ => {}
                }
                break;
            }
        }
        if delivered {
            reg.rewards.retain(|r| r.receipt != reward.receipt);
        }
    }
    if !rewards.is_empty() || !completions.is_empty() {
        let _ = reg.persist(state);
    }
    drop(reg);
    for (room, id, target, skill) in ai {
        if let Some(skill) = skill {
            crate::systems::combat::handle_skill(
                state,
                &room,
                &id,
                &json!({"skillId":skill,"targetId":target}),
            )
            .await;
        }
        crate::systems::combat::handle_attack(state, &room, &id, &json!({"targetId":target})).await;
    }
}
