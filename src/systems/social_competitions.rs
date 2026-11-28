//! Server-owned encounters for the public Vận Tiêu and Chiến Bảng protocols.
//!
//! The client exports the convoy rules, but not its rank probabilities or its
//! delivery payment table. Those two tables must be supplied by a trusted server
//! catalogue; accepting a fee without them would silently invent public rewards.
use crate::state::{vn_day, AppState, EnemyInstance, MapRoom, OnlinePlayer};
use crate::systems::combat::{add_stones, broadcast_room, push_player_state, send_to_player};
use crate::systems::inventory::{realm_at_least, record_activity_win};
use rand::Rng;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[path = "social_phong_dia.rs"]
mod phong_dia;
pub use phong_dia::{
    ack_warp as ack_territory_warp, allied as territory_allied,
    enemy_snapshot as territory_enemy_snapshot, entry_error as territory_entry_error,
    exp_multiplier as territory_exp_multiplier, hit_beacon as hit_territory_beacon,
    khu_count as territory_khu_count, pending_warp as pending_territory_warp, pvp as territory_pvp,
    suggested_khu as territory_suggested_khu, tick as tick_territory, TerritoryRegistry,
};

#[path = "social_chien_bang.rs"]
mod chien_bang;
pub(crate) use chien_bang::countdown as ladder_countdown;
pub use chien_bang::{
    ack_warp as ack_ladder_warp, active as ladder_active, pending_warp as pending_ladder_warp,
    pvp as ladder_pvp, tick as tick_ladder, LadderRegistry,
};

const CONVOY_SAVE: &str = "svVanTieu";
const CONVOY_PREFIX: &str = "van-tieu:";
const COMBAT_OFFLINE_SAVES: &str = "__combat_offline_saves";
const COMMIT_PENDING: &str = "__combat_commit_pending";

/// A lost COMMIT acknowledgement keeps the canonical state, while success
/// packets wait for the common room recovery path to confirm that state.
fn with_convoy_output<R>(room: &mut MapRoom, mutate: impl FnOnce(&mut MapRoom) -> R) -> R {
    let mut outputs = Vec::with_capacity(room.players.len());
    for (id, player) in &mut room.players {
        let (buffer, receiver) = tokio::sync::mpsc::unbounded_channel();
        let destination = std::mem::replace(&mut player.tx, buffer);
        outputs.push((id.clone(), destination, receiver));
    }
    let result = mutate(room);
    let pending = room.social_runtime.contains_key(COMMIT_PENDING);
    for (id, destination, mut receiver) in outputs {
        if let Some(player) = room.players.get_mut(&id) {
            player.tx = destination.clone();
        }
        while let Ok(packet) = receiver.try_recv() {
            if pending {
                let waiting = room.social_runtime.get_mut(COMMIT_PENDING).unwrap();
                if !waiting[&id].is_array() {
                    waiting[&id] = json!([]);
                }
                waiting[&id].as_array_mut().unwrap().push(json!(packet));
            } else {
                let _ = destination.send(packet);
            }
        }
    }
    result
}

fn mark_convoy_pending(room: &mut MapRoom) {
    room.social_runtime
        .entry(COMMIT_PENDING.into())
        .or_insert_with(|| json!({}));
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().filter(|n| n.is_finite()).unwrap_or(0.0)
}

fn rule(state: &AppState, key: &str) -> f64 {
    number(&state.world_data["VanTieu"], key)
}

fn millis(state: &AppState, key: &str) -> i64 {
    rule(state, key).max(0.0) as i64
}

fn member(state: &AppState, field: &str, value: &str) -> bool {
    state.world_data["VanTieu"][field]
        .as_array()
        .is_some_and(|values| values.iter().any(|v| v.as_str() == Some(value)))
}

fn fail(state: &AppState, code: &str) -> Value {
    json!({"ok":false,"ma":code,"why":state.world_data["VanTieu"]["LOI"][code]
        .as_str().unwrap_or("Chưa làm được.")})
}

fn flags(save: &mut Value) -> &mut Value {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    &mut save["flags"]
}

fn uses(save: &Value, key: &str, now: i64) -> u64 {
    if save["flags"]["vanTieuDay"] == vn_day(now) {
        save["flags"][key].as_u64().unwrap_or(0)
    } else {
        0
    }
}

fn record_use(save: &mut Value, key: &str, now: i64) {
    let today = vn_day(now);
    let f = flags(save);
    if f["vanTieuDay"] != today {
        f["vanTieuVan"] = json!(0);
        f["vanTieuCuop"] = json!(0);
    }
    f["vanTieuDay"] = json!(today);
    f[key] = json!(f[key].as_u64().unwrap_or(0).saturating_add(1));
}

fn convoy_rank<'a>(state: &'a AppState, id: &str) -> Option<&'a Value> {
    state.world_data["VanTieu"]["HANG"]
        .as_array()?
        .iter()
        .find(|rank| rank["id"].as_str() == Some(id))
}

fn npc_position(state: &AppState, map: &str, id: &str) -> Option<(f64, f64)> {
    let map = state.find_map_def(map)?;
    let prop = map["props"]
        .as_array()?
        .iter()
        .find(|prop| prop["id"].as_str() == Some(id))?;
    let tile = state.game_data["CONFIG"]["TILE"].as_f64().unwrap_or(32.0);
    Some((
        (prop["tx"].as_f64()? + 0.5) * tile,
        (prop["ty"].as_f64()? + 1.0) * tile,
    ))
}

fn at_npc(state: &AppState, p: &OnlinePlayer, map_key: &str, npc_key: &str, radius: f64) -> bool {
    let rules = &state.world_data["VanTieu"];
    p.map_id == rules[map_key].as_str().unwrap_or("")
        && npc_position(state, &p.map_id, rules[npc_key].as_str().unwrap_or(""))
            .is_some_and(|(x, y)| (p.x - x).hypot(p.y - y) <= radius)
}

pub fn has_convoy(p: &OnlinePlayer) -> bool {
    p.save[CONVOY_SAVE].is_object()
}

/// While towing, the public client multiplies walking speed by rank and slow.
/// Running, flying and haste must be gated by the caller while this is Some.
pub fn convoy_speed(state: &AppState, p: &OnlinePlayer) -> Option<f64> {
    convoy_rank(state, p.save[CONVOY_SAVE]["hang"].as_str()?)
        .map(|rank| number(rank, "heSo"))
        .filter(|speed| *speed > 0.0)
}

pub fn convoy_travel_error(
    state: &AppState,
    room: &MapRoom,
    p: &OnlinePlayer,
    new_map: &str,
    new_khu: u32,
) -> Option<Value> {
    if !has_convoy(p) {
        return None;
    }
    if !member(state, "TUYEN", new_map) || new_khu != p.khu {
        return Some(fail(state, "khong_tuyen"));
    }
    let cart = p.save[CONVOY_SAVE]["id"]
        .as_str()
        .and_then(|id| room.enemies.get(id));
    if cart.is_none_or(|e| e.dead || (e.x - p.x).hypot(e.y - p.y) > rule(state, "DAY_KEO")) {
        return Some(fail(state, "xe_xa"));
    }
    None
}

fn convoy_packet(
    state: &AppState,
    convoy: &Value,
    cart: &EnemyInstance,
    act: &str,
    now: i64,
) -> Value {
    let idle = convoy["idleSince"].as_i64().unwrap_or(0);
    json!({"op":"vantieu","act":act,"hang":convoy["hang"],
        "heSo":convoy_rank(state,convoy["hang"].as_str().unwrap_or(""))
            .map(|rank|number(rank,"heSo")).unwrap_or(0.0),
        "han":(convoy["until"].as_i64().unwrap_or(now)-now).max(0),
        "hp":cart.hp,"hm":cart.hp_max,
        "dung":if idle>0 {(millis(state,"DUNG_IM_MS")-(now-idle)).max(0)} else {0},
        "co":"do","cuop":convoy["robbed"]==true})
}

fn cart_instance(state: &AppState, convoy: &Value, x: f64, y: f64) -> Option<EnemyInstance> {
    let rank = convoy_rank(state, convoy["hang"].as_str()?)?;
    let max = (number(rank, "hpD") * rule(state, "D")).round();
    if max <= 0.0 {
        return None;
    }
    Some(EnemyInstance {
        id: convoy["id"].as_str()?.into(),
        enemy_type: format!("tieu_xa_{}", rank["id"].as_str()?),
        name: format!("Tiêu Xa {}", rank["ten"].as_str().unwrap_or("")),
        x,
        y,
        spawn_x: x,
        spawn_y: y,
        dir: 0,
        state: "idle".into(),
        hp: convoy["hp"].as_f64().unwrap_or(max).clamp(0.0, max),
        hp_max: max,
        atk: 0.0,
        exp: 0,
        range: 0.0,
        speed: 0.0,
        aggressive: false,
        is_boss: false,
        natural_spawn: false,
        mutant: false,
        variant_base: None,
        dead: false,
        respawn_at_ms: i64::MAX,
        aggro_target: None,
        last_attack_ms: 0,
        burn_t: 0.0,
        burn_dps: 0.0,
        poison_t: 0.0,
        poison_dps: 0.0,
        slow_t: 0.0,
        stun_t: 0.0,
        aggro_range: 0.0,
        wander_radius: 0.0,
        wander_pause: 99.0,
        leash_range: 0.0,
        hit_cooldown_ms: 99_000,
        respawn_sec: 0,
        wander_x: x,
        wander_y: y,
        next_wander_ms: i64::MAX,
    })
}

fn convoy_account_save(state: &AppState, room: &MapRoom, owner: &str) -> Option<Value> {
    let mut save = state.accounts.get(owner)?.save.clone();
    if let Some(patch) = room
        .social_runtime
        .get(COMBAT_OFFLINE_SAVES)
        .and_then(|saves| saves.get(owner))
    {
        apply_convoy_offline_patch(&mut save, patch);
    }
    Some(save)
}

fn convoy_owner_matches(state: &AppState, room: &MapRoom, convoy: &Value) -> bool {
    let Some(id) = convoy["id"]
        .as_str()
        .filter(|id| id.starts_with(CONVOY_PREFIX))
    else {
        return false;
    };
    let owner = convoy["ownerId"].as_str().unwrap_or("");
    room.players.get(owner).map_or_else(
        || {
            convoy_account_save(state, room, owner)
                .is_some_and(|save| save[CONVOY_SAVE]["id"].as_str() == Some(id))
        },
        |p| p.save[CONVOY_SAVE]["id"].as_str() == Some(id),
    )
}

/// Merge convoy-owned fields after taking the account lock. Unrelated offline
/// rewards must not be overwritten by an earlier whole-save projection.
pub(crate) fn apply_convoy_offline_patch(save: &mut Value, patch: &Value) {
    let Some(expected) = patch["convoyExpectedId"]
        .as_str()
        .filter(|id| !id.is_empty())
    else {
        return;
    };
    if save[CONVOY_SAVE]["id"].as_str() != Some(expected) {
        return;
    }
    if patch[CONVOY_SAVE].is_object() {
        save[CONVOY_SAVE] = patch[CONVOY_SAVE].clone();
    } else {
        save.as_object_mut().map(|save| save.remove(CONVOY_SAVE));
    }
    if patch["coChien"].is_string() {
        save["coChien"] = patch["coChien"].clone();
    }
}

/// Online and offline ownership projections must reach storage together.
/// An outer combat draft owns the transaction when its marker is present.
fn commit_convoy_players(
    state: &AppState,
    room: &mut MapRoom,
    mut players: Vec<OnlinePlayer>,
    offline: HashMap<String, Value>,
) -> bool {
    players.retain(|p| {
        room.players.get(&p.id).is_some_and(|old| {
            p.persisted_save() != old.persisted_save()
                || p.co_chien != old.co_chien
                || p.fly != old.fly
        })
    });
    if players.is_empty() && offline.is_empty() {
        return true;
    }
    if room
        .social_runtime
        .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        for p in players {
            room.players.insert(p.id.clone(), p);
        }
        if !offline.is_empty() {
            let staged = room
                .social_runtime
                .entry(COMBAT_OFFLINE_SAVES.into())
                .or_insert_with(|| json!({}));
            for (owner, patch) in offline {
                if !staged[&owner].is_object() {
                    staged[&owner] = json!({});
                }
                if let Some(fields) = patch.as_object() {
                    for (key, value) in fields {
                        staged[&owner][key] = value.clone();
                    }
                }
            }
        }
        return true;
    }
    let committed = state.transact_players_accounts_state(&mut players, |_, saves| {
        for (owner, patch) in offline {
            if let Some(current) = saves.get_mut(&owner) {
                apply_convoy_offline_patch(current, &patch);
            }
        }
        (json!({"ok":true}), true)
    });
    let published = match committed {
        Ok(_) => true,
        Err(error) => {
            tracing::error!(%error, "Cannot commit convoy ownership checkpoint");
            if error.published {
                mark_convoy_pending(room);
            }
            error.published
        }
    };
    if published {
        for p in players {
            room.players.insert(p.id.clone(), p);
        }
    }
    published
}

fn save_convoy(state: &AppState, room: &mut MapRoom, convoy: &Value) -> bool {
    let owner = convoy["ownerId"].as_str().unwrap_or("");
    let mut players = Vec::new();
    let mut offline = HashMap::new();
    if let Some(p) = room.players.get(owner) {
        if p.save[CONVOY_SAVE]["id"] != convoy["id"] {
            return false;
        }
        let mut p = p.clone();
        p.save[CONVOY_SAVE] = convoy.clone();
        players.push(p);
    } else if let Some(save) = convoy_account_save(state, room, owner) {
        if save[CONVOY_SAVE]["id"] == convoy["id"] {
            offline.insert(
                owner.to_string(),
                json!({"convoyExpectedId":convoy["id"],"svVanTieu":convoy}),
            );
        }
    }
    commit_convoy_players(state, room, players, offline)
}

fn finish_convoy(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    reason: &str,
    payment: i64,
) -> Option<String> {
    let mut convoy = room.social_runtime.get(id)?.clone();
    let owner = convoy["ownerId"].as_str()?.to_string();
    let mut players = Vec::new();
    let mut offline = HashMap::new();
    if let Some(p) = room.players.get(&owner) {
        if p.save[CONVOY_SAVE]["id"].as_str() == Some(id) {
            let mut p = p.clone();
            p.save.as_object_mut().map(|save| save.remove(CONVOY_SAVE));
            p.co_chien = convoy["oldFlag"].as_str().unwrap_or("").into();
            p.save["coChien"] = json!(p.co_chien);
            players.push(p);
        }
    } else if let Some(save) = convoy_account_save(state, room, &owner) {
        if save[CONVOY_SAVE]["id"].as_str() == Some(id) {
            offline.insert(
                owner.clone(),
                json!({"convoyExpectedId":id,"svVanTieu":null,"coChien":convoy["oldFlag"]}),
            );
        }
    }
    if !commit_convoy_players(state, room, players, offline) {
        convoy["finishPending"] = json!(reason);
        convoy["paymentPending"] = json!(payment);
        room.social_runtime.insert(id.into(), convoy);
        return None;
    }
    room.social_runtime.remove(id);
    room.enemies.remove(id);
    broadcast_room(room, &json!({"op":"kill","id":id,"by":"","exp":0}));
    if let Some(p) = room.players.get_mut(&owner) {
        send_to_player(
            p,
            &json!({"op":"vantieu","act":"het","ly":reason,"co":p.co_chien,"thuong":payment}),
        );
        push_player_state(p, "vantieu.het", None);
    }
    Some(owner)
}

fn receive_error(state: &AppState, p: &OnlinePlayer, now: i64) -> Option<Value> {
    let key = if has_convoy(p) {
        "da_co_tieu"
    } else if p.downed || p.hp <= 0.0 {
        "guc"
    } else if p.fly > 0 {
        "dang_bay"
    } else if !realm_at_least(p.save["realm"].as_str().unwrap_or("pham_nhan"), "truc_co_1") {
        "canh_gioi"
    } else if p.co_chien == "den" {
        "co_den"
    } else if (now + 25_200_000).rem_euclid(86_400_000) / 3_600_000 < millis(state, "GIO_MO")
        || (now + 25_200_000).rem_euclid(86_400_000) / 3_600_000 >= millis(state, "GIO_DONG")
    {
        "ngoai_gio"
    } else if uses(&p.save, "vanTieuVan", now) >= millis(state, "LUOT_VAN") as u64 {
        "het_luot_van"
    } else {
        return None;
    };
    Some(fail(state, key))
}

/// Server catalog tables. The local design publishes the missing payment and
/// rank weights in world_data; command payloads never supply either.
fn delivery_table(state: &AppState) -> Option<&serde_json::Map<String, Value>> {
    let table = state.world_data["VanTieu"]["THUONG"].as_object()?;
    let ranks = state.world_data["VanTieu"]["HANG"].as_array()?;
    if !ranks.iter().all(|rank| {
        rank["id"]
            .as_str()
            .and_then(|id| table.get(id))
            .and_then(Value::as_i64)
            .is_some_and(|n| n > 0)
    }) {
        return None;
    }
    Some(table)
}

fn roll_rank(state: &AppState) -> Option<String> {
    delivery_table(state)?;
    let weights = state.world_data["VanTieu"]["HANG_TY_LE"].as_object()?;
    let ranks = state.world_data["VanTieu"]["HANG"].as_array()?;
    let mut entries = Vec::new();
    let mut sum = 0.0;
    for rank in ranks {
        let id = rank["id"].as_str()?;
        let weight = weights
            .get(id)?
            .as_f64()
            .filter(|n| n.is_finite() && *n >= 0.0)?;
        sum += weight;
        entries.push((id, weight));
    }
    if !sum.is_finite() || sum <= 0.0 {
        return None;
    }
    let mut draw = rand::thread_rng().gen_range(0.0..sum);
    for (id, weight) in entries {
        if draw < weight {
            return Some(id.into());
        }
        draw -= weight;
    }
    None
}

fn begin_convoy(state: &AppState, room: &mut MapRoom, owner: &str, rank: &str, now: i64) -> Value {
    let Some(p) = room.players.get(owner) else {
        return fail(state, "guc");
    };
    if let Some(error) = receive_error(state, p, now) {
        return error;
    }
    if !at_npc(
        state,
        p,
        "MAP_NHAN",
        "NPC_NHAN",
        rule(state, "NHAN_HANG_TAM"),
    ) {
        return json!({"ok":false,"why":"Hãy tới Huấn Sư Huynh để nhận tiêu."});
    }
    let Some(def) = convoy_rank(state, rank) else {
        return fail(state, "khong_co_tieu");
    };
    let fee = millis(
        state,
        if uses(&p.save, "vanTieuVan", now) < millis(state, "LUOT_RE") as u64 {
            "PHI"
        } else {
            "PHI_THEM"
        },
    );
    if p.save["stones"].as_i64().unwrap_or(0) < fee {
        return fail(state, "thieu_phi");
    }
    let id = format!("{CONVOY_PREFIX}{}", state.next_loot_id());
    let convoy = json!({"kind":"convoy","id":id,"hang":rank,"ownerId":owner,"creatorId":owner,
        "oldFlag":p.co_chien,"ownerParty":p.party_id,"born":now,"until":now+millis(state,"HAN_MS"),
        "hardUntil":now+millis(state,"HAN_CUNG_MS"),"protectedUntil":0,
        "lastHit":0,"lastTick":now,"lastSend":now,"idleSince":0,"robbed":false,
        "hp":(number(def,"hpD")*rule(state,"D")).round(),"ledger":[],"buckets":{}});
    let Some(cart) = cart_instance(state, &convoy, p.x, p.y + rule(state, "XE_LUI")) else {
        return fail(state, "khong_co_tieu");
    };
    let p = room.players.get_mut(owner).unwrap();
    let committed = state.transact_player_state(p, |p| {
        add_stones(&mut p.save, -fee);
        record_use(&mut p.save, "vanTieuVan", now);
        p.save[CONVOY_SAVE] = convoy.clone();
        p.fly = 0;
        p.co_chien = "do".into();
        p.save["coChien"] = json!("do");
        (json!({"ok":true}), true)
    });
    let pending = match committed {
        Ok(_) => false,
        Err(error) if error.published => true,
        Err(error) => {
            return json!({"ok":false,"why":format!("Chưa lưu được chuyến tiêu: {error}")})
        }
    };
    if pending {
        mark_convoy_pending(room);
    }
    let p = room.players.get_mut(owner).unwrap();
    send_to_player(p, &convoy_packet(state, &convoy, &cart, "bat", now));
    push_player_state(p, "vantieu.nhan", None);
    broadcast_room(room, &json!({"op":"spawn","e":cart.to_snap_json()}));
    room.enemies.insert(id.clone(), cart);
    room.social_runtime.insert(id, convoy);
    if pending {
        json!({"ok":false,"pending":true,"applied":true,"why":"Chuyến tiêu đã ghi nhận, đang xác nhận trạng thái lưu."})
    } else {
        json!({"ok":true,"phi":fee})
    }
}

fn deliver_convoy(state: &AppState, room: &mut MapRoom, owner: &str, now: i64) -> Value {
    let Some(p) = room.players.get(owner) else {
        return fail(state, "khong_co_tieu");
    };
    let Some(id) = p.save[CONVOY_SAVE]["id"].as_str().map(str::to_owned) else {
        return fail(state, "khong_co_tieu");
    };
    let Some(convoy) = room.social_runtime.get(&id) else {
        return fail(state, "khong_co_tieu");
    };
    if convoy["ownerId"] != owner || convoy["until"].as_i64().unwrap_or(0) <= now {
        return fail(state, "khong_co_tieu");
    }
    if p.downed || p.hp <= 0.0 {
        return fail(state, "guc");
    }
    if !at_npc(state, p, "MAP_GIAO", "NPC_GIAO", rule(state, "GIAO_NGUOI")) {
        return fail(state, "chua_toi");
    }
    let Some((nx, ny)) = npc_position(
        state,
        &p.map_id,
        state.world_data["VanTieu"]["NPC_GIAO"]
            .as_str()
            .unwrap_or(""),
    ) else {
        return fail(state, "chua_toi");
    };
    if room
        .enemies
        .get(&id)
        .is_none_or(|cart| cart.dead || (cart.x - nx).hypot(cart.y - ny) > rule(state, "GIAO_XE"))
    {
        return fail(state, "xe_chua_toi");
    }
    let rank = convoy["hang"].as_str().unwrap_or("");
    let Some(reward) = delivery_table(state)
        .and_then(|table| table.get(rank))
        .and_then(Value::as_i64)
    else {
        return json!({"ok":false,"why":"Chưa có bảng thưởng Vận Tiêu để quyết toán chuyến hàng."});
    };
    let original = convoy["creatorId"] == owner && convoy["robbed"] != true;
    let old_flag = convoy["oldFlag"].as_str().unwrap_or("").to_string();
    let drop_rate = state.world_data["VanTieu"]["TY_LE_DO_ROI"][rank]
        .as_f64()
        .unwrap_or(0.0)
        .clamp(0.0, 1.0);
    let drops: Vec<&str> = state.world_data["VanTieu"]["DO_ROI"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|id| state.game_data["ITEMS"].get(*id).is_some())
        .collect();
    let drop = if !drops.is_empty() && rand::random::<f64>() < drop_rate {
        Some(drops[rand::thread_rng().gen_range(0..drops.len())].to_string())
    } else {
        None
    };
    let p = room.players.get_mut(owner).unwrap();
    if drop
        .as_ref()
        .is_some_and(|id| !crate::systems::social_activities::can_add_item(state, &p.save, id, 1))
    {
        return json!({"ok":false,"why":"Túi đã đầy, hãy dọn chỗ trước khi giao tiêu."});
    }
    let result = state.transact_player_state(p, |p| {
        add_stones(&mut p.save, reward);
        if let Some(id) = &drop {
            crate::systems::combat::add_bag_item(&mut p.save, id, 1);
        }
        flags(&mut p.save)["vanTieuGiao"] = json!(p.save["flags"]["vanTieuGiao"]
            .as_u64()
            .unwrap_or(0)
            .saturating_add(1));
        if original {
            flags(&mut p.save)["vanTieuTuNhanLt"] = json!(p.save["flags"]["vanTieuTuNhanLt"]
                .as_i64()
                .unwrap_or(0)
                .saturating_add(reward));
        }
        let seed = record_activity_win(p, "convoy", now);
        crate::systems::inventory::record_quest_convoy_delivery(&mut p.save, rank);
        p.save.as_object_mut().map(|save| save.remove(CONVOY_SAVE));
        p.co_chien = old_flag;
        p.save["coChien"] = json!(p.co_chien);
        (
            json!({"ok":true,"thuong":reward,"seed":seed,"roi":drop}),
            true,
        )
    });
    let result = match result {
        Ok(result) => result,
        Err(error) if error.published => {
            // The account already contains payment and no longer owns the cart.
            // Retaining runtime here would resurrect a second payable delivery.
            mark_convoy_pending(room);
            finish_convoy(state, room, &id, "giao", reward);
            return json!({"ok":false,"pending":true,"applied":true,"why":"Quyết toán đã ghi nhận, đang xác nhận trạng thái lưu."});
        }
        Err(error) => return json!({"ok":false,"why":format!("Chưa lưu được quyết toán: {error}")}),
    };
    finish_convoy(state, room, &id, "giao", reward);
    result
}

pub async fn handle(
    state: &Arc<AppState>,
    room: &Arc<RwLock<MapRoom>>,
    player: &str,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    if cmd.starts_with("phongdia.") {
        return Some(
            phong_dia::handle(state, room, player, cmd, payload, AppState::now_ms()).await,
        );
    }
    if cmd.starts_with("chienbang.") {
        return Some(
            chien_bang::handle(state, room, player, cmd, payload, AppState::now_ms()).await,
        );
    }
    if !cmd.starts_with("vantieu.") {
        return None;
    }
    let now = AppState::now_ms();
    let mut room = room.write().await;
    if !room.players.contains_key(player) {
        return Some(fail(state, "guc"));
    }
    if !matches!(cmd, "vantieu.nhan" | "vantieu.giao" | "vantieu.bo") {
        return None;
    }
    if !crate::systems::combat::flush_pending_combat(state, &mut room) {
        return Some(
            json!({"ok":false,"pending":true,"why":"Đang xác nhận trạng thái lưu, hãy thử lại sau."}),
        );
    }
    let result = with_convoy_output(&mut room, |room| match cmd {
        "vantieu.nhan" => match roll_rank(state) {
            Some(rank) => begin_convoy(state, room, player, &rank, now),
            None => {
                json!({"ok":false,"why":"Vận Tiêu chưa có đủ bảng thưởng và hạng hàng để mở chuyến."})
            }
        },
        "vantieu.giao" => deliver_convoy(state, room, player, now),
        "vantieu.bo" => {
            let id = room.players[player].save[CONVOY_SAVE]["id"]
                .as_str()
                .map(str::to_owned);
            if let Some(id) = id.filter(|id| {
                room.social_runtime
                    .get(id)
                    .is_some_and(|v| v["ownerId"] == player)
            }) {
                if finish_convoy(state, room, &id, "bo", 0).is_some() {
                    json!({"ok":true})
                } else {
                    json!({"ok":false,"why":"Chưa lưu được kết thúc chuyến tiêu, hãy thử lại."})
                }
            } else {
                fail(state, "khong_co_tieu")
            }
        }
        _ => unreachable!(),
    });
    if room.social_runtime.contains_key(COMMIT_PENDING) && result["ok"] == true {
        Some(
            json!({"ok":false,"pending":true,"applied":true,"why":"Thay đổi đã ghi nhận, đang xác nhận trạng thái lưu."}),
        )
    } else {
        Some(result)
    }
}

fn rob_error(
    state: &AppState,
    room: &MapRoom,
    attacker: &str,
    convoy: &Value,
    now: i64,
) -> Option<Value> {
    let Some(p) = room.players.get(attacker) else {
        return Some(fail(state, "guc"));
    };
    let owner = convoy["ownerId"].as_str().unwrap_or("");
    let key = if owner == attacker {
        "chinh_chu"
    } else if p.downed || p.hp <= 0.0 || has_convoy(p) {
        "dang_tai"
    } else if member(state, "CAM_CUOP", &room.map_id)
        || p.party_id.as_deref().is_some_and(|id| {
            room.players
                .get(owner)
                .map(|other| other.party_id.as_deref() == Some(id))
                .unwrap_or_else(|| convoy["ownerParty"].as_str() == Some(id))
        })
    {
        "cam_cuop"
    } else if !realm_at_least(p.save["realm"].as_str().unwrap_or("pham_nhan"), "truc_co_1") {
        "chua_truc_co"
    } else if p.co_chien.is_empty() || p.co_chien == "do" {
        "can_co"
    } else if uses(&p.save, "vanTieuCuop", now) >= millis(state, "LUOT_CUOP") as u64 {
        "het_luot_cuop"
    } else if convoy["protectedUntil"].as_i64().unwrap_or(0) > now {
        "bao_ho"
    } else {
        return None;
    };
    Some(fail(state, key))
}

fn take_convoy(
    state: &AppState,
    room: &mut MapRoom,
    mut convoy: Value,
    winner: &str,
    now: i64,
) -> bool {
    let id = convoy["id"].as_str().unwrap_or("").to_string();
    let old_owner = convoy["ownerId"].as_str().unwrap_or("").to_string();
    let Some(mut p) = room.players.get(winner).cloned() else {
        return false;
    };
    if old_owner == winner {
        return false;
    }
    let mut players = Vec::new();
    let mut offline = HashMap::new();
    if let Some(mut old) = room.players.get(&old_owner).cloned() {
        if old.save[CONVOY_SAVE]["id"] == convoy["id"] {
            old.save
                .as_object_mut()
                .map(|save| save.remove(CONVOY_SAVE));
            old.co_chien = convoy["oldFlag"].as_str().unwrap_or("").into();
            old.save["coChien"] = json!(old.co_chien);
            players.push(old);
        }
    } else if let Some(save) = convoy_account_save(state, room, &old_owner) {
        if save[CONVOY_SAVE]["id"] == convoy["id"] {
            offline.insert(old_owner.clone(), json!({"convoyExpectedId":convoy["id"],"svVanTieu":null,"coChien":convoy["oldFlag"]}));
        }
    }
    convoy["ownerId"] = json!(winner);
    convoy["ownerParty"] = json!(p.party_id);
    convoy["oldFlag"] = json!(p.co_chien);
    convoy["robbed"] = json!(true);
    convoy["until"] = json!(convoy["until"]
        .as_i64()
        .unwrap_or(now)
        .max(now + millis(state, "HAN_TOI_THIEU_SAU_DOI_MS"))
        .min(convoy["hardUntil"].as_i64().unwrap_or(now)));
    convoy["protectedUntil"] = json!(now + millis(state, "BAO_HO_MS"));
    convoy["lastHit"] = json!(now);
    convoy["idleSince"] = json!(0);
    convoy["ledger"] = json!([]);
    convoy["buckets"] = json!({});
    record_use(&mut p.save, "vanTieuCuop", now);
    p.co_chien = "do".into();
    p.save["coChien"] = json!("do");
    p.fly = 0;
    if let Some(cart) = room.enemies.get(&id) {
        convoy["hp"] = json!(cart.hp_max);
    }
    p.save[CONVOY_SAVE] = convoy.clone();
    players.push(p);
    if !commit_convoy_players(state, room, players, offline) {
        return false;
    }
    if let Some(p) = room.players.get_mut(&old_owner) {
        send_to_player(
            p,
            &json!({"op":"vantieu","act":"het","ly":"cuop","co":p.co_chien}),
        );
        push_player_state(p, "vantieu.cuop", None);
    }
    if let Some(cart) = room.enemies.get_mut(&id) {
        cart.hp = cart.hp_max;
        if let Some(p) = room.players.get(winner) {
            send_to_player(p, &convoy_packet(state, &convoy, cart, "bat", now));
        }
    }
    if let Some(p) = room.players.get_mut(winner) {
        push_player_state(p, "vantieu.cuop", None);
    }
    room.social_runtime.insert(id, convoy);
    true
}

/// Returns true for every convoy target, including rejected hits. Such targets
/// must never reach ordinary monster death, XP, loot or status processing.
pub fn hit_convoy(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    id: &str,
    damage: f64,
    now: i64,
) -> bool {
    if !room
        .enemies
        .get(id)
        .is_some_and(|enemy| enemy.enemy_type.starts_with("tieu_xa_"))
    {
        return false;
    }
    with_convoy_output(room, |room| {
        hit_convoy_inner(state, room, attacker, id, damage, now)
    })
}

fn hit_convoy_inner(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    id: &str,
    damage: f64,
    now: i64,
) -> bool {
    let is_cart = room
        .enemies
        .get(id)
        .is_some_and(|e| e.enemy_type.starts_with("tieu_xa_"));
    if !is_cart {
        return false;
    }
    let Some(mut convoy) = room.social_runtime.remove(id) else {
        return true;
    };
    if convoy["kind"] != "convoy" {
        room.social_runtime.insert(id.into(), convoy);
        return true;
    }
    if !convoy_owner_matches(state, room, &convoy) {
        room.social_runtime.insert(id.into(), convoy);
        finish_convoy(state, room, id, "vo", 0);
        return true;
    }
    if let Some(error) = rob_error(state, room, attacker, &convoy, now) {
        if let Some(p) = room.players.get(attacker) {
            send_to_player(p, &json!({"op":"toast","text":error["why"]}));
        }
        room.social_runtime.insert(id.into(), convoy);
        return true;
    }
    if !damage.is_finite() || damage <= 0.0 || convoy["until"].as_i64().unwrap_or(0) <= now {
        room.social_runtime.insert(id.into(), convoy);
        return true;
    }
    let before = convoy.clone();
    let cart_before = room.enemies.get(id).cloned();
    let dps = rule(state, "KEP_DPS");
    let capacity = dps * rule(state, "KEP_BURST_S");
    let old = &convoy["buckets"][attacker];
    let balance = old["tokens"].as_f64().unwrap_or(capacity)
        + (now - old["t"].as_i64().unwrap_or(now)).max(0) as f64 * dps / 1000.0;
    let actual = damage
        .min(balance.min(capacity))
        .max(0.0)
        .min(room.enemies.get(id).map(|e| e.hp).unwrap_or(0.0));
    convoy["buckets"][attacker] = json!({"t":now,"tokens":(balance.min(capacity)-actual).max(0.0)});
    if actual <= 0.0 {
        room.social_runtime.insert(id.into(), convoy);
        return true;
    }
    let window = millis(state, "CUA_SO_MS");
    let mut ledger = convoy["ledger"].as_array().cloned().unwrap_or_default();
    ledger.retain(|hit| hit["t"].as_i64().unwrap_or(0) > now - window);
    ledger.push(json!({"by":attacker,"t":now,"d":actual}));
    convoy["ledger"] = json!(ledger);
    convoy["lastHit"] = json!(now);
    let defeated = if let Some(cart) = room.enemies.get_mut(id) {
        cart.hp = (cart.hp - actual).max(0.0);
        convoy["hp"] = json!(cart.hp);
        cart.hp <= 0.0
    } else {
        false
    };
    let committed = if defeated {
        let mut scores = HashMap::<String, (f64, i64)>::new();
        for hit in ledger {
            let Some(by) = hit["by"].as_str() else {
                continue;
            };
            if rob_error(state, room, by, &convoy, now).is_some() {
                continue;
            }
            let entry = scores
                .entry(by.into())
                .or_insert((0.0, hit["t"].as_i64().unwrap_or(now)));
            entry.0 += number(&hit, "d");
        }
        let winner = scores
            .into_iter()
            .max_by(|(a, x), (b, y)| {
                x.0.total_cmp(&y.0)
                    .then_with(|| y.1.cmp(&x.1))
                    .then_with(|| b.cmp(a))
            })
            .map(|(id, _)| id);
        if let Some(winner) = winner {
            take_convoy(state, room, convoy, &winner, now)
        } else {
            room.social_runtime.insert(id.into(), convoy);
            finish_convoy(state, room, id, "vo", 0).is_some()
        }
    } else {
        let committed = save_convoy(state, room, &convoy);
        if committed {
            room.social_runtime.insert(id.into(), convoy);
        }
        committed
    };
    if !committed {
        room.social_runtime.insert(id.into(), before);
        if let Some(cart) = cart_before {
            room.enemies.insert(id.into(), cart);
        }
        return true;
    }
    broadcast_room(
        room,
        &json!({"op":"hit","id":id,"dmg":actual.round() as i64,"by":attacker}),
    );
    true
}

/// Migrate the existing cart through a validated route exit. The player is
/// removed from `room.players` by the caller before this helper is invoked.
pub(crate) fn departure_save(
    room: &MapRoom,
    p: &OnlinePlayer,
    new_map: &str,
    new_khu: u32,
    now: i64,
) -> Value {
    let mut save = p.persisted_save();
    if let Some(id) = p.save[CONVOY_SAVE]["id"].as_str() {
        if let Some(current) = room.social_runtime.get(id) {
            let mut convoy = current.clone();
            if let Some(cart) = room.enemies.get(id) {
                convoy["hp"] = json!(cart.hp);
            }
            convoy["lastTick"] = json!(now);
            convoy["destination"] = json!({"map":new_map,"khu":new_khu});
            save[CONVOY_SAVE] = convoy;
        }
    }
    save
}

pub fn depart(room: &mut MapRoom, p: &mut OnlinePlayer, new_map: &str, new_khu: u32, now: i64) {
    let Some(id) = p.save[CONVOY_SAVE]["id"].as_str().map(str::to_owned) else {
        return;
    };
    let save = departure_save(room, p, new_map, new_khu, now);
    if room.social_runtime.remove(&id).is_some() {
        room.enemies.remove(&id);
        p.save[CONVOY_SAVE] = save[CONVOY_SAVE].clone();
        broadcast_room(room, &json!({"op":"kill","id":id,"by":"","exp":0}));
    }
}

/// Restore the same cart, HP, damage ledger and deadlines in the destination.
/// Call after inserting a player, including on an authenticated reconnect.
pub fn arrive(state: &AppState, room: &mut MapRoom, owner: &str, now: i64) {
    if !room.players.get(owner).is_some_and(has_convoy) {
        return;
    }
    with_convoy_output(room, |room| arrive_inner(state, room, owner, now));
}

fn arrive_inner(state: &AppState, room: &mut MapRoom, owner: &str, now: i64) {
    let Some(p) = room.players.get(owner) else {
        return;
    };
    let mut convoy = p.save[CONVOY_SAVE].clone();
    if !convoy.is_object() {
        return;
    }
    let Some(id) = convoy["id"].as_str().map(str::to_owned) else {
        return;
    };
    if convoy["ownerId"] != owner || !id.starts_with(CONVOY_PREFIX) {
        return;
    }
    if let Some(current) = room.social_runtime.get(&id) {
        if current["ownerId"] != owner {
            let old_flag = convoy["oldFlag"].as_str().unwrap_or("").to_string();
            if let Some(p) = room.players.get_mut(owner) {
                p.save.as_object_mut().map(|save| save.remove(CONVOY_SAVE));
                p.co_chien = old_flag;
                p.save["coChien"] = json!(p.co_chien);
                send_to_player(
                    p,
                    &json!({"op":"vantieu","act":"het","ly":"cuop","co":p.co_chien}),
                );
                push_player_state(p, "vantieu.reconnect", None);
            }
        } else {
            let current = current.clone();
            if let Some(cart) = room.enemies.get(&id) {
                send_to_player(p, &convoy_packet(state, &current, cart, "st", now));
            }
            if let Some(p) = room.players.get_mut(owner) {
                p.save[CONVOY_SAVE] = current;
                p.co_chien = "do".into();
                p.save["coChien"] = json!("do");
                p.fly = 0;
            }
        }
        return;
    }
    let expired = convoy["until"].as_i64().unwrap_or(0) <= now
        || convoy["hardUntil"].as_i64().unwrap_or(0) <= now;
    if expired || !member(state, "TUYEN", &room.map_id) {
        room.social_runtime.insert(id.clone(), convoy);
        finish_convoy(
            state,
            room,
            &id,
            if expired { "het_gio" } else { "roi_tuyen" },
            0,
        );
        return;
    }
    convoy["lastTick"] = json!(now);
    convoy["idleSince"] = json!(0);
    let Some(cart) = cart_instance(state, &convoy, p.x, p.y + rule(state, "XE_LUI")) else {
        return;
    };
    send_to_player(p, &convoy_packet(state, &convoy, &cart, "st", now));
    broadcast_room(room, &json!({"op":"spawn","e":cart.to_snap_json()}));
    room.enemies.insert(id.clone(), cart);
    room.social_runtime.insert(id, convoy.clone());
    if let Some(p) = room.players.get_mut(owner) {
        p.co_chien = "do".into();
        p.save["coChien"] = json!("do");
        p.fly = 0;
        p.save[CONVOY_SAVE] = convoy;
    }
}

pub fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    if !room
        .social_runtime
        .values()
        .any(|value| value["kind"] == "convoy")
    {
        return;
    }
    with_convoy_output(room, |room| tick_inner(state, room, now));
}

fn tick_inner(state: &AppState, room: &mut MapRoom, now: i64) {
    let ids: Vec<String> = room
        .social_runtime
        .iter()
        .filter(|(_, v)| v["kind"] == "convoy")
        .map(|(id, _)| id.clone())
        .collect();
    for id in ids {
        let Some(mut convoy) = room.social_runtime.remove(&id) else {
            continue;
        };
        if let Some(reason) = convoy["finishPending"].as_str().map(str::to_string) {
            let payment = convoy["paymentPending"].as_i64().unwrap_or(0);
            room.social_runtime.insert(id.clone(), convoy);
            finish_convoy(state, room, &id, &reason, payment);
            continue;
        }
        let before = convoy.clone();
        let cart_before = room.enemies.get(&id).cloned();
        let owner = convoy["ownerId"].as_str().unwrap_or("").to_string();
        if !convoy_owner_matches(state, room, &convoy) {
            room.social_runtime.insert(id.clone(), convoy);
            finish_convoy(state, room, &id, "vo", 0);
            continue;
        }
        let mut reason = None;
        let mut packet = None;
        if now >= convoy["until"].as_i64().unwrap_or(0)
            || now >= convoy["hardUntil"].as_i64().unwrap_or(0)
        {
            reason = Some("het_gio");
        }
        if !member(state, "TUYEN", &room.map_id) {
            reason = Some("roi_tuyen");
        }
        let dt = (now - convoy["lastTick"].as_i64().unwrap_or(now)).clamp(0, 1000) as f64 / 1000.0;
        convoy["lastTick"] = json!(now);
        let position = room
            .players
            .get(&owner)
            .filter(|p| !p.downed && p.hp > 0.0)
            .map(|p| (p.x, p.y));
        if let Some(p) = room.players.get(&owner) {
            convoy["ownerParty"] = json!(p.party_id);
        }
        if let Some(cart) = room.enemies.get_mut(&id) {
            if let Some((x, y)) =
                position.filter(|(x, y)| (cart.x - x).hypot(cart.y - y) <= rule(state, "DAY_KEO"))
            {
                convoy["idleSince"] = json!(0);
                let dx = x - cart.x;
                let dy = y - cart.y;
                let distance = dx.hypot(dy);
                if distance > rule(state, "XE_LUI") {
                    let nx = x - dx / distance * rule(state, "XE_LUI");
                    let ny = y - dy / distance * rule(state, "XE_LUI");
                    cart.dir = if dx.abs() > dy.abs() {
                        if dx < 0.0 {
                            1
                        } else {
                            2
                        }
                    } else if dy < 0.0 {
                        3
                    } else {
                        0
                    };
                    cart.x = nx;
                    cart.y = ny;
                    cart.state = "walk".into();
                } else {
                    cart.state = "idle".into();
                }
            } else {
                cart.state = "idle".into();
                if convoy["idleSince"].as_i64().unwrap_or(0) == 0 {
                    convoy["idleSince"] = json!(now);
                }
                if now - convoy["idleSince"].as_i64().unwrap_or(now) >= millis(state, "DUNG_IM_MS")
                {
                    reason = Some("bo_xa");
                }
            }
            if now - convoy["lastHit"].as_i64().unwrap_or(0) >= millis(state, "HOI_SAU_S") * 1000 {
                let rate = rule(
                    state,
                    if member(state, "CAM_CUOP", &room.map_id) {
                        "HOI_AN_TOAN_DPS"
                    } else {
                        "HOI_DPS"
                    },
                );
                cart.hp = (cart.hp + rate * dt).min(cart.hp_max);
            }
            convoy["hp"] = json!(cart.hp);
            if now - convoy["lastSend"].as_i64().unwrap_or(0) >= 1000 {
                packet = Some(convoy_packet(state, &convoy, cart, "st", now));
                convoy["lastSend"] = json!(now);
            }
        } else {
            reason = Some("vo");
        }
        if let Some(reason) = reason {
            room.social_runtime.insert(id.clone(), convoy);
            finish_convoy(state, room, &id, reason, 0);
        } else if save_convoy(state, room, &convoy) {
            room.social_runtime.insert(id.clone(), convoy);
            if let (Some(p), Some(packet)) = (room.players.get(&owner), packet) {
                send_to_player(p, &packet);
            }
        } else {
            room.social_runtime.insert(id.clone(), before);
            if let Some(cart) = cart_before {
                room.enemies.insert(id, cart);
            }
        }
    }
}

pub fn convoy_activity(state: &AppState, player: &OnlinePlayer, now: i64) -> Value {
    let table = delivery_table(state)
        .map(|table| Value::Object(table.clone()))
        .unwrap_or(Value::Null);
    json!({"thuong":table,"luotCon":(millis(state,"LUOT_VAN") as u64).saturating_sub(uses(&player.save,"vanTieuVan",now)),
        "cuopCon":(millis(state,"LUOT_CUOP") as u64).saturating_sub(uses(&player.save,"vanTieuCuop",now)),
        "dangTai":has_convoy(player)})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    fn daytime() -> i64 {
        chrono::DateTime::parse_from_rfc3339("2026-11-27T12:00:00+07:00")
            .unwrap()
            .timestamp_millis()
    }

    /// These are deliberately test-only numbers, not inferred public rewards.
    fn configured_state() -> Arc<AppState> {
        let mut state = test_support::state();
        let data = &mut Arc::get_mut(&mut state).unwrap().world_data["VanTieu"];
        data["THUONG"] = json!({"trang":501,"luc":502,"do":503,"vang":504});
        data["HANG_TY_LE"] = json!({"trang":1,"luc":0,"do":0,"vang":0});
        state
    }

    async fn ready(state: &Arc<AppState>) -> Arc<RwLock<MapRoom>> {
        let map = state.world_data["VanTieu"]["MAP_NHAN"].as_str().unwrap();
        let room = state.get_or_create_room(map, 1);
        let mut p = test_support::player(state);
        p.map_id = map.into();
        (p.x, p.y) = npc_position(state, map, "ly_thanh").unwrap();
        p.save["realm"] = json!("truc_co_1");
        p.save["stones"] = json!(10_000);
        p.co_chien = "lam".into();
        account(state, &p);
        let mut r = room.write().await;
        r.enemies.clear();
        r.players.insert(p.id.clone(), p);
        drop(r);
        room
    }

    async fn transfer(
        state: &Arc<AppState>,
        from: &Arc<RwLock<MapRoom>>,
        map: &str,
        now: i64,
    ) -> Arc<RwLock<MapRoom>> {
        let mut r = from.write().await;
        let mut p = r.players.remove("test-player").unwrap();
        depart(&mut r, &mut p, map, 1, now);
        drop(r);
        p.map_id = map.into();
        p.map_epoch += 1;
        if map == "bat_quai_thach_phan" {
            (p.x, p.y) = npc_position(state, map, "huyet_anh_khach").unwrap();
        }
        let next = state.get_or_create_room(map, 1);
        let mut r = next.write().await;
        r.enemies.clear();
        r.players.insert(p.id.clone(), p);
        arrive(state, &mut r, "test-player", now);
        drop(r);
        next
    }

    fn robber(state: &Arc<AppState>, id: &str) -> OnlinePlayer {
        let mut p = test_support::player(state);
        p.id = id.into();
        p.user_id = id.into();
        p.save["realm"] = json!("truc_co_1");
        p.co_chien = "luc".into();
        account(state, &p);
        p
    }

    fn account(state: &Arc<AppState>, p: &OnlinePlayer) {
        state.accounts.insert(
            p.user_id.clone(),
            crate::state::AccountRecord {
                user_id: p.user_id.clone(),
                username: p.name.clone(),
                email: String::new(),
                linked_email: None,
                linked_email_verified: false,
                recovery_code: None,
                password_hash: String::new(),
                token: format!("test-token-{}", p.id),
                guest: true,
                has_char: true,
                appearance: p.appearance.clone(),
                save: p.persisted_save(),
                map_id: p.map_id.clone(),
                khu: p.khu,
                x: p.x,
                y: p.y,
                dir: p.dir,
            },
        );
        state.try_save_accounts().unwrap();
    }

    #[tokio::test]
    async fn absent_private_tables_never_charge_or_create_a_cart() {
        let mut state = test_support::state();
        Arc::get_mut(&mut state).unwrap().world_data["VanTieu"]["THUONG"] = Value::Null;
        let room = ready(&state).await;
        let response = handle(
            &state,
            &room,
            "test-player",
            "vantieu.nhan",
            &json!({"hang":"vang","thuong":999999}),
        )
        .await
        .unwrap();
        assert_eq!(response["ok"], false);
        let r = room.read().await;
        assert_eq!(r.players["test-player"].save["stones"], 10_000);
        assert!(!has_convoy(&r.players["test-player"]));
        assert!(r.enemies.is_empty());
        assert!(r.social_runtime.is_empty());
    }

    #[tokio::test]
    async fn authoritative_receive_fees_daily_cap_and_rejection_are_atomic() {
        let state = configured_state();
        let room = ready(&state).await;
        let now = daytime();
        let mut r = room.write().await;
        let p = r.players.get_mut("test-player").unwrap();
        p.fly = 1;
        assert_eq!(
            begin_convoy(&state, &mut r, "test-player", "vang", now)["ma"],
            "dang_bay"
        );
        assert_eq!(r.players["test-player"].save["stones"], 10_000);
        r.players.get_mut("test-player").unwrap().fly = 0;
        for n in 0..6 {
            let response = begin_convoy(&state, &mut r, "test-player", "vang", now + n * 1000);
            assert_eq!(response["ok"], true);
            assert_eq!(response["phi"], if n < 3 { 400 } else { 1000 });
            let id = r.players["test-player"].save[CONVOY_SAVE]["id"]
                .as_str()
                .unwrap()
                .to_string();
            assert_eq!(r.enemies[&id].hp_max, 3240.0);
            assert_eq!(convoy_speed(&state, &r.players["test-player"]), Some(0.74));
            assert_eq!(r.players["test-player"].co_chien, "do");
            assert_eq!(
                begin_convoy(&state, &mut r, "test-player", "trang", now)["ma"],
                "da_co_tieu"
            );
            finish_convoy(&state, &mut r, &id, "bo", 0);
            assert_eq!(r.players["test-player"].co_chien, "lam");
        }
        assert_eq!(r.players["test-player"].save["stones"], 5800);
        assert_eq!(
            begin_convoy(&state, &mut r, "test-player", "trang", now)["ma"],
            "het_luot_van"
        );
        assert_eq!(
            begin_convoy(&state, &mut r, "test-player", "trang", now + 86_400_000)["phi"],
            400
        );
        assert_eq!(
            uses(
                &r.players["test-player"].save,
                "vanTieuVan",
                now + 86_400_000
            ),
            1
        );
    }

    #[tokio::test]
    async fn convoy_quest_delivery_credits_wait_for_commit_and_survive_restart() {
        let state = configured_state();
        let room = ready(&state).await;
        let now = daytime();
        {
            let mut r = room.write().await;
            let p = r.players.get_mut("test-player").unwrap();
            p.save["stage"] = json!(25);
            account(&state, p);
            assert_eq!(
                begin_convoy(&state, &mut r, "test-player", "do", now)["ok"],
                true
            );
        }
        let destination = transfer(&state, &room, "bat_quai_thach_phan", now + 5000).await;
        let mut r = destination.write().await;
        let before = r.players["test-player"].save.clone();
        test_support::fail_writes(&state, true);
        assert_ne!(
            deliver_convoy(&state, &mut r, "test-player", now + 6000)["ok"],
            true
        );
        assert_eq!(r.players["test-player"].save, before);
        test_support::fail_writes(&state, false);
        assert_eq!(
            deliver_convoy(&state, &mut r, "test-player", now + 6000)["ok"],
            true
        );
        let after = r.players["test-player"].save.clone();
        assert_eq!(after["flags"]["van_tieu_giao"], 1);
        assert_eq!(after["flags"]["tieu_do_giao"], 1);
        let restart = test_support::restart(&state);
        let durable = restart.accounts.get("test-player").unwrap();
        assert_eq!(durable.save["flags"]["van_tieu_giao"], 1);
        assert_eq!(durable.save["flags"]["tieu_do_giao"], 1);
        assert_eq!(
            deliver_convoy(&state, &mut r, "test-player", now + 6000)["ma"],
            "khong_co_tieu"
        );
        assert_eq!(r.players["test-player"].save, after);
    }

    #[tokio::test]
    async fn route_transfer_preserves_hp_deadlines_and_real_delivery_rewards_once() {
        let state = configured_state();
        let room = ready(&state).await;
        let now = daytime();
        let id;
        {
            let mut r = room.write().await;
            r.players.get_mut("test-player").unwrap().save["seedQuest"] =
                json!({"active":true,"task":"van_tieu","daily":{},"round":0});
            assert_eq!(
                begin_convoy(&state, &mut r, "test-player", "do", now)["ok"],
                true
            );
            assert_eq!(
                deliver_convoy(&state, &mut r, "test-player", now)["ma"],
                "chua_toi"
            );
            id = r.players["test-player"].save[CONVOY_SAVE]["id"]
                .as_str()
                .unwrap()
                .to_string();
            r.enemies.get_mut(&id).unwrap().hp = 888.0;
            assert_eq!(
                convoy_travel_error(&state, &r, &r.players["test-player"], "phong_dia", 1).unwrap()
                    ["ma"],
                "khong_tuyen"
            );
        }
        let destination = transfer(&state, &room, "bat_quai_thach_phan", now + 5000).await;
        assert!(!room.read().await.enemies.contains_key(&id));
        let mut r = destination.write().await;
        assert_eq!(r.enemies[&id].hp, 888.0);
        assert_eq!(r.social_runtime[&id]["until"], now + 360000);
        assert_eq!(r.social_runtime[&id]["hardUntil"], now + 600000);
        let result = deliver_convoy(&state, &mut r, "test-player", now + 6000);
        assert_eq!(result["ok"], true);
        assert_eq!(result["thuong"], 503);
        assert_eq!(r.players["test-player"].save["stones"], 10_113);
        assert_eq!(r.players["test-player"].save["duocCong"], 3);
        assert_eq!(r.players["test-player"].save["seedQuest"]["active"], false);
        assert_eq!(
            state.accounts.get("test-player").unwrap().save["coChien"],
            "lam"
        );
        assert_eq!(
            r.players["test-player"].save["flags"]["vanTieuTuNhanLt"],
            503
        );
        assert_eq!(
            deliver_convoy(&state, &mut r, "test-player", now + 6000)["ma"],
            "khong_co_tieu"
        );
        assert!(r.social_runtime.is_empty());
        assert!(!r.enemies.contains_key(&id));
        assert!(r.loot.is_empty());
    }

    #[tokio::test]
    async fn robbery_uses_recent_damage_winner_and_never_grants_normal_monster_loot() {
        let state = configured_state();
        let origin = ready(&state).await;
        let now = daytime();
        begin_convoy(
            &state,
            &mut *origin.write().await,
            "test-player",
            "luc",
            now,
        );
        let room = transfer(&state, &origin, "mo_linh_thach", now + 1000).await;
        let mut r = room.write().await;
        let id = r.players["test-player"].save[CONVOY_SAVE]["id"]
            .as_str()
            .unwrap()
            .to_string();
        r.players
            .insert("robber-a".into(), robber(&state, "robber-a"));
        r.players
            .insert("robber-b".into(), robber(&state, "robber-b"));
        r.enemies.get_mut(&id).unwrap().hp = 50.0;
        assert!(hit_convoy(
            &state,
            &mut r,
            "robber-a",
            &id,
            30.0,
            now + 2000
        ));
        assert!(hit_convoy(
            &state,
            &mut r,
            "robber-b",
            &id,
            20.0,
            now + 2000
        ));
        assert_eq!(r.social_runtime[&id]["ownerId"], "robber-a");
        assert_eq!(r.enemies[&id].hp, 1350.0);
        assert!(!r.enemies[&id].dead);
        assert_eq!(r.players["robber-a"].co_chien, "do");
        assert_eq!(r.players["test-player"].co_chien, "lam");
        assert!(!has_convoy(&r.players["test-player"]));
        assert_eq!(uses(&r.players["robber-a"].save, "vanTieuCuop", now), 1);
        assert!(r.loot.is_empty());
        assert_eq!(r.players["robber-a"].save["exp"], 0);
        let hp = r.enemies[&id].hp;
        hit_convoy(&state, &mut r, "robber-b", &id, 999999.0, now + 3000);
        assert_eq!(r.enemies[&id].hp, hp);
        assert_eq!(r.social_runtime[&id]["protectedUntil"], now + 12000);
        crate::systems::combat::apply_status(
            &mut r,
            "robber-b",
            &id,
            &json!({"kind":"poison","time":50,"power":100}),
            100.0,
            now + 13000,
        );
        assert_eq!(r.enemies[&id].poison_t, 0.0);
        assert!(r.combat_effects.is_empty());
    }

    #[tokio::test]
    async fn self_party_red_flag_and_daily_robbery_cap_protect_cart() {
        let state = configured_state();
        let origin = ready(&state).await;
        let now = daytime();
        begin_convoy(
            &state,
            &mut *origin.write().await,
            "test-player",
            "trang",
            now,
        );
        let room = transfer(&state, &origin, "mo_linh_thach", now + 1000).await;
        let mut r = room.write().await;
        let id = r.players["test-player"].save[CONVOY_SAVE]["id"]
            .as_str()
            .unwrap()
            .to_string();
        let mut p = robber(&state, "robber");
        p.party_id = Some("party".into());
        r.players.get_mut("test-player").unwrap().party_id = Some("party".into());
        r.players.insert(p.id.clone(), p);
        for attacker in ["test-player", "robber"] {
            hit_convoy(&state, &mut r, attacker, &id, 9999.0, now + 2000);
        }
        assert_eq!(r.enemies[&id].hp, 900.0);
        r.players.get_mut("robber").unwrap().party_id = None;
        r.players.get_mut("robber").unwrap().co_chien = "do".into();
        hit_convoy(&state, &mut r, "robber", &id, 9999.0, now + 2000);
        assert_eq!(r.enemies[&id].hp, 900.0);
        let p = r.players.get_mut("robber").unwrap();
        p.co_chien = "luc".into();
        record_use(&mut p.save, "vanTieuCuop", now);
        record_use(&mut p.save, "vanTieuCuop", now);
        hit_convoy(&state, &mut r, "robber", &id, 9999.0, now + 2000);
        assert_eq!(r.enemies[&id].hp, 900.0);
        let tomorrow = now + 86_400_000;
        let convoy = r.social_runtime.get(&id).unwrap().clone();
        assert!(rob_error(&state, &r, "robber", &convoy, tomorrow).is_none());
    }

    #[tokio::test]
    async fn damage_bucket_caps_burst_and_excludes_expired_contributions() {
        let state = configured_state();
        let origin = ready(&state).await;
        let now = daytime();
        begin_convoy(
            &state,
            &mut *origin.write().await,
            "test-player",
            "trang",
            now,
        );
        let room = transfer(&state, &origin, "mo_linh_thach", now + 1000).await;
        let mut r = room.write().await;
        let id = r.players["test-player"].save[CONVOY_SAVE]["id"]
            .as_str()
            .unwrap()
            .to_string();
        r.players
            .insert("robber-a".into(), robber(&state, "robber-a"));
        r.players
            .insert("robber-b".into(), robber(&state, "robber-b"));
        hit_convoy(&state, &mut r, "robber-a", &id, 9999.0, now + 2000);
        assert!((r.enemies[&id].hp - 868.95).abs() < 0.00001);
        hit_convoy(&state, &mut r, "robber-a", &id, 9999.0, now + 2000);
        assert!((r.enemies[&id].hp - 868.95).abs() < 0.00001);
        hit_convoy(&state, &mut r, "robber-a", &id, 9999.0, now + 3000);
        assert!((r.enemies[&id].hp - 848.25).abs() < 0.00001);
        r.enemies.get_mut(&id).unwrap().hp = 10.0;
        hit_convoy(&state, &mut r, "robber-b", &id, 10.0, now + 34000);
        assert_eq!(r.social_runtime[&id]["ownerId"], "robber-b");
        assert_eq!(r.social_runtime[&id]["ledger"], json!([]));
    }

    #[tokio::test]
    async fn cart_follow_idle_destruction_expiry_and_regeneration_use_server_time() {
        let state = configured_state();
        let room = ready(&state).await;
        let now = daytime();
        let mut r = room.write().await;
        begin_convoy(&state, &mut r, "test-player", "trang", now);
        let id = r.players["test-player"].save[CONVOY_SAVE]["id"]
            .as_str()
            .unwrap()
            .to_string();
        r.enemies.get_mut(&id).unwrap().hp = 800.0;
        tick(&state, &mut r, now + 1000);
        assert_eq!(r.enemies[&id].hp, 836.0);
        let (cx, cy) = (r.enemies[&id].x, r.enemies[&id].y);
        r.players.get_mut("test-player").unwrap().x = cx + 200.0;
        r.players.get_mut("test-player").unwrap().y = cy;
        tick(&state, &mut r, now + 2000);
        assert!((r.enemies[&id].x - (cx + 152.0)).abs() < 0.00001);
        r.players.get_mut("test-player").unwrap().x += 400.0;
        tick(&state, &mut r, now + 3000);
        let stopped = r.enemies[&id].x;
        tick(&state, &mut r, now + 122999);
        assert_eq!(r.enemies[&id].x, stopped);
        tick(&state, &mut r, now + 123000);
        assert!(!r.enemies.contains_key(&id));
        assert!(!has_convoy(&r.players["test-player"]));
        assert_eq!(r.players["test-player"].co_chien, "lam");
        let map = r.players["test-player"].map_id.clone();
        (
            r.players.get_mut("test-player").unwrap().x,
            r.players.get_mut("test-player").unwrap().y,
        ) = npc_position(&state, &map, "ly_thanh").unwrap();
        begin_convoy(&state, &mut r, "test-player", "trang", now + 124000);
        let second = r.players["test-player"].save[CONVOY_SAVE]["id"]
            .as_str()
            .unwrap()
            .to_string();
        tick(&state, &mut r, now + 484000);
        assert!(!r.enemies.contains_key(&second));
        assert!(r.loot.is_empty());
    }

    #[tokio::test]
    async fn offline_expiry_clears_durable_account_and_reconnect_cannot_restore_the_cart() {
        let state = configured_state();
        let room = ready(&state).await;
        let now = daytime();
        let mut r = room.write().await;
        begin_convoy(&state, &mut r, "test-player", "trang", now);
        let mut p = r.players.remove("test-player").unwrap();
        let id = p.save[CONVOY_SAVE]["id"].as_str().unwrap().to_string();
        account(&state, &p);
        tick(&state, &mut r, now + 360_000);
        assert!(!r.enemies.contains_key(&id));
        assert!(r.social_runtime.is_empty());
        assert!(state.accounts.get(&p.id).unwrap().save[CONVOY_SAVE].is_null());
        assert_eq!(state.accounts.get(&p.id).unwrap().save["coChien"], "lam");
        let saved: Vec<crate::state::AccountRecord> =
            crate::state::test_support::saved_accounts(&state);
        assert!(saved[0].save[CONVOY_SAVE].is_null());
        assert_eq!(saved[0].save["coChien"], "lam");
        // An in-flight old login snapshot must still fail its expired deadline.
        p.hp = p.hp_max;
        r.players.insert(p.id.clone(), p);
        arrive(&state, &mut r, "test-player", now + 360_001);
        assert!(!has_convoy(&r.players["test-player"]));
        assert_eq!(r.players["test-player"].co_chien, "lam");
        assert!(!r.enemies.contains_key(&id));
        assert!(r.loot.is_empty());
    }

    #[tokio::test]
    async fn offline_owner_loses_cart_once_and_stale_reconnect_cannot_steal_it_back() {
        let state = configured_state();
        let origin = ready(&state).await;
        let now = daytime();
        begin_convoy(
            &state,
            &mut *origin.write().await,
            "test-player",
            "trang",
            now,
        );
        let room = transfer(&state, &origin, "mo_linh_thach", now + 1_000).await;
        let mut r = room.write().await;
        let former = r.players.remove("test-player").unwrap();
        let id = former.save[CONVOY_SAVE]["id"].as_str().unwrap().to_string();
        account(&state, &former);
        r.players.insert("robber".into(), robber(&state, "robber"));
        r.enemies.get_mut(&id).unwrap().hp = 20.0;
        assert!(hit_convoy(
            &state,
            &mut r,
            "robber",
            &id,
            99999.0,
            now + 2_000
        ));
        assert_eq!(r.social_runtime[&id]["ownerId"], "robber");
        assert!(state.accounts.get("test-player").unwrap().save[CONVOY_SAVE].is_null());
        assert_eq!(
            state.accounts.get("test-player").unwrap().save["coChien"],
            "lam"
        );
        r.players.insert(former.id.clone(), former);
        arrive(&state, &mut r, "test-player", now + 2_001);
        assert!(!has_convoy(&r.players["test-player"]));
        assert_eq!(r.players["test-player"].co_chien, "lam");
        assert_eq!(r.social_runtime[&id]["ownerId"], "robber");
        assert_eq!(r.enemies[&id].hp, 900.0);
        assert_eq!(uses(&r.players["robber"].save, "vanTieuCuop", now), 1);
        // Its owner's old client save cannot roll back authoritative damage.
        let old = r.players["robber"].save[CONVOY_SAVE].clone();
        r.enemies.get_mut(&id).unwrap().hp = 777.0;
        r.social_runtime.get_mut(&id).unwrap()["hp"] = json!(777.0);
        r.players.get_mut("robber").unwrap().save[CONVOY_SAVE] = old;
        arrive(&state, &mut r, "robber", now + 2_002);
        assert_eq!(r.players["robber"].save[CONVOY_SAVE]["hp"], 777.0);
        assert_eq!(r.enemies[&id].hp, 777.0);
        assert!(r.loot.is_empty());
    }

    #[tokio::test]
    async fn failed_robbery_commit_keeps_both_owners_and_damage_unchanged_until_retry() {
        let state = configured_state();
        let origin = ready(&state).await;
        let now = daytime();
        begin_convoy(
            &state,
            &mut *origin.write().await,
            "test-player",
            "trang",
            now,
        );
        let room = transfer(&state, &origin, "mo_linh_thach", now + 1_000).await;
        let mut r = room.write().await;
        let former = r.players.remove("test-player").unwrap();
        let id = former.save[CONVOY_SAVE]["id"].as_str().unwrap().to_string();
        account(&state, &former);
        r.players.insert("robber".into(), robber(&state, "robber"));
        r.enemies.get_mut(&id).unwrap().hp = 20.0;
        let before = r.social_runtime[&id].clone();
        crate::state::test_support::fail_writes(&state, true);
        hit_convoy(&state, &mut r, "robber", &id, 20.0, now + 2_000);
        assert_eq!(r.social_runtime[&id], before);
        assert_eq!(r.enemies[&id].hp, 20.0);
        assert!(!has_convoy(&r.players["robber"]));
        assert_eq!(uses(&r.players["robber"].save, "vanTieuCuop", now), 0);
        assert_eq!(
            state.accounts.get("test-player").unwrap().save[CONVOY_SAVE]["id"],
            id
        );
        crate::state::test_support::fail_writes(&state, false);
        hit_convoy(&state, &mut r, "robber", &id, 20.0, now + 2_001);
        let saved = crate::state::test_support::saved_accounts(&state);
        let old = saved.iter().find(|a| a.user_id == "test-player").unwrap();
        let winner = saved.iter().find(|a| a.user_id == "robber").unwrap();
        assert!(old.save[CONVOY_SAVE].is_null());
        assert_eq!(old.save["coChien"], "lam");
        assert_eq!(winner.save[CONVOY_SAVE]["id"], id);
        assert_eq!(uses(&winner.save, "vanTieuCuop", now), 1);
        hit_convoy(&state, &mut r, "robber", &id, 20.0, now + 2_002);
        assert_eq!(uses(&r.players["robber"].save, "vanTieuCuop", now), 1);
    }

    #[tokio::test]
    async fn failed_end_keeps_cart_and_flag_then_retries_without_resurrection() {
        let state = configured_state();
        let room = ready(&state).await;
        let now = daytime();
        let mut r = room.write().await;
        begin_convoy(&state, &mut r, "test-player", "trang", now);
        let id = r.players["test-player"].save[CONVOY_SAVE]["id"]
            .as_str()
            .unwrap()
            .to_string();
        crate::state::test_support::fail_writes(&state, true);
        assert!(finish_convoy(&state, &mut r, &id, "bo", 0).is_none());
        assert!(has_convoy(&r.players["test-player"]));
        assert_eq!(r.players["test-player"].co_chien, "do");
        assert!(r.enemies.contains_key(&id));
        assert_eq!(r.social_runtime[&id]["finishPending"], "bo");
        crate::state::test_support::fail_writes(&state, false);
        tick(&state, &mut r, now + 1_000);
        assert!(!has_convoy(&r.players["test-player"]));
        assert_eq!(r.players["test-player"].co_chien, "lam");
        assert!(!r.enemies.contains_key(&id));
        let saved = crate::state::test_support::saved_accounts(&state);
        let account = saved.iter().find(|a| a.user_id == "test-player").unwrap();
        assert!(account.save[CONVOY_SAVE].is_null());
        assert_eq!(account.save["coChien"], "lam");
    }

    #[tokio::test]
    async fn staged_robbery_defers_offline_projection_to_outer_account_commit() {
        let state = configured_state();
        let origin = ready(&state).await;
        let now = daytime();
        begin_convoy(
            &state,
            &mut *origin.write().await,
            "test-player",
            "trang",
            now,
        );
        let room = transfer(&state, &origin, "mo_linh_thach", now + 1_000).await;
        let mut r = room.write().await;
        let former = r.players.remove("test-player").unwrap();
        let id = former.save[CONVOY_SAVE]["id"].as_str().unwrap().to_string();
        account(&state, &former);
        r.players.insert("robber".into(), robber(&state, "robber"));
        r.enemies.get_mut(&id).unwrap().hp = 20.0;
        r.social_runtime
            .insert(crate::systems::combat::COMBAT_STAGED.into(), json!(true));
        r.social_runtime.insert(
            COMBAT_OFFLINE_SAVES.into(),
            json!({"test-player":{"formationExpectedId":"formation-existing"}}),
        );
        crate::state::test_support::fail_writes(&state, true);
        hit_convoy(&state, &mut r, "robber", &id, 20.0, now + 2_000);
        assert_eq!(r.social_runtime[&id]["ownerId"], "robber");
        assert!(r.social_runtime[COMBAT_OFFLINE_SAVES]["test-player"][CONVOY_SAVE].is_null());
        assert_eq!(
            r.social_runtime[COMBAT_OFFLINE_SAVES]["test-player"]["formationExpectedId"],
            "formation-existing"
        );
        assert_eq!(
            state.accounts.get("test-player").unwrap().save[CONVOY_SAVE]["id"],
            id
        );
        assert!(state.accounts.get("robber").unwrap().save[CONVOY_SAVE].is_null());
        crate::state::test_support::fail_writes(&state, false);
    }

    #[test]
    fn offline_convoy_patches_preserve_concurrent_rewards_and_ignore_later_convoys() {
        let mut save =
            json!({"stones":4567,"bag":{"phu_hoa":3},"svVanTieu":{"id":"old"},"coChien":"do"});
        let patch = json!({"convoyExpectedId":"old","svVanTieu":null,"coChien":"lam"});
        apply_convoy_offline_patch(&mut save, &patch);
        assert_eq!(save["stones"], 4567);
        assert_eq!(save["bag"]["phu_hoa"], 3);
        assert!(save[CONVOY_SAVE].is_null());
        assert_eq!(save["coChien"], "lam");
        save[CONVOY_SAVE] = json!({"id":"later"});
        save["coChien"] = json!("do");
        let before = save.clone();
        apply_convoy_offline_patch(&mut save, &patch);
        assert_eq!(save, before);
    }

    #[tokio::test]
    async fn stale_runtime_cannot_resurrect_a_durably_ended_cart() {
        let state = configured_state();
        let room = ready(&state).await;
        let now = daytime();
        let mut r = room.write().await;
        begin_convoy(&state, &mut r, "test-player", "trang", now);
        let id = r.players["test-player"].save[CONVOY_SAVE]["id"]
            .as_str()
            .unwrap()
            .to_string();
        let old_convoy = r.social_runtime[&id].clone();
        let old_cart = r.enemies[&id].clone();
        finish_convoy(&state, &mut r, &id, "bo", 0).unwrap();
        let balance = r.players["test-player"].save["stones"].clone();
        r.social_runtime.insert(id.clone(), old_convoy);
        r.enemies.insert(id.clone(), old_cart);
        tick(&state, &mut r, now + 1_000);
        assert!(!r.enemies.contains_key(&id));
        assert!(!has_convoy(&r.players["test-player"]));
        assert_eq!(r.players["test-player"].save["stones"], balance);
        assert!(state.accounts.get("test-player").unwrap().save[CONVOY_SAVE].is_null());
    }

    #[tokio::test]
    async fn pending_convoy_output_waits_until_storage_recovery_confirms_snapshot() {
        let state = configured_state();
        let room = ready(&state).await;
        let mut r = room.write().await;
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        r.players.get_mut("test-player").unwrap().tx = sender;
        with_convoy_output(&mut r, |room| {
            mark_convoy_pending(room);
            send_to_player(
                &room.players["test-player"],
                &json!({"op":"vantieu","act":"het"}),
            );
            broadcast_room(room, &json!({"op":"kill","id":"committed-cart"}));
        });
        assert!(receiver.try_recv().is_err());
        assert_eq!(
            r.social_runtime[COMMIT_PENDING]["test-player"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        crate::state::test_support::fail_writes(&state, true);
        assert!(!crate::systems::combat::flush_pending_combat(
            &state, &mut r
        ));
        assert!(receiver.try_recv().is_err());
        assert!(r.social_runtime.contains_key(COMMIT_PENDING));
        crate::state::test_support::fail_writes(&state, false);
        assert!(crate::systems::combat::flush_pending_combat(&state, &mut r));
        assert!(!r.social_runtime.contains_key(COMMIT_PENDING));
        assert_eq!(
            serde_json::from_str::<Value>(&receiver.try_recv().unwrap()).unwrap()["op"],
            "vantieu"
        );
        assert_eq!(
            serde_json::from_str::<Value>(&receiver.try_recv().unwrap()).unwrap()["op"],
            "kill"
        );
        assert!(receiver.try_recv().is_err());
    }
}
