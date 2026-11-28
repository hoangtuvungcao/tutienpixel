//! Freeze observed placements before paying, then expose only durably reserved
//! tables. No view mutates gameplay, and no missing historical score is guessed.
use super::*;
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, push_player_state, send_to_player,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const DOCUMENT: &str = "rankings_closed_v1";
const RETAIN: i64 = 8;
const MAX_PENDING_TABLES: usize = 8;
const GRACE: i64 = 60_000;
#[path = "social_rank_escrow.rs"]
mod escrow;
const KINDS: [&str; 9] = [
    "tusi",
    "tong",
    "boss",
    "hasat",
    "dinh",
    "chientruong",
    "tmc",
    "vetnut",
    "daihoi",
];

#[derive(Clone, Serialize, Deserialize)]
struct Standing {
    id: String,
    name: String,
    score: f64,
    wins: u64,
    champions: u64,
}

#[derive(Clone, Serialize, Deserialize)]
struct Closed {
    ends: i64,
    rows: Vec<Standing>,
    #[serde(default)]
    paid: bool,
    #[serde(default)]
    forfeited: BTreeSet<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Book {
    version: u8,
    floors: BTreeMap<String, i64>,
    boards: BTreeMap<String, BTreeMap<i64, Closed>>,
    #[serde(default)]
    observed: BTreeMap<String, Observation>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Observation {
    period: i64,
    rows: Vec<Standing>,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            version: 1,
            floors: BTreeMap::new(),
            boards: BTreeMap::new(),
            observed: BTreeMap::new(),
        }
    }
}

fn parse(previous: Option<Value>) -> anyhow::Result<Book> {
    let book: Book = previous
        .map(serde_json::from_value)
        .transpose()?
        .unwrap_or_default();
    anyhow::ensure!(
        book.version == 1 && book.boards.keys().all(|k| KINDS.contains(&k.as_str())),
        "Invalid ranking settlement book"
    );
    for tables in book.boards.values() {
        anyhow::ensure!(
            tables.len() <= RETAIN as usize + MAX_PENDING_TABLES
                && tables.values().filter(|table| !table.paid).count() <= MAX_PENDING_TABLES,
            "Ranking settlement retention exceeded"
        );
        for table in tables.values() {
            let mut ids = BTreeSet::new();
            anyhow::ensure!(
                table.rows.iter().all(|r| !r.id.is_empty()
                    && r.id.len() <= 128
                    && r.name.chars().count() <= 80
                    && r.score.is_finite()
                    && r.score > 0.0
                    && r.score <= MAX_SCORE
                    && ids.insert(&r.id)),
                "Invalid ranking placements"
            );
        }
    }
    Ok(book)
}

fn pending_tournament(state: &AppState, target: i64) -> bool {
    state.inspect_runtime_document("tournaments", |document| {
        document
            .into_iter()
            .flat_map(|v| v["rewards"].as_array().into_iter().flatten())
            .any(|r| {
                r["bracket"] == "truc_co"
                    && r["ranking_at"]
                        .as_i64()
                        .filter(|at| *at > 0)
                        .is_some_and(|at| period("daihoi", at).unwrap().id == target)
            })
    })
}

fn prepare(
    state: &AppState,
    previous: Option<Value>,
    now: i64,
    for_deletion: bool,
) -> anyhow::Result<Value> {
    let mut book = parse(previous)?;
    for kind in KINDS {
        let clock = period(kind, now).unwrap();
        let floor = book.floors.entry(kind.into()).or_insert(clock.id - RETAIN);
        *floor = (*floor).max(clock.id - RETAIN);
        let floor = *floor;
        let tables = book.boards.entry(kind.into()).or_default();
        // Only receipted/reserved tables may expire. Storage failure must not
        // silently erase an entitlement, even after the history window closes.
        tables.retain(|id, table| !table.paid || *id >= floor);
        if matches!(kind, "tusi" | "tong") {
            // Private cadence is unavailable. The local weekly policy closes
            // the last genuinely observed leader, never a post-restart guess.
            if let Some(observed) = book.observed.get(kind) {
                if observed.period < clock.id
                    && observed.period >= floor
                    && !observed.rows.is_empty()
                {
                    tables.entry(observed.period).or_insert_with(|| Closed {
                        ends: period_end(kind, observed.period),
                        rows: observed.rows.clone(),
                        paid: false,
                        forfeited: BTreeSet::new(),
                    });
                }
            }
            if book.observed.get(kind).is_none_or(|v| v.period <= clock.id) {
                book.observed.insert(
                    kind.into(),
                    Observation {
                        period: clock.id,
                        rows: observed_leader(state, kind),
                    },
                );
            }
            continue;
        }
        let mut candidates: BTreeMap<i64, Vec<Standing>> = BTreeMap::new();
        for account in state.accounts.iter().filter(|a| a.has_char) {
            for key in ["current", "previous"] {
                let bucket = &account.save["flags"][LEDGER][kind][key];
                let Some(id) = bucket["period"]
                    .as_i64()
                    .filter(|id| *id < clock.id && *id >= floor)
                else {
                    continue;
                };
                let end = period_end(kind, id);
                if !for_deletion && now < end.saturating_add(GRACE) {
                    continue;
                }
                if tables.contains_key(&id) {
                    continue;
                }
                let score = positive(&bucket["score"]);
                if score <= 0.0 {
                    continue;
                }
                if kind == "daihoi" && pending_tournament(state, id) {
                    anyhow::ensure!(
                        !for_deletion,
                        "Đại Hội đang chốt thưởng; hãy thử xóa tài khoản lại sau."
                    );
                    continue;
                }
                candidates.entry(id).or_default().push(Standing {
                    id: account.user_id.clone(),
                    name: account.appearance["name"]
                        .as_str()
                        .filter(|n| !n.is_empty())
                        .unwrap_or("Tu sĩ")
                        .chars()
                        .take(80)
                        .collect(),
                    score,
                    wins: number(bucket, "thang") as u64,
                    champions: number(bucket, "vd") as u64,
                });
            }
        }
        for (id, mut rows) in candidates {
            rows.sort_by(|a, b| {
                b.score
                    .total_cmp(&a.score)
                    .then_with(|| a.name.cmp(&b.name))
                    .then_with(|| a.id.cmp(&b.id))
            });
            rows.dedup_by(|a, b| a.id == b.id);
            tables.entry(id).or_insert(Closed {
                ends: period_end(kind, id),
                rows,
                paid: false,
                forfeited: BTreeSet::new(),
            });
        }
    }
    let next = serde_json::to_value(book)?;
    // Bound the retry backlog separately from the eight-period public history.
    // On backpressure tick still settles the previously committed document.
    parse(Some(next.clone()))?;
    Ok(next)
}

fn period_end(kind: &str, id: i64) -> i64 {
    match kind {
        "boss" => (id + 1) * WEEK + 3 * DAY + 22 * HOUR - VN,
        "hasat" | "dinh" => (id + 1) * WEEK + 23 * HOUR - VN,
        "vetnut" | "daihoi" | "tusi" | "tong" => (id + 1) * WEEK + 3 * DAY + 23 * HOUR - VN,
        "chientruong" => (id + 1) * 28 * DAY + 1_791_734_400_000,
        "tmc" => {
            let mut day = 20_750;
            let mut complete = 0;
            let target = (id.max(0) + 1) * 4;
            // Two public sessions each week; skip full pairs of weeks.
            let weeks = (target - 1) / 2;
            day += weeks * 7;
            complete += weeks * 2;
            for current in day..day + 8 {
                if [2, 6].contains(&((current + 4) % 7)) {
                    complete += 1;
                }
                if complete >= target {
                    return current * DAY + 23 * HOUR - VN;
                }
            }
            unreachable!("public TMC calendar has two sessions each week")
        }
        _ => unreachable!("known ranking kind"),
    }
}

pub(super) fn deletion_document(
    state: &AppState,
    now: i64,
) -> anyhow::Result<Option<(String, Value)>> {
    let previous = state.runtime_document(DOCUMENT);
    let next = prepare(state, previous.clone(), now, true)?;
    Ok((previous.as_ref() != Some(&next)).then(|| (DOCUMENT.into(), next)))
}

pub(super) fn awarded_rows(state: &AppState, kind: &str, target: i64, own: &str) -> Vec<Value> {
    state.inspect_runtime_document(DOCUMENT, |document| {
        let Some(table) = document
            .and_then(|v| v.get("boards"))
            .and_then(|v| v.get(kind))
            .and_then(|v| v.get(target.to_string()))
        else {
            return Vec::new();
        };
        if table["paid"] != true {
            return Vec::new();
        }
        table["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| {
                let id = row["id"].as_str()?;
                let score = positive(&row["score"]);
                (score > 0.0).then(|| json!({"ten":row["name"],"so":score,"la":id==own}))
            })
            .collect()
    })
}

fn observed_leader(state: &AppState, kind: &str) -> Vec<Standing> {
    let name = |appearance: &Value| {
        appearance["name"]
            .as_str()
            .filter(|n| !n.is_empty())
            .unwrap_or("Tu sĩ")
            .chars()
            .take(80)
            .collect::<String>()
    };
    if kind == "tusi" {
        let mut rows: Vec<_> = state
            .accounts
            .iter()
            .filter(|a| a.has_char)
            .map(|a| {
                let realm = state.game_data["REALMS"]
                    .as_array()
                    .and_then(|r| r.iter().position(|r| r["id"] == a.save["realm"]))
                    .unwrap_or(0);
                let exp = a.save["exp"]
                    .as_f64()
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .unwrap_or(0.0);
                (a.user_id.clone(), name(&a.appearance), realm, exp)
            })
            .collect();
        rows.sort_by(|a, b| {
            b.2.cmp(&a.2)
                .then_with(|| b.3.total_cmp(&a.3))
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.0.cmp(&b.0))
        });
        return rows
            .into_iter()
            .take(1)
            .map(|(id, name, _, _)| Standing {
                id,
                name,
                score: 1.0,
                wins: 0,
                champions: 0,
            })
            .collect();
    }
    let sects: Vec<_> = state.sects.iter().map(|s| s.value().clone()).collect();
    let mut rows: Vec<_> = sects
        .iter()
        .filter(|s| state.accounts.get(&s.chu_id).is_some_and(|a| a.has_char))
        .map(|s| {
            (
                s.chu_id.clone(),
                s.ten.chars().take(80).collect::<String>(),
                s.id.clone(),
                number(&reputation(state, s, false), "uyDanh"),
            )
        })
        .collect();
    rows.sort_by(|a, b| {
        b.3.cmp(&a.3)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    rows.into_iter()
        .take(1)
        .map(|(id, name, _, _)| Standing {
            id,
            name,
            score: 1.0,
            wins: 0,
            champions: 0,
        })
        .collect()
}

pub(super) fn honor(state: &AppState, kind: &str, own: &str) -> Value {
    state.inspect_runtime_document(DOCUMENT, |document| {
        let mut rows: Vec<_> = document
            .and_then(|v| v["boards"][kind].as_object())
            .into_iter()
            .flatten()
            .filter(|(_, table)| table["paid"] == true)
            .filter_map(|(_, table)| {
                let row = table["rows"].as_array()?.first()?;
                Some(json!({"nguoi":row["name"],"la":row["id"]==own,"luc":table["ends"]}))
            })
            .collect();
        rows.sort_by(|a, b| b["luc"].as_i64().cmp(&a["luc"].as_i64()));
        let mut result = rows
            .first()
            .cloned()
            .unwrap_or_else(|| json!({"nguoi":null,"la":false}));
        result["cu"] = json!(rows.into_iter().skip(1).collect::<Vec<_>>());
        result
    })
}

fn rewards(state: &AppState, kind: &str, rank: usize, female: bool) -> Vec<Value> {
    let items: Vec<(&str, u32, bool)> = match (kind, rank) {
        ("boss", 1) => vec![
            (if female { "tong_ngoc_y" } else { "than_kiem_y" }, 1, false),
            ("yeu_dan_cap_3", 1, false),
            ("linh_thach", 1000, false),
            ("phu_loi_dong", 3, false),
            ("bi_tich_tu_anh_phuoc_tien", 1, true),
            ("hop_bi_tich_hau_ky", 1, false),
        ],
        ("boss", 2) => vec![
            ("manh_yeu_dan_cap_3", 2, false),
            ("linh_thach", 700, false),
            ("phu_hoa", 3, false),
            ("hop_bi_tich_hau_ky", 1, false),
        ],
        ("boss", 3) => vec![
            ("manh_yeu_dan_cap_3", 1, false),
            ("linh_thach", 500, false),
            ("phu_kim_giap", 3, false),
            ("hop_bi_tich_hau_ky", 1, false),
        ],
        ("chientruong", 1) => vec![
            ("linh_thach", 8000, false),
            ("yeu_dan_cap_5", 2, false),
            ("yeu_dan_cap_4", 2, false),
            ("ruong_phi_hanh", 3, false),
            ("phu_kim_o", 3, false),
            ("phu_kim_long", 3, false),
        ],
        ("chientruong", 2) => vec![
            ("linh_thach", 6000, false),
            ("yeu_dan_cap_5", 1, false),
            ("yeu_dan_cap_4", 2, false),
            ("ruong_phi_hanh", 2, false),
            ("phu_kim_o", 2, false),
            ("phu_kim_long", 2, false),
        ],
        ("chientruong", 3) => vec![
            ("linh_thach", 4500, false),
            ("yeu_dan_cap_5", 1, false),
            ("yeu_dan_cap_4", 1, false),
            ("ruong_phi_hanh", 2, false),
            ("phu_kim_o", 2, false),
            ("phu_kim_long", 2, false),
        ],
        ("chientruong", 4 | 5) => vec![
            ("linh_thach", 3000, false),
            ("yeu_dan_cap_4", 1, false),
            ("yeu_dan_cap_3", 2, false),
            ("ruong_phi_hanh", 1, false),
            ("phu_kim_o", 1, false),
            ("phu_kim_long", 1, false),
        ],
        ("chientruong", 6..=10) => vec![
            ("linh_thach", 1500, false),
            ("yeu_dan_cap_3", 1, false),
            ("manh_yeu_dan_cap_3", 2, false),
            ("phu_kim_o", 1, false),
        ],
        ("tmc", 1) => vec![
            ("linh_thach", 20000, false),
            ("ruong_phi_hanh", 3, false),
            ("huyet_ngoc_chi", 1, false),
            ("chien_huan", 100, false),
            ("yeu_dan_cap_5", 1, false),
            ("yeu_dan_cap_4", 1, false),
        ],
        ("tmc", 2) => vec![
            ("linh_thach", 16000, false),
            ("ruong_phi_hanh", 2, false),
            ("chien_huan", 80, false),
            ("yeu_dan_cap_4", 2, false),
        ],
        ("tmc", 3) => vec![
            ("linh_thach", 12000, false),
            ("ruong_phi_hanh", 2, false),
            ("chien_huan", 60, false),
            ("yeu_dan_cap_4", 1, false),
            ("yeu_dan_cap_3", 1, false),
        ],
        ("tmc", 4 | 5) => vec![
            ("linh_thach", 8000, false),
            ("chien_huan", 40, false),
            ("yeu_dan_cap_3", 1, false),
            ("phu_kim_o", 1, false),
        ],
        ("tmc", 6..=10) => vec![
            ("linh_thach", 4000, false),
            ("chien_huan", 20, false),
            ("manh_yeu_dan_cap_3", 2, false),
        ],
        ("vetnut", 1) => vec![
            ("hop_bi_tich_hau_ky", 1, false),
            ("linh_thach", 5000, false),
            ("yeu_dan_cap_4", 1, false),
            ("hu_khong_lenh", 5, true),
        ],
        ("vetnut", 2) => vec![
            ("hop_bi_tich_hau_ky", 1, false),
            ("linh_thach", 4000, false),
            ("yeu_dan_cap_3", 2, false),
            ("hu_khong_lenh", 4, true),
        ],
        ("vetnut", 3) => vec![
            ("hop_bi_tich_hau_ky", 1, false),
            ("linh_thach", 3000, false),
            ("yeu_dan_cap_3", 1, false),
            ("hu_khong_lenh", 3, true),
        ],
        ("vetnut", 4 | 5) => vec![
            ("linh_thach", 2000, false),
            ("manh_yeu_dan_cap_3", 2, false),
            ("hu_khong_lenh", 2, true),
        ],
        ("vetnut", 6..=10) => vec![
            ("linh_thach", 1000, false),
            ("manh_yeu_dan_cap_3", 1, false),
            ("hu_khong_lenh", 1, true),
        ],
        ("daihoi", 1) => vec![
            ("hop_bi_tich_hau_ky", 1, false),
            ("linh_thach", 3000, false),
            ("yeu_dan_cap_4", 1, false),
            ("luc_tinh_thach", 20, false),
        ],
        ("daihoi", 2) => vec![
            ("linh_thach", 2000, false),
            ("yeu_dan_cap_4", 1, false),
            ("luc_tinh_thach", 15, false),
            ("ruong_phi_hanh", 1, false),
        ],
        ("daihoi", 3) => vec![
            ("linh_thach", 1500, false),
            ("yeu_dan_cap_3", 2, false),
            ("luc_tinh_thach", 10, false),
        ],
        ("daihoi", 4 | 5) => vec![
            ("linh_thach", 1000, false),
            ("yeu_dan_cap_3", 1, false),
            ("luc_tinh_thach", 5, false),
        ],
        ("daihoi", 6..=10) => vec![("linh_thach", 500, false), ("manh_yeu_dan_cap_3", 2, false)],
        ("hasat" | "dinh", _) => {
            return state.world_data["HuThien"][if kind == "hasat" {
                "PHAN_THUONG_HA_SAT"
            } else {
                "PHAN_THUONG_DINH"
            }][rank.to_string()]
            .as_array()
            .cloned()
            .unwrap_or_default()
        }
        _ => Vec::new(),
    };
    items
        .into_iter()
        .map(|(id, n, bound)| json!({"id":id,"n":n,"khoa":bound}))
        .collect()
}

fn paid(save: &Value, kind: &str, target: i64) -> bool {
    save["flags"]["svRankingPaid"][kind][target.to_string()].is_object()
}

fn deliver(
    state: &AppState,
    save: &mut Value,
    kind: &str,
    target: i64,
    table: &Closed,
    rank: usize,
    female: bool,
    now: i64,
    protected: &BTreeSet<i64>,
) -> anyhow::Result<bool> {
    if paid(save, kind, target) {
        return Ok(false);
    }
    let rows = rewards(state, kind, rank, female);
    anyhow::ensure!(
        !rows.is_empty() || matches!(kind, "tusi" | "tong"),
        "Ranking reward rules are unavailable"
    );
    let mut proposed = save.clone();
    escrow::reserve(state, &mut proposed, &rows)?;
    escrow::drain(state, &mut proposed)?;
    if !proposed["flags"].is_object() {
        proposed["flags"] = json!({});
    }
    let until = period(kind, table.ends).unwrap().ends;
    if rank == 1 && until > now {
        let title = state.game_data["DanhHieu"]["PHONG_VAN"][match kind {
            "hasat" => "hasat",
            kind => kind,
        }]
        .as_str();
        if let Some(title) = title {
            let mut leases = proposed["flags"]["danhHieuHan"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            leases.retain(|r| r["id"] != title && r["han"].as_i64().unwrap_or(0) > now);
            leases.push(json!({"id":title,"han":until}));
            proposed["flags"]["danhHieuHan"] = json!(leases);
        }
        if kind == "boss" {
            proposed["flags"]["top_boss_ngoi"] = json!({"han":until});
        }
    }
    if !proposed["flags"]["svRankingPaid"].is_object() {
        proposed["flags"]["svRankingPaid"] = json!({});
    }
    if !proposed["flags"]["svRankingPaid"][kind].is_object() {
        proposed["flags"]["svRankingPaid"][kind] = json!({});
    }
    proposed["flags"]["svRankingPaid"][kind][target.to_string()] =
        json!({"rank":rank,"at":now,"items":rows});
    let current = period(kind, now).unwrap().id;
    let floor = current - RETAIN;
    proposed["flags"]["svRankingPaid"][kind]
        .as_object_mut()
        .unwrap()
        .retain(|key, _| {
            key.parse::<i64>().is_ok_and(|id| {
                key == &id.to_string() && id < current && (id >= floor || protected.contains(&id))
            })
        });
    *save = proposed;
    Ok(true)
}

async fn deliver_one(
    state: &Arc<AppState>,
    kind: &str,
    target: i64,
    table: &Closed,
    rank: usize,
    now: i64,
    protected: &BTreeSet<i64>,
) -> bool {
    let row = &table.rows[rank - 1];
    let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    for room in rooms {
        let mut room = room.write().await;
        // Disconnection may clear session markers while this authoritative
        // full-save copy is still waiting for its formation/storage retry.
        if room
            .formation_disconnects
            .values()
            .any(|p| p.user_id == row.id)
        {
            return false;
        }
        if room.social_runtime.contains_key("__combat_commit_pending") {
            if room.players.values().any(|p| p.user_id == row.id) {
                return false;
            }
            continue;
        }
        if let Some(p) = room.players.get_mut(&row.id) {
            let result = state.transact_player_state(p, |p| {
                match deliver(
                    state,
                    &mut p.save,
                    kind,
                    target,
                    table,
                    rank,
                    p.appearance["gender"] == "female",
                    now,
                    protected,
                ) {
                    Ok(changed) => (json!({"ok":true,"changed":changed}), changed),
                    Err(error) => (json!({"ok":false,"why":error.to_string()}), false),
                }
            });
            let confirmed = result.as_ref().is_ok_and(|v| v["ok"] == true)
                || result.as_ref().is_err_and(|e| e.published);
            if confirmed && paid(&p.save, kind, target) {
                if result.as_ref().is_ok_and(|v| v["changed"] == true) {
                    push_player_state(p, "rankings.reward", None);
                    reward_notice(p);
                }
                return true;
            }
            return false;
        }
    }
    if state.active_sessions.contains_key(&row.id) || state.online_users.contains_key(&row.id) {
        return false;
    }
    let delivered = state.update_account_durable(&row.id, |account| {
        if state.active_sessions.contains_key(&row.id) || state.online_users.contains_key(&row.id) {
            return Err(crate::state::AccountCommitError::Stale);
        }
        deliver(
            state,
            &mut account.save,
            kind,
            target,
            table,
            rank,
            account.appearance["gender"] == "female",
            now,
            protected,
        )
        .map_err(|error| crate::state::AccountCommitError::Storage {
            published: false,
            error: error.to_string(),
        })?;
        Ok(())
    });
    delivered.is_ok() || delivered.as_ref().is_err_and(|e| e.published())
}

pub(super) async fn tick(state: &Arc<AppState>, now: i64) {
    let _guard = state.market_lock.lock().await;
    let previous = state.runtime_document(DOCUMENT);
    let prepared = state.prepare_account_independent_document(DOCUMENT, |previous| {
        prepare(state, previous, now, false)
    });
    let mut book = match prepared.and_then(|v| parse(Some(v))) {
        Ok(book) => book,
        Err(error) => {
            tracing::error!(%error,"Cannot freeze ranking placements");
            // A bounded backlog must remain recoverable after account storage
            // comes back, rather than preventing its own payout retries.
            match parse(previous) {
                Ok(book) => book,
                Err(_) => return,
            }
        }
    };
    let mut due = Vec::new();
    for (kind, tables) in &book.boards {
        for (target, table) in tables
            .iter()
            .filter(|(_, table)| !table.paid && now >= table.ends.saturating_add(GRACE))
        {
            for (index, row) in table.rows.iter().enumerate().take(prize_count(kind)) {
                if state
                    .accounts
                    .get(&row.id)
                    .is_some_and(|a| !paid(&a.save, kind, *target))
                {
                    due.push((kind.clone(), *target, index + 1));
                }
            }
        }
    }
    // Rotate the bounded attempt window by wall-clock seconds. A full bag or a
    // busy online room must not starve unrelated winners on later boards.
    if !due.is_empty() {
        let offset = now.div_euclid(1000).rem_euclid(due.len() as i64) as usize;
        due.rotate_left(offset);
    }
    for (kind, target, rank) in due.into_iter().take(32) {
        let table = &book.boards[&kind][&target];
        let protected = book.boards[&kind]
            .iter()
            .filter_map(|(id, table)| (!table.paid).then_some(*id))
            .collect();
        deliver_one(state, &kind, target, table, rank, now, &protected).await;
    }
    let mut changed = false;
    for (kind, tables) in &mut book.boards {
        for (target, table) in tables
            .iter_mut()
            .filter(|(_, table)| !table.paid && now >= table.ends.saturating_add(GRACE))
        {
            let mut complete = true;
            for row in table.rows.iter().take(prize_count(kind)) {
                match state.accounts.get(&row.id) {
                    None => changed |= table.forfeited.insert(row.id.clone()),
                    Some(account) => complete &= paid(&account.save, kind, *target),
                }
            }
            if complete {
                table.paid = true;
                changed = true;
            }
        }
    }
    if changed {
        match serde_json::to_value(&book)
            .map_err(anyhow::Error::from)
            .and_then(|v| state.save_runtime_document(DOCUMENT, &v))
        {
            Ok(()) => {}
            Err(error) => {
                tracing::error!(%error,"Ranking rewards are durable; publishing awarded history will retry")
            }
        }
    }
    // Escrow belongs to the account, not the retained period table. Keep
    // draining it even after its public history and receipt have expired.
    let mut pending: Vec<_> = state
        .accounts
        .iter()
        .filter(|a| escrow::pending(&a.save))
        .map(|a| a.user_id.clone())
        .collect();
    pending.sort();
    if !pending.is_empty() {
        let offset = now.div_euclid(1000).rem_euclid(pending.len() as i64) as usize;
        pending.rotate_left(offset);
    }
    for id in pending.into_iter().take(32) {
        drain_one(state, &id).await;
    }
}

fn reward_notice(player: &crate::state::OnlinePlayer) {
    let text = if escrow::pending(&player.save) {
        "Thưởng Phong Vân đã được lưu an toàn; phần còn chờ sẽ tự vào túi khi có chỗ."
    } else {
        "Đã nhận thưởng Phong Vân."
    };
    send_to_player(player, &json!({"op":"toast","text":text}));
}

async fn drain_one(state: &Arc<AppState>, id: &str) {
    let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    for room in rooms {
        let mut room = room.write().await;
        if room.formation_disconnects.values().any(|p| p.user_id == id) {
            return;
        }
        if room.social_runtime.contains_key("__combat_commit_pending") {
            if room.players.values().any(|p| p.user_id == id) {
                return;
            }
            continue;
        }
        if let Some(player) = room.players.get_mut(id) {
            let before = player.save.clone();
            let result =
                state.transact_player_state(player, |p| match escrow::drain(state, &mut p.save) {
                    Ok(changed) => (json!({"ok":true}), changed),
                    Err(error) => (json!({"ok":false,"why":error.to_string()}), false),
                });
            if (result.as_ref().is_ok_and(|v| v["ok"] == true)
                || result.as_ref().is_err_and(|error| error.published))
                && player.save != before
            {
                push_player_state(player, "rankings.reward", None);
                reward_notice(player);
            }
            return;
        }
    }
    if state.active_sessions.contains_key(id) || state.online_users.contains_key(id) {
        return;
    }
    // Avoid rewriting every account snapshot every tick while its bag is full.
    let ready = state.accounts.get(id).is_some_and(|account| {
        let mut proposed = account.save.clone();
        escrow::drain(state, &mut proposed).unwrap_or(false)
    });
    if !ready {
        return;
    }
    let _ = state.update_account_durable(id, |account| {
        if state.active_sessions.contains_key(id) || state.online_users.contains_key(id) {
            return Err(crate::state::AccountCommitError::Stale);
        }
        escrow::drain(state, &mut account.save).map_err(|error| {
            crate::state::AccountCommitError::Storage {
                published: false,
                error: error.to_string(),
            }
        })?;
        Ok(())
    });
}

fn prize_count(kind: &str) -> usize {
    if matches!(kind, "tusi" | "tong") {
        1
    } else if matches!(kind, "boss" | "hasat" | "dinh") {
        3
    } else {
        10
    }
}

#[cfg(test)]
#[path = "social_rank_settlement_tests.rs"]
mod tests;
