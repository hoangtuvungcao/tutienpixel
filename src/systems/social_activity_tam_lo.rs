//! Native public controls over the disclosed local three-stage NPC trial.
use super::{SAVE, SHARED};
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{add_bag_item, bag_item_count, remove_bag_item, send_to_player};
use serde_json::{json, Value};

const RULES: &str = "Thử luyện Tam Lộ cục bộ mở cả ngày: một người, từ Luyện Khí tầng 7, hai lượt/ngày, 25 phút, ba mạng. Hạ chín vệ binh, phá ba trụ rồi phá nhà chính. Đây không phải trận 5v5: không có lính tự đi đường, rừng, Rồng, Baron hoặc bảng xếp hạng PvP. Về Thành niệm 8 giây, bị hủy khi di chuyển, giao chiến hoặc mất máu; xong trở về điểm xuất phát và hồi đầy sinh lực. Xem tối đa ba lượt đang diễn ra, tối đa 20 người xem/lượt, không trừ lượt và không có thưởng. Thắng nhận 300 Linh Thạch và 10 Điểm Tam Lộ; thua hợp lệ nhận 150 và 5; rời sớm không có thưởng.";
const RECALL_MS: i64 = 8_000;

fn is_trial(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["kind"] == "tamlo" && p.save[SAVE]["nativeTamLo"] != true
}
fn here(p: &OnlinePlayer, now: i64) -> bool {
    is_trial(p)
        && p.save[SAVE]["active"] == true
        && p.save[SAVE]["done"] != true
        && p.save[SAVE]["map"] == p.map_id
        && p.save[SAVE]["khu"].as_u64() == Some(p.khu as u64)
        && p.save[SAVE]["end"].as_i64().unwrap_or(0) > now
}

pub(super) fn status(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let s = super::spec("tamlo").unwrap();
    let allowed = super::allowed(state, p, s, now);
    let inside = is_trial(p) && p.save[SAVE]["active"] == true;
    json!({"op":"tl","act":"st","serverNow":now,"local":true,"rules":RULES,
        "lich":{"id":format!("local:{}",super::day(now))},"trongTran":inside,
        "duDieuKien":allowed.is_ok(),"tuCachWhy":allowed.err(),
        "remaining":s.daily.saturating_sub(super::usage(p,"tamlo",now)),
        "daGhi":inside,"trangThai":if inside{"DANG_DAU"}else{"DANG_KY"},
        "tenBang":"Thử luyện NPC cục bộ","soXem":sessions(state,now).len()})
}

pub(super) fn enemy_defeated(session: &mut Value) {
    if session["kind"] == "tamlo" {
        session["tamLoKills"] = json!(session["tamLoKills"]
            .as_u64()
            .unwrap_or(0)
            .saturating_add(1));
    }
}

pub(super) fn record_result(save: &mut Value) {
    if save[SAVE]["kind"] != "tamlo"
        || save[SAVE]["nativeTamLo"] == true
        || save[SAVE]["abandoned"] == true
        || save[SAVE]["spectator"] == true
    {
        return;
    }
    let won = save[SAVE]["won"] == true;
    let kills = save[SAVE]["tamLoKills"].as_u64().unwrap_or(0);
    if !save["flags"]["tamLoLocal"].is_object() {
        save["flags"]["tamLoLocal"] = json!({});
    }
    let stats = &mut save["flags"]["tamLoLocal"];
    for (key, n) in [
        ("tran", 1),
        (if won { "thang" } else { "thua" }, 1),
        ("tong", if won { 10 } else { 5 }),
        ("ha", kills),
    ] {
        stats[key] = json!(stats[key].as_u64().unwrap_or(0).saturating_add(n));
    }
}

fn scores(session: &Value) -> (u64, u64, f64) {
    let stage = session["stage"].as_u64().unwrap_or(1);
    let destroyed = if stage > 2 {
        3
    } else if stage == 2 {
        session["mobs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["dead"] == true)
            .count() as u64
    } else {
        0
    };
    let nexus = if stage >= 3 {
        session["mobs"]
            .as_array()
            .and_then(|m| m.first())
            .map(|m| {
                (m["hp"].as_f64().unwrap_or(0.0) / m["max"].as_f64().unwrap_or(1.0).max(1.0))
                    .clamp(0.0, 1.0)
            })
            .unwrap_or(0.0)
    } else {
        1.0
    };
    (
        session["tamLoKills"].as_u64().unwrap_or(0),
        destroyed,
        nexus,
    )
}

fn roster(p: &OnlinePlayer) -> Vec<Value> {
    p.save[SAVE]["members"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| {
            json!({
        "id":m["id"],"ten":m["name"],"doi":0,"canh":p.save["realm"]})
        })
        .collect()
}

pub(super) fn send_state(state: &AppState, p: &OnlinePlayer, now: i64, resume: bool) {
    send_to_player(p, &status(state, p, now));
    if !is_trial(p) {
        return;
    }
    let s = &p.save[SAVE];
    if s["active"] != true && !(s["done"] == true && p.map_id == "tam_lo") {
        return;
    }
    let spectator = s["spectator"] == true;
    if resume && s["active"] == true {
        send_to_player(
            p,
            &json!({"op":"tl","act":if spectator{"xem"}else{"ghep"},"local":true,"rules":RULES,
            "serverNow":now,"id":s["id"],"doi":0,"ds":roster(p),"trangThai":"DANG_DAU",
            "t0":s["start"],"tenBang":"Thử luyện NPC cục bộ","soTran":1,"khoi":true}),
        );
        send_to_player(p, &json!({"op":"tl","act":"khoi","serverNow":now}));
    }
    let (kills, towers, nexus) = scores(s);
    send_to_player(
        p,
        &json!({"op":"tl","act":"nhip","local":true,"serverNow":now,
        "t":now.saturating_sub(s["start"].as_i64().unwrap_or(now)).max(0),"cd":false,"stageName":s["stageName"],
        "ha":[kills,0],"tru":[towers,0],"nha":[1,nexus],
        "rong":{"so":0,"tran":0,"song":false,"luc":0,"dd":[0,0]},
        "baron":{"song":false,"luc":0,"den":[0,0]}}),
    );
    send_to_player(
        p,
        &json!({"op":"tl","act":"bang","serverNow":now,"ds":
        roster(p).into_iter().map(|mut row|{row["ha"]=json!(kills);row["chet"]=json!(3_u64.saturating_sub(s["lives"].as_u64().unwrap_or(3)));row["tro"]=json!(0);row["song"]=json!(!p.downed);row}).collect::<Vec<_>>() }),
    );
    if s["recall"].is_object() {
        send_to_player(
            p,
            &json!({"op":"tl","act":"hoiThanh","serverNow":now,"bat":s["recall"]["bat"],"den":s["recall"]["den"]}),
        );
    }
    if p.downed && s["active"] == true {
        send_to_player(
            p,
            &json!({"op":"tl","act":"guc","serverNow":now,"den":p.downed_until_ms}),
        );
    }
    if s["done"] == true {
        send_to_player(
            p,
            &json!({"op":"tl","act":"ketqua","local":true,"serverNow":now,
            "ketQua":if s["won"]==true{"thang"}else{"thua"},"thang":if s["won"]==true{0}else{1},
            "xem":spectator,"tenBang":"Thử luyện NPC cục bộ","lyDo":if s["won"]==true{"nha"}else if s["surrendered"]==true{"dau_hang"}else{"het_gio"},
            "thoi":now.saturating_sub(s["start"].as_i64().unwrap_or(now)).max(0)/1000,
            "ha":[kills,0],"tru":[towers,0],"qua":s["rewards"].as_array().cloned().unwrap_or_default(),"ve":0}),
        );
    }
}

fn sessions(state: &AppState, now: i64) -> Vec<Value> {
    let mut rows = std::collections::BTreeMap::<String, Value>::new();
    for a in state.accounts.iter() {
        let s = &a.save[SAVE];
        if s["kind"] != "tamlo"
            || s["active"] != true
            || s["done"] == true
            || s["spectator"] == true
            || s["end"].as_i64().unwrap_or(0) <= now
        {
            continue;
        }
        if let Some(id) = s["id"].as_str() {
            if rows.get(id).is_none_or(|old| {
                old["revision"].as_u64().unwrap_or(0) <= s["revision"].as_u64().unwrap_or(0)
            }) {
                rows.insert(id.into(), s.clone());
            }
        }
    }
    rows.into_values().take(3).collect()
}

fn viewers(state: &AppState, id: &Value) -> usize {
    state
        .accounts
        .iter()
        .filter(|a| {
            a.save[SAVE]["id"] == *id
                && a.save[SAVE]["spectator"] == true
                && a.save[SAVE]["active"] == true
        })
        .count()
}

fn watch_list(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    json!({"ok":true,"xem":{"serverNow":now,"local":true,"ky":format!("local:{}",super::day(now)),
        "dangXem":if p.save[SAVE]["spectator"]==true&&p.save[SAVE]["active"]==true{p.save[SAVE]["id"].clone()}else{Value::Null},
        "ds":sessions(state,now).into_iter().enumerate().map(|(i,s)|{let(k,t,_)=scores(&s);json!({"id":s["id"],"hang":i+1,"tenBang":"Thử luyện NPC cục bộ","soTran":1,"trangThai":"DANG_DAU","t0":s["start"],"ha":[k,0],"tru":[t,0],"doi":[s["members"].as_array().into_iter().flatten().map(|m|m["name"].clone()).collect::<Vec<_>>(),vec![json!("NPC thử luyện")]],"soXem":viewers(state,&s["id"]),"toiDa":20})}).collect::<Vec<_>>()}})
}

fn leaderboard(state: &AppState, p: &OnlinePlayer) -> Value {
    let mut rows: Vec<_> = state
        .accounts
        .iter()
        .filter(|a| a.save["flags"]["tamLoLocal"]["tran"].as_u64().unwrap_or(0) > 0)
        .map(|a| {
            let mut v = a.save["flags"]["tamLoLocal"].clone();
            v["id"] = json!(a.user_id);
            v["ten"] = a.appearance["name"].as_str().map(|name|json!(name)).unwrap_or(json!("Tu sĩ"));
            v["diem"] = json!(bag_item_count(&a.save, "diem_tam_lo"));
            v["hoa"] = json!(0);
            v
        })
        .collect();
    rows.sort_by(|a, b| {
        b["tong"]
            .as_u64()
            .cmp(&a["tong"].as_u64())
            .then_with(|| b["thang"].as_u64().cmp(&a["thang"].as_u64()))
            .then_with(|| b["ha"].as_u64().cmp(&a["ha"].as_u64()))
            .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
    });
    for (i, row) in rows.iter_mut().enumerate() {
        row["hang"] = json!(i + 1);
        row["la"] = json!(row["id"] == p.user_id);
    }
    let me=rows.iter().find(|r|r["id"]==p.user_id).cloned().unwrap_or_else(||json!({"tran":0,"tong":0,"thang":0,"thua":0,"hoa":0,"ha":0,"diem":bag_item_count(&p.save,"diem_tam_lo")}));
    json!({"ok":true,"local":true,"me":me,"soNguoi":rows.len(),"ds":rows.into_iter().take(50).collect::<Vec<_>>()})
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
    if kind != "tamlo" {
        return None;
    }
    if action == "dsXem" {
        return Some(watch_list(state, room.players.get(player)?, now));
    }
    if matches!(action, "bxh" | "quay") {
        return Some(leaderboard(state, room.players.get(player)?));
    }
    if action == "xemTran" {
        let id = payload["id"].as_str().unwrap_or("");
        let Some(target) = sessions(state, now).into_iter().find(|s| s["id"] == id) else {
            return Some(super::fail("Lượt xem đã kết thúc."));
        };
        let p = room.players.get_mut(player)?;
        return Some(super::super::commit_gameplay(
            state,
            p,
            "tamlo.xemTran",
            payload,
            |p| {
                if p.save[SAVE]["active"] == true
                    || crate::systems::tournament::active(p)
                    || crate::systems::social_competitions::ladder_active(p)
                    || crate::systems::social_competitions::has_convoy(p)
                    || p.downed
                    || p.hp <= 0.0
                    || !p.hp.is_finite()
                    || p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
                {
                    return super::fail(
                        "Hãy kết thúc hoạt động hiện tại và hồi phục trước khi xem.",
                    );
                }
                if viewers(state, &target["id"]) >= 20 {
                    return super::fail("Lượt đã đủ người xem.");
                }
                let back = json!({"mapId":p.map_id,"khu":p.khu,"tx":(p.x/32.0).floor(),"ty":(p.y/32.0).floor()});
                p.save[SAVE] = target.clone();
                p.save[SAVE]["return"] = back;
                p.save[SAVE]["spectator"] = json!(true);
                p.save[SAVE]["rewarded"] = json!(false);
                p.save[SAVE]["lives"] = json!(3);
                p.save[SAVE]["pendingWarp"] =
                    super::warp(state, "tam_lo", target["khu"].as_u64().unwrap_or(1) as u32);
                p.save[SAVE]["recall"] = Value::Null;
                p.fly = 0;
                p.do_sat = false;
                json!({"ok":true})
            },
        ));
    }
    let p = room.players.get_mut(player)?;
    if action == "doi" {
        return Some(super::super::commit_gameplay(
            state,
            p,
            "tamlo.doi",
            payload,
            |p| {
                let id = payload["id"]
                    .as_str()
                    .or_else(|| payload["ma"].as_str())
                    .unwrap_or("");
                let Some(offer) = state.world_data["TamLo"]["QUAY_DOI"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|o| o["id"] == id)
                else {
                    return super::fail("Không có món này.");
                };
                let n = if payload.get("n").is_none() {
                    1
                } else {
                    let Some(n) = payload["n"].as_u64().filter(|n| (1..=99).contains(n)) else {
                        return super::fail("Số lượng phải từ 1 đến 99.");
                    };
                    n
                };
                let Some(cost) = offer["gia"]
                    .as_u64()
                    .filter(|n| *n > 0)
                    .and_then(|cost| cost.checked_mul(n))
                    .filter(|cost| *cost <= u32::MAX as u64)
                else {
                    return super::fail("Giá đổi không hợp lệ.");
                };
                let mut proposed = p.save.clone();
                if !remove_bag_item(&mut proposed, "diem_tam_lo", cost as u32)
                    || !super::super::can_add_item(state, &proposed, id, n as u32)
                {
                    return super::fail("Chưa đủ Điểm Tam Lộ hoặc túi đã đầy.");
                }
                add_bag_item(&mut proposed, id, n as u32);
                if offer["khoa"] == true {
                    proposed["flags"]["khoa"][id] = json!(true);
                }
                p.save = proposed;
                json!({"ok":true,"n":n,"spent":cost,"toast":format!("Đã đổi {n} món." )})
            },
        ));
    }
    if matches!(action, "hoiThanh" | "huyHoiThanh") {
        return Some(super::super::commit_gameplay(
            state,
            p,
            &format!("tamlo.{action}"),
            payload,
            |p| {
                if !here(p, now) || p.downed || p.hp <= 0.0 || p.save[SAVE]["spectator"] == true {
                    return super::fail("Không thể Về Thành lúc này.");
                }
                if action == "huyHoiThanh" {
                    p.save[SAVE]["recall"] = Value::Null;
                } else if !p.save[SAVE]["recall"].is_object() {
                    p.save[SAVE]["recall"] = json!({"bat":now,"den":now+RECALL_MS,"x":p.x,"y":p.y,"hp":p.hp,"combat":p.last_combat_ms});
                }
                json!({"ok":true})
            },
        ));
    }
    if matches!(action, "chapNhan" | "tuChoi" | "taiXong") {
        return Some(
            json!({"ok":true,"local":true,"toast":"Thử luyện local vào trực tiếp, không có hàng ghép 5v5."}),
        );
    }
    if action == "dauHang" && here(p, now) && p.save[SAVE]["spectator"] != true {
        return Some(super::super::commit_gameplay(
            state,
            p,
            "tamlo.dauHang",
            payload,
            |p| {
                if payload["dong"] == false {
                    return json!({"ok":true});
                }
                p.save[SAVE]["surrendered"] = json!(true);
                p.save[SAVE]["done"] = json!(true);
                p.save[SAVE]["won"] = json!(false);
                super::settle(state, p, now)
            },
        ));
    }
    None
}

pub(super) fn sync_spectators(state: &AppState, room: &mut MapRoom, _now: i64) {
    for p in room.players.values_mut().filter(|p| {
        is_trial(p) && p.save[SAVE]["spectator"] == true && p.save[SAVE]["active"] == true
    }) {
        let latest = state
            .accounts
            .iter()
            .filter(|a| {
                a.save[SAVE]["id"] == p.save[SAVE]["id"] && a.save[SAVE]["spectator"] != true
            })
            .max_by_key(|a| a.save[SAVE]["revision"].as_u64().unwrap_or(0))
            .map(|a| a.save[SAVE].clone());
        let Some(latest) = latest else {
            continue;
        };
        if p.save[SAVE]["revision"] == latest["revision"] && p.save[SAVE]["done"] == latest["done"]
        {
            continue;
        }
        let _ = state.transact_player_state(p, |p| {
            for key in SHARED {
                p.save[SAVE][*key] = latest[*key].clone();
            }
            (json!({"ok":true}), true)
        });
    }
}

pub(super) fn tick_player(state: &AppState, p: &mut OnlinePlayer, now: i64) -> bool {
    if !is_trial(p) || p.save[SAVE]["active"] != true {
        return true;
    }
    let recall = p.save[SAVE]["recall"].clone();
    let mut act = None;
    let mut why = "";
    let mut complete = false;
    if recall.is_object() {
        let interrupted = !here(p, now)
            || p.downed
            || p.hp < recall["hp"].as_f64().unwrap_or(p.hp)
            || p.last_combat_ms > recall["combat"].as_i64().unwrap_or(0)
            || (p.x - recall["x"].as_f64().unwrap_or(p.x))
                .hypot(p.y - recall["y"].as_f64().unwrap_or(p.y))
                > 8.0;
        if interrupted {
            act = Some("hoiThanhHuy");
            why = "Niệm bị ngắt do di chuyển hoặc giao chiến.";
        } else if now >= recall["den"].as_i64().unwrap_or(i64::MAX) {
            act = Some("hoiThanhXong");
            complete = true;
        }
    }
    let revive = p.downed
        && p.save[SAVE]["done"] != true
        && p.save[SAVE]["spectator"] != true
        && p.save[SAVE]["lives"].as_u64().unwrap_or(0) > 0
        && now >= p.downed_until_ms;
    if act.is_none() && !revive {
        return true;
    }
    let result = state.transact_player_state(p, |p| {
        if act.is_some() {
            p.save[SAVE]["recall"] = Value::Null;
        }
        if complete || revive {
            if revive {
                crate::systems::combat::revive_player(p, 1.0);
            }
            p.hp = p.hp_max;
            p.mp = p.mp_max;
            p.sp = p.sp_max;
            p.bp = p.bp_max;
            p.save[SAVE]["pendingWarp"] = super::warp(state, "tam_lo", p.khu);
        }
        (json!({"ok":true}), true)
    });
    if result.is_err() {
        return false;
    }
    if let Some(act) = act {
        send_to_player(p, &json!({"op":"tl","act":act,"why":why,"serverNow":now}));
    }
    if revive {
        send_to_player(p, &json!({"op":"tl","act":"hoiSinh","serverNow":now}));
    }
    if complete || revive {
        send_to_player(
            p,
            &json!({"op":"you","hp":p.hp,"mp":p.mp,"sp":p.sp,"bp":p.bp}),
        );
    }
    true
}

#[cfg(test)]
#[path = "social_activity_tam_lo_tests.rs"]
mod tests;
