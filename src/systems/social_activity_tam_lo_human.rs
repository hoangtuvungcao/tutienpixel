//! Authoritative ten-account Tam Lộ. Public phases, map and rewards are kept;
//! all-day same-room queues and the disclosed combat coefficients are local.
use super::*;

#[path = "social_tam_lo_battle.rs"]
mod battle;

const GATHER: i64 = 5_000;
const QUEUE: i64 = 120_000;
const CONFIRM: i64 = 20_000;
const SPLIT: i64 = 20_000;
const LOADING: i64 = 10_000;
const PREPARE: i64 = 25_000;
const LENGTH: i64 = 25 * 60_000;
const ABSENT: i64 = 45_000;
const KEYS: &[&str] = &[
    "human",
    "nativeTamLo",
    "localScheduler",
    "phase",
    "bracket",
    "roster",
    "battle",
    "winner",
    "reason",
    "readyAt",
    "battleEnd",
    "nextAt",
    "confirmEnd",
    "heartbeatAt",
    "finishedAt",
    "votes",
    "surrenderNext",
    "admitted",
    "targetKhu",
];
const RULES: &str = "Tam Lộ 5 đấu 5 người thật: ghép 10 tài khoản cùng bảng cảnh giới, cùng khu, mở cả ngày; gom 5 giây và hết hạn hàng chờ sau 2 phút. Xác nhận 20 giây, chia đội 20 giây, tải 10 giây, chuẩn bị 25 giây; chỉ trừ lượt khi đủ 10 người chấp nhận. Chiến đấu 25 phút trên ba đường, có lính, rừng, trụ, nhà chính, Rồng và Baron; hệ số chiến đấu ẩn của bản public dùng bộ cân bằng cục bộ công khai trong trạng thái. Về thành 6 giây, cấm sau giao chiến 8 giây; hồi sinh 8–36 giây. Sau phút 10 được bỏ phiếu đầu hàng, cần 70% đồng đội, phiếu 30 giây, chờ lại 3 phút. Vắng 45 giây tính rời trận. Thắng nhận 300 Linh Thạch +10 Điểm Tam Lộ; thua/hoà hợp lệ 150 +5; rời sớm và người xem không có thưởng. Tối đa 30 người xem/trận, danh sách ba trận thật.";

pub(super) fn managed(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["kind"] == "tamlo" && p.save[SAVE]["nativeTamLo"] == true
}
fn native(s: &Value) -> bool {
    s["kind"] == "tamlo" && s["nativeTamLo"] == true
}
fn index(s: &Value, id: &str) -> Option<usize> {
    s["roster"].as_array()?.iter().position(|m| m["id"] == id)
}
fn member<'a>(s: &'a Value, id: &str) -> Option<&'a Value> {
    index(s, id).map(|i| &s["roster"][i])
}
fn side(s: &Value, id: &str) -> Option<usize> {
    member(s, id)?["side"]
        .as_u64()
        .filter(|v| *v < 2)
        .map(|v| v as usize)
}
fn bracket(p: &OnlinePlayer) -> Option<&'static str> {
    match p.save["realm"].as_str()? {
        r if r
            .strip_prefix("luyen_khi_")
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|n| (7..=13).contains(&n)) =>
        {
            Some("luyen_khi")
        }
        r if r.starts_with("truc_co_") => Some("truc_co"),
        _ => None,
    }
}
fn eligible(state: &AppState, p: &OnlinePlayer, now: i64) -> bool {
    if p.id != p.user_id || !state.accounts.contains_key(&p.user_id) || bracket(p).is_none() {
        return false;
    }
    let mut free = p.clone();
    if managed(p) && matches!(p.save[SAVE]["phase"].as_str(), Some("queue" | "confirm")) {
        free.save[SAVE] = Value::Null;
    }
    allowed(state, &free, spec("tamlo").unwrap(), now).is_ok()
}
pub(super) fn project_save(save: &mut Value, id: &str, s: &Value) {
    if !native(s) {
        return;
    }
    for key in KEYS {
        save[SAVE][*key] = s[*key].clone();
    }
    if let Some(m) = member(s, id) {
        save[SAVE]["spectator"] = json!(false);
        save[SAVE]["lives"] = json!(u32::MAX);
        save[SAVE]["kills"] = m["kills"].clone();
        save[SAVE]["damage"] = m["damage"].clone();
        save[SAVE]["abandoned"] = json!(m["abandoned"] == true);
        save[SAVE]["won"] =
            json!(s["done"] == true && s["winner"].as_u64().is_some() && s["winner"] == m["side"]);
        save[SAVE]["me"] = json!(id);
    }
    save[SAVE]["training"] = json!(false);
}
fn sync(room: &mut MapRoom, s: &Value) {
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == s["id"] && p.save[SAVE]["rewarded"] != true)
    {
        for key in SHARED {
            p.save[SAVE][*key] = s[*key].clone();
        }
        project_save(&mut p.save, &p.id, s);
    }
}
fn latest(state: &AppState, room: &MapRoom, p: &OnlinePlayer) -> Value {
    let mut s = p.save[SAVE].clone();
    for candidate in room
        .players
        .values()
        .map(|p| p.save[SAVE].clone())
        .chain(state.accounts.iter().map(|a| a.save[SAVE].clone()))
    {
        if candidate["id"] == s["id"]
            && candidate["spectator"] != true
            && (candidate["done"] != true
                || candidate["phase"] == "done"
                || candidate["phase"] == "cancelled")
            && candidate["revision"].as_u64().unwrap_or(0) >= s["revision"].as_u64().unwrap_or(0)
        {
            s = candidate;
        }
    }
    s
}
fn in_battle(p: &OnlinePlayer, now: i64) -> bool {
    let s = &p.save[SAVE];
    managed(p)
        && s["active"] == true
        && s["done"] != true
        && s["phase"] == "battle"
        && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
        && now < s["battleEnd"].as_i64().unwrap_or(0)
        && p.map_id == s["map"].as_str().unwrap_or("")
        && s["khu"].as_u64() == Some(p.khu as u64)
        && member(s, &p.id).is_some_and(|m| m["alive"] == true && m["abandoned"] != true)
}
pub(super) fn allied(a: &OnlinePlayer, b: &OnlinePlayer) -> Option<bool> {
    if ![a, b]
        .iter()
        .any(|p| managed(p) && p.save[SAVE]["active"] == true)
    {
        return None;
    }
    Some(
        a.id == b.id
            || (managed(a)
                && managed(b)
                && a.save[SAVE]["id"] == b.save[SAVE]["id"]
                && side(&a.save[SAVE], &a.id)
                    .zip(side(&a.save[SAVE], &b.id))
                    .is_some_and(|(a, b)| a == b)),
    )
}
pub(super) fn pvp(room: &MapRoom, a: &str, b: &str, now: i64) -> Option<bool> {
    let (a, b) = room.players.get(a).zip(room.players.get(b))?;
    if ![a, b]
        .iter()
        .any(|p| managed(p) && p.save[SAVE]["active"] == true)
    {
        return None;
    }
    Some(
        a.id != b.id
            && in_battle(a, now)
            && in_battle(b, now)
            && a.save[SAVE]["id"] == b.save[SAVE]["id"]
            && a.map_id == room.map_id
            && b.map_id == room.map_id
            && a.khu == room.khu
            && b.khu == room.khu
            && !a.downed
            && !b.downed
            && a.hp > 0.0
            && b.hp > 0.0
            && a.invuln_until_ms <= now
            && b.invuln_until_ms <= now
            && side(&a.save[SAVE], &a.id) != side(&a.save[SAVE], &b.id),
    )
}
pub(super) fn outgoing(p: &OnlinePlayer, damage: f64, now: i64) -> f64 {
    if managed(p) {
        damage * battle::damage_multiplier(&p.save[SAVE], &p.id, now)
    } else {
        damage
    }
}
pub(super) fn incoming(p: &OnlinePlayer, damage: f64, now: i64) -> f64 {
    if managed(p) {
        damage * (1.0 - battle::damage_reduction(&p.save[SAVE], &p.id, now)).clamp(0.0, 1.0)
    } else {
        damage
    }
}
pub(super) fn movement(p: &OnlinePlayer, now: i64) -> f64 {
    if managed(p) && p.save[SAVE]["active"] == true {
        battle::movement_multiplier(&p.save[SAVE], &p.id, now)
    } else {
        1.0
    }
}
pub(super) fn actions_blocked(p: &OnlinePlayer, now: i64) -> bool {
    managed(p)
        && p.save[SAVE]["active"] == true
        && (!in_battle(p, now) || p.save[SAVE]["spectator"] == true)
}
fn destination(s: &Value, id: &str) -> Value {
    let side = side(s, id).unwrap_or(0);
    let (x, y) = if side == 0 {
        (6.5, 105.5)
    } else {
        (105.5, 6.5)
    };
    json!({"mapId":"tam_lo","khu":s["khu"],"tx":x,"ty":y})
}
fn roster(s: &Value) -> Vec<Value> {
    s["roster"].as_array().into_iter().flatten().map(|m|json!({"id":m["id"],"ten":m["name"],"canh":m["realm"],"doi":m["side"],"cl":m["strength"],"cfg":m["appearance"],"ha":m["kills"],"chet":m["deaths"],"tro":m["assists"],"song":m["alive"]==true&&m["abandoned"]!=true})).collect()
}
fn scores(s: &Value) -> ([u64; 2], [u64; 2], [f64; 2]) {
    let mut kills = [0; 2];
    let mut towers = [0; 2];
    let mut nexus = [1.0; 2];
    for m in s["roster"].as_array().into_iter().flatten() {
        if let Some(side) = m["side"].as_u64().filter(|v| *v < 2) {
            kills[side as usize] += m["kills"].as_u64().unwrap_or(0);
        }
    }
    for m in s["mobs"].as_array().into_iter().flatten() {
        if let Some(side) = m["side"].as_u64().filter(|v| *v < 2) {
            let side = side as usize;
            let kind = m["kind"].as_str().unwrap_or("");
            if kind == "tl_tru" && m["dead"] == true {
                towers[1 - side] += 1;
            }
            if kind == "tl_nha" {
                nexus[side] = (m["hp"].as_f64().unwrap_or(0.0)
                    / m["max"].as_f64().unwrap_or(1.0).max(1.0))
                .clamp(0.0, 1.0);
            }
        }
    }
    (kills, towers, nexus)
}
fn phase_name(s: &Value) -> &'static str {
    match s["phase"].as_str() {
        Some("queue") => "CHO_GHEP",
        Some("confirm") => "CHO_CHAP_NHAN",
        Some("split") => "CHIA_DOI",
        Some("loading") => "MAN_CHO",
        Some("prepare") => "CHUAN_BI",
        Some("battle") => "DANG_DAU",
        Some("done") => "XONG",
        _ => "DANG_KY",
    }
}
pub(super) fn status(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let s = &p.save[SAVE];
    let ours = managed(p);
    let active = ours && s["active"] == true;
    let confirmed = s["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["accepted"] == true)
        .count();
    let qualified = eligible(state, p, now);
    let start = s["start"].as_i64().unwrap_or(now);
    json!({"op":"tl","act":"st","serverNow":now,"nativeTamLo":true,"human":true,"local":false,"localScheduler":true,"rules":RULES,"lich":{"id":if ours{s["id"].clone()}else{json!(format!("local:tamlo:{}",day(now)))},"giaiDoan":phase_name(s),"moDangKyLuc":start,"batDauLuc":s["confirmEnd"],"chapNhanDenLuc":s["confirmEnd"],"chiaDoiDenLuc":s["nextAt"],"vaoLuc":s["nextAt"],"khoiLuc":s["readyAt"],"ketThucLuc":s["battleEnd"],"bayGio":now},"daGhi":active,"trongTran":active&&p.map_id=="tam_lo","trangThai":if active{phase_name(s)}else{"DANG_KY"},"duDieuKien":qualified||active,"tuCachWhy":if qualified||active{Value::Null}else{json!("Cần Luyện Khí 7–13 hoặc Trúc Cơ, còn lượt và không bận hoạt động.")},"remaining":spec("tamlo").unwrap().daily.saturating_sub(usage(p,"tamlo",now)),"tenBang":if bracket(p)==Some("truc_co"){"Trúc Cơ"}else{"Luyện Khí"},"queue":{"minimum":10,"count":if active&&s["phase"]!="queue"{10}else{s["queueCount"].as_u64().unwrap_or(u64::from(active))},"gatherMs":GATHER,"expiresMs":QUEUE},"chapNhan":if active&&s["phase"]=="confirm"{json!({"den":s["confirmEnd"],"tong":10,"da":confirmed,"toi":member(s,&p.id).is_some_and(|m|m["accepted"]==true)})}else{Value::Null},"soXem":sessions(state,now).len()})
}
fn send_phase(p: &OnlinePlayer, now: i64, resume: bool) {
    let s = &p.save[SAVE];
    let name = if s["bracket"] == "truc_co" {
        "Trúc Cơ"
    } else {
        "Luyện Khí"
    };
    let myside = side(s, &p.id).unwrap_or(0);
    let ds = roster(s);
    match s["phase"].as_str() {
        Some("confirm") => send_to_player(
            p,
            &json!({"op":"tl","act":"cn","nativeTamLo":true,"serverNow":now,"den":s["confirmEnd"],"tong":10,"da":s["roster"].as_array().into_iter().flatten().filter(|m|m["accepted"]==true).count(),"toi":member(s,&p.id).is_some_and(|m|m["accepted"]==true),"tenBang":name}),
        ),
        Some("split") => send_to_player(
            p,
            &json!({"op":"tl","act":"chia","serverNow":now,"den":s["nextAt"],"tong":10,"tenBang":name}),
        ),
        Some("loading") => send_to_player(
            p,
            &json!({"op":"tl","act":"man","serverNow":now,"den":s["nextAt"],"t0":s["readyAt"],"ds":ds,"doi":myside,"tenBang":name,"soTran":1,"tai":s["roster"].as_array().into_iter().flatten().filter(|m|m["loaded"]==true).map(|m|m["id"].clone()).collect::<Vec<_>>()}),
        ),
        Some("prepare" | "battle" | "done") if resume => {
            send_to_player(
                p,
                &json!({"op":"tl","act":if s["spectator"]==true{"xem"}else{"ghep"},"nativeTamLo":true,"human":true,"serverNow":now,"id":s["id"],"ds":ds,"doi":myside,"trangThai":phase_name(s),"t0":s["readyAt"],"tenBang":name,"soTran":1,"khoi":s["phase"]!="prepare"}),
            );
            if s["phase"] != "prepare" {
                send_to_player(p, &json!({"op":"tl","act":"khoi","serverNow":now}));
            }
        }
        _ => {}
    }
}
pub(super) fn send_state(state: &AppState, p: &OnlinePlayer, now: i64, resume: bool) {
    send_to_player(p, &status(state, p, now));
    if !managed(p) {
        return;
    }
    let s = &p.save[SAVE];
    if s["active"] != true && !(s["done"] == true && p.map_id == "tam_lo") {
        return;
    }
    send_phase(p, now, resume);
    if matches!(
        s["phase"].as_str(),
        Some("queue" | "confirm" | "split" | "loading" | "cancelled")
    ) {
        return;
    }
    let (ha, tru, nha) = scores(s);
    let b = &s["battle"];
    let dragon = &b["dragon"];
    let baron = &b["baron"];
    send_to_player(
        p,
        &json!({"op":"tl","act":"nhip","nativeTamLo":true,"human":true,"serverNow":now,"t":now.saturating_sub(s["readyAt"].as_i64().unwrap_or(now)).max(0),"cd":s["phase"]=="prepare","ha":ha,"tru":tru,"nha":nha,"rong":{"so":dragon["kills"],"tran":4,"song":s["mobs"].as_array().into_iter().flatten().any(|m|m["kind"]=="tl_rong"&&m["dead"]!=true),"luc":dragon["spawnAt"],"dd":dragon["dd"].as_array().cloned().unwrap_or_else(||vec![json!(0),json!(0)])},"baron":{"song":s["mobs"].as_array().into_iter().flatten().any(|m|m["kind"]=="tl_baron"&&m["dead"]!=true),"luc":baron["spawnAt"],"den":baron["den"].as_array().cloned().unwrap_or_else(||vec![json!(0),json!(0)])}}),
    );
    send_to_player(
        p,
        &json!({"op":"tl","act":"bang","serverNow":now,"ds":roster(s)}),
    );
    if s["recall"].is_object() {
        send_to_player(
            p,
            &json!({"op":"tl","act":"hoiThanh","serverNow":now,"bat":s["recall"]["bat"],"den":s["recall"]["den"]}),
        );
    }
    if p.downed && s["done"] != true {
        send_to_player(
            p,
            &json!({"op":"tl","act":"guc","serverNow":now,"den":p.downed_until_ms}),
        );
    }
    if let Some(my) = side(s, &p.id) {
        let mut buffs = vec![];
        if let Some(m) = member(s, &p.id) {
            for (key, pct) in [("lam", 0.02), ("xich", 0.18)] {
                if m["buffs"][key].as_i64().unwrap_or(0) > now {
                    buffs.push(json!({"k":key,"tang":1,"pct":pct,"den":m["buffs"][key]}));
                }
            }
            if m["buffs"]["satKhiUntil"].as_i64().unwrap_or(0) > now {
                buffs.push(json!({"k":"satKhi","tang":m["buffs"]["satKhi"],"pct":0.07,"den":m["buffs"]["satKhiUntil"]}));
            }
        }
        let dragons = s["battle"]["dragon"]["dd"][my].as_u64().unwrap_or(0);
        if dragons > 0 {
            buffs.push(json!({"k":"rong","tang":dragons,"pct":0.04*dragons as f64+if dragons>=4{0.06}else{0.0},"den":s["battleEnd"]}));
        }
        if s["battle"]["baron"]["den"][my].as_i64().unwrap_or(0) > now {
            buffs.push(
                json!({"k":"baron","tang":1,"pct":0.15,"den":s["battle"]["baron"]["den"][my]}),
            );
        }
        send_to_player(
            p,
            &json!({"op":"tl","act":"buff","serverNow":now,"ds":buffs}),
        );
        let v = &s["votes"][my];
        if v["den"].as_i64().unwrap_or(0) > now {
            send_to_player(p, &vote_packet(s, my, &p.id, now));
        }
    }
    if s["done"] == true {
        let winner = s["winner"].as_i64().unwrap_or(-1);
        send_to_player(
            p,
            &json!({"op":"tl","act":"ketqua","nativeTamLo":true,"serverNow":now,"ketQua":if winner<0{"hoa"}else if s["won"]==true{"thang"}else{"thua"},"thang":winner,"xem":s["spectator"]==true,"tenBang":if s["bracket"]=="truc_co"{"Trúc Cơ"}else{"Luyện Khí"},"lyDo":s["reason"],"thoi":s["finishedAt"].as_i64().unwrap_or(now).saturating_sub(s["readyAt"].as_i64().unwrap_or(now)).max(0)/1000,"ha":ha,"tru":tru,"qua":s["rewards"].as_array().cloned().unwrap_or_default(),"ve":if s["spectator"]==true{8}else{0}}),
        );
    }
}
fn notify(state: &AppState, room: &MapRoom, s: &Value, now: i64, resume: bool) {
    for p in room
        .players
        .values()
        .filter(|p| p.save[SAVE]["id"] == s["id"])
    {
        send_state(state, p, now, resume);
    }
}
fn balanced(roster: &mut [Value]) {
    let total = roster
        .iter()
        .map(|m| m["strength"].as_f64().unwrap_or(1.0))
        .sum::<f64>();
    let ranks = roster
        .iter()
        .map(|m| m["rank"].as_f64().unwrap_or(0.0))
        .sum::<f64>();
    let average = (total / 10.0).max(1.0);
    let mut best = (f64::INFINITY, 0_u16);
    for mask in 0_u16..1024 {
        if mask.count_ones() != 5 {
            continue;
        }
        let (mut strength, mut rank) = (0.0, 0.0);
        for (i, m) in roster.iter().enumerate() {
            if mask & (1 << i) != 0 {
                strength += m["strength"].as_f64().unwrap_or(1.0);
                rank += m["rank"].as_f64().unwrap_or(0.0);
            }
        }
        let delta = (2.0 * strength - total).abs() / average + 0.5 * (2.0 * rank - ranks).abs();
        if delta < best.0 {
            best = (delta, mask);
        }
    }
    for (i, m) in roster.iter_mut().enumerate() {
        m["side"] = json!(usize::from(best.1 & (1 << i) == 0));
    }
}
fn confirm_queues(state: &AppState, room: &mut MapRoom, now: i64) {
    for group in ["luyen_khi", "truc_co"] {
        let mut ids: Vec<_> = room
            .players
            .values()
            .filter(|p| {
                managed(p)
                    && p.save[SAVE]["active"] == true
                    && p.save[SAVE]["phase"] == "queue"
                    && p.save[SAVE]["bracket"] == group
                    && p.save[SAVE]["map"] == room.map_id
                    && p.save[SAVE]["khu"] == room.khu
                    && eligible(state, p, now)
            })
            .map(|p| p.id.clone())
            .collect();
        ids.sort_by(|a, b| {
            room.players[a].save[SAVE]["start"]
                .as_i64()
                .cmp(&room.players[b].save[SAVE]["start"].as_i64())
                .then(a.cmp(b))
        });
        for id in &ids {
            room.players.get_mut(id).unwrap().save[SAVE]["queueCount"] = json!(ids.len());
        }
        if ids.len() < 10
            || now
                < room.players[&ids[0]].save[SAVE]["start"]
                    .as_i64()
                    .unwrap_or(now)
                    + GATHER
        {
            continue;
        }
        ids.truncate(10);
        let uid = uuid::Uuid::new_v4();
        let khu = 1_000_000
            + u32::from_le_bytes(uid.as_bytes()[0..4].try_into().unwrap()) % 1_000_000_000;
        let roster:Vec<_>=ids.iter().map(|id|{let p=&room.players[id];let rank=state.game_data["REALMS"].as_array().into_iter().flatten().position(|r|r["id"]==p.save["realm"]).unwrap_or(0);json!({"id":id,"name":p.name,"realm":p.save["realm"],"appearance":p.appearance,"rank":rank,"strength":((2.0*p.atk.max(1.0)+p.atk.max(0.0))*(p.hp_max+p.bp_max).max(1.0)).sqrt().round().max(1.0),"side":null,"accepted":false,"loaded":false,"alive":true,"abandoned":false,"kills":0,"deaths":0,"assists":0,"damage":0,"lastSeen":now,"buffs":{},"played":false})}).collect();
        let s = json!({"id":uid.simple().to_string(),"kind":"tamlo","nativeTamLo":true,"human":true,"localScheduler":true,"active":true,"training":false,"phase":"confirm","bracket":group,"map":room.map_id,"khu":room.khu,"targetKhu":khu,"start":now,"end":now+CONFIRM,"confirmEnd":now+CONFIRM,"roster":roster,"members":ids.iter().map(|id|json!({"id":id,"name":room.players[id].name,"realm":room.players[id].save["realm"]})).collect::<Vec<_>>(),"done":false,"won":false,"revision":1,"mobs":[],"objectives":[],"heartbeatAt":now,"admitted":false,"votes":[null,null],"surrenderNext":[0,0],"power":ids.iter().map(|id|room.players[id].atk.max(1.0)).sum::<f64>()/10.0,"vitality":ids.iter().map(|id|room.players[id].hp_max.max(1.0)).sum::<f64>()/10.0});
        for id in ids {
            let p = room.players.get_mut(&id).unwrap();
            let back = p.save[SAVE]["return"].clone();
            p.save[SAVE] = s.clone();
            p.save[SAVE]["return"] = back;
            p.save[SAVE]["rewarded"] = json!(false);
            project_save(&mut p.save, &id, &s);
        }
        notify(state, room, &s, now, false);
    }
}
fn finish(s: &mut Value, winner: Option<usize>, reason: &str, now: i64) {
    s["done"] = json!(true);
    s["phase"] = json!("done");
    s["winner"] = json!(winner);
    s["reason"] = json!(reason);
    s["finishedAt"] = json!(now);
}
fn timeout(s: &mut Value, now: i64) {
    let (ha, tru, nha) = scores(s);
    let winner = if tru[0] != tru[1] {
        Some(usize::from(tru[1] > tru[0]))
    } else if ha[0] != ha[1] {
        Some(usize::from(ha[1] > ha[0]))
    } else if (nha[0] - nha[1]).abs() > 0.02 {
        Some(usize::from(nha[1] > nha[0]))
    } else {
        None
    };
    finish(s, winner, "het_gio", now);
}
fn cancel(room: &mut MapRoom, s: &mut Value, now: i64) {
    s["phase"] = json!("cancelled");
    s["active"] = json!(false);
    s["done"] = json!(true);
    s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
    sync(room, s);
    for p in room
        .players
        .values_mut()
        .filter(|p| p.save[SAVE]["id"] == s["id"])
    {
        p.save[SAVE]["rewarded"] = json!(true);
        p.save[SAVE]["active"] = json!(false);
        send_to_player(
            p,
            &json!({"op":"tl","act":"cnKet","serverNow":now,"kq":"huy"}),
        );
    }
}
fn settle_result(state: &AppState, p: &mut OnlinePlayer, now: i64) -> Value {
    let already = p.save[SAVE]["rewarded"] == true;
    let r = settle(state, p, now);
    if r["ok"] == true && !already {
        if p.save[SAVE]["spectator"] == true && p.save[SAVE]["abandoned"] != true {
            let exit=p.save[SAVE]["finishedAt"].as_i64().unwrap_or(now)+8_000;
            p.save[SAVE]["spectatorExitAt"]=json!(exit);
            if now<exit {p.save[SAVE]["active"]=json!(true);p.save[SAVE]["pendingWarp"]=Value::Null;}
        }
        if p.downed {
            crate::systems::combat::revive_player(p, 1.0);
        }
        p.invuln_until_ms = now + 3_000;
        push_player_state(p, "tamlo.reward", None);
        send_state(state, p, now, false);
    }
    r
}
pub(super) fn record_result(save: &mut Value) {
    if !native(&save[SAVE])
        || save[SAVE]["admitted"] != true
        || save[SAVE]["abandoned"] == true
        || save[SAVE]["spectator"] == true
    {
        return;
    }
    let won = save[SAVE]["won"] == true;
    let draw = save[SAVE]["winner"].is_null();
    let kills = save[SAVE]["kills"].as_u64().unwrap_or(0);
    if !save["flags"]["tamLoPvp"].is_object() {
        save["flags"]["tamLoPvp"] = json!({});
    }
    let stats = &mut save["flags"]["tamLoPvp"];
    for (key, n) in [
        ("tran", 1),
        (
            if won {
                "thang"
            } else if draw {
                "hoa"
            } else {
                "thua"
            },
            1,
        ),
        ("tong", if won { 10 } else { 5 }),
        ("ha", kills),
    ] {
        stats[key] = json!(stats[key].as_u64().unwrap_or(0).saturating_add(n));
    }
}
fn leaderboard(state: &AppState, p: &OnlinePlayer) -> Value {
    let mut rows: Vec<_> = state
        .accounts
        .iter()
        .filter(|a| a.save["flags"]["tamLoPvp"]["tran"].as_u64().unwrap_or(0) > 0)
        .map(|a| {
            let mut v = a.save["flags"]["tamLoPvp"].clone();
            v["id"] = json!(a.user_id);
            v["ten"] = a.appearance["name"]
                .as_str()
                .map(|n| json!(n))
                .unwrap_or(json!("Tu sĩ"));
            v["diem"] = json!(crate::systems::combat::bag_item_count(
                &a.save,
                "diem_tam_lo"
            ));
            v
        })
        .collect();
    rows.sort_by(|a, b| {
        b["tong"]
            .as_u64()
            .cmp(&a["tong"].as_u64())
            .then(b["thang"].as_u64().cmp(&a["thang"].as_u64()))
            .then(a["id"].as_str().cmp(&b["id"].as_str()))
    });
    for (i, r) in rows.iter_mut().enumerate() {
        r["hang"] = json!(i + 1);
        r["la"] = json!(r["id"] == p.id);
    }
    let me=rows.iter().find(|r|r["id"]==p.id).cloned().unwrap_or_else(||json!({"tran":0,"thang":0,"thua":0,"hoa":0,"tong":0,"ha":0,"diem":crate::systems::combat::bag_item_count(&p.save,"diem_tam_lo")}));
    json!({"ok":true,"nativeTamLo":true,"human":true,"localScheduler":true,"me":me,"soNguoi":rows.len(),"ds":rows.into_iter().take(50).collect::<Vec<_>>()})
}
fn vote_packet(s: &Value, team: usize, id: &str, now: i64) -> Value {
    let v = &s["votes"][team];
    let votes = v["ballots"].as_object();
    let total = s["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["side"] == team && m["abandoned"] != true)
        .count();
    json!({"op":"tl","act":"dh","serverNow":now,"mo":v["name"],"den":v["den"],"thuan":votes.map(|v|v.values().filter(|v|**v==true).count()).unwrap_or(0),"chong":votes.map(|v|v.values().filter(|v|**v==false).count()).unwrap_or(0),"can":((0.7*total as f64-1e-9).ceil()as usize).max(1),"tong":total,"toi":if v["ballots"][id]==true{1}else if v["ballots"][id]==false{-1}else{0},"lai":s["surrenderNext"][team]})
}
fn resolve_votes(room: &MapRoom, s: &mut Value, now: i64) {
    for team in 0..2 {
        if !s["votes"][team].is_object() {
            continue;
        }
        let packet = vote_packet(s, team, "", now);
        let yes = packet["thuan"].as_u64().unwrap_or(0);
        let required = packet["can"].as_u64().unwrap_or(1);
        let expired = now >= s["votes"][team]["den"].as_i64().unwrap_or(0);
        let no = packet["chong"].as_u64().unwrap_or(0);
        let total = packet["tong"].as_u64().unwrap_or(0);
        if yes >= required {
            finish(s, Some(1 - team), "dau_hang", now);
            s["votes"][team] = Value::Null;
        } else if expired || no > total.saturating_sub(required) {
            s["votes"][team] = Value::Null;
            for p in room
                .players
                .values()
                .filter(|p| p.save[SAVE]["id"] == s["id"] && side(s, &p.id) == Some(team))
            {
                send_to_player(
                    p,
                    &json!({"op":"tl","act":"dh","serverNow":now,"kq":"truot","thuan":yes,"can":required,"lai":s["surrenderNext"][team]}),
                );
            }
        }
    }
}
fn respawn(room: &mut MapRoom, s: &mut Value, now: i64) {
    for i in 0..s["roster"].as_array().map(Vec::len).unwrap_or(0) {
        let id = s["roster"][i]["id"].as_str().unwrap_or("").to_owned();
        if s["roster"][i]["abandoned"] == true {
            continue;
        }
        let Some(p) = room
            .players
            .get_mut(&id)
            .filter(|p| p.save[SAVE]["id"] == s["id"])
        else {
            if now.saturating_sub(s["roster"][i]["lastSeen"].as_i64().unwrap_or(now)) > ABSENT {
                s["roster"][i]["abandoned"] = json!(true);
                s["roster"][i]["alive"] = json!(false);
            }
            continue;
        };
        s["roster"][i]["lastSeen"] = json!(now);
        s["roster"][i]["played"] = json!(true);
        if (p.downed || p.hp <= 0.0) && s["roster"][i]["alive"] == true {
            s["roster"][i]["alive"] = json!(false);
            s["roster"][i]["deaths"] = json!(s["roster"][i]["deaths"].as_u64().unwrap_or(0) + 1);
            let delay = (8_000.0
                + 1_400.0
                    * now
                        .saturating_sub(s["readyAt"].as_i64().unwrap_or(now))
                        .max(0) as f64
                    / 60_000.0)
                .min(36_000.0) as i64;
            s["roster"][i]["respawnAt"] = json!(now + delay);
            p.downed_until_ms = now + delay;
        }
        if s["roster"][i]["alive"] != true
            && now >= s["roster"][i]["respawnAt"].as_i64().unwrap_or(i64::MAX)
        {
            crate::systems::combat::revive_player(p, 1.0);
            p.hp = p.hp_max;
            p.mp = p.mp_max;
            p.sp = p.sp_max;
            p.bp = p.bp_max;
            p.invuln_until_ms = now + 3_000;
            s["roster"][i]["alive"] = json!(true);
            s["roster"][i]["respawnAt"] = Value::Null;
            p.save[SAVE]["pendingWarp"] = destination(s, &id);
            send_to_player(p, &json!({"op":"tl","act":"hoiSinh","serverNow":now}));
        }
        let recall = p.save[SAVE]["recall"].clone();
        if recall.is_object() {
            let interrupted = p.downed
                || p.hp < recall["hp"].as_f64().unwrap_or(p.hp)
                || p.last_combat_ms > recall["combat"].as_i64().unwrap_or(0)
                || (p.x - recall["x"].as_f64().unwrap_or(p.x))
                    .hypot(p.y - recall["y"].as_f64().unwrap_or(p.y))
                    > 18.0;
            let complete = !interrupted && now >= recall["den"].as_i64().unwrap_or(i64::MAX);
            if interrupted || complete {
                p.save[SAVE]["recall"] = Value::Null;
                if complete {
                    p.save[SAVE]["pendingWarp"] = destination(s, &id);
                }
                send_to_player(
                    p,
                    &json!({"op":"tl","act":if complete{"hoiThanhXong"}else{"hoiThanhHuy"},"serverNow":now}),
                );
            }
        }
    }
    let remaining = |team: usize| {
        s["roster"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["side"] == team && m["abandoned"] != true)
            .count()
    };
    let (a, b) = (remaining(0), remaining(1));
    if a == 0 || b == 0 {
        finish(
            s,
            if a == 0 && b == 0 {
                None
            } else {
                Some(usize::from(a == 0))
            },
            "roi_tran",
            now,
        );
    }
}
pub(super) fn record_damage(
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
    if !in_battle(a, now)
        || !managed(b)
        || a.save[SAVE]["id"] != b.save[SAVE]["id"]
        || side(&a.save[SAVE], attacker) == side(&a.save[SAVE], target)
    {
        return;
    }
    let mut s = a.save[SAVE].clone();
    let (Some(ai), Some(bi)) = (index(&s, attacker), index(&s, target)) else {
        return;
    };
    s["roster"][ai]["damage"] =
        json!((s["roster"][ai]["damage"].as_f64().unwrap_or(0.0) + dealt).min(1e15));
    if !s["roster"][bi]["attackers"].is_object() {
        s["roster"][bi]["attackers"] = json!({});
    }
    s["roster"][bi]["attackers"][attacker] = json!(now);
    battle::record_player_damage(&mut s, attacker, target, dealt, killed, now);
    if s["roster"][ai]["buffs"]["xich"].as_i64().unwrap_or(0) > now {
        if let Some(p) = room.players.get_mut(attacker) {
            p.hp = (p.hp + dealt * 0.08).min(p.hp_max);
        }
    }
    if killed && s["roster"][bi]["alive"] == true {
        let assists: Vec<String> = s["roster"][bi]["attackers"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(id, at)| {
                id.as_str() != attacker && now.saturating_sub(at.as_i64().unwrap_or(0)) <= 10_000
            })
            .map(|(id, _)| id.clone())
            .collect();
        for helper in assists {
            if let Some(i) = index(&s, &helper) {
                if s["roster"][i]["side"] == s["roster"][ai]["side"] {
                    s["roster"][i]["assists"] =
                        json!(s["roster"][i]["assists"].as_u64().unwrap_or(0) + 1);
                }
            }
        }
        s["roster"][bi]["attackers"] = json!({});
        s["roster"][bi]["alive"] = json!(false);
        s["roster"][bi]["deaths"] = json!(s["roster"][bi]["deaths"].as_u64().unwrap_or(0) + 1);
        s["roster"][ai]["kills"] = json!(s["roster"][ai]["kills"].as_u64().unwrap_or(0) + 1);
        let delay = (8_000.0
            + 1_400.0
                * now
                    .saturating_sub(s["readyAt"].as_i64().unwrap_or(now))
                    .max(0) as f64
                / 60_000.0)
            .min(36_000.0) as i64;
        s["roster"][bi]["respawnAt"] = json!(now + delay);
        room.players.get_mut(target).unwrap().downed_until_ms = now + delay;
    }
    s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
    sync(room, &s);
}
pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> Option<bool> {
    let p = room.players.get(attacker)?;
    if !managed(p) {
        return None;
    }
    if !enemy.starts_with("act:") {
        return None;
    }
    if !room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        if !crate::systems::combat::flush_pending_combat(state, room) {
            return Some(true);
        }
        let mut draft = crate::systems::combat::CombatDraft::new(room);
        let result = hit(state, &mut draft.room, attacker, enemy, damage, now);
        draft.publish(state, room, "tamlo.human.hit");
        return result;
    }
    if !in_battle(p, now) || p.downed || p.hp <= 0.0 || !damage.is_finite() || damage <= 0.0 {
        return Some(true);
    }
    let mut s = latest(state, room, p);
    if s["phase"] != "battle" || s["done"] == true {
        return Some(true);
    }
    let revision = s["revision"].clone();
    if !battle::hit(state, room, &mut s, attacker, enemy, damage, now) {
        return Some(true);
    }
    s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        room.social_runtime
            .entry("__combat_activity_revision_guard".into())
            .or_insert_with(|| json!({"id":s["id"],"revision":revision}));
    }
    sync(room, &s);
    Some(true)
}
fn tick_inner(state: &AppState, room: &mut MapRoom, now: i64) {
    for p in room.players.values_mut().filter(|p|managed(p)&&p.save[SAVE]["spectator"]==true&&p.save[SAVE]["rewarded"]==true&&p.save[SAVE]["active"]==true){
        if now>=p.save[SAVE]["spectatorExitAt"].as_i64().unwrap_or(i64::MAX){p.save[SAVE]["active"]=json!(false);p.save[SAVE]["pendingWarp"]=p.save[SAVE]["return"].clone();}
    }
    for p in room.players.values_mut().filter(|p| {
        managed(p) && p.save[SAVE]["active"] == true && p.save[SAVE]["phase"] == "queue"
    }) {
        if now >= p.save[SAVE]["end"].as_i64().unwrap_or(0)
            || !eligible(state, p, now)
            || p.save[SAVE]["map"] != room.map_id
            || p.save[SAVE]["khu"] != room.khu
        {
            p.save[SAVE]["phase"] = json!("cancelled");
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["rewarded"] = json!(true);
            send_state(state, p, now, false);
        }
    }
    confirm_queues(state, room, now);
    let ids: std::collections::BTreeSet<_> = room
        .players
        .values()
        .filter(|p| {
            managed(p) && p.save[SAVE]["active"] == true && p.save[SAVE]["phase"] != "queue"
        })
        .filter_map(|p| p.save[SAVE]["id"].as_str().map(str::to_owned))
        .collect();
    for id in ids {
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
        if s["phase"] == "confirm" {
            let all = s["roster"].as_array().unwrap().iter().all(|m| {
                m["accepted"] == true
                    && m["id"].as_str().is_some_and(|id| {
                        room.players
                            .get(id)
                            .is_some_and(|p| eligible(state, p, now))
                    })
            });
            if all {
                balanced(s["roster"].as_array_mut().unwrap());
                s["phase"] = json!("split");
                s["nextAt"] = json!(now + SPLIT);
                s["readyAt"] = json!(now + SPLIT + LOADING + PREPARE);
                s["battleEnd"] = json!(now + SPLIT + LOADING + PREPARE + LENGTH);
                s["end"] = json!(now + SPLIT + LOADING + PREPARE + LENGTH + 60_000);
                s["admitted"] = json!(true);
                for m in s["roster"].as_array().unwrap() {
                    let p = room.players.get_mut(m["id"].as_str().unwrap()).unwrap();
                    let n = usage(p, "tamlo", now) + 1;
                    p.save["flags"]["activity_daily"]["tamlo"] = json!({"day":day(now),"n":n});
                }
            } else if now >= s["confirmEnd"].as_i64().unwrap_or(0) {
                cancel(room, &mut s, now);
                continue;
            }
        } else if s["phase"] == "split" && now >= s["nextAt"].as_i64().unwrap_or(i64::MAX) {
            s["phase"] = json!("loading");
            s["nextAt"] = json!(now + LOADING);
            s["readyAt"] = json!(now + LOADING + PREPARE);
            s["battleEnd"] = json!(now + LOADING + PREPARE + LENGTH);
        } else if s["phase"] == "loading" && now >= s["nextAt"].as_i64().unwrap_or(i64::MAX) {
            s["phase"] = json!("prepare");
            s["map"] = json!("tam_lo");
            s["khu"] = s["targetKhu"].clone();
            s["readyAt"] = json!(now + PREPARE);
            s["battleEnd"] = json!(now + PREPARE + LENGTH);
            s["end"] = json!(now + PREPARE + LENGTH + 60_000);
            battle::initialize(state, &mut s, now + PREPARE);
            for p in room
                .players
                .values_mut()
                .filter(|p| p.save[SAVE]["id"] == id)
            {
                p.hp = p.hp_max;
                p.mp = p.mp_max;
                p.sp = p.sp_max;
                p.bp = p.bp_max;
                p.fly = 0;
                p.do_sat = false;
                p.invuln_until_ms = now + PREPARE;
                p.save[SAVE]["pendingWarp"] = destination(&s, &p.id);
            }
        } else if s["phase"] == "prepare" && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX) {
            s["phase"] = json!("battle");
            for p in room.players.values().filter(|p| p.save[SAVE]["id"] == id) {
                send_to_player(p, &json!({"op":"tl","act":"khoi","serverNow":now}));
            }
        }
        if s["phase"] == "battle" && s["done"] != true {
            respawn(room, &mut s, now);
            if s["done"] != true {
                battle::tick(state, room, &mut s, now);
                respawn(room, &mut s, now);
                resolve_votes(room, &mut s, now);
            }
            if s["done"] != true && now >= s["battleEnd"].as_i64().unwrap_or(0) {
                timeout(&mut s, now);
            }
            if s["done"] == true && s["phase"] != "done" {
                let winner = s["winner"].as_u64().filter(|v| *v < 2).map(|v| v as usize);
                finish(&mut s, winner, "nha", now);
            }
        }
        if due {
            s["heartbeatAt"] = json!(now);
        }
        if before != s {
            s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
        }
        sync(room, &s);
        if s["map"] == room.map_id && s["khu"] == room.khu {
            battle::sync_room(state, room, &s);
        }
        if due || before["phase"] != s["phase"] {
            notify(state, room, &s, now, before["phase"] != s["phase"]);
        }
        let recipients: Vec<_> = room
            .players
            .values()
            .filter(|p| {
                p.save[SAVE]["id"] == id
                    && p.save[SAVE]["done"] == true
                    && p.save[SAVE]["rewarded"] != true
            })
            .map(|p| p.id.clone())
            .collect();
        for id in recipients {
            settle_result(state, room.players.get_mut(&id).unwrap(), now);
        }
    }
}
pub(super) fn recover_save(state:&AppState,save:&mut Value,id:&str,now:i64){
    if !native(&save[SAVE]){return;}
    let mut s=save[SAVE].clone();
    for a in state.accounts.iter(){let other=&a.save[SAVE];if native(other)&&other["id"]==s["id"]&&other["spectator"]!=true&&other["revision"].as_u64().unwrap_or(0)>s["revision"].as_u64().unwrap_or(0){s=other.clone();}}
    if matches!(s["phase"].as_str(),Some("prepare"|"battle")){
        if let Some(i)=index(&s,id){if now-s["roster"][i]["lastSeen"].as_i64().unwrap_or(now)>ABSENT{s["roster"][i]["abandoned"]=json!(true);s["roster"][i]["alive"]=json!(false);s["revision"]=json!(s["revision"].as_u64().unwrap_or(0)+1);}}
        if now>=s["battleEnd"].as_i64().unwrap_or(i64::MAX){timeout(&mut s,now);s["revision"]=json!(s["revision"].as_u64().unwrap_or(0)+1);}
    }
    for key in SHARED{save[SAVE][*key]=s[*key].clone();}project_save(save,id,&s);
    if member(&s,id).is_some_and(|m|m["abandoned"]==true){save[SAVE]["done"]=json!(true);save[SAVE]["won"]=json!(false);save[SAVE]["pendingWarp"]=save[SAVE]["return"].clone();}
    if s["done"]==true&&save[SAVE]["rewarded"]==true{
        let waiting=save[SAVE]["spectator"]==true&&now<s["finishedAt"].as_i64().unwrap_or(0)+8000;
        save[SAVE]["active"]=json!(waiting);if !waiting{save[SAVE]["pendingWarp"]=save[SAVE]["return"].clone();}
    }
}
pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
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
    draft.publish(state, room, "tamlo.human.tick");
}
fn sessions(state: &AppState, now: i64) -> Vec<Value> {
    let mut rows = std::collections::BTreeMap::<String, Value>::new();
    for a in state.accounts.iter() {
        let s = &a.save[SAVE];
        if !native(s)
            || s["active"] != true
            || s["done"] == true
            || s["spectator"] == true
            || !matches!(s["phase"].as_str(), Some("prepare" | "battle"))
            || s["battleEnd"].as_i64().unwrap_or(0) <= now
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
                && a.save[SAVE]["active"] == true
                && a.save[SAVE]["spectator"] == true
        })
        .count()
}
fn watch_list(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    json!({"ok":true,"xem":{"nativeTamLo":true,"serverNow":now,"ky":format!("local:tamlo:{}",day(now)),"dangXem":if managed(p)&&p.save[SAVE]["spectator"]==true&&p.save[SAVE]["active"]==true{p.save[SAVE]["id"].clone()}else{Value::Null},"ds":sessions(state,now).iter().enumerate().map(|(i,s)|{let(ha,tru,_)=scores(s);json!({"id":s["id"],"hang":i+1,"tenBang":if s["bracket"]=="truc_co"{"Trúc Cơ"}else{"Luyện Khí"},"soTran":1,"trangThai":phase_name(s),"t0":s["readyAt"],"ha":ha,"tru":tru,"doi":(0..2).map(|side|s["roster"].as_array().into_iter().flatten().filter(|m|m["side"]==side).map(|m|m["name"].clone()).collect::<Vec<_>>()).collect::<Vec<_>>(),"soXem":viewers(state,&s["id"]),"toiDa":30})}).collect::<Vec<_>>()}})
}
fn handle_inner(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let p = &room.players[id];
    if action == "xemTran" {
        if p.save[SAVE]["active"] == true
            || crate::systems::tournament::active(p)
            || p.downed
            || p.hp <= 0.0
            || crate::systems::social_competitions::ladder_active(p)
            || crate::systems::social_competitions::has_convoy(p)
            || p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
        {
            return fail("Hãy kết thúc hoạt động hiện tại và hồi phục trước khi xem.");
        }
        let Some(s) = sessions(state, now)
            .into_iter()
            .find(|s| s["id"] == payload["id"])
        else {
            return fail("Trận đã kết thúc hoặc không còn để xem.");
        };
        if viewers(state, &s["id"]) >= 30 {
            return fail("Trận đã đủ 30 người xem.");
        }
        let p = room.players.get_mut(id).unwrap();
        let back = json!({"mapId":p.map_id,"khu":p.khu,"tx":p.x/32.0,"ty":p.y/32.0});
        p.save[SAVE] = s;
        p.save[SAVE]["return"] = back;
        p.save[SAVE]["spectator"] = json!(true);
        p.save[SAVE]["rewarded"] = json!(false);
        p.save[SAVE]["pendingWarp"] = destination(&p.save[SAVE], "");
        p.fly = 0;
        p.do_sat = false;
        return json!({"ok":true});
    }
    if matches!(action, "ghiDanh" | "vao" | "mo" | "tim") {
        if managed(p) && p.save[SAVE]["active"] == true {
            let mut s = latest(state, room, p);
            if s["done"] == true && s["phase"] == "done" {
                sync(room, &s);
                return settle_result(state, room.players.get_mut(id).unwrap(), now);
            }
            if matches!(s["phase"].as_str(), Some("prepare" | "battle")) {
                if let Some(i) = index(&s, id) {
                    if now.saturating_sub(s["roster"][i]["lastSeen"].as_i64().unwrap_or(now))
                        > ABSENT
                    {
                        s["roster"][i]["abandoned"] = json!(true);
                        s["roster"][i]["alive"] = json!(false);
                        s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
                    } else {
                        s["roster"][i]["lastSeen"] = json!(now);
                    }
                }
                sync(room, &s);
                let p = room.players.get_mut(id).unwrap();
                if member(&s, id).is_some_and(|m| m["abandoned"] == true) {
                    p.save[SAVE]["done"] = json!(true);
                    return settle_result(state, p, now);
                }
                if now >= s["battleEnd"].as_i64().unwrap_or(0) {
                    timeout(&mut s, now);
                    sync(room, &s);
                    return settle_result(state, room.players.get_mut(id).unwrap(), now);
                }
                p.save[SAVE]["pendingWarp"] = destination(&s, id);
            }
            return json!({"ok":true,"queued":room.players[id].save[SAVE]["phase"]=="queue","rejoined":true});
        }
        if !eligible(state, p, now) {
            return fail("Cần Luyện Khí tầng 7–13 hoặc Trúc Cơ, còn lượt và không bận hoạt động.");
        }
        let group = bracket(p).unwrap();
        let p = room.players.get_mut(id).unwrap();
        let back = json!({"mapId":p.map_id,"khu":p.khu,"tx":p.x/32.0,"ty":p.y/32.0});
        p.save[SAVE] = json!({"id":uuid::Uuid::new_v4().simple().to_string(),"kind":"tamlo","human":true,"nativeTamLo":true,"localScheduler":true,"training":false,"active":true,"phase":"queue","bracket":group,"map":p.map_id,"khu":p.khu,"start":now,"end":now+QUEUE,"done":false,"rewarded":false,"revision":1,"return":back,"admitted":false});
        confirm_queues(state, room, now);
        return json!({"ok":true,"queued":true,"toast":"Đang ghép đủ 10 người thật cùng bảng và cùng khu; chưa trừ lượt khi chờ."});
    }
    if !managed(p) {
        return fail("Chưa tham gia Tam Lộ người thật.");
    }
    let mut s = latest(state, room, p);
    if matches!(action, "huy" | "roi" | "tuChoi" | "thoiXem") {
        if s["phase"] == "queue" {
            let p = room.players.get_mut(id).unwrap();
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["phase"] = json!("cancelled");
            p.save[SAVE]["rewarded"] = json!(true);
            return json!({"ok":true});
        }
        if s["phase"] == "confirm" {
            cancel(room, &mut s, now);
            return json!({"ok":true});
        }
        if room.players[id].save[SAVE]["spectator"] == true {
            let p = room.players.get_mut(id).unwrap();
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["abandoned"] = json!(true);
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
            return settle_result(state, p, now);
        }
        if s["done"] != true {
            if let Some(i) = index(&s, id) {
                s["roster"][i]["abandoned"] = json!(true);
                s["roster"][i]["alive"] = json!(false);
            }
            s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
            sync(room, &s);
        }
        let p = room.players.get_mut(id).unwrap();
        p.save[SAVE]["done"] = json!(true);
        p.save[SAVE]["abandoned"] = json!(true);
        return settle_result(state, p, now);
    }
    if action == "chapNhan" {
        if s["phase"] != "confirm" || now >= s["confirmEnd"].as_i64().unwrap_or(0) {
            return fail("Không còn trận chờ chấp nhận.");
        }
        let Some(i) = index(&s, id) else {
            return fail("Không ở trong danh sách trận.");
        };
        s["roster"][i]["accepted"] = json!(true);
        s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
        sync(room, &s);
        tick_inner(state, room, now);
        return json!({"ok":true});
    }
    if action == "taiXong" {
        if let Some(i) = index(&s, id) {
            s["roster"][i]["loaded"] = json!(true);
            s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
            sync(room, &s);
            for p in room
                .players
                .values()
                .filter(|p| p.save[SAVE]["id"] == s["id"])
            {
                send_to_player(p, &json!({"op":"tl","act":"tai","serverNow":now,"id":id}));
            }
        }
        return json!({"ok":true});
    }
    if matches!(action, "nhan" | "nhanThuong") {
        sync(room, &s);
        return settle_result(state, room.players.get_mut(id).unwrap(), now);
    }
    if matches!(action, "hoiThanh" | "huyHoiThanh") {
        let p = room.players.get_mut(id).unwrap();
        if !in_battle(p, now) || p.downed || p.hp <= 0.0 {
            return fail("Chưa thể về thành lúc này.");
        }
        if action == "huyHoiThanh" {
            p.save[SAVE]["recall"] = Value::Null;
            send_to_player(p, &json!({"op":"tl","act":"hoiThanhHuy","serverNow":now}));
        } else {
            if now.saturating_sub(p.last_combat_ms) < 8_000 {
                return fail("Vừa giao chiến — chờ đủ 8 giây mới về thành.");
            }
            if !p.save[SAVE]["recall"].is_object() {
                p.save[SAVE]["recall"] = json!({"bat":now,"den":now+6_000,"x":p.x,"y":p.y,"hp":p.hp,"combat":p.last_combat_ms});
            }
        }
        return json!({"ok":true});
    }
    if action == "dauHang" {
        if !in_battle(p, now) || p.save[SAVE]["spectator"] == true {
            return fail("Chưa thể bỏ phiếu lúc này.");
        }
        if now < s["readyAt"].as_i64().unwrap_or(now) + 600_000 {
            return fail("Sau phút thứ 10 mới được đầu hàng.");
        }
        let Some(team) = side(&s, id) else {
            return fail("Không thuộc đội.");
        };
        if !s["votes"][team].is_object() {
            if now < s["surrenderNext"][team].as_i64().unwrap_or(0) {
                return fail("Vừa bỏ phiếu — chờ 3 phút mới mở lại.");
            }
            s["votes"][team] = json!({"name":p.name,"den":now+30_000,"ballots":{}});
            s["surrenderNext"][team] = json!(now + 180_000);
        }
        if s["votes"][team]["ballots"][id].is_boolean() {
            return fail("Đã bỏ phiếu rồi.");
        }
        s["votes"][team]["ballots"][id] = json!(payload["dong"] != false);
        resolve_votes(room, &mut s, now);
        s["revision"] = json!(s["revision"].as_u64().unwrap_or(0) + 1);
        sync(room, &s);
        notify(state, room, &s, now, false);
        return json!({"ok":true});
    }
    fail("Thao tác không dùng trong Tam Lộ người thật.")
}
pub(super) fn handle(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    kind: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if kind != "tamlo"
        || action == "doi"
        || payload["training"] == true
        || room.players.get(id).is_some_and(|p| {
            p.save[SAVE]["kind"] == "tamlo" && p.save[SAVE]["active"] == true && !managed(p)
        })
    {
        return None;
    }
    if matches!(action, "xem" | "bang" | "quay" | "xemDau" | "dsTran") {
        return Some(
            json!({"ok":true,"tl":status(state,&room.players[id],now),"activity":current(state,&room.players[id],now)}),
        );
    }
    if action == "bxh" {
        return Some(leaderboard(state, &room.players[id]));
    }
    if action == "dsXem" {
        return Some(watch_list(state, &room.players[id], now));
    }
    // Serialize the capacity check through its confirmed account commit.
    let _spectator_guard = if action == "xemTran" {
        match state.activity_spectator_lock.try_lock() {
            Ok(guard) => Some(guard),
            Err(_) => return Some(fail("Đang xác nhận chỗ xem; hãy thử lại.")),
        }
    } else { None };
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(fail("Đang đồng bộ lượt trước."));
    }
    let receipt = match pvp::command_receipt(state, &room.players[id], kind, action, payload) {
        Ok(v) => v,
        Err(r) => return Some(r),
    };
    if matches!(action, "ghiDanh" | "vao" | "mo" | "tim")
        && room.players[id].save[SAVE]["active"] != true
    {
        let r = super::retain_before_replace(state, room, id);
        if r["ok"] != true {
            return Some(r);
        }
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let mut out = handle_inner(state, &mut draft.room, id, action, payload, now);
    if out["ok"] != true {
        return Some(out);
    }
    out["tl"] = status(state, &draft.room.players[id], now);
    out["activity"] = current(state, &draft.room.players[id], now);
    if let Some(receipt) = receipt {
        pvp::remember_command(draft.room.players.get_mut(id).unwrap(), receipt, &out);
    }
    send_state(
        state,
        &draft.room.players[id],
        now,
        matches!(action, "ghiDanh" | "vao" | "mo" | "xemTran"),
    );
    if !draft.publish(state, room, "tamlo.human.command") {
        return Some(fail("Chưa xác nhận lưu trữ; hãy đồng bộ lại trạng thái."));
    }
    Some(out)
}
pub(super) fn enemy_snapshot(room: &MapRoom, enemy: &EnemyInstance) -> Option<Value> {
    let s = room.players.values().find(|p| {
        managed(p) && p.save[SAVE]["map"] == room.map_id && p.save[SAVE]["khu"] == room.khu
    })?;
    Some(battle::enemy_metadata(&s.save[SAVE], &enemy.id))
}
fn visible_point(
    room: &MapRoom,
    observer: &OnlinePlayer,
    target_side: Option<usize>,
    x: f64,
    y: f64,
) -> bool {
    let s = &observer.save[SAVE];
    if s["spectator"] == true {
        return true;
    }
    let Some(team) = side(s, &observer.id) else {
        return false;
    };
    if target_side == Some(team) {
        return true;
    }
    room.players.values().any(|p| {
        managed(p)
            && p.save[SAVE]["id"] == s["id"]
            && side(s, &p.id) == Some(team)
            && !p.downed
            && p.hp > 0.0
            && (p.x - x).hypot(p.y - y) <= 240.0
    }) || s["mobs"].as_array().into_iter().flatten().any(|m| {
        m["dead"] != true
            && m["side"] == team
            && (m["x"].as_f64().unwrap_or(0.0) - x).hypot(m["y"].as_f64().unwrap_or(0.0) - y)
                <= match m["kind"].as_str() {
                    Some("tl_tru" | "tl_nha") => 340.0,
                    Some(k) if k.starts_with("tl_linh") => 190.0,
                    _ => 120.0,
                }
    })
}
pub(super) fn visible(room: &MapRoom, observer: &str, target: &OnlinePlayer) -> Option<bool> {
    let p = room.players.get(observer)?;
    if !managed(p) || p.save[SAVE]["active"] != true {
        return None;
    }
    Some(
        managed(target)
            && p.save[SAVE]["id"] == target.save[SAVE]["id"]
            && visible_point(room, p, side(&p.save[SAVE], &target.id), target.x, target.y),
    )
}
pub(super) fn enemy_visible(
    room: &MapRoom,
    observer: &str,
    target: &EnemyInstance,
) -> Option<bool> {
    let p = room.players.get(observer)?;
    if !managed(p) || p.save[SAVE]["active"] != true {
        return None;
    }
    let m = p.save[SAVE]["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|m| m["id"] == target.id);
    Some(m.is_some_and(|m| {
        visible_point(
            room,
            p,
            m["side"].as_u64().filter(|v| *v < 2).map(|v| v as usize),
            target.x,
            target.y,
        )
    }))
}

#[cfg(test)]
#[path = "social_activity_tam_lo_human_tests.rs"]
mod tests;
