use crate::state::{AppState, MapRoom, SectRecord};
use serde_json::{json, Value};
use std::sync::Arc;

#[path = "social_auction.rs"]
mod auction;
#[cfg(test)]
pub(crate) use auction::handle_at_for_postgres_test;
#[path = "social_companions.rs"]
mod companions;
#[path = "social_daily_checkin.rs"]
mod daily_checkin;
#[path = "social_dao_gia.rs"]
mod dao_gia;
#[path = "social_encounters.rs"]
mod encounters;
#[path = "social_feedback.rs"]
mod feedback;
#[path = "social_giftcode.rs"]
mod giftcode;
#[path = "social_hac_thi.rs"]
mod hac_thi;
#[path = "social_inspect.rs"]
mod inspect;
#[path = "social_lam_lang.rs"]
mod lam_lang;
#[path = "social_market.rs"]
mod market;
#[cfg(test)]
pub(crate) fn handle_market_for_postgres_test(
    state: &AppState,
    player: &mut crate::state::OnlinePlayer,
    command: &str,
    payload: &Value,
) -> Value {
    market::handle(state, player, command, payload)
}
#[path = "social_public_events.rs"]
mod public_events;
#[path = "social_public_rules.rs"]
mod public_rules;
#[path = "social_rank.rs"]
mod rank;

pub(crate) async fn tick_rankings(state: &Arc<AppState>, now: i64) {
    encounters::tick_tmc_calendar(state,now).await;
    rank::tick_settlement(state, now).await;
}

pub(crate) fn ranking_deletion_document(
    state: &AppState,
    now: i64,
) -> anyhow::Result<Option<(String, Value)>> {
    rank::deletion_document(state, now)
}

pub(crate) fn record_ranking_boss_damage(
    save: &mut Value,
    kind: &str,
    natural_spawn: bool,
    actual_hp_loss: f64,
    now: i64,
) -> bool {
    rank::record_boss_damage(save, kind, natural_spawn, actual_hp_loss, now)
}

pub(crate) fn record_ranking_activity_kill(
    killer: &mut crate::state::OnlinePlayer,
    victim: &crate::state::OnlinePlayer,
    now: i64,
) -> bool {
    rank::record_activity_kill(killer, victim, now)
}

pub(crate) fn record_ranking_tournament_result(
    save: &mut Value,
    receipt: &str,
    bracket: &str,
    wins: u32,
    place: u32,
    champion: bool,
    team_mode: bool,
    entrants: usize,
    at: i64,
) -> bool {
    rank::record_tournament_result(
        save, receipt, bracket, wins, place, champion, team_mode, entrants, at,
    )
}

#[path = "social_sect.rs"]
mod sect;
#[path = "social_tam_ma.rs"]
mod tam_ma;
#[path = "social_transactions.rs"]
mod transactions;
#[path = "social_transport.rs"]
mod transport;
pub use tam_ma::TamMaRegistry;

/// Native event journals contain hidden loot, maze choices and other accounts'
/// transport metadata. Keep them durable on the server; publish only the
/// acting character's progress summary with a full save packet.
pub fn save_for_client(save: &Value) -> std::borrow::Cow<'_, Value> {
    let activity = &save["svActivity"];
    if activity["nativeRift"] != true
        && activity["nativeYenLang"] != true
        && activity["nativeHuyetXich"] != true
        && activity["nativeLinhThu"] != true
        && activity["nativeTamLo"] != true
        && activity["nativeLamLang"] != true
        && !(activity["kind"] == "huthien" && activity["human"] == true)
    {
        return std::borrow::Cow::Borrowed(save);
    }
    let mut result = save.clone();
    if let Some(activity) = result["svActivity"].as_object_mut() {
        activity.retain(|key, _| {
            matches!(
                key.as_str(),
                "id" | "kind"
                    | "nativeLinhThu"
                    | "nativeTamLo"
                    | "nativeLamLang"
                    | "human"
                    | "phase"
                    | "side"
                    | "scores"
                    | "map"
                    | "khu"
                    | "start"
                    | "end"
                    | "stage"
                    | "stageName"
                    | "progress"
                    | "done"
                    | "won"
                    | "revision"
                    | "readyAt"
                    | "training"
                    | "active"
                    | "abandoned"
                    | "spectator"
                    | "lives"
                    | "kills"
                    | "damage"
                    | "finishedAt"
            )
        });
    }
    std::borrow::Cow::Owned(result)
}

pub async fn tick_tam_ma(state: &Arc<AppState>, id: &str) {
    tam_ma::tick(state, id).await;
}

pub async fn tam_ma_chat(state: &Arc<AppState>, id: &str, text: &str) -> bool {
    tam_ma::chat(state, id, text).await
}

pub fn tam_ma_visible_in_world(room: &MapRoom, p: &crate::state::OnlinePlayer) -> bool {
    tam_ma::visible_in_world(room, p)
}

pub fn tam_ma_visible_to(
    state: &AppState,
    room: &MapRoom,
    viewer_id: &str,
    target: &crate::state::OnlinePlayer,
    now: i64,
) -> bool {
    tam_ma::visible_to(state, room, viewer_id, target, now)
        && encounters::visible(state, room, viewer_id, target, now).unwrap_or(true)
}

pub fn world_players_for(
    state: &AppState,
    room: &MapRoom,
    viewer_id: &str,
    now: i64,
) -> Vec<Value> {
    room.players
        .values()
        .filter(|target| tam_ma_visible_to(state, room, viewer_id, target, now))
        .map(|target| tam_ma_world_player(room, target))
        .collect()
}

/// Native fog must protect both world snapshots and explicit target admission.
/// Activities without a native sight rule retain their existing visibility.
pub fn enemy_visible(
    state: &AppState,
    room: &MapRoom,
    observer: &str,
    target: &crate::state::EnemyInstance,
    now: i64,
) -> bool {
    encounters::enemy_visible(state, room, observer, target, now).unwrap_or(true)
}

pub fn tam_ma_world_player(room: &MapRoom, p: &crate::state::OnlinePlayer) -> Value {
    let mut packet = tam_ma::world_player(room, p);
    packet["tn"] = json!(hac_thi::glow(p));
    packet
}

pub fn tam_ma_cut_tiles(room: &MapRoom, id: &str) -> Vec<(usize, usize)> {
    tam_ma::cut_tiles(room, id)
}

pub fn tam_ma_transport_locked(room: &MapRoom, id: &str) -> bool {
    tam_ma::transport_locked(room, id)
}

pub fn tam_ma_active(p: &crate::state::OnlinePlayer) -> bool {
    p.map_id == "tam_ma"
        || (p.save["svActivity"]["kind"] == "tamma" && p.save["svActivity"]["active"] == true)
}

pub(crate) fn commit_gameplay(
    state: &AppState,
    player: &mut crate::state::OnlinePlayer,
    command: &str,
    payload: &Value,
    mutate: impl FnOnce(&mut crate::state::OnlinePlayer) -> Value,
) -> Value {
    transactions::commit(state, player, command, payload, mutate)
}

pub(crate) fn survey_packets(
    state: &AppState,
    player: &crate::state::OnlinePlayer,
    now: i64,
) -> Vec<Value> {
    public_events::survey_packets(state, player, now)
}

pub async fn tick_companions(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    companions::tick(state, room, now).await;
}

pub fn tick_world_status(state: &AppState, room: &mut MapRoom, now: i64) {
    encounters::tick_world_status(state, room, now);
}

pub fn tick_encounters(state: &AppState, room: &mut MapRoom, now: i64) {
    encounters::tick(state, room, now);
}

pub(crate) fn activity_pvp(room: &MapRoom, attacker: &str, target: &str, now: i64) -> Option<bool> {
    encounters::activity_pvp(room, attacker, target, now)
}

pub(crate) fn tam_lo_outgoing(p:&crate::state::OnlinePlayer,damage:f64,now:i64)->f64 { encounters::tam_lo_outgoing(p,damage,now) }
pub(crate) fn lam_lang_exp_multiplier(state:&AppState,p:&crate::state::OnlinePlayer,now:i64)->f64{encounters::lam_lang_exp_multiplier(state,p,now)}
pub(crate) fn lam_lang_loot_multiplier(state:&AppState,p:&crate::state::OnlinePlayer,now:i64)->f64{encounters::lam_lang_loot_multiplier(state,p,now)}
pub(crate) fn linh_thu_incoming(room:&MapRoom,target:&str,damage:f64,now:i64)->f64{encounters::linh_thu_incoming(room,target,damage,now)}
pub(crate) fn linh_thu_absorb(p:&mut crate::state::OnlinePlayer,damage:f64,now:i64)->f64{encounters::linh_thu_absorb(p,damage,now)}
pub(crate) fn linh_thu_record_damage(state:&AppState,room:&mut MapRoom,a:&str,b:&str,dealt:f64,killed:bool,now:i64)->bool{encounters::linh_thu_record_damage(state,room,a,b,dealt,killed,now)}
pub(crate) fn tam_lo_incoming(p:&crate::state::OnlinePlayer,damage:f64,now:i64)->f64 { encounters::tam_lo_incoming(p,damage,now) }
pub(crate) fn tam_lo_movement(p:&crate::state::OnlinePlayer,now:i64)->f64 { encounters::tam_lo_movement(p,now) }
pub(crate) fn tam_lo_actions_blocked(p:&crate::state::OnlinePlayer,now:i64)->bool { encounters::tam_lo_actions_blocked(p,now) }
pub(crate) fn activity_enemy_snapshot(room:&MapRoom,enemy:&crate::state::EnemyInstance,now:i64)->Value { encounters::activity_enemy_snapshot(room,enemy,now) }

pub(crate) fn activity_allied(
    a: &crate::state::OnlinePlayer,
    b: &crate::state::OnlinePlayer,
) -> Option<bool> {
    encounters::activity_allied(a, b)
}

pub(crate) fn record_activity_damage(
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    dealt: f64,
    killed: bool,
    now: i64,
) {
    encounters::record_activity_damage(room, attacker, target, dealt, killed, now);
}

pub fn hit_activity_enemy(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    enemy: &str,
    damage: f64,
    now: i64,
) -> bool {
    encounters::hit(state, room, attacker, enemy, damage, now)
}

pub(crate) fn start_party_activity(
    state: &AppState,
    room: &mut MapRoom,
    players: &mut [crate::state::OnlinePlayer],
    now: i64,
) -> Value {
    encounters::start_party_huyet_xich(state, room, players, now)
}

pub(crate) fn party_recruitment_error(state:&AppState,p:&crate::state::OnlinePlayer,dungeon:&str,now:i64)->Option<&'static str>{encounters::party_recruitment_error(state,p,dungeon,now)}
pub(crate) fn start_yen_lang_party(state:&AppState,players:&mut [crate::state::OnlinePlayer],caller:&str,leader:&str,now:i64)->Value{encounters::start_yen_lang_party(state,players,caller,leader,now)}
pub(crate) fn party_dungeon_action(state:&AppState,room:&mut MapRoom,id:&str,act:&str,payload:&Value,now:i64)->Value{encounters::party_dungeon_action(state,room,id,act,payload,now)}
pub(crate) fn native_huyet_xich(p:&crate::state::OnlinePlayer)->bool{p.save["svActivity"]["nativeHuyetXich"]==true&&p.save["svActivity"]["active"]==true}
pub(crate) fn huyet_xich_portal(state:&AppState,room:&mut MapRoom,id:&str,dest:&str,now:i64)->Value{encounters::huyet_xich_portal(state,room,id,dest,now)}

pub fn companion_owner_hurt(player: &mut crate::state::OnlinePlayer, damage: f64, now: i64) {
    companions::on_hurt(player, damage, now);
}

pub fn activity_active(player: &crate::state::OnlinePlayer) -> bool {
    player.save["svActivity"]["active"] == true
}

pub fn pending_activity_warp(player: &crate::state::OnlinePlayer) -> Option<Value> {
    if player.save["hacThi"]["raidWarp"].is_object() {
        return Some(player.save["hacThi"]["raidWarp"].clone());
    }
    player.save["svActivity"]["pendingWarp"]
        .as_object()
        .map(|_| player.save["svActivity"]["pendingWarp"].clone())
}

// The transport compares the queued warp and commits this mutation with the
// destination position in its player transaction.
pub fn ack_activity_warp(player: &mut crate::state::OnlinePlayer) {
    if player.save["hacThi"]["raidWarp"].is_object() {
        player.save["hacThi"].as_object_mut().map(|h| h.remove("raidWarp"));
        return;
    }
    if let Some(object) = player.save["svActivity"].as_object_mut() {
        object.remove("pendingWarp");
    }
}

pub(crate) fn private_activity_room(map: &str, khu: u32) -> bool {
    khu >= 1_000_000
        || [
            "chien_truong",
            "tam_lo",
            "linh_thu",
            "tam_ma",
            "tam_canh",
            "lam_lang",
            "hu_thien_1",
            "hu_thien_2",
            "hu_thien_3",
            "hu_thien_4",
            "rung_mang_xa",
            "mach_dat_dong",
            "dam_lay_boss",
            "yen_lang_son",
        ]
        .contains(&map)
}

pub fn activity_entry_error(save: &Value, map: &str, khu: u32, now: i64) -> Option<String> {
    if private_activity_room(map, khu)
        && (save["svActivity"]["active"] != true
            || save["svActivity"]["map"] != map
            || save["svActivity"]["khu"].as_u64() != Some(khu as u64)
            || save["svActivity"]["end"].as_i64().unwrap_or(0) <= now)
    {
        Some("Lối vào này cần phiên hoạt động còn hiệu lực của máy chủ.".into())
    } else {
        None
    }
}

pub fn pending_stuck_warp(player: &mut crate::state::OnlinePlayer, now: i64) -> Option<Value> {
    transport::pending_stuck(player, now)
}

pub fn active_title(state: &AppState, save: &Value, now: i64) -> Option<String> {
    public_rules::active_title(state, save, now)
}

pub fn record_enemy_kill(state: &AppState, save: &mut Value, kind: &str) {
    hac_thi::record_enemy_kill(state, save, kind);
}

pub fn hac_thi_pvp(state: &AppState, room: &MapRoom, attacker: &str, target: &str, now: i64) -> Option<bool> {
    hac_thi::pvp(state, room, attacker, target, now)
}

pub fn hac_thi_knockout(state: &AppState, room: &mut MapRoom, attacker: &str, target: &str, now: i64) {
    hac_thi::knockout(state, room, attacker, target, now);
}

pub fn hac_thi_sync(state: &AppState, player: &crate::state::OnlinePlayer, now: i64) {
    hac_thi::sync_packets(state,player,now);
}

pub fn hac_thi_pick_loot(state: &AppState, room: &mut MapRoom, player: &str, payload: &Value, now: i64) -> Option<Value> {
    hac_thi::pick_loot(state, room, player, payload, now)
}

pub fn map_entry_error(state: &AppState, save: &Value, map: &str, now: i64) -> Option<String> {
    hac_thi::map_entry_error(state, save, map, now)
}

pub fn map_definition(map: &str) -> Option<Value> {
    encounters::map_definition(map)
}

pub fn recover_activity_save(state: &AppState, save: &mut Value, id: &str, now: i64) {
    encounters::recover_save(state, save, id, now);
}

pub fn activity_terrain_overrides(
    save: &Value,
    map: &str,
    now: i64,
) -> Option<Vec<(usize, usize, bool)>> {
    encounters::terrain_overrides(save, map, now)
}

pub fn movement_allowed(
    state: &AppState,
    save: &Value,
    map: &str,
    x: f64,
    y: f64,
    now: i64,
) -> bool {
    hac_thi::movement_allowed(state, save, map, x, y, now)
        && encounters::movement_allowed(save, map, x, y, now).unwrap_or(true)
}

pub fn sect_packet(state: &AppState, record: &SectRecord, player_id: &str) -> Value {
    sect::packet(state, record, player_id)
}

pub fn tick_player(state: &AppState, player: &mut crate::state::OnlinePlayer, now: i64) -> bool {
    let title = active_title(state, &player.save, now);
    let changed = title != player.danh_hieu;
    player.danh_hieu = title;
    let seasonal = public_events::mark_presence(state, player, now);
    let raid = hac_thi::tick_player(state, player, now);
    hac_thi::release_prison(state, player, now) || changed || seasonal || raid
}

pub fn sect_invites(state: &AppState, player_id: &str) -> Vec<Value> {
    sect::pending_invites(state, player_id)
}

pub fn sect_task_state(state: &AppState, player: &crate::state::OnlinePlayer) -> Value {
    sect::task_state(state, player)
}

pub(crate) fn market_item_error(state: &AppState, item: &str) -> Option<&'static str> {
    market::tradable(state, item).err()
}

pub(crate) fn can_add_item(state: &AppState, save: &Value, item: &str, qty: u32) -> bool {
    public_rules::can_add(state, save, item, qty)
}

pub(crate) fn apply_paid_transport(
    state: &AppState,
    player: &mut crate::state::OnlinePlayer,
    warp: &Value,
    now: i64,
) -> Result<(), Value> {
    transport::apply_paid_warp(state, player, warp, now)
}

pub(crate) fn validate_paid_transport(
    state: &AppState,
    player: &crate::state::OnlinePlayer,
    warp: &Value,
    now: i64,
) -> Result<(), Value> {
    transport::validate_paid_warp(state, player, warp, now)
}

fn skill_exists(state: &AppState, id: &str) -> bool {
    id == "loi_chuong"
        || state
            .game_data
            .get("Skills_DEFS")
            .and_then(|s| s.get(id))
            .is_some()
}

fn pref_map(state: &AppState, input: Option<&Value>) -> Value {
    let mut output = serde_json::Map::new();
    if let Some(input) = input.and_then(Value::as_object) {
        for (id, value) in input.iter().take(200) {
            if skill_exists(state, id)
                && (value.as_bool() == Some(true) || value.as_u64().unwrap_or(0) > 0)
            {
                output.insert(id.clone(), json!(1));
            }
        }
    }
    Value::Object(output)
}

fn pref_order(state: &AppState, input: Option<&Value>) -> Value {
    let Some(input) = input.and_then(Value::as_array) else {
        return Value::Null;
    };
    let mut ids = Vec::new();
    for id in input.iter().take(200).filter_map(Value::as_str) {
        if skill_exists(state, id) && !ids.contains(&json!(id)) {
            ids.push(json!(id));
        }
    }
    json!(ids)
}

fn preference(state: &AppState, save: &mut Value, cmd: &str, payload: &Value) -> Value {
    if cmd == "pref.vongCung" {
        let Some(input) = payload
            .get("vong")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 4)
        else {
            return json!({"ok":false,"why":"Vòng cung phải có bốn ô."});
        };
        let mut seen = Vec::<String>::new();
        let slots: Vec<Value> = input
            .iter()
            .map(|v| {
                match v
                    .as_str()
                    .filter(|id| skill_exists(state, id) && !seen.iter().any(|s| s == id))
                {
                    Some(id) => {
                        seen.push(id.into());
                        json!(id)
                    }
                    None => Value::Null,
                }
            })
            .collect();
        if !save.get("flags").map(Value::is_object).unwrap_or(false) {
            save["flags"] = json!({});
        }
        save["flags"]["vong_cung"] = json!(slots);
        save["activeSkills"] = json!(slots);
        return json!({"ok":true,"vong":slots});
    }
    let Some(timestamp) = payload
        .get("t")
        .and_then(Value::as_u64)
        .filter(|t| *t <= 9_007_199_254_740_991)
    else {
        return json!({"ok":false,"why":"Thời điểm tuỳ chọn không hợp lệ."});
    };
    if let Some(old) = save.get("flags").and_then(|f| f.get("thanh_chieu")) {
        if old.get("t").and_then(Value::as_u64).unwrap_or(0) > timestamp {
            return json!({"ok":true,"thanhChieu":old});
        }
    }
    let tat = pref_map(state, payload.get("tat"));
    let an = pref_map(state, payload.get("an"));
    let order = pref_order(state, payload.get("thuTu"));
    let mut combos = Vec::new();
    if let Some(bo) = payload.get("bo").and_then(Value::as_array) {
        for combo in bo.iter().take(6).filter(|v| v.is_object()) {
            let name = combo
                .get("ten")
                .and_then(Value::as_str)
                .unwrap_or("Combo")
                .chars()
                .filter(|c| !c.is_control())
                .take(14)
                .collect::<String>();
            combos.push(json!({"ten":name.trim(),"tat":pref_map(state,combo.get("tat")),"an":pref_map(state,combo.get("an")),"thuTu":pref_order(state,combo.get("thuTu"))}));
        }
    }
    if combos.is_empty() {
        combos.push(json!({"ten":"Combo 1","tat":tat,"an":an,"thuTu":order}));
    }
    let active = payload
        .get("dung")
        .and_then(Value::as_u64)
        .filter(|i| (*i as usize) < combos.len())
        .unwrap_or(0);
    combos[active as usize]["tat"] = tat.clone();
    combos[active as usize]["an"] = an.clone();
    combos[active as usize]["thuTu"] = order.clone();
    let mut targets = serde_json::Map::new();
    for kind in ["boss", "quai", "nguoi"] {
        if let Some(i) = payload
            .get("loai")
            .and_then(|v| v.get(kind))
            .and_then(Value::as_u64)
            .filter(|i| (*i as usize) < combos.len())
        {
            targets.insert(kind.into(), json!(i));
        }
    }
    let value = json!({"tat":tat,"an":an,"thuTu":order,"t":timestamp,"bo":combos,"dung":active,"loai":targets});
    if !save.get("flags").map(Value::is_object).unwrap_or(false) {
        save["flags"] = json!({});
    }
    save["flags"]["thanh_chieu"] = value.clone();
    json!({"ok":true,"thanhChieu":value})
}

fn email_status(state: &AppState, player: &crate::state::OnlinePlayer) -> Value {
    if player.id != player.user_id
        || player.tx.is_closed()
        || !state.active_sessions.contains_key(&player.user_id)
    {
        return json!({"ok":false,"code":"auth","why":"Phiên đăng nhập đã thay đổi."});
    }
    let Some(account) = state.accounts.get(&player.user_id) else {
        return json!({"ok":false,"code":"auth","why":"Không tìm thấy tài khoản."});
    };
    let address = account
        .linked_email_verified
        .then(|| account.linked_email.as_deref())
        .flatten();
    let masked = address.map(mask_email);
    json!({"ok":true,"verified":address.is_some(),"email":masked})
}

fn mask_email(address: &str) -> String {
    let Some((local, domain)) = address.split_once('@') else {
        return String::new();
    };
    let visible = local.chars().next().unwrap_or('*');
    format!("{visible}***@{domain}")
}

pub async fn handle_social_cmd(
    state: &Arc<AppState>,
    room_arc: &Arc<tokio::sync::RwLock<MapRoom>>,
    player_id: &str,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    if cmd.starts_with("tamma.") {
        return Some(tam_ma::handle(state, room_arc, player_id, cmd, payload).await);
    }
    if cmd == "sect.chat"
        && state
            .online_users
            .get(player_id)
            .is_some_and(|p| p.0 == "tam_ma")
    {
        return Some(tam_ma::handle(state, room_arc, player_id, "tamma.noi", payload).await);
    }
    if cmd.starts_with("sect.") {
        return sect::handle(state, room_arc, player_id, cmd, payload).await;
    }
    if cmd == "hacthi.ban" {
        return Some(hac_thi::handle_sale(state, room_arc, player_id, payload, AppState::now_ms()).await);
    }
    // Always take the shared market lock before a room lock. Trades involving
    // players in different rooms then observe one authoritative escrow state.
    let _market_guard = if cmd.starts_with("market.")
        || cmd == "lamlang.doi"
        || auction::handles(cmd)
        || cmd.starts_with("tanNien.")
        || cmd == "tamlo.xemTran"
    {
        Some(state.market_lock.lock().await)
    } else {
        None
    };
    let mut room = room_arc.write().await;
    let now = AppState::now_ms();
    if let Some(result) = public_events::handle_room(state, &mut room, player_id, cmd, payload, now)
    {
        return Some(result);
    }
    if let Some(result) = encounters::handle(state, &mut room, player_id, cmd, payload, now) {
        return Some(if cmd.starts_with("huthien.") {
            encounters::legacy_enrich(state, &room, player_id, result, now)
        } else if cmd.starts_with("lamlang.") {
            encounters::lam_lang_enrich(state, &room, player_id, result, now)
        } else if cmd.starts_with("tamlo.") {
            encounters::tam_lo_enrich(state, &room, player_id, cmd, result, now)
        } else {
            result
        });
    }
    let p = room.players.get_mut(player_id)?;

    if auction::handles(cmd) {
        return Some(auction::handle(state, p, cmd, payload));
    }
    if cmd.starts_with("market.") {
        return Some(market::handle(state, p, cmd, payload));
    }
    if cmd == "lamlang.doi" {
        return Some(lam_lang::handle(state, p, payload));
    }
    if cmd == "daihoi.doi" {
        return Some(crate::systems::tournament::exchange(state, p, payload));
    }
    if cmd == "daogia.buy" {
        return Some(dao_gia::handle(state, p, payload));
    }
    let now = AppState::now_ms();
    if let Some(result) = companions::handle(state, p, cmd, payload, now) {
        return Some(result);
    }
    if let Some(result) = public_rules::handle(state, p, cmd, payload, now) {
        return Some(result);
    }
    if let Some(result) = hac_thi::handle(state, p, cmd, payload, now) {
        return Some(result);
    }
    if let Some(result) = transport::handle(state, p, cmd, now) {
        return Some(result);
    }

    match cmd {
        "pref.thanhChieu" | "pref.vongCung" => Some(commit_gameplay(state, p, cmd, payload, |p| {
            preference(state, &mut p.save, cmd, payload)
        })),
        "keThu" => Some(
            json!({ "ok": true, "ds": p.save.get("keThu").filter(|v|v.is_array()).cloned().unwrap_or_else(||json!([])) }),
        ),

        "player.inspect" => Some(inspect::handle(state, &mut room, player_id, payload)),

        "gopy" => Some(feedback::handle(state, p, payload)),

        // The account-link flow calls this after its HTTP verification step.
        // Report persisted account state; never accept an email from the game client.
        "email.soat" => Some(email_status(state, p)),

        // Welfare, Giftcode, Check-in, Events
        "phucloi.diemdanh" => Some(daily_checkin::handle(state, p, payload, now)),

        "giftcode" => Some(giftcode::redeem(state, p, payload)),

        // Leaderboards (Bảng Xếp Hạng)
        "xephang.xem" | "xephang.tusi" | "vinhdanh.xem" => {
            Some(rank::handle(state, p, cmd, payload))
        }

        // Activities, Arenas, Bosses, Preferences
        "hoatdong.xem" => Some(json!({"ok":true,
            "vanTieu":crate::systems::social_competitions::convoy_activity(state,p,now)})),
        "sukien.xem" | "khaosat.gui" => Some(public_events::handle(state, p, cmd, payload, now)),
        "chienbang.xem" | "chienbang.soi" | "chienbang.danh" | "chienbang.mua" | "linhsung.xem"
        | "hacthi.dauGia" | "lamlang.xem" | "phongdia.xem" | "daiphu.thachDau" | "vetnut.muaVe" => {
            Some(
                json!({ "ok": false,"why":"Chức năng này chưa có bộ luật và trạng thái máy chủ tương ứng." }),
            )
        }

        // Acknowledging a UI-open telemetry event does not grant an item,
        // currency, progression, or imply that the underlying activity ran.
        "ui.mo" => Some(json!({"ok":true})),

        _ if cmd.starts_with("chientruong.")
            || cmd.starts_with("tamlo.")
            || cmd.starts_with("tmc.")
            || cmd.starts_with("vetnut.")
            || cmd.starts_with("linhthu.") =>
        {
            Some(json!({ "ok": false, "why": "Hoạt động này chưa mở trên máy chủ." }))
        }

        // Lệnh lạ: báo thẳng là chưa hỗ trợ thay vì giả vờ thành công
        _ => Some(json!({ "ok": false, "why": format!("Máy chủ chưa hỗ trợ: {}", cmd) })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    #[test]
    fn native_event_save_projection_never_publishes_hidden_journals() {
        for (kind, native_rift) in [("huthien", false), ("vetnut", true),("linhthu",false),("tamlo",false),("lamlang",false)] {
            let save = json!({"stones":123,"bag":{"owned":1},"svActivity":{
                "id":"event","kind":kind,"human":true,"nativeRift":native_rift,
                "nativeLinhThu":kind=="linhthu","nativeTamLo":kind=="tamlo","nativeLamLang":kind=="lamlang",
                "active":true,"stage":2,"damage":45,"lives":3,"revision":7,
                "roster":[{"id":"other","ipHash":"private"}],
                "raidLoot":[{"item":"hidden"}],"riftLoot":[{"item":"hidden"}],
                "raidFloors":[{"mobs":["hidden"]}],"trueLane":4,"return":{"map":"home"}
                ,"ltBattle":{"traps":["hidden"]},"tlBattle":{"paths":["hidden"]},"llBattle":{"targets":["hidden"]},"mobs":[{"id":"hidden"}]
            }});
            let before = save.clone();
            let public = save_for_client(&save);
            assert_eq!(save, before, "durable server state must stay intact");
            assert_eq!(public["stones"], 123);
            assert_eq!(public["bag"]["owned"], 1);
            assert_eq!(public["svActivity"]["id"], "event");
            assert_eq!(public["svActivity"]["stage"], 2);
            assert_eq!(public["svActivity"]["revision"], 7);
            for private in [
                "roster",
                "raidLoot",
                "riftLoot",
                "raidFloors",
                "trueLane",
                "return",
                "ltBattle","tlBattle","llBattle","mobs",
            ] {
                assert!(
                    public["svActivity"].get(private).is_none(),
                    "leaked {kind}/{private}"
                );
            }
        }
        let ordinary = json!({"svActivity":{"kind":"tamkiep","custom":123}});
        assert!(matches!(
            save_for_client(&ordinary),
            std::borrow::Cow::Borrowed(_)
        ));
        assert_eq!(save_for_client(&ordinary).as_ref(), &ordinary);
    }

    #[test]
    fn email_status_reads_verified_account_state_and_masks_address() {
        let state = test_support::state();
        let account = state.create_or_get_guest("email-status", &Default::default());
        let mut player = test_support::player(&state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id.clone();
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        state
            .active_sessions
            .insert(account.user_id.clone(), "fixture-session".into());

        assert_eq!(email_status(&state, &player)["verified"], false);
        {
            let mut persisted = state.accounts.get_mut(&account.user_id).unwrap();
            persisted.linked_email = Some("private.owner@example.test".into());
            persisted.linked_email_verified = true;
        }
        let response = email_status(&state, &player);
        assert_eq!(response["ok"], true);
        assert_eq!(response["verified"], true);
        assert_eq!(response["email"], "p***@example.test");
        assert!(!response.to_string().contains("private.owner"));

        state.active_sessions.remove(&account.user_id);
        assert_eq!(email_status(&state, &player)["code"], "auth");
    }

    #[tokio::test]
    async fn tournament_exchange_dispatch_uses_durable_player_commit() {
        let state = test_support::state();
        let account = state.create_or_get_guest("social-tournament-exchange", &Default::default());
        let mut player = test_support::player(&state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id.clone();
        player.x = 20.0 * 32.0 + 16.0;
        player.y = 11.0 * 32.0 + 16.0;
        player.save["flags"]["dai_hoi_diem"] = json!(100);
        let room = state.get_or_create_room(&player.map_id, player.khu);
        room.write().await.players.insert(player.id.clone(), player);

        let result = handle_social_cmd(
            &state,
            &room,
            &account.user_id,
            "daihoi.doi",
            &json!({"id":"pha_canh_dan","n":2}),
        )
        .await
        .unwrap();

        assert_eq!(result["ok"], true);
        assert_eq!(
            room.read().await.players[&account.user_id].save["bag"]["pha_canh_dan"],
            2
        );
        assert_eq!(
            state.accounts.get(&account.user_id).unwrap().save["bag"]["pha_canh_dan"],
            2
        );
    }

    #[test]
    fn preference_updates_persist_clean_values_and_reject_older_versions() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        let result = preference(
            &state,
            &mut p.save,
            "pref.thanhChieu",
            &json!({"t":200,"tat":{"hoa_cau":true,"not_a_skill":true},"an":{},"thuTu":["hoa_cau","hoa_cau","missing"],"bo":[{"ten":"Bộ \n Một","tat":{},"an":{}}],"dung":0,"loai":{"boss":0,"quai":9}}),
        );
        assert_eq!(result["ok"], true);
        assert_eq!(p.save["flags"]["thanh_chieu"]["tat"], json!({"hoa_cau":1}));
        assert_eq!(p.save["flags"]["thanh_chieu"]["thuTu"], json!(["hoa_cau"]));
        let before = p.save.clone();
        assert_eq!(
            preference(&state, &mut p.save, "pref.thanhChieu", &json!({"t":100}))["ok"],
            true
        );
        assert_eq!(p.save, before);
        assert_eq!(
            preference(
                &state,
                &mut p.save,
                "pref.vongCung",
                &json!({"vong":["hoa_cau","missing","hoa_cau",null]})
            )["ok"],
            true
        );
        assert_eq!(
            p.save["flags"]["vong_cung"],
            json!(["hoa_cau", null, null, null])
        );
    }

    #[tokio::test]
    async fn preference_dispatch_commits_before_ack_and_replays_after_restart() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        transactions::enroll(&state, &player);
        state
            .active_sessions
            .insert(player.user_id.clone(), "preference-session".into());
        let id = player.id.clone();
        let before = player.save.clone();
        let room = state.get_or_create_room(&player.map_id, player.khu);
        room.write().await.players.insert(id.clone(), player);
        let payload = json!({"rid":1,"vong":["hoa_cau",null,null,null]});

        test_support::fail_writes(&state, true);
        let failed = handle_social_cmd(&state, &room, &id, "pref.vongCung", &payload)
            .await
            .unwrap();
        assert_eq!(failed["ok"], false);
        assert_eq!(failed["applied"], false);
        assert_eq!(room.read().await.players[&id].save, before);
        assert!(
            rx.try_recv().is_err(),
            "never publish an uncommitted preference"
        );

        test_support::fail_writes(&state, false);
        let accepted = handle_social_cmd(&state, &room, &id, "pref.vongCung", &payload)
            .await
            .unwrap();
        assert_eq!(accepted["ok"], true);
        let saved = state.accounts.get(&id).unwrap().save.clone();
        assert_eq!(saved["activeSkills"], json!(["hoa_cau", null, null, null]));
        assert_eq!(room.read().await.players[&id].persisted_save(), saved);

        let restarted = test_support::restart(&state);
        restarted
            .active_sessions
            .insert(id.clone(), "preference-session".into());
        let mut player = room.read().await.players[&id].clone();
        player.save = restarted.accounts.get(&id).unwrap().save.clone();
        let restart_room = restarted.get_or_create_room(&player.map_id, player.khu);
        restart_room
            .write()
            .await
            .players
            .insert(id.clone(), player);
        assert_eq!(
            handle_social_cmd(&restarted, &restart_room, &id, "pref.vongCung", &payload)
                .await
                .unwrap(),
            accepted
        );
        let conflict = handle_social_cmd(
            &restarted,
            &restart_room,
            &id,
            "pref.vongCung",
            &json!({"rid":1,"vong":[null,null,null,null]}),
        )
        .await
        .unwrap();
        assert_eq!(conflict["ok"], false);
        assert_eq!(
            restart_room.read().await.players[&id].persisted_save(),
            saved
        );
    }
}
