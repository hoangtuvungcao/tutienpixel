//! Outsider spectators retain their own return point and never become roster
//! members. A 45-second disconnected-seat grace is a disclosed local policy.
use super::*;

fn sessions(state: &AppState, room: &MapRoom, now: i64) -> Vec<Value> {
    let mut rows = std::collections::BTreeMap::<String, Value>::new();
    for s in state
        .accounts
        .iter()
        .map(|a| a.save[SAVE].clone())
        .chain(room.players.values().map(|p| p.save[SAVE].clone()))
    {
        if s["human"] != true
            || s["guildTeams"] != true
            || s["kind"] != "tmc"
            || s["tmcViewer"] == true
            || !s["roster"].is_array()
        {
            continue;
        }
        let Some(id) = s["id"].as_str() else { continue };
        if rows.get(id).is_none_or(|old| {
            old["revision"].as_u64().unwrap_or(0) <= s["revision"].as_u64().unwrap_or(0)
        }) {
            rows.insert(id.to_owned(), s);
        }
    }
    rows.into_values()
        .filter(|s| {
            s["active"] == true
                && s["done"] != true
                && s["end"].as_i64().unwrap_or(0) > now
                && matches!(
                    s["phase"].as_str(),
                    Some("entry" | "countdown" | "battle" | "rest")
                )
        })
        .take(64)
        .collect()
}

fn viewers(state: &AppState, room: &MapRoom, match_id: &Value, except: &str, now: i64) -> usize {
    let mut seats = std::collections::BTreeMap::new();
    for (id, s) in state
        .accounts
        .iter()
        .map(|a| (a.user_id.clone(), a.save[SAVE].clone()))
        .chain(
            room.players
                .values()
                .map(|p| (p.id.clone(), p.save[SAVE].clone())),
        )
    {
        seats.insert(id, s);
    }
    seats
        .into_iter()
        .filter(|(id, s)| {
            id != except
                && s["id"] == *match_id
                && s["tmcViewer"] == true
                && s["active"] == true
                && s["end"].as_i64().unwrap_or(0) > now
                && now.saturating_sub(s["watchSeenAt"].as_i64().unwrap_or(0)) <= ABSENT
        })
        .count()
}

pub(super) fn caps(state: &AppState, room: &MapRoom, now: i64) -> Vec<Value> {
    sessions(state, room, now)
        .iter()
        .map(|s| {
            let mut cap = tran(s, now);
            cap["xem"] = json!(viewers(state, room, &s["id"], "", now));
            cap
        })
        .collect()
}

pub(super) fn leave(state: &AppState, p: &mut OnlinePlayer, now: i64) -> Value {
    if p.save[SAVE]["tmcViewer"] != true {
        return fail("Đạo hữu không ở chế độ xem.");
    }
    if p.save[SAVE]["active"] != true {
        return json!({"ok":true,"qua":[]});
    }
    p.save[SAVE]["active"] = json!(false);
    p.save[SAVE]["done"] = json!(true);
    p.save[SAVE]["won"] = json!(false);
    p.save[SAVE]["rewarded"] = json!(true);
    p.save[SAVE]["rewards"] = json!([]);
    p.save[SAVE]["settledAt"] = json!(now);
    let back = p.save[SAVE]["return"].clone();
    p.save[SAVE]["pendingWarp"] = if back.is_object() {
        back
    } else {
        warp(state, "tan_vien", 1)
    };
    send_to_player(p, &json!({"op":"tmc","act":"thoiXem","serverNow":now}));
    send_to_player(
        p,
        &json!({"op":"activity","act":"state","activity":current(state,p,now)}),
    );
    json!({"ok":true,"qua":[]})
}

pub(super) fn watch(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    args: &Value,
    now: i64,
) -> Value {
    let p = &room.players[id];
    let was_watching =
        managed(p) && p.save[SAVE]["tmcViewer"] == true && p.save[SAVE]["active"] == true;
    if p.id != p.user_id
        || !state.accounts.contains_key(&p.user_id)
        || (!was_watching && super::super::super::activity_active(p))
        || crate::systems::tournament::active(p)
        || crate::systems::social_competitions::ladder_active(p)
        || crate::systems::social_competitions::has_convoy(p)
        || p.downed
        || !p.hp.is_finite()
        || p.hp <= 0.0
        || p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
    {
        return fail("Hãy kết thúc hoạt động hiện tại và hồi phục trước khi xem.");
    }
    let Some(s) = sessions(state, room, now)
        .into_iter()
        .find(|s| s["id"] == args["capId"])
    else {
        return fail("Cặp đấu đã kết thúc hoặc không còn để xem.");
    };
    if member(&s, id).is_some() {
        return fail("Thành viên cặp đấu dùng Vào Sân để trở lại.");
    }
    if viewers(state, room, &s["id"], id, now) >= 30 {
        return fail("Sân đã đủ 30 người xem.");
    }
    let back = if was_watching {
        p.save[SAVE]["return"].clone()
    } else {
        json!({"mapId":p.map_id,"khu":p.khu,"tx":p.x/32.0,"ty":p.y/32.0})
    };
    let p = room.players.get_mut(id).unwrap();
    p.save[SAVE] = s;
    p.save[SAVE]["return"] = back;
    p.save[SAVE]["tmcViewer"] = json!(true);
    p.save[SAVE]["active"] = json!(true);
    p.save[SAVE]["spectator"] = json!(true);
    p.save[SAVE]["rewarded"] = json!(false);
    p.save[SAVE]["won"] = json!(false);
    p.save[SAVE]["watchSeenAt"] = json!(now);
    p.save[SAVE]["kills"] = json!(0);
    p.save[SAVE]["damage"] = json!(0);
    p.save[SAVE]["lives"] = json!(0);
    p.save[SAVE]["me"] = json!(id);
    p.save[SAVE]["pendingWarp"] =
        json!({"mapId":"san_dau_vip","khu":p.save[SAVE]["khu"],"tx":19,"ty":26});
    p.meditating = false;
    p.fly = 0;
    p.do_sat = false;
    p.do_sat_until_ms = 0;
    p.duel_target_id = None;
    send_to_player(p, &tran(&p.save[SAVE], now));
    json!({"ok":true,"watching":true})
}

pub(super) fn refresh(state: &AppState, room: &mut MapRoom, now: i64) {
    let live = sessions(state, room, now);
    let ids: Vec<_> = room
        .players
        .values()
        .filter(|p| {
            managed(p) && p.save[SAVE]["tmcViewer"] == true && p.save[SAVE]["active"] == true
        })
        .map(|p| p.id.clone())
        .collect();
    let mut changed = Vec::new();
    for id in ids {
        let p = room.players.get_mut(&id).unwrap();
        let Some(s) = live.iter().find(|s| s["id"] == p.save[SAVE]["id"]) else {
            leave(state, p, now);
            changed.push(id);
            continue;
        };
        // Expired disconnected seats return outside. An explicit xemTran or
        // vao command can then reserve capacity under the admission mutex.
        let stale = now.saturating_sub(p.save[SAVE]["watchSeenAt"].as_i64().unwrap_or(0)) > ABSENT;
        if stale {
            leave(state, p, now);
            changed.push(id);
            continue;
        }
        let due = now.saturating_sub(p.save[SAVE]["watchSeenAt"].as_i64().unwrap_or(0)) >= 1_000;
        for key in SHARED {
            p.save[SAVE][*key] = s[*key].clone();
        }
        project_save(&mut p.save, &id, s);
        if due {
            p.save[SAVE]["watchSeenAt"] = json!(now);
            send_to_player(p, &tran(s, now));
            changed.push(id);
        }
    }
    for id in changed {
        let p = &room.players[&id];
        send_to_player(p, &native_status(state, room, p, now));
    }
}
