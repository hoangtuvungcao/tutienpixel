//! Scheduled guild-versus-guild Tranh Đoạt Linh Thụ, backed by one canonical
//! period journal. Offline clones are explicit public participants, never
//! fabricated accounts or a replacement for the opposing real guild.
use super::*;
#[path = "social_linh_thu_battle.rs"]
mod battle;

const DAY: i64 = 86_400_000;
const OFFSET: i64 = 25_200_000;
const AGE: i64 = 10_800_000;
const CLOSE: i64 = 45_000;
const RULES:&str="Linh Thụ: Thứ Ba và Thứ Bảy, ghi danh 20:00–20:16 giờ Việt Nam; chuẩn bị 30 giây, tranh cây 15 phút, về sau 45 giây. Mỗi tông cần ít nhất ba người thật đã gia nhập ba giờ; tối đa ba đăng ký từ cùng địa chỉ mạng. Ghép hai tông thật theo hạng/sức mạnh; tông lẻ được ưu tiên kỳ sau. Có tối đa mười phân thân từ đồng môn vắng không quá bảy ngày, đúng cơ chế public; phân thân không được phát quà cá nhân. Giữ cây, Linh Căn, ba phiến Linh Quả, Thụ Tâm, bẫy, sương, Bia Tiền Đồn, hồi sinh và đóng góp do máy chủ mô phỏng. Sát thương phân thân dùng bản chụp cảnh giới/trang bị với cân bằng cục bộ công bố, không giả nhận hệ số private server.";

pub(super) fn managed(p: &OnlinePlayer) -> bool {
    native(&p.save[SAVE])
}
fn native(s: &Value) -> bool {
    s["kind"] == "linhthu" && s["nativeLinhThu"] == true
}
fn idx(s: &Value, id: &str) -> Option<usize> {
    s["roster"].as_array()?.iter().position(|m| m["id"] == id)
}
fn member<'a>(s: &'a Value, id: &str) -> Option<&'a Value> {
    idx(s, id).map(|i| &s["roster"][i])
}
fn side(s: &Value, id: &str) -> Option<usize> {
    member(s, id)?["side"]
        .as_u64()
        .filter(|s| *s < 2)
        .map(|s| s as usize)
}
fn calendar(now: i64) -> Value {
    let today = (now + OFFSET).div_euclid(DAY);
    for offset in 0..=8 {
        let date = today + offset;
        let weekday = (date + 4).rem_euclid(7);
        if !matches!(weekday, 2 | 6) {
            continue;
        }
        let lock = date * DAY + 20 * 3_600_000 + 16 * 60_000 - OFFSET;
        let ready = lock + 30_000;
        let end = ready + 900_000;
        if now >= end + CLOSE + 15_000 {
            continue;
        }
        return json!({"id":format!("linh_thu:{lock}"),"giaiDoan":if now<lock-960000{"CHUA_MO"}else if now<lock{"DANG_KY"}else if now<ready{"CHUAN_BI"}else if now<end{"DANG_DAU"}else{"KET"},"moDangKyLuc":lock-960000,"khoaLuc":lock,"khoiLuc":ready,"ketThucLuc":end,"hetCuaSoLuc":end+CLOSE+15000,"bayGio":now});
    }
    unreachable!()
}
fn registry_key(lich: &Value) -> String {
    format!("linh_thu_native_{}", lich["khoaLuc"].as_i64().unwrap_or(0))
}
fn load_registry(state: &AppState, room: &MapRoom, key: &str) -> Option<Value> {
    room.social_runtime
        .get("__combat_activity_document")
        .filter(|d| d["key"] == key)
        .map(|d| d["value"].clone())
        .or_else(|| state.runtime_document(key))
}
fn fresh_registry(now: i64) -> Value {
    let lich = calendar(now);
    json!({"id":registry_key(&lich),"revision":0,"lich":lich,"entries":{},"locked":false,"matches":{}})
}
fn registry_for(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now: i64) -> Value {
    if managed(p) && p.save[SAVE]["active"] == true {
        if let Some(k) = p.save[SAVE]["registry"].as_str() {
            if let Some(r) = load_registry(state, room, k) {
                return r;
            }
        }
    }
    let fresh = fresh_registry(now);
    load_registry(state, room, fresh["id"].as_str().unwrap()).unwrap_or(fresh)
}
fn find_match<'a>(r: &'a Value, id: &str) -> Option<&'a Value> {
    r["matches"]
        .as_object()?
        .values()
        .find(|s| member(s, id).is_some_and(|m| m["clone"] != true))
}
fn project(save: &mut Value, id: &str, s: &Value) {
    for key in [
        "id",
        "kind",
        "nativeLinhThu",
        "human",
        "registry",
        "map",
        "khu",
        "start",
        "readyAt",
        "end",
        "phase",
        "revision",
        "scores",
        "winner",
        "teams",
        "roster",
        "members",
        "mobs",
        "ltBattle",
        "done",
        "won",
        "reason",
        "finishedAt",
        "closeAt",
    ] {
        save[SAVE][key] = s[key].clone();
    }
    if let Some(m) = member(s, id) {
        save[SAVE]["side"] = m["side"].clone();
        save[SAVE]["abandoned"] = json!(m["abandoned"] == true);
        save[SAVE]["won"] = json!(s["winner"] == m["side"]);
        save[SAVE]["kills"] = m["stats"]["ha"].clone();
        save[SAVE]["damage"] = m["stats"]["sat"].clone();
    }
    save[SAVE]["stageName"] = json!("Giữ Linh Thụ · hai tông đối chiến");
    save[SAVE]["training"] = json!(false);
    save[SAVE]["lives"] = json!(u32::MAX);
}
pub(super) fn project_save(save: &mut Value, id: &str, s: &Value) {
    if native(s) {
        project(save, id, s);
    }
}
fn sync(room: &mut MapRoom, s: &Value) {
    for p in room
        .players
        .values_mut()
        .filter(|p| managed(p) && p.save[SAVE]["id"] == s["id"] && p.save[SAVE]["rewarded"] != true)
    {
        project(&mut p.save, &p.id, s);
    }
}
fn store(room: &mut MapRoom, r: &mut Value, s: Option<&mut Value>) {
    let expected = r["revision"].as_u64().unwrap_or(0);
    let guard = room
        .social_runtime
        .entry("__combat_activity_revision_guard".into())
        .or_insert_with(|| json!({"id":r["id"],"revision":expected}));
    let base = guard["revision"].as_u64().unwrap_or(expected);
    r["revision"] = json!(base + 1);
    if let Some(s) = s {
        s["revision"] = json!(base + 1);
        let id = s["id"].as_str().unwrap().to_owned();
        r["matches"][&id] = s.clone();
        sync(room, s);
    }
    room.social_runtime.insert(
        "__combat_activity_document".into(),
        json!({"key":r["id"],"expectedRevision":base,"value":r}),
    );
}
fn template(state: &AppState, save: &Value, appearance: Value) -> Value {
    let rs = crate::state::get_realm_stats(save["realm"].as_str().unwrap_or("pham_nhan"));
    let mut hp = rs.hp_max;
    let mut atk = rs.base_atk;
    for id in save["equipment"]
        .as_object()
        .into_iter()
        .flat_map(|o| o.values())
        .filter_map(Value::as_str)
    {
        let d = &state.game_data["ITEMS"][id];
        hp += d["hpBonus"]
            .as_f64()
            .filter(|n| n.is_finite())
            .unwrap_or(0.0);
        atk += d["atkBonus"]
            .as_f64()
            .filter(|n| n.is_finite())
            .unwrap_or(0.0);
    }
    json!({"hp":hp.max(1.0),"hpMax":hp.max(1.0),"atk":atk.max(1.0),"def":0,"speed":110,"appearance":appearance,"skills":save["skills"]})
}
fn role_guild(state: &AppState, id: &str) -> Option<(String, i64)> {
    state.sects.iter().find_map(|s| {
        s.thanh_vien
            .iter()
            .find(|m| m["id"] == id)
            .and_then(|m| m["vaoLuc"].as_i64())
            .map(|at| (s.id.clone(), at))
    })
}
fn eligibility(state: &AppState, p: &OnlinePlayer, now: i64) -> Result<String, &'static str> {
    let Some((guild, joined)) = role_guild(state, &p.id) else {
        return Err("khong_o_tong");
    };
    if joined < 0 || now - joined < AGE {
        return Err("chua_du_tuoi");
    }
    if p.id != p.user_id || !state.accounts.contains_key(&p.user_id) {
        return Err("khong_ro");
    }
    if p.downed || p.hp <= 0.0 || !p.hp.is_finite() {
        return Err("trong_thuong");
    }
    if p.save[SAVE]["active"] == true
        || crate::systems::tournament::active(p)
        || crate::systems::social_competitions::ladder_active(p)
        || crate::systems::social_competitions::has_convoy(p)
    {
        return Err("dang_tran");
    }
    if p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now {
        return Err("dang_giam");
    }
    if now - p.last_combat_ms < 8000 {
        return Err("dang_giao_chien");
    }
    Ok(guild)
}
fn roster_row(entry: &Value, side: usize, clone: bool) -> Value {
    let owner = entry["id"].as_str().unwrap_or("");
    json!({"id":if clone{format!("ltc:{owner}")}else{owner.to_owned()},"owner":owner,"name":entry["name"],"realm":entry["realm"],"appearance":entry["template"]["appearance"],"side":side,"clone":clone,"template":entry["template"],"alive":true,"abandoned":false,"lastSeen":entry["joinedAt"],"played":true,"respawnAt":0,"bia":true,"stats":{"giuMs":0,"ha":0,"tro":0,"sat":0,"an":0,"can":0,"tam":0,"bay":0,"vu":0,"bia":0,"activeMs":0}})
}
fn guild_credit(
    room: &mut MapRoom,
    guild: &str,
    receipt: String,
    stones: i64,
    priority: Option<bool>,
) {
    let rows = room
        .social_runtime
        .entry("__combat_sect_credits".into())
        .or_insert_with(|| json!([]));
    rows.as_array_mut().unwrap().push(
        json!({"sectId":guild,"receipt":receipt,"stones":stones,"linhThu":{"priority":priority,"result":if priority.is_none(){Some(if stones==10000{"thang"}else if stones==5000{"hoa"}else{"thua"})}else{None}}}),
    );
}
fn freeze(state: &AppState, room: &mut MapRoom, r: &mut Value, now: i64) {
    if r["locked"] == true || now < r["lich"]["khoaLuc"].as_i64().unwrap_or(i64::MAX) {
        return;
    }
    r["locked"] = json!(true);
    if now > r["lich"]["khoaLuc"].as_i64().unwrap_or(0) + 120_000 {
        if let Some(entries) = r["entries"].as_object_mut() {
            for e in entries.values_mut() {
                e["cancelled"] = json!(true);
                e["reason"] = json!("qua_gio");
            }
        }
        return;
    }
    let entries: Vec<_> = r["entries"]
        .as_object()
        .into_iter()
        .flat_map(|o| o.values())
        .filter(|e| e["cancelled"] != true)
        .cloned()
        .collect();
    let mut guilds: std::collections::BTreeMap<String, Vec<Value>> =
        std::collections::BTreeMap::new();
    for e in entries {
        let Some(id) = e["id"].as_str() else { continue };
        let current = room
            .players
            .get(id)
            .map(|p| p.persisted_save())
            .or_else(|| state.accounts.get(id).map(|a| a.save.clone()));
        let reason = if role_guild(state, id)
            .is_none_or(|(g, joined)| e["guildId"] != g || joined < 0 || now - joined < AGE)
        {
            Some("doi_tong")
        } else if !room.players.contains_key(id) && !state.online_users.contains_key(id) {
            Some("vang")
        } else if current.as_ref().is_none_or(|s| {
            s[SAVE]["active"] == true
                || s["svChienBang"].is_object()
                || s["svVanTieu"].is_object()
                || ["_tournament", "_tournament_spectator"]
                    .iter()
                    .any(|k| s["_serverRuntime"]["skillReadyAt"].get(*k).is_some())
                || s["_serverRuntime"]["downed"] == true
                || s["_serverRuntime"]["hp"]
                    .as_f64()
                    .is_some_and(|hp| !hp.is_finite() || hp <= 0.0)
                || s["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now
                || s["_serverRuntime"]["lastCombat"]
                    .as_i64()
                    .is_some_and(|at| now - at < 8000)
        }) {
            Some("ban")
        } else {
            None
        };
        if let Some(reason) = reason {
            r["entries"][id]["cancelled"] = json!(true);
            r["entries"][id]["reason"] = json!(reason);
            continue;
        }
        guilds
            .entry(e["guildId"].as_str().unwrap_or("").into())
            .or_default()
            .push(e);
    }
    let mut teams = Vec::new();
    for (guild, mut es) in guilds {
        if es.len() < 3 {
            for e in es {
                let id = e["id"].as_str().unwrap();
                r["entries"][id]["cancelled"] = json!(true);
                r["entries"][id]["reason"] = json!("thieu_nguoi");
            }
            continue;
        }
        es.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        let Some(sect) = state.sects.get(&guild) else {
            continue;
        };
        let strength = es
            .iter()
            .map(|e| e["strength"].as_f64().unwrap_or(1.0))
            .sum::<f64>();
        let registered_at = es
            .iter()
            .filter_map(|e| e["joinedAt"].as_i64())
            .min()
            .unwrap_or(now);
        teams.push(json!({"guildId":guild,"name":sect.ten,"entries":es,"strength":strength,"rank":super::super::rank::sect_rank(state,&guild).unwrap_or(usize::MAX),"priority":sect.co["linhThu"]["uuTien"]==true,"registeredAt":registered_at}));
    }
    teams.sort_by(|a, b| {
        a["rank"]
            .as_u64()
            .cmp(&b["rank"].as_u64())
            .then_with(|| {
                b["strength"]
                    .as_f64()
                    .partial_cmp(&a["strength"].as_f64())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a["registeredAt"].as_i64().cmp(&b["registeredAt"].as_i64()))
            .then_with(|| a["guildId"].as_str().cmp(&b["guildId"].as_str()))
    });
    if teams.len() % 2 == 1 {
        let index = teams
            .iter()
            .rposition(|t| t["priority"] != true)
            .unwrap_or(teams.len() - 1);
        let odd = teams.remove(index);
        let guild = odd["guildId"].as_str().unwrap();
        guild_credit(
            room,
            guild,
            format!("{}:bye:{guild}", r["id"].as_str().unwrap()),
            0,
            Some(true),
        );
        for e in odd["entries"].as_array().unwrap() {
            let id = e["id"].as_str().unwrap();
            r["entries"][id]["cancelled"] = json!(true);
            r["entries"][id]["reason"] = json!(if teams.is_empty() {
                "thieu_tong"
            } else {
                "khong_duoc_chon"
            });
        }
    }
    for extra in teams.iter().skip(120) {
        for e in extra["entries"].as_array().into_iter().flatten() {
            let id = e["id"].as_str().unwrap();
            r["entries"][id]["cancelled"] = json!(true);
            r["entries"][id]["reason"] = json!("het_san");
        }
        let guild = extra["guildId"].as_str().unwrap();
        guild_credit(
            room,
            guild,
            format!("{}:capacity:{guild}", r["id"].as_str().unwrap()),
            0,
            Some(true),
        );
    }
    for (pair, ts) in teams.chunks(2).take(60).enumerate() {
        let id = format!("lt:{}:{pair}", r["lich"]["khoaLuc"]);
        let khu = state
            .loot_counter
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            .saturating_add(3_000_000)
            .min(u32::MAX as u64) as u32;
        let mut roster = Vec::new();
        let mut sides = Vec::new();
        for (side, t) in ts.iter().enumerate() {
            let guild = t["guildId"].as_str().unwrap();
            let entries = t["entries"].as_array().unwrap();
            for e in entries {
                roster.push(roster_row(e, side, false));
                let pid = e["id"].as_str().unwrap();
                r["entries"][pid]["match"] = json!(id);
            }
            let mut clones = state
                .sects
                .get(guild)
                .map(|sect| sect.thanh_vien.clone())
                .unwrap_or_default();
            clones.retain(|m| {
                let Some(pid) = m["id"].as_str() else {
                    return false;
                };
                !entries.iter().any(|e| e["id"] == pid)
                    && !room.players.contains_key(pid)
                    && !state.online_users.contains_key(pid)
                    && m["vaoLuc"].as_i64().is_some_and(|at| now - at >= AGE)
                    && m["onlineCuoi"]
                        .as_i64()
                        .is_some_and(|at| at > 0 && now - at <= 7 * DAY)
                    && state.accounts.contains_key(pid)
            });
            clones.sort_by(|a, b| {
                b["onlineCuoi"]
                    .as_i64()
                    .cmp(&a["onlineCuoi"].as_i64())
                    .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
            });
            for c in clones.into_iter().take(10) {
                let owner = c["id"].as_str().unwrap();
                let Some(a) = state.accounts.get(owner) else {
                    continue;
                };
                let e = json!({"id":owner,"name":a.appearance["name"].as_str().unwrap_or("Phân thân đồng môn"),"realm":a.save["realm"],"joinedAt":now,"template":template(state,&a.save,a.appearance.clone())});
                roster.push(roster_row(&e, side, true));
            }
            sides.push(json!({"guildId":guild,"name":t["name"],"strength":t["strength"],"members":roster.iter().filter(|m|m["side"]==side).map(|m|m["id"].clone()).collect::<Vec<_>>()}));
            guild_credit(
                room,
                guild,
                format!("{}:paired:{guild}", r["id"].as_str().unwrap()),
                0,
                Some(false),
            );
        }
        let members: Vec<_> = roster
            .iter()
            .filter(|m| m["clone"] != true)
            .map(|m| json!({"id":m["id"],"name":m["name"],"realm":m["realm"]}))
            .collect();
        let mut s = json!({"id":id,"kind":"linhthu","nativeLinhThu":true,"human":true,"registry":r["id"],"map":"linh_thu","khu":khu,"start":r["lich"]["khoaLuc"],"readyAt":r["lich"]["khoiLuc"],"end":r["lich"]["ketThucLuc"],"phase":"prepare","revision":r["revision"],"scores":[0,0],"winner":null,"teams":sides,"roster":roster,"members":members,"mobs":[],"ltBattle":{},"done":false,"won":false});
        battle::initialize(state, &mut s, now);
        r["matches"][&id] = s;
    }
}
fn summary(s: &Value, now: i64) -> Value {
    let ben:Vec<_>=s["teams"].as_array().into_iter().flatten().enumerate().map(|(i,t)|json!({"id":t["guildId"],"ten":t["name"],"diem":s["scores"][i],"suc":t["strength"],"so":s["roster"].as_array().into_iter().flatten().filter(|m|m["side"]==i).count()})).collect();
    let mvp=s["roster"].as_array().into_iter().flatten().filter(|m|m["clone"]!=true&&m["abandoned"]!=true).max_by(|a,b|score(s,a["id"].as_str().unwrap_or("")).0.cmp(&score(s,b["id"].as_str().unwrap_or("")).0).then_with(||b["id"].as_str().cmp(&a["id"].as_str()))).map(|m|json!({"id":m["id"],"ten":m["name"],"doi":m["side"],"dg":score(s,m["id"].as_str().unwrap_or("")).0}));
    json!({"ben":ben,"thang":s["winner"],"lyDo":s["reason"],"mvp":mvp,"thoi":(s["finishedAt"].as_i64().unwrap_or(now)-s["readyAt"].as_i64().unwrap_or(now)).max(0)/1000,"quy":(0..2).map(|d|if s["winner"].as_i64().unwrap_or(-1)<0{5000}else if s["winner"].as_u64()==Some(d){10000}else{0}).collect::<Vec<_>>()})
}
fn match_packet(s: &Value, id: &str, now: i64) -> Value {
    let sum = summary(s, now);
    json!({"op":"linhthu","act":"ghep","nativeLinhThu":true,"serverNow":now,"id":s["id"],"doi":side(s,id),"ben":sum["ben"],"ds":s["roster"].as_array().into_iter().flatten().map(|m|json!({"id":m["id"],"ten":m["name"],"doi":m["side"],"pt":m["clone"]==true})).collect::<Vec<_>>(),"t0":s["readyAt"],"het":s["end"],"tomTat":if s["done"]==true{sum}else{Value::Null},"trangThai":if s["done"]==true{"KET"}else if s["phase"]=="prepare"{"CHUAN_BI"}else{"DANG_DAU"}})
}
fn previous(state: &AppState, guild: &str, current: &Value, now: i64) -> Value {
    let mut seen = std::collections::BTreeSet::new();
    for d in 1..=8 {
        let key = registry_key(&calendar(now - d * DAY));
        if key == current["id"].as_str().unwrap_or("") || !seen.insert(key.clone()) {
            continue;
        }
        let Some(r) = state.runtime_document(&key) else {
            continue;
        };
        let matches: Vec<_> = r["matches"]
            .as_object()
            .into_iter()
            .flat_map(|o| o.values())
            .filter(|s| {
                s["done"] == true
                    && s["teams"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|t| t["guildId"] == guild)
            })
            .map(|s| summary(s, now))
            .collect();
        if !matches.is_empty() {
            return json!({"id":r["lich"]["id"],"khoaLuc":r["lich"]["khoaLuc"],"tran":matches});
        }
        if let Some(e) = r["entries"]
            .as_object()
            .into_iter()
            .flat_map(|o| o.values())
            .find(|e| e["guildId"] == guild && e["cancelled"] == true)
        {
            return json!({"id":r["lich"]["id"],"khoaLuc":r["lich"]["khoaLuc"],"huy":e["reason"],"tran":[]});
        }
    }
    Value::Null
}
fn status(state: &AppState, room: &MapRoom, p: &OnlinePlayer, now: i64) -> Value {
    let r = registry_for(state, room, p, now);
    let mut lich = r["lich"].clone();
    let lock = lich["khoaLuc"].as_i64().unwrap_or(0);
    let ready = lich["khoiLuc"].as_i64().unwrap_or(0);
    let end = lich["ketThucLuc"].as_i64().unwrap_or(0);
    lich["bayGio"] = json!(now);
    lich["giaiDoan"] = json!(if now < lock - 960000 {
        "CHUA_MO"
    } else if now < lock {
        "DANG_KY"
    } else if now < ready {
        "CHUAN_BI"
    } else if now < end {
        "DANG_DAU"
    } else {
        "KET"
    });
    let e = &r["entries"][&p.id];
    let registered = e.is_object() && e["cancelled"] != true;
    let guild = role_guild(state, &p.id).map(|(g, _)| g);
    let rows:Vec<_>=r["entries"].as_object().into_iter().flat_map(|o|o.values()).filter(|e|e["guildId"].as_str()==guild.as_deref()).map(|e|json!({"id":e["id"],"ten":e["name"],"canh":e["realm"],"tt":if e["cancelled"]==true{"HUY"}else if e["match"].is_string(){"GHEP"}else{"GHI_DANH"},"ly":e["reason"]})).collect();
    let guild_count = r["entries"]
        .as_object()
        .into_iter()
        .flat_map(|o| o.values())
        .filter(|e| e["cancelled"] != true)
        .filter_map(|e| e["guildId"].as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let tong = guild
        .as_deref()
        .and_then(|g| state.sects.get(g))
        .map(|g| json!({"id":g.id,"ten":g.ten}));
    let prior = guild.as_deref().map(|g| previous(state, g, &r, now));
    json!({"op":"linhthu","act":"st","nativeLinhThu":true,"local":false,"rules":RULES,"serverNow":now,"lich":lich,"daGhi":registered,"daKhoa":r["locked"]==true,"trangThai":if e["cancelled"]==true{"HUY"}else if find_match(&r,&p.id).is_some(){"GHEP"}else if registered{"GHI_DANH"}else{""},"tuCach":eligibility(state,p,now).err(),"huy":e["reason"],"lyDo":e["reason"],"tong":tong,"doiHinh":rows,"soTong":guild_count,"soTongMinh":rows.iter().filter(|r|r["tt"]!="HUY").count(),"ketQuaTruoc":prior,"tran":find_match(&r,&p.id).map(|s|match_packet(s,&p.id,now))})
}
fn score(s: &Value, id: &str) -> (i64, i64) {
    let Some(m) = member(s, id) else {
        return (0, 0);
    };
    let stats = &m["stats"];
    let n = |k: &str| stats[k].as_f64().unwrap_or(0.0);
    let dg = (n("giuMs") / 1000.0
        + n("ha") * 10.0
        + n("tro") * 6.0
        + n("sat") * 10.0
        + n("an") * 15.0
        + n("can") * 12.0
        + n("tam") * 30.0
        + n("bay") * 6.0
        + n("vu") * 8.0
        + n("bia") * 12.0)
        .round() as i64;
    (dg, (n("activeMs") / 1000.0) as i64)
}
fn reward_rows(s: &Value, id: &str) -> (String, Vec<Value>) {
    let (dg, active) = score(s, id);
    let valid = member(s, id).is_some_and(|m| m["clone"] != true && m["abandoned"] != true);
    let tier = if !valid {
        "afk"
    } else if dg >= 30 || (active >= 120 && dg >= 5) {
        "du"
    } else if dg >= 5 || active >= 30 {
        "it"
    } else {
        "afk"
    };
    let own = side(s, id);
    let win = s["winner"].as_u64().map(|s| s as usize) == own;
    let draw = s["winner"].as_i64().unwrap_or(-1) < 0;
    let mut rows = Vec::new();
    let mut add = |id: &str, n: i64, bound: bool| rows.push(json!({"id":id,"n":n,"khoa":bound}));
    if tier == "du" {
        add(
            "linh_thach",
            if win {
                1500
            } else if draw {
                800
            } else {
                500
            },
            false,
        );
        add(
            "chien_huan",
            if win {
                10
            } else if draw {
                6
            } else {
                4
            },
            false,
        );
        add("phu_thanh_tam", 3, true);
        add("phu_toc_hanh", 2, true);
        add("phu_kim_giap", 1, true);
        if win {
            add("phu_hoa", 2, true);
            add("phu_loi_dong", 2, true);
            add("phu_kim_o", 1, true);
        } else if draw {
            add("phu_hoa", 1, true);
            add("phu_loi_dong", 1, true);
        }
    } else if tier == "it" {
        add("linh_thach", 150, false);
        add("phu_thanh_tam", 1, true);
    }
    (tier.into(), rows)
}
fn claimed(save: &Value, id: &str) -> bool {
    save["flags"]["linhThu"]["claimed"][id].is_object()
}
fn settle_player(state: &AppState, p: &mut OnlinePlayer, s: &Value, now: i64) -> Value {
    if s["done"] != true {
        return fail("Trận chưa kết thúc.");
    }
    let run = s["id"].as_str().unwrap_or("");
    if claimed(&p.save, run) {
        p.save[SAVE]["rewarded"] = json!(true);
        p.save[SAVE]["rewards"] = p.save["flags"]["linhThu"]["claimed"][run]["qua"].clone();
        return json!({"ok":true,"qua":p.save[SAVE]["rewards"]});
    }
    if p.save[SAVE]["rewarded"] == true {
        return json!({"ok":true,"qua":p.save[SAVE]["rewards"]});
    }
    let (tier, rows) = reward_rows(s, &p.id);
    let mut proposed = p.save.clone();
    for row in &rows {
        let id = row["id"].as_str().unwrap();
        let n = row["n"].as_u64().unwrap() as u32;
        if id == "linh_thach" {
            if proposed["stones"]
                .as_i64()
                .unwrap_or(0)
                .checked_add(n as i64)
                .is_none_or(|v| !(0..=9_007_199_254_740_991).contains(&v))
            {
                return fail("Linh Thạch vượt giới hạn an toàn; giữ quyền nhận để thử lại.");
            }
            add_stones(&mut proposed, n as i64);
        } else {
            if !super::super::can_add_item(state, &proposed, id, n) {
                return fail("Túi chưa đủ chỗ nhận thưởng; dọn túi rồi nhận lại.");
            }
            if row["khoa"] == true {
                super::super::public_rules::add_bound(&mut proposed, id, n);
            } else {
                add_bag_item(&mut proposed, id, n);
            }
        }
    }
    let (dg, _) = score(s, &p.id);
    let own = side(s, &p.id).unwrap_or(0);
    let mut packet = match_packet(s, &p.id, now);
    packet["act"] = json!("ketqua");
    packet["runId"] = s["id"].clone();
    packet["resultId"] = json!(format!("{}:result", s["id"].as_str().unwrap()));
    packet["ketQua"] = json!(if s["winner"].as_i64().unwrap_or(-1) < 0 {
        "hoa"
    } else if s["winner"].as_u64() == Some(own as u64) {
        "thang"
    } else {
        "thua"
    });
    packet["bac"] = json!(tier);
    packet["dg"] = json!(dg);
    packet["qua"] = json!(rows);
    packet["lyDo"] = s["reason"].clone();
    packet["ve"] = json!(CLOSE);
    packet["tomTat"] = summary(s, now);
    packet["daNhan"] = json!(true);
    proposed["flags"]["linhThu"]["claimed"][run] = json!({"qua":rows,"result":packet});
    proposed[SAVE]["rewarded"] = json!(true);
    proposed[SAVE]["rewards"] = json!(rows);
    proposed[SAVE]["linhThuResult"] = packet.clone();
    proposed[SAVE]["pendingWarp"] = Value::Null;
    p.save = proposed;
    if p.downed {
        crate::systems::combat::revive_player(p, 1.0);
    }
    p.invuln_until_ms = now + 3000;
    send_to_player(p, &packet);
    json!({"ok":true,"qua":rows})
}
fn finish(room: &mut MapRoom, s: &mut Value, now: i64) {
    if s["done"] != true {
        return;
    }
    if s["finishedAt"].is_null() {
        s["finishedAt"] = json!(now);
        s["closeAt"] = json!(now + CLOSE);
        s["phase"] = json!("done");
    }
    if s["guildPaid"] != true {
        for side in 0..2 {
            if let Some(guild) = s["teams"][side]["guildId"].as_str() {
                guild_credit(
                    room,
                    guild,
                    format!("{}:guild:{side}", s["id"].as_str().unwrap()),
                    if s["winner"].as_i64().unwrap_or(-1) < 0 {
                        5000
                    } else if s["winner"].as_u64() == Some(side as u64) {
                        10000
                    } else {
                        0
                    },
                    None,
                );
                if let Some(credit) = room
                    .social_runtime
                    .get_mut("__combat_sect_credits")
                    .and_then(Value::as_array_mut)
                    .and_then(|v| v.last_mut())
                {
                    credit["linhThu"]["history"] = json!({"luc":now,"viec":"linh_thu","kq":credit["linhThu"]["result"],"dich":s["teams"][1-side]["name"],"diem":s["scores"][side],"diemDich":s["scores"][1-side],"so":credit["stones"]});
                }
            }
        }
        s["guildPaid"] = json!(true);
    }
}
fn admit_save(save: &mut Value, id: &str, s: &Value) {
    let return_to = json!({"mapId":"bat_quai_thach_phan","khu":1,"tx":13,"ty":20});
    let d = side(s, id).unwrap_or(0);
    let rows: Vec<_> = s["roster"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["side"] == d)
        .collect();
    let count = rows.len().max(1);
    let index = rows.iter().position(|m| m["id"] == id).unwrap_or(0);
    let cols = ((count as f64 / 1.6).sqrt().ceil() as usize).clamp(1, 5);
    let lines = count.div_ceil(cols);
    let x = if cols > 1 {
        5.8 + (index % cols) as f64 * 3.6 / (cols - 1) as f64
    } else {
        7.6
    };
    let y = if lines > 1 {
        10.2 + (index / cols) as f64 * 5.6 / (lines - 1) as f64
    } else {
        13.0
    };
    save[SAVE] = json!({"active":true,"rewarded":false,"return":return_to,"pendingWarp":if s["done"]==true{return_to.clone()}else{json!({"mapId":"linh_thu","khu":s["khu"],"tx":if d==1{84.0-x}else{x},"ty":y})}});
    project(save, id, s);
}
fn admit(p: &mut OnlinePlayer, s: &Value) {
    admit_save(&mut p.save, &p.id, s);
    p.fly = 0;
    p.do_sat = false;
    p.invuln_until_ms = s["readyAt"].as_i64().unwrap_or(0) + 3000;
}
fn inner(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let mut r = registry_for(state, room, &room.players[id], now);
    if action == "ghiDanh" {
        if now < r["lich"]["moDangKyLuc"].as_i64().unwrap_or(i64::MAX)
            || now >= r["lich"]["khoaLuc"].as_i64().unwrap_or(0)
            || r["locked"] == true
        {
            return fail(if now < r["lich"]["moDangKyLuc"].as_i64().unwrap_or(0) {
                "Chưa tới giờ ghi danh Linh Thụ."
            } else {
                "Đã khoá sổ kỳ này."
            });
        }
        let p = &room.players[id];
        let guild = match eligibility(state, p, now) {
            Ok(g) => g,
            Err(why) => return fail(why),
        };
        if r["entries"][id].is_object() && r["entries"][id]["cancelled"] != true {
            room.players.get_mut(id).unwrap().save["flags"]["linhThu"]["registration"] =
                json!({"registry":r["id"],"period":r["lich"]["khoaLuc"]});
            return json!({"ok":true});
        }
        let Some(ip) = state
            .connection_metadata
            .get(&p.user_id)
            .map(|m| m.peer_ip.to_string())
        else {
            return fail("Chưa xác minh được địa chỉ kết nối.");
        };
        if r["entries"]
            .as_object()
            .into_iter()
            .flat_map(|o| o.values())
            .filter(|e| e["cancelled"] != true && e["ip"] == ip)
            .count()
            >= 3
        {
            return fail("Mỗi địa chỉ mạng chỉ ghi danh ba nhân vật.");
        }
        let mut t = template(state, &p.save, p.appearance.clone());
        t["hp"] = json!(p.hp_max);
        t["hpMax"] = json!(p.hp_max);
        t["atk"] = json!(p.atk);
        r["entries"][id] = json!({"id":id,"guildId":guild,"name":p.name,"realm":p.save["realm"],"template":t,"strength":p.hp_max+p.atk*10.0,"joinedAt":now,"ip":ip,"cancelled":false});
        // Registration does not lock roaming, but must remain discoverable
        // after a disconnect before another room admits this participant.
        room.players.get_mut(id).unwrap().save["flags"]["linhThu"]["registration"] =
            json!({"registry":r["id"],"period":r["lich"]["khoaLuc"]});
        store(room, &mut r, None);
        return json!({"ok":true,"toast":"Đã ghi danh Linh Thụ cùng tông môn."});
    }
    if action == "huy" {
        if now >= r["lich"]["khoaLuc"].as_i64().unwrap_or(0) || r["locked"] == true {
            return fail("Đã khoá sổ.");
        }
        if !r["entries"][id].is_object() {
            return fail("Chưa ghi danh.");
        }
        r["entries"][id]["cancelled"] = json!(true);
        r["entries"][id]["reason"] = json!("tu_huy");
        store(room, &mut r, None);
        return json!({"ok":true});
    }
    freeze(state, room, &mut r, now);
    let Some(mut s) = find_match(&r, id).cloned() else {
        return fail("Chưa có trận Linh Thụ của đạo hữu.");
    };
    if !managed(&room.players[id]) || room.players[id].save[SAVE]["id"] != s["id"] {
        if room.players[id].save[SAVE]["active"] == true {
            return fail("Đang ở trong một trận khác.");
        }
        if claimed(&room.players[id].save, s["id"].as_str().unwrap_or("")) {
            return json!({"ok":true,"daNhan":true,"qua":room.players[id].save["flags"]["linhThu"]["claimed"][s["id"].as_str().unwrap_or("")]["qua"]});
        }
        admit(room.players.get_mut(id).unwrap(), &s);
    }
    sync(room, &s);
    if action == "hoiSinh" {
        if s["done"] == true {
            return fail("Trận đã kết thúc.");
        }
        let Some(choice) = payload["bia"].as_bool() else {
            return fail("Hãy chọn vị trí hồi sinh Bia hoặc nhà.");
        };
        let i = idx(&s, id).unwrap();
        s["roster"][i]["bia"] = json!(choice);
        room.players.get_mut(id).unwrap().save[SAVE]["chonBia"] = json!(choice);
        store(room, &mut r, Some(&mut s));
        return json!({"ok":true,"bia":choice});
    }
    if action == "roi" {
        if s["done"] != true {
            return fail("Trận chưa xong, chưa rời được.");
        }
        let out = settle_player(state, room.players.get_mut(id).unwrap(), &s, now);
        if out["ok"] != true {
            return out;
        }
        let p = room.players.get_mut(id).unwrap();
        p.save[SAVE]["active"] = json!(false);
        p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
        store(room, &mut r, Some(&mut s));
        return out;
    }
    if matches!(action, "vao" | "nhan" | "nhanThuong") {
        if s["done"] == true {
            let out = settle_player(state, room.players.get_mut(id).unwrap(), &s, now);
            finish(room, &mut s, now);
            store(room, &mut r, Some(&mut s));
            return out;
        }
        store(room, &mut r, Some(&mut s));
        return json!({"ok":true});
    }
    fail("Không có thao tác Linh Thụ này.")
}
fn send_state(state: &AppState, room: &MapRoom, id: &str, now: i64, resume: bool) {
    let p = &room.players[id];
    send_to_player(p, &status(state, room, p, now));
    if !managed(p) || p.save[SAVE]["active"] != true {
        return;
    }
    let s = &p.save[SAVE];
    if resume {
        send_to_player(p, &match_packet(s, id, now));
        if let Some(result) = p.save[SAVE].get("linhThuResult").filter(|r| r.is_object()) {
            send_to_player(p, result);
        }
    }
    send_to_player(p, &battle::status(state, s, id, now));
    send_to_player(
        p,
        &json!({"op":"linhthu","act":"bang","nativeLinhThu":true,"serverNow":now,"ds":s["roster"].as_array().into_iter().flatten().map(|m|{let(dg,_)=score(s,m["id"].as_str().unwrap_or(""));json!({"id":m["id"],"than":if m["clone"]==true{m["owner"].clone()}else{Value::Null},"ten":m["name"],"doi":m["side"],"pt":m["clone"]==true,"ha":m["stats"]["ha"],"chet":m["stats"]["chet"],"tro":m["stats"]["tro"],"dg":dg,"song":m["alive"]==true,"roi":m["abandoned"]==true})}).collect::<Vec<_>>()}),
    );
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
    if kind != "linhthu"
        || payload["training"] == true
        || room.players.get(id).is_some_and(|p| {
            p.save[SAVE]["kind"] == "linhthu" && p.save[SAVE]["active"] == true && !managed(p)
        })
    {
        return None;
    }
    if matches!(action, "xem" | "bang" | "bxh") {
        send_state(state, room, id, now, true);
        return Some(json!({"ok":true,"st":status(state,room,&room.players[id],now)}));
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return Some(fail("Đang lưu trận trước."));
    }
    let receipt = match pvp::command_receipt(state, &room.players[id], kind, action, payload) {
        Ok(r) => r,
        Err(v) => return Some(v),
    };
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    let mut out = inner(state, &mut draft.room, id, action, payload, now);
    if out["ok"] != true {
        return Some(out);
    }
    out["st"] = status(state, &draft.room, &draft.room.players[id], now);
    if let Some(receipt) = receipt {
        pvp::remember_command(draft.room.players.get_mut(id).unwrap(), receipt, &out);
    }
    send_state(state, &draft.room, id, now, true);
    push_player_state(
        draft.room.players.get_mut(id).unwrap(),
        "linhthu.command",
        None,
    );
    if !draft.publish(state, room, "linhthu.command") {
        return Some(fail("Chưa xác nhận lưu trữ; hãy thử lại."));
    }
    Some(out)
}
pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    if room.players.is_empty() || !crate::systems::combat::flush_pending_combat(state, room) {
        return;
    }
    let current = fresh_registry(now);
    let mut keys = std::collections::BTreeSet::new();
    if state
        .runtime_document(current["id"].as_str().unwrap())
        .is_some()
    {
        keys.insert(current["id"].as_str().unwrap().to_owned());
    }
    for p in room
        .players
        .values()
        .filter(|p| managed(p) && p.save[SAVE]["active"] == true)
    {
        if let Some(key) = p.save[SAVE]["registry"].as_str() {
            keys.insert(key.to_owned());
        }
    }
    for key in keys {
        let Some(mut r) = load_registry(state, room, &key) else {
            continue;
        };
        let mut draft = crate::systems::combat::CombatDraft::new(room);
        let before = r.clone();
        freeze(state, &mut draft.room, &mut r, now);
        let ids: Vec<_> = draft.room.players.keys().cloned().collect();
        let mut matches = std::collections::BTreeSet::new();
        for id in &ids {
            if let Some(s) = find_match(&r, id).cloned() {
                let p = &draft.room.players[id];
                if !managed(p) || p.save[SAVE]["id"] != s["id"] {
                    if p.save[SAVE]["active"] == true
                        || claimed(&p.save, s["id"].as_str().unwrap_or(""))
                    {
                        continue;
                    }
                    admit(draft.room.players.get_mut(id).unwrap(), &s);
                    send_state(state, &draft.room, id, now, true);
                }
                if draft.room.players[id].save[SAVE]["active"] == true {
                    matches.insert(s["id"].as_str().unwrap().to_owned());
                }
            }
        }
        for id in matches {
            let mut s = r["matches"][&id].clone();
            sync(&mut draft.room, &s);
            let in_room = draft.room.map_id == "linh_thu"
                && draft.room.khu as u64 == s["khu"].as_u64().unwrap_or(0);
            if in_room && s["done"] != true {
                if now >= s["readyAt"].as_i64().unwrap_or(0) && s["phase"] == "prepare" {
                    s["phase"] = json!("battle");
                    broadcast_room(
                        &draft.room,
                        &json!({"op":"linhthu","act":"khoi","serverNow":now}),
                    );
                }
                battle::tick(state, &mut draft.room, &mut s, now);
            }
            if now >= s["end"].as_i64().unwrap_or(i64::MAX) && s["done"] != true {
                s["done"] = json!(true);
                let a = s["scores"][0].as_f64().unwrap_or(0.0);
                let b = s["scores"][1].as_f64().unwrap_or(0.0);
                s["winner"] = json!(if a > b {
                    0
                } else if b > a {
                    1
                } else {
                    -1
                });
                s["reason"] = json!("het_gio");
            }
            finish(&mut draft.room, &mut s, now);
            sync(&mut draft.room, &s);
            if in_room {
                battle::sync_room(state, &mut draft.room, &s);
            }
            for pid in &ids {
                let p = draft.room.players.get_mut(pid).unwrap();
                if p.save[SAVE]["id"] != s["id"] {
                    continue;
                }
                if s["done"] == true && p.save[SAVE]["rewarded"] != true {
                    settle_player(state, p, &s, now);
                }
                if s["done"] == true && now >= s["closeAt"].as_i64().unwrap_or(i64::MAX) {
                    // Keep a full-bag claim pending at home, outside the
                    // closed instance, until the complete reward fits.
                    p.save[SAVE]["active"] = json!(p.save[SAVE]["rewarded"] != true);
                    p.save[SAVE]["pendingWarp"] = p.save[SAVE]["return"].clone();
                }
            }
            store(&mut draft.room, &mut r, Some(&mut s));
        }
        if r != before
            || draft.room.players.iter().any(|(id, p)| {
                room.players
                    .get(id)
                    .is_some_and(|old| !p.same_persisted_save(old))
            })
        {
            if !draft
                .room
                .social_runtime
                .contains_key("__combat_activity_document")
            {
                store(&mut draft.room, &mut r, None);
            }
            for id in &ids {
                send_state(state, &draft.room, id, now, false);
            }
            draft.publish(state, room, "linhthu.tick");
        }
    }
}
pub(super) fn pvp(room: &MapRoom, a: &str, b: &str, now: i64) -> Option<bool> {
    let (a, b) = room.players.get(a).zip(room.players.get(b))?;
    if ![a, b]
        .iter()
        .any(|p| managed(p) && p.save[SAVE]["active"] == true)
    {
        return None;
    }
    let s = &a.save[SAVE];
    Some(
        a.id != b.id
            && managed(a)
            && managed(b)
            && a.save[SAVE]["id"] == b.save[SAVE]["id"]
            && s["done"] != true
            && s["phase"] == "battle"
            && now >= s["readyAt"].as_i64().unwrap_or(i64::MAX)
            && now < s["end"].as_i64().unwrap_or(0)
            && side(s, &a.id) != side(s, &b.id)
            && a.map_id == "linh_thu"
            && b.map_id == "linh_thu"
            && a.khu == b.khu
            && !a.downed
            && !b.downed
            && member(s, &a.id).is_some_and(|m| m["abandoned"] != true)
            && member(s, &b.id).is_some_and(|m| m["abandoned"] != true),
    )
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
                && side(&a.save[SAVE], &a.id) == side(&a.save[SAVE], &b.id)),
    )
}
pub(super) fn record_damage(
    state: &AppState,
    room: &mut MapRoom,
    a: &str,
    b: &str,
    dealt: f64,
    killed: bool,
    now: i64,
) -> bool {
    let Some(seed) = room
        .players
        .get(a)
        .or_else(|| room.players.get(b))
        .filter(|p| managed(p) && p.save[SAVE]["active"] == true)
        .map(|p| p.save[SAVE].clone())
    else {
        return false;
    };
    if room.social_runtime.contains_key("__lt_battle_internal") {
        return true;
    }
    let Some(mut r) = seed["registry"]
        .as_str()
        .and_then(|key| load_registry(state, room, key))
    else {
        return true;
    };
    let mut s = r["matches"][seed["id"].as_str().unwrap_or("")].clone();
    if !native(&s) {
        return true;
    }
    battle::record_damage(room, &mut s, a, b, dealt, killed, now);
    finish(room, &mut s, now);
    store(room, &mut r, Some(&mut s));
    true
}
pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    a: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> Option<bool> {
    if !room
        .players
        .get(a)
        .is_some_and(|p| managed(p) && p.save[SAVE]["active"] == true)
    {
        return None;
    }
    if !room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        let mut draft = crate::systems::combat::CombatDraft::new(room);
        let result = hit(state, &mut draft.room, a, enemy, damage, now);
        if result == Some(true) {
            draft.publish(state, room, "linhthu.hit");
        }
        return result;
    }
    let seed = room.players[a].save[SAVE].clone();
    let Some(mut r) = load_registry(state, room, seed["registry"].as_str().unwrap_or("")) else {
        return Some(true);
    };
    let mut s = r["matches"][seed["id"].as_str().unwrap_or("")].clone();
    if !native(&s) {
        return Some(true);
    }
    if !battle::hit(state, room, &mut s, a, enemy, damage, now) {
        return None;
    }
    finish(room, &mut s, now);
    store(room, &mut r, Some(&mut s));
    battle::sync_room(state, room, &s);
    Some(true)
}
pub(super) fn visible(room: &MapRoom, observer: &str, target: &str, now: i64) -> Option<bool> {
    let p = room.players.get(observer)?;
    if !managed(p) || p.save[SAVE]["active"] != true {
        return None;
    }
    Some(battle::visible(room, &p.save[SAVE], observer, target, now))
}
pub(super) fn incoming(room: &MapRoom, target: &str, damage: f64, now: i64) -> f64 {
    room.players
        .get(target)
        .filter(|p| managed(p) && p.save[SAVE]["active"] == true)
        .map(|p| damage * battle::incoming_multiplier(room, &p.save[SAVE], target, now))
        .unwrap_or(damage)
}
pub(super) fn absorb(p: &mut OnlinePlayer, damage: f64, now: i64) -> f64 {
    if managed(p) && p.save[SAVE]["active"] == true {
        battle::absorb_player_shield(p, damage, now)
    } else {
        damage
    }
}
pub(super) fn enemy_snapshot(room: &MapRoom, e: &EnemyInstance) -> Option<Value> {
    let p = room.players.values().find(|p| {
        managed(p) && p.save[SAVE]["map"] == room.map_id && p.save[SAVE]["khu"] == room.khu
    })?;
    Some(battle::enemy_metadata(&p.save[SAVE], &e.id))
}
pub(super) fn recover_save(state: &AppState, save: &mut Value, id: &str, now: i64) {
    if save[SAVE]["active"] == true && !native(&save[SAVE]) {
        return;
    }
    let mut keys = Vec::new();
    if let Some(key) = save[SAVE]["registry"].as_str() {
        keys.push(key.to_owned());
    }
    if let Some(key) = save["flags"]["linhThu"]["registration"]["registry"].as_str() {
        if !keys.iter().any(|k| k == key) {
            keys.push(key.to_owned());
        }
    }
    for d in 0..=8 {
        let key = registry_key(&calendar(now - d * DAY));
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    for key in keys {
        let Some(r) = state.runtime_document(&key) else {
            continue;
        };
        let Some(s) = find_match(&r, id) else {
            continue;
        };
        let run = s["id"].as_str().unwrap_or("");
        if claimed(save, run) && (save[SAVE]["id"] != s["id"] || save[SAVE]["active"] != true) {
            continue;
        }
        if !native(&save[SAVE])
            || save[SAVE]["id"] != s["id"]
            || (save[SAVE]["active"] != true && !claimed(save, run))
        {
            admit_save(save, id, s);
        } else {
            project(save, id, s);
        }
        if (s["done"] == true && now >= s["closeAt"].as_i64().unwrap_or(0))
            || (s["done"] != true && now >= s["end"].as_i64().unwrap_or(i64::MAX))
        {
            // The next transactional tick settles an expired canonical
            // journal; reconnect must not enter its closed private room.
            save[SAVE]["active"] = json!(save[SAVE]["rewarded"] != true);
            save[SAVE]["pendingWarp"] = save[SAVE]["return"].clone();
        }
        return;
    }
    if native(&save[SAVE]) && save[SAVE]["active"] == true {
        save[SAVE]["active"] = json!(false);
        save[SAVE]["done"] = json!(true);
        save[SAVE]["abandoned"] = json!(true);
        save[SAVE]["reason"] = json!("tho_chet");
        save[SAVE]["pendingWarp"] = if save[SAVE]["return"].is_object() {
            save[SAVE]["return"].clone()
        } else {
            json!({"mapId":"bat_quai_thach_phan","khu":1,"tx":13,"ty":20})
        };
    }
}

#[cfg(test)]
#[path = "social_activity_linh_thu_native_tests.rs"]
mod tests;
