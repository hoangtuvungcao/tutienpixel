//! Native Yên Lãng Sơn party flow. Public map, timing, admission and protocol
//! are authoritative. Hidden public combat/drop numbers use explicit local
//! values below rather than pretending that the client shipped secret rules.
use super::{commit_shared, fail, shared_from, warp, SAVE};
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, broadcast_room, knock_down_player, push_player_state, send_to_player,
};
use serde_json::{json, Value};

const MAP: &str = "yen_lang_son";
const DURATION: i64 = 720_000;
const GATHER: i64 = 20_000;
const BOSS_LATEST: i64 = 390_000;
const COLLAPSE: i64 = 60_000;
const COMMAND_INTERVAL: i64 = 18_000;
const LOCAL_RULES: &str = "Yên Lãng Sơn: 2–6 người, Luyện Khí tầng 7–13 hoặc Trúc Cơ; miễn phí, 3 lượt/ngày Luyện Khí và 2 lượt/ngày Trúc Cơ. Tập hợp 20 giây, giới hạn 12 phút. Hạ hai Tuần Vệ để mỗi người hái ba bụi thảo; phá ba Trấn Sơn Bia để gọi Tộc Trưởng, chậm nhất phút 6:30 hắn thức. Chuông: đứng yên và ngừng đánh; núi gào: di chuyển ít nhất 24px. Phạm lệnh hoá đá 3 giây và mất 10% máu (Tộc Trưởng: 15%); làm đúng lệnh tĩnh được +30% sát thương 3 giây. Tộc Trưởng gục thì người có mặt được rương riêng, núi sụp sau 60 giây. Cân bằng cục bộ: quái/tháp/boss có máu bằng 4/24/50 lần tổng công đội, boss còn bia chỉ nhận 20% sát thương; lệnh mỗi 18 giây, ma chiêu mỗi 9 giây gây 12% máu. Rương: 1.800 Linh Thạch, ba nguyên liệu, một phù và một món bốc từ toàn bộ danh mục rương công khai; mỗi bụi thảo cho hai nguyên liệu. Đây là công thức cục bộ thay cho số bí mật của máy chủ public.";

pub(super) fn managed(p: &OnlinePlayer) -> bool {
    p.save[SAVE]["nativeYenLang"] == true
}

fn day_text(now: i64) -> String {
    chrono::DateTime::from_timestamp_millis(now.saturating_add(25_200_000))
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

fn realm_ok(realm: &str) -> bool {
    realm
        .strip_prefix("luyen_khi_")
        .and_then(|n| n.parse::<u32>().ok())
        .is_some_and(|n| (7..=13).contains(&n))
        || realm
            .strip_prefix("truc_co_")
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|n| n > 0)
}

fn quota(p: &OnlinePlayer) -> u64 {
    if p.save["realm"]
        .as_str()
        .unwrap_or("")
        .starts_with("truc_co_")
    {
        2
    } else {
        3
    }
}

fn used(p: &OnlinePlayer, now: i64) -> u64 {
    if p.save["flags"]["yenLangDay"] == day_text(now) {
        p.save["flags"]["yenLangCount"].as_u64().unwrap_or(0)
    } else {
        0
    }
}

pub(super) fn entry_error(state: &AppState, p: &OnlinePlayer, now: i64) -> Option<&'static str> {
    if !realm_ok(p.save["realm"].as_str().unwrap_or("")) {
        return Some("Yên Lãng Sơn cần Luyện Khí tầng 7–13 hoặc Trúc Cơ.");
    }
    if p.downed || !p.hp.is_finite() || p.hp <= 0.0 || now.saturating_sub(p.last_combat_ms) < 10_000
    {
        return Some("Đang trọng thương hoặc giao đấu.");
    }
    if p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now {
        return Some("Đang bị giam.");
    }
    if crate::systems::social_competitions::has_convoy(p)
        || crate::systems::social_competitions::ladder_active(p)
        || crate::systems::tournament::active(p)
    {
        return Some("Hãy kết thúc hoạt động hiện tại trước.");
    }
    let a = &p.save[SAVE];
    if a["active"] == true && !(managed(p) && a["end"].as_i64().unwrap_or(0) <= now) {
        return Some("Đang có một phiên hoạt động chưa kết thúc.");
    }
    if managed(p) && a["won"] == true && a["rewarded"] != true && a["ylChestEligible"] == true {
        return Some("Hãy nhận rương Yên Lãng Sơn của lượt trước trước khi mở lượt mới.");
    }
    if used(p, now) >= quota(p) {
        return Some("Đã dùng hết lượt Yên Lãng Sơn hôm nay.");
    }
    let Some(map) = state.find_map_def(&p.map_id) else {
        return Some("Bản đồ hiện tại chưa vào thẳng được.");
    };
    if p.khu >= 1_000_000
        || map["scope"] == "party"
        || map["scope"] == "sect"
        || [
            "tam_ma",
            "tam_lo",
            "chien_truong",
            "linh_thu",
            "tam_canh",
            "lam_lang",
            "van_hoang",
        ]
        .contains(&p.map_id.as_str())
    {
        return Some("Hãy về Miếu Hoang hoặc một bản đồ thường để vào Yên Lãng Sơn.");
    }
    None
}

fn live_here(p: &OnlinePlayer, session: &Value) -> bool {
    p.save[SAVE]["id"] == session["id"]
        && p.map_id == MAP
        && p.khu as u64 == session["khu"].as_u64().unwrap_or(0)
}

fn mob(state: &AppState, session: &Value, row: &Value) -> Value {
    let kind = row["type"].as_str().unwrap_or("yl_xa_no");
    let boss = kind == "yl_toc_truong";
    let stationary = kind == "yl_tran_son_bia";
    let power = session["power"].as_f64().unwrap_or(20.0).max(20.0);
    let hp = (power
        * if boss {
            50.0
        } else if stationary {
            24.0
        } else {
            4.0
        })
    .ceil();
    let vitality = session["vitality"].as_f64().unwrap_or(100.0).max(100.0);
    let count = session["members"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(2)
        .max(2) as f64;
    let _def = &state.world_data["ENEMY_DEFS"][kind];
    let attack = if stationary {
        30.0 * (1.0 + ((count - 1.0) * 0.4).clamp(0.0, 1.2))
    } else {
        vitality * (if boss { 0.08 } else { 0.035 }) / count.sqrt()
    };
    json!({"id":row["id"],"kind":kind,"x":row["tx"].as_f64().unwrap_or(20.0)*32.0+16.0,"y":row["ty"].as_f64().unwrap_or(10.0)*32.0+16.0,"hp":hp,"max":hp,"atk":attack,"boss":boss,"static":stationary,"dead":false})
}

pub(super) fn start(
    state: &AppState,
    players: &mut [OnlinePlayer],
    caller: &str,
    leader: &str,
    now: i64,
) -> Value {
    let Some(initiator) = players.iter().find(|p| p.id == caller) else {
        return fail("Không xác nhận được người đăng ký.");
    };
    // Only the original admitted character can reuse its own durable receipt.
    if managed(initiator)
        && initiator.save[SAVE]["active"] == true
        && initiator.save[SAVE]["end"].as_i64().unwrap_or(0) > now
    {
        let session = shared_from(state, initiator);
        if session["members"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|m| m["id"] == caller)
            && session["done"] != true
        {
            let result = state.transact_players_state(players, |roster| {
                let p = roster.iter_mut().find(|p| p.id == caller).unwrap();
                if p.downed || !p.hp.is_finite() || p.hp <= 0.0 {
                    return (fail("Đang trọng thương."), false);
                }
                p.save[SAVE]["pendingWarp"] =
                    warp(state, MAP, session["khu"].as_u64().unwrap_or(1) as u32);
                (
                    json!({"ok":true,"toast":"Vào lại Yên Lãng Sơn; không tính thêm lượt."}),
                    true,
                )
            });
            return transaction_result(result.map_err(|e| (e.published, e.to_string())));
        }
        return fail("Lượt Yên Lãng Sơn đã kết thúc.");
    }
    if caller != leader {
        return fail("Chỉ đội trưởng được mở Yên Lãng Sơn.");
    }
    if !(2..=6).contains(&players.len()) {
        return fail("Cần tổ đội 2–6 người.");
    }
    if initiator.map_id != "mieu_hoang"
        || !super::super::public_rules::near_npc(state, initiator, "nu_tu_mieu_hoang")
    {
        return fail("Đội trưởng phải đứng cạnh nữ tu Miếu Hoang để đăng ký.");
    }
    let mut unique = std::collections::HashSet::new();
    for p in players.iter() {
        if !unique.insert(p.id.as_str()) {
            return fail("Danh sách tổ đội bị trùng.");
        }
        if let Some(why) = entry_error(state, p, now) {
            return fail(&format!("{}: {why}", p.name));
        }
    }
    let id = uuid::Uuid::new_v4();
    let khu =
        1_000_000 + (u32::from_le_bytes(id.as_bytes()[0..4].try_into().unwrap()) % 1_000_000_000);
    let mut session = json!({"id":format!("yl-{}",id.simple()),"kind":"yenlang","nativeYenLang":true,"map":MAP,"khu":khu,"start":now,"end":now+DURATION,"readyAt":now+GATHER,"active":true,"done":false,"won":false,"revision":1,"stage":1,"stageName":"Lên núi · phá ba Trấn Sơn Bia","training":false,"members":players.iter().map(|p|json!({"id":p.id,"name":p.name})).collect::<Vec<_>>(),"power":players.iter().map(|p|p.atk.max(10.0)).sum::<f64>(),"vitality":players.iter().map(|p|p.hp_max.max(100.0)).sum::<f64>()/players.len()as f64,"objectives":[],"ylNextCommand":now+GATHER+8000,"ylEffects":[],"ylBossAt":now+BOSS_LATEST,"ylNextMa":now+GATHER+9000});
    let map = state.find_map_def(MAP).unwrap_or(Value::Null);
    let mut mobs = Vec::new();
    for group in ["son_dao", "vong_nguyet", "bia", "hac_tien", "son_ho"] {
        for row in map["yenLangQuai"][group].as_array().into_iter().flatten() {
            mobs.push(mob(state, &session, row));
        }
    }
    if mobs.is_empty() {
        return fail("Chưa tải được bản đồ Yên Lãng Sơn.");
    }
    session["mobs"] = json!(mobs);
    transaction_result(state.transact_players_state(players,|roster|{
        for (index,p) in roster.iter_mut().enumerate() {
            let n=used(p,now)+1;
            if !p.save["flags"].is_object(){p.save["flags"]=json!({});}
            p.save["flags"]["yenLangDay"]=json!(day_text(now));
            p.save["flags"]["yenLangCount"]=json!(n);
            p.save["flags"]["activity_daily"]["yenlang"]=json!({"day":super::day(now),"n":n});
            p.save[SAVE]=session.clone();
            p.save[SAVE]["lives"]=json!(u32::MAX);
            p.save[SAVE]["rewarded"]=json!(false);
            p.save[SAVE]["ylHarvested"]=json!([]);
            p.save[SAVE]["return"]=warp(state,"mieu_hoang",1);
            let mut dest=warp(state,MAP,khu);
            if let Some(spawn)=map["yenLangCho"].as_array().and_then(|rows|rows.get(index)) {
                dest["tx"]=spawn["tx"].clone();dest["ty"]=spawn["ty"].clone();
            }
            p.save[SAVE]["pendingWarp"]=dest;p.fly=0;p.do_sat=false;
        }
        (json!({"ok":true,"toast":"Đã mở Yên Lãng Sơn, miễn phí. Đội có 20 giây tập hợp."}),true)
    }).map_err(|e|(e.published,e.to_string())))
}

fn transaction_result(result: Result<Value, (bool, String)>) -> Value {
    match result {
        Ok(value) => value,
        Err((published, error)) => {
            tracing::error!(%error,"Yen Lang party checkpoint failed");
            json!({"ok":false,"applied":published,"why":"Chưa đồng bộ được Yên Lãng Sơn; phiên đã ghi nhận sẽ tự khôi phục."})
        }
    }
}

fn steles(session: &Value) -> usize {
    session["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["kind"] == "yl_tran_son_bia" && m["dead"] != true)
        .count()
}

pub(super) fn complete(session: &mut Value) -> bool {
    session["nativeYenLang"] == true
}

pub(super) fn outgoing(
    session: &mut Value,
    p: &OnlinePlayer,
    kind: &str,
    damage: f64,
    now: i64,
) -> f64 {
    if session["nativeYenLang"] != true {
        return damage;
    }
    let command = &session["ylCommand"];
    if command["gd"] == "mo"
        && command["kieu"] == "tinh"
        && now < command["dongLuc"].as_i64().unwrap_or(0)
    {
        session["ylCommand"]["violation"][&p.id] = json!(true);
        return 0.0;
    }
    let boosted = session["ylAmPha"][&p.id].as_i64().unwrap_or(0) > now;
    damage
        * (if boosted { 1.3 } else { 1.0 })
        * (if kind == "yl_toc_truong" && steles(session) > 0 {
            0.2
        } else {
            1.0
        })
}

pub(super) fn defeated(session: &mut Value, room: &MapRoom, kind: &str, now: i64) {
    if session["nativeYenLang"] != true || kind != "yl_toc_truong" || session["won"] == true {
        return;
    }
    session["won"] = json!(true);
    session["ylSupAt"] = json!(now + COLLAPSE);
    session["end"] = json!(now + COLLAPSE);
    session["stageName"] = json!("Tộc Trưởng đã gục · nhặt thảo trước khi núi sụp");
    session["ylChestMembers"] = json!(room
        .players
        .values()
        .filter(|p| live_here(p, session))
        .map(|p| p.id.clone())
        .collect::<Vec<_>>());
    session["ylCommand"] = Value::Null;
}

fn effect(session: &mut Value, targets: Vec<String>, damage: f64, stun: bool, now: i64) {
    let seq = session["ylEffectSeq"].as_u64().unwrap_or(0) + 1;
    session["ylEffectSeq"] = json!(seq);
    let effects = session["ylEffects"].as_array_mut().unwrap();
    effects.push(json!({"seq":seq,"targets":targets,"damage":damage,"stun":stun,"at":now}));
    if effects.len() > 16 {
        effects.remove(0);
    }
}

/// Advance public timers using actual server positions. Each penalty has a
/// durable receipt, so reconnect/replay cannot repeat damage or evade a stun.
pub(super) fn advance(state: &AppState, room: &MapRoom, session: &mut Value, now: i64) -> bool {
    if session["nativeYenLang"] != true || session["done"] == true {
        return false;
    }
    let before = session.clone();
    let mut layout_changed = false;
    for enemy in session["mobs"].as_array_mut().into_iter().flatten() {
        if enemy["dead"] != true && enemy["until"].as_i64().is_some_and(|at| at <= now) {
            enemy["dead"] = json!(true);
            enemy["hp"] = json!(0);
            layout_changed = true;
        }
    }
    if layout_changed {
        session["ylLayout"] = json!(session["ylLayout"].as_u64().unwrap_or(0) + 1);
    }
    if session["won"] == true {
        if now >= session["ylSupAt"].as_i64().unwrap_or(i64::MAX) {
            session["done"] = json!(true);
        }
        return *session != before;
    }
    if now >= session["end"].as_i64().unwrap_or(0) {
        return *session != before;
    }
    if session["stage"] == 2 {
        let mut layout_changed = false;
        if now >= session["ylNextCorpse"].as_i64().unwrap_or(0) {
            let boss = session["mobs"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|m| m["kind"] == "yl_toc_truong")
                .cloned()
                .unwrap_or(Value::Null);
            let alive = session["mobs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| m["dead"] != true && m["until"].is_number())
                .count();
            let seq = session["ylCorpseSeq"].as_u64().unwrap_or(0) + 1;
            for i in 0..(6usize.saturating_sub(alive)).min(2) {
                let kind = ["yl_thi_khoi_thanh", "yl_thi_khoi_dong", "yl_thi_khoi_bach"]
                    [(seq as usize + i) % 3];
                let row = json!({"id":format!("yl_corpse_{seq}_{i}"),"type":kind,"tx":boss["x"].as_f64().unwrap_or(656.0)/32.0-0.5+if i==0{-2.0}else{2.0},"ty":boss["y"].as_f64().unwrap_or(336.0)/32.0+1.5});
                let mut enemy = mob(state, session, &row);
                enemy["until"] = json!(now + 24_000);
                session["mobs"].as_array_mut().unwrap().push(enemy);
                layout_changed = true;
            }
            session["ylCorpseSeq"] = json!(seq);
            session["ylNextCorpse"] = json!(now + 24_000);
        }
        if layout_changed {
            session["ylLayout"] = json!(session["ylLayout"].as_u64().unwrap_or(0) + 1);
        }
    }
    if session["stage"] == 1
        && now >= session["readyAt"].as_i64().unwrap_or(i64::MAX)
        && !session["ylBossWarning"].is_number()
        && (steles(session) == 0 || now >= session["ylBossAt"].as_i64().unwrap_or(i64::MAX) - 5000)
    {
        session["ylBossWarning"] = json!(now);
        session["ylBossAt"] = json!(session["ylBossAt"]
            .as_i64()
            .unwrap_or(now + 5000)
            .min(now + 5000));
        session["stageName"] = json!("Tộc Trưởng đang thức giấc…");
    }
    if session["stage"] == 1
        && now >= session["readyAt"].as_i64().unwrap_or(i64::MAX)
        && now >= session["ylBossAt"].as_i64().unwrap_or(i64::MAX)
    {
        let map = state.find_map_def(MAP).unwrap_or(Value::Null);
        let rows: Vec<_> = map["yenLangQuai"]["toc_truong"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| mob(state, session, r))
            .collect();
        session["mobs"].as_array_mut().unwrap().extend(rows);
        session["stage"] = json!(2);
        session["stageName"] = json!("Tộc Trưởng đã tỉnh giấc!");
        session["ylNextMa"] = json!(now + 5000);
        session["ylNextCorpse"] = json!(now + 24_000);
    }
    let phase = session["ylCommand"]["gd"].as_str().unwrap_or("").to_owned();
    if phase == "bao" && now >= session["ylCommand"]["moLuc"].as_i64().unwrap_or(i64::MAX) {
        let mut positions = serde_json::Map::new();
        for p in room
            .players
            .values()
            .filter(|p| live_here(p, session) && !p.downed)
        {
            positions.insert(p.id.clone(), json!({"x":p.x,"y":p.y}));
        }
        session["ylCommand"]["gd"] = json!("mo");
        session["ylCommand"]["positions"] = json!(positions);
    }
    if session["ylCommand"]["gd"] == "mo" {
        let command = session["ylCommand"].clone();
        for p in room
            .players
            .values()
            .filter(|p| live_here(p, session) && !p.downed)
            .collect::<Vec<_>>()
        {
            let pos = &command["positions"][&p.id];
            if pos.is_object()
                && (p.x - pos["x"].as_f64().unwrap_or(p.x))
                    .hypot(p.y - pos["y"].as_f64().unwrap_or(p.y))
                    >= 24.0
            {
                session["ylCommand"]["moved"][&p.id] = json!(true);
            }
        }
        if now >= command["dongLuc"].as_i64().unwrap_or(i64::MAX) {
            let still = command["kieu"] == "tinh";
            let mut failures = Vec::new();
            for p in room
                .players
                .values()
                .filter(|p| live_here(p, session) && !p.downed)
                .collect::<Vec<_>>()
            {
                if !command["positions"][&p.id].is_object() {
                    continue;
                }
                let moved = session["ylCommand"]["moved"][&p.id] == true;
                if (still && (moved || command["violation"][&p.id] == true)) || (!still && !moved) {
                    failures.push(p.id.clone());
                } else if still {
                    session["ylAmPha"][&p.id] = json!(now + 3000);
                }
            }
            effect(
                session,
                failures,
                if session["stage"] == 2 { 0.15 } else { 0.10 },
                true,
                now,
            );
            session["ylCommand"]["gd"] = json!("xong");
            session["ylCommand"]["amPhaDen"] = json!(if still { now + 3000 } else { 0 });
            session["ylNextCommand"] = json!(now + COMMAND_INTERVAL);
        }
    } else if now >= session["ylNextCommand"].as_i64().unwrap_or(i64::MAX) {
        let n = session["ylCommandSeq"].as_u64().unwrap_or(0) + 1;
        session["ylCommandSeq"] = json!(n);
        let source = session["mobs"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|m| {
                m["dead"] != true
                    && (m["kind"] == "yl_toc_truong" || m["kind"] == "yl_tran_son_bia")
            })
            .cloned();
        if let Some(source) = source {
            session["ylCommand"] = json!({"nid":source["id"],"loai":if session["stage"]==2{"toc_truong"}else{"bia"},"kieu":if n%2==1{"tinh"}else{"dao"},"x":source["x"],"y":source["y"],"gd":"bao","moLuc":now+2000,"dongLuc":now+4500,"positions":{},"moved":{},"violation":{}});
        } else {
            session["ylNextCommand"] = json!(now + COMMAND_INTERVAL);
        }
    }
    if session["ylHazard"]["pending"] == true
        && now >= session["ylHazard"]["at"].as_i64().unwrap_or(i64::MAX)
    {
        let h = session["ylHazard"].clone();
        let targets = room
            .players
            .values()
            .filter(|p| {
                live_here(p, session)
                    && !p.downed
                    && h["pts"].as_array().into_iter().flatten().any(|pt| {
                        (p.x - pt["x"].as_f64().unwrap_or(0.0))
                            .hypot(p.y - pt["y"].as_f64().unwrap_or(0.0))
                            <= h["r"].as_f64().unwrap_or(74.0)
                    })
            })
            .map(|p| p.id.clone())
            .collect();
        effect(session, targets, 0.12, false, now);
        if let Some(effect) = session["ylEffects"]
            .as_array_mut()
            .and_then(|v| v.last_mut())
        {
            effect["status"] = h["status"].clone();
        }
        session["ylHazard"]["pending"] = json!(false);
    }
    if now >= session["ylNextMa"].as_i64().unwrap_or(i64::MAX) {
        let mut targets: Vec<_> = room
            .players
            .values()
            .filter(|p| live_here(p, session) && !p.downed)
            .collect();
        targets.sort_by(|a, b| a.id.cmp(&b.id));
        let seq = session["ylMaSeq"].as_u64().unwrap_or(0);
        if let Some(p) = targets.get((seq as usize) % targets.len().max(1)) {
            if session["stage"] == 2 {
                let rules = &state.world_data["YenLang"]["MA"];
                let order = rules["THU_TU"].as_array();
                let skill = order
                    .and_then(|rows| rows.get(seq as usize % rows.len().max(1)))
                    .and_then(Value::as_str)
                    .unwrap_or("ma_bao_an");
                let def = &rules["CHIEU"][skill];
                let boss = session["mobs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|m| m["kind"] == "yl_toc_truong")
                    .cloned()
                    .unwrap_or(Value::Null);
                let mut points = vec![json!({"x":p.x,"y":p.y})];
                if def["quanh"] == true {
                    points = vec![json!({"x":boss["x"],"y":boss["y"]})];
                } else if def["gan"] == true {
                    points = targets
                        .iter()
                        .take(3)
                        .map(|p| json!({"x":p.x,"y":p.y}))
                        .collect();
                }
                session["ylHazard"] = json!({"pending":true,"act":"yl_ma","at":now+def["bao"].as_i64().unwrap_or(1600),"pts":points,"r":def["r"].as_f64().unwrap_or(74.0),"k":skill,"sx":boss["x"],"sy":boss["y"],"status":if def["choang"].is_string(){"stun"}else if def["chay"].is_object(){"burn"}else{""}});
            } else {
                let casters: Vec<_> = session["mobs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|m| m["dead"] != true && m["static"] != true)
                    .collect();
                if let Some(caster) = casters.get(seq as usize % casters.len().max(1)) {
                    let skill = ["hoa_cau", "phong", "loi"][seq as usize % 3];
                    let def = &state.world_data["YenLang"]["CHIEU_QUAI"][skill];
                    session["ylHazard"] = json!({"pending":true,"act":"yl_chieu","id":caster["id"],"at":now+def["bao"].as_i64().unwrap_or(1400),"pts":[{"x":p.x,"y":p.y}],"sx":caster["x"],"sy":caster["y"],"r":def["r"].as_f64().unwrap_or(52.0),"k":skill,"status":match skill{"hoa_cau"=>"burn","phong"=>"slow",_=>"stun"}});
                }
            }
        }
        session["ylNextMa"] = json!(now + 9000);
        session["ylMaSeq"] = json!(seq + 1);
    }
    *session != before
}

pub(super) fn project(p: &mut OnlinePlayer, session: &Value) {
    if session["nativeYenLang"] != true {
        return;
    }
    p.save[SAVE]["nativeYenLang"] = json!(true);
    p.save[SAVE]["ylRewardOwner"] = json!(p.id);
    if session["won"] == true && p.save[SAVE]["ylChestEligible"].is_null() {
        p.save[SAVE]["ylChestEligible"] = json!(session["ylChestMembers"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|id| id == &p.id));
    }
    let last = p.save[SAVE]["ylLastEffect"].as_u64().unwrap_or(0);
    for effect in session["ylEffects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["seq"].as_u64().unwrap_or(0) > last)
    {
        if effect["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|id| id == &p.id)
        {
            let at = effect["at"].as_i64().unwrap_or(0);
            p.hp = (p.hp - p.hp_max * effect["damage"].as_f64().unwrap_or(0.0)).max(0.0);
            if effect["stun"] == true {
                crate::systems::combat::put_status(p, "stun", json!({"until":at+3000}), at);
            }
            match effect["status"].as_str().unwrap_or("") {
                "stun" => {
                    crate::systems::combat::put_status(p, "stun", json!({"until":at+1000}), at)
                }
                "slow" => crate::systems::combat::put_status(
                    p,
                    "slow",
                    json!({"until":at+3000,"mult":0.6}),
                    at,
                ),
                "burn" => {
                    let dps = p.hp_max * 0.02;
                    crate::systems::combat::put_status(
                        p,
                        "burn",
                        json!({"until":at+3000,"dps":dps,"next":at+1000}),
                        at,
                    );
                }
                _ => {}
            }
            if p.hp <= 0.0 {
                knock_down_player(p, at);
            }
        }
    }
    p.save[SAVE]["ylLastEffect"] = session["ylEffectSeq"].clone();
}

pub(super) fn packet(p: &OnlinePlayer, now: i64) -> Value {
    let s = &p.save[SAVE];
    let mobs: Vec<_> = s["mobs"].as_array().into_iter().flatten().collect();
    let boss = mobs.iter().find(|m| m["kind"] == "yl_toc_truong");
    json!({"op":"party","act":"yl_state","serverNow":now,"ra":s["active"]!=true||p.map_id!=MAP,"tao":s["start"],"hetLuc":s["end"],"supLuc":s["ylSupAt"],"gd":if s["done"]==true||s["won"]==true{"xong"}else if now<s["readyAt"].as_i64().unwrap_or(0){"tap_hop"}else if s["stage"]==2{"toc_truong"}else{"chay"},"ketQua":if s["won"]==true{json!("thang")}else if s["done"]==true{json!("thua")}else{Value::Null},"bia":mobs.iter().filter(|m|m["kind"]=="yl_tran_son_bia").map(|m|json!({"id":m["id"],"vo":m["dead"]==true})).collect::<Vec<_>>(),"tuanVe":mobs.iter().filter(|m|m["kind"]=="yl_tuan_ve"&&m["dead"]!=true).count(),"linhThaoMo":!mobs.iter().any(|m|m["kind"]=="yl_tuan_ve"&&m["dead"]!=true),"tocTruongHien":boss.is_some(),"tocTruongLuc":s["ylBossAt"],"boss":boss.filter(|m|m["dead"]!=true).map(|m|json!({"id":m["id"],"hp":m["hp"],"hpMax":m["max"]})),"used":p.save["flags"]["yenLangCount"],"hai":s["ylHarvested"],"lenh":s["ylCommand"],"amPhaDen":s["ylAmPha"][&p.id]})
}

pub(super) fn send_packets(p: &OnlinePlayer, now: i64) {
    if !managed(p) {
        return;
    }
    send_to_player(p, &packet(p, now));
}

/// Transient publication receipts avoid restarting the client's telegraphs on
/// every periodic state packet. All effects below follow a successful commit.
pub(super) fn announce(room: &mut MapRoom, s: &Value, now: i64) {
    if s["nativeYenLang"] != true {
        return;
    }
    let boss_tag = json!([s["id"], s["ylBossWarning"]]);
    if s["ylBossWarning"].is_number()
        && s["stage"] == 1
        && room.social_runtime.get("yl_boss_warning_sent") != Some(&boss_tag)
    {
        room.social_runtime
            .insert("yl_boss_warning_sent".into(), boss_tag);
        for p in room.players.values().filter(|p| live_here(p, s)) {
            send_to_player(
                p,
                &json!({"op":"party","act":"yl_notice","banner":true,"text":"Tộc Trưởng đang thức giấc!","phu":"Chuẩn bị nghênh chiến — núi sẽ rung chuyển trong 5 giây."}),
            );
        }
    }
    let tag = json!([s["id"], s["ylCommandSeq"], s["ylCommand"]["gd"]]);
    let command_changed = room.social_runtime.get("yl_command_sent") != Some(&tag);
    if command_changed {
        room.social_runtime.insert("yl_command_sent".into(), tag);
    }
    let hazard = &s["ylHazard"];
    let hazard_tag = json!([s["id"], hazard["at"]]);
    let new_hazard = hazard["pending"] == true
        && hazard["at"].as_i64().unwrap_or(0) > now
        && room.social_runtime.get("yl_hazard_sent") != Some(&hazard_tag);
    if new_hazard {
        room.social_runtime
            .insert("yl_hazard_sent".into(), hazard_tag);
    }
    let effect_seq = s["ylEffectSeq"].as_u64().unwrap_or(0);
    let previous = room
        .social_runtime
        .get("yl_effect_sent")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if effect_seq > previous {
        for effect in s["ylEffects"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| e["seq"].as_u64().unwrap_or(0) > previous && e["stun"] == true)
        {
            let left = effect["at"].as_i64().unwrap_or(0) + 3000 - now;
            if left > 0 {
                for id in effect["targets"].as_array().into_iter().flatten() {
                    broadcast_room(
                        room,
                        &json!({"op":"party","act":"yl_hoa","id":id,"ms":left,"ly":"phạm lệnh"}),
                    );
                }
            }
        }
        room.social_runtime
            .insert("yl_effect_sent".into(), json!(effect_seq));
    }
    for p in room.players.values().filter(|p| live_here(p, s)) {
        if command_changed {
            if let Some(command) = s["ylCommand"].as_object() {
                let mut packet = Value::Object(command.clone());
                packet["op"] = json!("party");
                packet["act"] = json!("yl_lenh");
                packet["serverNow"] = json!(now);
                packet["k"] = json!(match s["ylCommand"]["gd"].as_str().unwrap_or("") {
                    "bao" => "bao",
                    "mo" => "mo",
                    _ => "dong",
                });
                packet["amPhaDen"] = s["ylAmPha"][&p.id].clone();
                send_to_player(p, &packet);
            }
        }
        if new_hazard {
            let first = &hazard["pts"][0];
            send_to_player(
                p,
                &json!({"op":"party","act":hazard["act"],"serverNow":now,"k":hazard["k"],"id":hazard["id"],"pts":hazard["pts"],"x":first["x"],"y":first["y"],"w":hazard["at"].as_i64().unwrap_or(now)-now,"r":hazard["r"],"bx":hazard["sx"],"by":hazard["sy"],"sx":hazard["sx"],"sy":hazard["sy"]}),
            );
        }
    }
}

fn hash(s: &str) -> usize {
    s.bytes()
        .fold(7usize, |n, b| n.wrapping_mul(31).wrapping_add(b as usize))
}

pub(super) fn rewards(state: &AppState, session: &Value) -> Option<Vec<Value>> {
    if session["nativeYenLang"] != true {
        return None;
    }
    if session["won"] != true || session["ylChestEligible"] != true {
        return Some(vec![]);
    }
    let seed = hash(&format!("{}:{}", session["id"], session["ylRewardOwner"]));
    let herbs = ["bich_van_diep", "long_huyet_thao", "linh_thuy"];
    let charms = [
        "phu_thanh_tam",
        "phu_toc_hanh",
        "phu_kim_giap",
        "phu_hoa",
        "phu_loi_dong",
    ];
    let mut rows = vec![
        json!({"id":"linh_thach","n":1800}),
        json!({"id":herbs[seed%herbs.len()],"n":3}),
        json!({"id":charms[(seed/3)%charms.len()],"n":1}),
    ];
    let catalog: Vec<_> = state.world_data["YenLang"]["DO_RUONG"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|id| *id != "linh_thach" && state.game_data["ITEMS"][*id].is_object())
        .collect();
    if !catalog.is_empty() {
        rows.push(json!({"id":catalog[(seed/17)%catalog.len()],"n":1}));
    }
    Some(rows)
}

pub(super) fn action(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    act: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let Some(p) = room.players.get(id) else {
        return fail("Không tìm thấy đạo hữu.");
    };
    if !managed(p) || p.save[SAVE]["active"] != true {
        return fail("Chưa có lượt Yên Lãng Sơn đang mở.");
    }
    let session = shared_from(state, p);
    if act == "leave_dungeon" {
        let p = room.players.get_mut(id).unwrap();
        let result = super::super::commit_gameplay(state, p, "yenlang.roi", payload, |p| {
            p.save[SAVE]["pendingWarp"] = warp(state, "mieu_hoang", 1);
            json!({"ok":true})
        });
        if result["ok"] == true {
            push_player_state(p, "party.leave_dungeon", None);
            send_to_player(p, &json!({"op":"party","act":"yl_state","ra":true}));
        }
        return result;
    }
    if act != "huyet_harvest" {
        return fail("Không có thao tác Yên Lãng Sơn này.");
    }
    if !live_here(p, &session)
        || p.downed
        || p.hp <= 0.0
        || now >= session["end"].as_i64().unwrap_or(0)
    {
        return fail("Chưa ở trong lượt Yên Lãng Sơn còn hiệu lực.");
    }
    if session["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|m| m["kind"] == "yl_tuan_ve" && m["dead"] != true)
    {
        return fail("Hạ hai Nhím Tộc Tuần Vệ trước khi hái thảo.");
    }
    let prop = payload["propId"].as_str().unwrap_or("");
    let map = state.find_map_def(MAP).unwrap_or(Value::Null);
    let Some(node) = map["props"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| p["id"] == prop && p["yenLang"] == true)
    else {
        return fail("Không có bụi thảo này.");
    };
    if (p.x - (node["tx"].as_f64().unwrap_or(-100.0) * 32.0 + 16.0))
        .hypot(p.y - (node["ty"].as_f64().unwrap_or(-100.0) * 32.0 + 16.0))
        > 100.0
    {
        return fail("Hãy lại gần bụi thảo.");
    }
    if !commit_shared(state, room, &session) {
        return fail("Chưa đồng bộ được bí cảnh.");
    }
    let p = room.players.get_mut(id).unwrap();
    let result = super::super::commit_gameplay(state, p, "yenlang.hai", payload, |p| {
        if p.save[SAVE]["ylHarvested"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|v| v == prop)
        {
            return fail("Bụi này ngươi đã hái rồi.");
        }
        let items = ["bich_van_diep", "long_huyet_thao", "linh_thuy"];
        let item = items[hash(&format!("{}:{id}:{prop}", session["id"])) % items.len()];
        if !super::super::can_add_item(state, &p.save, item, 2) {
            return fail("Túi đã đầy.");
        }
        add_bag_item(&mut p.save, item, 2);
        p.save[SAVE]["ylHarvested"]
            .as_array_mut()
            .unwrap()
            .push(json!(prop));
        json!({"ok":true,"item":item,"n":2})
    });
    if result["ok"] == true {
        push_player_state(p, "party.huyet_harvest", None);
        send_packets(p, now);
    }
    result
}

pub(super) fn rules_notice(p: &OnlinePlayer) {
    send_to_player(
        p,
        &json!({"op":"party","act":"yl_notice","banner":false,"text":LOCAL_RULES}),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::ServerConfig, state::test_support};
    use std::sync::Arc;

    fn roster() -> (Arc<AppState>, Vec<OnlinePlayer>, i64) {
        let state = test_support::state();
        let now = AppState::now_ms();
        let map = state.find_map_def("mieu_hoang").unwrap();
        let npc = map["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "nu_tu_mieu_hoang")
            .unwrap();
        let mut players = Vec::new();
        for index in 0..2 {
            let account =
                state.create_or_get_guest(&format!("YenLang{index}"), &ServerConfig::default());
            let mut p = test_support::player(&state);
            p.id = account.user_id.clone();
            p.user_id = account.user_id;
            p.name = format!("Yên Lãng {index}");
            p.map_id = if index == 0 { "mieu_hoang" } else { "tan_vien" }.into();
            p.khu = 1;
            p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
            p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
            p.save["realm"] = json!("luyen_khi_7");
            p.save["stones"] = json!(5000);
            p.last_combat_ms = 0;
            players.push(p);
        }
        (state, players, now)
    }

    async fn running() -> (
        Arc<AppState>,
        Arc<tokio::sync::RwLock<MapRoom>>,
        Vec<String>,
        i64,
    ) {
        let (state, mut roster, now) = roster();
        let leader = roster[0].id.clone();
        let result = start(&state, &mut roster, &leader, &leader, now);
        assert_eq!(result["ok"], true, "{result}");
        let khu = roster[0].save[SAVE]["khu"].as_u64().unwrap() as u32;
        let room = state.get_or_create_room(MAP, khu);
        let ids = roster.iter().map(|p| p.id.clone()).collect();
        for mut p in roster {
            p.map_id = MAP.into();
            p.khu = khu;
            room.write().await.players.insert(p.id.clone(), p);
        }
        {
            let mut room = room.write().await;
            let s = room.players[&leader].save[SAVE].clone();
            super::super::load_stage(&state, &mut room, &s);
        }
        (state, room, ids, now)
    }

    #[test]
    fn yen_lang_public_admission_is_atomic_free_cross_map_and_reentry_is_receipt_owned() {
        let (state, mut players, now) = roster();
        let ids: Vec<_> = players.iter().map(|p| p.id.clone()).collect();
        let before = players
            .iter()
            .map(OnlinePlayer::persisted_save)
            .collect::<Vec<_>>();
        test_support::fail_writes(&state, true);
        assert_eq!(
            start(&state, &mut players, &ids[0], &ids[0], now)["ok"],
            false
        );
        assert_eq!(
            players
                .iter()
                .map(OnlinePlayer::persisted_save)
                .collect::<Vec<_>>(),
            before
        );
        test_support::fail_writes(&state, false);
        assert_eq!(
            start(&state, &mut players, &ids[1], &ids[0], now)["ok"],
            false
        );
        assert_eq!(
            start(&state, &mut players, &ids[0], &ids[0], now)["ok"],
            true
        );
        for p in &players {
            assert_eq!(p.save["stones"], 5000);
            assert_eq!(used(p, now), 1);
            assert_eq!(p.save[SAVE]["end"], now + DURATION);
            assert_eq!(p.save[SAVE]["pendingWarp"]["mapId"], MAP);
            assert!(p.save[SAVE]["id"].as_str().unwrap().starts_with("yl-"));
        }
        let run = players[1].save[SAVE]["id"].clone();
        assert_eq!(
            start(&state, &mut players, &ids[1], &ids[0], now + 1)["ok"],
            true
        );
        assert_eq!(players[1].save[SAVE]["id"], run);
        assert_eq!(used(&players[1], now), 1);
        let restarted = test_support::restart(&state);
        for p in &players {
            assert_eq!(
                restarted.accounts.get(&p.user_id).unwrap().save,
                p.persisted_save()
            );
        }
    }

    #[test]
    fn yen_lang_rejects_wrong_realm_daily_limits_private_maps_and_remote_leader() {
        let (state, mut players, now) = roster();
        let leader = players[0].id.clone();
        for realm in ["luyen_khi_6", "luyen_khi_14", "kim_dan_1", ""] {
            players[1].save["realm"] = json!(realm);
            assert!(entry_error(&state, &players[1], now).is_some(), "{realm}");
        }
        players[1].save["realm"] = json!("truc_co_1");
        players[1].save["flags"]["yenLangDay"] = json!(day_text(now));
        players[1].save["flags"]["yenLangCount"] = json!(2);
        assert!(entry_error(&state, &players[1], now)
            .unwrap()
            .contains("hết lượt"));
        players[1].save["realm"] = json!("luyen_khi_7");
        assert_eq!(entry_error(&state, &players[1], now), None);
        players[1].khu = 1_000_000;
        assert!(entry_error(&state, &players[1], now).is_some());
        players[1].khu = 1;
        players[0].x = 0.0;
        players[0].y = 0.0;
        assert_eq!(
            start(&state, &mut players, &leader, &leader, now)["ok"],
            false
        );
        assert_eq!(players[0].save["stones"], 5000);
        assert_eq!(used(&players[0], now), 0);
    }

    #[tokio::test]
    async fn yen_lang_native_command_penalty_rolls_back_then_applies_once_and_stuns() {
        let (state, arc, ids, now) = running().await;
        let mut room = arc.write().await;
        for p in room.players.values_mut() {
            p.save[SAVE]["ylNextMa"] = json!(now + 100_000);
        }
        super::super::tick(&state, &mut room, now + 28_000);
        assert_eq!(room.players[&ids[0]].save[SAVE]["ylCommand"]["gd"], "bao");
        super::super::tick(&state, &mut room, now + 30_000);
        room.players.get_mut(&ids[0]).unwrap().x += 40.0;
        super::super::tick(&state, &mut room, now + 31_000);
        let hp = room.players[&ids[0]].hp;
        let hpmax = room.players[&ids[0]].hp_max;
        test_support::fail_writes(&state, true);
        super::super::tick(&state, &mut room, now + 32_500);
        assert_eq!(room.players[&ids[0]].hp, hp);
        test_support::fail_writes(&state, false);
        super::super::tick(&state, &mut room, now + 32_500);
        assert!((room.players[&ids[0]].hp - (hp - hpmax * 0.1)).abs() < 0.001);
        assert!(crate::systems::combat::actions_blocked(
            &room.players[&ids[0]],
            now + 33_000
        ));
        assert!(
            room.players[&ids[1]].save[SAVE]["ylAmPha"][&ids[1]]
                .as_i64()
                .unwrap()
                > now + 32_500
        );
        let after = room.players[&ids[0]].hp;
        super::super::tick(&state, &mut room, now + 33_000);
        assert_eq!(room.players[&ids[0]].hp, after);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&room.players[&ids[0]].user_id)
                .unwrap()
                .save["_serverRuntime"]["hp"],
            after
        );
    }

    #[tokio::test]
    async fn yen_lang_patrol_gated_personal_herbs_are_proximity_checked_durable_and_once() {
        let (state, arc, ids, now) = running().await;
        let mut room = arc.write().await;
        let map = state.find_map_def(MAP).unwrap();
        let prop = &map["props"][0];
        let payload = json!({"propId":prop["id"]});
        assert_eq!(
            action(
                &state,
                &mut room,
                &ids[0],
                "huyet_harvest",
                &payload,
                now + 20_000
            )["ok"],
            false
        );
        let patrols: Vec<_> = room
            .enemies
            .values()
            .filter(|e| e.enemy_type == "yl_tuan_ve")
            .map(|e| e.id.clone())
            .collect();
        assert_eq!(patrols.len(), 2);
        for enemy in patrols {
            assert!(super::super::hit(
                &state,
                &mut room,
                &ids[0],
                &enemy,
                1e9,
                now + 20_000
            ));
        }
        assert_eq!(
            action(
                &state,
                &mut room,
                &ids[0],
                "huyet_harvest",
                &payload,
                now + 20_001
            )["ok"],
            false
        );
        {
            let p = room.players.get_mut(&ids[0]).unwrap();
            p.x = prop["tx"].as_f64().unwrap() * 32.0 + 16.0;
            p.y = prop["ty"].as_f64().unwrap() * 32.0 + 16.0;
        }
        let before = room.players[&ids[0]].save.clone();
        test_support::fail_writes(&state, true);
        assert_eq!(
            action(
                &state,
                &mut room,
                &ids[0],
                "huyet_harvest",
                &payload,
                now + 20_002
            )["ok"],
            false
        );
        assert_eq!(room.players[&ids[0]].save, before);
        test_support::fail_writes(&state, false);
        let result = action(
            &state,
            &mut room,
            &ids[0],
            "huyet_harvest",
            &payload,
            now + 20_003,
        );
        assert_eq!(result["ok"], true, "{result}");
        let after = room.players[&ids[0]].save.clone();
        assert_eq!(
            action(
                &state,
                &mut room,
                &ids[0],
                "huyet_harvest",
                &payload,
                now + 20_004
            )["ok"],
            false
        );
        assert_eq!(room.players[&ids[0]].save, after);
        assert_eq!(after[SAVE]["ylHarvested"].as_array().unwrap().len(), 1);
        assert_eq!(room.players[&ids[1]].save[SAVE]["ylHarvested"], json!([]));
    }

    #[tokio::test]
    async fn yen_lang_steles_wake_actual_boss_and_only_present_roster_receives_chest_once() {
        let (state, arc, ids, now) = running().await;
        let mut room = arc.write().await;
        room.players.get_mut(&ids[0]).unwrap().save["stage"] = json!(30);
        let steles: Vec<_> = room
            .enemies
            .values()
            .filter(|e| e.enemy_type == "yl_tran_son_bia")
            .map(|e| e.id.clone())
            .collect();
        assert_eq!(steles.len(), 3);
        for enemy in steles {
            assert!(super::super::hit(
                &state,
                &mut room,
                &ids[0],
                &enemy,
                1e9,
                now + 20_000
            ));
        }
        super::super::tick(&state, &mut room, now + 20_001);
        assert!(!room.enemies.contains_key("yl_boss"));
        assert_eq!(room.players[&ids[0]].save[SAVE]["ylBossAt"], now + 25_001);
        super::super::tick(&state, &mut room, now + 25_001);
        assert!(room.enemies.contains_key("yl_boss"));
        {
            let p = room.players.get_mut(&ids[1]).unwrap();
            p.map_id = "tan_vien".into();
            p.khu = 1;
        }
        assert!(super::super::hit(
            &state,
            &mut room,
            &ids[0],
            "yl_boss",
            1e9,
            now + 25_002
        ));
        let p = &room.players[&ids[0]];
        assert_eq!(p.save[SAVE]["won"], true);
        assert_eq!(p.save[SAVE]["done"], false);
        assert_eq!(p.save[SAVE]["ylChestEligible"], true);
        assert_eq!(room.players[&ids[1]].save[SAVE]["ylChestEligible"], false);
        super::super::tick(&state, &mut room, now + 85_003);
        assert_eq!(room.players[&ids[0]].save["stones"], 6800);
        assert_eq!(room.players[&ids[1]].save["stones"], 5000);
        assert_eq!(
            room.players[&ids[0]].save[SAVE]["pendingWarp"]["mapId"],
            "mieu_hoang"
        );
        assert_eq!(room.players[&ids[0]].save["flags"]["ha_toc_truong"], true);
        let saved = room.players[&ids[0]].persisted_save();
        super::super::tick(&state, &mut room, now + 85_004);
        assert_eq!(room.players[&ids[0]].persisted_save(), saved);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&room.players[&ids[0]].user_id)
                .unwrap()
                .save,
            saved
        );
    }

    #[test]
    fn yen_lang_corpses_expire_during_victory_collapse_without_new_summons() {
        let (state, _, now) = roster();
        let arc = state.get_or_create_room(MAP, 1);
        let room = arc.try_read().unwrap();
        let mut session = json!({"nativeYenLang":true,"done":false,"won":true,"ylSupAt":now+60_000,"stage":2,"ylNextCorpse":now,"mobs":[{"id":"corpse","dead":false,"hp":100,"until":now+24_000}]});
        assert!(!advance(&state, &room, &mut session, now + 23_999));
        assert!(advance(&state, &room, &mut session, now + 24_000));
        assert_eq!(session["mobs"][0]["dead"], true);
        assert_eq!(session["mobs"].as_array().unwrap().len(), 1);
        assert_eq!(session["done"], false);
        assert!(advance(&state, &room, &mut session, now + 60_000));
        assert_eq!(session["done"], true);
    }

    #[test]
    fn yen_lang_all_public_chest_items_are_reachable_and_reward_replay_is_stable() {
        let (state, _, _) = roster();
        let catalog: std::collections::HashSet<_> = state.world_data["YenLang"]["DO_RUONG"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .filter(|id| *id != "linh_thach")
            .map(str::to_owned)
            .collect();
        assert!(catalog.len() > 30);
        let mut reached = std::collections::HashSet::new();
        for owner in 0..20_000 {
            let session = json!({"id":"yl-public-catalog","nativeYenLang":true,"won":true,"ylChestEligible":true,"ylRewardOwner":format!("player-{owner}")});
            let rows = rewards(&state, &session).unwrap();
            assert_eq!(rows, rewards(&state, &session).unwrap());
            for row in &rows {
                assert!(
                    row["id"] == "linh_thach"
                        || state.game_data["ITEMS"][row["id"].as_str().unwrap()].is_object()
                );
            }
            reached.insert(rows.last().unwrap()["id"].as_str().unwrap().to_owned());
            if reached == catalog {
                break;
            }
        }
        assert_eq!(reached, catalog);
    }

    #[test]
    fn yen_lang_full_bag_still_returns_and_retains_exact_chest_through_storage_failure_and_restart()
    {
        let (state, mut players, now) = roster();
        let id = players[0].id.clone();
        assert_eq!(start(&state, &mut players, &id, &id, now)["ok"], true);
        let p = &mut players[0];
        p.save[SAVE]["done"] = json!(true);
        p.save[SAVE]["won"] = json!(true);
        p.save[SAVE]["ylChestEligible"] = json!(true);
        p.save[SAVE]["ylRewardOwner"] = json!(id);
        p.save["bag"] = Value::Object(
            state.game_data["ITEMS"]
                .as_object()
                .unwrap()
                .keys()
                .map(|id| (id.clone(), json!(9999)))
                .collect(),
        );
        let before = p.persisted_save();
        test_support::fail_writes(&state, true);
        let result = state.transact_player_state(p, |p| {
            let r = super::super::settle(&state, p, now + 60_000);
            let changed = r["ok"] == true;
            (r, changed)
        });
        assert!(result.is_err());
        assert_eq!(p.persisted_save(), before);
        test_support::fail_writes(&state, false);
        let result = state
            .transact_player_state(p, |p| {
                let r = super::super::settle(&state, p, now + 60_000);
                let changed = r["ok"] == true;
                (r, changed)
            })
            .unwrap();
        assert_eq!(result["deferred"], true);
        assert_eq!(p.save[SAVE]["pendingWarp"]["mapId"], "mieu_hoang");
        assert_eq!(p.save[SAVE]["rewarded"], false);
        assert_eq!(p.save["stones"], 5000);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            p.persisted_save()
        );
        assert_eq!(super::super::settle(&state, p, now + 60_001)["ok"], false);
        assert!(entry_error(&state, p, now + 60_001).is_some());
        let expected = rewards(&state, &p.save[SAVE]).unwrap();
        let restarted = test_support::restart(&state);
        let mut resumed = p.clone();
        resumed.save = restarted.accounts.get(&p.user_id).unwrap().save.clone();
        // Model the completed return and a normal inventory action after
        // reconnect, before the original twelve-minute receipt expires.
        resumed.map_id = "mieu_hoang".into();
        resumed.khu = 1;
        resumed.save[SAVE]["pendingWarp"] = Value::Null;
        restarted
            .transact_player_state(&mut resumed, |p| {
                p.save["bag"] = json!({});
                (json!({"ok":true}), true)
            })
            .unwrap();
        assert!(now + 60_002 < resumed.save[SAVE]["end"].as_i64().unwrap());
        let room = restarted.get_or_create_room("mieu_hoang", 1);
        let mut room = room.try_write().unwrap();
        room.players.insert(id.clone(), resumed);
        let mut unrelated = players[1].clone();
        unrelated.map_id = "mieu_hoang".into();
        unrelated.khu = 1;
        unrelated.save[SAVE] = json!({"id":"unrelated-live-session","kind":"yenlang","active":true,"done":false,"end":now+720_000,"map":MAP,"khu":999_999});
        room.players.insert(unrelated.id.clone(), unrelated);
        super::super::tick(&restarted, &mut room, now + 60_002);
        let p = &room.players[&id];
        assert_eq!(p.save[SAVE]["rewards"], json!(expected));
        assert_eq!(p.save["stones"], 6800);
        assert_eq!(p.save[SAVE]["rewarded"], true);
        assert_eq!(p.save[SAVE]["active"], false);
        assert_eq!(p.save[SAVE]["ylAwaitingBag"], false);
        let saved = p.persisted_save();
        super::super::tick(&restarted, &mut room, now + 60_003);
        assert_eq!(room.players[&id].persisted_save(), saved);
        assert_eq!(
            test_support::restart(&restarted)
                .accounts
                .get(&room.players[&id].user_id)
                .unwrap()
                .save,
            saved
        );
    }
}
