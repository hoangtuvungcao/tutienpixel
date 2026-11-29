//! Native guild invitations and a canonical, restart-safe Lãm Làng run.
//! Public mechanics are retained; hidden combat coefficients are disclosed by
//! the battle module. The journal, characters and guild receipts commit once.
use super::*;

#[path = "social_lam_lang_battle.rs"]
mod battle;

const GATHER: i64 = 60_000;
const LENGTH: i64 = 900_000;
const CLOSE: i64 = 20_000;
const ABSENT: i64 = 120_000;
const KEYS: &[&str] = &[
    "nativeLamLang",
    "human",
    "guildId",
    "guildName",
    "day",
    "phase",
    "gatherEnd",
    "bossAt",
    "bossWarnAt",
    "finishedAt",
    "closeAt",
    "admitted",
    "llBattle",
    "reason",
    "guildPaid",
];
const RULES: &str = "Lãm Làng: Tông Chủ hoặc Trưởng Lão mở tại Quân Sư, đồng môn nhận lời mời vào riêng. Tập hợp 60 giây, cần 3–15 người Luyện Khí 7; thiếu ba người thì huỷ không trừ lượt. Một lượt/tông và mỗi người/ngày; được vào muộn trước khi boss xuất hiện. Hai tuyến lồng và trụ hoạt động đồng thời, Tà Soái đến muộn nhất phút 7; giới hạn 15 phút, ba mạng, Tông Mệnh chung. Có đầy đủ cơ chế phối hợp; các hệ số chiến đấu ẩn của bản public dùng cân bằng cục bộ được công bố trong trạng thái. Thắng nhận 1500 Linh Thạch, 20 Chiến Huân, 8% tu vi cảnh giới, 60 Cống Hiến; thua hợp lệ nhận 300, 5, 2%, 15. Thắng cho cả tông +5% Đạo Hạnh diệt quái và +1% tỷ lệ rơi đồ trong 24 giờ. Bỏ trận không có thưởng; đóng sau kết quả 20 giây.";

pub(super) fn managed(p: &OnlinePlayer) -> bool {
    native(&p.save[SAVE])
}
pub(super) fn enemy_snapshot(room:&MapRoom,enemy:&EnemyInstance)->Option<Value>{
    let p=room.players.values().find(|p|managed(p)&&p.save[SAVE]["map"]==room.map_id&&p.save[SAVE]["khu"]==room.khu)?;
    Some(battle::enemy_metadata(&p.save[SAVE],enemy))
}
fn native(s: &Value) -> bool {
    s["kind"] == "lamlang" && s["nativeLamLang"] == true
}
fn key(guild: &str, date: i64) -> String {
    format!("lam_lang_native_{guild}_{date}")
}
fn member_index(s: &Value, id: &str) -> Option<usize> {
    s["members"].as_array()?.iter().position(|m| m["id"] == id)
}
fn member<'a>(s: &'a Value, id: &str) -> Option<&'a Value> {
    member_index(s, id).map(|i| &s["members"][i])
}
fn latest(state: &AppState, room: &MapRoom, s: &Value) -> Value {
    let mut out = s["id"]
        .as_str()
        .and_then(|id| state.runtime_document(id))
        .filter(native)
        .unwrap_or_else(|| s.clone());
    for p in room.players.values().filter(|p| managed(p)) {
        if p.save[SAVE]["id"] == out["id"]
            && p.save[SAVE]["revision"].as_u64() > out["revision"].as_u64()
        {
            out = p.save[SAVE].clone();
        }
    }
    out
}
fn by_guild(state: &AppState, guild: &str, now: i64) -> Option<Value> {
    state.runtime_document(&key(guild, day(now))).filter(native)
}
fn leader(state: &AppState, guild: &str, id: &str) -> bool {
    state.sects.get(guild).is_some_and(|s| {
        s.chu_id == id
            || s.thanh_vien.iter().any(|m| {
                m["id"] == id
                    && matches!(
                        m["chuc"].as_str(),
                        Some("truong_lao" | "Trưởng Lão" | "Hộ Pháp")
                    )
            })
    })
}
fn charge(save: &mut Value, s: &Value, id: &str) {
    if s["admitted"] == true && member(s, id).is_some_and(|m| m["played"] == true) {
        if !save["flags"].is_object() {
            save["flags"] = json!({});
        }
        if !save["flags"]["activity_daily"].is_object() {
            save["flags"]["activity_daily"] = json!({});
        }
        save["flags"]["activity_daily"]["lamlang"] = json!({"day":s["day"],"n":1});
    }
}
pub(super) fn project_save(save: &mut Value, id: &str, s: &Value) {
    if !native(s) || member(s, id).is_none() {
        return;
    }
    for key in SHARED.iter().chain(KEYS.iter()) {
        save[SAVE][*key] = s[*key].clone();
    }
    if let Some(m) = member(s, id) {
        for k in ["oath", "lives", "abandoned"] {
            save[SAVE][k] = m[k].clone();
        }
        if m["abandoned"] == true {
            save[SAVE]["done"] = json!(true);
            save[SAVE]["won"] = json!(false);
        }
    }
    save[SAVE]["stage"] = json!(if s["phase"] == "quyet_chien" { 3 } else { 1 });
    save[SAVE]["stageName"] = json!(match s["phase"].as_str() {
        Some("tap_hop") => "Tập Hợp",
        Some("song_tuyen") => "Song Tuyến Trục Ma",
        Some("quyet_chien") => "Quyết Chiến Tà Soái",
        _ => "Kết Thúc",
    });
    save[SAVE]["training"] = json!(false);
    charge(save, s, id);
}
fn sync(room: &mut MapRoom, s: &Value) {
    for p in room
        .players
        .values_mut()
        .filter(|p| managed(p) && p.save[SAVE]["id"] == s["id"] && p.save[SAVE]["rewarded"] != true)
    {
        project_save(&mut p.save, &p.id, s);
    }
}
fn revision(room: &mut MapRoom, s: &mut Value) {
    let expected = s["revision"].as_u64().unwrap_or(0);
    let guard = room
        .social_runtime
        .entry("__combat_activity_revision_guard".into())
        .or_insert_with(|| json!({"id":s["id"],"revision":expected}));
    let expected = guard["revision"].as_u64().unwrap_or(expected);
    s["revision"] = json!(expected + 1);
    room.social_runtime.insert(
        "__combat_activity_document".into(),
        json!({"key":s["id"],"expectedRevision":expected,"value":s}),
    );
    sync(room, s);
}
fn stage_credit(room: &mut MapRoom, s: &Value, receipt: &str, extra: Value) {
    let rows = room
        .social_runtime
        .entry("__combat_sect_credits".into())
        .or_insert_with(|| json!([]));
    rows.as_array_mut().unwrap().push(json!({"sectId":s["guildId"],"receipt":format!("{}:{receipt}",s["id"].as_str().unwrap_or("")),"stones":0,"lamLang":extra}));
}
pub(super) fn exp_multiplier(state: &AppState, p: &OnlinePlayer, now: i64) -> f64 {
    if buff_until(state, p) > now {
        1.05
    } else {
        1.0
    }
}
pub(super) fn loot_multiplier(state: &AppState, p: &OnlinePlayer, now: i64) -> f64 {
    if buff_until(state, p) > now {
        1.01
    } else {
        1.0
    }
}
fn buff_until(state: &AppState, p: &OnlinePlayer) -> i64 {
    sect_id(state, p)
        .and_then(|id| {
            state
                .sects
                .get(&id)
                .map(|s| s.co["lamLang"]["buffDen"].as_i64().unwrap_or(0))
        })
        .unwrap_or(0)
}
fn used(state: &AppState, p: &OnlinePlayer, now: i64) -> bool {
    usage(p, "lamlang", now) > 0
        || (managed(p)
            && p.save[SAVE]["id"]
                .as_str()
                .and_then(|id| state.runtime_document(id))
                .is_some_and(|s| {
                    s["day"].as_i64() == Some(day(now))
                        && s["admitted"] == true
                        && member(&s, &p.id).is_some_and(|m| m["played"] == true)
                }))
}
fn eligible(state: &AppState, p: &OnlinePlayer, now: i64) -> Result<(), &'static str> {
    if p.id != p.user_id || !state.accounts.contains_key(&p.user_id) {
        return Err("Chưa xác nhận tài khoản.");
    }
    if used(state, p, now) {
        return Err("Đạo hữu đã tham dự Lãm Làng hôm nay.");
    }
    allowed(state, p, spec("lamlang").unwrap(), now)
}
fn present(p: &OnlinePlayer, s: &Value) -> bool {
    p.map_id == "lam_lang"
        && s["khu"].as_u64() == Some(p.khu as u64)
        && p.save[SAVE]["id"] == s["id"]
}
fn alive(p: &OnlinePlayer, s: &Value, now: i64) -> bool {
    present(p, s)
        && !p.downed
        && p.hp.is_finite()
        && p.hp > 0.0
        && s["done"] != true
        && now < s["end"].as_i64().unwrap_or(0)
        && member(s, &p.id)
            .is_some_and(|m| m["abandoned"] != true && m["lives"].as_u64().unwrap_or(0) > 0)
}
pub(super) fn preview(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let guild = sect_id(state, p);
    let run = guild
        .as_deref()
        .and_then(|g| by_guild(state, g, now))
        .filter(|s| s["done"] != true && now < s["end"].as_i64().unwrap_or(0));
    let opened = guild
        .as_deref()
        .and_then(|g| by_guild(state, g, now))
        .is_some_and(|s| s["admitted"] == true);
    json!({"local":false,"nativeLamLang":true,"serverNow":now,"rules":RULES,"coTong":guild.is_some(),"duQuyen":guild.as_deref().is_some_and(|g|leader(state,g,&p.id)),"duCanhGioi":crate::systems::inventory::realm_at_least(p.save["realm"].as_str().unwrap_or(""),"luyen_khi_7"),"daMoHomNay":opened,"daDuHomNay":used(state,p,now),"buffDen":buff_until(state,p),"run":run.map(|s|json!({"id":s["id"],"laThanhVien":member(&s,&p.id).is_some_and(|m|m["abandoned"]!=true),"conNhan":s["phase"]!="quyet_chien"&&s["members"].as_array().map(Vec::len).unwrap_or(15)<15,"soNguoi":s["members"].as_array().map(Vec::len).unwrap_or(0)}))})
}
pub(super) fn packet(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let s = &p.save[SAVE];
    let mut out = battle::status(state, s, now);
    let obj = out.as_object_mut().unwrap();
    obj.extend(json!({"op":"lamlang","k":"state","local":false,"nativeLamLang":true,"serverNow":now,"rules":RULES,"trongBiCanh":s["active"]==true&&present(p,s),"runId":s["id"],"gd":s["phase"],"ketQua":if s["done"]==true{json!(if s["won"]==true{"thang"}else{"thua"})}else{Value::Null},"menh":s["menh"],"moLuc":s["start"],"bossLuc":s["bossAt"],"hetLuc":s["end"],"dongLuc":s["closeAt"],"the":s["oath"],"lives":s["lives"]}).as_object().unwrap().clone());
    if s["llBattle"]["bossSpawnAt"].is_number() {out["bossLuc"]=s["llBattle"]["bossSpawnAt"].clone();}
    out
}
fn send_state(state: &AppState, p: &OnlinePlayer, now: i64) {
    send_to_player(p, &packet(state, p, now));
    send_to_player(
        p,
        &json!({"op":"activity","act":"state","activity":current(state,p,now)}),
    );
}
pub(super) fn tick_invites(state: &AppState, room: &mut MapRoom, now: i64) {
    let mut sent = Vec::new();
    for p in room.players.values() {
        let Some(guild) = sect_id(state, p) else {
            continue;
        };
        let Some(s) = by_guild(state, &guild, now).filter(|s| {
            s["done"] != true
                && s["phase"] != "quyet_chien"
                && now < s["bossAt"].as_i64().unwrap_or(0)
        }) else {
            continue;
        };
        if member(&s, &p.id).is_some() {
            continue;
        }
        let k = format!("ll_invite:{}:{}:{}", p.id, s["khu"], s["start"]);
        if !room.social_runtime.contains_key(&k) {
            send_to_player(
                p,
                &json!({"op":"lamlang","k":"mo","nativeLamLang":true,"tongTen":s["guildName"],"moLuc":s["start"],"moBoi":s["openedBy"],"serverNow":now}),
            );
            sent.push(k);
        }
    }
    for k in sent {
        room.social_runtime.insert(k, json!(true));
    }
}
pub(super) fn recover_save(state: &AppState, save: &mut Value, id: &str, now: i64) {
    if !native(&save[SAVE]) || save[SAVE]["rewarded"] == true {
        return;
    }
    let Some(s) = save[SAVE]["id"]
        .as_str()
        .and_then(|k| state.runtime_document(k))
        .filter(|s| native(s) && member(s, id).is_some())
    else {
        return;
    };
    project_save(save, id, &s);
    if now >= s["end"].as_i64().unwrap_or(0) && s["done"] != true {
        save[SAVE]["done"] = json!(true);
        save[SAVE]["won"] = json!(false);
    }
    if save[SAVE]["done"] == true || member(&s, id).is_some_and(|m| m["abandoned"] == true) {
        save[SAVE]["pendingWarp"] = json!({"mapId":"bat_quai_thach_phan","khu":1,"tx":13,"ty":20});
    }
}
fn result_packet(p: &OnlinePlayer, now: i64, paid: bool, exp: i64) -> Value {
    let s = &p.save[SAVE];
    let valid = s["admitted"] == true && s["abandoned"] != true;
    let win = valid && s["won"] == true;
    json!({"op":"lamlang","k":"ket","nativeLamLang":true,"runId":s["id"],"resultId":format!("{}:finish",s["id"].as_str().unwrap_or("")),"serverNow":now,"kq":if win{"thang"}else{"thua"},"thuong":{"linhThach":if valid{if win{1500}else{300}}else{0},"chienHuan":if valid{if win{20}else{5}}else{0},"tuVi":exp,"congHien":if valid{if win{60}else{15}}else{0}},"buff":if win{json!({"exp":0.05,"drop":0.01,"gio":24})}else{Value::Null},"lyDo":s["reason"],"daNhan":paid})
}
fn settle_native(state: &AppState, p: &mut OnlinePlayer, now: i64) -> Value {
    if p.save[SAVE]["done"] != true {
        return fail("Bí cảnh chưa kết thúc.");
    }
    if p.save[SAVE]["rewarded"] == true {
        if p.save[SAVE]["lamLangResult"].is_object(){send_to_player(p,&p.save[SAVE]["lamLangResult"]);}
        return json!({"ok":true,"qua":p.save[SAVE]["rewards"]});
    }
    let eligible = p.save[SAVE]["admitted"] == true && p.save[SAVE]["abandoned"] != true;
    let before = p.save["exp"].as_i64().unwrap_or(0);
    if !eligible {
        p.save[SAVE]["abandoned"] = json!(true);
    }
    let out = super::settle(state, p, now);
    if out["ok"] == true {
        if p.downed {crate::systems::combat::revive_player(p,1.0);}
        p.invuln_until_ms=now+3000;
        let exp = if eligible {
            p.save["exp"].as_i64().unwrap_or(0).saturating_sub(before)
        } else {
            0
        };
        p.save[SAVE]["lamLangResult"] = result_packet(p, now, true, exp);
        send_to_player(p,&p.save[SAVE]["lamLangResult"]);
        p.save[SAVE]["active"] = json!(true);
        // Results stay on the real battlefield for the public 20-second window.
        p.save[SAVE]["pendingWarp"] = Value::Null;
        send_state(state, p, now);
    }
    out
}
fn finish(room: &mut MapRoom, s: &mut Value, now: i64) {
    if s["done"] != true {
        return;
    }
    if s["finishedAt"].is_null() {
        s["phase"] = json!("xong");
        s["finishedAt"] = json!(now);
        s["closeAt"] = json!(now + CLOSE);
    }
    if s["admitted"] == true && s["guildPaid"] != true {
        let win = s["won"] == true;
        let members: Vec<_> = s["members"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["played"] == true && m["abandoned"] != true)
            .map(|m| json!({"id":m["id"],"n":if win{60}else{15}}))
            .collect();
        stage_credit(
            room,
            s,
            "finish",
            json!({"day":s["day"],"buffDen":if win{now+86_400_000}else{0},"members":members}),
        );
        s["guildPaid"] = json!(true);
    }
}
fn admit_member(state: &AppState, room: &mut MapRoom, id: &str, s: &mut Value, now: i64) -> Value {
    let p = &room.players[id];
    if let Err(why) = eligible(state, p, now) {
        return fail(why);
    }
    if sect_id(state, p).as_deref() != s["guildId"].as_str() {
        return fail("Lượt này thuộc tông môn khác.");
    }
    if s["done"] == true
        || s["phase"] == "quyet_chien"
        || now >= s["bossAt"].as_i64().unwrap_or(0)
        || s["members"].as_array().map(Vec::len).unwrap_or(15) >= 15
    {
        return fail("Bí cảnh đã khoá hoặc đủ 15 người.");
    }
    if member(s, id).is_some() {
        return fail("Đã rời lượt này; không thể vào lại để nhận thêm mạng.");
    }
    let entry = json!({"id":p.id,"name":p.name,"realm":p.save["realm"],"oath":"kiem","lives":3,"lastSeen":now,"abandoned":false,"played":s["admitted"]==true,"healAt":now+3000});
    s["members"].as_array_mut().unwrap().push(entry);
    let p = room.players.get_mut(id).unwrap();
    p.save[SAVE] = json!({"active":true,"rewarded":false,"return":{"mapId":"bat_quai_thach_phan","khu":1,"tx":13,"ty":20},"pendingWarp":{"mapId":"lam_lang","khu":s["khu"],"tx":8,"ty":20}});
    project_save(&mut p.save, id, s);
    json!({"ok":true,"toast":"Đã nhận lời mời Lãm Làng."})
}
fn inner(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Value {
    if action == "mo" {
        let p = &room.players[id];
        let Some(guild) = sect_id(state, p) else {
            return fail("Cần gia nhập tông môn.");
        };
        if !leader(state, &guild, id) {
            return fail("Chỉ Tông Chủ hoặc Trưởng Lão được mở bí cảnh.");
        }
        if !super::super::public_rules::near_npc(state, p, "tong_mon_quan_su") {
            return fail("Hãy đứng cạnh Quân Sư tông môn.");
        }
        if let Err(why) = eligible(state, p, now) {
            return fail(why);
        }
        let previous = by_guild(state, &guild, now);
        if previous.as_ref().is_some_and(|s| {
            s["admitted"] == true || (s["done"] != true && now < s["end"].as_i64().unwrap_or(0))
        }) {
            return fail("Tông đã có lượt Lãm Làng hôm nay.");
        }
        let revision = previous
            .as_ref()
            .and_then(|s| s["revision"].as_u64())
            .unwrap_or(0);
        let name = state
            .sects
            .get(&guild)
            .map(|s| s.ten.clone())
            .unwrap_or_default();
        let khu = state
            .loot_counter
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            .saturating_add(2_000_000)
            .min(u32::MAX as u64) as u32;
        let mut s = json!({"id":key(&guild,day(now)),"kind":"lamlang","nativeLamLang":true,"human":true,"active":true,"guildId":guild,"guildName":name,"openedBy":p.name,"day":day(now),"map":"lam_lang","khu":khu,"start":now,"end":now+LENGTH,"gatherEnd":now+GATHER,"bossAt":now+420000,"phase":"tap_hop","revision":revision,"admitted":false,"members":[],"mobs":[],"objectives":[],"menh":100,"llBattle":{},"done":false,"won":false});
        battle::initialize(state, &mut s, now);
        let out = admit_member(state, room, id, &mut s, now);
        if out["ok"] != true {
            return out;
        }
        revision_room(room, &mut s);
        return out;
    }
    if action == "vao"
        && (!managed(&room.players[id]) || room.players[id].save[SAVE]["rewarded"] == true)
    {
        let Some(guild) = sect_id(state, &room.players[id]) else {
            return fail("Cần gia nhập tông môn.");
        };
        let Some(mut s) = by_guild(state, &guild, now) else {
            return fail("Tông chưa mở bí cảnh.");
        };
        let out = admit_member(state, room, id, &mut s, now);
        if out["ok"] == true {
            revision_room(room, &mut s);
        }
        return out;
    }
    if !managed(&room.players[id]) {
        return fail("Chưa tham gia Lãm Làng.");
    }
    let mut s = latest(state, room, &room.players[id].save[SAVE]);
    sync(room, &s);
    if s["done"] == true {
        finish(room, &mut s, now);
        revision_room(room, &mut s);
        let p = room.players.get_mut(id).unwrap();
        let out = settle_native(state, p, now);
        if matches!(action, "roi" | "huy") && out["ok"] == true {
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
        }
        return out;
    }
    match action {
        "vao" => {
            if member(&s, id).is_none_or(|m| m["abandoned"] == true) {
                return fail("Đã rời bí cảnh.");
            }
            let p = room.players.get_mut(id).unwrap();
            p.save[SAVE]["pendingWarp"] = json!({"mapId":"lam_lang","khu":s["khu"],"tx":8,"ty":20});
        }
        "the" => {
            let oath = payload["id"].as_str().unwrap_or("");
            if !matches!(oath, "kiem" | "xuan" | "menh")
                || !alive(&room.players[id], &s, now)
                || s["phase"] == "quyet_chien"
            {
                return fail("Không thể đổi Thệ Nguyện lúc này.");
            }
            let i = member_index(&s, id).unwrap();
            if s["members"][i]["oath"] != oath {
                s["members"][i]["oath"] = json!(oath);
                s["members"][i]["healAt"] = json!(now + 3000);
            }
        }
        "moLao" | "interact" => {
            if s["phase"] == "tap_hop" || !alive(&room.players[id], &s, now) {
                return fail("Chưa thể mở lồng.");
            }
            let node = payload["propId"].as_str().or_else(||payload["id"].as_str()).unwrap_or("");
            let Some(n) = s["objectives"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|n| n["id"] == node)
                .cloned()
            else {
                return fail("Không có lồng này.");
            };
            let p = &room.players[id];
            if n["done"] == true
                || n["dead"] == true
                || (p.x - n["x"].as_f64().unwrap_or(0.0))
                    .hypot(p.y - n["y"].as_f64().unwrap_or(0.0))
                    > 96.0
            {
                return fail("Lồng đã hết hạn hoặc ở quá xa.");
            }
            if n["guards"].as_array().into_iter().flatten().any(|g| {
                s["mobs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|m| m["id"] == *g && m["dead"] != true)
            }) {
                return fail("Hạ hết vệ binh của lồng trước.");
            }
            if payload["phase"] != "finish" {
                let p = room.players.get_mut(id).unwrap();
                p.save[SAVE]["channel"] = json!({"id":node,"end":now+2000,"x":p.x,"y":p.y,"hp":p.hp,"combat":p.last_combat_ms});
                return json!({"ok":true,"channel":2000,"id":node});
            }
            let ch = &p.save[SAVE]["channel"];
            if ch["id"] != node
                || ch["end"].as_i64().unwrap_or(i64::MAX) > now
                || (ch["x"].as_f64().unwrap_or(p.x) - p.x)
                    .hypot(ch["y"].as_f64().unwrap_or(p.y) - p.y)
                    > 25.0
                || p.hp < ch["hp"].as_f64().unwrap_or(p.hp)
                || p.last_combat_ms > ch["combat"].as_i64().unwrap_or(p.last_combat_ms)
            {
                return fail("Phong ấn bị ngắt hoặc chưa niệm xong.");
            }
            let out = battle::rescue(state, room, &mut s, id, node, now);
            if out["ok"] != true {
                return out;
            }
            room.players.get_mut(id).unwrap().save[SAVE]["channel"] = Value::Null;
        }
        "hoiSinh" => {
            let p = room.players.get_mut(id).unwrap();
            if !present(p, &s)
                || !p.downed
                || now < p.downed_until_ms
                || p.save[SAVE]["lives"].as_u64().unwrap_or(0) == 0
            {
                return fail("Chưa thể hồi sinh.");
            }
            crate::systems::combat::revive_player(p, 0.7);
            p.x = 8.0 * 32.0;
            p.y = 20.0 * 32.0;
        }
        "roi" | "huy" => {
            let Some(i) = member_index(&s, id) else {
                return fail("Không có trong danh sách.");
            };
            s["members"][i]["abandoned"] = json!(true);
            revision_room(room, &mut s);
            let p = room.players.get_mut(id).unwrap();
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["won"] = json!(false);
            p.save[SAVE]["abandoned"] = json!(true);
            let out = settle_native(state, p, now);
            if out["ok"] == true {
                p.save[SAVE]["active"] = json!(false);
                p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                send_to_player(p, &json!({"op":"lamlang","k":"roi"}));
            }
            return out;
        }
        _ => return fail("Thao tác không dùng trong Lãm Làng."),
    }
    revision_room(room, &mut s);
    json!({"ok":true})
}
fn revision_room(room: &mut MapRoom, s: &mut Value) {
    revision(room, s);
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
    if kind != "lamlang"
        || action == "doi"
        || payload["training"] == true
        || room.players.get(id).is_some_and(|p| {
            p.save[SAVE]["kind"] == "lamlang" && p.save[SAVE]["active"] == true && !managed(p)
        })
    {
        return None;
    }
    if matches!(action, "xem" | "bang" | "bxh") {
        return Some(json!({"ok":true,"ll":preview(state,&room.players[id],now)}));
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(fail("Đang đồng bộ lượt trước."));
    }
    if matches!(action, "mo" | "vao") && !managed(&room.players[id]) {
        let out = retain_before_replace(state, room, id);
        if out["ok"] != true {
            return Some(out);
        }
    }
    let receipt = match pvp::command_receipt(state, &room.players[id], kind, action, payload) {
        Ok(r) => r,
        Err(out) => return Some(out),
    };
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let mut out = inner(state, &mut draft.room, id, action, payload, now);
    if out["ok"] != true {
        return Some(out);
    }
    out["ll"] = preview(state, &draft.room.players[id], now);
    if let Some(receipt) = receipt {
        pvp::remember_command(draft.room.players.get_mut(id).unwrap(), receipt, &out);
    }
    send_state(state, &draft.room.players[id], now);
    if action=="vao"{battle::replay(state,&draft.room,&draft.room.players[id].save[SAVE],id,now);}
    push_player_state(
        draft.room.players.get_mut(id).unwrap(),
        "lamlang.command",
        None,
    );
    if !draft.publish(state, room, "lamlang.command") {
        return Some(fail("Chưa xác nhận lưu trữ; hãy đồng bộ rồi thử lại."));
    }
    tick_invites(state, room, now);
    Some(out)
}
pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    let Some(p) = room
        .players
        .values()
        .find(|p| managed(p) && p.save[SAVE]["active"] == true)
        .cloned()
    else {
        return;
    };
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return;
    }
    let mut s = latest(state, room, &p.save[SAVE]);
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    sync(&mut draft.room, &s);
    if s["done"] != true {
        let khu = s["khu"].as_u64().unwrap_or(0);
        let mut fate = s["menh"].as_f64().unwrap_or(100.0);
        for m in s["members"].as_array_mut().into_iter().flatten() {
            let Some(id) = m["id"].as_str().map(str::to_owned) else {
                continue;
            };
            if m["abandoned"] == true {
                continue;
            }
            if let Some(p) = draft
                .room
                .players
                .get_mut(&id)
                .filter(|p| p.map_id == "lam_lang" && p.khu as u64 == khu)
            {
                m["lastSeen"] = json!(now);
                if p.downed && m["downReceipt"].as_i64() != Some(p.downed_until_ms) {
                    m["downReceipt"] = json!(p.downed_until_ms);
                    let left = m["lives"].as_u64().unwrap_or(3).saturating_sub(1);
                    m["lives"] = json!(left);
                    let cost = if m["oath"] == "menh" { 2.5 } else { 5.0 };
                    fate = (fate - cost).max(0.0);
                    if left == 0 {
                        m["abandoned"] = json!(true);
                    }
                }
            } else if now - m["lastSeen"].as_i64().unwrap_or(now) >= ABSENT {
                m["abandoned"] = json!(true);
            }
        }
        s["menh"] = json!(fate);
        if now >= s["end"].as_i64().unwrap_or(0) || fate <= 0.0 {
            s["done"] = json!(true);
            s["won"] = json!(false);
            s["reason"] = json!("Hết thời gian hoặc Tông Mệnh.");
        }
        if s["phase"] == "tap_hop" && now >= s["gatherEnd"].as_i64().unwrap_or(i64::MAX) {
            let count = s["members"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| {
                    m["abandoned"] != true
                        && m["id"]
                            .as_str()
                            .and_then(|id| draft.room.players.get(id))
                            .is_some_and(|p| present(p, &s))
                })
                .count();
            if count < 3 {
                s["done"] = json!(true);
                s["won"] = json!(false);
                s["reason"] = json!("Không đủ ba đồng môn tập hợp; không trừ lượt.");
            } else {
                s["admitted"] = json!(true);
                s["phase"] = json!("song_tuyen");
                for m in s["members"].as_array_mut().unwrap() {
                    m["played"] = json!(m["abandoned"] != true);
                }
                stage_credit(
                    &mut draft.room,
                    &s,
                    "admit",
                    json!({"day":s["day"],"buffDen":0,"members":[]}),
                );
            }
        }
        if s["admitted"] == true
            && s["done"] != true
            && room.map_id == "lam_lang"
            && room.khu as u64 == s["khu"].as_u64().unwrap_or(0)
        {
            battle::tick(state, &mut draft.room, &mut s, now);
        }
        if s["admitted"] == true
            && s["members"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|m| m["abandoned"] == true)
        {
            s["done"] = json!(true);
            s["won"] = json!(false);
            s["reason"] = json!("Đồng môn đã rời hết.");
        }
    }
    finish(&mut draft.room, &mut s, now);
    revision_room(&mut draft.room, &mut s);
    battle::sync_room(state, &mut draft.room, &s);
    let mut replayed=Vec::new();
    for p in draft.room.players.values().filter(|p|managed(p)&&p.save[SAVE]["id"]==s["id"]&&present(p,&s)){
        let connection=state.active_sessions.get(&p.user_id).map(|s|s.value().clone()).unwrap_or_else(||p.map_epoch.to_string());
        let key=format!("ll_replay:{}:{connection}",p.id);
        if !draft.room.social_runtime.contains_key(&key){battle::replay(state,&draft.room,&s,&p.id,now);replayed.push(key);}
    }
    for key in replayed{draft.room.social_runtime.insert(key,json!(true));}
    for p in draft
        .room
        .players
        .values_mut()
        .filter(|p| managed(p) && p.save[SAVE]["id"] == s["id"])
    {
        if s["done"] == true && p.save[SAVE]["rewarded"] != true {
            settle_native(state, p, now);
        }
        if s["done"] == true
            && now >= s["closeAt"].as_i64().unwrap_or(i64::MAX)
            && p.save[SAVE]["rewarded"] == true
        {
            p.save[SAVE]["active"] = json!(false);
            p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
            send_to_player(p, &json!({"op":"lamlang","k":"dong"}));
        }
        send_state(state, p, now);
    }
    draft.publish(state, room, "lamlang.tick");
}
pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> Option<bool> {
    if !room.players.get(attacker).is_some_and(managed) {
        return None;
    }
    if !room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        let mut draft = crate::systems::combat::CombatDraft::new(room);
        let out = hit(state, &mut draft.room, attacker, enemy, damage, now);
        if out == Some(true) {
            draft.publish(state, room, "lamlang.hit");
        }
        return out;
    }
    let mut s = latest(state, room, &room.players[attacker].save[SAVE]);
    if !alive(&room.players[attacker], &s, now)
        || s["phase"] == "tap_hop"
        || !damage.is_finite()
        || damage <= 0.0
    {
        return Some(true);
    }
    if !s["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|m| m["id"] == enemy)
    {
        return None;
    }
    if battle::hit(state, room, &mut s, attacker, enemy, damage, now) {
        finish(room, &mut s, now);
        revision_room(room, &mut s);
        battle::sync_room(state, room, &s);
    }
    Some(true)
}

#[cfg(test)]
#[path = "social_activity_lam_lang_native_tests.rs"]
mod tests;
