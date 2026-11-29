//! Public Tuesday/Saturday guild calendar. The event ledger and participant
//! transitions commit together; the ordinary TMC core owns actual combat.
use super::*;
use chrono::Datelike;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

#[path = "social_activity_tmc_schedule_draw.rs"]
mod draw;

const DOCUMENT: &str = "tmc_public_calendar";
const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
const VN: i64 = 7 * HOUR;
const BETWEEN_MATCHES: i64 = 30_000;
const MAX_MATCHES: usize = 32;
const REWARDS: &str = "tmcCalendarRewards";

fn hash(text: &str) -> u64 {
    let bytes = Sha256::digest(text.as_bytes());
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}

fn calendar(now: i64) -> Value {
    let today = (now + VN).div_euclid(DAY);
    for day in today..today + 8 {
        let weekday = (day + 4).rem_euclid(7);
        if ![2, 6].contains(&weekday) {
            continue;
        }
        let start = day * DAY + 21 * HOUR - VN;
        let end = start + if weekday == 6 { 2_400_000 } else { 1_800_000 };
        if now >= end {
            continue;
        }
        return json!({"id":format!("tmc:{start}"),"day":day,"bayGio":now,"ngay":if weekday==6{"Thứ Bảy"}else{"Thứ Ba"},
            "moDangKyLuc":start-900_000,"batDauLuc":start,"ketThucLuc":end,
            "giaiDoan":if now<start-900_000{"NGHI"}else if now<start{"DANG_KY"}else{"DANG_DAU"},
            "theThuc":if weekday==6{"bang"}else{"thuysi"}});
    }
    unreachable!("two public TMC sessions each week")
}

fn current_event(state: &AppState) -> Option<Value> {
    state
        .runtime_document(DOCUMENT)?
        .get("current")
        .filter(|e| e.is_object())
        .cloned()
}

fn guild_index(event: &Value, id: &str) -> Option<usize> {
    event["guilds"]
        .as_array()?
        .iter()
        .position(|g| g["id"] == id)
}

fn roster_member<'a>(event: &'a Value, id: &str) -> Option<&'a Value> {
    event["guilds"]
        .as_array()?
        .iter()
        .flat_map(|g| g["roster"].as_array().into_iter().flatten())
        .find(|m| m["id"] == id)
}

fn eligible_scheduled(state: &AppState, p: &OnlinePlayer, now: i64) -> bool {
    if p.id != p.user_id
        || !state.accounts.contains_key(&p.user_id)
        || !state.active_sessions.contains_key(&p.user_id)
        || p.tx.is_closed()
        || state
            .online_users
            .get(&p.id)
            .is_none_or(|r| r.value() != &(p.map_id.clone(), p.khu))
        || guild_member(state, p, now).is_none()
        || !p.hp.is_finite()
        || p.hp <= 0.0
        || p.downed
    {
        return false;
    }
    let mut free = p.clone();
    // Local practice cannot consume an independently scheduled guild event.
    if managed(p) && p.save[SAVE]["active"] != true {
        free.save[SAVE] = Value::Null;
    }
    free.save["flags"]["activity_daily"]["tmc"] = Value::Null;
    allowed(state, &free, spec("tmc").unwrap(), now).is_ok()
}

fn admission(state: &AppState, players: &HashMap<String, OnlinePlayer>, now: i64) -> Value {
    let cal = calendar(now);
    let mut guilds = BTreeMap::<String, Vec<Value>>::new();
    for p in players
        .values()
        .filter(|p| eligible_scheduled(state, p, now))
    {
        let Some((guild, role)) = guild_member(state, p, now) else {
            continue;
        };
        guilds.entry(guild).or_default().push(json!({"id":p.id,"name":p.name,"role":role,
            "power":power(state,p),"return":{"mapId":p.map_id,"khu":p.khu,"tx":(p.x/32.).floor(),"ty":(p.y/32.).floor()}}));
    }
    let mut rows: Vec<_> = guilds.into_iter().filter(|(_, members)| members.len() >= MIN_GUILD)
        .map(|(id, mut members)| {
            members.sort_by(|a,b| a["id"].as_str().cmp(&b["id"].as_str()));
            json!({"id":id,"ten":state.sects.get(&id).map(|s|s.ten.clone()).unwrap_or_default(),
                "roster":members,"diem":0,"thang":0,"hoa":0,"thua":0,"luot":0,"hs":0,"ha":0,"byes":0,
                "gd":"thuysi","capId":null,"nghiToi":now+3_000,"loai":false,"xong":false})
        }).collect();
    rows.sort_by_key(|g| hash(&format!("{}:{}", cal["id"], g["id"])));
    let group_mode = cal["theThuc"] == "bang" && rows.len() >= 8;
    let ids: Vec<_> = rows
        .iter()
        .filter_map(|g| g["id"].as_str().map(str::to_owned))
        .collect();
    let groups = if group_mode {
        draw::groups(&ids)
    } else {
        vec![]
    };
    for (i, g) in rows.iter_mut().enumerate() {
        g["order"] = json!(i);
        g["gd"] = json!(if group_mode { "bang" } else { "thuysi" });
        if let Some(index) = groups
            .iter()
            .position(|ids| ids.iter().any(|id| g["id"] == *id))
        {
            g["bangId"] = json!(index + 1);
        }
    }
    json!({"id":cal["id"],"calendar":cal,"guilds":rows,"groups":groups,"phase":if group_mode{"bang"}else{"thuysi"},
        "round":0,"nextAt":now+3_000,"matches":[],"pendingMatches":[],"bracketRounds":[],"seeds":[],"done":false,"startedAt":now,
        "lobbyKhu":2_000_000+hash(cal["id"].as_str().unwrap_or(""))%900_000_000,"heartbeat":now})
}

fn waiting_save(state: &AppState, event: &Value, id: &str, save: &mut Value, now: i64) {
    let Some(m) = roster_member(event, id) else {
        return;
    };
    if withdrawn(save, event) {
        return;
    }
    let original = m["return"].clone();
    let dest = if event["done"] == true {
        original.clone()
    } else {
        json!({"mapId":"tmc_cho","khu":event["lobbyKhu"],"tx":18,"ty":18})
    };
    if event["done"] == true && save[SAVE]["scheduledTmc"] != true {
        return;
    }
    save[SAVE] = json!({"human":true,"guildTeams":true,"scheduledTmc":true,
        "eventId":event["id"],"kind":"tmc","id":format!("{}:wait:{id}",event["id"].as_str().unwrap_or("")),
        "active":event["done"]!=true,"phase":if event["done"]==true{"eventDone"}else{"waiting"},
        "map":"tmc_cho","khu":event["lobbyKhu"],"start":event["startedAt"],"end":event["calendar"]["ketThucLuc"],
        "stage":0,"stageName":"Tông Môn Chiến · Phòng Chờ","members":[],"roster":[],"teams":[],"lineups":[],
        "results":[],"scores":[0,0],"mobs":[],"objectives":[],"done":event["done"]==true,"rewarded":true,
        "spectator":true,"return":original,"pendingWarp":dest,"revision":1,"settledAt":now});
    let _ = state;
}

fn grant_pending(state: &AppState, save: &mut Value) -> bool {
    let rows: Vec<_> = save["flags"][REWARDS]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, r)| r["claimed"] != true)
        .map(|(key, row)| (key.clone(), row.clone()))
        .collect();
    let mut changed = false;
    for (receipt, row) in rows {
        let Some(items) = row["items"].as_array() else {
            continue;
        };
        let mut proposal = save.clone();
        let fits = items.iter().all(|item| {
            let Some(id) = item["id"].as_str() else {
                return false;
            };
            let Some(n) = item["n"]
                .as_u64()
                .filter(|n| *n > 0 && *n <= u32::MAX as u64)
            else {
                return false;
            };
            if !super::super::super::can_add_item(state, &proposal, id, n as u32) {
                return false;
            }
            add_bag_item(&mut proposal, id, n as u32);
            true
        });
        if fits {
            proposal["flags"][REWARDS][&receipt]["claimed"] = json!(true);
            *save = proposal;
            changed = true;
        }
    }
    changed
}

fn reward_receipt(save: &mut Value, receipt: &str, event: &Value, items: Vec<Value>) {
    if items.is_empty() || save["flags"][REWARDS].get(receipt).is_some() {
        return;
    }
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if !save["flags"][REWARDS].is_object() {
        save["flags"][REWARDS] = json!({});
    }
    save["flags"][REWARDS][receipt] = json!({"event":event["id"],"items":items,"claimed":false});
}

fn groups(event: &Value) -> Vec<Vec<String>> {
    serde_json::from_value(event["groups"].clone()).unwrap_or_default()
}

fn withdrawn(save: &Value, event: &Value) -> bool {
    save["flags"]["tmcWithdrawn"][event["id"].as_str().unwrap_or("")] == true
}

fn best_session(event: &Value, entry: &Value, saves: &HashMap<String, Value>) -> Value {
    let mut best = entry["session"].clone();
    for s in saves
        .values()
        .map(|s| &s[SAVE])
        .filter(|s| s["eventId"] == event["id"] && s["id"] == entry["id"] && s["roster"].is_array())
    {
        if s["revision"].as_u64().unwrap_or(0) >= best["revision"].as_u64().unwrap_or(0) {
            best = s.clone();
        }
    }
    for s in saves
        .values()
        .filter_map(|s| s["flags"]["tmcMatchFinals"].get(entry["id"].as_str().unwrap_or("")))
    {
        if s["eventId"] == event["id"]
            && s["done"] == true
            && s["revision"].as_u64().unwrap_or(0) >= best["revision"].as_u64().unwrap_or(0)
        {
            best = s.clone();
        }
    }
    best
}

fn knockout_winner(session: &Value) -> usize {
    if let Some(side) = session["winnerSide"].as_u64().filter(|s| *s < 2) {
        return side as usize;
    }
    if let Some(result) = session["results"]
        .as_array()
        .and_then(|r| r.last())
        .and_then(Value::as_str)
    {
        if result == "a" {
            return 0;
        }
        if result == "b" {
            return 1;
        }
    }
    let counts = alive_counts(session);
    if counts[0] != counts[1] {
        return usize::from(counts[1] > counts[0]);
    }
    let mut hp = [0_f64; 2];
    for m in session["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["selected"] == true && m["alive"] == true && m["abandoned"] != true)
    {
        if let Some(side) = m["side"].as_u64().filter(|s| *s < 2) {
            hp[side as usize] += m["hpRatio"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0);
        }
    }
    if (hp[0] * 1000.).round() != (hp[1] * 1000.).round() {
        return usize::from(hp[1] > hp[0]);
    }
    (hash(session["id"].as_str().unwrap_or("")) % 2) as usize
}

fn guild_match_credit(
    sects: &mut [crate::state::SectRecord],
    session: &Value,
) -> anyhow::Result<()> {
    let (points, winner) = scores(session);
    for side in 0..2 {
        let Some(sect) = sects
            .iter_mut()
            .find(|s| session["teams"][side]["id"] == s.id)
        else {
            continue;
        };
        let receipt = format!("tmc:{}", session["id"].as_str().unwrap_or(""));
        if sect.co.is_null() {
            sect.co = json!({});
        }
        let won = winner == Some(side);
        let draw = winner.is_none();
        let week = week_id(session["start"].as_i64().unwrap_or(0));
        if !sect.co["tmcWeeks"].is_object() {
            sect.co["tmcWeeks"] = json!({});
        }
        if !sect.co["tmcWeeks"][&week].is_object() {
            sect.co["tmcWeeks"][&week] = json!({"diem":0,"thang":0,"hoa":0,"thua":0,"receipts":{}});
        }
        let bucket = &mut sect.co["tmcWeeks"][&week];
        if bucket["receipts"][&receipt] != true {
            for (key, amount) in [
                ("diem", points[side]),
                ("thang", u64::from(won)),
                ("hoa", u64::from(draw)),
                ("thua", u64::from(!won && !draw)),
            ] {
                bucket[key] = json!(bucket[key]
                    .as_u64()
                    .unwrap_or(0)
                    .checked_add(amount)
                    .ok_or_else(|| anyhow::anyhow!("TMC weekly score overflow"))?);
            }
            bucket["receipts"][&receipt] = json!(true);
        }
        let mut weeks: Vec<_> = sect.co["tmcWeeks"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        weeks.sort();
        for expired in weeks.iter().take(weeks.len().saturating_sub(8)) {
            sect.co["tmcWeeks"].as_object_mut().unwrap().remove(expired);
        }
        if sect.co["combatRewardReceipts"][&receipt] == true {
            continue;
        }
        for key in ["combatRewardReceipts", "tmc"] {
            if sect.co[key].is_null() {
                sect.co[key] = json!({});
            }
        }
        sect.quy = sect
            .quy
            .checked_add(if won {
                10_000
            } else if draw {
                5_000
            } else {
                0
            })
            .ok_or_else(|| anyhow::anyhow!("TMC treasury overflow"))?;
        for (key, amount) in [
            ("diem", points[side]),
            ("thang", u64::from(won)),
            ("hoa", u64::from(draw)),
            ("thua", u64::from(!won && !draw)),
        ] {
            sect.co["tmc"][key] = json!(sect.co["tmc"][key]
                .as_u64()
                .unwrap_or(0)
                .checked_add(amount)
                .ok_or_else(|| anyhow::anyhow!("TMC score overflow"))?);
        }
        sect.co["combatRewardReceipts"][&receipt] = json!(true);
    }
    Ok(())
}

fn settle_matches(
    state: &AppState,
    event: &mut Value,
    saves: &mut HashMap<String, Value>,
    sects: &mut [crate::state::SectRecord],
    now: i64,
) -> anyhow::Result<()> {
    let count = event["matches"].as_array().map_or(0, Vec::len);
    for i in 0..count {
        let entry = event["matches"][i].clone();
        if entry["done"] == true {
            continue;
        }
        let mut session = best_session(event, &entry, saves);
        if session["done"] != true && now >= session["end"].as_i64().unwrap_or(i64::MAX) {
            if session["phase"] == "battle" {
                resolve_round(&mut session, now, true);
            }
            let n = session["stagePlan"].as_array().map_or(3, Vec::len);
            while session["results"].as_array().map_or(0, Vec::len) < n {
                session["results"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("hoa"));
            }
            finish(&mut session, now);
        }
        event["matches"][i]["session"] = session.clone();
        if session["done"] != true {
            continue;
        }
        let (points, win) = scores(&session);
        let winner = if entry["gd"] == "nhanh" {
            Some(knockout_winner(&session))
        } else {
            win
        };
        event["matches"][i]["done"] = json!(true);
        event["matches"][i]["winner"] = winner
            .map(|side| entry[if side == 0 { "a" } else { "b" }].clone())
            .unwrap_or(Value::Null);
        event["matches"][i]["finishedAt"] = json!(now);
        for side in 0..2 {
            let gid = entry[if side == 0 { "a" } else { "b" }]
                .as_str()
                .unwrap_or("");
            let Some(gi) = guild_index(event, gid) else {
                continue;
            };
            let kills = session["roster"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| m["side"] == side)
                .filter_map(|m| m["kills"].as_i64())
                .sum::<i64>();
            let deaths = session["roster"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| m["side"] == side)
                .filter_map(|m| m["deaths"].as_i64())
                .sum::<i64>();
            let g = &mut event["guilds"][gi];
            for (key, n) in [
                ("luot", 1),
                ("diem", points[side] as i64),
                ("thang", i64::from(winner == Some(side))),
                ("hoa", i64::from(winner.is_none())),
                ("thua", i64::from(winner.is_some() && winner != Some(side))),
                ("ha", kills),
                ("hs", kills - deaths),
            ] {
                g[key] = json!(g[key].as_i64().unwrap_or(0) + n);
            }
            g["capId"] = Value::Null;
            g["nghiToi"] = json!(now + BETWEEN_MATCHES);
            if entry["gd"] == "nhanh" && winner != Some(side) {
                g["loai"] = json!(true);
                g["gd"] = json!("phu");
                g["xong"] = json!(g["luot"].as_u64().unwrap_or(0) >= 5);
                g["placement"] = entry["K"].clone();
                g["chang"] = json!(format!("Top {}", entry["K"].as_u64().unwrap_or(0)));
            }
            if entry["gd"] == "phu" {
                g["xong"] = json!(g["luot"].as_u64().unwrap_or(0) >= 5);
            }
        }
        guild_match_credit(sects, &session)?;
        for m in session["roster"].as_array().into_iter().flatten() {
            let Some(id) = m["id"].as_str() else { continue };
            if let Some(save) = saves.get_mut(id) {
                if m["played"] == true && m["abandoned"] != true {
                    let n = if win.is_none() {
                        6
                    } else if m["side"].as_u64() == win.map(|n| n as u64) {
                        10
                    } else {
                        3
                    };
                    reward_receipt(
                        save,
                        session["id"].as_str().unwrap_or(""),
                        event,
                        vec![json!({"id":"chien_huan","n":n})],
                    );
                }
                if save[SAVE]["id"] == session["id"] {
                    waiting_save(state, event, id, save, now);
                }
                // The canonical event now owns this final. Drop the temporary
                // per-account copy in this same atomic commit.
                if let Some(finals) = save["flags"]["tmcMatchFinals"].as_object_mut() {
                    finals.remove(session["id"].as_str().unwrap_or(""));
                }
            }
        }
        if entry["gd"] != "phu" {
            event["nextAt"] = json!(now + BETWEEN_MATCHES);
        }
    }
    Ok(())
}

fn new_match(
    state: &AppState,
    event: &Value,
    a: &str,
    b: &str,
    now: i64,
    serial: usize,
    room: &mut MapRoom,
    saves: &mut HashMap<String, Value>,
) -> Value {
    let id = format!(
        "{}:match:{}",
        event["id"].as_str().unwrap_or(""),
        serial + 1
    );
    let mut roster = vec![];
    let mut teams = vec![];
    for (side, gid) in [a, b].iter().enumerate() {
        let g = &event["guilds"][guild_index(event, gid).unwrap()];
        teams.push(json!({"id":gid,"name":g["ten"]}));
        for m in g["roster"].as_array().into_iter().flatten() {
            let mut m = m.clone();
            m["guild"] = json!(gid);
            m["side"] = json!(side);
            m["alive"] = json!(true);
            m["selected"] = json!(false);
            m["abandoned"] = json!(m["id"]
                .as_str()
                .and_then(|id| saves.get(id))
                .is_none_or(|s| withdrawn(s, event)));
            m["kills"] = json!(0);
            m["deaths"] = json!(0);
            m["damage"] = json!(0);
            m["lastSeen"] = json!(now);
            m["hpRatio"] = json!(1.);
            m["played"] = json!(false);
            roster.push(m);
        }
    }
    let k = event["roundK"]
        .as_u64()
        .map(|n| n as usize)
        .unwrap_or_else(|| {
            event["seeds"]
                .as_array()
                .map_or(0, Vec::len)
                .checked_next_power_of_two()
                .unwrap_or(0)
        });
    let round = event["round"].as_u64().unwrap_or(1);
    let name = match event["phase"].as_str() {
        Some("nhanh") => match k {
            2 => "Chung kết".to_owned(),
            4 => "Bán kết".to_owned(),
            8 => "Tứ kết".to_owned(),
            _ => format!("Vòng {k}"),
        },
        Some("bang") => format!(
            "Vòng bảng · Bảng {}",
            event["guilds"][guild_index(event, a).unwrap()]["bangId"]
        ),
        Some("phu") => "Bảng phụ".to_owned(),
        _ => format!("Lượt {round}/5"),
    };
    let plan = if event["phase"] == "bang" || event["phase"] == "nhanh" && k > 8 {
        vec![3]
    } else {
        vec![1, 2, 3]
    };
    let mut lineups = vec![lineup(&roster, 0), lineup(&roster, 1)];
    if event["phase"] == "nhanh" {
        for (side, team) in lineups.iter_mut().enumerate() {
            team[2] = roster
                .iter()
                .filter(|m| m["side"] == side)
                .filter_map(|m| m["id"].as_str().map(str::to_owned))
                .collect();
        }
    }
    let mut s = json!({"id":id,"kind":"tmc","human":true,"guildTeams":true,"scheduledTmc":true,"eventId":event["id"],
        "stagePlan":plan,"matchNo":event["round"],"tenVong":name,"active":true,"training":false,"map":"san_dau_vip",
        "khu":1_000_000+hash(&id)%900_000_000,"start":now,"end":(now+8*60_000).min(event["calendar"]["ketThucLuc"].as_i64().unwrap_or(now)),
        "stage":1,"members":roster.iter().map(|m|json!({"id":m["id"],"name":m["name"],"guild":m["guild"]})).collect::<Vec<_>>(),
        "roster":roster,"teams":teams,"lineups":lineups,"results":[],"scores":[0,0],"winnerSide":null,
        "done":false,"won":false,"revision":1,"heartbeatAt":now,"mobs":[],"objectives":[],"progress":0});
    for m in s["roster"].as_array().unwrap() {
        if let Some(id) = m["id"].as_str() {
            if let Some(save) = saves.get_mut(id) {
                save[SAVE] = s.clone();
                save[SAVE]["return"] =
                    json!({"mapId":"tmc_cho","khu":event["lobbyKhu"],"tx":18,"ty":18});
                save[SAVE]["rewarded"] = json!(false);
                if let Some(p) = room.players.get_mut(id) {
                    p.save = save.clone();
                }
            }
        }
    }
    let first = s["stagePlan"][0].as_u64().unwrap_or(1) as usize;
    start_round(room, &mut s, first, now);
    for m in s["roster"].as_array().unwrap() {
        if let Some(id) = m["id"].as_str() {
            if let Some(p) = room.players.get(id) {
                saves.insert(id.to_owned(), p.save.clone());
            } else if let Some(save) = saves.get_mut(id) {
                project_save(save, id, &s);
                save[SAVE]["pendingWarp"] = destination(&s, id);
            }
        }
    }
    let _ = state;
    json!({"id":id,"a":a,"b":b,"gd":event["phase"],"round":event["round"],"K":k,"done":false,"session":s})
}

fn live_match_count(event: &Value) -> usize {
    event["matches"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["done"] != true)
        .count()
}

fn bracket_match(event: &mut Value, round: usize, id: Value) {
    if !event["bracketRounds"].is_array() {
        event["bracketRounds"] = json!([]);
    }
    let rounds = event["bracketRounds"].as_array_mut().unwrap();
    while rounds.len() < round {
        rounds.push(json!([]));
    }
    if round > 0 {
        rounds[round - 1].as_array_mut().unwrap().push(id);
    }
}

fn start_pending(
    state: &AppState,
    event: &mut Value,
    room: &mut MapRoom,
    saves: &mut HashMap<String, Value>,
    now: i64,
) {
    if now >= event["calendar"]["ketThucLuc"].as_i64().unwrap_or(0) {
        return;
    }
    let mut space = MAX_MATCHES.saturating_sub(live_match_count(event));
    let queued = event["pendingMatches"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    event["pendingMatches"] = json!([]);
    for request in queued {
        if space == 0 {
            event["pendingMatches"]
                .as_array_mut()
                .unwrap()
                .push(request);
            continue;
        }
        let (Some(a), Some(b)) = (request["a"].as_str(), request["b"].as_str()) else {
            continue;
        };
        let mut stage = event.clone();
        stage["phase"] = request["gd"].clone();
        stage["round"] = request["round"].clone();
        stage["roundK"] = request["K"].clone();
        let serial = event["matches"].as_array().map_or(0, Vec::len);
        let m = new_match(state, &stage, a, b, now, serial, room, saves);
        for gid in [a, b] {
            if let Some(i) = guild_index(event, gid) {
                event["guilds"][i]["capId"] = m["id"].clone();
                event["guilds"][i]["tenVong"] = m["session"]["tenVong"].clone();
            }
        }
        if request["gd"] == "nhanh" {
            bracket_match(
                event,
                request["round"].as_u64().unwrap_or(1) as usize,
                m["id"].clone(),
            );
        }
        event["matches"].as_array_mut().unwrap().push(m);
        space -= 1;
    }
}

fn advance(
    state: &AppState,
    event: &mut Value,
    room: &mut MapRoom,
    saves: &mut HashMap<String, Value>,
    now: i64,
) {
    if event["done"] == true
        || event["mainDone"] == true
        || event["matches"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|m| m["done"] != true && m["gd"] != "phu")
        || event["pendingMatches"]
            .as_array()
            .is_some_and(|q| !q.is_empty())
        || (now < event["nextAt"].as_i64().unwrap_or(0)
            && now < event["calendar"]["ketThucLuc"].as_i64().unwrap_or(0))
    {
        return;
    }
    let mut pairs = vec![];
    match event["phase"].as_str().unwrap_or("") {
        "thuysi" => {
            let round = event["round"].as_u64().unwrap_or(0) as usize;
            if round >= 5 || event["guilds"].as_array().map_or(0, Vec::len) < 2 {
                event["done"] = json!(true);
                return;
            }
            let played = event["matches"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|m| Some((m["a"].as_str()?.to_owned(), m["b"].as_str()?.to_owned())))
                .collect::<Vec<_>>();
            let rows = event["guilds"].as_array().unwrap().clone();
            for (a, b) in draw::swiss_pairs(&rows, &played, round) {
                if let Some(b) = b {
                    pairs.push((a, b));
                } else if let Some(i) = guild_index(event, &a) {
                    for (key, n) in [("byes", 1), ("luot", 1), ("diem", 5), ("thang", 1)] {
                        event["guilds"][i][key] =
                            json!(event["guilds"][i][key].as_u64().unwrap_or(0) + n);
                    }
                }
            }
            event["round"] = json!(round + 1);
        }
        "bang" => {
            let round = event["round"].as_u64().unwrap_or(0) as usize;
            if round < 3 {
                pairs = draw::group_pairs(&groups(event), round);
                event["round"] = json!(round + 1);
            } else {
                let rows = event["guilds"].as_array().unwrap().clone();
                let results = event["matches"].as_array().unwrap().clone();
                let seeds = draw::qualifiers(&groups(event), &rows, &results);
                event["groupRows"] = json!(rows);
                event["seeds"] = json!(seeds);
                event["bracketK"] = json!(seeds.len().next_power_of_two());
                event["phase"] = json!("nhanh");
                event["round"] = json!(0);
                for g in event["guilds"].as_array_mut().unwrap() {
                    g["loai"] = json!(!event_seed_contains(&seeds, g));
                    g["gd"] = json!(if g["loai"] == true { "phu" } else { "nhanh" });
                    g["xong"] = json!(g["loai"] == true && g["luot"].as_u64().unwrap_or(0) >= 5);
                }
                advance(state, event, room, saves, now);
                return;
            }
        }
        "nhanh" => {
            let mut seeds: Vec<String> =
                serde_json::from_value(event["seeds"].clone()).unwrap_or_default();
            let round = event["round"].as_u64().unwrap_or(0);
            if round > 0 {
                seeds = event["matches"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|m| m["gd"] == "nhanh" && m["round"] == round)
                    .filter_map(|m| m["winner"].as_str().map(str::to_owned))
                    .collect();
                event["seeds"] = json!(seeds);
            }
            if seeds.len() < 2 {
                if let Some(winner) = seeds.first() {
                    event["champion"] = json!(winner);
                    if let Some(i) = guild_index(event, winner) {
                        event["guilds"][i]["placement"] = json!(1);
                        event["guilds"][i]["chang"] = json!("Vô địch");
                        event["guilds"][i]["xong"] = json!(true);
                    }
                }
                event["mainDone"] = json!(true);
                return;
            }
            if now >= event["calendar"]["ketThucLuc"].as_i64().unwrap_or(0) {
                return;
            }
            let grouping = if round == 0 { groups(event) } else { vec![] };
            for (a, b) in draw::bracket_pairs(&seeds, &grouping) {
                if let Some(b) = b {
                    pairs.push((a, b));
                } else {
                    let bye_id = format!("{}:bye:{round}:{a}", event["id"].as_str().unwrap_or(""));
                    event["matches"].as_array_mut().unwrap().push(json!({"id":bye_id,"a":a,"b":null,"winner":a,"gd":"nhanh","round":round+1,"done":true,"bye":true}));
                    bracket_match(event, round as usize + 1, json!(bye_id));
                }
            }
            event["round"] = json!(round + 1);
        }
        _ => {
            event["done"] = json!(true);
            return;
        }
    }
    if pairs.is_empty() {
        event["nextAt"] = json!(now);
        return;
    }
    if !event["pendingMatches"].is_array() {
        event["pendingMatches"] = json!([]);
    }
    let phase = event["phase"].clone();
    let round = event["round"].clone();
    let k = event["seeds"]
        .as_array()
        .map_or(0, Vec::len)
        .checked_next_power_of_two()
        .unwrap_or(0);
    for (a, b) in pairs {
        event["pendingMatches"]
            .as_array_mut()
            .unwrap()
            .push(json!({"a":a,"b":b,"gd":phase,"round":round,"K":k}));
    }
    start_pending(state, event, room, saves, now);
}

fn event_seed_contains(seeds: &[String], guild: &Value) -> bool {
    seeds.iter().any(|id| guild["id"] == *id)
}

fn advance_side_pool(
    state: &AppState,
    event: &mut Value,
    room: &mut MapRoom,
    saves: &mut HashMap<String, Value>,
    now: i64,
) {
    if event["done"] == true
        || event["groups"].as_array().is_none_or(|g| g.is_empty())
        || now >= event["calendar"]["ketThucLuc"].as_i64().unwrap_or(0)
    {
        return;
    }
    let mut rows: Vec<_> = event["guilds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|g| {
            g["loai"] == true
                && g["luot"].as_u64().unwrap_or(0) < 5
                && g["capId"].is_null()
                && now >= g["nghiToi"].as_i64().unwrap_or(0)
        })
        .cloned()
        .collect();
    rows.sort_by_key(|g| {
        (
            g["luot"].as_u64().unwrap_or(0),
            g["nghiToi"].as_i64().unwrap_or(0),
            g["order"].as_u64().unwrap_or(0),
        )
    });
    rows.truncate(MAX_MATCHES.saturating_sub(live_match_count(event)) * 2);
    // Knockout elimination chooses the side pool; it must not exclude these
    // admitted guilds from the generic Swiss draw helper.
    for row in &mut rows {
        row["loai"] = json!(false);
    }
    let played = event["matches"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| Some((m["a"].as_str()?.to_owned(), m["b"].as_str()?.to_owned())))
        .collect::<Vec<_>>();
    let round = event["sideRound"].as_u64().unwrap_or(0) + 1;
    if !rows.is_empty() {
        event["sideRound"] = json!(round);
    }
    for (a, b) in draw::swiss_pairs(&rows, &played, round as usize) {
        if let Some(b) = b {
            let mut side_event = event.clone();
            side_event["phase"] = json!("phu");
            side_event["round"] = json!(round);
            let serial = event["matches"].as_array().unwrap().len();
            let m = new_match(state, &side_event, &a, &b, now, serial, room, saves);
            for gid in [&a, &b] {
                if let Some(i) = guild_index(event, gid) {
                    event["guilds"][i]["capId"] = m["id"].clone();
                    event["guilds"][i]["tenVong"] = m["session"]["tenVong"].clone();
                }
            }
            event["matches"].as_array_mut().unwrap().push(m);
        } else if let Some(i) = guild_index(event, &a) {
            let g = &mut event["guilds"][i];
            for key in ["byes", "luot"] {
                g[key] = json!(g[key].as_u64().unwrap_or(0) + 1);
            }
            g["nghiToi"] = json!(now + BETWEEN_MATCHES);
            g["xong"] = json!(g["luot"].as_u64().unwrap_or(0) >= 5);
        }
    }
    if event["mainDone"] == true
        && event["guilds"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|g| g["loai"] != true || g["luot"].as_u64().unwrap_or(0) >= 5)
        && event["matches"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|m| m["done"] == true)
    {
        event["done"] = json!(true);
    }
}

fn placement_rewards(
    event: &mut Value,
    saves: &mut HashMap<String, Value>,
    sects: &mut [crate::state::SectRecord],
) {
    if event["done"] != true || event["placementPaid"] == true {
        return;
    }
    for g in event["guilds"].as_array().into_iter().flatten() {
        let place = g["placement"].as_u64().unwrap_or(0);
        let renown = match place {
            1 => 150,
            2 => 100,
            4 => 60,
            8 => 40,
            16.. => 20,
            _ => 0,
        };
        if renown > 0 {
            if let Some(sect) = sects.iter_mut().find(|s| g["id"] == s.id) {
                let key = format!("tmc-placement:{}", event["id"].as_str().unwrap_or(""));
                if sect.co["combatRewardReceipts"][&key] != true {
                    if sect.co["tmc"].is_null() {
                        sect.co["tmc"] = json!({});
                    }
                    sect.co["tmc"]["nhanh"] =
                        json!(sect.co["tmc"]["nhanh"].as_u64().unwrap_or(0) + renown);
                    if place == 1 {
                        sect.co["tmc"]["voDich"] =
                            json!(sect.co["tmc"]["voDich"].as_u64().unwrap_or(0) + 1);
                    }
                    sect.co["combatRewardReceipts"][&key] = json!(true);
                }
            }
        }
    }
    // A group winner receives the published flying chest once, irrespective
    // of later knockout results. Ownership persists even when the bag is full.
    for group in groups(event) {
        let base = event["groupRows"].as_array().cloned().unwrap_or_default();
        let results: Vec<_> = event["matches"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["gd"] == "bang")
            .cloned()
            .collect();
        let rows = draw::group_standings(&group, &base, &results);
        if let Some(winner) = rows.first() {
            for m in winner["roster"].as_array().into_iter().flatten() {
                if let Some(save) = m["id"].as_str().and_then(|id| saves.get_mut(id)) {
                    reward_receipt(
                        save,
                        &format!(
                            "{}:group:{}",
                            event["id"].as_str().unwrap_or(""),
                            winner["id"].as_str().unwrap_or("")
                        ),
                        event,
                        vec![json!({"id":"ruong_phi_hanh","n":1})],
                    );
                }
            }
        }
    }
    event["placementPaid"] = json!(true);
}

/// Called by the non-overlapping global housekeeping task. It holds guild
/// order before room order and never acquires rooms from an account closure.
pub(in super::super) async fn tick_global(state: &Arc<AppState>, now: i64) {
    let before = state.runtime_document(DOCUMENT);
    let cal = calendar(now);
    let active = before
        .as_ref()
        .and_then(|d| d["current"].as_object())
        .is_some_and(|e| e.get("done") != Some(&json!(true)));
    let start = cal["batDauLuc"].as_i64().unwrap_or(i64::MAX);
    if !active && (now < start || now >= cal["ketThucLuc"].as_i64().unwrap_or(0)) {
        return;
    }
    if before
        .as_ref()
        .is_some_and(|d| d["current"]["id"] == cal["id"] && d["current"]["done"] == true)
    {
        return;
    }
    if before
        .as_ref()
        .is_some_and(|d| now < d["current"]["heartbeat"].as_i64().unwrap_or(0) + 1_000)
    {
        return;
    }
    let Ok(_market) = state.market_lock.try_lock() else {
        return;
    };
    let mut arcs: Vec<_> = state
        .rooms
        .iter()
        .map(|r| (r.key().clone(), r.value().clone()))
        .collect();
    arcs.sort_by(|a, b| a.0.cmp(&b.0));
    let mut guards = vec![];
    for (_, arc) in arcs {
        guards.push(arc.write_owned().await);
    }
    let mut room = if let Some(room) = guards.first() {
        (**room).clone()
    } else {
        state.get_or_create_room("tmc_cho", 1).read().await.clone()
    };
    room.players = guards
        .iter()
        .flat_map(|r| {
            r.players
                .iter()
                .filter(move |(id, p)| {
                    id.as_str() == p.id
                        && p.map_id == r.map_id
                        && p.khu == r.khu
                        && state
                            .online_users
                            .get(*id)
                            .is_none_or(|at| at.value() == &(p.map_id.clone(), p.khu))
                })
                .map(|(id, p)| (id.clone(), p.clone()))
        })
        .collect();
    let mut buffers = vec![];
    for (id, p) in &mut room.players {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let actual = std::mem::replace(&mut p.tx, tx);
        buffers.push((id.clone(), actual, rx));
    }
    let mut players: Vec<_> = room.players.values().cloned().collect();
    let mut document = before
        .clone()
        .unwrap_or_else(|| json!({"revision":0,"current":null,"previous":null}));
    let result = state.transact_combat_accounts_state(&mut players, |players, saves, sects| {
        anyhow::ensure!(
            state.runtime_document(DOCUMENT) == before,
            "Stale TMC calendar transaction"
        );
        for p in players.iter() {
            saves.insert(p.id.clone(), p.save.clone());
        }
        room.players = players.iter().map(|p| (p.id.clone(), p.clone())).collect();
        if document["current"]["id"] != cal["id"] && document["current"]["done"] != false {
            document["previous"] = document["current"].clone();
            document["current"] = admission(state, &room.players, now);
            let event = &document["current"];
            for g in event["guilds"].as_array().into_iter().flatten() {
                for m in g["roster"].as_array().into_iter().flatten() {
                    if let Some(id) = m["id"].as_str() {
                        if let Some(save) = saves.get_mut(id) {
                            if !save.is_object() {
                                *save = json!({});
                            }
                            if save.get(SAVE).is_none() {
                                save[SAVE] = Value::Null;
                            }
                            waiting_save(state, event, id, save, now);
                        }
                    }
                }
            }
        }
        let event = &mut document["current"];
        settle_matches(state, event, saves, sects, now)?;
        for p in room.players.values_mut() {
            if let Some(save) = saves.get(&p.id) {
                p.save = save.clone();
            }
        }
        start_pending(state, event, &mut room, saves, now);
        advance(state, event, &mut room, saves, now);
        advance_side_pool(state, event, &mut room, saves, now);
        if now >= event["calendar"]["ketThucLuc"].as_i64().unwrap_or(0) {
            event["done"] = json!(true);
        }
        placement_rewards(event, saves, sects);
        if event["done"] == true {
            for g in event["guilds"].as_array().into_iter().flatten() {
                for m in g["roster"].as_array().into_iter().flatten() {
                    if let Some(id) = m["id"].as_str() {
                        if let Some(save) = saves.get_mut(id) {
                            waiting_save(state, event, id, save, now);
                        }
                    }
                }
            }
        }
        for save in saves.values_mut() {
            grant_pending(state, save);
        }
        for p in room.players.values_mut() {
            if let Some(save) = saves.get(&p.id) {
                p.save = save.clone();
            }
        }
        for p in players.iter_mut() {
            if let Some(updated) = room.players.get(&p.id) {
                *p = updated.clone();
            }
        }
        event["heartbeat"] = json!(now);
        document["revision"] = json!(document["revision"].as_u64().unwrap_or(0) + 1);
        Ok(vec![(DOCUMENT.into(), document.clone())])
    });
    if result.is_err() {
        return;
    }
    let mut committed: HashMap<_, _> = players.into_iter().map(|p| (p.id.clone(), p)).collect();
    for (id, actual, mut rx) in buffers {
        if let Some(p) = committed.get_mut(&id) {
            p.tx = actual.clone();
            while let Ok(packet) = rx.try_recv() {
                let _ = actual.send(packet);
            }
        }
    }
    for r in &mut guards {
        let (map, khu) = (r.map_id.clone(), r.khu);
        for (id, p) in &mut r.players {
            if p.map_id != map
                || p.khu != khu
                || state
                    .online_users
                    .get(id)
                    .is_some_and(|at| at.value() != &(p.map_id.clone(), p.khu))
            {
                continue;
            }
            if let Some(updated) = committed.remove(id) {
                *p = updated;
            }
        }
    }
    for r in &mut guards {
        let ids: Vec<_> = r
            .players
            .values()
            .filter(|p| p.save[SAVE]["scheduledTmc"] == true)
            .map(|p| p.id.clone())
            .collect();
        for id in ids {
            let packet = native_status(state, r, &r.players[&id], now);
            let p = r.players.get_mut(&id).unwrap();
            if let Some(packet) = packet {
                send_to_player(p, &packet);
            }
            push_player_state(p, "tmc.calendar", None);
        }
    }
}

pub(super) fn tick_rewards(state: &AppState, room: &mut MapRoom) {
    if !room.players.values().any(|p| {
        p.save["flags"][REWARDS]
            .as_object()
            .is_some_and(|rows| rows.values().any(|r| r["claimed"] != true))
    }) {
        return;
    }
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        for p in room.players.values_mut() {
            if grant_pending(state, &mut p.save) {
                push_player_state(p, "tmc.pendingReward", None);
            }
        }
        return;
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let mut changed = false;
    for p in draft.room.players.values_mut() {
        if grant_pending(state, &mut p.save) {
            push_player_state(p, "tmc.pendingReward", None);
            changed = true;
        }
    }
    if changed {
        draft.publish(state, room, "tmc.pendingReward");
    }
}

pub(in super::super) fn recover_save(state: &AppState, save: &mut Value, id: &str, now: i64) {
    let Some(event) = current_event(state) else {
        return;
    };
    if roster_member(&event, id).is_none() || withdrawn(save, &event) {
        return;
    }
    if let Some(entry) = event["matches"]
        .as_array()
        .into_iter()
        .flatten()
        .rev()
        .find(|m| {
            m["done"] != true
                && m["session"]["roster"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|m| m["id"] == id)
        })
    {
        let s = &entry["session"];
        if save[SAVE]["id"] != s["id"] {
            save[SAVE] = s.clone();
            save[SAVE]["return"] =
                json!({"mapId":"tmc_cho","khu":event["lobbyKhu"],"tx":20,"ty":15});
            save[SAVE]["pendingWarp"] = destination(s, id);
        }
        project_save(save, id, s);
    } else if save[SAVE]["eventId"] != event["id"]
        || event["done"] == true && save[SAVE]["active"] == true
    {
        if save.get(SAVE).is_none() {
            save[SAVE] = Value::Null;
        }
        waiting_save(state, &event, id, save, now);
    }
    grant_pending(state, save);
}

fn ranked_rows(event: &Value) -> Vec<Value> {
    let mut rows = event["guilds"].as_array().cloned().unwrap_or_default();
    rows.sort_by(|a, b| {
        b["diem"]
            .as_i64()
            .cmp(&a["diem"].as_i64())
            .then(b["hs"].as_i64().cmp(&a["hs"].as_i64()))
            .then(b["ha"].as_i64().cmp(&a["ha"].as_i64()))
            .then(a["order"].as_u64().cmp(&b["order"].as_u64()))
    });
    for (i, g) in rows.iter_mut().enumerate() {
        g["hang"] = json!(i + 1);
        g["gd"] = json!(g["gd"].as_str().unwrap_or("").to_uppercase());
    }
    rows
}

fn group_projection(event: &Value) -> Value {
    if groups(event).is_empty() {
        return Value::Null;
    }
    let rows = event["groupRows"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| event["guilds"].as_array().cloned().unwrap_or_default());
    let results: Vec<_> = event["matches"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["gd"] == "bang")
        .cloned()
        .collect();
    let groups:Vec<_>=groups(event).iter().enumerate().map(|(i,ids)|{let ds=draw::group_standings(ids,&rows,&results);let done=results.iter().filter(|m|m["done"]==true&&ids.iter().any(|id|m["a"]==*id)).count();json!({"id":i+1,"xong":event["phase"]!="bang","daXong":done,"tran":if ids.len()==3{3}else{6},"ds":ds})}).collect();
    let rounds:Vec<_>=event["bracketRounds"].as_array().into_iter().flatten().map(|ids|ids.as_array().into_iter().flatten().filter_map(|id|event["matches"].as_array()?.iter().find(|m|m["id"]==*id)).map(|m|json!({"id":m["id"],"a":m["a"],"b":m["b"],"qua":m["winner"],"dang":m["done"]!=true})).collect::<Vec<_>>()).collect();
    let bracket = if event["phase"] == "nhanh" || !rounds.is_empty() {
        json!({"K":event["bracketK"],"voDich":event["champion"],"vong":rounds})
    } else {
        Value::Null
    };
    json!({"bang":groups,"nhanh":bracket})
}

fn week_id(now: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp_millis(now.saturating_add(VN))
        .map(|date| {
            let week = date.iso_week();
            format!("{:04}-W{:02}", week.year(), week.week())
        })
        .unwrap_or_default()
}

pub(super) fn board(state: &AppState, p: &OnlinePlayer, now: i64) -> Option<Value> {
    if managed(p) && p.save[SAVE]["scheduledTmc"] != true {
        return None;
    }
    let week = week_id(now);
    let guild = sect_id(state, p);
    let mut rows:Vec<_>=state.sects.iter().filter(|s|s.co["tmcWeeks"][&week].is_object()).map(|s|{
        let bucket=&s.co["tmcWeeks"][&week];
        json!({"id":s.id,"ten":s.ten,"diem":bucket["diem"],"thang":bucket["thang"],"hoa":bucket["hoa"],"thua":bucket["thua"]})
    }).collect();
    rows.sort_by(|a, b| {
        b["diem"]
            .as_u64()
            .cmp(&a["diem"].as_u64())
            .then(a["id"].as_str().cmp(&b["id"].as_str()))
    });
    for (i, row) in rows.iter_mut().enumerate() {
        row["hang"] = json!(i + 1);
    }
    let mine = rows
        .iter()
        .find(|r| r["id"].as_str() == guild.as_deref())
        .cloned();
    Some(json!({"local":false,"tuan":week,"ds":rows,"cuaToi":mine}))
}

pub(super) fn native_status(
    state: &AppState,
    room: &MapRoom,
    p: &OnlinePlayer,
    now: i64,
) -> Option<Value> {
    if managed(p) && p.save[SAVE]["scheduledTmc"] != true {
        return None;
    }
    let cal = calendar(now);
    let event = current_event(state).filter(|e| {
        e["id"] == cal["id"] || p.save[SAVE]["active"] == true && p.save[SAVE]["eventId"] == e["id"]
    });
    let previous = state.runtime_document(DOCUMENT).and_then(|d| {
        let key = if d["current"]["done"] == true
            && event.as_ref().is_none_or(|e| e["id"] != d["current"]["id"])
        {
            "current"
        } else {
            "previous"
        };
        d.get(key).filter(|old| old.is_object()).cloned()
    });
    let guild = sect_id(state, p);
    let mine = event
        .as_ref()
        .and_then(|e| {
            e["guilds"]
                .as_array()?
                .iter()
                .find(|g| g["id"].as_str() == guild.as_deref())
        })
        .cloned();
    let mut lich = event.as_ref().map(|e| e["calendar"].clone()).unwrap_or(cal);
    lich["bayGio"] = json!(now);
    if event.as_ref().is_some_and(|e| e["done"] == true) {
        lich["giaiDoan"] = json!("XONG");
    }
    let all_caps = spectators::caps(state, room, now);
    let caps: Vec<_> = all_caps
        .iter()
        .cloned()
        .filter(|c| c["local"] != true)
        .map(|mut cap| {
            // The personal duel panel indexes results by stage, whereas the
            // public list renders every entry as a decided result.
            cap["ketQua"] = json!(cap["ketQua"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|result| matches!(result.as_str(), Some("a" | "b" | "hoa")))
                .cloned()
                .collect::<Vec<_>>());
            cap
        })
        .collect();
    if event.is_none()
        && caps.is_empty()
        && p.save[SAVE]["scheduledTmc"] != true
        && all_caps.iter().any(|c| c["local"] == true)
    {
        return None;
    }
    let toi=mine.as_ref().map(|g|json!({"id":g["id"],"daGhiDanh":true,"duTuCach":g["roster"].as_array().map_or(0,Vec::len),"duocTinh":event.as_ref().is_some_and(|e|roster_member(e,&p.id).is_some()),
        "capId":g["capId"],"trongSan":p.map_id=="san_dau_vip"&&p.save[SAVE]["active"]==true,"trongCho":p.map_id=="tmc_cho",
        "loai":false,"xong":event.as_ref().is_some_and(|e|e["done"]==true)||g["xong"]==true,
        "luot":g["luot"],"diem":g["diem"],"toiDa":5,"nghiToi":g["nghiToi"],"gd":g["gd"].as_str().unwrap_or("").to_uppercase(),"bangId":g["bangId"],"tenVong":g["tenVong"]}));
    let mode = event
        .as_ref()
        .map(|e| {
            json!(if groups(e).is_empty() {
                "thuysi"
            } else {
                "bang"
            })
        })
        .unwrap_or_else(|| lich["theThuc"].clone());
    Some(
        json!({"op":"tmc","act":"state","serverNow":now,"local":false,"lich":lich,"ky":event.as_ref().map(|e|e["id"].clone()),
        "theThuc":mode,"chotSo":event.is_some(),"xong":event.as_ref().is_some_and(|e|e["done"]==true),
        "duocGhiDanh":false,"duocHuy":false,"minimumGuild":3,"maximumGuild":10,"toi":toi,"xemDuoc":!caps.is_empty(),"soCap":caps.len(),"caps":caps,
        "xem":if p.save[SAVE]["tmcViewer"]==true&&p.save[SAVE]["active"]==true {json!({"capId":p.save[SAVE]["id"]})}else{Value::Null},
        "tongs":event.as_ref().map(ranked_rows).unwrap_or_default(),"bang":event.as_ref().map(group_projection),
        "bangTruoc":previous.as_ref().map(|p|json!({"ngay":p["calendar"]["ngay"],"ds":ranked_rows(p),"bang":group_projection(p)})),"session":current(state,p,now)}),
    )
}

pub(super) fn command(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    now: i64,
) -> Option<Value> {
    if !matches!(
        action,
        "vao" | "mo" | "ghiDanh" | "huy" | "roi" | "thoiXem" | "nhan" | "nhanThuong"
    ) {
        return None;
    }
    if room.players.get(id).is_some_and(|p| {
        managed(p) && p.save[SAVE]["scheduledTmc"] != true && p.save[SAVE]["active"] == true
    }) {
        return None;
    }
    let event = current_event(state)?;
    if roster_member(&event, id).is_none() {
        if action == "ghiDanh"
            && now
                >= event["calendar"]["moDangKyLuc"]
                    .as_i64()
                    .unwrap_or(i64::MAX)
            && now < event["calendar"]["ketThucLuc"].as_i64().unwrap_or(0)
        {
            return Some(fail("Không cần ghi danh — đúng 21:00 mọi tông có từ 3 thành viên đủ tư cách đang online tự vào Phòng Chờ."));
        }
        return None;
    }
    let p = room.players.get_mut(id)?;
    if matches!(action, "roi" | "huy" | "thoiXem") {
        let back = roster_member(&event, id).unwrap()["return"].clone();
        p.save[SAVE]["active"] = json!(false);
        p.save["flags"]["tmcWithdrawn"][event["id"].as_str().unwrap_or("")] = json!(true);
        p.save[SAVE]["pendingWarp"] = back;
        return Some(json!({"ok":true,"toast":"Đã rời kỳ Tông Môn Chiến."}));
    }
    if matches!(action, "nhan" | "nhanThuong") {
        grant_pending(state, &mut p.save);
        return Some(json!({"ok":true,"qua":[]}));
    }
    recover_save(state, &mut p.save, id, now);
    if p.save[SAVE]["active"] == true {
        p.save[SAVE]["pendingWarp"] = if p.save[SAVE]["phase"] == "waiting" {
            json!({"mapId":"tmc_cho","khu":event["lobbyKhu"],"tx":18,"ty":18})
        } else {
            destination(&p.save[SAVE], id)
        };
    }
    Some(json!({"ok":true,"rejoined":true}))
}

pub(in super::super) fn map_definition(map: &str) -> Option<Value> {
    (map=="tmc_cho").then(||json!({"id":"tmc_cho","name":"Phòng Chờ Tông Môn Chiến","width":36,"height":27,
        "safe":true,"noPvp":true,"noFly":true,"private":true,"spawn":{"x":18,"y":18},"portals":[],"enemies":[]}))
}

#[cfg(test)]
#[path = "social_activity_tmc_schedule_tests.rs"]
mod tests;
