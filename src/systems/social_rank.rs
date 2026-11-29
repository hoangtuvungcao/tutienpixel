use crate::state::{get_realm_stats, AppState, OnlinePlayer, SectRecord};
use serde_json::{json, Value};

fn number(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or(0).max(0)
}

fn member<'a>(sects: &'a [SectRecord], id: &str) -> Option<&'a SectRecord> {
    sects
        .iter()
        .find(|s| s.chu_id == id || s.thanh_vien.iter().any(|m| m["id"] == id))
}

fn emblem<'a>(state: &'a AppState, s: &'a SectRecord) -> &'a str {
    s.co.get("bieuTuong")
        .and_then(Value::as_str)
        .unwrap_or_else(|| {
            state.world_data["Sect"]["BIEU_TUONG"][0]
                .as_str()
                .unwrap_or("kiem")
        })
}

pub(super) fn membership(state: &AppState, s: &SectRecord, id: &str) -> Value {
    let role = if s.chu_id == id {
        "tong_chu"
    } else {
        match s
            .thanh_vien
            .iter()
            .find(|m| m["id"] == id)
            .and_then(|m| m["chuc"].as_str())
        {
            Some("truong_lao" | "Trưởng Lão" | "Hộ Pháp") => "truong_lao",
            _ => "truyen_nhan",
        }
    };
    json!({"id":s.id,"ten":s.ten,"phe":s.phe,"pheTen":state.world_data["Sect"]["PHE"][&s.phe]["ten"],"bieuTuong":emblem(state,s),"chuc":state.world_data["Sect"]["PHE"][&s.phe]["chuc"][role]})
}

fn reputation(state: &AppState, s: &SectRecord, own: bool) -> Value {
    let rules = &state.world_data["Sect"]["UY_DANH"];
    let kn = number(&s.co, "kinhNghiem");
    let tmc = json!({"diem":number(&s.co["tmc"],"diem"),"nhanh":number(&s.co["tmc"],"nhanh"),"thang":number(&s.co["tmc"],"thang"),"hoa":number(&s.co["tmc"],"hoa"),"thua":number(&s.co["tmc"],"thua"),"voDich":number(&s.co["tmc"],"voDich")});
    let hasat = number(&s.co["sySach"], "haSat");
    let linhthu = json!({"thang":number(&s.co["linhThu"],"thang"),"hoa":number(&s.co["linhThu"],"hoa"),"thua":number(&s.co["linhThu"],"thua")});
    let phongdia = json!({"thuong":number(&s.co["phongDia"],"thuong"),"trung":number(&s.co["phongDia"],"trung"),"ha":number(&s.co["phongDia"],"ha")});
    let count = |stats: &Value, weights: &Value, keys: &[&str]| {
        keys.iter().fold(0_i64, |sum, key| {
            sum.saturating_add(number(stats, key).saturating_mul(number(weights, key)))
        })
    };
    let points = [
        kn / rules["KN_MOI_DIEM"].as_i64().unwrap_or(100).max(1),
        number(&tmc, "diem")
            .saturating_mul(number(rules, "TMC_MOI_DIEM"))
            .saturating_add(number(&tmc, "nhanh")),
        hasat.saturating_mul(number(rules, "HA_SAT")),
        count(&linhthu, &rules["LINH_THU"], &["thang", "hoa", "thua"]),
        count(&phongdia, &rules["PHONG_DIA"], &["thuong", "trung", "ha"]),
    ];
    json!({"id":s.id,"ten":s.ten,"chu":s.chu_ten,"so":s.thanh_vien.len(),"cap":s.cap,"capTen":state.world_data["Sect"]["CAP"][s.cap.clamp(1,3) as usize]["ten"],
        "phe":s.phe,"pheTen":state.world_data["Sect"]["PHE"][&s.phe]["ten"],"bieuTuong":emblem(state,s),"la":own,"uyDanh":points.iter().fold(0_i64,|sum,n|sum.saturating_add(*n)),
        "ct":{"kn":kn,"tmc":tmc,"haSat":hasat,"linhThu":linhthu,"phongDia":phongdia,"diem":points}})
}

/// Use the same authoritative Uy Danh order as the public guild board.
pub(super) fn sect_rank(state:&AppState,id:&str)->Option<usize>{
    let mut rows:Vec<_>=state.sects.iter().map(|s|reputation(state,&s,false)).collect();
    rows.sort_by(|a,b|number(b,"uyDanh").cmp(&number(a,"uyDanh")).then_with(||a["ten"].as_str().cmp(&b["ten"].as_str())).then_with(||a["id"].as_str().cmp(&b["id"].as_str())));
    rows.iter().position(|r|r["id"]==id).map(|i|i+1)
}

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const WEEK: i64 = 7 * DAY;
const VN: i64 = 7 * HOUR;
const MAX_SCORE: f64 = 9_007_199_254_740_991.0;
const LEDGER: &str = "svRankings";

#[path = "social_rank_settlement.rs"]
mod settlement;

pub(super) async fn tick_settlement(state: &std::sync::Arc<AppState>, now: i64) {
    settlement::tick(state, now).await;
}

pub(super) fn deletion_document(
    state: &AppState,
    now: i64,
) -> anyhow::Result<Option<(String, Value)>> {
    settlement::deletion_document(state, now)
}

#[derive(Clone, Copy)]
struct Period {
    id: i64,
    ends: i64,
    completed: i64,
}

fn period(kind: &str, now: i64) -> Option<Period> {
    let (span, anchor) = match kind {
        "boss" => (WEEK, 3 * DAY + 22 * HOUR - VN),
        "hasat" | "dinh" => (WEEK, 23 * HOUR - VN),
        "vetnut" | "daihoi" | "tusi" | "tong" => (WEEK, 3 * DAY + 23 * HOUR - VN),
        // TopChienTruong's first public closing: 2026-11-08 23:00 VN.
        "chientruong" => (28 * DAY, 1_791_734_400_000),
        "tmc" => {
            let anchor_day = 20_750; // 2026-10-24, in local calendar days.
            let last = (now + VN - 23 * HOUR).div_euclid(DAY);
            let count = |last: i64| {
                if last < anchor_day {
                    return 0;
                }
                let days = last - anchor_day + 1;
                let weeks = days / 7;
                let remainder = days % 7;
                weeks * 2
                    + (0..remainder)
                        .filter(|offset| {
                            [2, 6].contains(&((anchor_day + weeks * 7 + offset + 4) % 7))
                        })
                        .count() as i64
            };
            let completed = count(last);
            let id = if (now + VN).div_euclid(DAY) < anchor_day {
                -1
            } else {
                completed / 4
            };
            let next = (last + 1).max(anchor_day);
            let end_day = (next..next + 29)
                .find(|day| count(*day) >= (id.max(0) + 1) * 4)
                .unwrap_or(next + 28);
            return Some(Period {
                id,
                ends: end_day * DAY + 23 * HOUR - VN,
                completed: completed % 4,
            });
        }
        _ => return None,
    };
    let id = (now - anchor).div_euclid(span);
    Some(Period {
        id,
        ends: (id + 1) * span + anchor,
        completed: 0,
    })
}

fn positive(value: &Value) -> f64 {
    value
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(0.0)
        .min(MAX_SCORE)
}

fn bucket_mut<'a>(save: &'a mut Value, kind: &str, at: i64) -> Option<&'a mut Value> {
    let clock = period(kind, at)?;
    if kind == "tmc" && clock.id < 0 {
        return None;
    }
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if !save["flags"][LEDGER].is_object() {
        save["flags"][LEDGER] = json!({"version":1});
    }
    let board = &mut save["flags"][LEDGER][kind];
    if !board.is_object() {
        *board = json!({});
    }
    let old = board["current"]["period"].as_i64();
    if old.is_none() || old.is_some_and(|old| clock.id > old) {
        let previous = if old == Some(clock.id - 1) {
            board["current"].clone()
        } else {
            Value::Null
        };
        *board = json!({"current":{"period":clock.id,"score":0,"thang":0,"vd":0,"sources":{}},"previous":previous});
    }
    if board["current"]["period"].as_i64() == Some(clock.id) {
        return Some(&mut board["current"]);
    }
    if board["previous"]["period"].as_i64() == Some(clock.id) {
        return Some(&mut board["previous"]);
    }
    None
}

fn add_score(bucket: &mut Value, amount: f64) {
    bucket["score"] = json!((positive(&bucket["score"]) + amount).min(MAX_SCORE));
}

/// Called after the real HP debit inside the existing monster transaction.
/// Activity copies and training bosses must pass natural_spawn=false.
pub(super) fn record_boss_damage(
    save: &mut Value,
    kind: &str,
    natural_spawn: bool,
    actual_hp_loss: f64,
    now: i64,
) -> bool {
    if !natural_spawn
        || !matches!(
            kind,
            "than_thu_xich_long" | "linh_ho_tran_son" | "song_duc_ma_bao"
        )
        || !actual_hp_loss.is_finite()
        || actual_hp_loss <= 0.0
    {
        return false;
    }
    let Some(bucket) = bucket_mut(save, "boss", now) else {
        return false;
    };
    add_score(bucket, actual_hp_loss.min(MAX_SCORE));
    true
}

/// Reconcile an authoritative cumulative encounter checkpoint, so recovery,
/// repeated shared checkpoints, and retries never count the same damage twice.
pub(super) fn record_encounter_damage(save: &mut Value, player: &str, session: &Value) -> bool {
    let Some(encounter) = session["id"].as_str().filter(|id| !id.is_empty()) else {
        return false;
    };
    if session["kind"] != "huthien" {
        return false;
    }
    let mut changed = false;
    for row in session["rankingDamage"]
        .as_object()
        .into_iter()
        .flat_map(|m| m.values())
    {
        let Some(at) = row["at"].as_i64() else {
            continue;
        };
        let total = positive(&row["totals"][player]);
        if total <= 0.0 {
            continue;
        }
        let Some(bucket) = bucket_mut(save, "dinh", at) else {
            continue;
        };
        if !bucket["sources"].is_object() {
            bucket["sources"] = json!({});
        }
        let old = positive(&bucket["sources"][encounter]);
        if total > old {
            add_score(bucket, total - old);
            bucket["sources"][encounter] = json!(total);
            changed = true;
        }
    }
    changed
}

pub(super) fn record_encounter_hit(
    session: &mut Value,
    player: &str,
    kind: &str,
    loss: f64,
    now: i64,
) {
    if session["kind"] != "huthien"
        || session["stage"] != 3
        || !matches!(kind, "htd_hu_anh" | "htd_dinh")
        || !loss.is_finite()
        || loss <= 0.0
    {
        return;
    }
    let key = period("dinh", now).unwrap().id.to_string();
    if !session["rankingDamage"].is_object() {
        session["rankingDamage"] = json!({});
    }
    let row = &mut session["rankingDamage"][key];
    if !row.is_object() {
        *row = json!({"at":now,"totals":{}});
    }
    row["at"] = json!(now);
    row["totals"][player] = json!((positive(&row["totals"][player]) + loss).min(MAX_SCORE));
}

/// Only real opposing players in the same admitted encounter may enter a
/// human-kill board. Training NPCs never call or satisfy this boundary.
pub(super) fn record_activity_kill(
    killer: &mut OnlinePlayer,
    victim: &OnlinePlayer,
    now: i64,
) -> bool {
    if killer.id == victim.id
        || killer.id != killer.user_id
        || victim.id != victim.user_id
        || !victim.downed
        || !victim.hp.is_finite()
        || victim.hp > 0.0
        || killer.downed
        || !killer.hp.is_finite()
        || killer.hp <= 0.0
    {
        return false;
    }
    let a = &killer.save["svActivity"];
    let b = &victim.save["svActivity"];
    let Some(encounter) = a["id"].as_str().filter(|id| !id.is_empty()) else {
        return false;
    };
    let kind = match a["kind"].as_str() {
        Some("huthien") => "hasat",
        Some("chientruong") => "chientruong",
        Some("tmc") => "tmc",
        Some("vetnut") => "vetnut",
        _ => return false,
    };
    if a["active"] != true
        || b["active"] != true
        || a["id"] != b["id"]
        || a["kind"] != b["kind"]
        || a["done"] == true
        || b["done"] == true
        || a["spectator"] == true
        || b["spectator"] == true
        || a["abandoned"] == true
        || b["abandoned"] == true
        || now < a["start"].as_i64().unwrap_or(0)
        || now < b["start"].as_i64().unwrap_or(0)
        || now < a["readyAt"].as_i64().unwrap_or(0)
        || now < b["readyAt"].as_i64().unwrap_or(0)
        || now >= a["end"].as_i64().unwrap_or(0)
        || now >= b["end"].as_i64().unwrap_or(0)
        || killer.map_id != victim.map_id
        || killer.khu != victim.khu
        || a["map"].as_str() != Some(killer.map_id.as_str())
        || a["khu"].as_u64() != Some(killer.khu as u64)
        || b["map"].as_str() != Some(victim.map_id.as_str())
        || b["khu"].as_u64() != Some(victim.khu as u64)
        || !a["members"].as_array().is_some_and(|m| {
            m.iter().any(|v| v["id"] == killer.id) && m.iter().any(|v| v["id"] == victim.id)
        })
        || !b["members"].as_array().is_some_and(|m| {
            m.iter().any(|v| v["id"] == killer.id) && m.iter().any(|v| v["id"] == victim.id)
        })
        || (matches!(kind, "hasat" | "tmc")
            && (killer.sect_id.as_deref().is_none_or(str::is_empty)
                || victim.sect_id.as_deref().is_none_or(str::is_empty)
                || killer.sect_id == victim.sect_id))
    {
        return false;
    }
    let receipt = if matches!(kind, "chientruong" | "vetnut") {
        format!("{encounter}:{}", victim.id)
    } else {
        // A real raid changes the native knockdown deadline to its escalating
        // revival timer after this hook. Keep the original fatal-event stamp
        // so replaying that same death cannot acquire a second receipt.
        let fatal = if kind == "hasat" {
            b["roster"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|m| {
                    m["id"] == victim.id && m["lastDown"].as_i64() == Some(victim.downed_until_ms)
                })
                .and_then(|m| m["deathStamp"].as_i64())
                .unwrap_or(victim.downed_until_ms)
        } else {
            victim.downed_until_ms
        };
        format!("{encounter}:{}:{fatal}", victim.id)
    };
    let Some(bucket) = bucket_mut(&mut killer.save, kind, now) else {
        return false;
    };
    if !bucket["sources"].is_object() {
        bucket["sources"] = json!({});
    }
    if bucket["sources"].get(&receipt).is_some() {
        return false;
    }
    bucket["sources"][receipt] = json!(true);
    add_score(bucket, 1.0);
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn record_tournament_result(
    save: &mut Value,
    receipt: &str,
    bracket: &str,
    wins: u32,
    rank: u32,
    champion: bool,
    team_mode: bool,
    entrants: usize,
    at: i64,
) -> bool {
    if bracket != "truc_co" || receipt.is_empty() || wins == 0 {
        return false;
    }
    let placement = if champion {
        1
    } else if rank == 2 {
        2
    } else if matches!(rank, 3 | 4) {
        3
    } else {
        0
    };
    let bonus = if placement == 0 || rank == 0 {
        0.0
    } else {
        let prize = if team_mode {
            [0.0, 50.0, 25.0, 15.0][placement]
        } else {
            [0.0, 100.0, 50.0, 30.0][placement]
        };
        (prize * (entrants as f64 / 16.0).min(1.0)).round()
    };
    let Some(bucket) = bucket_mut(save, "daihoi", at) else {
        return false;
    };
    if !bucket["sources"].is_object() {
        bucket["sources"] = json!({});
    }
    if bucket["sources"].get(receipt).is_some() {
        return false;
    }
    bucket["sources"][receipt] = json!(true);
    // Match wins are their own durable rewards; the final placement receipt
    // carries total wins solely to qualify its bonus, without counting twice.
    add_score(bucket, if rank == 0 { wins as f64 * 10.0 } else { bonus });
    if rank == 0 {
        bucket["thang"] = json!(number(bucket, "thang").saturating_add(wins as i64));
    }
    if champion && rank > 0 {
        bucket["vd"] = json!(number(bucket, "vd").saturating_add(1));
    }
    true
}

struct RankedPlayer {
    id: String,
    name: String,
    save: Value,
}

fn metric<'a>(save: &'a Value, kind: &str, id: i64) -> Option<&'a Value> {
    ["current", "previous"]
        .into_iter()
        .map(|key| &save["flags"][LEDGER][kind][key])
        .find(|value| value["period"].as_i64() == Some(id))
}

fn score_board(
    state: &AppState,
    players: &[RankedPlayer],
    own: &str,
    kind: &str,
    now: i64,
) -> Value {
    let clock = period(kind, now).unwrap();
    let field = if kind == "boss" { "dmg" } else { "so" };
    let mut scores: Vec<_> = players
        .iter()
        .filter_map(|p| {
            let bucket = metric(&p.save, kind, clock.id)?;
            let score = positive(&bucket["score"]);
            (score > 0.0).then_some((p, score, bucket))
        })
        .collect();
    scores.sort_by(|(a, sa, _), (b, sb, _)| {
        sb.total_cmp(sa)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    let own_index = scores.iter().position(|(p, _, _)| p.id == own);
    let rows: Vec<_> = scores
        .iter()
        .map(|(p, score, _)| {
            let mut row = json!({"id":p.id,"ten":p.name,"la":p.id==own});
            row[field] = json!(score);
            row
        })
        .collect();
    let mut result = json!({"ds":rows,"hang":own_index.map(|i|i+1),"chotLuc":clock.ends});
    result[field] = json!(own_index.map(|i| scores[i].1).unwrap_or(0.0));
    if kind == "tmc" {
        result["daQua"] = json!(clock.completed);
    }
    if kind == "daihoi" {
        result["thang"] = json!(own_index.map(|i| number(scores[i].2, "thang")).unwrap_or(0));
        result["vd"] = json!(own_index.map(|i| number(scores[i].2, "vd")).unwrap_or(0));
    }
    // A stale score bucket alone is not proof that prizes were paid.
    let previous = settlement::awarded_rows(state, kind, clock.id - 1, own);
    match kind {
        "chientruong" => result["kyTruoc"] = json!(previous),
        "tmc" => result["dotTruoc"] = json!(previous),
        "hasat" | "dinh" | "vetnut" | "daihoi" => result["tuanTruoc"] = json!(previous),
        _ => {}
    }
    if kind == "boss" {
        let mut holders: Vec<_> = players
            .iter()
            .filter_map(|p| {
                let title = &p.save["flags"]["top_boss_ngoi"];
                (title["han"].as_i64().unwrap_or(0) > now)
                    .then_some((p, title["han"].as_i64().unwrap_or(0)))
            })
            .collect();
        holders.sort_by(|(a, ha), (b, hb)| hb.cmp(ha).then_with(|| a.id.cmp(&b.id)));
        result["ngoi"] = holders
            .first()
            .map(|(p, until)| json!({"ten":p.name,"la":p.id==own,"han":until}))
            .unwrap_or(Value::Null);
    }
    result
}

fn title_holders(state: &AppState, players: &[RankedPlayer], own: &str, now: i64) -> Value {
    let mut result = json!({});
    for (key, title) in state.game_data["DanhHieu"]["PHONG_VAN"]
        .as_object()
        .into_iter()
        .flatten()
    {
        let Some(title) = title.as_str() else {
            continue;
        };
        let mut holders: Vec<_> = players
            .iter()
            .filter_map(|p| {
                let until = p.save["flags"]["danhHieuHan"]
                    .as_array()?
                    .iter()
                    .filter(|v| v["id"] == title)
                    .filter_map(|v| v["han"].as_i64())
                    .filter(|until| *until > now)
                    .max()?;
                Some((p, until))
            })
            .collect();
        holders.sort_by(|(a, ha), (b, hb)| hb.cmp(ha).then_with(|| a.id.cmp(&b.id)));
        result[key] = holders
            .first()
            .map(|(p, until)| json!({"id":p.id,"ten":p.name,"la":p.id==own,"han":until}))
            .unwrap_or(Value::Null);
    }
    result
}

fn tournament_honor(document: &Value, bracket: &str, own: &str) -> Value {
    let mut winners = Vec::new();
    for key in ["current", "previous"] {
        let session = &document[key];
        let board = &session["brackets"][bracket];
        let Some(champion) = board["champion"].as_str().filter(|_| board["done"] == true) else {
            continue;
        };
        let ids: Vec<_> = board["teams"][champion]
            .as_array()
            .map(|v| v.iter().filter_map(Value::as_str).collect())
            .unwrap_or_else(|| vec![champion]);
        let names: Vec<_> = ids
            .iter()
            .filter_map(|id| {
                board["entrants"]
                    .as_array()?
                    .iter()
                    .find(|e| e["id"] == *id)?["name"]
                    .as_str()
            })
            .collect();
        if names.is_empty() {
            continue;
        }
        winners.push(json!({"nguoi":names.join(" · "),"la":ids.contains(&own),"luc":session["schedule"]["ends"]}));
    }
    winners.sort_by(|a, b| b["luc"].as_i64().cmp(&a["luc"].as_i64()));
    let mut current = winners
        .first()
        .cloned()
        .unwrap_or_else(|| json!({"nguoi":null,"la":false}));
    current["cu"] = json!(winners.into_iter().skip(1).collect::<Vec<_>>());
    current
}

fn ladder_honor(document: &Value, own: &str) -> Value {
    // The lobby has a single ladder slot; show the common Tán Tu board and
    // identify that board explicitly rather than silently mixing nine paths.
    let board = &document["boards"]["tan"];
    let history = board["history"].as_array().cloned().unwrap_or_default();
    let mut rows: Vec<_> = history.iter().filter_map(|row| {
        Some(json!({"nguoi":row["ten"].as_str()?,"luc":row["ngay"].as_i64()?.saturating_add(1)*DAY+22*HOUR-VN}))
    }).collect();
    rows.sort_by(|a, b| b["luc"].as_i64().cmp(&a["luc"].as_i64()));
    let champion = board["champion"].as_str();
    let belongs = board["seats"].as_array().is_some_and(|seats| {
        seats.iter().any(|seat| {
            seat["id"] == own && seat["human"] == true && seat["name"].as_str() == champion
        })
    });
    let mut result = json!({"nguoi":champion,"la":belongs,"phu":"Chiến Bảng Tán Tu","cu":rows.iter().skip(1).take(29).collect::<Vec<_>>()});
    if let Some(row) = rows.first() {
        result["luc"] = row["luc"].clone();
    }
    result
}

pub(super) fn handle(state: &AppState, p: &OnlinePlayer, cmd: &str, payload: &Value) -> Value {
    handle_at(state, p, cmd, payload, AppState::now_ms())
}

fn handle_at(state: &AppState, p: &OnlinePlayer, cmd: &str, payload: &Value, now: i64) -> Value {
    let sects: Vec<SectRecord> = state.sects.iter().map(|s| s.value().clone()).collect();
    let mut saved = Vec::new();
    let mut players:Vec<Value>=state.accounts.iter().filter(|a|a.has_char).map(|a| {
        let (save,appearance)=if a.user_id==p.user_id {(&p.save,&p.appearance)}else{(&a.save,&a.appearance)};
        let name=appearance.get("name").and_then(Value::as_str).filter(|name|!name.is_empty()).unwrap_or("Tu sĩ");
        saved.push(RankedPlayer{id:a.user_id.clone(),name:name.into(),save:save.clone()});
        let realm=save.get("realm").and_then(Value::as_str).unwrap_or("pham_nhan");
        let realm_order=state.game_data["REALMS"].as_array().and_then(|a|a.iter().position(|r|r["id"]==realm)).unwrap_or(0);
        let exp=save.get("exp").and_then(Value::as_f64).filter(|v|v.is_finite()&&*v>=0.0).unwrap_or(0.0);
        json!({"id":a.user_id,"ten":name,"name":name,"realm":realm,"canhGioi":get_realm_stats(realm).name,"exp":exp,
            "tong":member(&sects,&a.user_id).map(|s|membership(state,s,&a.user_id)),"online":state.online_users.contains_key(&a.user_id),"la":a.user_id==p.user_id,"realmOrder":realm_order})
    }).collect();
    // Cultivation progress is ordered by realm, then progress within that
    // realm. Quest kill counters are unrelated to a cultivator's standing.
    players.sort_by(|a, b| {
        b["realmOrder"]
            .as_u64()
            .cmp(&a["realmOrder"].as_u64())
            .then_with(|| {
                b["exp"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .total_cmp(&a["exp"].as_f64().unwrap_or(0.0))
            })
            .then_with(|| a["ten"].as_str().cmp(&b["ten"].as_str()))
            .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
    });
    for (index, row) in players.iter_mut().enumerate() {
        row["hang"] = json!(index + 1);
        row.as_object_mut().unwrap().remove("realmOrder");
    }
    if cmd == "xephang.tusi" {
        let query = payload.get("ten").and_then(Value::as_str).unwrap_or("");
        return match players
            .iter()
            .find(|row| row["ten"].as_str() == Some(query))
        {
            Some(row) => {
                let mut row = row.clone();
                row["ok"] = json!(true);
                row
            }
            None => json!({"ok":false,"why":"Không tìm thấy tu sĩ ấy."}),
        };
    }
    let own_sect = member(&sects, &p.user_id).map(|s| s.id.as_str());
    let mut guilds: Vec<Value> = sects
        .iter()
        .map(|s| reputation(state, s, own_sect == Some(&s.id)))
        .collect();
    guilds.sort_by(|a, b| {
        number(b, "uyDanh")
            .cmp(&number(a, "uyDanh"))
            .then_with(|| a["ten"].as_str().cmp(&b["ten"].as_str()))
            .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
    });
    let player_rank = players.iter().position(|v| v["la"] == true).map(|i| i + 1);
    let sect_rank = guilds.iter().position(|v| v["la"] == true).map(|i| i + 1);
    if cmd == "vinhdanh.xem" {
        let tournament = state.runtime_document("tournaments").unwrap_or(Value::Null);
        let ladder = state.runtime_document("ladder").unwrap_or(Value::Null);
        let mut honors = vec![
            (
                "dh_luyen_khi",
                tournament_honor(&tournament, "luyen_khi", &p.user_id),
            ),
            (
                "dh_truc_co",
                tournament_honor(&tournament, "truc_co", &p.user_id),
            ),
            ("phong_van", settlement::honor(state, "tusi", &p.user_id)),
            ("tong_mon", settlement::honor(state, "tong", &p.user_id)),
            ("chien_bang", ladder_honor(&ladder, &p.user_id)),
        ];
        return json!({"ok":true,"muc":honors.iter_mut().map(|(id,row)|{row["id"]=json!(id);row.clone()}).collect::<Vec<_>>(),"capNhat":now});
    }
    let mut result = json!({"ok":true,"tuSi":players,"tongMon":guilds,"hangTuSi":player_rank,"hangTong":sect_rank,"uyDanhTong":sect_rank.map(|i|guilds[i-1]["uyDanh"].clone()),"capNhat":now,"danhHieu":title_holders(state,&saved,&p.user_id,now)});
    for (kind, field) in [
        ("boss", "boss"),
        ("hasat", "haSat"),
        ("dinh", "dinh"),
        ("chientruong", "chienTruong"),
        ("tmc", "tmc"),
        ("vetnut", "vetNut"),
        ("daihoi", "daiHoi"),
    ] {
        result[field] = score_board(state, &saved, &p.user_id, kind, now);
    }
    result
}

#[cfg(test)]
#[path = "social_rank_tests.rs"]
mod completion_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::ServerConfig, state::test_support};

    #[test]
    fn ranks_expose_public_ui_fields_and_sort_real_progress_without_a_synthetic_score() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        for (name, realm, exp, kills) in [
            ("Lower", "luyen_khi_10", 1_000_000, 1_000_000),
            ("Higher", "truc_co_1", 0, 0),
        ] {
            let account = state.create_or_get_guest(name, &ServerConfig::default());
            let mut account = state.accounts.get_mut(&account.user_id).unwrap();
            account.has_char = true;
            account.appearance["name"] = json!(name);
            account.save["realm"] = json!(realm);
            account.save["exp"] = json!(exp);
            account.save["kills"] = json!(kills);
            if name == "Higher" {
                p.id = account.user_id.clone();
                p.user_id = account.user_id.clone();
                p.save = account.save.clone();
                p.appearance = account.appearance.clone();
            }
        }
        let before = p.save.clone();
        let result = handle(&state, &p, "xephang.xem", &json!({}));
        assert_eq!(result["tuSi"][0]["ten"], "Higher");
        assert_eq!(result["hangTuSi"], 1);
        assert!(result["tongMon"].is_array());
        assert_eq!(
            result["tuSi"][0]["canhGioi"],
            get_realm_stats("truc_co_1").name
        );
        assert_eq!(p.save, before);
        assert_eq!(
            handle(&state, &p, "xephang.tusi", &json!({"ten":"Lower"}))["hang"],
            2
        );
        assert_eq!(
            handle(&state, &p, "xephang.tusi", &json!({"ten":"Unknown"}))["ok"],
            false
        );
        let honor = handle(&state, &p, "vinhdanh.xem", &json!({}));
        assert!(
            honor["muc"][2]["nguoi"].is_null(),
            "current rank is not a closed title award"
        );
        assert!(honor["muc"][0]["nguoi"].is_null());
    }
}
