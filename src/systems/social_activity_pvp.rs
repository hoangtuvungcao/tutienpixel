//! Real-account local rosters for the public survival and rift activities.
//! Queue size, realm grouping, gathering and disconnect policy are local rules.
use super::*;
use sha2::{Digest, Sha256};

const HUMAN_KEYS: &[&str] = &[
    "human",
    "phase",
    "bracket",
    "readyAt",
    "battleEnd",
    "winner",
    "roster",
    "heartbeatAt",
    "chestEnd",
    "chestOpenedBy",
    "zoneAt",
    "finishedAt",
];
const GATHER_MS: i64 = 5_000;
const QUEUE_MS: i64 = 120_000;
const ABSENT_MS: i64 = 45_000;
const LOCAL_MAX: usize = 16;
const RECEIPTS: &str = "activity_receipts";
const RINGS: [(i64, i64, i64, f64, f64); 6] = [
    (120_000, 90_000, 60_000, 0.7, 0.01),
    (270_000, 60_000, 60_000, 0.45, 0.02),
    (390_000, 60_000, 60_000, 0.25, 0.04),
    (510_000, 45_000, 45_000, 0.12, 0.07),
    (600_000, 30_000, 45_000, 0.04, 0.12),
    (675_000, 0, 90_000, 0.0, 0.2),
];

pub(in super::super) fn managed(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["human"] == true
        && p.save[SAVE]["nativeRift"] != true
        && matches!(
            p.save[SAVE]["kind"].as_str(),
            Some("chientruong" | "vetnut")
        )
}

fn bracket(p: &OnlinePlayer) -> Option<&'static str> {
    match p.save["realm"].as_str()? {
        realm if realm.starts_with("luyen_khi_") => Some("luyen_khi"),
        realm if realm.starts_with("truc_co_") => Some("truc_co"),
        _ => None,
    }
}

fn eligible(state: &AppState, p: &OnlinePlayer, kind: &str, now: i64) -> bool {
    if p.id != p.user_id || !state.accounts.contains_key(&p.user_id) || bracket(p).is_none() {
        return false;
    }
    let mut free = p.clone();
    if managed(p) && p.save[SAVE]["phase"] == "queue" {
        free.save[SAVE] = Value::Null;
    }
    allowed(state, &free, spec(kind).unwrap(), now).is_ok()
}

fn roster_index(session: &Value, id: &str) -> Option<usize> {
    session["roster"]
        .as_array()?
        .iter()
        .position(|p| p["id"] == id)
}

fn participant<'a>(session: &'a Value, id: &str) -> Option<&'a Value> {
    roster_index(session, id).map(|i| &session["roster"][i])
}

fn valid_session(p: &OnlinePlayer, now: i64) -> bool {
    let s = &p.save[SAVE];
    managed(p)
        && s["active"] == true
        && s["done"] != true
        && s["phase"] != "queue"
        && s["spectator"] != true
        && s["abandoned"] != true
        && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
        && now < s["end"].as_i64().unwrap_or(0)
        && p.map_id == s["map"].as_str().unwrap_or("")
        && s["khu"].as_u64() == Some(p.khu as u64)
        && p.id == p.user_id
        && participant(s, &p.id)
            .is_some_and(|m| m["abandoned"] != true && m["lives"].as_u64().unwrap_or(0) > 0)
}

pub(in super::super) fn activity_allied(a: &OnlinePlayer, b: &OnlinePlayer) -> Option<bool> {
    ((managed(a) && a.save[SAVE]["active"] == true)
        || (managed(b) && b.save[SAVE]["active"] == true))
        .then(|| a.id == b.id)
}

pub(in super::super) fn activity_pvp(
    room: &MapRoom,
    attacker: &str,
    target: &str,
    now: i64,
) -> Option<bool> {
    let (a, b) = room.players.get(attacker).zip(room.players.get(target))?;
    if !(managed(a) && a.save[SAVE]["active"] == true)
        && !(managed(b) && b.save[SAVE]["active"] == true)
    {
        return None;
    }
    Some(
        attacker != target
            && valid_session(a, now)
            && valid_session(b, now)
            && a.save[SAVE]["id"] == b.save[SAVE]["id"]
            && a.save[SAVE]["kind"] == b.save[SAVE]["kind"]
            && a.map_id == room.map_id
            && b.map_id == room.map_id
            && a.khu == room.khu
            && b.khu == room.khu
            && !a.downed
            && !b.downed
            && a.hp > 0.0
            && b.hp > 0.0
            && a.hp.is_finite()
            && b.hp.is_finite()
            && a.invuln_until_ms <= now
            && b.invuln_until_ms <= now
            && (a.save[SAVE]["kind"] == "chientruong" || a.save[SAVE]["phase"] == "chest")
            && participant(&a.save[SAVE], attacker)
                .and_then(|m| m["side"].as_u64())
                .zip(participant(&a.save[SAVE], target).and_then(|m| m["side"].as_u64()))
                .is_some_and(|(a, b)| a != b),
    )
}

/// The actor owns a personal return location, reward receipt and channel. Only
/// the authoritative shared fields move between roster projections.
pub(in super::super) fn project(p: &mut OnlinePlayer, session: &Value) {
    project_save(&mut p.save, &p.id, session);
}

pub(super) fn project_save(save: &mut Value, id: &str, session: &Value) {
    if session["human"] != true
        || session["nativeRift"] == true
        || !matches!(session["kind"].as_str(), Some("chientruong" | "vetnut"))
    {
        return;
    }
    for key in HUMAN_KEYS {
        save[SAVE][*key] = session[*key].clone();
    }
    let Some(member) = participant(session, id) else {
        return;
    };
    save[SAVE]["lives"] = member["lives"].clone();
    save[SAVE]["spectator"] = json!(member["lives"].as_u64().unwrap_or(0) == 0);
    save[SAVE]["abandoned"] = json!(member["abandoned"] == true);
    save[SAVE]["won"] = json!(session["done"] == true && session["winner"] == id);
    save[SAVE]["kills"] = member["kills"].clone();
    save[SAVE]["damage"] = member["damage"].clone();
    save[SAVE]["training"] = json!(false);
    save[SAVE]["me"] = json!(id);
}

pub(super) fn retain_final_roster(state: &AppState, room: &mut MapRoom, player: &str) -> Value {
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        return fail("Đang đồng bộ kết quả trận trước; hãy thử lại.");
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return fail("Đang đồng bộ lượt trước.");
    }
    let session = shared_from(state, &room.players[player]);
    // An individual abandonment also sets done, but is not a final roster.
    if session["done"] != true || session["phase"] != "done" {
        return json!({"ok":true});
    }
    let Some(id) = session["id"].as_str() else {
        return fail("Chưa xác nhận được kết quả trận trước.");
    };
    let owns_roster_save =
        |p: &OnlinePlayer| p.save[SAVE]["id"] == id && participant(&session, &p.user_id).is_some();
    // A deferred disconnect can still publish its entire save even after both
    // online markers have gone. Its owner must finish before any witness moves
    // on, including when that deferred owner is in this write-locked room.
    if room.formation_disconnects.values().any(owns_roster_save) {
        return fail("Đang lưu người tham dự đã ngắt kết nối; hãy thử lại.");
    }
    let source_key = format!("{}:{}", room.map_id, room.khu);
    let other_rooms: Vec<_> = state
        .rooms
        .iter()
        .filter(|entry| entry.key().as_str() != source_key)
        .map(|entry| entry.value().clone())
        .collect();
    let mut room_guards = Vec::with_capacity(other_rooms.len());
    for other in &other_rooms {
        let Ok(guard) = other.try_read() else {
            return fail("Đang đồng bộ phòng của người tham dự; hãy thử lại.");
        };
        if guard.formation_disconnects.values().any(owns_roster_save) {
            return fail("Đang lưu người tham dự đã ngắt kết nối; hãy thử lại.");
        }
        room_guards.push(guard);
    }
    let revision = session["revision"].as_u64().unwrap_or(0);
    let mut players: Vec<_> = room
        .players
        .values()
        .filter(|p| p.save[SAVE]["id"] == id && participant(&session, &p.id).is_some())
        .cloned()
        .collect();
    let held: std::collections::HashSet<_> = players.iter().map(|p| p.id.clone()).collect();
    let result = state.transact_players_accounts_state(&mut players, |players, saves| {
        let needs_projection = |save: &Value| {
            save[SAVE]["id"] == id
                && save[SAVE]["rewarded"] != true
                && (save[SAVE]["done"] != true
                    || save[SAVE]["phase"] != "done"
                    || save[SAVE]["revision"].as_u64().unwrap_or(0) < revision)
        };
        // This check runs inside the same persistence barrier used by socket
        // admission. Never publish a save beneath a live, unlocked room cache.
        for member in session["roster"].as_array().into_iter().flatten() {
            let Some(member_id) = member["id"].as_str() else {
                continue;
            };
            let Some(save) = saves.get(member_id) else {
                continue;
            };
            if save[SAVE]["id"] == id && save[SAVE]["revision"].as_u64().unwrap_or(0) > revision {
                return (fail("Kết quả trận trước vừa thay đổi; hãy thử lại."), false);
            }
            if needs_projection(save)
                && !held.contains(member_id)
                && (state.active_sessions.contains_key(member_id)
                    || state.online_users.contains_key(member_id)
                    || room_guards
                        .iter()
                        .any(|room| room.players.values().any(|p| p.user_id == member_id)))
            {
                return (
                    fail("Đang đồng bộ kết quả cho người tham dự; hãy thử lại."),
                    false,
                );
            }
        }
        let mut changed = false;
        for p in players {
            if needs_projection(&p.save) {
                for key in SHARED {
                    p.save[SAVE][*key] = session[*key].clone();
                }
                project(p, &session);
                changed = true;
            }
        }
        for member in session["roster"].as_array().into_iter().flatten() {
            let Some(member_id) = member["id"].as_str() else {
                continue;
            };
            if held.contains(member_id) {
                continue;
            }
            let Some(save) = saves.get_mut(member_id) else {
                continue;
            };
            if needs_projection(save) {
                for key in SHARED {
                    save[SAVE][*key] = session[*key].clone();
                }
                project_save(save, member_id, &session);
                changed = true;
            }
        }
        (json!({"ok":true}), changed)
    });
    let publish = result.as_ref().is_ok_and(|value| value["ok"] == true)
        || result.as_ref().is_err_and(|error| error.published);
    if publish {
        for p in players {
            room.players.insert(p.id.clone(), p);
        }
    }
    match result {
        Ok(value) => value,
        Err(error) => {
            tracing::error!(%error, "Cannot retain the final human activity roster");
            fail(
                "Chưa lưu được kết quả cho người tham dự; hãy thử lại trước khi vào hoạt động mới.",
            )
        }
    }
}

fn standings(session: &Value) -> Vec<Value> {
    let mut standings = session["roster"].as_array().cloned().unwrap_or_default();
    standings.retain(|m| m["abandoned"] != true);
    standings.sort_by(|a, b| {
        (session["winner"] == b["id"])
            .cmp(&(session["winner"] == a["id"]))
            .then(b["lives"].as_u64().cmp(&a["lives"].as_u64()))
            .then(b["eliminatedAt"].as_i64().cmp(&a["eliminatedAt"].as_i64()))
            .then(b["kills"].as_u64().cmp(&a["kills"].as_u64()))
            .then(
                b["damage"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .total_cmp(&a["damage"].as_f64().unwrap_or(0.0)),
            )
            .then(a["id"].as_str().cmp(&b["id"].as_str()))
    });
    standings
}

pub(in super::super) fn reward_rows(state: &AppState, session: &Value) -> Option<Vec<Value>> {
    if session["human"] != true || session["kind"] != "chientruong" {
        return None;
    }
    let rank = standings(session)
        .iter()
        .position(|m| m["id"] == session["me"])?
        + 1;
    let rules = &state.world_data["ChienTruong"];
    let mut rows = rules[if rank <= 5 { "QUA_TOP" } else { "QUA_THAM_GIA" }]
        .as_array()
        .cloned()
        .unwrap_or_else(|| {
            if rank <= 5 {
                vec![
                    json!({"id":"linh_thach","n":2000}),
                    json!({"id":"phu_kim_o","n":1}),
                    json!({"id":"phu_kim_long","n":1}),
                ]
            } else {
                vec![
                    json!({"id":"linh_thach","n":50}),
                    json!({"id":"phu_thanh_tam","n":1}),
                ]
            }
        });
    if rank <= 10 {
        rows.extend(
            rules["QUA_TOP_THEM"]
                .as_array()
                .cloned()
                .unwrap_or_else(|| {
                    [
                        "yeu_dan_cap_1",
                        "phu_kim_giap",
                        "phu_toc_hanh",
                        "phu_han_bang",
                        "phu_loi_dong",
                        "phu_hoa",
                        "phu_tho_don",
                    ]
                    .into_iter()
                    .map(|id| json!({"id":id,"n":1}))
                    .collect()
                }),
        );
    }
    if rank == 1 {
        rows.push(json!({"id":"ruong_phi_hanh","n":1}));
    }
    Some(rows)
}

fn sync(room: &mut MapRoom, session: &Value) {
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == session["id"])
    {
        for key in SHARED {
            p.save[SAVE][*key] = session[*key].clone();
        }
        project(p, session);
    }
}

fn war_ghost(p: &OnlinePlayer, session: &Value) -> bool {
    managed(p)
        && session["kind"] == "chientruong"
        && session["done"] != true
        && p.save[SAVE]["id"] == session["id"]
        && p.save[SAVE]["active"] == true
        && p.save[SAVE]["abandoned"] != true
        && p.save[SAVE]["done"] != true
        && participant(session, &p.id)
            .is_some_and(|m| m["lives"].as_u64() == Some(0) && m["abandoned"] != true)
}

/// An eliminated participant remains in the same match as a harmless camera.
/// The target is personal state: shared roster updates must never replace it.
fn refresh_war_ghosts(room: &mut MapRoom, session: &Value, now: i64, rotate: Option<(&str, i64)>) {
    if session["kind"] != "chientruong" || session["done"] == true {
        return;
    }
    let candidates: Vec<_> = session["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["lives"].as_u64().unwrap_or(0) > 0 && m["abandoned"] != true)
        .filter_map(|m| {
            let p = room.players.get(m["id"].as_str()?)?;
            (p.save[SAVE]["id"] == session["id"]
                && p.save[SAVE]["active"] == true
                && p.map_id == room.map_id
                && p.khu == room.khu
                && p.id == p.user_id
                && !p.downed
                && p.hp > 0.0
                && p.x.is_finite()
                && p.y.is_finite())
            .then(|| json!({"id":p.id,"ten":p.name,"x":p.x,"y":p.y}))
        })
        .collect();
    let living = session["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["lives"].as_u64().unwrap_or(0) > 0 && m["abandoned"] != true)
        .count();
    for p in room.players.values_mut().filter(|p| war_ghost(p, session)) {
        if p.map_id != room.map_id || p.khu != room.khu {
            continue;
        }
        let current = candidates
            .iter()
            .position(|m| m["id"] == p.save[SAVE]["watch"]["id"]);
        let next = match (current, rotate.filter(|(id, _)| *id == p.id)) {
            (Some(index), Some((_, direction))) if !candidates.is_empty() => {
                (index as i64 + direction.signum()).rem_euclid(candidates.len() as i64) as usize
            }
            (Some(index), _) => index,
            _ => 0,
        };
        let watch = candidates
            .get(next)
            .cloned()
            .unwrap_or_else(|| json!({"id":null,"ten":"Đang chờ người chơi hồi sinh"}));
        p.save[SAVE]["watch"] = watch.clone();
        p.save[SAVE]["channel"] = Value::Null;
        if let Some((x, y)) = watch["x"].as_f64().zip(watch["y"].as_f64()) {
            p.x = x;
            p.y = y;
        }
        if p.save[SAVE]["ghostEntered"] != true {
            p.save[SAVE]["ghostEntered"] = json!(true);
            send_to_player(
                p,
                &json!({"op":"chientruong","act":"loai","serverNow":now,
                "hang":living+1,"soNguoi":session["roster"].as_array().map(Vec::len).unwrap_or(0),
                "haSat":p.save[SAVE]["kills"]}),
            );
        }
        send_war_ghost(p, now);
    }
}

fn send_war_ghost(p: &OnlinePlayer, now: i64) {
    send_to_player(p, &json!({"op":"chientruong","act":"bong","serverNow":now}));
    let mut packet = p.save[SAVE]["watch"].clone();
    if !packet.is_object() {
        packet = json!({"id":null,"ten":"Đang tìm người chơi để xem"});
    }
    packet["op"] = json!("chientruong");
    packet["act"] = json!("xem");
    packet["serverNow"] = json!(now);
    send_to_player(p, &packet);
}

fn finish(session: &mut Value, winner: Option<String>, now: i64) {
    if session["done"] == true {
        return;
    }
    session["done"] = json!(true);
    session["phase"] = json!("done");
    session["winner"] = json!(winner);
    session["finishedAt"] = json!(now);
}

fn last_survivor(session: &mut Value, now: i64) {
    if session["done"] == true {
        return;
    }
    let alive: Vec<_> = session["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["lives"].as_u64().unwrap_or(0) > 0 && m["abandoned"] != true)
        .filter_map(|m| m["id"].as_str().map(str::to_owned))
        .collect();
    if alive.is_empty() || (session["kind"] == "chientruong" && alive.len() == 1) {
        finish(session, alive.into_iter().next(), now);
    }
}

fn expire_absent_roster(session: &mut Value, now: i64) {
    // A completed result survives a delayed claim. For an unfinished match,
    // expire the whole roster before selecting a survivor: expiring only the
    // returning actor could otherwise award an equally absent opponent.
    if session["done"] == true {
        return;
    }
    if let Some(roster) = session["roster"].as_array_mut() {
        for member in roster {
            if member["abandoned"] != true
                && member["lives"].as_u64().unwrap_or(0) > 0
                && now.saturating_sub(member["lastSeen"].as_i64().unwrap_or(now)) > ABSENT_MS
            {
                member["abandoned"] = json!(true);
                member["lives"] = json!(0);
                member["eliminatedAt"] = json!(now);
            }
        }
    }
}

fn result_packet(p: &OnlinePlayer, now: i64) -> Value {
    let session = &p.save[SAVE];
    let rows = session["rewards"].as_array().cloned().unwrap_or_default();
    let mine = participant(session, &p.id).cloned().unwrap_or(Value::Null);
    if session["kind"] == "chientruong" {
        let ordered = standings(session);
        let rank = ordered
            .iter()
            .position(|m| m["id"] == p.id)
            .map(|i| i + 1)
            .unwrap_or(0);
        json!({"op":"chientruong","act":"ketqua","serverNow":now,
            "hang":rank,"soNguoi":session["roster"].as_array().map(Vec::len).unwrap_or(0),
            "tenBang":session["bracket"],"haSat":mine["kills"],"ltHaSat":0,
            "top":ordered.iter().take(10).enumerate().map(|(i,m)|json!({
                "hang":i+1,"id":m["id"],"ten":m["name"],"haSat":m["kills"]})).collect::<Vec<_>>()})
    } else {
        let opener = participant(session, session["chestOpenedBy"].as_str().unwrap_or(""));
        let stones: u64 = rows
            .iter()
            .filter(|r| r["id"] == "linh_thach")
            .filter_map(|r| r["n"].as_u64())
            .sum();
        let items: u64 = rows
            .iter()
            .filter(|r| r["id"] != "linh_thach")
            .filter_map(|r| r["n"].as_u64())
            .sum();
        json!({"op":"vetnut","act":"ket","serverNow":now,"lyDo":"ket",
            "hom":session["chestOpenedBy"].is_string(),"moiRuong":opener.map(|m|m["name"].clone()),
            "sat":mine["bossDamage"],"guc":mine["deaths"],"ve":0,
            "nhat":{"linh_thach":stones,"phu":items,"lon":if session["won"]==true {1}else{0}}})
    }
}

fn settle_result(state: &AppState, p: &mut OnlinePlayer, now: i64) -> Value {
    let already = p.save[SAVE]["rewarded"] == true;
    let spectator = p.save[SAVE]["spectator"].clone();
    // A completed elimination earns its placement; leaving early does not.
    if p.save[SAVE]["abandoned"] != true {
        p.save[SAVE]["spectator"] = json!(false);
    }
    let result = settle(state, p, now);
    if result["ok"] != true {
        p.save[SAVE]["spectator"] = spectator;
    } else if !already {
        if p.downed {
            crate::systems::combat::revive_player(p, 0.7);
            p.invuln_until_ms = now + 3_000;
        }
        push_player_state(p, "activity.reward", None);
        send_to_player(
            p,
            &json!({"op":"activity","act":"result","activity":current(state,p,now),"qua":result["qua"]}),
        );
        send_to_player(p, &result_packet(p, now));
        if p.save[SAVE]["kind"] == "vetnut" {
            send_to_player(
                p,
                &json!({"op":"vetnut","act":"ra","serverNow":now,"why":"ket"}),
            );
        }
    }
    result
}

fn record_down(session: &mut Value, p: &mut OnlinePlayer, now: i64) -> bool {
    let Some(i) = roster_index(session, &p.id) else {
        return false;
    };
    if !p.downed || session["roster"][i]["lastDown"].as_i64() == Some(p.downed_until_ms) {
        return false;
    }
    let is_war = session["kind"] == "chientruong";
    let eliminated = is_war && now - session["start"].as_i64().unwrap_or(now) >= 510_000;
    let lives = if eliminated {
        0
    } else {
        session["roster"][i]["lives"]
            .as_u64()
            .unwrap_or(0)
            .saturating_sub(1)
    };
    let revive_at = if lives == 0 {
        session["end"].as_i64().unwrap_or(now) + 1_000
    } else {
        now + if is_war { 5_000 } else { 8_000 }
    };
    p.downed_until_ms = revive_at;
    p.save[SAVE]["channel"] = Value::Null;
    let member = &mut session["roster"][i];
    member["lives"] = json!(lives);
    member["lastDown"] = json!(revive_at);
    member["deaths"] = json!(member["deaths"].as_u64().unwrap_or(0) + 1);
    if lives == 0 {
        member["eliminatedAt"] = json!(now);
    }
    send_to_player(
        p,
        &json!({"op":if is_war {"chientruong"} else {"vetnut"},
        "act":"guc","serverNow":now,"den":revive_at,"mang":lives}),
    );
    true
}

/// Called once by the native damage path after ranking has seen the fatal
/// state, and before the enclosing CombatDraft commits HP and all projections.
pub(in super::super) fn record_activity_damage(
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
    if !valid_session(a, now)
        || !valid_session(b, now)
        || a.save[SAVE]["id"] != b.save[SAVE]["id"]
        || a.save[SAVE]["done"] == true
        || a.save[SAVE]["phase"] == "queue"
        || a.id == b.id
        || a.map_id != room.map_id
        || b.map_id != room.map_id
        || a.khu != room.khu
        || b.khu != room.khu
        || a.downed
        || a.hp <= 0.0
        || !a.hp.is_finite()
        || (a.save[SAVE]["kind"] != "chientruong" && a.save[SAVE]["phase"] != "chest")
    {
        return;
    }
    let mut session = a.save[SAVE].clone();
    let Some(i) = roster_index(&session, attacker) else {
        return;
    };
    if roster_index(&session, target).is_none() {
        return;
    }
    let damage = session["roster"][i]["damage"].as_f64().unwrap_or(0.0);
    session["roster"][i]["damage"] = json!((damage + dealt).min(1e15));
    room.players.get_mut(target).unwrap().save[SAVE]["channel"] = Value::Null;
    if killed {
        let victim = room.players.get_mut(target).unwrap();
        if record_down(&mut session, victim, now) {
            let kills = session["roster"][i]["kills"].as_u64().unwrap_or(0);
            session["roster"][i]["kills"] = json!(kills.saturating_add(1));
        }
    }
    last_survivor(&mut session, now);
    session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
    sync(room, &session);
    refresh_war_ghosts(room, &session, now, None);
}

pub(in super::super) fn record_enemy_damage(session: &mut Value, attacker: &str, loss: f64) {
    if session["human"] != true || session["kind"] != "vetnut" || !loss.is_finite() || loss <= 0.0 {
        return;
    }
    if let Some(i) = roster_index(session, attacker) {
        let old = session["roster"][i]["bossDamage"].as_f64().unwrap_or(0.0);
        session["roster"][i]["bossDamage"] = json!((old + loss).min(1e15));
    }
}

pub(in super::super) fn complete_stage(state: &AppState, session: &mut Value, now: i64) -> bool {
    if session["human"] != true {
        return false;
    }
    if session["kind"] != "vetnut" || session["phase"] != "battle" {
        return true;
    }
    if session["mobs"]
        .as_array()
        .is_some_and(|m| m.iter().any(|m| m["dead"] != true))
    {
        return true;
    }
    let stage = session["stage"].as_u64().unwrap_or(1);
    if stage < 5 {
        create_stage(state, session, stage + 1);
    } else {
        session["phase"] = json!("chest");
        session["chestEnd"] = json!(now + 600_000);
        session["end"] = session["chestEnd"].clone();
        session["stageName"] = json!("Hòm Hư Không · tranh đoạt giữa người tham dự");
        if let Some(nodes) = session["objectives"].as_array_mut() {
            for node in nodes {
                node["channel"] = json!(8_000);
            }
        }
    }
    true
}

fn queue_ids(room: &MapRoom, kind: &str, band: &str, now: i64) -> Vec<String> {
    let mut ids: Vec<_> = room
        .players
        .values()
        .filter(|p| {
            managed(p)
                && p.save[SAVE]["active"] == true
                && p.save[SAVE]["phase"] == "queue"
                && p.save[SAVE]["kind"] == kind
                && p.save[SAVE]["bracket"] == band
                && p.save[SAVE]["map"] == room.map_id
                && p.save[SAVE]["khu"] == room.khu
                && now < p.save[SAVE]["end"].as_i64().unwrap_or(0)
        })
        .map(|p| (p.save[SAVE]["start"].as_i64().unwrap_or(now), p.id.clone()))
        .collect();
    ids.sort();
    ids.into_iter().map(|(_, id)| id).take(LOCAL_MAX).collect()
}

fn spawn(state: &AppState, map_id: &str, index: usize) -> Value {
    let map = state.find_map_def(map_id).unwrap_or(Value::Null);
    let width = map["width"].as_u64().unwrap_or(1).max(1) as usize;
    let height = map["height"].as_u64().unwrap_or(1).max(1) as usize;
    let tx = map["spawn"]["tx"].as_f64().unwrap_or(8.0) as i64;
    let ty = map["spawn"]["ty"].as_f64().unwrap_or(8.0) as i64;
    let angle = index as f64 * 2.399963229728653;
    let desired = (
        tx + (angle.cos() * 8.0) as i64,
        ty + (angle.sin() * 8.0) as i64,
    );
    for radius in 0_i64..32 {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let (x, y) = (desired.0 + dx, desired.1 + dy);
                if x < 0 || y < 0 || x >= width as i64 || y >= height as i64 {
                    continue;
                }
                let row = &map["ground"][y as usize];
                let key = row
                    .as_str()
                    .and_then(|r| r.chars().nth(x as usize))
                    .map(|c| c.to_string())
                    .or_else(|| row[x as usize].as_str().map(str::to_owned));
                if key.is_some_and(|key| map["legend"][key]["block"] == false) {
                    return json!({"mapId":map_id,"tx":x,"ty":y});
                }
            }
        }
    }
    warp(state, map_id, 1)
}

fn admit(state: &AppState, room: &mut MapRoom, kind: &str, band: &str, now: i64) {
    let ids: Vec<_> = queue_ids(room, kind, band, now)
        .into_iter()
        .filter(|id| eligible(state, &room.players[id], kind, now))
        .collect();
    if ids.len() < 2 {
        return;
    }
    let earliest = ids
        .iter()
        .filter_map(|id| room.players[id].save[SAVE]["start"].as_i64())
        .min()
        .unwrap_or(now);
    if now < earliest + GATHER_MS {
        return;
    }
    let s = spec(kind).unwrap();
    let unique = uuid::Uuid::new_v4();
    let khu =
        1_000_000 + u32::from_le_bytes(unique.as_bytes()[0..4].try_into().unwrap()) % 1_000_000_000;
    let mut session = json!({"human":true,"training":false,"active":true,"phase":"battle",
        "id":unique.simple().to_string(),"kind":kind,"bracket":band,"map":s.map,"khu":khu,
        "start":now,"end":now+s.minutes*60_000,"battleEnd":now+s.minutes*60_000,
        "readyAt":now+if kind=="chientruong" {8_000} else {4_000},"heartbeatAt":now,
        "stage":1,"progress":0,"done":false,"won":false,"revision":1,"clock":now,
        "power":ids.iter().map(|id|room.players[id].atk.max(10.0)).sum::<f64>(),
        "vitality":ids.iter().map(|id|room.players[id].hp_max.max(100.0)).sum::<f64>()/ids.len() as f64,
        "members":ids.iter().map(|id|json!({"id":id,"name":room.players[id].name})).collect::<Vec<_>>(),
        "roster":ids.iter().enumerate().map(|(side,id)|json!({"id":id,"name":room.players[id].name,
            "side":side,"lives":3,"kills":0,"damage":0,"bossDamage":0,"deaths":0,"lastSeen":now,
            "abandoned":false})).collect::<Vec<_>>()});
    create_stage(state, &mut session, 1);
    if kind == "chientruong" {
        session["mobs"] = json!([]);
        session["radius"] = json!(1920.0);
        session["center"] = json!({"x":2048,"y":2048});
        session["stageName"] = json!("Vạn Hoang · sinh tồn giữa người tham dự");
        let mut objectives = Vec::new();
        for i in 0..10 {
            objectives.push(json!({"id":format!("huyet_lan_{i}"),
            "name":"Vạn Hoang Huyết Lan","x":1968.0+(i%5)as f64*48.0,"y":1968.0+(i/5)as f64*160.0,
            "done":false,"optional":true,"channel":2000,"item":"van_hoang_huyet_lan"}));
        }
        session["objectives"] = json!(objectives);
    }
    for (index, id) in ids.iter().enumerate() {
        let p = room.players.get_mut(id).unwrap();
        let back =
            json!({"mapId":p.map_id,"khu":p.khu,"tx":(p.x/32.0).floor(),"ty":(p.y/32.0).floor()});
        let mut destination = spawn(state, s.map, index);
        destination["khu"] = json!(khu);
        let n = usage(p, kind, now) + 1;
        p.save["flags"]["activity_daily"][kind] = json!({"day":day(now),"n":n});
        if kind == "vetnut" {
            crate::systems::combat::remove_bag_item(&mut p.save, "hu_khong_lenh", 1);
        }
        p.save[SAVE] = session.clone();
        p.save[SAVE]["return"] = back;
        p.save[SAVE]["rewarded"] = json!(false);
        p.save[SAVE]["pendingWarp"] = destination;
        project(p, &session);
        p.fly = 0;
        p.do_sat = false;
        p.invuln_until_ms = session["readyAt"].as_i64().unwrap();
        if kind == "chientruong" {
            crate::systems::combat::put_status(p, "root", json!({"until":now+5_000}), now);
        }
        push_player_state(p, "activity.admitted", None);
        send_entry(p, now);
    }
}

fn send_entry(p: &OnlinePlayer, now: i64) {
    let s = &p.save[SAVE];
    if s["kind"] == "chientruong" {
        send_to_player(
            p,
            &json!({"op":"chientruong","act":"tha","serverNow":now,
            "tenBang":s["bracket"],"n":s["members"].as_array().map(Vec::len).unwrap_or(0),
            "khoaMs":(s["readyAt"].as_i64().unwrap_or(now)-now).max(0)}),
        );
        send_to_player(
            p,
            &json!({"op":"chientruong","act":"bo","serverNow":now,
            "t0":s["start"],"r0":1920,"tam":{"x":2048,"y":2048},
            "ds":RINGS.iter().map(|(_,_,_,factor,_)|json!({"x":2048,"y":2048,"r":1920.0*factor})).collect::<Vec<_>>()}),
        );
        if s["spectator"] == true && s["active"] == true && s["done"] != true {
            send_war_ghost(p, now);
        }
    } else {
        send_to_player(
            p,
            &json!({"op":"vetnut","act":"vao","serverNow":now,"map":s["map"],
            "ten":"Vết Nứt · luật máy chủ cục bộ","tt":if s["phase"]=="chest" {"HOM"} else {"DANG"},
            "t0":s["readyAt"],"den":s["end"],"homDen":s["chestEnd"],"mang":s["lives"],
            "vao":s["members"].as_array().map(Vec::len).unwrap_or(0)}),
        );
    }
}

fn status(state: &AppState, room: &MapRoom, p: &OnlinePlayer, kind: &str, now: i64) -> Value {
    let band = bracket(p).unwrap_or("");
    let ids = queue_ids(room, kind, band, now);
    let mine = &p.save[SAVE];
    let queued = managed(p) && mine["active"] == true && mine["phase"] == "queue";
    let entered = managed(p) && mine["active"] == true && mine["phase"] != "queue";
    let st = json!({"local":true,"serverNow":now,"gd":if entered {"DANG_DAU"} else {"DANG_KY"},
        "mo":true,"daGhi":queued||entered,"daVao":entered,"dangTrong":entered,
        "trangThai":if entered {if mine["spectator"]==true {"LOAI"} else {"DANG_DAU"}} else if queued {"DANG_KY"} else {"CHUA_GHI"},
        "bang":band,"tenBang":band,"nguong":2,"toiDa":LOCAL_MAX,"soNguoiBang":{band:ids.len()},
        "luot":{"da":usage(p,kind,now),"toiDa":spec(kind).unwrap().daily},
        "queue":{"count":ids.len(),"minimum":2,"maximum":LOCAL_MAX,"gatherMs":GATHER_MS},
        "toi":{"duDieuKien":eligible(state,p,kind,now)||entered},"session":if managed(p) {current(state,p,now)} else {Value::Null}});
    json!({"ok":true,"serverNow":now,"st":st,"vn":st,"activity":current(state,p,now)})
}

fn heartbeat(state: &AppState, p: &OnlinePlayer, session: &Value, now: i64) {
    let alive = session["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["lives"].as_u64().unwrap_or(0) > 0 && m["abandoned"] != true)
        .count();
    send_to_player(
        p,
        &json!({"op":"activity","act":"state","activity":current(state,p,now)}),
    );
    let war = session["kind"] == "chientruong";
    send_to_player(
        p,
        &json!({"op":if war {"chientruong"} else {"vetnut"},"act":"nhip","serverNow":now,
        "tt":if session["phase"]=="chest" {"HOM"} else {"DANG"},"den":session["end"],
        "t0":session["readyAt"],"homDen":session["chestEnd"],"mang":p.save[SAVE]["lives"],
        "hoiSinhDen":if p.downed {p.downed_until_ms}else{0},"khienDen":p.invuln_until_ms,
        "haSat":p.save[SAVE]["kills"],"con":alive,"so":alive,"vao":session["members"].as_array().map(Vec::len).unwrap_or(0),
        "trangThai":if p.save[SAVE]["spectator"]==true {"LOAI"} else {"DANG"},"hpMax":p.hp_max}),
    );
}

fn tick_inner(state: &AppState, room: &mut MapRoom, now: i64) {
    let queued: Vec<_> = room
        .players
        .values()
        .filter(|p| {
            managed(p) && p.save[SAVE]["phase"] == "queue" && p.save[SAVE]["active"] == true
        })
        .map(|p| p.id.clone())
        .collect();
    for id in queued {
        let p = room.players.get_mut(&id).unwrap();
        if now >= p.save[SAVE]["end"].as_i64().unwrap_or(0)
            || p.save[SAVE]["map"] != room.map_id
            || p.save[SAVE]["khu"] != room.khu
            || !eligible(state, p, p.save[SAVE]["kind"].as_str().unwrap(), now)
        {
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["phase"] = json!("cancelled");
            push_player_state(p, "activity.queue_expired", None);
        }
    }
    for kind in ["chientruong", "vetnut"] {
        for band in ["luyen_khi", "truc_co"] {
            admit(state, room, kind, band, now);
        }
    }
    let sessions: std::collections::BTreeSet<_> = room
        .players
        .values()
        .filter(|p| {
            managed(p) && p.save[SAVE]["active"] == true && p.save[SAVE]["phase"] != "queue"
        })
        .filter_map(|p| p.save[SAVE]["id"].as_str().map(str::to_owned))
        .collect();
    for id in sessions {
        let Some(seed) = room.players.values().find(|p| p.save[SAVE]["id"] == id) else {
            continue;
        };
        let mut session = shared_from(state, seed);
        if session["map"] != room.map_id || session["khu"] != room.khu {
            continue;
        }
        let previous = session.clone();
        let due = now >= session["heartbeatAt"].as_i64().unwrap_or(0) + 1_000;
        let members = session["roster"].as_array().cloned().unwrap_or_default();
        for (i, m) in members.iter().enumerate() {
            if session["done"] == true {
                break;
            }
            let Some(pid) = m["id"].as_str() else {
                continue;
            };
            if m["abandoned"] == true || m["lives"].as_u64().unwrap_or(0) == 0 {
                continue;
            }
            let present = room
                .players
                .get(pid)
                .is_some_and(|p| p.save[SAVE]["id"] == id && p.save[SAVE]["active"] == true);
            if !present && now.saturating_sub(m["lastSeen"].as_i64().unwrap_or(now)) > ABSENT_MS {
                session["roster"][i]["abandoned"] = json!(true);
                session["roster"][i]["lives"] = json!(0);
                session["roster"][i]["eliminatedAt"] = json!(now);
                continue;
            }
            if let Some(p) = room
                .players
                .get_mut(pid)
                .filter(|p| p.save[SAVE]["id"] == id && p.save[SAVE]["active"] == true)
            {
                let root_until = session["start"].as_i64().unwrap_or(now) + 5_000;
                if session["kind"] == "chientruong"
                    && now < root_until
                    && !crate::systems::combat::status_active(p, "root", now)
                {
                    // Transport changes map epochs, so restore only the still
                    // remaining opening lock in the admitted destination.
                    crate::systems::combat::put_status(p, "root", json!({"until":root_until}), now);
                }
                if due {
                    session["roster"][i]["lastSeen"] = json!(now);
                }
                record_down(&mut session, p, now);
                if p.downed
                    && now >= p.downed_until_ms
                    && session["roster"][i]["lives"].as_u64().unwrap_or(0) > 0
                {
                    crate::systems::combat::revive_player(p, 0.7);
                    p.invuln_until_ms = now + 3_000;
                    send_to_player(
                        p,
                        &json!({"op":if session["kind"]=="chientruong" {"chientruong"} else {"vetnut"},
                        "act":"hoiSinh","serverNow":now,"mang":session["roster"][i]["lives"]}),
                    );
                }
            }
        }
        last_survivor(&mut session, now);
        if session["kind"] == "chientruong" && session["done"] != true {
            let elapsed = now - session["start"].as_i64().unwrap_or(now);
            let (mut radius, mut loss) = (1920.0, 0.01);
            for (index, (at, wait, shrink, factor, damage)) in RINGS.iter().enumerate() {
                if elapsed < *at {
                    break;
                }
                let from = if index == 0 {
                    1920.0
                } else {
                    RINGS[index - 1].3 * 1920.0
                };
                let t = ((elapsed - at - wait) as f64 / *shrink as f64).clamp(0.0, 1.0);
                radius = from + (*factor * 1920.0 - from) * t;
                loss = *damage;
            }
            session["radius"] = json!(radius);
            if now / 1000 > session["zoneAt"].as_i64().unwrap_or(0) {
                session["zoneAt"] = json!(now / 1000);
                for p in room
                    .players
                    .values_mut()
                    .filter(|p| p.save[SAVE]["id"] == id && !p.downed)
                {
                    if participant(&session, &p.id)
                        .is_some_and(|m| m["lives"].as_u64().unwrap_or(0) > 0)
                        && (p.x - 2048.0).hypot(p.y - 2048.0) > radius
                    {
                        p.hp = (p.hp - p.hp_max * loss).max(0.0);
                        if p.hp <= 0.0 {
                            crate::systems::combat::knock_down_player(p, now);
                            record_down(&mut session, p, now);
                        }
                    }
                }
            }
        }
        if session["done"] != true
            && now
                >= if session["phase"] == "chest" {
                    session["end"].as_i64().unwrap_or(0)
                } else {
                    session["battleEnd"].as_i64().unwrap_or(0)
                }
        {
            let winner = if session["kind"] == "chientruong" {
                session["roster"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|m| m["abandoned"] != true)
                    .max_by(|a, b| {
                        a["lives"]
                            .as_u64()
                            .cmp(&b["lives"].as_u64())
                            .then(a["kills"].as_u64().cmp(&b["kills"].as_u64()))
                            .then(
                                a["damage"]
                                    .as_f64()
                                    .unwrap_or(0.0)
                                    .total_cmp(&b["damage"].as_f64().unwrap_or(0.0)),
                            )
                            .then_with(|| b["id"].as_str().cmp(&a["id"].as_str()))
                    })
                    .and_then(|m| m["id"].as_str().map(str::to_owned))
            } else {
                None
            };
            finish(&mut session, winner, now);
        }
        last_survivor(&mut session, now);
        if due {
            session["heartbeatAt"] = json!(now);
        }
        if session != previous {
            session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
        }
        sync(room, &session);
        if due || session != previous {
            refresh_war_ghosts(room, &session, now, None);
        }
        if session["done"] != true {
            load_stage(state, room, &session);
        }
        for p in room
            .players
            .values_mut()
            .filter(|p| p.save[SAVE]["id"] == id)
        {
            if p.save[SAVE]["done"] == true && p.save[SAVE]["rewarded"] != true {
                settle_result(state, p, now);
            }
            if due && p.save[SAVE]["active"] == true {
                heartbeat(state, p, &session, now);
            }
        }
    }
}

pub(in super::super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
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
    draft.publish(state, room, "activity.human.tick");
}

fn handle_inner(
    state: &AppState,
    room: &mut MapRoom,
    player: &str,
    kind: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let p = &room.players[player];
    if matches!(action, "vao" | "mo" | "ghiDanh" | "tim" | "chapNhan") {
        if managed(p) && p.save[SAVE]["active"] == true {
            if p.save[SAVE]["kind"] != kind {
                return fail("Đang ghép hoạt động khác.");
            }
            if p.save[SAVE]["phase"] != "queue" {
                let mut session = shared_from(state, p);
                let previous = session.clone();
                expire_absent_roster(&mut session, now);
                last_survivor(&mut session, now);
                if now >= session["end"].as_i64().unwrap_or(0) {
                    finish(&mut session, None, now);
                }
                if session != previous {
                    session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
                }
                sync(room, &session);
                let Some(i) = roster_index(&session, player) else {
                    return fail("Không thuộc danh sách trận.");
                };
                if session["roster"][i]["abandoned"] == true {
                    let p = room.players.get_mut(player).unwrap();
                    for key in SHARED {
                        p.save[SAVE][*key] = session[*key].clone();
                    }
                    project(p, &session);
                    p.save[SAVE]["done"] = json!(true);
                    p.save[SAVE]["abandoned"] = json!(true);
                    return settle_result(state, p, now);
                }
                let destination = warp(
                    state,
                    session["map"].as_str().unwrap(),
                    session["khu"].as_u64().unwrap() as u32,
                );
                let p = room.players.get_mut(player).unwrap();
                for key in SHARED {
                    p.save[SAVE][*key] = session[*key].clone();
                }
                project(p, &session);
                p.save[SAVE]["pendingWarp"] = destination;
                send_entry(p, now);
                refresh_war_ghosts(room, &session, now, None);
            }
            return json!({"ok":true,"queued":room.players[player].save[SAVE]["phase"]=="queue"});
        }
        if !eligible(state, p, kind, now) {
            return fail("Chưa đủ điều kiện; cần người thật, cảnh giới, lượt và vé phù hợp.");
        }
        let band = bracket(p).unwrap();
        if queue_ids(room, kind, band, now).len() >= LOCAL_MAX {
            return fail("Hàng ghép cục bộ đã đủ người.");
        }
        let p = room.players.get_mut(player).unwrap();
        p.save[SAVE] = json!({"human":true,"training":false,"active":true,"kind":kind,"phase":"queue",
            "id":uuid::Uuid::new_v4().simple().to_string(),"bracket":band,"map":p.map_id,"khu":p.khu,
            "start":now,"end":now+QUEUE_MS,"done":false,"rewarded":false,"revision":1});
        push_player_state(p, "activity.queue", None);
        admit(state, room, kind, band, now);
        return json!({"ok":true,"queued":room.players[player].save[SAVE]["phase"]=="queue","toast":"Đã ghi danh ghép với người thật; chưa trừ lượt hoặc vé khi đang chờ."});
    }
    if !managed(p) || p.save[SAVE]["kind"] != kind {
        return fail("Chưa tham gia hoạt động này.");
    }
    if action == "theoDoi" {
        let session = shared_from(state, p);
        if kind != "chientruong"
            || !war_ghost(p, &session)
            || now >= session["end"].as_i64().unwrap_or(0)
            || p.map_id != room.map_id
            || p.khu != room.khu
            || p.map_id != session["map"].as_str().unwrap_or("")
            || session["khu"].as_u64() != Some(p.khu as u64)
        {
            return fail("Chỉ người đã bị loại trong trận này được theo dõi.");
        }
        sync(room, &session);
        refresh_war_ghosts(
            room,
            &session,
            now,
            Some((player, payload["huong"].as_i64().unwrap_or(1))),
        );
        return json!({"ok":true,"watch":room.players[player].save[SAVE]["watch"]});
    }
    if matches!(action, "roi" | "huy" | "thoiXem" | "dauHang") {
        if p.save[SAVE]["phase"] == "queue" {
            let p = room.players.get_mut(player).unwrap();
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["phase"] = json!("cancelled");
            push_player_state(p, "activity.queue_cancelled", None);
            return json!({"ok":true});
        }
        let mut session = shared_from(state, p);
        if session["done"] != true {
            if let Some(i) = roster_index(&session, player) {
                session["roster"][i]["abandoned"] = json!(true);
                session["roster"][i]["lives"] = json!(0);
                session["roster"][i]["eliminatedAt"] = json!(now);
            }
            last_survivor(&mut session, now);
            session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
        }
        sync(room, &session);
        let p = room.players.get_mut(player).unwrap();
        p.save[SAVE]["done"] = json!(true);
        p.save[SAVE]["abandoned"] = json!(true);
        let result = settle_result(state, p, now);
        if result["ok"] == true {
            push_player_state(p, "activity.abandon", None);
        }
        return result;
    }
    if matches!(action, "nhan" | "nhanThuong") {
        let p = room.players.get_mut(player).unwrap();
        return settle_result(state, p, now);
    }
    if matches!(action, "interact" | "moRuong" | "hut" | "nhat") {
        if !valid_session(p, now) || p.downed {
            return fail("Không thể tương tác ở giai đoạn này.");
        }
        let mut session = shared_from(state, p);
        if kind == "vetnut"
            && (session["phase"] != "chest"
                || participant(&session, player)
                    .and_then(|m| m["bossDamage"].as_f64())
                    .unwrap_or(0.0)
                    <= 0.0)
        {
            return fail("Cần góp sát thương thật lên thủ vệ và đợi giai đoạn Hòm.");
        }
        let p = room.players.get_mut(player).unwrap();
        for key in SHARED {
            p.save[SAVE][*key] = session[*key].clone();
        }
        project(p, &session);
        let result = interact(state, p, payload, now);
        if result["ok"] == true {
            session = p.save[SAVE].clone();
            if kind == "vetnut"
                && session["objectives"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|o| o["id"] == "hom_hu_khong" && o["done"] == true)
            {
                session["chestOpenedBy"] = json!(player);
                finish(&mut session, Some(player.to_owned()), now);
            }
            sync(room, &session);
        }
        return result;
    }
    if action == "hoiSinh" {
        return json!({"ok":true,"toast":"Máy chủ tự hồi sinh đúng thời gian và số mạng."});
    }
    fail("Thao tác này chưa có luật trong trận người thật cục bộ.")
}

pub(in super::super) fn handle(
    state: &AppState,
    room: &mut MapRoom,
    player: &str,
    kind: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if !matches!(kind, "chientruong" | "vetnut") {
        return None;
    }
    // Existing explicitly-created NPC sessions retain their original handler.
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
        let p = &room.players[player];
        if kind == "chientruong"
            && managed(p)
            && p.save[SAVE]["active"] == true
            && p.save[SAVE]["phase"] != "queue"
            && p.save[SAVE]["done"] != true
        {
            send_entry(p, now);
        }
        return Some(status(state, room, &room.players[player], kind, now));
    }
    if action == "muaVe" {
        return None;
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(fail("Đang đồng bộ lượt trước."));
    }
    let receipt = match command_receipt(state, &room.players[player], kind, action, payload) {
        Ok(receipt) => receipt,
        Err(reply) => return Some(reply),
    };
    if matches!(action, "vao" | "mo" | "ghiDanh" | "tim" | "chapNhan")
        && room.players.get(player).is_some_and(|p| {
            super::human_managed(p)
                && p.save[SAVE]["active"] != true
                && p.save[SAVE]["phase"] == "done"
        })
    {
        let retained = super::retain_before_replace(state, room, player);
        if retained["ok"] != true {
            return Some(retained);
        }
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let result = handle_inner(state, &mut draft.room, player, kind, action, payload, now);
    if result["ok"] != true {
        return Some(result);
    }
    let mut out = status(state, &draft.room, &draft.room.players[player], kind, now);
    if let Some(fields) = result.as_object() {
        for (key, value) in fields {
            out[key] = value.clone();
        }
    }
    if let Some(receipt) = receipt {
        remember_command(draft.room.players.get_mut(player).unwrap(), receipt, &out);
    }
    if !draft.publish(state, room, "activity.human.command") {
        return Some(
            json!({"ok":false,"why":"Chưa xác nhận lưu trữ; hãy đồng bộ lại trạng thái."}),
        );
    }
    Some(out)
}

pub(super) struct CommandReceipt {
    session: String,
    rid: u64,
    intent: Value,
}

/// The room command shares the ordinary activity receipt book, but the receipt
/// must commit with every admitted account in this CombatDraft transaction.
pub(super) fn command_receipt(
    state: &AppState,
    p: &OnlinePlayer,
    kind: &str,
    action: &str,
    payload: &Value,
) -> Result<Option<CommandReceipt>, Value> {
    let Some(session) = state.active_sessions.get(&p.user_id) else {
        return Ok(None);
    };
    let Some(rid) = payload["rid"]
        .as_u64()
        .filter(|rid| *rid > 0 && *rid <= 9_007_199_254_740_991)
    else {
        return Err(fail("Mã yêu cầu hoạt động không hợp lệ."));
    };
    let session = format!("{:x}", Sha256::digest(session.as_bytes()));
    let mut args = payload.clone();
    if let Some(object) = args.as_object_mut() {
        for key in ["rid", "requestId", "session", "sessionId"] {
            object.remove(key);
        }
    }
    let intent = json!({"cmd":format!("{kind}.{action}"),"args":args});
    let book = &p.save["flags"][RECEIPTS];
    if book["session"] == session {
        if let Some(old) = book["receipts"].get(rid.to_string().as_str()) {
            return Err(if old["intent"] == intent {
                old["result"].clone()
            } else {
                fail("Mã yêu cầu đã dùng cho thao tác khác.")
            });
        }
        if book["lastRid"].as_u64().unwrap_or(0) >= rid {
            return Err(fail("Yêu cầu đã cũ; hãy mở lại bảng hoạt động."));
        }
    }
    Ok(Some(CommandReceipt {
        session,
        rid,
        intent,
    }))
}

pub(super) fn remember_command(p: &mut OnlinePlayer, receipt: CommandReceipt, result: &Value) {
    if !p.save["flags"].is_object() {
        p.save["flags"] = json!({});
    }
    if p.save["flags"][RECEIPTS]["session"] != receipt.session
        || !p.save["flags"][RECEIPTS]["receipts"].is_object()
    {
        p.save["flags"][RECEIPTS] = json!({"session":receipt.session,"lastRid":0,"receipts":{}});
    }
    let book = &mut p.save["flags"][RECEIPTS];
    book["lastRid"] = json!(receipt.rid);
    book["receipts"][receipt.rid.to_string()] = json!({"intent":receipt.intent,"result":result});
    let rows = book["receipts"].as_object_mut().unwrap();
    while rows.len() > 64 {
        let Some(key) = rows
            .keys()
            .min_by_key(|key| key.parse::<u64>().unwrap_or(0))
            .cloned()
        else {
            break;
        };
        rows.remove(&key);
    }
}

#[cfg(test)]
#[path = "social_activity_pvp_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "social_activity_pvp_spectator_tests.rs"]
mod spectator_tests;
