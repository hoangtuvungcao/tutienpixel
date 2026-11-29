//! Actual two-guild Tông Môn Chiến. Public phase/score/reward constants are
//! retained; same-room all-day matchmaking and disconnect grace are local.
use super::*;

#[path = "social_activity_tmc_schedule.rs"]
pub(super) mod schedule;
#[path = "social_activity_tmc_spectators.rs"]
mod spectators;

const MIN_GUILD: usize = 3;
const MAX_GUILD: usize = 10;
const MEMBER_AGE: i64 = 3 * 60 * 60_000;
const GATHER: i64 = 5_000;
const QUEUE: i64 = 120_000;
const ENTRY: i64 = 30_000;
const COUNTDOWN: i64 = 3_000;
const ROUND: i64 = 90_000;
const REST: i64 = 20_000;
const ABSENT: i64 = 45_000;
const KEYS: &[&str] = &[
    "human",
    "guildTeams",
    "phase",
    "roster",
    "teams",
    "lineups",
    "entryEnd",
    "readyAt",
    "roundEnd",
    "nextAt",
    "results",
    "scores",
    "winnerSide",
    "heartbeatAt",
    "finishedAt",
    "scheduledTmc",
    "eventId",
    "stagePlan",
    "matchNo",
    "tenVong",
];

pub(super) fn managed(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["human"] == true
        && p.save[SAVE]["guildTeams"] == true
        && p.save[SAVE]["kind"] == "tmc"
}

fn index(session: &Value, id: &str) -> Option<usize> {
    session["roster"]
        .as_array()?
        .iter()
        .position(|m| m["id"] == id)
}

fn member<'a>(session: &'a Value, id: &str) -> Option<&'a Value> {
    index(session, id).map(|i| &session["roster"][i])
}

fn guild_member(state: &AppState, p: &OnlinePlayer, now: i64) -> Option<(String, String)> {
    let guild = sect_id(state, p)?;
    let sect = state.sects.get(&guild)?;
    let m = sect.thanh_vien.iter().find(|m| m["id"] == p.id)?;
    let joined = m["vaoLuc"].as_i64()?;
    if joined < 0 || now.saturating_sub(joined) < MEMBER_AGE {
        return None;
    }
    Some((
        guild,
        if sect.chu_id == p.id {
            "tong_chu".into()
        } else {
            m["chuc"].as_str().unwrap_or("truyen_nhan").to_owned()
        },
    ))
}

fn eligible(state: &AppState, p: &OnlinePlayer, now: i64) -> bool {
    if p.id != p.user_id
        || !state.accounts.contains_key(&p.user_id)
        || guild_member(state, p, now).is_none()
    {
        return false;
    }
    let mut free = p.clone();
    if managed(p) && p.save[SAVE]["phase"] == "queue" {
        free.save[SAVE] = Value::Null;
    }
    allowed(state, &free, spec("tmc").unwrap(), now).is_ok()
}

fn may_enroll(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now: i64) -> bool {
    let Some((guild, role)) = guild_member(state, p, now) else {
        return false;
    };
    let Some(sect) = state.sects.get(&guild) else {
        return false;
    };
    role == "tong_chu"
        || (role == "truong_lao"
            && !room.players.contains_key(&sect.chu_id)
            && !state.online_users.contains_key(&sect.chu_id)
            && !state.active_sessions.contains_key(&sect.chu_id))
}

fn power(state: &AppState, p: &OnlinePlayer) -> f64 {
    let realm = state.game_data["REALMS"]
        .as_array()
        .and_then(|r| r.iter().position(|r| r["id"] == p.save["realm"]))
        .unwrap_or(0);
    realm as f64 * 1e12
        + p.save["exp"]
            .as_f64()
            .unwrap_or(0.0)
            .clamp(0.0, 999_999_999_999.0)
}

fn lineup(roster: &[Value], side: usize) -> Vec<Vec<String>> {
    let mut sorted: Vec<_> = roster.iter().filter(|m| m["side"] == side).collect();
    sorted.sort_by(|a, b| {
        b["power"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(&a["power"].as_f64().unwrap_or(0.0))
            .then(a["id"].as_str().cmp(&b["id"].as_str()))
    });
    let Some(captain) = sorted
        .iter()
        .find(|m| m["role"] == "tong_chu")
        .or_else(|| sorted.iter().find(|m| m["role"] == "truong_lao"))
        .or_else(|| sorted.first())
    else {
        return vec![vec![], vec![], vec![]];
    };
    let captain = captain["id"].as_str().unwrap().to_owned();
    let mut others: Vec<_> = sorted
        .iter()
        .filter(|m| m["id"] != captain)
        .copied()
        .collect();
    others.sort_by_key(|m| usize::from(m["role"] != "truong_lao"));
    let elders = others
        .into_iter()
        .take(2)
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    vec![
        vec![captain],
        elders,
        sorted
            .into_iter()
            .take(MAX_GUILD)
            .map(|m| m["id"].as_str().unwrap().to_owned())
            .collect(),
    ]
}

pub(super) fn project_save(save: &mut Value, id: &str, session: &Value) {
    if session["guildTeams"] != true || session["kind"] != "tmc" {
        return;
    }
    if session["scheduledTmc"] == true
        && session["done"] == true
        && session["id"].as_str().is_some()
    {
        let key = session["id"].as_str().unwrap();
        save["flags"]["tmcMatchFinals"][key] = session.clone();
    }
    for key in KEYS {
        save[SAVE][*key] = session[*key].clone();
    }
    if save[SAVE]["tmcViewer"] == true {
        save[SAVE]["spectator"] = json!(true);
        save[SAVE]["lives"] = json!(0);
        save[SAVE]["kills"] = json!(0);
        save[SAVE]["damage"] = json!(0);
        save[SAVE]["won"] = json!(false);
        return;
    }
    let Some(m) = member(session, id) else { return };
    let fighter = m["selected"] == true && m["alive"] == true && m["abandoned"] != true;
    save[SAVE]["spectator"] = json!(!fighter || session["phase"] != "battle");
    save[SAVE]["abandoned"] = json!(m["abandoned"] == true);
    save[SAVE]["lives"] = json!(u64::from(fighter));
    save[SAVE]["kills"] = m["kills"].clone();
    save[SAVE]["damage"] = m["damage"].clone();
    save[SAVE]["training"] = json!(false);
    save[SAVE]["me"] = json!(id);
    save[SAVE]["won"] = json!(
        session["done"] == true
            && session["winnerSide"].is_number()
            && session["winnerSide"] == m["side"]
    );
}

fn sync(room: &mut MapRoom, session: &Value) {
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == session["id"] && p.save[SAVE]["rewarded"] != true)
    {
        for key in SHARED {
            p.save[SAVE][*key] = session[*key].clone();
        }
        project_save(&mut p.save, &p.id, session);
    }
}

fn latest(state: &AppState, room: &MapRoom, p: &OnlinePlayer) -> Value {
    let id = &p.save[SAVE]["id"];
    let mut result = p.save[SAVE].clone();
    for candidate in room
        .players
        .values()
        .map(|p| p.save[SAVE].clone())
        .chain(state.accounts.iter().map(|p| p.save[SAVE].clone()))
    {
        // A personal abandonment may mark only that actor done. It cannot
        // replace the actual still-running shared match for reconnects.
        if candidate["id"] == *id
            && candidate["tmcViewer"] != true
            && (candidate["done"] != true || candidate["phase"] == "done")
            && candidate["revision"].as_u64().unwrap_or(0)
                >= result["revision"].as_u64().unwrap_or(0)
        {
            result = candidate;
        }
    }
    result
}

fn in_fight(p: &OnlinePlayer, now: i64) -> bool {
    let s = &p.save[SAVE];
    managed(p)
        && p.id == p.user_id
        && s["active"] == true
        && s["done"] != true
        && s["phase"] == "battle"
        && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
        && now < s["roundEnd"].as_i64().unwrap_or(0)
        && now < s["end"].as_i64().unwrap_or(0)
        && p.map_id == s["map"].as_str().unwrap_or("")
        && s["khu"].as_u64() == Some(p.khu as u64)
        && member(s, &p.id)
            .is_some_and(|m| m["selected"] == true && m["alive"] == true && m["abandoned"] != true)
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
                && a.save[SAVE]["active"] == true
                && b.save[SAVE]["active"] == true
                && a.save[SAVE]["id"] == b.save[SAVE]["id"]
                && a.save[SAVE]["phase"] == "battle"
                && b.save[SAVE]["phase"] == "battle"
                && member(&a.save[SAVE], &a.id)
                    .zip(member(&b.save[SAVE], &b.id))
                    .is_some_and(|(a, b)| {
                        a["side"] == b["side"]
                            && a["selected"] == true
                            && b["selected"] == true
                            && a["alive"] == true
                            && b["alive"] == true
                            && a["abandoned"] != true
                            && b["abandoned"] != true
                    })),
    )
}

pub(super) fn activity_pvp(room: &MapRoom, attacker: &str, target: &str, now: i64) -> Option<bool> {
    let (a, b) = room.players.get(attacker).zip(room.players.get(target))?;
    if !(managed(a) && a.save[SAVE]["active"] == true)
        && !(managed(b) && b.save[SAVE]["active"] == true)
    {
        return None;
    }
    Some(
        attacker != target
            && in_fight(a, now)
            && in_fight(b, now)
            && a.save[SAVE]["id"] == b.save[SAVE]["id"]
            && a.map_id == room.map_id
            && b.map_id == room.map_id
            && a.khu == room.khu
            && b.khu == room.khu
            && !a.downed
            && !b.downed
            && a.hp.is_finite()
            && a.hp > 0.0
            && b.hp.is_finite()
            && b.hp > 0.0
            && a.invuln_until_ms <= now
            && b.invuln_until_ms <= now
            && member(&a.save[SAVE], attacker)
                .zip(member(&a.save[SAVE], target))
                .is_some_and(|(a, b)| a["side"] != b["side"]),
    )
}

fn scores(session: &Value) -> ([u64; 2], Option<usize>) {
    let mut wins = [0_u64; 2];
    let mut points = [0_u64; 2];
    for result in session["results"].as_array().into_iter().flatten() {
        match result.as_str() {
            Some("a") => {
                wins[0] += 1;
                points[0] += 1;
            }
            Some("b") => {
                wins[1] += 1;
                points[1] += 1;
            }
            Some("hoa") => {
                points[0] += 1;
                points[1] += 1;
            }
            _ => {}
        }
    }
    let winner = if wins[0] > wins[1] {
        Some(0)
    } else if wins[1] > wins[0] {
        Some(1)
    } else {
        None
    };
    if let Some(side) = winner {
        points[side] += 2;
    }
    (points, winner)
}

fn finish(session: &mut Value, now: i64) {
    let (points, winner) = scores(session);
    session["scores"] = json!(points);
    session["winnerSide"] = json!(winner);
    session["done"] = json!(true);
    session["phase"] = json!("done");
    session["finishedAt"] = json!(now);
    session["roundEnd"] = json!(now);
    session["stageName"] = json!("Tông Môn Chiến · đã có kết quả ba hiệp");
}

fn round_count(session: &Value) -> usize {
    session["stagePlan"]
        .as_array()
        .filter(|p| !p.is_empty())
        .map_or(3, Vec::len)
}

fn alive_counts(session: &Value) -> [usize; 2] {
    let mut counts = [0; 2];
    for m in session["roster"].as_array().into_iter().flatten() {
        if m["selected"] == true && m["alive"] == true && m["abandoned"] != true {
            if let Some(side) = m["side"].as_u64().filter(|s| *s < 2) {
                counts[side as usize] += 1;
            }
        }
    }
    counts
}

fn resolve_round(session: &mut Value, now: i64, timed_out: bool) {
    if session["phase"] != "battle" {
        return;
    }
    let living = alive_counts(session);
    if !timed_out && living[0] > 0 && living[1] > 0 {
        return;
    }
    let mut hp = [0.0_f64; 2];
    for m in session["roster"].as_array().into_iter().flatten() {
        if m["selected"] == true && m["alive"] == true && m["abandoned"] != true {
            if let Some(side) = m["side"].as_u64().filter(|s| *s < 2) {
                hp[side as usize] += m["hpRatio"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0);
            }
        }
    }
    let result = if (hp[0] * 1000.0).round() > (hp[1] * 1000.0).round() {
        "a"
    } else if (hp[1] * 1000.0).round() > (hp[0] * 1000.0).round() {
        "b"
    } else {
        "hoa"
    };
    session["results"]
        .as_array_mut()
        .unwrap()
        .push(json!(result));
    if session["stage"].as_u64().unwrap_or(3) >= 3 {
        finish(session, now);
    } else {
        session["phase"] = json!("rest");
        session["nextAt"] = json!(now + REST);
    }
}

fn forfeit_absent_guild(session: &mut Value, now: i64) {
    if session["done"] == true {
        return;
    }
    let mut remaining = [0_usize; 2];
    for m in session["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["abandoned"] != true)
    {
        if let Some(side) = m["side"].as_u64().filter(|s| *s < 2) {
            remaining[side as usize] += 1;
        }
    }
    if remaining[0] > 0 && remaining[1] > 0 {
        return;
    }
    let result = if remaining[0] == 0 && remaining[1] == 0 {
        "hoa"
    } else if remaining[0] > 0 {
        "a"
    } else {
        "b"
    };
    while session["results"].as_array().unwrap().len() < round_count(session) {
        session["results"]
            .as_array_mut()
            .unwrap()
            .push(json!(result));
    }
    finish(session, now);
}

fn start_round(room: &mut MapRoom, session: &mut Value, stage: usize, now: i64) {
    session["stage"] = json!(stage);
    session["phase"] = json!("entry");
    session["entryEnd"] = json!(now + ENTRY);
    session["readyAt"] = json!(now + ENTRY + COUNTDOWN);
    session["roundEnd"] = json!(now + ENTRY + COUNTDOWN + ROUND);
    session["stageName"] = json!(match stage {
        1 => "Tông Môn Chiến · Tông Chủ 1 đấu 1",
        2 => "Tông Môn Chiến · Trưởng Lão 2 đấu 2",
        _ => "Tông Môn Chiến · hỗn chiến hai tông",
    });
    let selections: Vec<String> = (0..2)
        .flat_map(|side| {
            session["lineups"][side][stage - 1]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    for m in session["roster"].as_array_mut().unwrap() {
        let selected = m["id"]
            .as_str()
            .is_some_and(|id| selections.iter().any(|s| s == id));
        m["selected"] = json!(selected);
        m["alive"] = json!(selected && m["abandoned"] != true);
        m["hpRatio"] = json!(if selected && m["abandoned"] != true {
            1.0
        } else {
            0.0
        });
        m["lastDown"] = Value::Null;
    }
    sync(room, session);
    for p in room.players.values_mut().filter(|p| {
        p.save[SAVE]["id"] == session["id"]
            && p.save[SAVE]["active"] == true
            && p.save[SAVE]["abandoned"] != true
            && p.save[SAVE]["tmcViewer"] != true
    }) {
        if p.downed {
            crate::systems::combat::revive_player(p, 1.0);
        }
        p.hp = p.hp_max;
        p.mp = p.mp_max;
        p.sp = p.sp_max;
        p.bp = p.bp_max;
        p.downed = false;
        p.downed_until_ms = 0;
        p.meditating = false;
        p.invuln_until_ms = session["readyAt"].as_i64().unwrap();
        p.fly = 0;
        p.do_sat = false;
        p.do_sat_until_ms = 0;
        p.duel_target_id = None;
        p.skill_ready_at.retain(|key, _| key.starts_with('_'));
        p.save[crate::systems::combat::COMBAT_STATUS] = json!({});
        p.save[SAVE]["pendingWarp"] = destination(session, &p.id);
        send_to_player(
            p,
            &json!({"op":"you","hp":p.hp,"mp":p.mp,"sp":p.sp,"bp":p.bp}),
        );
    }
}

fn destination(session: &Value, id: &str) -> Value {
    let m = member(session, id);
    let side = m.and_then(|m| m["side"].as_u64()).unwrap_or(0);
    let ordinal = session["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["side"] == side)
        .position(|m| m["id"] == id)
        .unwrap_or(0);
    json!({"mapId":"san_dau_vip","khu":session["khu"],
        "tx":if side == 0 {8+ordinal%3} else {30-ordinal%3},"ty":10+ordinal/3})
}

pub(super) fn record_activity_damage(
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    dealt: f64,
    killed: bool,
    now: i64,
) {
    if !dealt.is_finite() || dealt <= 0.0 {
        return;
    }
    let Some((a, b)) = room.players.get(attacker).zip(room.players.get(target)) else {
        return;
    };
    if !in_fight(a, now)
        || !in_fight(b, now)
        || a.save[SAVE]["id"] != b.save[SAVE]["id"]
        || a.id == b.id
        || a.downed
        || a.hp <= 0.0
        || a.map_id != room.map_id
        || b.map_id != room.map_id
        || a.khu != room.khu
        || b.khu != room.khu
    {
        return;
    }
    let mut session = a.save[SAVE].clone();
    let (Some(ai), Some(bi)) = (index(&session, attacker), index(&session, target)) else {
        return;
    };
    if session["roster"][ai]["side"] == session["roster"][bi]["side"] {
        return;
    }
    session["roster"][ai]["damage"] =
        json!((session["roster"][ai]["damage"].as_f64().unwrap_or(0.0) + dealt).min(1e15));
    session["roster"][bi]["hpRatio"] = json!(if b.hp_max > 0.0 {
        (b.hp / b.hp_max).clamp(0.0, 1.0)
    } else {
        0.0
    });
    if killed && session["roster"][bi]["alive"] == true {
        session["roster"][bi]["alive"] = json!(false);
        session["roster"][bi]["deaths"] =
            json!(session["roster"][bi]["deaths"].as_u64().unwrap_or(0) + 1);
        session["roster"][ai]["kills"] =
            json!(session["roster"][ai]["kills"].as_u64().unwrap_or(0) + 1);
        let p = room.players.get_mut(target).unwrap();
        p.downed_until_ms = session["end"].as_i64().unwrap_or(now) + 1_000;
        session["roster"][bi]["lastDown"] = json!(p.downed_until_ms);
    }
    resolve_round(&mut session, now, false);
    session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
    sync(room, &session);
    stage_guild_credits(room, &session);
    notify(room, &session, now);
}

fn queue_groups(state: &AppState, room: &MapRoom, now: i64) -> Vec<(String, Vec<String>)> {
    let mut groups = std::collections::BTreeMap::<String, Vec<String>>::new();
    for p in room.players.values().filter(|p| {
        managed(p)
            && p.save[SAVE]["active"] == true
            && p.save[SAVE]["phase"] == "queue"
            && p.save[SAVE]["map"] == room.map_id
            && p.save[SAVE]["khu"] == room.khu
            && p.save[SAVE]["end"].as_i64().unwrap_or(0) > now
    }) {
        if eligible(state, p, now) {
            if let Some((guild, _)) =
                guild_member(state, p, now).filter(|(id, _)| p.save[SAVE]["queueGuild"] == *id)
            {
                groups.entry(guild).or_default().push(p.id.clone());
            }
        }
    }
    let mut groups: Vec<_> = groups
        .into_iter()
        .filter(|(_, ids)| ids.len() >= MIN_GUILD)
        .collect();
    for (_, ids) in &mut groups {
        ids.sort();
        ids.truncate(MAX_GUILD);
    }
    groups.sort_by_key(|(guild, ids)| {
        (
            ids.iter()
                .filter_map(|id| room.players[id].save[SAVE]["start"].as_i64())
                .min()
                .unwrap_or(now),
            guild.clone(),
        )
    });
    groups
}

fn admit(state: &AppState, room: &mut MapRoom, now: i64) {
    let groups = queue_groups(state, room, now);
    if groups.len() < 2 {
        return;
    }
    let groups = &groups[..2];
    if groups.iter().any(|(_, ids)| {
        now < ids
            .iter()
            .filter_map(|id| room.players[id].save[SAVE]["start"].as_i64())
            .min()
            .unwrap_or(now)
            + GATHER
    }) {
        return;
    }
    let unique = uuid::Uuid::new_v4();
    let khu =
        1_000_000 + u32::from_le_bytes(unique.as_bytes()[0..4].try_into().unwrap()) % 1_000_000_000;
    let mut roster = Vec::new();
    let mut teams = Vec::new();
    for (side, (guild, ids)) in groups.iter().enumerate() {
        let Some(sect) = state.sects.get(guild) else {
            return;
        };
        teams.push(json!({"id":guild,"name":sect.ten}));
        for id in ids {
            let p = &room.players[id];
            let Some((_, role)) = guild_member(state, p, now) else {
                return;
            };
            roster.push(
                json!({"id":id,"name":p.name,"guild":guild,"role":role,"power":power(state,p),
                "side":side,"alive":true,"selected":false,"abandoned":false,"kills":0,"deaths":0,
                "damage":0,"lastSeen":now,"hpRatio":1.0,"played":false}),
            );
        }
    }
    let lineups = vec![lineup(&roster, 0), lineup(&roster, 1)];
    let mut session = json!({"id":unique.simple().to_string(),"kind":"tmc","human":true,"guildTeams":true,
        "active":true,"training":false,"map":"san_dau_vip","khu":khu,"start":now,"end":now+8*60_000,
        "stage":1,"members":roster.iter().map(|m|json!({"id":m["id"],"name":m["name"],"guild":m["guild"]})).collect::<Vec<_>>(),
        "roster":roster,"teams":teams,"lineups":lineups,"results":[],"scores":[0,0],"winnerSide":null,
        "done":false,"won":false,"revision":1,"heartbeatAt":now,"mobs":[],"objectives":[],"progress":0});
    for (_, ids) in groups {
        for id in ids {
            let p = room.players.get_mut(id).unwrap();
            let back = json!({"mapId":p.map_id,"khu":p.khu,"tx":(p.x/32.0).floor(),"ty":(p.y/32.0).floor()});
            let n = usage(p, "tmc", now) + 1;
            p.save["flags"]["activity_daily"]["tmc"] = json!({"day":day(now),"n":n});
            p.save[SAVE] = session.clone();
            p.save[SAVE]["return"] = back;
            p.save[SAVE]["rewarded"] = json!(false);
            p.sect_id = member(&session, id)
                .and_then(|m| m["guild"].as_str())
                .map(str::to_owned);
        }
    }
    start_round(room, &mut session, 1, now);
    notify(room, &session, now);
}

pub(super) fn reward_rows(_state: &AppState, session: &Value) -> Option<Vec<Value>> {
    if session["guildTeams"] != true || session["kind"] != "tmc" {
        return None;
    }
    if session["tmcViewer"] == true {
        return Some(vec![]);
    }
    // Scheduled rewards live in their durable per-account inbox, including
    // disconnected participants and recipients whose inventory is full.
    if session["scheduledTmc"] == true {
        return Some(vec![]);
    }
    let mine = member(session, session["me"].as_str().unwrap_or(""));
    if session["abandoned"] == true || !mine.is_some_and(|m| m["played"] == true) {
        return Some(vec![]);
    }
    let reward = if session["winnerSide"].is_null() {
        6
    } else if session["won"] == true {
        10
    } else {
        3
    };
    Some(vec![json!({"id":"chien_huan","n":reward})])
}

fn settle_result(state: &AppState, p: &mut OnlinePlayer, now: i64) -> Value {
    if p.save[SAVE]["tmcViewer"] == true {
        return spectators::leave(state, p, now);
    }
    let previous = p.save[SAVE]["spectator"].clone();
    if p.save[SAVE]["abandoned"] != true {
        p.save[SAVE]["spectator"] = json!(false);
    }
    let already = p.save[SAVE]["rewarded"] == true;
    let result = settle(state, p, now);
    if result["ok"] != true {
        p.save[SAVE]["spectator"] = previous;
    } else if !already {
        if p.downed {
            crate::systems::combat::revive_player(p, 1.0);
        }
        p.invuln_until_ms = now + 3_000;
        push_player_state(p, "tmc.reward", None);
        send_to_player(
            p,
            &json!({"op":"activity","act":"result","activity":current(state,p,now),"qua":result["qua"]}),
        );
        let battle = tran(&p.save[SAVE], now);
        let outcome = match p.save[SAVE]["winnerSide"].as_u64() {
            Some(0) => "a",
            Some(1) => "b",
            _ => "hoa",
        };
        send_to_player(
            p,
            &json!({"op":"tmc","act":"ket","serverNow":now,"cap":battle,
            "capId":p.save[SAVE]["id"],"a":battle["a"],"b":battle["b"],"thang":outcome,
            "diem":{"a":p.save[SAVE]["scores"][0],"b":p.save[SAVE]["scores"][1]},"qua":result["qua"]}),
        );
    }
    result
}

/// The CombatDraft owner commits these trusted credits, the sect receipt,
/// every changed participant and the final match in one database snapshot.
pub(super) fn stage_guild_credits(room: &mut MapRoom, session: &Value) {
    if session["guildTeams"] != true || session["phase"] != "done" {
        return;
    }
    let Some(id) = session["id"].as_str() else {
        return;
    };
    let (points, winner) = scores(session);
    let rows = room
        .social_runtime
        .entry("__combat_sect_credits".into())
        .or_insert_with(|| json!([]));
    let Some(rows) = rows.as_array_mut() else {
        return;
    };
    for (side, team) in session["teams"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .take(2)
    {
        let receipt = format!("tmc:{id}");
        if rows
            .iter()
            .any(|r| r["sectId"] == team["id"] && r["receipt"] == receipt)
        {
            continue;
        }
        let won = winner == Some(side);
        let draw = winner.is_none();
        rows.push(json!({"sectId":team["id"],"receipt":receipt,
            "stones":if won{10_000}else if draw{5_000}else{0},
            "tmc":{"diem":points[side],"thang":u64::from(won),"hoa":u64::from(draw),"thua":u64::from(!won&&!draw)}}));
    }
}

pub(super) fn guild_credits_paid(state: &AppState, session: &Value) -> bool {
    if session["guildTeams"] != true || session["phase"] != "done" {
        return true;
    }
    let Some(id) = session["id"].as_str() else {
        return false;
    };
    let receipt = format!("tmc:{id}");
    session["teams"]
        .as_array()
        .into_iter()
        .flatten()
        .all(|team| {
            team["id"].as_str().is_none_or(|id| {
                state
                    .sects
                    .get(id)
                    .is_none_or(|s| s.co["combatRewardReceipts"][&receipt] == true)
            })
        })
}

fn tran(session: &Value, now: i64) -> Value {
    let native_results = if let Some(plan) = session["stagePlan"].as_array() {
        let mut rows = vec![Value::Null; 3];
        for (i, stage) in plan.iter().enumerate() {
            if let Some(stage) = stage.as_u64().filter(|n| (1..=3).contains(n)) {
                rows[stage as usize - 1] = session["results"][i].clone();
            }
        }
        json!(rows)
    } else {
        session["results"].clone()
    };
    let side = |side: usize| {
        let ds: Vec<_> = session["roster"].as_array().into_iter().flatten()
            .filter(|m|m["side"] == side && m["selected"] == true)
            .map(|m|json!({"id":m["id"],"ten":m["name"],"guc":m["alive"] != true || m["abandoned"] == true,
                "hp":m["hpRatio"],"hpMax":1})).collect();
        json!({"tongId":session["teams"][side]["id"],"ten":session["teams"][side]["name"],
            "dung":ds.iter().filter(|m|m["guc"] != true).count(),
            "mau":ds.iter().filter(|m|m["guc"] != true).filter_map(|m|m["hp"].as_f64()).sum::<f64>(),"ds":ds})
    };
    json!({"op":"tmc","act":"tran","local":session["scheduledTmc"]!=true,"serverNow":now,"capId":session["id"],"id":session["id"],
        "ky":session["eventId"],"tenVong":session["tenVong"],
        "so":session["stage"],"dsTran":session.get("stagePlan").filter(|p|p.is_array()).cloned().unwrap_or_else(||json!([1,2,3])),"a":side(0),"b":side(1),"ketQua":native_results,
        "demNguocLuc":session["readyAt"],"hanVaoLuc":session["entryEnd"],"hetGioLuc":session["roundEnd"],
        "tiepLuc":session["nextAt"],"trangThai":match session["phase"].as_str() {
            Some("entry")=>"CHO_VAO",Some("countdown")=>"DEM_NGUOC",Some("battle")=>"DANG_DAU",
            Some("rest")=>"XONG",_=>"CAP_XONG"}})
}

fn board(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now: i64) -> Value {
    if schedule::native_status(state, room, p, now).is_some() {
        if let Some(board) = schedule::board(state, p, now) {
            return board;
        }
    }
    let guild = sect_id(state, p);
    let mut rows: Vec<_> = state.sects.iter().filter(|s| s.co["tmc"].is_object()).map(|s| {
        json!({"id":s.id,"ten":s.ten,"diem":s.co["tmc"]["diem"].as_u64().unwrap_or(0),
            "thang":s.co["tmc"]["thang"].as_u64().unwrap_or(0),"hoa":s.co["tmc"]["hoa"].as_u64().unwrap_or(0),
            "thua":s.co["tmc"]["thua"].as_u64().unwrap_or(0)})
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
    json!({"local":true,"tuan":"cục bộ","ds":rows,"cuaToi":mine})
}

fn native_status(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now: i64) -> Value {
    if let Some(packet) = schedule::native_status(state, room, p, now) {
        return packet;
    }
    let s = &p.save[SAVE];
    let ours = managed(p) && s["tmcViewer"] != true;
    let current_day = ours && (s["active"] == true || usage(p, "tmc", now) > 0);
    let queued = ours && s["active"] == true && s["phase"] == "queue";
    let admitted = current_day && s["phase"] != "queue" && s["phase"] != "cancelled";
    let playing = admitted && s["active"] == true && s["done"] != true;
    let guild = sect_id(state, p);
    let count = guild
        .as_ref()
        .map(|guild| {
            room.players
                .values()
                .filter(|p| sect_id(state, p).as_ref() == Some(guild) && eligible(state, p, now))
                .count()
        })
        .unwrap_or(0);
    let me = member(s, &p.id);
    let side = me.and_then(|m| m["side"].as_u64()).unwrap_or(0) as usize;
    let inside = playing && p.map_id == "san_dau_vip" && s["khu"].as_u64() == Some(p.khu as u64);
    let start = if current_day {
        s["start"].as_i64().unwrap_or(now)
    } else {
        now
    };
    let end = if current_day {
        s["end"].as_i64().unwrap_or(now + QUEUE)
    } else {
        now + QUEUE
    };
    let caps = spectators::caps(state, room, now);
    let watching = managed(p) && s["tmcViewer"] == true && s["active"] == true;
    let can_watch = (!super::super::activity_active(p) || watching) && !caps.is_empty();
    json!({"op":"tmc","act":"state","serverNow":now,"local":true,"localPolicy":"two-guild-same-room",
        "lich":{"id":if current_day{s["id"].clone()}else{json!(format!("local:tmc:{}",day(now)))},"bayGio":now,
            "ngay":"Cục bộ","moDangKyLuc":start,"batDauLuc":start,"ketThucLuc":end,
            "giaiDoan":if playing||!caps.is_empty(){"DANG_DAU"}else if admitted&&s["done"]==true{"XONG"}else{"DANG_KY"},"theThuc":"local"},
        "chotSo":admitted||!caps.is_empty(),"xong":admitted&&s["done"]==true,"xemDuoc":can_watch,"soCap":caps.len(),
        "duocGhiDanh":may_enroll(state,room,p,now),"duocHuy":may_enroll(state,room,p,now),"minimumGuild":3,"maximumGuild":10,
        "queue":{"guilds":queue_groups(state,room,now).len(),"gatherMs":GATHER,"expiresMs":QUEUE},
        "toi":guild.map(|guild|json!({"id":guild,"daGhiDanh":queued||admitted,"duTuCach":count,
            "duocTinh":current_day,"capId":if playing{s["id"].clone()}else{Value::Null},"trongSan":inside,
            "trongCho":queued,"xong":admitted&&s["done"]==true,"luot":u64::from(admitted),
            "diem":if admitted{s["scores"][side].clone()}else{json!(0)},"daDung":usage(p,"tmc",now),"toiDa":1})),
        "xem":if watching || inside && p.save[SAVE]["spectator"] == true {json!({"capId":s["id"]})}else{Value::Null},
        "caps":caps,"tongs":[],"session":current(state,p,now)})
}

fn notify(room: &MapRoom, session: &Value, now: i64) {
    let packet = tran(session, now);
    for p in room
        .players
        .values()
        .filter(|p| p.save[SAVE]["id"] == session["id"] && p.save[SAVE]["rewarded"] != true)
    {
        send_to_player(p, &packet);
        send_to_player(
            p,
            &json!({"op":"activity","act":"state","activity":current_no_state(p,now)}),
        );
    }
}

// No catalog access is needed to deliver the shared phase immediately from a
// native damage callback. The ordinary heartbeat sends the full projection.
fn current_no_state(p: &OnlinePlayer, now: i64) -> Value {
    let s = &p.save[SAVE];
    json!({"active":s["active"],"id":s["id"],"kind":"tmc","name":"Tông Môn Chiến","serverNow":now,
        "human":true,"training":false,"guildTeams":true,"phase":s["phase"],"stage":s["stage"],
        "stageName":s["stageName"],"end":s["end"],"lives":s["lives"],"done":s["done"],"won":s["won"],
        "rewarded":s["rewarded"],"objectives":[],"enemies":[],"kills":s["kills"],"damage":s["damage"],
        "teams":s["teams"],"results":s["results"],"scores":s["scores"],"spectator":s["spectator"]})
}

fn tick_inner(state: &AppState, room: &mut MapRoom, now: i64) {
    spectators::refresh(state, room, now);
    let mut cancelled = Vec::new();
    for p in room.players.values_mut().filter(|p| {
        managed(p) && p.save[SAVE]["active"] == true && p.save[SAVE]["phase"] == "queue"
    }) {
        if now >= p.save[SAVE]["end"].as_i64().unwrap_or(0)
            || p.map_id != room.map_id
            || p.khu != room.khu
            || !eligible(state, p, now)
            || guild_member(state, p, now).is_none_or(|(id, _)| p.save[SAVE]["queueGuild"] != id)
        {
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["phase"] = json!("cancelled");
            cancelled.push(p.id.clone());
        }
    }
    for id in cancelled {
        let p = &room.players[&id];
        send_to_player(p, &native_status(state, room, p, now));
        send_to_player(
            p,
            &json!({"op":"activity","act":"state","activity":current(state,p,now)}),
        );
    }
    admit(state, room, now);
    let sessions: std::collections::BTreeSet<_> = room
        .players
        .values()
        .filter(|p| {
            managed(p)
                && p.save[SAVE]["active"] == true
                && !matches!(p.save[SAVE]["phase"].as_str(), Some("queue" | "waiting"))
        })
        .filter_map(|p| p.save[SAVE]["id"].as_str().map(str::to_owned))
        .collect();
    for id in sessions {
        let seed = room
            .players
            .values()
            .find(|p| p.save[SAVE]["id"] == id)
            .unwrap();
        let mut s = latest(state, room, seed);
        if s["map"] != room.map_id || s["khu"] != room.khu {
            continue;
        }
        let before = s.clone();
        let due = now >= s["heartbeatAt"].as_i64().unwrap_or(0) + 1_000;
        for i in 0..s["roster"].as_array().unwrap().len() {
            let pid = s["roster"][i]["id"].as_str().unwrap().to_owned();
            if s["done"] == true || s["roster"][i]["abandoned"] == true {
                continue;
            }
            if let Some(p) = room
                .players
                .get_mut(&pid)
                .filter(|p| p.save[SAVE]["id"] == id && p.save[SAVE]["active"] == true)
            {
                if due {
                    s["roster"][i]["lastSeen"] = json!(now);
                }
                if s["roster"][i]["selected"] == true && s["roster"][i]["alive"] == true {
                    if s["phase"] == "battle" {
                        s["roster"][i]["played"] = json!(true);
                    }
                    s["roster"][i]["hpRatio"] = json!(if !p.downed && p.hp_max > 0.0 {
                        (p.hp / p.hp_max).clamp(0.0, 1.0)
                    } else {
                        0.0
                    });
                    if p.downed || p.hp <= 0.0 {
                        s["roster"][i]["alive"] = json!(false);
                        s["roster"][i]["deaths"] =
                            json!(s["roster"][i]["deaths"].as_u64().unwrap_or(0) + 1);
                        p.downed_until_ms = s["end"].as_i64().unwrap_or(now) + 1_000;
                    }
                }
            } else if now.saturating_sub(s["roster"][i]["lastSeen"].as_i64().unwrap_or(now))
                > ABSENT
            {
                s["roster"][i]["abandoned"] = json!(true);
                s["roster"][i]["alive"] = json!(false);
                s["roster"][i]["hpRatio"] = json!(0.0);
            }
        }
        forfeit_absent_guild(&mut s, now);
        if s["done"] != true {
            if now >= s["end"].as_i64().unwrap_or(0) {
                resolve_round(&mut s, now, true);
                while s["results"].as_array().unwrap().len() < round_count(&s) {
                    s["results"].as_array_mut().unwrap().push(json!("hoa"));
                }
                finish(&mut s, now);
            } else if s["phase"] == "rest" && now >= s["nextAt"].as_i64().unwrap_or(i64::MAX) {
                let stage = s["stage"].as_u64().unwrap_or(1) as usize + 1;
                start_round(room, &mut s, stage, now);
            } else if s["phase"] == "entry" {
                let all_here = s["roster"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|m| m["selected"] == true && m["abandoned"] != true)
                    .all(|m| {
                        m["id"].as_str().is_some_and(|id| {
                            room.players.get(id).is_some_and(|p| {
                                p.save[SAVE]["id"] == s["id"]
                                    && p.map_id == room.map_id
                                    && p.khu == room.khu
                            })
                        })
                    });
                if all_here || now >= s["entryEnd"].as_i64().unwrap_or(0) {
                    for m in s["roster"].as_array_mut().unwrap() {
                        if m["selected"] == true
                            && !m["id"]
                                .as_str()
                                .is_some_and(|id| room.players.contains_key(id))
                        {
                            m["alive"] = json!(false);
                            m["hpRatio"] = json!(0.0);
                        }
                    }
                    s["phase"] = json!("countdown");
                    s["readyAt"] = json!(now + COUNTDOWN);
                    s["roundEnd"] = json!(now + COUNTDOWN + ROUND);
                    for p in room
                        .players
                        .values_mut()
                        .filter(|p| p.save[SAVE]["id"] == id)
                    {
                        p.invuln_until_ms = now + COUNTDOWN;
                    }
                }
            } else if s["phase"] == "countdown" && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
            {
                s["phase"] = json!("battle");
                for m in s["roster"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .filter(|m| m["selected"] == true && m["alive"] == true)
                {
                    m["played"] = json!(true);
                }
                resolve_round(&mut s, now, false);
            } else if s["phase"] == "battle" {
                let expired = now >= s["roundEnd"].as_i64().unwrap_or(0);
                resolve_round(&mut s, now, expired);
            }
        }
        if due {
            s["heartbeatAt"] = json!(now);
        }
        if before != s {
            s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
        }
        sync(room, &s);
        stage_guild_credits(room, &s);
        if due || before["phase"] != s["phase"] || before["stage"] != s["stage"] {
            notify(room, &s, now);
        }
        let recipients: Vec<_> = room
            .players
            .values()
            .filter(|p| p.save[SAVE]["id"] == id)
            .map(|p| p.id.clone())
            .collect();
        for pid in recipients {
            if due {
                let p = &room.players[&pid];
                send_to_player(p, &native_status(state, room, p, now));
            }
            let p = room.players.get_mut(&pid).unwrap();
            if p.save[SAVE]["done"] == true && p.save[SAVE]["rewarded"] != true {
                settle_result(state, p, now);
            }
        }
    }
}

pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    schedule::tick_rewards(state, room);
    if room.players.values().any(|p| {
        managed(p) && (p.save[SAVE]["active"] == true || !guild_credits_paid(state, &p.save[SAVE]))
    }) {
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
        let completed: Vec<_> = draft
            .room
            .players
            .values()
            .filter(|p| managed(p) && p.save[SAVE]["phase"] == "done")
            .map(|p| p.save[SAVE].clone())
            .collect();
        for session in completed {
            stage_guild_credits(&mut draft.room, &session);
        }
        if !draft.publish(state, room, "tmc.human.tick") {
            return;
        }
    }
}

fn expire_on_rejoin(session: &mut Value, now: i64) {
    if session["done"] == true {
        return;
    }
    for m in session["roster"].as_array_mut().into_iter().flatten() {
        if now.saturating_sub(m["lastSeen"].as_i64().unwrap_or(now)) > ABSENT {
            m["abandoned"] = json!(true);
            m["alive"] = json!(false);
            m["hpRatio"] = json!(0.0);
        }
    }
    forfeit_absent_guild(session, now);
    if session["done"] != true && now >= session["end"].as_i64().unwrap_or(0) {
        while session["results"].as_array().unwrap().len() < round_count(session) {
            session["results"]
                .as_array_mut()
                .unwrap()
                .push(json!("hoa"));
        }
        finish(session, now);
    }
}

fn handle_inner(
    state: &AppState,
    room: &mut MapRoom,
    player: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Value {
    if let Some(result) = schedule::command(state, room, player, action, now) {
        return result;
    }
    let p = &room.players[player];
    if action == "xemTran" {
        return spectators::watch(state, room, player, payload, now);
    }
    if managed(p)
        && p.save[SAVE]["tmcViewer"] == true
        && (p.save[SAVE]["active"] == true
            || matches!(action, "roi" | "huy" | "thoiXem" | "nhan" | "nhanThuong"))
    {
        if matches!(action, "roi" | "huy" | "thoiXem" | "nhan" | "nhanThuong") {
            return spectators::leave(state, room.players.get_mut(player).unwrap(), now);
        }
        if matches!(action, "vao" | "mo") {
            let args = json!({"capId":p.save[SAVE]["id"]});
            return spectators::watch(state, room, player, &args, now);
        }
        return fail("Hãy rời chế độ xem trước khi ghi danh chiến đấu.");
    }
    if matches!(
        action,
        "vao" | "mo" | "ghiDanh" | "tim" | "chapNhan" | "thachDau"
    ) {
        if managed(p) && p.save[SAVE]["active"] == true {
            if p.save[SAVE]["phase"] == "queue" {
                return json!({"ok":true,"queued":true});
            }
            let mut s = latest(state, room, p);
            // Present witnesses keep the latest roster alive; only an entirely
            // absent session expires every account on a late reconnect.
            let present: std::collections::HashSet<_> = room
                .players
                .values()
                .filter(|p| p.save[SAVE]["id"] == s["id"])
                .map(|p| p.id.clone())
                .collect();
            for m in s["roster"].as_array_mut().unwrap() {
                if m["id"].as_str().is_some_and(|id| present.contains(id)) && m["id"] != player {
                    m["lastSeen"] = json!(now);
                }
            }
            expire_on_rejoin(&mut s, now);
            s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
            sync(room, &s);
            stage_guild_credits(room, &s);
            let abandoned = member(&s, player).is_none_or(|m| m["abandoned"] == true);
            let p = room.players.get_mut(player).unwrap();
            if abandoned || s["done"] == true {
                p.save[SAVE]["done"] = json!(true);
                p.save[SAVE]["abandoned"] = json!(abandoned);
                return settle_result(state, p, now);
            }
            p.save[SAVE]["pendingWarp"] = destination(&s, player);
            send_to_player(p, &tran(&s, now));
            return json!({"ok":true,"rejoined":true});
        }
        if !eligible(state, p, now) || !may_enroll(state, room, p, now) {
            return fail("Cần Tông Chủ, hoặc Trưởng Lão khi chủ vắng; thành viên vào tông đủ 3 giờ và còn lượt.");
        }
        let guild = sect_id(state, p).unwrap();
        let mut ids: Vec<_> = room
            .players
            .values()
            .filter(|p| sect_id(state, p).as_ref() == Some(&guild) && eligible(state, p, now))
            .map(|p| p.id.clone())
            .collect();
        ids.sort();
        ids.retain(|id| id != player);
        ids.insert(0, player.to_owned());
        ids.truncate(MAX_GUILD);
        if ids.len() < MIN_GUILD {
            return fail("Cần ít nhất ba đồng môn thật đủ điều kiện trong cùng khu.");
        }
        let queue_id = uuid::Uuid::new_v4().simple().to_string();
        for id in ids {
            let p = room.players.get_mut(&id).unwrap();
            p.save[SAVE] = json!({"human":true,"guildTeams":true,"training":false,"active":true,"kind":"tmc",
                "phase":"queue","queueGuild":guild,"id":queue_id,"map":p.map_id,"khu":p.khu,
                "start":now,"end":now+QUEUE,"done":false,"rewarded":false,"revision":1});
            push_player_state(p, "tmc.queue", None);
        }
        admit(state, room, now);
        return json!({"ok":true,"queued":room.players[player].save[SAVE]["phase"]=="queue",
            "toast":"Đã ghép tông với tông khác có người thật; chưa trừ lượt khi chờ."});
    }
    if !managed(p) {
        return fail("Chưa tham gia Tông Môn Chiến người thật.");
    }
    if matches!(action, "roi" | "huy" | "thoiXem" | "dauHang") {
        if p.save[SAVE]["phase"] == "queue" {
            let cancel_guild = action == "huy" && may_enroll(state, room, p, now);
            if action == "huy" && !cancel_guild {
                return fail("Chỉ Tông Chủ, hoặc Trưởng Lão khi chủ vắng, được hủy ghép cả tông. Dùng Rời để rút riêng.");
            }
            let queue = p.save[SAVE]["id"].clone();
            for p in room
                .players
                .values_mut()
                .filter(|p| p.save[SAVE]["id"] == queue && (cancel_guild || p.id == player))
            {
                p.save[SAVE]["active"] = json!(false);
                p.save[SAVE]["done"] = json!(true);
                p.save[SAVE]["phase"] = json!("cancelled");
            }
            return json!({"ok":true});
        }
        let mut s = latest(state, room, p);
        if s["done"] != true {
            if let Some(i) = index(&s, player) {
                s["roster"][i]["abandoned"] = json!(true);
                s["roster"][i]["alive"] = json!(false);
                s["roster"][i]["hpRatio"] = json!(0.0);
            }
            forfeit_absent_guild(&mut s, now);
            resolve_round(&mut s, now, false);
            s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
        }
        sync(room, &s);
        stage_guild_credits(room, &s);
        notify(room, &s, now);
        let p = room.players.get_mut(player).unwrap();
        p.save[SAVE]["done"] = json!(true);
        if s["done"] != true {
            p.save[SAVE]["abandoned"] = json!(true);
        }
        return settle_result(state, p, now);
    }
    if matches!(action, "nhan" | "nhanThuong") {
        let s = latest(state, room, p);
        sync(room, &s);
        stage_guild_credits(room, &s);
        return settle_result(state, room.players.get_mut(player).unwrap(), now);
    }
    fail("Thao tác không dùng trong trận ba hiệp người thật.")
}

pub(super) fn handle(
    state: &AppState,
    room: &mut MapRoom,
    player: &str,
    kind: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if kind != "tmc" {
        return None;
    }
    if room
        .players
        .get(player)
        .is_some_and(|p| p.save[SAVE]["active"] == true && !managed(p))
    {
        return None;
    }
    if matches!(
        action,
        "xem" | "bang" | "bxh" | "quay" | "xemDau" | "dsTran"
    ) {
        return Some(
            json!({"ok":true,"serverNow":now,"tmc":native_status(state,room,&room.players[player],now),
            "activity":current(state,&room.players[player],now),"bang":board(state,room,&room.players[player],now)}),
        );
    }
    // Keep the capacity check and its durable publication serialized even
    // when viewers enter from different rooms.
    let _viewer_guard = if action == "xemTran"
        || matches!(action, "vao" | "mo") && room.players[player].save[SAVE]["tmcViewer"] == true
    {
        match state.activity_spectator_lock.try_lock() {
            Ok(guard) => Some(guard),
            Err(_) => return Some(fail("Đang nhận người xem; hãy thử lại.")),
        }
    } else {
        None
    };
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(fail("Đang đồng bộ lượt trước."));
    }
    let receipt = match pvp::command_receipt(state, &room.players[player], kind, action, payload) {
        Ok(r) => r,
        Err(reply) => return Some(reply),
    };
    if action == "xemTran" && room.players[player].save[SAVE]["active"] != true {
        let retained = super::retain_before_replace(state, room, player);
        if retained["ok"] != true {
            return Some(retained);
        }
    }
    if matches!(
        action,
        "vao" | "mo" | "ghiDanh" | "tim" | "chapNhan" | "thachDau"
    ) {
        let guild = sect_id(state, &room.players[player]);
        let old: Vec<_> = room
            .players
            .values()
            .filter(|p| {
                p.save[SAVE]["human"] == true
                    && p.save[SAVE]["active"] != true
                    && p.save[SAVE]["phase"] == "done"
                    && (p.id == player || sect_id(state, p) == guild)
            })
            .map(|p| p.id.clone())
            .collect();
        for id in old {
            let r = super::retain_before_replace(state, room, &id);
            if r["ok"] != true {
                return Some(r);
            }
        }
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let result = handle_inner(state, &mut draft.room, player, action, payload, now);
    if result["ok"] != true {
        return Some(result);
    }
    let mut out = json!({"ok":true,"serverNow":now,"tmc":native_status(state,&draft.room,&draft.room.players[player],now),
        "activity":current(state,&draft.room.players[player],now)});
    for (key, value) in result.as_object().unwrap() {
        out[key] = value.clone();
    }
    if let Some(receipt) = receipt {
        pvp::remember_command(draft.room.players.get_mut(player).unwrap(), receipt, &out);
    }
    if !draft.publish(state, room, "tmc.human.command") {
        return Some(fail("Chưa xác nhận lưu trữ; hãy đồng bộ lại trạng thái."));
    }
    Some(out)
}

#[cfg(test)]
#[path = "social_activity_tmc_tests.rs"]
mod tests;
