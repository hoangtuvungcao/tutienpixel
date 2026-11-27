//! Administrative operations use the authoritative account and room state.
//! Credentials are deliberately never serialized into an administrative response.
use crate::state::{
    all_realm_stats, atomic_write_json, build_cs_packet, AccountRecord, AppState, OnlinePlayer,
};
use crate::systems::combat::{add_bag_item, push_player_state, remove_bag_item};
use anyhow::Context;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::Path as FilePath;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AdminStore {
    bans: BTreeMap<String, Value>,
    mutes: BTreeMap<String, Value>,
    history: Vec<Value>,
    reports: Vec<Value>,
}

impl AdminStore {
    pub fn load(directory: &FilePath) -> anyhow::Result<Self> {
        let path = directory.join("admin_state.json");
        match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).context("Invalid admin_state.json"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).context("Cannot read admin_state.json"),
        }
    }

    fn save(&self, state: &AppState) -> anyhow::Result<()> {
        atomic_write_json(
            &state.data_dir.join("admin_state.json"),
            &serde_json::to_string_pretty(self)?,
        )?;
        Ok(())
    }

    fn record(&mut self, action: &str, target: &str, reason: &str, details: Value) {
        self.history.push(
            json!({"id":Uuid::new_v4().to_string(),"at":AppState::now_ms(),
            "action":action,"target":target,"reason":reason,"details":details}),
        );
        if self.history.len() > 2_000 {
            self.history.drain(..self.history.len() - 2_000);
        }
    }
}

pub fn is_banned(state: &AppState, id: &str) -> bool {
    state
        .admin
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .bans
        .contains_key(id)
}

pub fn muted_until(state: &AppState, id: &str) -> i64 {
    state
        .admin
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .mutes
        .get(id)
        .and_then(|v| v["until"].as_i64())
        .filter(|until| *until > AppState::now_ms())
        .unwrap_or(0)
}

fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({"ok":false,"error":message}))).into_response()
}

fn storage_error(failure: impl std::fmt::Display) -> Response {
    tracing::error!(%failure, "Administrative persistence failed");
    error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Không thể lưu dữ liệu. Vui lòng kiểm tra máy chủ và thử lại.",
    )
}

fn reason(body: &Value) -> Result<String, Response> {
    let reason = body
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if reason.chars().count() > 500 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Lý do không được quá 500 ký tự.",
        ));
    }
    Ok(reason.to_owned())
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/admin/overview", get(overview))
        .route("/api/admin/catalog", get(catalog))
        .route("/api/admin/characters", get(characters))
        .route(
            "/api/admin/characters/:id",
            get(character).post(change_character),
        )
        .route("/api/admin/moderation/:id", post(moderate))
        .route("/api/admin/characters/:id/moderation", post(moderate))
        .route("/api/admin/giftcodes", get(giftcodes).post(save_giftcode))
        .route("/api/admin/giftcodes/:code", delete(delete_giftcode))
        .route("/api/admin/giftcodes/:code/delete", post(delete_giftcode))
        .route("/api/admin/world", get(world))
        .route("/api/admin/history", get(history))
        .route("/api/admin/reports", get(reports))
        .route("/api/admin/reports/:id", post(resolve_report))
        .route("/api/admin/announcement", post(announce))
}

pub async fn page(State(state): State<Arc<AppState>>) -> Response {
    match tokio::fs::read(state.web_dir.join("admin.html")).await {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => error(
            StatusCode::NOT_FOUND,
            "Chưa có giao diện web/admin.html. Hãy build giao diện quản trị.",
        ),
    }
}

/// Merge current live progress into a private snapshot, never credentials into JSON.
async fn account_snapshots(state: &AppState) -> Vec<(AccountRecord, bool)> {
    let mut accounts: HashMap<_, _> = state
        .accounts
        .iter()
        .map(|a| (a.user_id.clone(), (a.value().clone(), false)))
        .collect();
    let rooms: Vec<_> = state
        .rooms
        .iter()
        .map(|room| room.value().clone())
        .collect();
    for room in rooms {
        let room = room.read().await;
        for player in room.players.values() {
            if !state.active_sessions.contains_key(&player.user_id) {
                continue;
            }
            if let Some((account, online)) = accounts.get_mut(&player.user_id) {
                sync_account(account, player);
                *online = true;
            }
        }
    }
    let mut accounts: Vec<_> = accounts.into_values().collect();
    accounts.sort_by(|(a, _), (b, _)| a.username.cmp(&b.username));
    accounts
}

fn sync_account(account: &mut AccountRecord, player: &OnlinePlayer) {
    account.save = player.persisted_save();
    account.appearance = player.appearance.clone();
    account.map_id = player.map_id.clone();
    account.khu = player.khu;
    account.x = player.x;
    account.y = player.y;
    account.dir = player.dir;
}

fn character_json(
    account: &AccountRecord,
    online: bool,
    store: &AdminStore,
    detail: bool,
) -> Value {
    let mut value = json!({"accountId":account.user_id,"id":account.user_id,"username":account.username,
        "name":account.appearance.get("name").and_then(Value::as_str).unwrap_or(&account.username),
        "realm":account.save.get("realm").and_then(Value::as_str).unwrap_or("pham_nhan"),
        "map":account.map_id,"mapId":account.map_id,"khu":account.khu,"hasCharacter":account.has_char,
        "online":online,"banned":store.bans.contains_key(&account.user_id),
        "banReason":store.bans.get(&account.user_id).and_then(|v|v["reason"].as_str()).unwrap_or(""),
        "mutedUntil":store.mutes.get(&account.user_id).and_then(|v|v["until"].as_i64()).filter(|v|*v>AppState::now_ms()).unwrap_or(0),
        "stones":account.save.get("stones").and_then(Value::as_i64).unwrap_or(0),
        "exp":account.save.get("exp").and_then(Value::as_i64).unwrap_or(0)});
    if detail {
        value["data"] = account.save.clone();
        value["appearance"] = account.appearance.clone();
        value["position"] = json!({"x":account.x,"y":account.y,"dir":account.dir});
    }
    value
}

async fn overview(State(state): State<Arc<AppState>>) -> Json<Value> {
    let snapshots = account_snapshots(&state).await;
    let admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    Json(
        json!({"ok":true,"game":"tutienpixel","accounts":snapshots.len(),
        "characters":snapshots.iter().filter(|(a,_)|a.has_char).count(),
        "online":snapshots.iter().filter(|(_,online)|*online).count(),"maps":maps_catalog(&state).len(),
        "sects":state.sects.len(),"marketListings":state.market.iter().filter(|m|!m.sold&&!m.claimed).count(),
        "banned":admin.bans.len(),"openReports":admin.reports.iter().filter(|r|r["status"]=="open").count(),
        "storage":if state.db_pool.is_some(){"postgresql"}else{"json"},"serverTime":AppState::now_ms()}),
    )
}

fn maps_catalog(state: &AppState) -> Vec<Value> {
    let mut maps = BTreeMap::new();
    if let Some(definitions) = state.world_data.get("MapData").and_then(Value::as_object) {
        for (key, definition) in definitions {
            let id = definition.get("id").and_then(Value::as_str).unwrap_or(key);
            let scope = definition
                .get("scope")
                .and_then(Value::as_str)
                .unwrap_or("shared");
            maps.insert(id.to_owned(), json!({"id":id,"name":definition.get("name").and_then(Value::as_str).unwrap_or(id),
                "scope":scope,"teleportable":scope=="shared","width":definition["width"],"height":definition["height"]}));
        }
    }
    maps.into_values().collect()
}

async fn catalog(State(state): State<Arc<AppState>>) -> Json<Value> {
    let mut items = vec![];
    if let Some(definitions) = state.game_data.get("ITEMS").and_then(Value::as_object) {
        for (id, definition) in definitions {
            items.push(json!({"id":id,"name":definition.get("name").and_then(Value::as_str).unwrap_or(id),
                "kind":definition.get("type").and_then(Value::as_str).unwrap_or("vat_pham"),
                "grade":definition["grade"],"sellPrice":definition.get("sellPrice").or_else(||definition.get("price")).cloned().unwrap_or(json!(0))}));
        }
    }
    Json(
        json!({"ok":true,"items":items,"maps":maps_catalog(&state),"realms":all_realm_stats(),
        "currencies":[{"id":"stones","name":"Linh thạch"},{"id":"exp","name":"Đạo hạnh"}]}),
    )
}

async fn characters(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Json<Value> {
    let query = params
        .get("q")
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default();
    let snapshots = account_snapshots(&state).await;
    let store = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    let rows: Vec<_> = snapshots
        .iter()
        .filter(|(a, _)| {
            query.is_empty()
                || a.user_id.to_lowercase().contains(&query)
                || a.username.to_lowercase().contains(&query)
                || a.appearance["name"]
                    .as_str()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&query)
        })
        .map(|(account, online)| character_json(account, *online, &store, false))
        .collect();
    Json(json!({"ok":true,"characters":rows,"total":rows.len()}))
}

async fn character(Path(id): Path<String>, State(state): State<Arc<AppState>>) -> Response {
    let snapshots = account_snapshots(&state).await;
    let Some((account, online)) = snapshots.iter().find(|(a, _)| a.user_id == id) else {
        return error(StatusCode::NOT_FOUND, "Không tìm thấy tài khoản.");
    };
    let store = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    let character = character_json(account, *online, &store, true);
    Json(
        json!({"ok":true,"character":character,"online":online,"banned":character["banned"],
        "banReason":character["banReason"],"mutedUntil":character["mutedUntil"]}),
    )
    .into_response()
}

#[derive(Debug)]
enum CharacterAction {
    Currency {
        currency: String,
        amount: i64,
        set: bool,
    },
    Item {
        id: String,
        qty: i64,
    },
    Realm(String),
    Heal,
    Teleport {
        map: String,
        tx: f64,
        ty: f64,
    },
}

/// An offline edit must not race a socket which has authenticated but has not
/// spawned its character yet. The regular session claim observes this lease.
struct OfflineReservation<'a> {
    state: &'a AppState,
    id: String,
    owner: String,
}

impl Drop for OfflineReservation<'_> {
    fn drop(&mut self) {
        self.state
            .active_sessions
            .remove_if(&self.id, |_, owner| owner == &self.owner);
    }
}

fn reserve_offline<'a>(state: &'a AppState, id: &str) -> Result<OfflineReservation<'a>, Response> {
    let owner = format!("admin:{}", Uuid::new_v4());
    match state.active_sessions.entry(id.to_owned()) {
        dashmap::mapref::entry::Entry::Vacant(entry) => {
            entry.insert(owner.clone());
        }
        dashmap::mapref::entry::Entry::Occupied(_) => {
            return Err(error(
                StatusCode::CONFLICT,
                "Tài khoản đang kết nối hoặc chuyển khu vực, vui lòng thử lại.",
            ));
        }
    }
    Ok(OfflineReservation {
        state,
        id: id.to_owned(),
        owner,
    })
}

fn parse_character_action(state: &AppState, body: &Value) -> Result<CharacterAction, Response> {
    let invalid = || {
        error(
            StatusCode::BAD_REQUEST,
            "Thao tác hoặc giá trị không hợp lệ.",
        )
    };
    Ok(match body["action"].as_str().unwrap_or("") {
        "grant" | "setCurrency" => {
            let currency = body["currency"]
                .as_str()
                .filter(|v| matches!(*v, "stones" | "exp"))
                .ok_or_else(invalid)?;
            let amount = body["amount"]
                .as_i64()
                .filter(|v| (-1_000_000_000_000..=1_000_000_000_000).contains(v))
                .ok_or_else(invalid)?;
            let set = body["action"] == "setCurrency";
            if (set && amount < 0) || (!set && amount == 0) {
                return Err(invalid());
            }
            CharacterAction::Currency {
                currency: currency.into(),
                amount,
                set,
            }
        }
        "item" => {
            let id = body["itemId"]
                .as_str()
                .filter(|id| state.game_data["ITEMS"].get(*id).is_some())
                .ok_or_else(invalid)?;
            let qty = body["qty"]
                .as_i64()
                .filter(|qty| *qty != 0 && (-1_000_000..=1_000_000).contains(qty))
                .ok_or_else(invalid)?;
            CharacterAction::Item { id: id.into(), qty }
        }
        "realm" => {
            let realm = body["realm"]
                .as_str()
                .filter(|id| all_realm_stats().iter().any(|realm| realm.id == *id))
                .ok_or_else(invalid)?;
            CharacterAction::Realm(realm.into())
        }
        "heal" => CharacterAction::Heal,
        "teleport" => {
            let id = body["mapId"].as_str().ok_or_else(invalid)?;
            let map = state.find_map_def(id).ok_or_else(invalid)?;
            if map["scope"].as_str().unwrap_or("shared") != "shared" {
                return Err(error(StatusCode::BAD_REQUEST,"Chỉ dịch chuyển trực tiếp đến bản đồ chung; bản đồ tổ đội/thi đấu cần phiên sự kiện hợp lệ."));
            }
            let tx = map["spawn"]["tx"].as_f64().unwrap_or(1.0);
            let ty = map["spawn"]["ty"].as_f64().unwrap_or(1.0);
            if tx < 0.0
                || ty < 0.0
                || tx >= map["width"].as_f64().unwrap_or(0.0)
                || ty >= map["height"].as_f64().unwrap_or(0.0)
            {
                return Err(invalid());
            }
            CharacterAction::Teleport {
                map: map["id"].as_str().unwrap_or(id).into(),
                tx,
                ty,
            }
        }
        _ => return Err(invalid()),
    })
}

fn apply_save_action(save: &mut Value, action: &CharacterAction) -> Result<(), Response> {
    match action {
        CharacterAction::Currency {
            currency,
            amount,
            set,
        } => {
            let old = save[currency].as_i64().unwrap_or(0);
            let next = if *set {
                *amount
            } else {
                old.checked_add(*amount)
                    .filter(|v| (0..=1_000_000_000_000).contains(v))
                    .ok_or_else(|| {
                        error(
                            StatusCode::BAD_REQUEST,
                            "Số dư sau điều chỉnh phải từ 0 đến 1.000.000.000.000.",
                        )
                    })?
            };
            save[currency] = json!(next);
        }
        CharacterAction::Item { id, qty } => {
            if *qty > 0 {
                add_bag_item(save, id, *qty as u32);
            } else if !remove_bag_item(save, id, (-*qty) as u32) {
                return Err(error(
                    StatusCode::BAD_REQUEST,
                    "Nhân vật không có đủ vật phẩm để thu hồi.",
                ));
            }
        }
        CharacterAction::Realm(realm) => {
            save["realm"] = json!(realm);
            save["exp"] = json!(0);
        }
        CharacterAction::Heal => {
            // Missing runtime vitals are restored to full by the normal spawn path.
            if let Some(object) = save.as_object_mut() {
                object.remove("_serverRuntime");
            }
        }
        CharacterAction::Teleport { .. } => {}
    }
    Ok(())
}

pub(crate) fn audit(
    state: &AppState,
    action: &str,
    target: &str,
    reason: &str,
    details: Value,
) -> bool {
    let mut admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    admin.record(action, target, reason, details);
    if let Err(error) = admin.save(state) {
        tracing::error!(%error,"Cannot persist admin audit history");
        return false;
    }
    true
}

async fn change_character(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    let reason = match reason(&body) {
        Ok(reason) => reason,
        Err(response) => return response,
    };
    let action = match parse_character_action(&state, &body) {
        Ok(action) => action,
        Err(response) => return response,
    };
    let Some(account) = state.accounts.get(&id).map(|a| a.value().clone()) else {
        return error(StatusCode::NOT_FOUND, "Không tìm thấy tài khoản.");
    };
    if !account.has_char {
        return error(StatusCode::CONFLICT, "Tài khoản chưa tạo nhân vật.");
    }
    let online_room = state
        .online_users
        .get(&id)
        .map(|location| format!("{}:{}", location.0, location.1))
        .and_then(|key| state.rooms.get(&key).map(|r| r.value().clone()));
    let mut queued = false;
    if let Some(room) = online_room {
        let mut room = room.write().await;
        let Some(player) = room.players.get_mut(&id) else {
            return error(
                StatusCode::CONFLICT,
                "Nhân vật đang chuyển bản đồ, vui lòng thử lại.",
            );
        };
        if let CharacterAction::Teleport { map, tx, ty } = &action {
            state
                .admin_warps
                .insert(id.clone(), json!({"map":map,"tx":tx,"ty":ty,"khu":1}));
            queued = true;
        } else {
            let before = player.clone();
            if let Err(response) = apply_save_action(&mut player.save, &action) {
                return response;
            }
            player.recompute_vitals(&state.game_data["ITEMS"]);
            if matches!(action, CharacterAction::Heal) {
                player.hp = player.hp_max;
                player.mp = player.mp_max;
                player.sp = player.sp_max;
                player.bp = player.bp_max;
                player.downed = false;
                player.downed_until_ms = 0;
                player.revives_used = 0;
                player.invuln_until_ms = 0;
                player.skill_ready_at.clear();
                player.last_combat_ms = 0;
            }
            if let Some(mut account) = state.accounts.get_mut(&id) {
                sync_account(&mut account, player);
            }
            if let Err(error) = state.try_save_accounts() {
                *player = before;
                if let Some(mut account) = state.accounts.get_mut(&id) {
                    sync_account(&mut account, player);
                }
                let _ = state.try_save_accounts();
                return storage_error(error);
            }
            push_player_state(player, "admin", None);
            if matches!(action, CharacterAction::Realm(_) | CharacterAction::Heal) {
                let realm = player.save["realm"].as_str().unwrap_or("pham_nhan");
                let _ = player
                    .tx
                    .send(build_cs_packet(realm, player.save["linhCan"].as_str()).to_string());
            }
        }
    } else {
        let _reservation = match reserve_offline(&state, &id) {
            Ok(reservation) => reservation,
            Err(response) => return response,
        };
        {
            let Some(mut account) = state.accounts.get_mut(&id) else {
                return error(StatusCode::NOT_FOUND, "Không tìm thấy tài khoản.");
            };
            if let Err(response) = apply_save_action(&mut account.save, &action) {
                return response;
            }
            if let CharacterAction::Teleport { map, tx, ty } = &action {
                account.map_id = map.clone();
                account.khu = 1;
                account.x = tx * 32.0 + 16.0;
                account.y = ty * 32.0 + 16.0;
            }
        }
        if let Err(error) = state.try_save_accounts() {
            if let Some(mut current) = state.accounts.get_mut(&id) {
                current.save = account.save;
                current.map_id = account.map_id;
                current.khu = account.khu;
                current.x = account.x;
                current.y = account.y;
            }
            let _ = state.try_save_accounts();
            return storage_error(error);
        }
    }
    let action_name = body["action"].as_str().unwrap_or("character");
    let recorded = audit(
        &state,
        action_name,
        &id,
        &reason,
        json!({"currency":body["currency"],"amount":body["amount"],
        "itemId":body["itemId"],"qty":body["qty"],"realm":body["realm"],"mapId":body["mapId"],"queued":queued}),
    );
    Json(json!({"ok":true,"queued":queued,"auditRecorded":recorded})).into_response()
}

async fn moderate(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    if !state.accounts.contains_key(&id) {
        return error(StatusCode::NOT_FOUND, "Không tìm thấy tài khoản.");
    }
    let reason = match reason(&body) {
        Ok(reason) => reason,
        Err(response) => return response,
    };
    let action = body["action"].as_str().unwrap_or("");
    if !matches!(action, "ban" | "unban" | "kick" | "mute" | "unmute") {
        return error(StatusCode::BAD_REQUEST, "Thao tác kiểm duyệt không hợp lệ.");
    }
    let until = if action == "mute" {
        let Some(minutes) = body
            .get("minutes")
            .or_else(|| body.get("durationMinutes"))
            .map_or(Some(60), Value::as_i64)
            .filter(|minutes| (1..=43_200).contains(minutes))
        else {
            return error(
                StatusCode::BAD_REQUEST,
                "Thời gian cấm chat phải từ 1 đến 43.200 phút.",
            );
        };
        AppState::now_ms() + minutes * 60_000
    } else {
        0
    };
    {
        let mut admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
        let before = admin.clone();
        match action {
            "ban" => {
                admin
                    .bans
                    .insert(id.clone(), json!({"at":AppState::now_ms(),"reason":reason}));
            }
            "unban" => {
                admin.bans.remove(&id);
            }
            "mute" => {
                admin
                    .mutes
                    .insert(id.clone(), json!({"until":until,"reason":reason}));
            }
            "unmute" => {
                admin.mutes.remove(&id);
            }
            _ => {}
        }
        admin.record(action, &id, &reason, json!({"mutedUntil":until}));
        if let Err(error) = admin.save(&state) {
            *admin = before;
            return storage_error(error);
        }
    }
    if action == "kick" {
        let (old_token, new_token) = {
            let Some(mut account) = state.accounts.get_mut(&id) else {
                return error(StatusCode::NOT_FOUND, "Không tìm thấy tài khoản.");
            };
            let old = account.token.clone();
            account.token = format!("tok_{}", Uuid::new_v4().simple());
            (old, account.token.clone())
        };
        state.token_index.remove(&old_token);
        state.token_index.insert(new_token, id.clone());
        if let Err(error) = state.try_save_accounts() {
            return storage_error(error);
        }
    }
    Json(json!({"ok":true,"mutedUntil":until})).into_response()
}

fn read_giftcodes(state: &AppState) -> anyhow::Result<Value> {
    match std::fs::read_to_string(state.data_dir.join("giftcodes.json")) {
        Ok(raw) => {
            let value: Value = serde_json::from_str(&raw)?;
            anyhow::ensure!(value.is_object(), "Giftcodes must be an object");
            Ok(value)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(error) => Err(error.into()),
    }
}

async fn giftcodes(State(state): State<Arc<AppState>>) -> Response {
    let codes = match read_giftcodes(&state) {
        Ok(codes) => codes,
        Err(error) => return storage_error(error),
    };
    let snapshots = account_snapshots(&state).await;
    let mut rows = vec![];
    for (code, reward) in codes
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(code, _)| !code.starts_with('_'))
    {
        let used = snapshots
            .iter()
            .filter(|(a, _)| {
                a.save["usedGiftcodes"]
                    .as_array()
                    .is_some_and(|used| used.iter().any(|v| v.as_str() == Some(code)))
            })
            .count();
        rows.push(json!({"code":code,"stones":reward["stones"].as_i64().unwrap_or(0),"exp":reward["exp"].as_i64().unwrap_or(0),
            "items":reward.get("items").cloned().unwrap_or(json!({})),"active":reward["active"].as_bool().unwrap_or(true),
            "expiresAt":reward["expiresAt"].as_i64().unwrap_or(0),"usedCount":used}));
    }
    Json(json!({"ok":true,"giftcodes":rows})).into_response()
}

fn normalize_code(raw: &str) -> Option<String> {
    let code = raw.trim().to_ascii_uppercase();
    ((3..=40).contains(&code.len())
        && !code.starts_with('_')
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
    .then_some(code)
}

async fn save_giftcode(State(state): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    let Some(code) = body["code"].as_str().and_then(normalize_code) else {
        return error(
            StatusCode::BAD_REQUEST,
            "Mã phải có 3–40 chữ cái, chữ số, dấu gạch ngang/gạch dưới.",
        );
    };
    let Some(stones) = body
        .get("stones")
        .map_or(Some(0), Value::as_i64)
        .filter(|v| (0..=1_000_000_000).contains(v))
    else {
        return error(StatusCode::BAD_REQUEST, "Linh thạch không hợp lệ.");
    };
    let Some(exp) = body
        .get("exp")
        .map_or(Some(0), Value::as_i64)
        .filter(|v| (0..=1_000_000_000).contains(v))
    else {
        return error(StatusCode::BAD_REQUEST, "Đạo hạnh không hợp lệ.");
    };
    let items = body.get("items").cloned().unwrap_or(json!({}));
    if !items.is_object()
        || items.as_object().is_some_and(|items| {
            items.len() > 100
                || items.iter().any(|(id, qty)| {
                    state.game_data["ITEMS"].get(id).is_none()
                        || !qty
                            .as_u64()
                            .is_some_and(|qty| (1..=1_000_000).contains(&qty))
                })
        })
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Danh sách vật phẩm hoặc số lượng không hợp lệ.",
        );
    }
    let Some(active) = body.get("active").map_or(Some(true), Value::as_bool) else {
        return error(StatusCode::BAD_REQUEST, "Trạng thái mã không hợp lệ.");
    };
    let Some(expires) = body
        .get("expiresAt")
        .map_or(Some(0), Value::as_i64)
        .filter(|expires| *expires >= 0)
    else {
        return error(StatusCode::BAD_REQUEST, "Hạn sử dụng không hợp lệ.");
    };
    if stones == 0 && exp == 0 && items.as_object().is_none_or(|items| items.is_empty()) {
        return error(
            StatusCode::BAD_REQUEST,
            "Mã cần có ít nhất một phần thưởng.",
        );
    }
    let mut admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    let mut codes = match read_giftcodes(&state) {
        Ok(codes) => codes,
        Err(error) => return storage_error(error),
    };
    codes[&code] =
        json!({"stones":stones,"exp":exp,"items":items,"active":active,"expiresAt":expires});
    if let Err(error) =
        atomic_write_json(&state.data_dir.join("giftcodes.json"), &codes.to_string())
    {
        return storage_error(error);
    }
    admin.record(
        "giftcode.upsert",
        &code,
        "",
        json!({"stones":stones,"exp":exp,"items":items,"active":active,"expiresAt":expires}),
    );
    let recorded = admin.save(&state).is_ok();
    Json(json!({"ok":true,"code":code,"auditRecorded":recorded})).into_response()
}

async fn delete_giftcode(Path(raw): Path<String>, State(state): State<Arc<AppState>>) -> Response {
    let Some(code) = normalize_code(&raw) else {
        return error(StatusCode::BAD_REQUEST, "Mã không hợp lệ.");
    };
    let mut admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    let mut codes = match read_giftcodes(&state) {
        Ok(codes) => codes,
        Err(error) => return storage_error(error),
    };
    if codes
        .as_object_mut()
        .and_then(|codes| codes.remove(&code))
        .is_none()
    {
        return error(StatusCode::NOT_FOUND, "Không tìm thấy giftcode.");
    }
    if let Err(error) =
        atomic_write_json(&state.data_dir.join("giftcodes.json"), &codes.to_string())
    {
        return storage_error(error);
    }
    admin.record("giftcode.delete", &code, "", json!({}));
    let recorded = admin.save(&state).is_ok();
    Json(json!({"ok":true,"auditRecorded":recorded})).into_response()
}

async fn world(State(state): State<Arc<AppState>>) -> Json<Value> {
    let snapshots = account_snapshots(&state).await;
    let mut maps = maps_catalog(&state);
    for map in &mut maps {
        let id = map["id"].as_str().unwrap_or("").to_owned();
        map["online"] = json!(snapshots
            .iter()
            .filter(|(a, online)| *online && a.map_id == id)
            .count());
    }
    let sects:Vec<_>=state.sects.iter().map(|s|json!({"id":s.id,"name":s.ten,"leader":s.chu_ten,"leaderId":s.chu_id,
        "level":s.cap,"members":s.thanh_vien.len(),"applications":s.don_xin.len(),"treasury":s.quy,"notice":s.thong_bao,"faction":s.phe})).collect();
    let mut market:Vec<_>=state.market.iter().map(|m|json!({"id":m.id,"sellerId":m.seller_id,"sellerName":m.seller_name,
        "itemId":m.item_id,"itemName":state.game_data["ITEMS"][&m.item_id]["name"],"qty":m.qty,"price":m.price,
        "createdAt":m.created_at,"sold":m.sold,"claimed":m.claimed})).collect();
    market.sort_by(|a, b| b["createdAt"].as_i64().cmp(&a["createdAt"].as_i64()));
    Json(json!({"ok":true,"maps":maps,"sects":sects,"marketListings":market}))
}

async fn history(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Json<Value> {
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(200)
        .clamp(1, 1000);
    let admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    let history: Vec<_> = admin.history.iter().rev().take(limit).cloned().collect();
    Json(json!({"ok":true,"history":history}))
}

async fn reports(State(state): State<Arc<AppState>>) -> Json<Value> {
    let admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    Json(json!({"ok":true,"reports":admin.reports.iter().rev().cloned().collect::<Vec<_>>()}))
}

/// Called only with the authenticated live player's identity, never an ID/name
/// supplied by the feedback form. Feedback shares the existing moderation queue
/// and resolution endpoints, but does not report an innocent player as a target.
pub(crate) fn store_player_feedback(
    state: &AppState,
    reporter_id: &str,
    reporter_name: &str,
    text: &str,
    now: i64,
    cooldown_ms: i64,
) -> Value {
    store_player_feedback_with_writer(
        state,
        reporter_id,
        reporter_name,
        text,
        now,
        cooldown_ms,
        atomic_write_json,
    )
}

fn store_player_feedback_with_writer(
    state: &AppState,
    reporter_id: &str,
    reporter_name: &str,
    text: &str,
    now: i64,
    cooldown_ms: i64,
    write: impl FnOnce(&FilePath, &str) -> std::io::Result<()>,
) -> Value {
    if !state.accounts.contains_key(reporter_id) {
        return json!({"ok":false,"code":"auth","why":"Vui lòng đăng nhập để gửi góp ý."});
    }
    let mut admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(previous) = admin.reports.iter().rev().find(|entry| {
        entry["kind"] == "feedback"
            && entry["reporterId"] == reporter_id
            && entry["at"].as_i64().unwrap_or(0) > now.saturating_sub(cooldown_ms)
    }) {
        if previous["message"] == text {
            // A retry after a lost ACK or reconnect must retain the same ID.
            // A previous rename may also need its directory sync completed.
            #[cfg(unix)]
            if let Err(error) =
                std::fs::File::open(&state.data_dir).and_then(|file| file.sync_all())
            {
                tracing::error!(%error, "Feedback directory synchronization failed");
                return json!({"ok":false,"code":"storage_pending","pending":true,"applied":true,"id":previous["id"],"why":"Góp ý đã được ghi nhận; máy chủ đang xác nhận lưu bền. Vui lòng gửi lại cùng nội dung."});
            }
            return json!({"ok":true,"id":previous["id"],"duplicate":true,"toast":"Góp ý này đã được ghi nhận. Đa tạ đạo hữu!"});
        }
        let elapsed = now
            .saturating_sub(previous["at"].as_i64().unwrap_or(now))
            .max(0);
        let remaining = cooldown_ms.saturating_sub(elapsed).max(1);
        return json!({"ok":false,"code":"rate_limited","retryAfterMs":remaining,"why":format!("Vui lòng chờ {} giây trước khi gửi góp ý tiếp theo.",(remaining+999)/1000)});
    }
    let id = Uuid::new_v4().to_string();
    let mut next = admin.clone();
    next.reports.push(
        json!({"id":id,"at":now,"kind":"feedback","reporterId":reporter_id,
        "reporterName":reporter_name,"targetId":"server","reason":"Góp ý","message":text,
        "channel":"feedback","status":"open"}),
    );
    if next.reports.len() > 2_000 {
        next.reports.drain(..next.reports.len() - 2_000);
    }
    let raw = match serde_json::to_string_pretty(&next) {
        Ok(raw) => raw,
        Err(error) => {
            tracing::error!(%error, "Feedback serialization failed");
            return json!({"ok":false,"code":"storage","applied":false,"why":"Chưa lưu được góp ý. Vui lòng thử lại."});
        }
    };
    let path = state.data_dir.join("admin_state.json");
    if let Err(error) = write(&path, &raw) {
        // atomic_write_json can fail after rename. The exact published snapshot
        // must survive in memory too; otherwise a retry could append it twice.
        let published = std::fs::read_to_string(&path).ok().as_deref() == Some(raw.as_str());
        tracing::error!(%error, published, "Feedback persistence failed");
        if published {
            *admin = next;
            return json!({"ok":false,"code":"storage_pending","pending":true,"applied":true,"id":id,"why":"Góp ý đã được ghi nhận; máy chủ đang xác nhận lưu bền. Vui lòng gửi lại cùng nội dung."});
        }
        return json!({"ok":false,"code":"storage","applied":false,"why":"Chưa lưu được góp ý. Vui lòng thử lại."});
    }
    *admin = next;
    json!({"ok":true,"id":id,"toast":"Đã gửi góp ý. Đa tạ đạo hữu!"})
}

pub async fn submit_report(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    let Some(reporter) = crate::request_user(&headers, &state) else {
        return error(StatusCode::UNAUTHORIZED, "Vui lòng đăng nhập để báo cáo.");
    };
    // Blocking is already handled locally by the game client; it is not a moderation report.
    if matches!(body["action"].as_str(), Some("block" | "unblock")) {
        return Json(json!({"ok":true})).into_response();
    }
    let target = body["targetId"].as_str().unwrap_or("").trim();
    let submitted_reason = body["reason"].as_str().unwrap_or("").trim();
    let message = body["message"].as_str().unwrap_or("").trim();
    // The shipped chat client explicitly presents the reason as optional.
    let reason = if submitted_reason.is_empty() && !message.is_empty() {
        "Báo cáo nội dung trò chuyện"
    } else {
        submitted_reason
    };
    if target.is_empty()
        || target == reporter
        || !state.accounts.contains_key(target)
        || reason.is_empty()
        || reason.chars().count() > 500
        || message.chars().count() > 1000
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Người chơi, nội dung hoặc lý do báo cáo không hợp lệ.",
        );
    }
    let mut admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    if admin.reports.iter().any(|report| {
        report["reporterId"] == reporter
            && report["at"].as_i64().unwrap_or(0) > AppState::now_ms() - 30_000
    }) {
        return error(
            StatusCode::TOO_MANY_REQUESTS,
            "Vui lòng chờ 30 giây trước khi gửi báo cáo tiếp theo.",
        );
    }
    let before = admin.clone();
    let id = Uuid::new_v4().to_string();
    admin.reports.push(json!({"id":id,"at":AppState::now_ms(),"reporterId":reporter,"targetId":target,
        "reason":reason,"message":message,"channel":body["channel"].as_str().unwrap_or("").chars().take(40).collect::<String>(),"status":"open"}));
    if admin.reports.len() > 2_000 {
        admin.reports.remove(0);
    }
    if let Err(error) = admin.save(&state) {
        *admin = before;
        return storage_error(error);
    }
    Json(json!({"ok":true,"id":id})).into_response()
}

async fn resolve_report(
    Path(id): Path<String>,
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    let reason = match reason(&body) {
        Ok(reason) => reason,
        Err(response) => return response,
    };
    let status = body["status"].as_str().unwrap_or("resolved");
    if !matches!(status, "open" | "resolved" | "dismissed") {
        return error(StatusCode::BAD_REQUEST, "Trạng thái báo cáo không hợp lệ.");
    }
    let mut admin = state.admin.lock().unwrap_or_else(|e| e.into_inner());
    let before = admin.clone();
    let Some(report) = admin.reports.iter_mut().find(|r| r["id"] == id) else {
        return error(StatusCode::NOT_FOUND, "Không tìm thấy báo cáo.");
    };
    report["status"] = json!(status);
    report["resolution"] = json!(reason);
    report["updatedAt"] = json!(AppState::now_ms());
    admin.record("report.update", &id, &reason, json!({"status":status}));
    if let Err(error) = admin.save(&state) {
        *admin = before;
        return storage_error(error);
    }
    Json(json!({"ok":true})).into_response()
}

async fn announce(State(state): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    let text = body
        .get("text")
        .or_else(|| body.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if text.is_empty()
        || text.chars().count() > 500
        || text.chars().any(|c| c.is_control() && c != '\n')
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Thông báo cần có từ 1 đến 500 ký tự.",
        );
    }
    let packet =
        json!({"op":"world_chat","id":"thien_dao","name":"Thiên Đạo","text":text,"system":true})
            .to_string();
    let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    let mut recipients = 0;
    for room in rooms {
        let room = room.read().await;
        for player in room.players.values() {
            if player.tx.send(packet.clone()).is_ok() {
                recipients += 1;
            }
        }
    }
    let recorded = audit(
        &state,
        "announcement",
        "world",
        "",
        json!({"text":text,"recipients":recipients}),
    );
    Json(json!({"ok":true,"recipients":recipients,"auditRecorded":recorded})).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use axum::body::to_bytes;

    fn account(state: &Arc<AppState>, id: &str) -> AccountRecord {
        let account = AccountRecord {
            user_id: id.into(),
            username: format!("user_{id}"),
            email: "private@example.test".into(),
            linked_email: Some("hidden@example.test".into()),
            linked_email_verified: true,
            recovery_code: Some("secret-recovery".into()),
            password_hash: "secret-password-hash".into(),
            token: format!("secret-token-{id}"),
            guest: false,
            has_char: true,
            appearance: json!({"name":format!("Đạo hữu {id}")}),
            save: AccountRecord::default_save(
                &crate::config::ServerConfig::default(),
                "nam_luyen_khi_thanh_van",
            ),
            map_id: "tan_vien".into(),
            khu: 1,
            x: 272.0,
            y: 848.0,
            dir: 0,
        };
        state.token_index.insert(account.token.clone(), id.into());
        state
            .username_index
            .insert(account.username.clone(), id.into());
        state.accounts.insert(id.into(), account.clone());
        account
    }

    async fn json_body(response: Response) -> Value {
        serde_json::from_slice(&to_bytes(response.into_body(), 2_000_000).await.unwrap()).unwrap()
    }

    fn player(state: &Arc<AppState>, id: &str) -> OnlinePlayer {
        let mut player = test_support::player(state);
        player.id = id.into();
        player.user_id = id.into();
        player
    }

    #[tokio::test]
    async fn offline_adjustments_are_validated_persisted_and_audited_without_credentials() {
        let state = test_support::state();
        let original = account(&state, "one");
        let response = change_character(
            Path("one".into()),
            State(state.clone()),
            Json(json!({"action":"grant","currency":"stones","amount":137,"reason":"Hỗ trợ"})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let disk: Vec<AccountRecord> = serde_json::from_str(
            &std::fs::read_to_string(state.data_dir.join("accounts.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            disk[0].save["stones"],
            original.save["stones"].as_i64().unwrap() + 137
        );
        let response = change_character(
            Path("one".into()),
            State(state.clone()),
            Json(json!({"action":"grant","currency":"stones","amount":-99999})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(state.accounts.get("one").unwrap().save["stones"], 637);
        for body in [
            json!({"action":"item","itemId":"missing-item","qty":1}),
            json!({"action":"item","itemId":"tu_khi_dan","qty":0}),
            json!({"action":"realm","realm":"missing-realm"}),
            json!({"action":"teleport","mapId":"dai_hoi_dau"}),
        ] {
            assert_eq!(
                change_character(Path("one".into()), State(state.clone()), Json(body))
                    .await
                    .status(),
                StatusCode::BAD_REQUEST
            );
        }
        let response = character(Path("one".into()), State(state.clone())).await;
        let body = json_body(response).await;
        let serialized = body.to_string();
        for secret in [
            "password_hash",
            "secret-password",
            "secret-token",
            "secret-recovery",
            "private@example",
            "hidden@example",
        ] {
            assert!(!serialized.contains(secret), "Leaked {secret}");
        }
        assert_eq!(body["online"], false);
        assert_eq!(body["character"]["data"]["stones"], 637);
        let reloaded = AdminStore::load(&state.data_dir).unwrap();
        assert_eq!(reloaded.history.len(), 1);
        assert_eq!(reloaded.history[0]["action"], "grant");
    }

    #[tokio::test]
    async fn live_adjustment_uses_room_progress_and_preserves_it_through_checkpoint() {
        let state = test_support::state();
        account(&state, "live");
        let room = state.get_or_create_room("tan_vien", 1);
        let mut p = player(&state, "live");
        p.save["stones"] = json!(900);
        p.save["exp"] = json!(456);
        p.hp = 12.0;
        room.write().await.players.insert("live".into(), p);
        state
            .online_users
            .insert("live".into(), ("tan_vien".into(), 1));
        state
            .active_sessions
            .insert("live".into(), "session".into());
        assert_eq!(overview(State(state.clone())).await.0["online"], 1);
        let response = change_character(
            Path("live".into()),
            State(state.clone()),
            Json(json!({"action":"grant","currency":"stones","amount":100})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(room.read().await.players["live"].save["stones"], 1000);
        assert_eq!(state.accounts.get("live").unwrap().save["exp"], 456);
        state.checkpoint().await.unwrap();
        assert_eq!(state.accounts.get("live").unwrap().save["stones"], 1000);
        assert_eq!(
            state.accounts.get("live").unwrap().save["_serverRuntime"]["hp"],
            12.0
        );
        assert_eq!(
            change_character(
                Path("live".into()),
                State(state.clone()),
                Json(json!({"action":"heal"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        let room = room.read().await;
        assert_eq!(room.players["live"].hp, room.players["live"].hp_max);
        assert_eq!(
            state.accounts.get("live").unwrap().save["_serverRuntime"]["hp"],
            room.players["live"].hp_max
        );
    }

    #[tokio::test]
    async fn moderation_persists_bans_mutes_and_revokes_sessions() {
        let state = test_support::state();
        let original = account(&state, "one");
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            format!("Bearer {}", original.token).parse().unwrap(),
        );
        assert_eq!(crate::request_user(&headers, &state), Some("one".into()));
        assert_eq!(
            moderate(
                Path("one".into()),
                State(state.clone()),
                Json(json!({"action":"ban","reason":"Kiểm tra"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert!(is_banned(&state, "one"));
        assert!(crate::request_user(&headers, &state).is_none());
        assert!(AdminStore::load(&state.data_dir)
            .unwrap()
            .bans
            .contains_key("one"));
        assert_eq!(
            moderate(
                Path("one".into()),
                State(state.clone()),
                Json(json!({"action":"unban"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert!(!is_banned(&state, "one"));
        assert_eq!(
            moderate(
                Path("one".into()),
                State(state.clone()),
                Json(json!({"action":"mute","minutes":10}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert!(muted_until(&state, "one") > AppState::now_ms());
        assert_eq!(
            moderate(
                Path("one".into()),
                State(state.clone()),
                Json(json!({"action":"kick"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert!(!state.token_index.contains_key(&original.token));
        assert!(crate::request_user(&headers, &state).is_none());
        assert_eq!(
            moderate(
                Path("missing".into()),
                State(state.clone()),
                Json(json!({"action":"ban"}))
            )
            .await
            .status(),
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn managed_giftcodes_use_the_real_redemption_and_usage_records() {
        let state = test_support::state();
        account(&state, "one");
        let room = state.get_or_create_room("tan_vien", 1);
        room.write()
            .await
            .players
            .insert("one".into(), player(&state, "one"));
        state
            .online_users
            .insert("one".into(), ("tan_vien".into(), 1));
        state.active_sessions.insert("one".into(), "session".into());
        let body = json!({"code":"TEST2026","stones":123,"exp":50,"items":{"tu_khi_dan":2},"active":false,"expiresAt":0});
        assert_eq!(
            save_giftcode(State(state.clone()), Json(body.clone()))
                .await
                .status(),
            StatusCode::OK
        );
        // Use bound payloads because command handlers borrow them across awaits.
        let payload = json!({"ma":"TEST2026"});
        assert_eq!(
            crate::systems::social_activities::handle_social_cmd(
                &state, &room, "one", "giftcode", &payload
            )
            .await
            .unwrap()["ok"],
            false
        );
        let mut enabled = body;
        enabled["active"] = json!(true);
        assert_eq!(
            save_giftcode(State(state.clone()), Json(enabled.clone()))
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            crate::systems::social_activities::handle_social_cmd(
                &state, &room, "one", "giftcode", &payload
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(room.read().await.players["one"].save["stones"], 623);
        assert_eq!(
            room.read().await.players["one"].save["bag"]["tu_khi_dan"],
            2
        );
        assert_eq!(
            crate::systems::social_activities::handle_social_cmd(
                &state, &room, "one", "giftcode", &payload
            )
            .await
            .unwrap()["ok"],
            false
        );
        let list = json_body(giftcodes(State(state.clone())).await).await;
        assert_eq!(list["giftcodes"][0]["usedCount"], 1);
        enabled["code"] = json!("EXPIRED");
        enabled["expiresAt"] = json!(1);
        assert_eq!(
            save_giftcode(State(state.clone()), Json(enabled))
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            crate::systems::social_activities::handle_social_cmd(
                &state,
                &room,
                "one",
                "giftcode",
                &json!({"ma":"EXPIRED"})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            delete_giftcode(Path("TEST2026".into()), State(state.clone()))
                .await
                .status(),
            StatusCode::OK
        );
        assert!(read_giftcodes(&state).unwrap().get("TEST2026").is_none());
    }

    #[tokio::test]
    async fn feedback_queue_is_bounded_durable_resolvable_and_restart_idempotent() {
        let state = test_support::state();
        let reporter = account(&state, "feedback-owner");
        {
            let mut store = state.admin.lock().unwrap();
            store
                .bans
                .insert("unrelated".into(), json!({"reason":"preserve"}));
            store.history.push(json!({"action":"preserve-history"}));
            for i in 0..2_000 {
                store
                    .reports
                    .push(json!({"id":format!("old-{i}"),"at":1,"status":"resolved"}));
            }
        }
        let now = AppState::now_ms();
        let text = "Bảng giờ boss đang đứng ở Sắp xuất hiện.\nXin kiểm tra giúp.";
        let accepted =
            store_player_feedback(&state, &reporter.user_id, "Tên Thật", text, now, 60_000);
        assert_eq!(accepted["ok"], true);
        let id = accepted["id"].as_str().unwrap().to_owned();
        let stored = AdminStore::load(&state.data_dir).unwrap();
        assert_eq!(stored.reports.len(), 2_000);
        assert_eq!(stored.reports[0]["id"], "old-1");
        let entry = stored.reports.last().unwrap();
        assert_eq!(entry["id"], id);
        assert_eq!(entry["reporterId"], reporter.user_id);
        assert_eq!(entry["reporterName"], "Tên Thật");
        assert_eq!(entry["message"], text);
        assert_eq!(entry["kind"], "feedback");
        assert_eq!(entry["targetId"], "server");
        assert_eq!(entry["status"], "open");
        assert!(stored.bans.contains_key("unrelated"));
        assert_eq!(stored.history[0]["action"], "preserve-history");
        assert!(!entry.to_string().contains("secret-token"));
        assert!(!entry.to_string().contains("private@example"));
        let duplicate =
            store_player_feedback(&state, &reporter.user_id, "Tên Thật", text, now + 1, 60_000);
        assert_eq!(duplicate["ok"], true);
        assert_eq!(duplicate["duplicate"], true);
        assert_eq!(duplicate["id"], id);
        let limited = store_player_feedback(
            &state,
            &reporter.user_id,
            "Tên Thật",
            "Nội dung mới",
            now + 2,
            60_000,
        );
        assert_eq!(limited["code"], "rate_limited");
        assert_eq!(limited["retryAfterMs"], 59_998);
        state.save_accounts();
        std::fs::write(
            state.data_dir.join("game_data.json"),
            include_str!("../data/game_data.json"),
        )
        .unwrap();
        std::fs::write(
            state.data_dir.join("world_data.json"),
            include_str!("../data/world_data.json"),
        )
        .unwrap();
        let restarted = AppState::new(state.base_dir.clone(), None).unwrap();
        let duplicate = store_player_feedback(
            &restarted,
            &reporter.user_id,
            "Tên Thật",
            text,
            now + 3,
            60_000,
        );
        assert_eq!(duplicate["ok"], true);
        assert_eq!(duplicate["id"], id);
        assert_eq!(restarted.admin.lock().unwrap().reports.len(), 2_000);
        assert_eq!(
            reports(State(restarted.clone())).await.0["reports"][0]["id"],
            id
        );
        assert_eq!(
            resolve_report(
                Path(id.clone()),
                State(restarted.clone()),
                Json(json!({"status":"resolved","reason":"Đã sửa lỗi"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        let stored = AdminStore::load(&state.data_dir).unwrap();
        assert_eq!(stored.reports.last().unwrap()["status"], "resolved");
        assert_eq!(stored.reports.last().unwrap()["resolution"], "Đã sửa lỗi");
        let next = store_player_feedback(
            &restarted,
            &reporter.user_id,
            "Tên Thật",
            "Nội dung mới",
            now + 60_000,
            60_000,
        );
        assert_eq!(
            next["ok"], true,
            "Public cooldown ends at exactly 60 seconds"
        );
        assert_ne!(next["id"], id);
    }

    #[test]
    fn feedback_storage_failure_does_not_publish_or_consume_cooldown() {
        let state = test_support::state();
        let reporter = account(&state, "feedback-failure");
        let path = state.data_dir.join("admin_state.json");
        std::fs::create_dir(&path).unwrap();
        let now = AppState::now_ms();
        let failed = store_player_feedback(
            &state,
            &reporter.user_id,
            "Đạo Hữu",
            "Góp ý hợp lệ",
            now,
            60_000,
        );
        assert_eq!(failed["ok"], false);
        assert_eq!(failed["code"], "storage");
        assert_eq!(failed["applied"], false);
        assert!(state.admin.lock().unwrap().reports.is_empty());
        std::fs::remove_dir(&path).unwrap();
        let accepted = store_player_feedback(
            &state,
            &reporter.user_id,
            "Đạo Hữu",
            "Góp ý hợp lệ",
            now + 1,
            60_000,
        );
        assert_eq!(accepted["ok"], true);
        assert_eq!(AdminStore::load(&state.data_dir).unwrap().reports.len(), 1);
        assert_eq!(
            store_player_feedback(
                &state,
                "missing-account",
                "Spoofed",
                "Góp ý giả mạo",
                now,
                60_000
            )["code"],
            "auth"
        );
        assert_eq!(AdminStore::load(&state.data_dir).unwrap().reports.len(), 1);
    }

    #[test]
    fn feedback_post_publication_error_preserves_receipt_and_retry_never_duplicates() {
        let state = test_support::state();
        let reporter = account(&state, "feedback-published");
        let now = AppState::now_ms();
        let pending = store_player_feedback_with_writer(
            &state,
            &reporter.user_id,
            "Đạo Hữu",
            "Góp ý đã ghi nhận",
            now,
            60_000,
            |path, raw| {
                atomic_write_json(path, raw)?;
                Err(std::io::Error::other(
                    "injected post-publication acknowledgement failure",
                ))
            },
        );
        assert_eq!(pending["ok"], false);
        assert_eq!(pending["applied"], true);
        assert_eq!(pending["pending"], true);
        let id = pending["id"].clone();
        assert_eq!(state.admin.lock().unwrap().reports.len(), 1);
        assert_eq!(
            AdminStore::load(&state.data_dir).unwrap().reports[0]["id"],
            id
        );
        let retry = store_player_feedback(
            &state,
            &reporter.user_id,
            "Đạo Hữu",
            "Góp ý đã ghi nhận",
            now + 1,
            60_000,
        );
        assert_eq!(retry["ok"], true);
        assert_eq!(retry["duplicate"], true);
        assert_eq!(retry["id"], id);
        assert_eq!(AdminStore::load(&state.data_dir).unwrap().reports.len(), 1);
    }

    #[tokio::test]
    async fn admin_reports_are_authenticated_durable_and_resolvable() {
        let state = test_support::state();
        let reporter = account(&state, "reporter");
        account(&state, "target");
        // Match the shipped client's optional-reason report exactly.
        let body = json!({"action":"report","targetId":"target","targetName":"Đạo hữu target","reason":"","message":"Nội dung cần kiểm duyệt","channel":"world"});
        assert_eq!(
            submit_report(HeaderMap::new(), State(state.clone()), Json(body.clone()))
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            format!("Bearer {}", reporter.token).parse().unwrap(),
        );
        let response =
            submit_report(headers.clone(), State(state.clone()), Json(body.clone())).await;
        assert_eq!(response.status(), StatusCode::OK);
        let id = json_body(response).await["id"].as_str().unwrap().to_owned();
        assert_eq!(
            AdminStore::load(&state.data_dir).unwrap().reports[0]["status"],
            "open"
        );
        assert_eq!(
            AdminStore::load(&state.data_dir).unwrap().reports[0]["reason"],
            "Báo cáo nội dung trò chuyện"
        );
        assert_eq!(
            submit_report(headers, State(state.clone()), Json(body))
                .await
                .status(),
            StatusCode::TOO_MANY_REQUESTS
        );
        assert_eq!(
            resolve_report(
                Path(id),
                State(state.clone()),
                Json(json!({"status":"resolved","reason":"Đã xử lý"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            AdminStore::load(&state.data_dir).unwrap().reports[0]["status"],
            "resolved"
        );
    }

    #[tokio::test]
    async fn config_updates_validate_catalogs_and_record_history() {
        let state = test_support::state();
        let mut config = crate::config::ServerConfig::default();
        config.rates.exp_kill_multiplier = 2.0;
        assert_eq!(
            crate::api_update_server_config(State(state.clone()), Json(config.clone()))
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(state.config.read().await.rates.exp_kill_multiplier, 2.0);
        assert_eq!(
            AdminStore::load(&state.data_dir).unwrap().history[0]["action"],
            "config.update"
        );
        config.starter.map_id = "missing-map".into();
        assert_eq!(
            crate::api_update_server_config(State(state.clone()), Json(config))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        let mut config = crate::config::ServerConfig::default();
        config.server.tick_hz = 20;
        assert_eq!(
            crate::api_update_server_config(State(state.clone()), Json(config))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(state.config.read().await.server.tick_hz, 10);
    }

    #[tokio::test]
    async fn live_socket_teleport_mute_kick_and_ban_are_enforced() {
        use futures::{SinkExt, StreamExt};
        use tokio_tungstenite::{
            connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream,
        };
        type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
        async fn packet(client: &mut Client, op: &str) -> Value {
            tokio::time::timeout(std::time::Duration::from_secs(3), async {
                while let Some(Ok(message)) = client.next().await {
                    if let Message::Text(text) = message {
                        let value: Value = serde_json::from_str(&text).unwrap();
                        if value["op"] == op {
                            return value;
                        }
                    }
                }
                panic!("Socket closed before {op}")
            })
            .await
            .expect("socket response timed out")
        }
        let state = test_support::state();
        let original = account(&state, "socket");
        let app = Router::new()
            .route("/", get(crate::root_or_ws_handler))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let (mut client, _) = connect_async(format!("ws://{address}/")).await.unwrap();
        client
            .send(Message::Text(
                json!({"op":"hello","token":original.token}).to_string(),
            ))
            .await
            .unwrap();
        packet(&mut client, "map").await;
        assert_eq!(
            change_character(
                Path("socket".into()),
                State(state.clone()),
                Json(json!({"action":"teleport","mapId":"thanh_truc_lam"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        packet(&mut client, "map").await;
        assert_eq!(
            state.online_users.get("socket").unwrap().0,
            "thanh_truc_lam"
        );
        assert_eq!(
            state.accounts.get("socket").unwrap().map_id,
            "thanh_truc_lam"
        );
        assert!(!state
            .rooms
            .get("tan_vien:1")
            .unwrap()
            .read()
            .await
            .players
            .contains_key("socket"));
        assert_eq!(
            moderate(
                Path("socket".into()),
                State(state.clone()),
                Json(json!({"action":"mute","durationMinutes":1}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        client
            .send(Message::Text(
                json!({"op":"chat","text":"Should be muted","channel":"world"}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut client, "err").await["code"], "muted");
        assert_eq!(
            moderate(
                Path("socket".into()),
                State(state.clone()),
                Json(json!({"action":"kick"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            while state.active_sessions.contains_key("socket") {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        assert!(!state.online_users.contains_key("socket"));
        let token = state.accounts.get("socket").unwrap().token.clone();
        assert_eq!(
            moderate(
                Path("socket".into()),
                State(state.clone()),
                Json(json!({"action":"ban"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        let (mut denied, _) = connect_async(format!("ws://{address}/")).await.unwrap();
        denied
            .send(Message::Text(
                json!({"op":"hello","token":token}).to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(packet(&mut denied, "err").await["code"], "auth");
        assert!(!state.active_sessions.contains_key("socket"));
        denied.close(None).await.unwrap();
        server.abort();
    }
}
