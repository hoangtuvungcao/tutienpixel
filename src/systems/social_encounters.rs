//! Recoverable local encounters. Public maps/rewards are retained; secret
//! spawn/scaling tables are replaced by the published local rule set.
use crate::state::{AppState, EnemyInstance, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, add_exp, add_stones, broadcast_room, push_player_state, send_to_player,
};
use serde_json::{json, Value};

const SAVE: &str = "svActivity";
#[path = "social_hu_thien_raid.rs"]
mod hu_thien;
#[path = "social_activity_pvp.rs"]
mod pvp;
#[path = "social_vet_nut_native.rs"]
mod rift;
#[path = "social_activity_tmc.rs"]
mod tmc;
#[path = "social_activity_lam_lang.rs"]
mod lam_lang;
#[path = "social_activity_lam_lang_native.rs"]
mod lam_lang_native;
#[path = "social_activity_linh_thu_native.rs"]
mod linh_thu_native;
#[path = "social_activity_tam_lo.rs"]
mod tam_lo;
#[path = "social_activity_tam_lo_human.rs"]
mod tam_lo_human;
#[path = "social_activity_yen_lang.rs"]
mod yen_lang;
#[path = "social_activity_huyet_xich.rs"]
mod huyet_xich;

pub(super) fn party_recruitment_error(state:&AppState,p:&OnlinePlayer,dungeon:&str,now:i64)->Option<&'static str>{
    if dungeon=="yen_lang_son" {return yen_lang::entry_error(state,p,now);}
    if dungeon!="rung_mang_xa" {return Some("Không có bí cảnh này.");}
    huyet_xich::entry_error(state,p,now)
}
pub(super) fn huyet_xich_portal(state:&AppState,room:&mut MapRoom,id:&str,dest:&str,now:i64)->Value{huyet_xich::portal(state,room,id,dest,now)}
pub(super) fn party_dungeon_action(state:&AppState,room:&mut MapRoom,id:&str,act:&str,payload:&Value,now:i64)->Value{
    if act=="huyet_status"||room.players.get(id).is_some_and(huyet_xich::managed){huyet_xich::action(state,room,id,act,payload,now)}else{yen_lang::action(state,room,id,act,payload,now)}
}
pub(super) fn start_yen_lang_party(state:&AppState,players:&mut [OnlinePlayer],caller:&str,leader:&str,now:i64)->Value{
    let result=yen_lang::start(state,players,caller,leader,now);
    if result["ok"]==true||result["applied"]==true {for p in players.iter(){if p.id==caller{yen_lang::rules_notice(p);}}}
    result
}

fn human_managed(p: &OnlinePlayer) -> bool {
    rift::managed(p) || pvp::managed(p) || tmc::managed(p) || hu_thien::managed(p) || tam_lo_human::managed(p) || lam_lang_native::managed(p) || linh_thu_native::managed(p)
}

fn project_human_save(save: &mut Value, id: &str, session: &Value) {
    if session["nativeRift"] == true {
        rift::project_save(save, id, session);
        return;
    }
    match session["kind"].as_str() {
        Some("lamlang") if session["nativeLamLang"]==true => lam_lang_native::project_save(save,id,session),
        Some("linhthu") if session["nativeLinhThu"]==true => linh_thu_native::project_save(save,id,session),
        Some("tamlo") => tam_lo_human::project_save(save, id, session),
        Some("tmc") => tmc::project_save(save, id, session),
        Some("huthien") => hu_thien::project_save(save, id, session),
        _ => pvp::project_save(save, id, session),
    }
}

fn project_human(p: &mut OnlinePlayer, session: &Value) {
    project_human_save(&mut p.save, &p.id, session);
}

pub(super) fn activity_allied(a: &OnlinePlayer, b: &OnlinePlayer) -> Option<bool> {
    if let Some(allied) = linh_thu_native::allied(a,b) { return Some(allied); }
    if [a,b].iter().any(|p|lam_lang_native::managed(p)&&p.save[SAVE]["active"]==true){return Some(a.id==b.id||(lam_lang_native::managed(a)&&lam_lang_native::managed(b)&&a.save[SAVE]["id"]==b.save[SAVE]["id"]));}
    if let Some(allied) = tam_lo_human::allied(a,b) { return Some(allied); }
    if [a,b].iter().any(|p|p.save[SAVE]["kind"]=="tamlo"&&p.save[SAVE]["active"]==true) { return Some(false); }
    tmc::activity_allied(a, b)
        .or_else(|| hu_thien::activity_allied(a, b))
        .or_else(|| rift::activity_allied(a, b))
        .or_else(|| pvp::activity_allied(a, b))
}

pub(super) fn activity_pvp(room: &MapRoom, attacker: &str, target: &str, now: i64) -> Option<bool> {
    if let Some(allowed) = linh_thu_native::pvp(room,attacker,target,now) { return Some(allowed); }
    if [attacker,target].iter().filter_map(|id|room.players.get(*id)).any(|p|lam_lang_native::managed(p)&&p.save[SAVE]["active"]==true){return Some(false);}
    if let Some(allowed) = tam_lo_human::pvp(room,attacker,target,now) { return Some(allowed); }
    if [attacker,target].iter().filter_map(|id|room.players.get(*id)).any(|p|p.save[SAVE]["kind"]=="tamlo"&&p.save[SAVE]["active"]==true) { return Some(false); }
    tmc::activity_pvp(room, attacker, target, now)
        .or_else(|| hu_thien::activity_pvp(room, attacker, target, now))
        .or_else(|| rift::activity_pvp(room, attacker, target, now))
        .or_else(|| pvp::activity_pvp(room, attacker, target, now))
}

pub(super) fn tam_lo_outgoing(p:&OnlinePlayer,damage:f64,now:i64)->f64 { tam_lo_human::outgoing(p,damage,now) }
pub(super) fn tam_lo_incoming(p:&OnlinePlayer,damage:f64,now:i64)->f64 { tam_lo_human::incoming(p,damage,now) }
pub(super) fn tam_lo_movement(p:&OnlinePlayer,now:i64)->f64 { tam_lo_human::movement(p,now) }
pub(super) fn tam_lo_actions_blocked(p:&OnlinePlayer,now:i64)->bool { tam_lo_human::actions_blocked(p,now) }
pub(super) fn lam_lang_exp_multiplier(state:&AppState,p:&OnlinePlayer,now:i64)->f64{lam_lang_native::exp_multiplier(state,p,now)}
pub(super) fn lam_lang_loot_multiplier(state:&AppState,p:&OnlinePlayer,now:i64)->f64{lam_lang_native::loot_multiplier(state,p,now)}
pub(super) fn linh_thu_incoming(room:&MapRoom,target:&str,damage:f64,now:i64)->f64{linh_thu_native::incoming(room,target,damage,now)}
pub(super) fn linh_thu_absorb(p:&mut OnlinePlayer,damage:f64,now:i64)->f64{linh_thu_native::absorb(p,damage,now)}
pub(super) fn linh_thu_record_damage(state:&AppState,room:&mut MapRoom,a:&str,b:&str,dealt:f64,killed:bool,now:i64)->bool{linh_thu_native::record_damage(state,room,a,b,dealt,killed,now)}
pub(super) fn activity_enemy_snapshot(room:&MapRoom,enemy:&EnemyInstance,now:i64)->Value {
    let mut out=crate::systems::social_competitions::territory_enemy_snapshot(room,enemy,now);
    if let Some(metadata)=tam_lo_human::enemy_snapshot(room,enemy) { if let (Some(out),Some(metadata))=(out.as_object_mut(),metadata.as_object()){out.extend(metadata.clone());} }
    if let Some(metadata)=lam_lang_native::enemy_snapshot(room,enemy) { if let (Some(out),Some(metadata))=(out.as_object_mut(),metadata.as_object()){out.extend(metadata.clone());} }
    if let Some(metadata)=linh_thu_native::enemy_snapshot(room,enemy) { if let (Some(out),Some(metadata))=(out.as_object_mut(),metadata.as_object()){out.extend(metadata.clone());} }
    out
}

pub(super) fn record_activity_damage(
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    dealt: f64,
    killed: bool,
    now: i64,
) {
    // Native Linh Thu uses the state-aware combat hook to load its canonical
    // period journal. Internal environmental hits are recorded by its battle.
    if room.players.get(attacker).is_some_and(linh_thu_native::managed) { return; }
    if room.players.get(attacker).is_some_and(tam_lo_human::managed) {
        tam_lo_human::record_damage(room,attacker,target,dealt,killed,now);
    } else if room.players.get(attacker).is_some_and(tmc::managed) {
        tmc::record_activity_damage(room, attacker, target, dealt, killed, now);
    } else if room.players.get(attacker).is_some_and(hu_thien::managed) {
        hu_thien::record_activity_damage(room, attacker, target, dealt, killed, now);
    } else if room.players.get(attacker).is_some_and(rift::managed) {
        rift::record_activity_damage(room, attacker, target, dealt, killed, now);
    } else {
        pvp::record_activity_damage(room, attacker, target, dealt, killed, now);
    }
}

pub(super) fn map_definition(map: &str) -> Option<Value> {
    rift::map_definition(map).or_else(||tmc::schedule::map_definition(map))
}

pub(super) async fn tick_tmc_calendar(state:&std::sync::Arc<AppState>,now:i64){tmc::schedule::tick_global(state,now).await;}

pub(super) fn recover_save(state: &AppState, save: &mut Value, id: &str, now: i64) {
    tmc::schedule::recover_save(state,save,id,now);
    tam_lo_human::recover_save(state,save,id,now);
    lam_lang_native::recover_save(state,save,id,now);
    linh_thu_native::recover_save(state,save,id,now);
    rift::recover_save(state, save, id, now);
    hu_thien::recover_save(state, save, id, now);
    // Party members can disconnect while another member advances a map.
    // Recover shared progress from durable receipts before map admission;
    // retain personal harvest, chest ownership and travel acknowledgement.
    if (save[SAVE]["nativeYenLang"]==true||save[SAVE]["nativeHuyetXich"]==true)&&save[SAVE]["active"]==true {
        let session=shared_from_save(state,&save[SAVE]);
        if session["members"].as_array().into_iter().flatten().any(|m|m["id"]==id) {
            let changed_map=save[SAVE]["map"]!=session["map"];
            for key in SHARED{save[SAVE][*key]=session[*key].clone();}
            if session["nativeYenLang"]==true {
                save[SAVE]["ylRewardOwner"]=json!(id);
                if session["won"]==true&&save[SAVE]["ylChestEligible"].is_null(){save[SAVE]["ylChestEligible"]=json!(session["ylChestMembers"].as_array().into_iter().flatten().any(|m|m==id));}
            }
            if changed_map {
                let mut dest=warp(state,session["map"].as_str().unwrap_or("mieu_hoang"),session["khu"].as_u64().unwrap_or(1)as u32);
                if session["nativeHuyetXich"]==true&&session["hxPortalSpawn"].is_object(){dest["tx"]=session["hxPortalSpawn"]["tx"].clone();dest["ty"]=session["hxPortalSpawn"]["ty"].clone();}
                save[SAVE]["pendingWarp"]=dest;
            }
        }
    }
}

pub(super) fn visible(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &OnlinePlayer,
    now: i64,
) -> Option<bool> {
    linh_thu_native::visible(room,observer,&target.id,now).or_else(||tam_lo_human::visible(room, observer, target)).or_else(||hu_thien::visible(state, room, observer, target, now))
        .or_else(|| rift::visible(state, room, observer, target, now))
}

pub(super) fn enemy_visible(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &EnemyInstance,
    now: i64,
) -> Option<bool> {
    linh_thu_native::visible(room,observer,&target.id,now).or_else(||tam_lo_human::enemy_visible(room, observer, target)).or_else(||hu_thien::enemy_visible(state, room, observer, target, now))
        .or_else(|| rift::enemy_visible(state, room, observer, target, now))
}

pub(super) fn terrain_overrides(
    save: &Value,
    map: &str,
    now: i64,
) -> Option<Vec<(usize, usize, bool)>> {
    rift::terrain_overrides(save, map, now)
}

pub(super) fn movement_allowed(save: &Value, map: &str, x: f64, y: f64, now: i64) -> Option<bool> {
    rift::movement_allowed(save, map, x, y, now)
        .or_else(|| hu_thien::movement_allowed(save, map, x, y, now))
}

fn retain_before_replace(state: &AppState, room: &mut MapRoom, player: &str) -> Value {
    if room.players.get(player).is_some_and(rift::managed) {
        if room
            .social_runtime
            .contains_key(crate::systems::combat::COMBAT_STAGED)
            || !crate::systems::combat::flush_pending_combat(state, room)
        {
            return fail("Đang đồng bộ phần thưởng Vết Nứt của trận trước.");
        }
        // The owner may be online in another map when the boss dies. Preserve
        // its canonical inbox before a new activity replaces the event pointer.
        let mut draft = crate::systems::combat::CombatDraft::new(room);
        let p = draft.room.players.get_mut(player).unwrap();
        rift::recover_save(state, &mut p.save, player, 0);
        if p.save != room.players[player].save {
            let session = &p.save[SAVE];
            draft.room.social_runtime.insert(
                "__combat_activity_revision_guard".into(),
                json!({"id":session["id"],"revision":session["revision"]}),
            );
            if !draft.publish(state, room, "vetnut.retain_rewards") {
                return fail("Chưa lưu được phần thưởng Vết Nứt của trận trước.");
            }
        }
    }
    let session = shared_from(state, &room.players[player]);
    if !tmc::guild_credits_paid(state, &session) {
        if !crate::systems::combat::flush_pending_combat(state, room) {
            return fail("Đang đồng bộ phần thưởng tông môn của trận trước.");
        }
        let mut draft = crate::systems::combat::CombatDraft::new(room);
        tmc::stage_guild_credits(&mut draft.room, &session);
        if !draft.publish(state, room, "tmc.retain_rewards") {
            return fail("Chưa lưu được phần thưởng tông môn của trận trước.");
        }
    }
    pvp::retain_final_roster(state, room, player)
}
const SHARED: &[&str] = &[
    "id",
    "kind",
    "map",
    "khu",
    "start",
    "end",
    "stage",
    "stageName",
    "members",
    "mobs",
    "objectives",
    "progress",
    "done",
    "won",
    "revision",
    "roundAt",
    "menh",
    "radius",
    "center",
    "training",
    "defeated",
    "questBossKilled",
    "readyAt",
    "rankingDamage",
    "lamLangDowns",
    "lamLangRescued",
    "lamLangPillars",
    "tamLoKills",
    "nativeYenLang", "ylBossAt", "ylBossWarning", "ylSupAt", "ylNextCommand", "ylCommandSeq", "ylCommand", "ylEffects", "ylEffectSeq", "ylAmPha", "ylNextMa", "ylMaSeq", "ylHazard", "ylChestMembers", "ylNextCorpse", "ylCorpseSeq", "ylLayout",
    "nativeHuyetXich", "hxCleared", "hxHarvested", "hxCollapseAt", "hxStages", "hxPortalSpawn",
];

#[derive(Clone, Copy)]
struct Spec {
    kind: &'static str,
    name: &'static str,
    map: &'static str,
    realm: &'static str,
    minutes: i64,
    daily: u64,
    fee: i64,
    stages: u64,
    group: bool,
}
const SPECS: &[Spec] = &[
    Spec {
        kind: "tamkiep",
        name: "Tâm Kiếp Phá Quan",
        map: "tam_canh",
        realm: "truc_co_1",
        minutes: 10,
        daily: u64::MAX,
        fee: 0,
        stages: 1,
        group: false,
    },
    Spec {
        kind: "huyetsac",
        name: "Huyết Sắc Cấm Địa",
        map: "rung_mang_xa",
        realm: "luyen_khi_7",
        minutes: 30,
        daily: 3,
        fee: 100,
        stages: 3,
        group: false,
    },
    Spec {
        kind: "chientruong",
        name: "Vạn Hoang Chiến Trường",
        map: "chien_truong",
        realm: "luyen_khi_7",
        minutes: 14,
        daily: 2,
        fee: 0,
        stages: 6,
        group: false,
    },
    Spec {
        kind: "tamlo",
        name: "Tam Lộ Tranh Phong",
        map: "tam_lo",
        realm: "luyen_khi_7",
        minutes: 25,
        daily: 2,
        fee: 0,
        stages: 3,
        group: false,
    },
    Spec {
        kind: "tmc",
        name: "Tông Môn Chiến",
        map: "san_dau_vip",
        realm: "luyen_khi_7",
        minutes: 8,
        daily: 1,
        fee: 0,
        stages: 3,
        group: true,
    },
    Spec {
        kind: "linhthu",
        name: "Tranh Đoạt Linh Thụ",
        map: "linh_thu",
        realm: "luyen_khi_7",
        minutes: 15,
        daily: 1,
        fee: 0,
        stages: 1,
        group: true,
    },
    Spec {
        kind: "lamlang",
        name: "Bí Cảnh Lãm Làng",
        map: "lam_lang",
        realm: "luyen_khi_7",
        minutes: 15,
        daily: 1,
        fee: 0,
        stages: 3,
        group: true,
    },
    Spec {
        kind: "huthien",
        name: "Sỹ Sách Điện",
        map: "hu_thien_1",
        realm: "luyen_khi_7",
        minutes: 30,
        daily: 1,
        fee: 0,
        stages: 4,
        group: true,
    },
    Spec {
        kind: "vetnut",
        name: "Vết Nứt Không Gian",
        map: "long_uyen",
        realm: "luyen_khi_13",
        minutes: 20,
        daily: 1,
        fee: 0,
        stages: 5,
        group: false,
    },
    Spec {
        kind: "daiphu",
        name: "Đại Phú Thử Kiếm",
        map: "san_dau_vip",
        realm: "luyen_khi_7",
        minutes: 3,
        daily: 3,
        fee: 100,
        stages: 1,
        group: false,
    },
    Spec {
        kind: "yenlang",
        name: "Yên Lãng Sơn",
        map: "yen_lang_son",
        realm: "luyen_khi_7",
        minutes: 12,
        daily: 3,
        fee: 0,
        stages: 3,
        group: false,
    },
];
fn spec(kind: &str) -> Option<Spec> {
    SPECS.iter().find(|s| s.kind == kind).copied()
}
fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}
fn day(now: i64) -> i64 {
    (now + 25_200_000).div_euclid(86_400_000)
}
fn sect_id(state: &AppState, p: &OnlinePlayer) -> Option<String> {
    state
        .sects
        .iter()
        .find(|s| s.chu_id == p.id || s.thanh_vien.iter().any(|m| m["id"] == p.id))
        .map(|s| s.id.clone())
}
fn usage(p: &OnlinePlayer, kind: &str, now: i64) -> u64 {
    let used = &p.save["flags"]["activity_daily"][kind];
    if used["day"].as_i64() == Some(day(now)) {
        used["n"].as_u64().unwrap_or(0)
    } else {
        0
    }
}
fn allowed(state: &AppState, p: &OnlinePlayer, s: Spec, now: i64) -> Result<(), &'static str> {
    if p.downed || p.hp <= 0.0 || !p.hp.is_finite() {
        return Err("Đang trọng thương.");
    }
    if super::activity_active(p)
        || crate::systems::tournament::active(p)
        || crate::systems::social_competitions::ladder_active(p)
        || crate::systems::social_competitions::has_convoy(p)
    {
        return Err("Hãy kết thúc hoạt động hiện tại trước.");
    }
    if !crate::systems::inventory::realm_at_least(p.save["realm"].as_str().unwrap_or(""), s.realm) {
        return Err("Chưa đủ cảnh giới để vào hoạt động.");
    }
    if usage(p, s.kind, now) >= s.daily {
        return Err("Đã dùng hết lượt hoạt động hôm nay.");
    }
    if p.save["stones"].as_i64().unwrap_or(0) < s.fee {
        return Err("Không đủ Linh Thạch vào cửa.");
    }
    if s.group && sect_id(state, p).is_none() {
        return Err("Hoạt động này cần đồng môn trong tông.");
    }
    if s.kind == "huthien" {
        let rules = &state.world_data["HuThien"];
        let guild = sect_id(state, p).ok_or("Chưa ở trong tông.")?;
        let sect = state.sects.get(&guild).ok_or("Chưa ở trong tông.")?;
        let age = |at: Option<i64>, minimum: &str| {
            at.is_some_and(|at| {
                at >= 0
                    && now.saturating_sub(at)
                        >= rules[minimum]
                            .as_i64()
                            .filter(|v| *v >= 0)
                            .unwrap_or(i64::MAX)
            })
        };
        if !age(sect.co["taoLuc"].as_i64(), "TUOI_TONG_MS") {
            return Err("Tông chưa đủ tuổi tham dự Sỹ Sách Điện.");
        }
        if !age(
            sect.thanh_vien
                .iter()
                .find(|member| member["id"] == p.id)
                .and_then(|member| member["vaoLuc"].as_i64()),
            "TUOI_THANH_VIEN_MS",
        ) {
            return Err("Đạo hữu gia nhập tông chưa đủ thời gian tham dự Sỹ Sách Điện.");
        }
    }
    if p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now {
        return Err("Đang bị giam.");
    }
    if s.kind == "vetnut" && crate::systems::combat::bag_item_count(&p.save, "hu_khong_lenh") == 0 {
        return Err("Cần một Hư Không Lệnh; mua tại quầy Vết Nứt.");
    }
    if s.kind == "tamkiep" {
        crate::systems::cultivation::hau_ky::ready(state, p, now, false)
            .map_err(|_| "Chưa đủ nhiệm vụ, tu vi, vật phẩm hoặc thời gian chờ để vào Tâm Kiếp.")?;
    }
    Ok(())
}
fn warp(state: &AppState, map: &str, khu: u32) -> Value {
    let def = state.find_map_def(map).unwrap_or(Value::Null);
    json!({"mapId":map,"khu":khu,"tx":def["spawn"]["tx"].as_f64().unwrap_or(8.0),"ty":def["spawn"]["ty"].as_f64().unwrap_or(8.0)})
}
fn stage_map(s: Spec, stage: u64) -> &'static str {
    match (s.kind, stage) {
        ("huyetsac", 2) => "mach_dat_dong",
        ("huyetsac", 3) => "dam_lay_boss",
        ("huthien", 2) => "hu_thien_2",
        ("huthien", 3) => "hu_thien_3",
        ("huthien", 4) => "hu_thien_4",
        _ => s.map,
    }
}
fn stage_name(kind: &str, stage: u64) -> String {
    match (kind, stage) {
        ("huyetsac", 1) => "Rừng Mãng Xà",
        ("huyetsac", 2) => "Mạch Đất Động",
        ("huyetsac", _) => "Đầm Lầy · Huyết Sắc Thú Vương",
        ("lamlang", 1) => "Cứu phàm dân khỏi ba lồng phong ấn",
        ("lamlang", 2) => "Phá hai Tà Mạch Trụ",
        ("lamlang", _) => "Quyết chiến Tà Soái Hoàng Cửu Bảo",
        ("huthien", 1) => "Thu ba Ngọc Phù từ Thủ Vệ",
        ("huthien", 2) => "Phá trụ Băng và trụ Hoả",
        ("huthien", 3) => "Hạ Hư Ảnh Nội Điện",
        ("huthien", _) => "Mở bảo đỉnh Mật Thất",
        ("tamlo", 1) => "Ba đường · hạ chín Vệ Binh",
        ("tamlo", 2) => "Phá ba trụ phòng thủ",
        ("tamlo", _) => "Phá nhà chính",
        ("linhthu", _) => "Giữ Linh Thụ · đủ 600 điểm",
        ("daiphu", _) => "Hạ hộ vệ thử kiếm",
        ("yenlang", 1) => "Phá vòng vây Yên Lãng",
        ("yenlang", 2) => "Hạ Tộc Trưởng",
        ("yenlang", _) => "Quyết chiến Hắc Tiên",
        ("tmc", _) => "Tông Môn Chiến · ba hiệp",
        ("vetnut", _) => "Vết Nứt · phong ấn Thú Vương",
        ("tamkiep", _) => "Tâm Cảnh · hạ bóng Tâm Ma để phá quan",
        _ => "Vạn Hoang · sống sót qua vòng bo",
    }
    .to_string()
        + &format!(" ({stage})")
}
fn point(x: f64, y: f64) -> Value {
    json!({"x":x*32.0+16.0,"y":y*32.0+16.0})
}

fn create_stage(state: &AppState, session: &mut Value, stage: u64) {
    let s = spec(session["kind"].as_str().unwrap_or("")).unwrap();
    let map = stage_map(s, stage);
    session["stage"] = json!(stage);
    session["map"] = json!(map);
    session["stageName"] = json!(stage_name(s.kind, stage));
    let power = session["power"]
        .as_f64()
        .unwrap_or(40.0)
        .max(if s.kind == "tamkiep" { 1.0 } else { 10.0 });
    let vitality = session["vitality"]
        .as_f64()
        .unwrap_or(200.0)
        .max(if s.kind == "tamkiep" { 1.0 } else { 100.0 });
    let count = session["members"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(1)
        .max(1) as f64;
    let mut units: Vec<(String, f64, f64, bool, bool)> = Vec::new();
    let mut nodes = Vec::new();
    match s.kind {
        "tamkiep" => units.push(("lam_lang_ta_tu".into(), 16.0, 8.0, true, false)),
        "huyetsac"=>{
            if let Some(def)=state.find_map_def(map){
                for e in def["enemies"].as_array().into_iter().flatten(){
                    let kind=e["type"].as_str().unwrap_or("son_tac");
                    let boss=state.world_data["ENEMY_DEFS"][kind]["isBoss"]==true;
                    units.push((kind.into(),e["tx"].as_f64().unwrap_or(20.0),e["ty"].as_f64().unwrap_or(14.0),boss,false));
                }
            }
        }
        "lamlang"=> match stage {
            1=>for (i,(x,y)) in [(47.0,17.0),(50.0,25.0),(46.0,33.0)].into_iter().enumerate(){
                nodes.push(json!({"id":format!("ll_lao_{}",i+1),"name":"Lồng Phong Ấn","x":x*32.0+16.0,"y":y*32.0+16.0,"done":false,"channel":2000}));
                units.push(("lam_lang_ta_tu".into(),x-2.0,y,true,false));
                units.push(("lam_lang_ta_ve".into(),x,y+2.0,false,false));
            },
            2=>for x in [21.0,34.0]{units.push(("tm_tru".into(),x,10.0,true,true));},
            _=>units.push(("hoang_cuu_bao".into(),28.0,7.0,true,false)),
        },
        "huthien"=>match stage{
            1=>for i in 0..6{units.push(("htd_thu_ve".into(),18.0+(i%3) as f64*10.0,12.0+(i/3)as f64*12.0,i%2==0,false));},
            2=>{units.push(("htd_tru_bang".into(),15.0,18.0,true,true));units.push(("htd_tru_hoa".into(),37.0,18.0,true,true));},
            3=>units.push(("htd_hu_anh".into(),28.0,19.0,true,false)),
            _=>nodes.push(json!({"id":"mat_that","name":"Bảo Đỉnh Mật Thất","x":528,"y":336,"done":false,"channel":3000})),
        },
        "tamlo"=>match stage{
            1=>for (x,y) in [(24.0,78.0),(52.0,58.0),(78.0,28.0)]{for i in 0..3{units.push(("tl_linh_can".into(),x+i as f64*2.0,y,false,false));}},
            2=>for(x,y)in [(24.0,34.0),(56.0,56.0),(78.0,84.0)]{units.push(("tl_tru".into(),x,y,true,true));},
            _=>units.push(("tl_nha".into(),103.0,8.0,true,true)),
        },
        "chientruong"=>{
            let radius=(1100.0-stage as f64*140.0).max(160.0);
            session["radius"]=json!(radius);session["center"]=point(64.0,64.0);
            for i in 0..(if stage<6{3}else{1}) {let a=i as f64*2.1;units.push((if stage==6{"hoang_cuu_bao"}else{"lam_lang_ta_tu"}.into(),64.0+a.cos()*radius/48.0,64.0+a.sin()*radius/48.0,stage==6,false));}
            if stage<6{let mut node=point(64.0,64.0+stage as f64);node["id"]=json!(format!("chest_{stage}"));node["name"]=json!("Rương Vạn Hoang · hồi 25% Khí Huyết");node["done"]=json!(false);node["channel"]=json!(2000);nodes.push(node);}
            // Ten public-count herbs per unsplit local event: two optional,
            // server-placed nodes during each of the first five rounds.
            if stage<6 { for i in 0..2 { let mut node=point(61.0+i as f64*6.0,63.0+stage as f64);node["id"]=json!(format!("huyet_lan_{stage}_{i}"));node["name"]=json!("Vạn Hoang Huyết Lan · giữ yên 2 giây");node["done"]=json!(false);node["channel"]=json!(2000);node["optional"]=json!(true);node["item"]=json!("van_hoang_huyet_lan");nodes.push(node); } }
        }
        "linhthu"=>{
            for(x,y)in [(36.0,13.0),(48.0,13.0),(42.0,7.0)]{units.push(("lam_lang_ta_tu".into(),x,y,false,false));}
            for(i,(x,y))in[(42.0,7.5),(37.237,15.75),(46.763,15.75)].into_iter().enumerate(){let mut n=point(x,y);n["id"]=json!(format!("phien_{i}"));n["name"]=json!("Giữ ấn Linh Thụ");n["done"]=json!(false);n["channel"]=json!(8000);nodes.push(n);}
            session["center"]=point(42.0,13.0);
        }
        "tmc"=>for i in 0..count as usize{units.push(("lam_lang_ta_tu".into(),15.0+i as f64*3.0,13.0,true,false));},
        "vetnut"=>{let bosses=["linh_ho_tran_son","than_thu_xich_long","hoang_cuu_bao","yl_toc_truong","u_minh_cu_mang"];units.push((bosses[(stage-1)as usize%5].into(),27.0,14.0,true,false));if stage==5 {let mut node=point(27.0,11.0);node["id"]=json!("hom_hu_khong");node["name"]=json!("Hòm Hư Không · Toái Không Linh Chi");node["done"]=json!(false);node["channel"]=json!(2000);node["item"]=json!("toai_khong_linh_chi");node["requiresClear"]=json!(true);nodes.push(node);}},
        "daiphu"=>units.push(("lam_lang_ta_ve".into(),20.0,11.0,true,false)),
        "yenlang"=>match stage {1=>for i in 0..6{units.push(("lam_lang_ta_tu".into(),12.0+i as f64*3.0,45.0,false,false));},2=>units.push(("yl_toc_truong".into(),20.0,24.0,true,false)),_=>units.push(("yl_hac_tien".into(),20.0,10.0,true,false))},
        _=>{}
    }
    let mobs:Vec<_>=units.into_iter().enumerate().map(|(i,(kind,x,y,boss,stationary))|{
        let hp=if s.kind=="tamkiep" {(vitality*crate::systems::cultivation::hau_ky::SHADOW_STRENGTH).ceil()}else{(power * (if stationary{24.0}else if boss{14.0}else{4.0}) * (1.0+(stage-1)as f64*0.15)).ceil()};
        json!({"id":format!("act:{}:{stage}:{i}",session["id"].as_str().unwrap()),"kind":kind,"x":x*32.0+16.0,"y":y*32.0+16.0,"hp":hp,"max":hp,
            "atk":if s.kind=="tamkiep" {power*crate::systems::cultivation::hau_ky::SHADOW_STRENGTH}else{vitality*(if boss{0.08}else{0.035})/count.sqrt()},"boss":boss,"static":stationary,"dead":false})
    }).collect();
    session["mobs"] = json!(mobs);
    session["objectives"] = json!(nodes);
    if s.kind == "tmc" {
        session["roundAt"] =
            json!(session["clock"].as_i64().unwrap_or_else(AppState::now_ms) + 90_000);
    }
}

/// Players are clones from a locked source room. No packet or world object is
/// published until the complete roster's admission has been committed.
pub(super) fn start(
    state: &AppState,
    room: &mut MapRoom,
    players: &mut [OnlinePlayer],
    kind: &str,
    now: i64,
) -> Value {
    start_with_phu(state, room, players, kind, now, false, false)
}

pub(super) fn start_party_huyet_xich(state:&AppState,room:&mut MapRoom,players:&mut [OnlinePlayer],now:i64)->Value{
    if !(1..=6).contains(&players.len()){return fail("Huyết Xích cần 1–6 người.");}
    if !players.first().is_some_and(|p|p.map_id=="mieu_hoang"&&super::public_rules::near_npc(state,p,"nu_tu_mieu_hoang")){return fail("Đội trưởng phải đứng cạnh nữ tu Miếu Hoang.");}
    for p in players.iter(){if p.map_id!="mieu_hoang"{return fail("Cả tổ đội cần tập hợp tại Miếu Hoang.");}if let Some(why)=huyet_xich::entry_error(state,p,now){return fail(why);}}
    let result=start_with_phu(state,room,players,"huyetsac",now,false,true);
    if result["ok"]==true||result["applied"]==true{for p in players.iter(){huyet_xich::notice(p);huyet_xich::send_state(p,now);}}
    result
}

fn start_with_phu(
    state: &AppState,
    room: &mut MapRoom,
    players: &mut [OnlinePlayer],
    kind: &str,
    now: i64,
    phu: bool,
    native_huyet: bool,
) -> Value {
    if kind == "yenlang" { return fail("Đội trưởng đăng ký Yên Lãng Sơn tại nữ tu Miếu Hoang bằng tổ đội 2–6 người."); }
    let Some(s) = spec(kind) else {
        return fail("Không có hoạt động này.");
    };
    if players.is_empty() {
        return fail("Không có người tham dự.");
    }
    for p in players.iter() {
        let mut admission=s;if native_huyet{admission.daily=u64::MAX;}
        if let Err(why) = allowed(state, p, admission, now) {
            return fail(why);
        }
        if kind == "tamkiep" {
            if let Err(why) = crate::systems::cultivation::hau_ky::ready(state, p, now, phu) {
                return fail(&why);
            }
        }
    }
    if s.group {
        let Some(guild) = sect_id(state, &players[0]) else {
            return fail("Chưa ở trong tông.");
        };
        if players.len() < 3
            || players
                .iter()
                .any(|p| sect_id(state, p).as_ref() != Some(&guild))
        {
            return fail("Cần ít nhất ba đồng môn đủ điều kiện trong cùng khu.");
        }
    }
    // Preserve human-activity receipts before replacing their last pointer,
    // including native phases such as KET and an expired stale projection.
    // Refresh admission clones after the retention commit.
    let completed: Vec<_> = players
        .iter()
        .filter(|p| human_managed(p))
        .map(|p| p.id.clone())
        .collect();
    for id in completed {
        if !room.players.contains_key(&id) {
            return fail("Chưa xác nhận được phòng của người tham dự.");
        }
        let retained = retain_before_replace(state, room, &id);
        for p in players.iter_mut() {
            if let Some(current) = room.players.get(&p.id) {
                *p = current.clone();
            }
        }
        if retained["ok"] != true {
            return retained;
        }
    }
    let id = uuid::Uuid::new_v4();
    let khu =
        1_000_000 + (u32::from_le_bytes(id.as_bytes()[0..4].try_into().unwrap()) % 1_000_000_000);
    let power = players
        .iter()
        .map(|p| {
            if kind == "tamkiep" {
                p.atk.max(1.0)
            } else {
                p.atk.max(10.0)
            }
        })
        .sum::<f64>();
    let vitality = players
        .iter()
        .map(|p| p.hp_max.max(if kind == "tamkiep" { 1.0 } else { 100.0 }))
        .sum::<f64>()
        / players.len() as f64;
    let mut session = json!({"active":true,"id":id.simple().to_string(),"kind":kind,"map":s.map,"khu":khu,"start":now,"end":now+s.minutes*60_000,
        "power":power,"vitality":vitality,"members":players.iter().map(|p|json!({"id":p.id,"name":p.name})).collect::<Vec<_>>(),"stage":1,"progress":0,"menh":100,"done":false,"won":false,"revision":1,"training":true,"clock":now});
    if native_huyet{huyet_xich::initialize(state,&mut session,now);}
    create_stage(state, &mut session, 1);
    if kind == "tamkiep" {
        session["readyAt"] = json!(now + 8000);
        session["tamKiepPhu"] = json!(phu);
    }
    let result=state.transact_players_state(players,|players|{
        for p in players{
            let mut mine=session.clone();
            mine["return"]=json!({"mapId":p.map_id,"khu":p.khu,"tx":(p.x/32.0).floor(),"ty":(p.y/32.0).floor()});
            mine["lives"]=json!(if kind=="tamkiep" {1}else{3});mine["rewarded"]=json!(false);mine["pendingWarp"]=warp(state,s.map,khu);
            if !p.save["flags"].is_object(){p.save["flags"]=json!({});}
            let n=usage(p,kind,now)+1;p.save["flags"]["activity_daily"][kind]=json!({"day":day(now),"n":n});
            if native_huyet{huyet_xich::admit_flags(p,now);mine["return"]=warp(state,"mieu_hoang",1);mine["lives"]=json!(u32::MAX);}
            add_stones(&mut p.save,-s.fee);
            if kind=="vetnut"{crate::systems::combat::remove_bag_item(&mut p.save,"hu_khong_lenh",1);}
            p.save[SAVE]=mine;p.fly=0;p.do_sat=false;
        }
        (json!({"ok":true,"toast":format!("Đã mở {} · luật máy chủ cục bộ.",s.name)}),true)
    });
    match result {
        Ok(value) => value,
        Err(e) => {
            tracing::error!(%e,"Cannot admit activity roster");
            json!({"ok":false,"pending":e.published,"applied":e.published,"why":"Chưa đồng bộ được phiên; trạng thái đã ghi nhận sẽ được tự khôi phục."})
        }
    }
}

fn shared_from(state: &AppState, p: &OnlinePlayer) -> Value {
    shared_from_save(state,&p.save[SAVE])
}
fn shared_from_save(state:&AppState, saved:&Value)->Value{
    let mut session = saved.clone();
    let id = session["id"].clone();
    for a in state.accounts.iter() {
        let saved = &a.save[SAVE];
        if saved["id"] == id
            && saved["revision"].as_u64().unwrap_or(0) > session["revision"].as_u64().unwrap_or(0)
        {
            session = saved.clone();
        }
    }
    session
}
fn commit_shared(state: &AppState, room: &mut MapRoom, session: &Value) -> bool {
    let ids: Vec<_> = room
        .players
        .iter()
        .filter(|(_, p)| p.save[SAVE]["id"] == session["id"] && p.save[SAVE]["active"] == true)
        .map(|(id, _)| id.clone())
        .collect();
    if ids.is_empty() {
        return false;
    }
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        for id in ids {
            let p = room.players.get_mut(&id).unwrap();
            let changed_map = p.save[SAVE]["map"] != session["map"];
            for key in SHARED {
                p.save[SAVE][*key] = session[*key].clone();
            }
            project_human(p, session);
            yen_lang::project(p,session);
            crate::systems::inventory::record_quest_encounter_progress(&mut p.save);
            super::rank::record_encounter_damage(&mut p.save, &p.id, session);
            if changed_map {
                p.save[SAVE]["pendingWarp"] = warp(
                    state,
                    session["map"].as_str().unwrap_or("tan_vien"),
                    session["khu"].as_u64().unwrap_or(1) as u32,
                );
                if session["nativeHuyetXich"]==true&&session["hxPortalSpawn"].is_object(){p.save[SAVE]["pendingWarp"]["tx"]=session["hxPortalSpawn"]["tx"].clone();p.save[SAVE]["pendingWarp"]["ty"]=session["hxPortalSpawn"]["ty"].clone();}
            }
        }
        return true;
    }
    let mut players: Vec<_> = ids.iter().map(|id| room.players[id].clone()).collect();
    let result = state.transact_players_state(&mut players, |players| {
        for p in players {
            let changed_map = p.save[SAVE]["map"] != session["map"];
            for key in SHARED {
                p.save[SAVE][*key] = session[*key].clone();
            }
            project_human(p, session);
            yen_lang::project(p,session);
            crate::systems::inventory::record_quest_encounter_progress(&mut p.save);
            super::rank::record_encounter_damage(&mut p.save, &p.id, session);
            if changed_map {
                p.save[SAVE]["pendingWarp"] = warp(
                    state,
                    session["map"].as_str().unwrap_or("tan_vien"),
                    session["khu"].as_u64().unwrap_or(1) as u32,
                );
                if session["nativeHuyetXich"]==true&&session["hxPortalSpawn"].is_object(){p.save[SAVE]["pendingWarp"]["tx"]=session["hxPortalSpawn"]["tx"].clone();p.save[SAVE]["pendingWarp"]["ty"]=session["hxPortalSpawn"]["ty"].clone();}
            }
        }
        (json!({"ok":true}), true)
    });
    let committed = match result {
        Ok(_) => true,
        Err(e) => {
            tracing::error!(%e,"Encounter checkpoint failed");
            e.published
        }
    };
    if committed {
        for p in players {
            room.players.insert(p.id.clone(), p);
        }
    }
    committed
}
fn complete_stage(state: &AppState, session: &mut Value, now: i64) {
    if yen_lang::complete(session) { return; }
    if huyet_xich::complete(session,now){return;}
    if hu_thien::complete_stage(state, session, now) {
        return;
    }
    if rift::complete_stage(state, session, now) {
        return;
    }
    if pvp::complete_stage(state, session, now) {
        return;
    }
    let kind = session["kind"].as_str().unwrap_or("");
    let s = spec(kind).unwrap();
    let stage = session["stage"].as_u64().unwrap_or(1);
    if kind == "linhthu" {
        return;
    }
    if session["mobs"]
        .as_array()
        .is_some_and(|m| m.iter().any(|m| m["dead"] != true))
    {
        return;
    }
    if session["objectives"]
        .as_array()
        .is_some_and(|o| o.iter().any(|o| o["done"] != true && o["optional"] != true))
    {
        return;
    }
    if stage >= s.stages {
        session["done"] = json!(true);
        session["won"] = json!(true);
    } else {
        lam_lang::completed_stage(state, session, stage);
        session["clock"] = json!(now);
        create_stage(state, session, stage + 1);
    }
}

pub(super) fn hit(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> bool {
    if let Some(result) = linh_thu_native::hit(state,room,attacker,enemy,damage,now) { return result; }
    if let Some(result) = lam_lang_native::hit(state,room,attacker,enemy,damage,now) { return result; }
    if let Some(result) = tam_lo_human::hit(state,room,attacker,enemy,damage,now) { return result; }
    if let Some(result) = hu_thien::hit(state, room, attacker, enemy, damage, now) {
        return result;
    }
    if let Some(result) = rift::hit(state, room, attacker, enemy, damage, now) {
        return result;
    }
    if !enemy.starts_with("act:") && !(room.players.get(attacker).is_some_and(yen_lang::managed) && enemy.starts_with("yl_")) {
        return false;
    }
    let Some(p) = room.players.get(attacker) else {
        return true;
    };
    if p.downed
        || p.save[SAVE]["active"] != true
        || p.save[SAVE]["done"] == true
        || p.save[SAVE]["spectator"] == true
        || p.hp <= 0.0
        || !p.hp.is_finite()
        || !damage.is_finite()
        || damage <= 0.0
    {
        return true;
    }
    let mut session = shared_from(state, p);
    if session["active"] != true
        || session["done"] == true
        || now >= session["end"].as_i64().unwrap_or(0)
        || now < session["readyAt"].as_i64().unwrap_or(0)
        || p.map_id != session["map"].as_str().unwrap_or("")
        || p.khu as u64 != session["khu"].as_u64().unwrap_or(0)
    {
        return true;
    }
    let Some(index) = session["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .position(|m| m["id"] == enemy && m["dead"] != true)
    else {
        return true;
    };
    if !room.enemies.get(enemy).is_some_and(|e| !e.dead) {
        return true;
    }
    let old_stage = session["stage"].clone();
    let hp_before = session["mobs"][index]["hp"].as_f64().unwrap_or(1.0);
    let target_kind = session["mobs"][index]["kind"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    let damage = lam_lang::outgoing_damage(state, p, damage);
    let damage = yen_lang::outgoing(&mut session,p,&target_kind,damage,now);
    let hp = (hp_before - damage.max(0.0)).max(0.0);
    session["mobs"][index]["hp"] = json!(hp);
    session["mobs"][index]["dead"] = json!(hp <= 0.0);
    super::rank::record_encounter_hit(&mut session, attacker, &target_kind, hp_before - hp, now);
    pvp::record_enemy_damage(&mut session, attacker, hp_before - hp);
    if hp <= 0.0 {
        yen_lang::defeated(&mut session,room,&target_kind,now);
        lam_lang::enemy_defeated(state, &mut session, enemy, &target_kind);
        tam_lo::enemy_defeated(&mut session);
        let kind = session["mobs"][index]["kind"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        if !session["defeated"].is_object() {
            session["defeated"] = json!({});
        }
        session["defeated"][kind] = json!(true);
        if session["mobs"][index]["boss"] == true {
            session["questBossKilled"] = json!(true);
        }
    }
    if hp <= 0.0 && session["kind"] == "huthien" && session["stage"] == 1 {
        session["progress"] = json!((session["progress"].as_u64().unwrap_or(0) + 1).min(3));
    }
    complete_stage(state, &mut session, now);
    session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
    if !commit_shared(state, room, &session) {
        return true;
    }
    if let Some(e) = room.enemies.get_mut(enemy) {
        e.hp = hp;
        e.dead = hp <= 0.0;
        if e.dead {
            e.state = "dead".into();
            e.respawn_at_ms = i64::MAX;
        }
    }
    broadcast_room(
        room,
        &json!({"op":"hit","id":enemy,"dmg":damage.round()as i64,"by":attacker}),
    );
    if hp <= 0.0 {
        broadcast_room(room, &json!({"op":"kill","id":enemy,"by":attacker,"exp":0}));
    }
    if old_stage != session["stage"] {
        broadcast_room(room, &json!({"op":"toast","text":session["stageName"]}));
    }
    true
}

fn load_stage(state: &AppState, room: &mut MapRoom, session: &Value) {
    let tag = json!([session["id"], session["stage"],session["ylLayout"]]);
    if room.social_runtime.get("activity_loaded") == Some(&tag) {
        return;
    }
    room.enemies.clear();
    room.loot.clear();
    for m in session["mobs"].as_array().into_iter().flatten() {
        let kind = m["kind"].as_str().unwrap_or("son_tac");
        let def = &state.world_data["ENEMY_DEFS"][kind];
        let x = m["x"].as_f64().unwrap_or(500.0);
        let y = m["y"].as_f64().unwrap_or(400.0);
        let dead = m["dead"] == true;
        let e = EnemyInstance {
            id: m["id"].as_str().unwrap().into(),
            enemy_type: kind.into(),
            name: if session["kind"] == "tamkiep" {
                "Bóng Tâm Ma"
            } else {
                def["name"].as_str().unwrap_or("Hộ Vệ Bí Cảnh")
            }
            .into(),
            x,
            y,
            spawn_x: x,
            spawn_y: y,
            dir: 0,
            state: if dead { "dead" } else { "idle" }.into(),
            hp: m["hp"].as_f64().unwrap_or(1.0),
            hp_max: m["max"].as_f64().unwrap_or(1.0),
            atk: m["atk"].as_f64().unwrap_or(1.0),
            exp: 0,
            range: if m["static"] == true { if session["nativeYenLang"]==true{200.0}else{180.0} } else { 34.0 },
            speed: if m["static"] == true { 0.0 } else { 65.0 },
            aggressive: true,
            is_boss: m["boss"] == true,
            natural_spawn: false,
            mutant: false,
            variant_base: None,
            dead,
            respawn_at_ms: if dead { i64::MAX } else { 0 },
            aggro_target: None,
            last_attack_ms: 0,
            burn_t: 0.0,
            burn_dps: 0.0,
            poison_t: 0.0,
            poison_dps: 0.0,
            slow_t: 0.0,
            stun_t: (session["readyAt"].as_i64().unwrap_or(0) - AppState::now_ms()).max(0) as f64
                / 1000.0,
            aggro_range: 260.0,
            wander_radius: 10.0,
            wander_pause: 2.0,
            leash_range: 1200.0,
            hit_cooldown_ms: if session["nativeYenLang"]==true&&m["static"]==true{1500}else{1800},
            respawn_sec: 86_400,
            wander_x: x,
            wander_y: y,
            next_wander_ms: 0,
        };
        broadcast_room(room, &json!({"op":"spawn","e":e.to_snap_json()}));
        room.enemies.insert(e.id.clone(), e);
    }
    room.social_runtime.insert("activity_loaded".into(), tag);
}

fn reward_rows(state: &AppState, session: &Value) -> Vec<Value> {
    if let Some(rows)=yen_lang::rewards(state,session){return rows;}
    if let Some(rows) = tmc::reward_rows(state, session)
        .or_else(|| hu_thien::reward_rows(state, session))
        .or_else(|| rift::reward_rows(state, session))
    {
        return rows;
    }
    if let Some(rows) = pvp::reward_rows(state, session) {
        return rows;
    }
    let won = session["won"] == true;
    let kind = session["kind"].as_str().unwrap_or("");
    let mut rows = Vec::new();
    let mut add = |id: &str, n: u64| {
        if n > 0 {
            rows.push(json!({"id":id,"n":n}));
        }
    };
    match kind {
        "chientruong" => {
            add("linh_thach", if won { 2050 } else { 50 });
            add("phu_thanh_tam", 1);
            if won {
                add("phu_kim_o", 1);
                add("phu_kim_long", 1);
            }
        }
        "tamlo" => {
            add("linh_thach", if won { 300 } else { 150 });
            add("diem_tam_lo", if won { 10 } else { 5 });
        }
        "tmc" => {
            add("chien_huan", if won { 10 } else { 3 });
            add("linh_thach", if won { 1000 } else { 200 });
        }
        "linhthu" => {
            add("linh_thach", if won { 1500 } else { 500 });
            add("chien_huan", if won { 10 } else { 4 });
            add("phu_thanh_tam", 3);
            add("phu_toc_hanh", 2);
            add("phu_kim_giap", 1);
            if won {
                add("phu_hoa", 2);
                add("phu_loi_dong", 2);
                add("phu_kim_o", 1);
            }
        }
        "lamlang" => {
            add("linh_thach", if won { 1500 } else { 300 });
            add("chien_huan", if won { 20 } else { 5 });
        }
        "huthien" => {
            if won {
                rows = state.world_data["HuThien"]["PHAN_THUONG_DINH"]["1"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
            }
        }
        "vetnut" => {
            if won {
                add("linh_thach", 1500);
                add("manh_yeu_dan_cap_3", 3);
                add("ruong_phi_hanh", 1);
            }
        }
        "huyetsac" => {
            if won {
                add("linh_thach", 1200);
                add("yeu_dan_cap_1", 3);
                add("manh_yeu_dan_cap_3", 2);
            }
        }
        "yenlang" => {
            if won {
                add("linh_thach", 1800);
                add("chien_huan", 15);
                add("manh_yeu_dan_cap_3", 3);
            }
        }
        "daiphu" => {
            if won {
                add("linh_thach", 300);
            }
        }
        _ => {}
    }
    rows
}
fn settle(state: &AppState, p: &mut OnlinePlayer, now: i64) -> Value {
    if p.save[SAVE]["done"] != true {
        return fail("Trận chưa kết thúc.");
    }
    if p.save[SAVE]["rewarded"] == true {
        if p.save[SAVE]["tamKiepResult"].is_object() {
            return p.save[SAVE]["tamKiepResult"].clone();
        }
        return json!({"ok":true,"qua":p.save[SAVE]["rewards"]});
    }
    let rows = if p.save[SAVE]["abandoned"] == true || p.save[SAVE]["spectator"] == true {
        Vec::new()
    } else {
        reward_rows(state, &p.save[SAVE])
    };
    let mut proposed = p.save.clone();
    for row in &rows {
        let id = row["id"].as_str().unwrap_or("");
        let n = row["n"].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32;
        if id == "linh_thach" {
            add_stones(&mut proposed, n as i64);
        } else {
            // The public TamLo module defines its point wallet separately
            // from ITEMS. It is a known virtual currency, not an unknown
            // reward item and does not occupy an inventory item slot.
            let tam_lo_points = kind_is_tam_lo_points(state, &p.save[SAVE], id);
            let fits = if tam_lo_points {
                n > 0 && crate::systems::combat::bag_item_count(&proposed,id).checked_add(n).is_some_and(|n|n<=9999)
            } else { super::can_add_item(state, &proposed, id, n) };
            if !fits {
                // Collapse returns the player even when its private chest
                // must wait. Keep the admission receipt until the bag clears.
                if yen_lang::managed(p)&&p.save[SAVE]["ylAwaitingBag"]!=true {
                    p.save[SAVE]["ylAwaitingBag"]=json!(true);
                    p.save[SAVE]["pendingWarp"]=p.save[SAVE]["return"].clone();
                    return json!({"ok":true,"deferred":true,"qua":[],"toast":"Núi đã sụp. Rương Yên Lãng Sơn đã giữ lại an toàn; dọn túi để tự nhận đủ phần thưởng trước khi mở hoạt động mới."});
                }
                return fail("Túi chưa đủ chỗ nhận thưởng; dọn túi rồi nhận lại.");
            }
            add_bag_item(&mut proposed, id, n);
        }
    }
    let kind = p.save[SAVE]["kind"].as_str().unwrap_or("").to_owned();
    let mut duel_result = None;
    if kind == "tamkiep" {
        let won = p.save[SAVE]["won"] == true && p.save[SAVE]["abandoned"] != true;
        let phu = p.save[SAVE]["tamKiepPhu"] == true;
        p.save = proposed;
        let result = crate::systems::cultivation::hau_ky::finish(
            state,
            p,
            won,
            phu,
            now,
            rand::Rng::gen_range(&mut rand::thread_rng(), 0..100),
        );
        if result["ok"] != true {
            return result;
        }
        proposed = p.save.clone();
        proposed[SAVE]["tamKiepResult"] = result.clone();
        duel_result = Some(result);
    }
    if kind == "lamlang"
        && p.save[SAVE]["abandoned"] != true
        && p.save[SAVE]["spectator"] != true
    {
        let percent = if p.save[SAVE]["won"] == true {
            0.08
        } else {
            0.02
        };
        let exp = state.game_data["REALMS"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|r| r["id"] == p.save["realm"])
            .and_then(|r| r["expMax"].as_f64().or_else(|| r["needExp"].as_f64()).or_else(|| r["exp"].as_f64()))
            .unwrap_or(1000.0);
        add_exp(&mut proposed, (exp * percent).round() as i64);
    }
    proposed[SAVE]["rewarded"] = json!(true);
    if yen_lang::managed(p){proposed[SAVE]["ylAwaitingBag"]=json!(false);}
    proposed[SAVE]["active"] = json!(false);
    proposed[SAVE]["settledAt"] = json!(now);
    proposed[SAVE]["rewards"] = json!(rows);
    tam_lo::record_result(&mut proposed);
    tam_lo_human::record_result(&mut proposed);
    crate::systems::inventory::record_quest_encounter_progress(&mut proposed);
    proposed[SAVE]["pendingWarp"] = proposed[SAVE]["return"].clone();
    if !proposed[SAVE]["pendingWarp"].is_object() {
        proposed[SAVE]["pendingWarp"] = warp(state, "tan_vien", 1);
    }
    p.save = proposed;
    let mut result = duel_result.unwrap_or_else(|| json!({"ok":true,"toast":if p.save[SAVE]["won"]==true{"Hoàn thành! Phần thưởng đã chuyển vào túi."}else{"Lượt thử luyện kết thúc."}}));
    result["qua"] = json!(rows);
    if kind == "tamkiep" {
        p.save[SAVE]["tamKiepResult"] = result.clone();
    }
    result
}

fn kind_is_tam_lo_points(state:&AppState,session:&Value,id:&str)->bool {
    session["kind"]=="tamlo" && id=="diem_tam_lo" && state.world_data["TamLo"]["DIEM_ID"]==id
}

fn notify_advance(p: &mut OnlinePlayer, result: &Value) {
    if result["ok"] == true && result["advanced"] == true {
        let realm = p.save["realm"].as_str().unwrap_or("");
        send_to_player(
            p,
            &crate::state::build_cs_packet(realm, p.save["linhCan"].as_str()),
        );
        send_to_player(
            p,
            &json!({"op":"you","hp":p.hp,"mp":p.mp,"sp":p.sp,"bp":p.bp}),
        );
        // Match the public post-breakthrough state event. This helper is
        // called only after the settlement transaction has succeeded.
        push_player_state(p, "breakthrough", Some("tam_kiep_len"));
    }
}

pub(super) fn current(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    if let Some(activity) = rift::current(state, p, now) {
        return activity;
    }
    let session = &p.save[SAVE];
    let s = spec(session["kind"].as_str().unwrap_or(""));
    if session["nativeLinhThu"]==true||session["nativeTamLo"]==true||session["nativeLamLang"]==true {
        // Native HUD frames and room snapshots already filter visibility per
        // recipient. The generic catalogue must not disclose hidden actors.
        return json!({"active":session["active"]==true,"id":session["id"],"kind":session["kind"],"name":s.map(|s|s.name).unwrap_or("Hoạt động"),"nativeLinhThu":session["nativeLinhThu"]==true,"nativeTamLo":session["nativeTamLo"]==true,"nativeLamLang":session["nativeLamLang"]==true,"stage":session["stage"],"stageName":session["stageName"],"end":session["end"],"serverNow":now,"lives":session["lives"],"done":session["done"],"won":session["won"],"rewarded":session["rewarded"],"phase":session["phase"],"scores":session["scores"],"human":true,"training":false,"spectator":session["spectator"]==true,"kills":session["kills"],"damage":session["damage"],"rewards":session["rewards"],"enemies":[],"objectives":[]});
    }
    let mut enemies = Vec::new();
    for m in session["mobs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["dead"] != true && hu_thien::status_enemy_visible(state, p, m, now))
    {
        enemies.push(json!({"id":m["id"],"name":if session["kind"]=="tamkiep" {json!("Bóng Tâm Ma")}else{state.world_data["ENEMY_DEFS"][m["kind"].as_str().unwrap_or("")]["name"].clone()},"x":m["x"],"y":m["y"],"hp":m["hp"],"max":m["max"]}));
    }
    let mut result = json!({"active":session["active"]==true,"id":session["id"],"kind":session["kind"],"name":s.map(|s|s.name).unwrap_or("Hoạt động"),"stage":session["stage"],"stageName":session["stageName"],"end":session["end"],"serverNow":now,"lives":session["lives"],"progress":session["progress"],"done":session["done"],"won":session["won"],"rewarded":session["rewarded"],"objectives":session["objectives"],"enemies":enemies,"radius":session["radius"],"center":session["center"],"human":session["human"]==true,"training":session["human"]!=true,"guildTeams":session["guildTeams"],"teams":session["teams"],"results":session["results"],"scores":session["scores"],"spectator":session["spectator"],"phase":session["phase"],"kills":session["kills"],"damage":session["damage"],"rewards":session["rewards"],"queue":if session["human"]==true&&session["phase"]=="queue"{if session["kind"]=="tmc"{json!({"guilds":2,"minimum":6,"maximum":20,"minimumGuild":3,"maximumGuild":10,"gatherMs":5000})}else{json!({"minimum":2,"maximum":16,"gatherMs":5000})}}else{Value::Null}});
    if session["kind"] == "lamlang" {
        result["oath"] = json!(lam_lang::oath(state, session));
        result["menh"] = session["menh"].clone();
        result["nativeLamLang"] = json!(session["nativeLamLang"]==true);
    }
    result
}

pub(super) fn lam_lang_enrich(
    state: &AppState,
    room: &MapRoom,
    id: &str,
    mut result: Value,
    now: i64,
) -> Value {
    if let Some(player) = room.players.get(id) {
        let native=lam_lang_native::managed(player)||player.save[SAVE]["kind"]!="lamlang"||player.save[SAVE]["active"]!=true;
        result["ll"] = if native{lam_lang_native::preview(state,player,now)}else{lam_lang::preview(state, player, now)};
        if player.save[SAVE]["kind"] == "lamlang" {
            send_to_player(player, &if native{lam_lang_native::packet(state,player,now)}else{lam_lang::packet(state, player, now)});
        }
    }
    result
}

pub(super) fn tam_lo_enrich(state: &AppState, room: &MapRoom, id: &str, cmd: &str, mut result: Value, now: i64) -> Value {
    if let Some(p) = room.players.get(id) {
        let native = tam_lo_human::managed(p) || !(p.save[SAVE]["kind"]=="tamlo" && p.save[SAVE]["active"]==true);
        result["tl"] = if native { tam_lo_human::status(state,p,now) } else { tam_lo::status(state, p, now) };
        if result["ok"] == true {
            if native { tam_lo_human::send_state(state,p,now,matches!(cmd,"tamlo.xem"|"tamlo.ghiDanh"|"tamlo.vao"|"tamlo.mo"|"tamlo.xemTran")); }
            else { tam_lo::send_state(state, p, now, matches!(cmd, "tamlo.xem" | "tamlo.ghiDanh" | "tamlo.vao" | "tamlo.mo" | "tamlo.xemTran")); }
            if cmd == "tamlo.huyHoiThanh" { send_to_player(p,&json!({"op":"tl","act":"hoiThanhHuy","serverNow":now})); }
        }
    }
    result
}

/// Build the response shape consumed by the public Sỹ Sách Điện window.
///
/// The encounter engine predates that window and normally exposes the compact
/// `activity` packet.  Keeping this adapter at the boundary lets both clients
/// use the same admission/combat/reward code; it deliberately reports the
/// local encounter schedule and does not manufacture a server roster or loot
/// ledger.
pub(super) fn legacy_status(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    if let Some(result) = hu_thien::legacy_status(state, p, now) {
        return result;
    }
    let rules = &state.world_data["HuThien"];
    let session = &p.save[SAVE];
    let active = session["active"] == true && session["kind"] == "huthien";
    let eligible = active || allowed(state, p, spec("huthien").unwrap(), now).is_ok();
    let why = if active {
        None
    } else {
        allowed(state, p, spec("huthien").unwrap(), now).err()
    };
    let guild = state
        .sects
        .iter()
        .find(|s| s.chu_id == p.id || s.thanh_vien.iter().any(|m| m["id"] == p.id));
    let guild_id = guild.as_ref().map(|s| s.id.clone());
    let guild_name = guild.as_ref().map(|s| s.ten.clone());
    let day = day(now);
    let end = if active {
        session["end"].as_i64().unwrap_or(now)
    } else {
        now + spec("huthien").unwrap().minutes * 60_000
    };
    let map = if active {
        session["map"].as_str().unwrap_or("hu_thien_1")
    } else {
        "hu_thien_1"
    };
    let stage = if active {
        session["stage"].as_u64().unwrap_or(1)
    } else {
        1
    };
    let members = session["members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|member| member["id"].as_str().map(Value::from))
        .collect::<Vec<_>>();
    let guild_members = members.len();
    let cleared_guardians = session["progress"].as_u64().unwrap_or(0).min(3);
    let mobs = session["mobs"].as_array().cloned().unwrap_or_default();
    let htd_party = json!({
        "key": guild_id.clone(),
        "ten": guild_name.clone(),
        "moAi1": active && stage > 1,
        "ngocPhu": cleared_guardians,
        "can": 3,
        "haSat": 0,
        "dung": guild_members,
        "soNguoi": guild_members
    });
    let phase = json!({
        "id": format!("local:{day}"),
        "baoLuc": now,
        "batDauLuc": now,
        "dongCuaLuc": end,
        "ketThucLuc": end,
    });
    let mut ht = json!({
        "serverNow": now,
        "local": true,
        "chiDoc": false,
        "lyDoDong": "Sỹ Sách Điện đang dùng encounter local; chưa dùng lịch, roster hoặc loot ledger của bản public.",
        "ky": phase,
        "gd": "MO",
        "moCua": true,
        "conNhan": !active,
        "lichConNhan": !active,
        "coBang": false,
        "hoan": false,
        "thu": false,
        "bang": [],
        "daVao": active,
        "dangTrong": active && p.map_id == map && p.khu == session["khu"].as_u64().unwrap_or(0) as u32,
        "ai": stage,
        "map": map,
        "session": if active { current(state, p, now) } else { Value::Null },
        "doi": htd_party,
        "ai1": {"dongLuc": end, "daDong": false},
        "ai2": {
            "rao": active && stage > 2,
            "tru": mobs.iter().filter(|m| m["kind"] == "htd_tru_bang" || m["kind"] == "htd_tru_hoa").map(|m| json!({"mau":if m["kind"]=="htd_tru_bang"{"xanh"}else{"hoa"},"song":m["dead"]!=true,"hp":m["hp"]})).collect::<Vec<_>>()
        },
        "dinh": {
            "song": active && stage == 3 && mobs.iter().any(|m| m["kind"] == "htd_hu_anh" && m["dead"] != true),
            "hp": mobs.iter().find(|m| m["kind"] == "htd_hu_anh").and_then(|m| m["hp"].as_f64()).unwrap_or(0.0),
            "top": [],
            "toiDmg": 0
        },
        "toiDaMoiTong": rules["TOI_DA_MOI_TONG"],
        "ai1DongPhut": rules["AI1_DONG_MS"].as_i64().unwrap_or(900_000) / 60_000,
        "pk": rules["PK_AI"],
        "pkDinh": 1,
        "hoiSinh": {"dau": 10, "moiLan": 10, "toiDa": 90},
        "toi": {
            "coTong": guild.is_some(),
            "tongId": guild_id.clone(),
            "tongTen": guild_name.clone(),
            "duDieuKienCoBan": eligible,
            "ly": why,
            "lyText": why.unwrap_or("")
        },
        "luat": {
            "tuoiTongMs": rules["TUOI_TONG_MS"],
            "tuoiThanhVienMs": rules["TUOI_THANH_VIEN_MS"],
            "tongToiThieu": rules["TONG_TOI_THIEU"],
            "tongToiThieuKy": rules["TONG_TOI_THIEU_KY"],
            "canCanhGioi": rules["CAN_CANH_GIOI"],
            "canNgocPhu": rules["CAN_NGOC_PHU"],
            "ngocPhuToiDa": rules["NGOC_PHU_TOI_DA"],
            "camMs": rules["CAM_MS"],
            "pk": rules["PK_AI"]
        }
    });
    // Keep the compact state available to callers that use the old HUD after
    // an admission, while leaving rewards authoritative in `activity`.
    if active {
        ht["st"] = json!({
            "doiMinh": members,
            "toi": {"haSat": 0, "chet": 3_u64.saturating_sub(session["lives"].as_u64().unwrap_or(3))},
            "luat": {"pk": rules["PK_AI"], "pkDinh": 1},
            "doi": htd_party.clone(),
            "ai1": ht["ai1"],
            "ai2": ht["ai2"],
            "dinh": ht["dinh"],
            "bang": [htd_party.clone()],
            "tenBan": guild_name.clone()
        });
    }
    ht
}

/// Attach the legacy `ht` object to a huthien command response.  This is kept
/// separate from command handling so all successful and rejected actions see
/// the same post-command player state.
pub(super) fn legacy_enrich(
    state: &AppState,
    room: &MapRoom,
    player: &str,
    mut result: Value,
    now: i64,
) -> Value {
    if let Some(p) = room.players.get(player) {
        result["ht"] = legacy_status(state, p, now);
        result["serverNow"] = json!(now);
    }
    result
}

fn legacy_packet(state: &AppState, p: &OnlinePlayer, now: i64, act: &str) -> Value {
    let mut packet = legacy_status(state, p, now);
    packet["op"] = json!("huthien");
    packet["act"] = json!(act);
    packet
}

pub(super) fn catalog(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    json!({"ok":true,"serverNow":now,"rules":"local-2026-11-29","activities":SPECS.iter().filter(|s|s.kind!="tamkiep").map(|s| {
        if s.kind == "vetnut" {
            if let Some(row) = rift::catalog(state,p,now) { return row; }
        }
        let solo_queue = matches!(s.kind, "chientruong" | "vetnut");
        let guild_war = s.kind == "tmc";
        let raid = s.kind == "huthien";
        let human = solo_queue || guild_war || raid;
        json!({"id":s.kind,"name":s.name,"realm":s.realm,"minutes":s.minutes,"used":usage(p,s.kind,now),"daily":s.daily,"fee":s.fee,"group":s.group || human,"minimum":if guild_war||raid{6}else if human{2}else if s.group{3}else{1},"maximum":if guild_war{json!(20)}else if solo_queue{json!(16)}else{Value::Null},"guildTeams":guild_war,"raid":raid,"minimumGuild":if guild_war||raid{json!(3)}else{Value::Null},"maximumGuild":if guild_war{json!(10)}else if raid{json!(20)}else{Value::Null},"training":!human,"human":human,"queue":if guild_war{json!({"guilds":2,"gatherMs":5000,"expiresMs":120000})}else if solo_queue{json!({"gatherMs":5000,"expiresMs":120000,"realmBrackets":["luyen_khi","truc_co"]})}else{Value::Null}})
    }).collect::<Vec<_>>(),"activity":current(state,p,now)})
}

fn interact(state: &AppState, p: &mut OnlinePlayer, payload: &Value, now: i64) -> Value {
    if p.save[SAVE]["active"] != true
        || p.save[SAVE]["done"] == true
        || p.downed
        || p.hp <= 0.0
        || !p.hp.is_finite()
        || now >= p.save[SAVE]["end"].as_i64().unwrap_or(0)
        || p.map_id != p.save[SAVE]["map"].as_str().unwrap_or("")
        || p.khu as u64 != p.save[SAVE]["khu"].as_u64().unwrap_or(0)
    {
        return fail("Không có tương tác đang hoạt động.");
    }
    let id = payload["id"]
        .as_str()
        .or_else(|| payload["propId"].as_str())
        .unwrap_or("");
    let Some(index) = p.save[SAVE]["objectives"]
        .as_array()
        .into_iter()
        .flatten()
        .position(|o| o["id"] == id && o["done"] != true)
    else {
        return fail("Mục tiêu không tồn tại hoặc đã hoàn thành.");
    };
    let node = &p.save[SAVE]["objectives"][index];
    if node["requiresClear"] == true
        && p.save[SAVE]["mobs"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|m| m["dead"] != true)
    {
        return fail("Hạ hết thủ vệ trước khi mở hòm.");
    }
    let x = node["x"].as_f64().unwrap_or(0.0);
    let y = node["y"].as_f64().unwrap_or(0.0);
    if (p.x - x).hypot(p.y - y) > 100.0 {
        return fail("Hãy lại gần mục tiêu.");
    }
    if p.save[SAVE]["kind"] == "lamlang"
        && p.save[SAVE]["mobs"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|m| {
                m["dead"] != true
                    && (m["x"].as_f64().unwrap_or(0.0) - x)
                        .hypot(m["y"].as_f64().unwrap_or(0.0) - y)
                        < 160.0
            })
    {
        return fail("Hạ vệ binh quanh lồng trước.");
    }
    let pending = &p.save[SAVE]["channel"];
    if payload["phase"] != "finish" {
        let duration = node["channel"].as_i64().unwrap_or(2000);
        p.save[SAVE]["channel"] = json!({"id":id,"end":now+duration,"x":p.x,"y":p.y});
        return json!({"ok":true,"channel":duration,"id":id});
    }
    if pending["id"] != id
        || pending["end"].as_i64().unwrap_or(i64::MAX) > now
        || (pending["x"].as_f64().unwrap_or(p.x) - p.x)
            .hypot(pending["y"].as_f64().unwrap_or(p.y) - p.y)
            > 25.0
    {
        return fail("Chưa niệm xong hoặc đã rời vị trí.");
    }
    if let Some(item) = node["item"].as_str().map(str::to_owned) {
        if !super::can_add_item(state, &p.save, &item, 1) {
            return fail("Túi chưa đủ chỗ; dọn túi rồi thử lại.");
        }
        add_bag_item(&mut p.save, &item, 1);
    }
    p.save[SAVE]["objectives"][index]["done"] = json!(true);
    lam_lang::rescued(state, &mut p.save[SAVE], id);
    p.save[SAVE]["channel"] = Value::Null;
    if p.save[SAVE]["kind"] == "chientruong" && id.starts_with("chest_") {
        p.hp = (p.hp + p.hp_max * 0.25).min(p.hp_max);
    }
    if p.save[SAVE]["kind"] == "linhthu" {
        p.save[SAVE]["progress"] =
            json!((p.save[SAVE]["progress"].as_u64().unwrap_or(0) + 50).min(600));
    }
    p.save[SAVE]["revision"] = json!(p.save[SAVE]["revision"].as_u64().unwrap_or(0) + 1);
    let mut session = p.save[SAVE].clone();
    complete_stage(state, &mut session, now);
    p.save[SAVE] = session;
    json!({"ok":true,"activity":current(state,p,now)})
}

pub(super) fn tick_world_status(state: &AppState, room: &mut MapRoom, now: i64) {
    lam_lang_native::tick_invites(state,room,now);
    rift::tick_status(state, room, now);
}

fn settle_tick_reward(state: &AppState, p: &mut OnlinePlayer, now: i64) -> bool {
    let result = state.transact_player_state(p, |p| {
        let r = settle(state, p, now);
        let changed = r["ok"] == true;
        (r, changed)
    });
    let Ok(r) = result else { return false; };
    if r["ok"] != true { return false; }
    notify_advance(p, &r);
    push_player_state(p, "activity.reward", None);
    if let Some(toast) = r["toast"].as_str() {
        send_to_player(p, &json!({"op":"toast","text":toast}));
    }
    if r["deferred"] == true {
        send_to_player(p,&json!({"op":"party","act":"yl_notice","banner":false,"text":r["toast"]}));
        send_to_player(p,&json!({"op":"party","act":"dungeon_closed","why":"yl_sup"}));
        return true;
    }
    send_to_player(p,&json!({"op":"activity","act":"result","activity":current(state,p,now),"qua":r["qua"],"toast":r["toast"]}));
    if p.save[SAVE]["kind"] == "huthien" {
        send_to_player(p, &legacy_packet(state, p, now, "roi"));
    }
    if p.save[SAVE]["kind"] == "tamlo" { tam_lo::send_state(state, p, now, false); }
    if yen_lang::managed(p) {
        send_to_player(p,&json!({"op":"party","act":"yl_ruong","ds":r["qua"],"dat":false}));
        send_to_player(p,&json!({"op":"party","act":"dungeon_closed","why":if p.save[SAVE]["won"]==true{"yl_sup"}else{"yl_thua"}}));
    }
    if huyet_xich::managed(p){send_to_player(p,&json!({"op":"party","act":"dungeon_closed","why":if p.save[SAVE]["won"]==true{"collapsed"}else{"expired"}}));}
    false
}

pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    linh_thu_native::tick(state,room,now);
    lam_lang_native::tick(state,room,now);
    tam_lo_human::tick(state,room,now);
    tmc::tick(state, room, now);
    hu_thien::tick(state, room, now);
    rift::tick(state, room, now);
    pvp::tick(state, room, now);
    tam_lo::sync_spectators(state, room, now);
    // Retained personal chests must retry after the forced return, even if
    // this ordinary public room also contains an unrelated active session.
    for p in room.players.values_mut().filter(|p| {
        yen_lang::managed(p) && p.save[SAVE]["active"] == true
            && p.save[SAVE]["done"] == true && p.save[SAVE]["ylAwaitingBag"] == true
    }) {
        settle_tick_reward(state, p, now);
    }
    let Some(id) = room
        .players
        .iter()
        .find(|(_, p)| p.save[SAVE]["active"] == true && !human_managed(p)
            && !(yen_lang::managed(p) && p.save[SAVE]["done"] == true && p.save[SAVE]["ylAwaitingBag"] == true))
        .map(|(id, _)| id.clone())
    else {
        return;
    };
    let p = &room.players[&id];
    let mut session = shared_from(state, p);
    let native_changed=yen_lang::advance(state,room,&mut session,now)|huyet_xich::advance(&mut session,now);
    if p.map_id != session["map"].as_str().unwrap_or("")
        || p.khu != session["khu"].as_u64().unwrap_or(0) as u32
    {
        if now < session["end"].as_i64().unwrap_or(0)
            && !(session["nativeYenLang"] == true && session["done"] == true) {
            if session["nativeHuyetXich"]==true&&p.save[SAVE]["revision"]!=session["revision"] {
                commit_shared(state,room,&session);
            }
            return;
        }
    }
    let mut changed = native_changed || room.players.values().any(|p| {
        p.save[SAVE]["id"] == session["id"] && p.save[SAVE]["revision"] != session["revision"]
    });
    if now >= session["end"].as_i64().unwrap_or(0) && session["done"] != true {
        session["done"] = json!(true);
        session["won"] = json!(false);
        changed = true;
    }
    if session["kind"] == "linhthu"
        && session["done"] != true
        && now / 1000
            > room
                .social_runtime
                .get("activity_second")
                .and_then(Value::as_i64)
                .unwrap_or(0)
    {
        room.social_runtime
            .insert("activity_second".into(), json!(now / 1000));
        let x = session["center"]["x"].as_f64().unwrap_or(1360.0);
        let y = session["center"]["y"].as_f64().unwrap_or(432.0);
        let holders = room
            .players
            .values()
            .filter(|p| {
                !p.downed && (p.x - x).hypot(p.y - y) < 180.0 && p.save[SAVE]["id"] == session["id"]
            })
            .count();
        let enemies = room
            .enemies
            .values()
            .any(|e| !e.dead && (e.x - x).hypot(e.y - y) < 200.0);
        if holders >= 2 && !enemies {
            let score =
                (session["progress"].as_u64().unwrap_or(0) + holders.min(3) as u64).min(600);
            session["progress"] = json!(score);
            changed = true;
            if score >= 600 {
                session["done"] = json!(true);
                session["won"] = json!(true);
            }
        }
    }
    if session["kind"] == "tmc"
        && session["done"] != true
        && now >= session["roundAt"].as_i64().unwrap_or(i64::MAX)
    {
        session["done"] = json!(true);
        session["won"] = json!(false);
        changed = true;
    }
    if changed {
        session["revision"] = json!(session["revision"].as_u64().unwrap_or(0) + 1);
        if !commit_shared(state, room, &session) {
            return;
        }
    }
    if room.map_id==session["map"].as_str().unwrap_or("")&&room.khu as u64==session["khu"].as_u64().unwrap_or(0){load_stage(state,room,&session);}
    yen_lang::announce(room,&session,now);
    huyet_xich::tick_harvest(state,room,now);
    if !lam_lang::tick(state, room, &session, now) {
        return;
    }
    let ids: Vec<_> = room.players.keys().cloned().collect();
    for id in ids {
        let p = room.players.get_mut(&id).unwrap();
        if p.save[SAVE]["active"] != true {
            continue;
        }
        if !yen_lang::managed(p) && !huyet_xich::managed(p) && p.downed && p.save[SAVE]["lastDown"].as_i64() != Some(p.downed_until_ms) {
            let result = state.transact_player_state(p, |p| {
                let left = p.save[SAVE]["lives"]
                    .as_u64()
                    .unwrap_or(3)
                    .saturating_sub(1);
                p.save[SAVE]["lives"] = json!(left);
                p.save[SAVE]["lastDown"] = json!(p.downed_until_ms);
                if left == 0 {
                    p.save[SAVE]["done"] = json!(true);
                    p.save[SAVE]["won"] = json!(false);
                    p.save[SAVE]["abandoned"] = json!(true);
                }
                (json!({"ok":true}), true)
            });
            if let Err(e) = result {
                tracing::error!(%e,"Cannot checkpoint encounter life");
            }
        }
        if !tam_lo::tick_player(state, p, now) { continue; }
        if p.save[SAVE]["kind"] == "chientruong"
            && p.save[SAVE]["done"] != true
            && !p.downed
            && now / 1000 > p.skill_ready_at.get("_activity_zone").copied().unwrap_or(0)
        {
            p.skill_ready_at.insert("_activity_zone".into(), now / 1000);
            let center = &p.save[SAVE]["center"];
            let distance = (p.x - center["x"].as_f64().unwrap_or(p.x))
                .hypot(p.y - center["y"].as_f64().unwrap_or(p.y));
            if distance > p.save[SAVE]["radius"].as_f64().unwrap_or(1920.0) {
                p.hp = (p.hp - p.hp_max * 0.05).max(0.0);
                if p.hp <= 0.0 {
                    crate::systems::combat::knock_down_player(p, now);
                }
            }
        }
        if p.save[SAVE]["done"] == true && p.save[SAVE]["rewarded"] != true
            && !(yen_lang::managed(p) && p.save[SAVE]["ylAwaitingBag"] == true)
            && settle_tick_reward(state, p, now) {
            continue;
        }
        if now % 1000 < 100 {
            yen_lang::send_packets(p,now);
            if huyet_xich::managed(p){huyet_xich::send_state(p,now);}
            if p.save[SAVE]["kind"] == "lamlang" {
                send_to_player(p, &lam_lang::packet(state, p, now));
            }
            if p.save[SAVE]["kind"] == "tamlo" { tam_lo::send_state(state, p, now, false); }
            send_to_player(
                p,
                &json!({"op":"activity","act":"state","activity":current(state,p,now)}),
            );
        }
    }
}

pub(super) fn handle(
    state: &AppState,
    room: &mut MapRoom,
    player: &str,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    // `lamlang.doi` is the published Chiến Huân shop command, not a dungeon
    // interaction; leave it to the shop handler below this module.
    if cmd == "lamlang.doi" {
        return None;
    }
    let p = room.players.get(player)?;
    if cmd == "hacthi.tamKiep" {
        let mut roster = vec![p.clone()];
        let result = start_with_phu(
            state,
            room,
            &mut roster,
            "tamkiep",
            now,
            payload["phu"] == true,
            false,
        );
        if result["ok"] == true || result["applied"] == true {
            let mut p = roster.remove(0);
            push_player_state(&mut p, cmd, None);
            send_to_player(
                &p,
                &json!({"op":"activity","act":"state","activity":current(state,&p,now)}),
            );
            room.players.insert(player.to_owned(), p);
        }
        return Some(result);
    }
    if cmd == "activity.xem" {
        return Some(catalog(state, p, now));
    }
    let (kind, action) = if let Some(action) = cmd.strip_prefix("activity.") {
        (
            payload["kind"]
                .as_str()
                .or_else(|| p.save[SAVE]["kind"].as_str())
                .unwrap_or(""),
            action,
        )
    } else {
        cmd.split_once('.')?
    };
    let kind_owned = kind.to_owned();
    let kind = kind_owned.as_str();
    let s = spec(kind)?;
    if let Some(result) = linh_thu_native::handle(state,room,player,kind,action,payload,now) {return Some(result);}
    if let Some(result) = lam_lang_native::handle(state,room,player,kind,action,payload,now) {return Some(result);}
    if let Some(result) = tam_lo_human::handle(state, room, player, kind, action, payload, now) {
        return Some(result);
    }
    if let Some(result) = tam_lo::handle(state, room, player, kind, action, payload, now) {
        return Some(result);
    }
    if let Some(result) = tmc::handle(state, room, player, kind, action, payload, now) {
        return Some(result);
    }
    if let Some(result) = hu_thien::handle(state, room, player, kind, action, payload, now) {
        return Some(result);
    }
    if let Some(result) = rift::handle(state, room, player, kind, action, payload, now) {
        return Some(result);
    }
    if let Some(result) = pvp::handle(state, room, player, kind, action, payload, now) {
        return Some(result);
    }
    let p = room.players.get(player)?;
    if matches!(
        action,
        "xem" | "bang" | "bxh" | "quay" | "xemDau" | "dsTran"
    ) {
        let mut value = catalog(state, p, now);
        value["st"] = json!({"gd":"MO","mo":true,"local":true,"lich":{"id":format!("local:{}",day(now)),"batDauLuc":now,"khoaLuc":now+60_000,"ketThucLuc":now+s.minutes*60_000},"dangKy":false,"toi":{"duDieuKien":allowed(state,p,s,now).is_ok()}});
        for key in ["ll", "ht", "lt", "vn", "tmc"] {
            value[key] = value["st"].clone();
        }
        return Some(value);
    }
    if matches!(
        action,
        "vao" | "mo" | "ghiDanh" | "tim" | "chapNhan" | "thachDau"
    ) {
        // The initiating player must qualify too. Otherwise an ineligible
        // caller can consume other members' daily entries without entering.
        if let Err(why) = allowed(state, p, s, now) {
            return Some(fail(why));
        }
        let members: Vec<_> = if s.group {
            let Some(guild) = sect_id(state, p) else {
                return Some(fail("Cần gia nhập tông môn."));
            };
            let mut members: Vec<_> = room
                .players
                .values()
                .filter(|other| {
                    sect_id(state, other).as_ref() == Some(&guild)
                        && allowed(state, other, s, now).is_ok()
                })
                .map(|p| p.id.clone())
                .collect();
            members.sort();
            // Always retain the caller when the room contains more eligible
            // players than the admitted roster can hold.
            members.retain(|id| id != player);
            members.insert(0, player.to_owned());
            members.truncate(if kind == "lamlang" { 15 } else { 10 });
            members
        } else {
            vec![player.to_string()]
        };
        let mut roster: Vec<_> = members.iter().map(|id| room.players[id].clone()).collect();
        let result = start(state, room, &mut roster, kind, now);
        if result["ok"] == true || result["applied"] == true {
            for mut p in roster {
                push_player_state(&mut p, cmd, None);
                send_to_player(
                    &p,
                    &json!({"op":"activity","act":"state","activity":current(state,&p,now)}),
                );
                if kind == "huthien" {
                    send_to_player(&p, &legacy_packet(state, &p, now, "st"));
                }
                room.players.insert(p.id.clone(), p);
            }
        }
        return Some(result);
    }
    let p = room.players.get_mut(player).unwrap();
    if action == "muaVe" && kind == "vetnut" {
        return Some(super::commit_gameplay(state, p, cmd, payload, |p| {
            if p.save["stones"].as_i64().unwrap_or(0) < 300
                || !super::can_add_item(state, &p.save, "hu_khong_lenh", 1)
            {
                return fail("Cần 300 Linh Thạch và một ô túi.");
            }
            add_stones(&mut p.save, -300);
            add_bag_item(&mut p.save, "hu_khong_lenh", 1);
            json!({"ok":true,"toast":"Đã mua Hư Không Lệnh."})
        }));
    }
    if !super::activity_active(p) || p.save[SAVE]["kind"] != kind {
        return Some(fail("Chưa tham gia hoạt động này."));
    }
    if matches!(action, "roi" | "huy" | "thoiXem") {
        let result = super::commit_gameplay(state, p, cmd, payload, |p| {
            if p.save[SAVE]["done"] == true {
                return settle(state, p, now);
            }
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["won"] = json!(false);
            p.save[SAVE]["abandoned"] = json!(true);
            settle(state, p, now)
        });
        notify_advance(p, &result);
        return Some(result);
    }
    if matches!(action, "nhan" | "nhanThuong") {
        let result = super::commit_gameplay(state, p, cmd, payload, |p| settle(state, p, now));
        notify_advance(p, &result);
        return Some(result);
    }
    if action == "the" && kind == "lamlang" {
        return Some(super::commit_gameplay(state, p, cmd, payload, |p| {
            lam_lang::choose_oath(state, p, payload, now)
        }));
    }
    if matches!(
        action,
        "interact" | "moLao" | "hut" | "nhat" | "phong" | "thuTam" | "moRuong"
    ) {
        return Some(super::commit_gameplay(state, p, cmd, payload, |p| {
            interact(state, p, payload, now)
        }));
    }
    if action == "hoiSinh" {
        return Some(super::commit_gameplay(state, p, cmd, payload, |p| {
            if !p.downed
                || now < p.downed_until_ms
                || p.save[SAVE]["lives"].as_u64().unwrap_or(0) == 0
            {
                return fail("Chưa thể hồi sinh.");
            }
            crate::systems::combat::revive_player(p, 0.7);
            json!({"ok":true})
        }));
    }
    if action == "dauHang" {
        let result = super::commit_gameplay(state, p, cmd, payload, |p| {
            if p.save[SAVE]["done"] == true {
                return settle(state, p, now);
            }
            p.save[SAVE]["done"] = json!(true);
            p.save[SAVE]["won"] = json!(false);
            settle(state, p, now)
        });
        notify_advance(p, &result);
        return Some(result);
    }
    Some(fail("Thao tác không hợp lệ cho giai đoạn hiện tại."))
}

#[cfg(test)]
#[path = "social_hau_ky_tests.rs"]
mod hau_ky_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    fn now() -> i64 {
        chrono::DateTime::parse_from_rfc3339("2026-11-27T12:00:00+07:00")
            .unwrap()
            .timestamp_millis()
    }

    fn eligible_player(state: &std::sync::Arc<AppState>) -> OnlinePlayer {
        let mut player = test_support::player(state);
        player.save["realm"] = json!("luyen_khi_7");
        player.save["stones"] = json!(1000);
        player.hp = player.hp_max.max(100.0);
        player
    }

    async fn admission_room(state: &std::sync::Arc<AppState>, players: &[OnlinePlayer]) -> MapRoom {
        let p = &players[0];
        let mut room = state
            .get_or_create_room(&p.map_id, p.khu)
            .read()
            .await
            .clone();
        for p in players {
            room.players.insert(p.id.clone(), p.clone());
        }
        room
    }

    #[tokio::test]
    async fn admission_commits_before_private_map_warp_is_allowed() {
        let state = test_support::state();
        let mut roster = vec![eligible_player(&state)];
        let player = &roster[0];
        assert!(
            super::super::activity_entry_error(&player.save, "rung_mang_xa", 1_000_001, now())
                .is_some()
        );

        super::super::transactions::enroll(&state, player);
        let mut source = admission_room(&state, &roster).await;
        let result = start(&state, &mut source, &mut roster, "huyetsac", now());
        assert_eq!(result["ok"], true, "{result}");
        let player = &roster[0];
        let session = &player.save[SAVE];
        let map = session["map"].as_str().unwrap();
        let khu = session["khu"].as_u64().unwrap() as u32;
        assert_eq!(map, "rung_mang_xa");
        assert_eq!(player.save["stones"], 900);
        assert_eq!(
            super::super::activity_entry_error(&player.save, map, khu, now()),
            None
        );
        assert_eq!(session["pendingWarp"]["mapId"], map);
        let stored = state.accounts.get(&player.user_id).unwrap();
        assert_eq!(stored.save[SAVE]["id"], session["id"]);
        assert_eq!(stored.save["stones"], 900);
    }

    #[tokio::test]
    async fn real_encounter_boss_kills_checkpoint_quest_flags_atomically_and_once() {
        for (kind, battle_stage, quest_stage, target, flag) in [
            ("huyetsac", 3, 21, "u_minh_cu_mang", "huyet_sac_boss"),
            ("daiphu", 1, 22, "lam_lang_ta_ve", "thang_dai_phu"),
            ("yenlang", 2, 30, "yl_toc_truong", "ha_toc_truong"),
            ("lamlang", 3, 31, "hoang_cuu_bao", "ha_hoang_cuu_bao"),
        ] {
            let state = test_support::state();
            let mut p = eligible_player(&state);
            p.save["stage"] = json!(quest_stage);
            let mut session = json!({"active":true,"id":format!("quest-{kind}"),"kind":kind,
                "khu":1000999,"start":now(),"end":now()+60000,"power":40,"vitality":200,
                "members":[{"id":p.id}],"done":false,"won":false,"revision":1,"clock":now()});
            create_stage(&state, &mut session, battle_stage);
            p.map_id = session["map"].as_str().unwrap().into();
            p.khu = 1000999;
            p.save[SAVE] = session.clone();
            super::super::transactions::enroll(&state, &p);
            let id = session["mobs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|mob| mob["kind"] == target)
                .unwrap_or_else(|| panic!("missing public boss {target}"))["id"]
                .as_str()
                .unwrap()
                .to_owned();
            let arc = state.get_or_create_room(&p.map_id, p.khu);
            let mut room = arc.write().await;
            room.players.insert(p.id.clone(), p.clone());
            load_stage(&state, &mut room, &session);
            let before = room.players[&p.id].save.clone();
            let hp = room.enemies[&id].hp;
            test_support::fail_writes(&state, true);
            assert!(hit(&state, &mut room, &p.id, &id, 1e9, now()));
            assert_eq!(room.players[&p.id].save, before);
            assert_eq!(room.enemies[&id].hp, hp);
            test_support::fail_writes(&state, false);
            assert!(hit(&state, &mut room, &p.id, &id, 1e9, now()));
            let saved = room.players[&p.id].save.clone();
            assert_eq!(saved["flags"][flag], true, "{kind}: {saved}");
            assert_eq!(saved[SAVE]["defeated"][target], true);
            assert_eq!(
                test_support::restart(&state)
                    .accounts
                    .get(&p.user_id)
                    .unwrap()
                    .save["flags"][flag],
                true
            );
            assert!(hit(&state, &mut room, &p.id, &id, 1e9, now()));
            assert_eq!(room.players[&p.id].save, saved);
        }
    }

    #[tokio::test]
    async fn actual_apex_hp_loss_and_ranking_checkpoint_rollback_retry_and_restart_together() {
        let state = test_support::state();
        let mut p = eligible_player(&state);
        let mut session = json!({"active":true,"id":"ranking-apex-transaction","kind":"huthien",
            "khu":1000998,"start":now(),"end":now()+60000,"power":40,"vitality":200,
            "members":[{"id":p.id}],"done":false,"won":false,"revision":1,"clock":now()});
        create_stage(&state, &mut session, 3);
        p.map_id = session["map"].as_str().unwrap().into();
        p.khu = 1000998;
        p.save[SAVE] = session.clone();
        super::super::transactions::enroll(&state, &p);
        let enemy = session["mobs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["kind"] == "htd_hu_anh")
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let arc = state.get_or_create_room(&p.map_id, p.khu);
        let mut room = arc.write().await;
        room.players.insert(p.id.clone(), p.clone());
        load_stage(&state, &mut room, &session);
        let hp = room.enemies[&enemy].hp;
        let before = room.players[&p.id].save.clone();
        test_support::fail_writes(&state, true);
        assert!(hit(&state, &mut room, &p.id, &enemy, 1e9, now()));
        assert_eq!(room.players[&p.id].save, before);
        assert_eq!(room.enemies[&enemy].hp, hp);
        test_support::fail_writes(&state, false);
        assert!(hit(&state, &mut room, &p.id, &enemy, 1e9, now()));
        let after = room.players[&p.id].save.clone();
        assert_eq!(after["flags"]["svRankings"]["dinh"]["current"]["score"], hp);
        assert!(hit(&state, &mut room, &p.id, &enemy, 1e9, now()));
        assert_eq!(room.players[&p.id].save, after);
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.accounts.get(&p.user_id).unwrap().save["flags"]["svRankings"],
            after["flags"]["svRankings"]
        );
    }

    #[tokio::test]
    async fn encounter_kills_checkpoint_stage_transition_and_destination() {
        let state = test_support::state();
        let mut roster = vec![eligible_player(&state)];
        super::super::transactions::enroll(&state, &roster[0]);
        let mut source = admission_room(&state, &roster).await;
        let result = start(&state, &mut source, &mut roster, "huyetsac", now());
        assert_eq!(result["ok"], true, "{result}");
        let mut player = roster.remove(0);
        let warp = player.save[SAVE]["pendingWarp"].clone();
        player.map_id = warp["mapId"].as_str().unwrap().into();
        player.khu = warp["khu"].as_u64().unwrap() as u32;
        let room_arc = state.get_or_create_room(&player.map_id, player.khu);
        let mut room = room_arc.write().await;
        room.players.insert(player.id.clone(), player);
        tick(&state, &mut room, now());
        let ids: Vec<String> = room.players.values().next().unwrap().save[SAVE]["mobs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|mob| mob["id"].as_str().unwrap().to_string())
            .collect();
        assert!(
            !ids.is_empty(),
            "the first published map must contain enemies"
        );
        let attacker = room.players.keys().next().unwrap().clone();
        for id in ids {
            assert!(hit(&state, &mut room, &attacker, &id, 1.0e9, now()));
        }
        let saved = &room.players[&attacker].save[SAVE];
        assert_eq!(saved["stage"], 2);
        assert_eq!(saved["map"], "mach_dat_dong");
        assert_eq!(saved["pendingWarp"]["mapId"], "mach_dat_dong");
        assert_eq!(
            state
                .accounts
                .get(&room.players[&attacker].user_id)
                .unwrap()
                .save[SAVE]["stage"],
            2
        );
    }

    #[tokio::test]
    async fn rewards_are_transactional_and_idempotent() {
        let state = test_support::state();
        let mut roster = vec![eligible_player(&state)];
        super::super::transactions::enroll(&state, &roster[0]);
        let mut source = admission_room(&state, &roster).await;
        let result = start(&state, &mut source, &mut roster, "huyetsac", now());
        assert_eq!(result["ok"], true, "{result}");
        let mut player = roster.remove(0);
        player.save[SAVE]["done"] = json!(true);
        player.save[SAVE]["won"] = json!(true);

        let first = state
            .transact_player_state(&mut player, |player| {
                let result = settle(&state, player, now());
                (result, true)
            })
            .unwrap();
        assert_eq!(first["ok"], true);
        let after_first = player.save.clone();
        let second = state
            .transact_player_state(&mut player, |player| {
                let result = settle(&state, player, now());
                (result, true)
            })
            .unwrap();
        assert_eq!(second["qua"], first["qua"]);
        assert_eq!(player.save, after_first);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["bag"],
            player.save["bag"]
        );
    }

    #[tokio::test]
    async fn failed_admission_without_an_account_rolls_back_all_player_state() {
        let state = test_support::state();
        let mut roster = vec![eligible_player(&state)];
        let before = roster[0].save.clone();
        let mut source = admission_room(&state, &roster).await;
        let result = start(&state, &mut source, &mut roster, "huyetsac", now());
        assert_eq!(result["ok"], false);
        assert_eq!(result["applied"], false);
        assert_eq!(roster[0].save, before);
    }

    #[tokio::test]
    async fn expired_or_displaced_encounters_cannot_receive_hits_or_interactions() {
        let state = test_support::state();
        let mut player = active_huthien_player(&state);
        let at = now();
        let enemy = player.save[SAVE]["mobs"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let room_arc = state.get_or_create_room(&player.map_id, player.khu);
        let mut room = room_arc.write().await;
        room.players.insert(player.id.clone(), player.clone());
        load_stage(&state, &mut room, &player.save[SAVE]);
        let before = player.save.clone();
        for damage in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
            assert!(hit(&state, &mut room, &player.id, &enemy, damage, at));
            assert_eq!(room.players[&player.id].save, before);
        }
        assert!(hit(
            &state,
            &mut room,
            &player.id,
            &enemy,
            1.0e9,
            at + 1_800_000
        ));
        assert_eq!(room.players[&player.id].save, before);

        room.players.get_mut(&player.id).unwrap().map_id = "tan_vien".into();
        assert!(hit(&state, &mut room, &player.id, &enemy, 1.0e9, at));
        assert_eq!(room.players[&player.id].save, before);
        room.players.get_mut(&player.id).unwrap().map_id = "hu_thien_1".into();
        room.players.get_mut(&player.id).unwrap().khu += 1;
        assert!(hit(&state, &mut room, &player.id, &enemy, 1.0e9, at));
        assert_eq!(room.players[&player.id].save, before);

        player.save[SAVE]["stage"] = json!(4);
        player.save[SAVE]["map"] = json!("hu_thien_4");
        player.map_id = "hu_thien_4".into();
        player.x = 528.0;
        player.y = 336.0;
        player.save[SAVE]["objectives"] =
            json!([{"id":"mat_that","x":528,"y":336,"done":false,"channel":3000}]);
        let before = player.save.clone();
        assert_eq!(
            interact(
                &state,
                &mut player,
                &json!({"id":"mat_that"}),
                at + 1_800_000
            )["ok"],
            false
        );
        assert_eq!(player.save, before);
        player.map_id = "tan_vien".into();
        assert_eq!(
            interact(&state, &mut player, &json!({"id":"mat_that"}), at)["ok"],
            false
        );
        assert_eq!(player.save, before);
        player.map_id = "hu_thien_4".into();
        player.khu += 1;
        assert_eq!(
            interact(&state, &mut player, &json!({"id":"mat_that"}), at)["ok"],
            false
        );
        assert_eq!(player.save, before);
    }

    #[tokio::test]
    async fn staged_encounter_hit_defers_checkpoint_to_outer_combat_commit() {
        let state = test_support::state();
        let player = active_huthien_player(&state);
        super::super::transactions::enroll(&state, &player);
        let enemy = player.save[SAVE]["mobs"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        let room_arc = state.get_or_create_room(&player.map_id, player.khu);
        let mut room = room_arc.write().await;
        room.players.insert(player.id.clone(), player.clone());
        load_stage(&state, &mut room, &player.save[SAVE]);
        let hp = room.enemies[&enemy].hp;
        let revision = player.save[SAVE]["revision"].as_u64().unwrap();
        crate::state::test_support::fail_writes(&state, true);
        hit(&state, &mut room, &player.id, &enemy, 1.0, now());
        assert_eq!(room.players[&player.id].save[SAVE]["revision"], revision);
        assert_eq!(room.enemies[&enemy].hp, hp);
        room.social_runtime
            .insert(crate::systems::combat::COMBAT_STAGED.into(), json!(true));
        hit(&state, &mut room, &player.id, &enemy, 1.0, now());
        assert_eq!(
            room.players[&player.id].save[SAVE]["revision"],
            revision + 1
        );
        assert_eq!(room.enemies[&enemy].hp, hp - 1.0);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save[SAVE]["revision"],
            revision
        );
        crate::state::test_support::fail_writes(&state, false);
    }

    #[test]
    fn legacy_huthien_status_does_not_invent_raid_deaths_and_reports_membership_age() {
        let state = test_support::state();
        let mut player = active_huthien_player(&state);
        player.save[SAVE]["lives"] = json!(1);
        assert_eq!(legacy_status(&state, &player, now())["toi"]["chet"], 0);

        player.save[SAVE]["active"] = json!(false);
        let old = now() - 10_800_000;
        let sect = crate::state::SectRecord {
            id: "age-check-sect".into(),
            ten: "Age Check".into(),
            phe: "chinh_dao".into(),
            chu_id: player.id.clone(),
            chu_ten: player.name.clone(),
            cap: 1,
            quy: 0,
            thong_bao: String::new(),
            co: json!({"taoLuc":old}),
            thanh_vien: vec![json!({"id":player.id,"vaoLuc":old})],
            don_xin: vec![],
        };
        state.sects.insert(sect.id.clone(), sect);
        assert!(allowed(&state, &player, spec("huthien").unwrap(), now()).is_ok());
        state.sects.get_mut("age-check-sect").unwrap().thanh_vien[0]["vaoLuc"] = json!(now() - 1);
        let status = legacy_status(&state, &player, now());
        assert_eq!(status["toi"]["duDieuKienCoBan"], false);
        assert!(status["toi"]["lyText"]
            .as_str()
            .unwrap()
            .contains("gia nhập"));
        state.sects.get_mut("age-check-sect").unwrap().thanh_vien[0]["vaoLuc"] = json!(old);
        state.sects.get_mut("age-check-sect").unwrap().co["taoLuc"] = json!(now() - 1);
        let status = legacy_status(&state, &player, now());
        assert_eq!(status["toi"]["duDieuKienCoBan"], false);
        assert!(status["toi"]["lyText"].as_str().unwrap().contains("tuổi"));
    }

    #[tokio::test]
    async fn ineligible_group_initiator_cannot_consume_other_members_entries() {
        let state = test_support::state();
        let mut players = (0..4)
            .map(|index| {
                let mut p = eligible_player(&state);
                p.id = format!("group-entry-{index}");
                p.user_id = p.id.clone();
                if index == 0 {
                    p.save["realm"] = json!("luyen_khi_1");
                }
                super::super::transactions::enroll(&state, &p);
                p
            })
            .collect::<Vec<_>>();
        let sect = crate::state::SectRecord {
            id: "entry-check-sect".into(),
            ten: "Entry Check".into(),
            phe: "chinh_dao".into(),
            chu_id: players[0].id.clone(),
            chu_ten: players[0].name.clone(),
            cap: 1,
            quy: 0,
            thong_bao: String::new(),
            co: json!({}),
            thanh_vien: players.iter().map(|p| json!({"id":p.id})).collect(),
            don_xin: vec![],
        };
        state.sects.insert(sect.id.clone(), sect);
        let room_arc = state.get_or_create_room("tan_vien", 1);
        let mut room = room_arc.write().await;
        for p in players.drain(..) {
            room.players.insert(p.id.clone(), p);
        }
        let before = room
            .players
            .iter()
            .map(|(id, p)| (id.clone(), p.save.clone()))
            .collect::<std::collections::BTreeMap<_, _>>();
        let result = handle(
            &state,
            &mut room,
            "group-entry-0",
            "linhthu.vao",
            &json!({}),
            now(),
        )
        .unwrap();
        assert_eq!(result["ok"], false);
        for (id, save) in before {
            assert_eq!(room.players[&id].save, save);
        }
    }

    fn active_huthien_player(state: &std::sync::Arc<AppState>) -> OnlinePlayer {
        let mut player = eligible_player(state);
        player.map_id = "hu_thien_1".into();
        player.khu = 1_000_001;
        super::super::transactions::enroll(state, &player);
        let mut session = json!({
            "active": true,
            "id": "legacy-huthien-test",
            "kind": "huthien",
            "map": "hu_thien_1",
            "khu": 1_000_001,
            "start": now(),
            "end": now() + 1_800_000,
            "power": 100.0,
            "vitality": 100.0,
            "members": [{"id": player.id, "name": player.name}],
            "stage": 1,
            "progress": 0,
            "menh": 100,
            "done": false,
            "won": false,
            "rewarded": false,
            "revision": 1,
            "training": true,
            "clock": now(),
            "lives": 3,
            "return": {"mapId": "tan_vien", "khu": 1, "tx": 8, "ty": 8}
        });
        create_stage(state, &mut session, 1);
        player.save[SAVE] = session;
        player
    }

    #[tokio::test]
    async fn legacy_huthien_commands_reject_training_loot_and_allow_safe_exit() {
        let state = test_support::state();
        let player = active_huthien_player(&state);
        let room = state.get_or_create_room("hu_thien_1", 1_000_001);
        room.write().await.players.insert(player.id.clone(), player);

        let shown = crate::systems::social_activities::handle_social_cmd(
            &state,
            &room,
            "test-player",
            "huthien.xem",
            &json!({}),
        )
        .await
        .unwrap();
        assert_eq!(shown["ok"], true);
        assert_eq!(shown["ht"]["local"], true);
        assert_eq!(shown["ht"]["daVao"], false);
        assert!(shown["ht"]["session"].is_null());

        let pickup = crate::systems::social_activities::handle_social_cmd(
            &state,
            &room,
            "test-player",
            "huthien.nhat",
            &json!({"id":"not-a-drop"}),
        )
        .await
        .unwrap();
        assert_eq!(pickup["ok"], false);
        assert!(pickup["ht"].is_object());
        assert_eq!(
            room.read().await.players["test-player"].save[SAVE]["active"],
            true
        );

        let left = crate::systems::social_activities::handle_social_cmd(
            &state,
            &room,
            "test-player",
            "huthien.roi",
            &json!({}),
        )
        .await
        .unwrap();
        assert_eq!(left["ok"], true);
        assert_eq!(left["ht"]["daVao"], false);
        assert_eq!(
            room.read().await.players["test-player"].save[SAVE]["active"],
            false
        );
    }

    #[tokio::test]
    async fn legacy_huthien_entry_reports_real_admission_error() {
        let state = test_support::state();
        let player = eligible_player(&state);
        super::super::transactions::enroll(&state, &player);
        let room = state.get_or_create_room(&player.map_id, player.khu);
        room.write().await.players.insert(player.id.clone(), player);
        let result = crate::systems::social_activities::handle_social_cmd(
            &state,
            &room,
            "test-player",
            "huthien.vao",
            &json!({}),
        )
        .await
        .unwrap();
        assert_eq!(result["ok"], false);
        assert!(result["why"].as_str().unwrap().contains("tông"));
        assert_eq!(result["ht"]["local"], true);
        assert_eq!(result["ht"]["daVao"], false);
    }

    #[tokio::test]
    async fn legacy_huthien_entry_does_not_create_a_private_same_sect_training_raid() {
        let state = test_support::state();
        let mut players = (0..3)
            .map(|_| eligible_player(&state))
            .enumerate()
            .map(|(index, mut player)| {
                player.id = format!("sect-player-{index}");
                player.user_id = player.id.clone();
                player.name = format!("SectPlayer{index}");
                player
            })
            .collect::<Vec<_>>();
        let sect = crate::state::SectRecord {
            id: "huthien-test-sect".into(),
            ten: "Tông Kiểm Thử".into(),
            phe: "chinh_dao".into(),
            chu_id: players[0].id.clone(),
            chu_ten: players[0].name.clone(),
            cap: 1,
            quy: 0,
            thong_bao: String::new(),
            co: json!({"taoLuc":now()-10_800_000}),
            thanh_vien: players
                .iter()
                .map(|player| json!({"id":player.id,"vaoLuc":now()-10_800_000}))
                .collect(),
            don_xin: vec![],
        };
        state.sects.insert(sect.id.clone(), sect);
        for player in &players {
            super::super::transactions::enroll(&state, player);
        }
        let room = state.get_or_create_room("tan_vien", 1);
        {
            let mut locked = room.write().await;
            for player in players.drain(..) {
                locked.players.insert(player.id.clone(), player);
            }
        }

        let result = crate::systems::social_activities::handle_social_cmd(
            &state,
            &room,
            "sect-player-0",
            "huthien.vao",
            &json!({}),
        )
        .await
        .unwrap();
        assert_eq!(result["ok"], false, "{result}");
        assert_eq!(result["ht"]["local"], true);
        assert_eq!(result["ht"]["daVao"], false);
        let room = room.read().await;
        for id in ["sect-player-0", "sect-player-1", "sect-player-2"] {
            let player = &room.players[id];
            assert_ne!(player.save[SAVE]["active"], true);
            assert!(player.save[SAVE]["pendingWarp"].is_null());
        }
    }
}
