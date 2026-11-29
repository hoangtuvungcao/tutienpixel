mod account_features;
mod admin;
mod config;
mod database;
mod deployment;
mod http_security;
mod password;
mod persistence_gate;
mod postgres_storage;
mod snapshot_delta;
mod state;
mod systems;
mod ws;
mod ws_admission;

use crate::config::ServerConfig;
use crate::state::{AccountCommitError, AccountRecord, AppState};
use account_features::{
    delete as api_account_delete, find_login as api_account_tim_dang_nhap,
    forgot as api_account_quen_mat_khau, link as api_account_lien_ket_email,
    resend as api_account_lien_ket_gui_lai, reset as api_account_dat_mat_khau,
    verify_link as api_account_lien_ket_xac_nhan,
};
use anyhow::Context;
use axum::{
    extract::{ws::WebSocketUpgrade, ConnectInfo, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Extension, Json, Router,
};
use password::{hash_password, valid_password, verify_password};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tower_http::services::ServeDir;
use uuid::Uuid;

fn valid_username(username: &str) -> bool {
    (3..=64).contains(&username.len())
        && username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

fn request_user(headers: &HeaderMap, state: &AppState) -> Option<String> {
    let token = extract_bearer(headers)?;
    let uid = state.token_index.get(&token)?.value().clone();
    if admin::is_banned(state, &uid) {
        return None;
    }
    state
        .accounts
        .get(&uid)
        .filter(|a| a.token == token)
        .map(|_| uid.clone())
}

fn account_commit_error(error: AccountCommitError) -> Response {
    let (status, code, message) = match error {
        AccountCommitError::Conflict => (
            StatusCode::CONFLICT,
            "user_already_exists",
            "Đạo hiệu đã tồn tại.",
        ),
        AccountCommitError::Stale => (
            StatusCode::UNAUTHORIZED,
            "credentials_changed",
            "Phiên đăng nhập đã thay đổi. Vui lòng đăng nhập lại.",
        ),
        AccountCommitError::DeletionBlocked(message) => {
            (StatusCode::CONFLICT, "account_deletion_blocked", message)
        }
        AccountCommitError::AccountOnline => (
            StatusCode::CONFLICT,
            "account_online",
            "Hãy ngắt kết nối nhân vật trước khi xóa tài khoản.",
        ),
        AccountCommitError::RoomFull => (
            StatusCode::CONFLICT,
            "room_full",
            "Khu vực đã đủ người. Vui lòng chọn khu khác hoặc thử lại sau.",
        ),
        AccountCommitError::Storage { published, error } => {
            tracing::error!(published, %error, "Account operation could not confirm persistence");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                if published {
                    "persistence_pending"
                } else {
                    "persistence_unavailable"
                },
                "Chưa xác nhận lưu được tài khoản. Vui lòng thử đăng nhập lại sau.",
            )
        }
    };
    (
        status,
        Json(json!({"ok":false,"code":code,"error":message,"error_description":message})),
    )
        .into_response()
}

fn extract_bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn email_to_username(email: &str) -> String {
    let clean = email.trim().to_lowercase();
    if let Some((user, _)) = clean.split_once('@') {
        user.to_string()
    } else {
        clean
    }
}

async fn root_or_ws_handler(
    ws: Option<WebSocketUpgrade>,
    State(state): State<Arc<AppState>>,
    admission: Option<Extension<ws_admission::Admission>>,
    peer: Option<ConnectInfo<SocketAddr>>,
) -> Response {
    if let Some(ws_upgrade) = ws {
        return websocket_upgrade_response(ws_upgrade, state, admission, peer.map(|peer| peer.0));
    }
    let index_path = state.web_dir.join("index.html");
    match tokio::fs::read(&index_path).await {
        Ok(bytes) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
            bytes,
        )
            .into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "Missing web/index.html").into_response(),
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    admission: Option<Extension<ws_admission::Admission>>,
    peer: Option<ConnectInfo<SocketAddr>>,
) -> Response {
    websocket_upgrade_response(ws, state, admission, peer.map(|peer| peer.0))
}

fn websocket_upgrade_response(
    ws_upgrade: WebSocketUpgrade,
    state: Arc<AppState>,
    admission: Option<Extension<ws_admission::Admission>>,
    peer: Option<SocketAddr>,
) -> Response {
    if writer_authority_lost(&state) || *state.shutdown_receiver().borrow() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let admission = admission
        .map(|Extension(pool)| pool)
        .unwrap_or_else(ws_admission::Admission::shared_default);
    let Ok(permit) = admission.try_acquire() else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"ok":false,"code":"server_full",
                "error":"Máy chủ đang đầy kết nối. Vui lòng thử lại sau ít phút."})),
        )
            .into_response();
    };
    ws_upgrade
        .max_message_size(32_768)
        .max_frame_size(32_768)
        .on_upgrade(move |socket| async move {
            let _connection_permit = permit;
            ws::handle_ws_socket(socket, state, peer.map(|peer| peer.ip())).await;
        })
        .into_response()
}

async fn health_handler() -> impl IntoResponse {
    Json(json!({
        "ok": true,
        "service": "tutienpixel-rust-server",
        "protocol": 28
    }))
}

/// Readiness is separate from liveness: an instance is not ready to receive
/// traffic unless its configured PostgreSQL store is reachable.
async fn readiness_handler(State(state): State<Arc<AppState>>) -> Response {
    let unavailable = if writer_authority_lost(&state) {
        Some("writer_lost")
    } else if *state.shutdown_receiver().borrow() {
        Some("shutting_down")
    } else {
        None
    };
    if let Some(storage) = unavailable {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"ok":false,"storage":storage})),
        )
            .into_response();
    }
    let Some(pool) = state.db_pool.as_ref() else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"ok":false,"storage":"unavailable"})),
        )
            .into_response();
    };

    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(pool)
        .await
    {
        Ok(_) if !writer_authority_lost(&state) && !*state.shutdown_receiver().borrow() => (
            StatusCode::OK,
            Json(json!({"ok":true,"storage":"postgresql"})),
        )
            .into_response(),
        Ok(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"ok":false,"storage":"unavailable"})),
        )
            .into_response(),
        Err(error) => {
            tracing::warn!(%error, "Readiness check could not reach PostgreSQL");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"ok":false,"storage":"unavailable"})),
            )
                .into_response()
        }
    }
}

// ============================================================================
// Supabase-Compatible Auth & REST Endpoints (/auth/v1/* & /rest/v1/*)
// ============================================================================

async fn supabase_signup(State(state): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    let email = body
        .get("email")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let meta = body.get("data").cloned().unwrap_or_else(|| json!({}));
    let is_guest = meta.get("guest").and_then(|v| v.as_bool()).unwrap_or(false);
    let username = meta
        .get("username")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| email_to_username(&email));

    if !valid_username(&username) || email.len() > 255 {
        return (
            StatusCode::BAD_REQUEST,
            Json(
                json!({ "error": "invalid_signup", "error_description": "Đạo hiệu không hợp lệ." }),
            ),
        )
            .into_response();
    }
    if !valid_password(password) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "weak_password", "error_description": "Password should be at least 6 characters" })),
        )
            .into_response();
    }

    if state.username_index.contains_key(&username) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "user_already_exists", "error_description": "User already registered" })),
        )
            .into_response();
    }

    let cfg = state.config.read().await.clone();
    let password_hash = match hash_password(password).await {
        Ok(hash) => hash,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let user_id = Uuid::new_v4().to_string();
    let token = format!("tok_{}", Uuid::new_v4().simple());
    let acc = AccountRecord {
        user_id: user_id.clone(),
        username: username.clone(),
        email: if email.is_empty() {
            format!("{}@players.phamnhan.game", username)
        } else {
            email
        },
        linked_email: None,
        linked_email_verified: false,
        recovery_code: None,
        password_hash,
        token: token.clone(),
        guest: is_guest,
        has_char: false,
        appearance: json!({}),
        save: AccountRecord::default_save(&cfg, "nam_luyen_khi_thanh_van"),
        map_id: cfg.starter.map_id.clone(),
        khu: 1,
        x: (cfg.starter.spawn_tx as f64) * 32.0 + 16.0,
        y: (cfg.starter.spawn_ty as f64) * 32.0 + 16.0,
        dir: 0,
    };

    let supa_user = acc.to_supabase_user();
    if let Err(error) = state.insert_account_durable(acc) {
        return account_commit_error(error);
    }

    let session = json!({
        "access_token": token,
        "token_type": "bearer",
        "expires_in": 31536000,
        "refresh_token": token,
        "user": supa_user
    });

    (
        StatusCode::OK,
        Json(json!({
            "access_token": token,
            "token_type": "bearer",
            "expires_in": 31536000,
            "refresh_token": token,
            "user": supa_user,
            "session": session
        })),
    )
        .into_response()
}

async fn supabase_token(State(state): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    let email = body
        .get("email")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let username = email_to_username(&email);

    let uid_opt = state
        .accounts
        .iter()
        .find(|a| {
            a.email.eq_ignore_ascii_case(&email)
                || (a.linked_email_verified && a.linked_email.as_deref() == Some(email.as_str()))
        })
        .map(|a| a.user_id.clone())
        .or_else(|| {
            (!email.contains('@') || email.ends_with("@players.phamnhan.game"))
                .then(|| {
                    state
                        .username_index
                        .get(&username)
                        .map(|r| r.value().clone())
                })
                .flatten()
        });

    if let Some(uid) = uid_opt {
        let snapshot = state.accounts.get(&uid).map(|acc| acc.value().clone());
        if let Some(snapshot) = snapshot {
            if verify_password(password, &snapshot.password_hash).await {
                if admin::is_banned(&state, &uid) {
                    return (StatusCode::FORBIDDEN, Json(json!({"error":"account_banned", "error_description":"Tài khoản đã bị khóa. Vui lòng liên hệ quản trị viên."}))).into_response();
                }
                let upgraded = if snapshot.password_hash.starts_with("$argon2id$") {
                    None
                } else {
                    hash_password(password).await.ok()
                };
                let tok = format!("tok_{}", Uuid::new_v4().simple());
                let supa_user = match state.update_account_durable(&uid, |acc| {
                    if acc.password_hash != snapshot.password_hash {
                        return Err(AccountCommitError::Stale);
                    }
                    acc.token = tok.clone();
                    if let Some(hash) = upgraded {
                        acc.password_hash = hash;
                    }
                    Ok(acc.to_supabase_user())
                }) {
                    Ok(user) => user,
                    Err(error) => return account_commit_error(error),
                };
                let session = json!({
                    "access_token": tok,
                    "token_type": "bearer",
                    "expires_in": 31536000,
                    "refresh_token": tok,
                    "user": supa_user
                });
                return (
                    StatusCode::OK,
                    Json(json!({
                        "access_token": tok,
                        "token_type": "bearer",
                        "expires_in": 31536000,
                        "refresh_token": tok,
                        "user": supa_user,
                        "session": session
                    })),
                )
                    .into_response();
            }
        }
    }

    (
        StatusCode::BAD_REQUEST,
        Json(json!({
            "error": "invalid_grant",
            "error_description": "Invalid login credentials"
        })),
    )
        .into_response()
}

async fn supabase_user(headers: HeaderMap, State(state): State<Arc<AppState>>) -> Response {
    if let Some(uid) = request_user(&headers, &state) {
        if let Some(acc) = state.accounts.get(&uid) {
            return (StatusCode::OK, Json(acc.to_supabase_user())).into_response();
        }
    }
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": "unauthorized" })),
    )
        .into_response()
}

async fn rest_get_characters(
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    State(state): State<Arc<AppState>>,
) -> Response {
    let Some(uid) = request_user(&headers, &state) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if params
        .get("user_id")
        .is_some_and(|requested| requested.trim_start_matches("eq.") != uid)
    {
        return StatusCode::FORBIDDEN.into_response();
    }

    {
        let u = uid;
        if let Some(acc) = state.accounts.get(&u) {
            if acc.has_char {
                return (
                    StatusCode::OK,
                    Json(json!({
                        "data": {
                            "user_id": acc.user_id,
                            "name": acc.appearance.get("name").and_then(|v| v.as_str()).unwrap_or(&acc.username),
                            "appearance": acc.appearance,
                            "map_id": acc.map_id,
                            "x": acc.x.round() as i32,
                            "y": acc.y.round() as i32,
                            "dir": acc.dir,
                            "realm_id": acc.save.get("realm").and_then(|v| v.as_str()).unwrap_or("pham_nhan"),
                            "exp": acc.save.get("exp").and_then(|v| v.as_i64()).unwrap_or(0),
                            "save": crate::systems::social_activities::save_for_client(&acc.save)
                        }
                    })),
                )
                    .into_response();
            }
        }
    }
    (StatusCode::OK, Json(json!({ "data": null }))).into_response()
}

async fn rest_post_characters(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(_body): Json<Value>,
) -> Response {
    if request_user(&headers, &state).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    (StatusCode::FORBIDDEN, Json(json!({"ok": false, "error": "Save do máy chủ quản lý. Hãy tạo nhân vật và thực hiện thao tác qua WebSocket."}))).into_response()
}

// ============================================================================
// Game Account & Moderation REST Endpoints (/api/account/* & /api/moderation/*)
// ============================================================================

async fn api_account_captcha() -> impl IntoResponse {
    Json(json!({ "ok": true, "bat": false }))
}

async fn api_account_dang_ky(
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    let ten = body
        .get("ten")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let mat_khau = body.get("matKhau").and_then(|v| v.as_str()).unwrap_or("");

    if !valid_username(&ten) || !valid_password(mat_khau) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "Đạo hiệu từ 3 ký tự và mật khẩu từ 6 ký tự." })),
        )
            .into_response();
    }
    if state.username_index.contains_key(&ten) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "Đạo hiệu này đã có người dùng." })),
        )
            .into_response();
    }

    let cfg = state.config.read().await.clone();
    let password_hash = match hash_password(mat_khau).await {
        Ok(hash) => hash,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let user_id = Uuid::new_v4().to_string();
    let token = format!("tok_{}", Uuid::new_v4().simple());
    let acc = AccountRecord {
        user_id: user_id.clone(),
        username: ten.clone(),
        email: format!("{}@players.phamnhan.game", ten),
        linked_email: None,
        linked_email_verified: false,
        recovery_code: None,
        password_hash,
        token: token.clone(),
        guest: false,
        has_char: false,
        appearance: json!({}),
        save: AccountRecord::default_save(&cfg, "nam_luyen_khi_thanh_van"),
        map_id: cfg.starter.map_id.clone(),
        khu: 1,
        x: (cfg.starter.spawn_tx as f64) * 32.0 + 16.0,
        y: (cfg.starter.spawn_ty as f64) * 32.0 + 16.0,
        dir: 0,
    };

    if let Err(error) = state.insert_account_durable(acc) {
        return account_commit_error(error);
    }

    (StatusCode::OK, Json(json!({ "ok": true }))).into_response()
}

async fn api_get_server_config(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let cfg = state.config.read().await.clone();
    Json(json!({ "ok": true, "config": cfg }))
}

async fn api_update_server_config(
    State(state): State<Arc<AppState>>,
    Json(new_cfg): Json<ServerConfig>,
) -> Response {
    if new_cfg.validate().is_err() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"ok":false,"error":"Giá trị cấu hình không hợp lệ."})),
        )
            .into_response();
    }
    if new_cfg.server.tick_hz != 10 {
        return (StatusCode::BAD_REQUEST,Json(json!({"ok":false,"error":"Máy chủ dùng nhịp mô phỏng cố định 10 Hz để bảo toàn tốc độ chiến đấu và phần thưởng."}))).into_response();
    }
    let starter_map = state.find_map_def(&new_cfg.starter.map_id);
    if new_cfg.server.port == 0
        || !state::all_realm_stats()
            .iter()
            .any(|realm| realm.id == new_cfg.starter.realm)
        || new_cfg
            .starter
            .items
            .keys()
            .any(|id| state.game_data["ITEMS"].get(id).is_none())
        || !starter_map.is_some_and(|map| {
            map["scope"].as_str().unwrap_or("shared") == "shared"
                && new_cfg.starter.spawn_tx >= 0
                && new_cfg.starter.spawn_ty >= 0
                && (new_cfg.starter.spawn_tx as f64) < map["width"].as_f64().unwrap_or(0.0)
                && (new_cfg.starter.spawn_ty as f64) < map["height"].as_f64().unwrap_or(0.0)
        })
    {
        return (StatusCode::BAD_REQUEST,Json(json!({"ok":false,"error":"Cổng, cảnh giới, vật phẩm hoặc tọa độ/bản đồ tân thủ không hợp lệ."}))).into_response();
    }
    let mut cfg = state.config.write().await;
    let previous = cfg.clone();
    let save_result = serde_json::to_value(&new_cfg)
        .map_err(anyhow::Error::from)
        .and_then(|value| state.save_runtime_document("server_config", &value));
    if save_result.is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"ok":false,"error":"Không thể lưu cấu hình máy chủ."})),
        )
            .into_response();
    }
    *cfg = new_cfg.clone();
    drop(cfg);
    let audit_recorded = admin::audit(
        &state,
        "config.update",
        "server",
        "",
        json!({"before":previous,"after":new_cfg}),
    );
    Json(json!({ "ok": true, "config": new_cfg,"auditRecorded":audit_recorded })).into_response()
}

async fn api_db_status(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    if let Some(pool) = &state.db_pool {
        Json(database::get_db_stats(pool).await)
    } else {
        Json(json!({ "ok": false, "error": "PostgreSQL pool not connected" }))
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Reject malformed connection ceilings before opening storage or sockets.
    let ws_admission = ws_admission::Admission::from_environment()?;
    let app_env = std::env::var("APP_ENV").ok();
    let database_url = std::env::var("DATABASE_URL")
        .context("DATABASE_URL is required; file-backed runtime storage is disabled")?;
    anyhow::ensure!(
        !database_url.trim().is_empty(),
        "DATABASE_URL is set but empty"
    );
    let admin_token = std::env::var("ADMIN_TOKEN").ok();
    let cors_allowed_origins = std::env::var("CORS_ALLOWED_ORIGINS").ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    deployment::validate(
        app_env.as_deref(),
        Some(database_url.as_str()),
        admin_token.as_deref(),
        cors_allowed_origins.as_deref(),
    )?;

    let base_dir = std::env::var_os("GAME_BASE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let db_pool = database::connect_postgres_pool(&database_url)
        .await
        .context("DATABASE_URL was set but PostgreSQL could not be connected")?;
    tracing::info!("Connected to PostgreSQL database");

    let postgres_storage = postgres_storage::PostgresStorage::start(&db_pool)
        .context("Could not acquire PostgreSQL writer authority")?;
    let runtime_documents = database::load_runtime_documents(&db_pool).await?;
    let missing_documents: Vec<_> = [
        "server_config",
        "giftcodes",
        "admin_state",
        "tournaments",
        "ladder",
        "territory",
    ]
    .into_iter()
    .filter(|key| !runtime_documents.contains_key(*key))
    .collect();
    let state = AppState::new_with_runtime_documents_and_storage(
        base_dir,
        Some(db_pool.clone()),
        runtime_documents,
        Some(postgres_storage),
    )?;
    for key in missing_documents {
        let value = state.runtime_document(key).with_context(|| {
            format!("No default available for PostgreSQL runtime document {key}")
        })?;
        state.save_runtime_document(key, &value)?;
    }
    database::load_all_from_postgres(&state, &db_pool).await?;
    // Also sync any existing in-memory accounts into PostgreSQL
    state.try_save_accounts()?;
    state.try_save_sects()?;

    let port = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(state.config.read().await.server.port);

    // Room ticks and checkpoints each own their lifetime. A slow room/save
    // cannot serially stall unrelated rooms or accumulate another save job.
    let world_task = tokio::spawn(systems::combat::run_world(state.clone()));
    let checkpoint_task = tokio::spawn(periodic_checkpoints(state.clone()));

    let cors = deployment::cors_layer(app_env.as_deref(), cors_allowed_origins.as_deref())?;

    let serve_dir = ServeDir::new(&state.web_dir)
        .append_index_html_on_directories(true)
        .precompressed_br()
        .precompressed_gzip();

    let app = Router::new()
        .route("/", get(root_or_ws_handler))
        .route("/ws", get(ws_handler))
        .route("/admin", get(admin::page))
        .route("/admin/", get(admin::page))
        .route("/health", get(health_handler))
        .route("/ready", get(readiness_handler))
        .route("/api/db/status", get(api_db_status))
        // Supabase Auth & REST compatibility endpoints
        .route("/auth/v1/signup", post(supabase_signup))
        .route("/auth/v1/token", post(supabase_token))
        .route("/auth/v1/user", get(supabase_user))
        .route(
            "/rest/v1/characters",
            get(rest_get_characters).post(rest_post_characters),
        )
        // Game account & moderation endpoints
        .route("/api/account/captcha", post(api_account_captcha))
        .route("/api/account/dang-ky", post(api_account_dang_ky))
        .route(
            "/api/account/tim-dang-nhap",
            post(api_account_tim_dang_nhap),
        )
        .route(
            "/api/account/quen-mat-khau",
            post(api_account_quen_mat_khau),
        )
        .route("/api/account/dat-mat-khau", post(api_account_dat_mat_khau))
        .route(
            "/api/account/lien-ket-email",
            post(api_account_lien_ket_email),
        )
        .route(
            "/api/account/lien-ket-email/xac-nhan",
            post(api_account_lien_ket_xac_nhan),
        )
        .route(
            "/api/account/lien-ket-email/gui-lai",
            post(api_account_lien_ket_gui_lai),
        )
        .route("/api/account/delete", delete(api_account_delete))
        .route("/api/moderation/report", post(admin::submit_report))
        .merge(admin::router())
        .route(
            "/api/admin/server-config",
            get(api_get_server_config).post(api_update_server_config),
        )
        .fallback_service(serve_dir)
        .layer(axum::middleware::from_fn(http_security::protect_api))
        .layer(cors)
        .layer(Extension(ws_admission))
        .with_state(state.clone());

    let bind_ip = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1".into())
        .parse::<std::net::IpAddr>()?;
    let addr = SocketAddr::from((bind_ip, port));
    tracing::info!(
        "Tu Tiên Pixel Rust Server listening on http://127.0.0.1:{}/?choi",
        port
    );
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let served = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal(state.clone()))
    .await;
    state.begin_shutdown();
    // Join in-flight staged commits instead of aborting their publication.
    let world = world_task.await;
    let periodic_checkpoint = checkpoint_task.await;
    let sessions = tokio::time::timeout(Duration::from_secs(10), state.wait_for_sessions()).await;
    if writer_authority_lost(&state) {
        sessions
            .context("WebSocket sessions did not finish cleanup after writer authority loss")?;
        anyhow::bail!("PostgreSQL writer authority was lost; restart with freshly loaded state");
    }
    let checkpoint = state.checkpoint().await;
    let persisted = tokio::time::timeout(Duration::from_secs(15), state.flush_persistence()).await;
    checkpoint.context("Final game checkpoint failed")?;
    world.context("World task did not finish orderly shutdown")?;
    periodic_checkpoint.context("Periodic checkpoint task did not finish orderly shutdown")?;
    sessions.context("WebSocket sessions did not finish cleanup before shutdown")?;
    persisted.context("Timed out waiting for final PostgreSQL save")??;
    served.context("Game HTTP/WebSocket server failed")?;
    Ok(())
}

async fn periodic_checkpoints(state: Arc<AppState>) {
    let period = Duration::from_secs(15);
    let mut interval = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut shutdown = state.shutdown_receiver();
    loop {
        if *shutdown.borrow() || writer_authority_lost(&state) {
            return;
        }
        tokio::select! {
            biased;
            _ = shutdown.changed() => return,
            _ = interval.tick() => {}
        }
        if *shutdown.borrow() || writer_authority_lost(&state) {
            return;
        }
        if let Err(error) = state.checkpoint().await {
            tracing::error!(%error, "Periodic game checkpoint failed");
        }
    }
}

fn writer_authority_lost(state: &AppState) -> bool {
    state
        .postgres_storage
        .as_ref()
        .is_some_and(|storage| storage.authority_lost())
}

async fn internal_shutdown(state: Arc<AppState>) {
    let mut shutdown = state.shutdown_receiver();
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    loop {
        if *shutdown.borrow() {
            return;
        }
        if writer_authority_lost(&state) {
            tracing::error!("PostgreSQL writer authority was lost; stopping the server");
            return;
        }
        tokio::select! {
            _ = interval.tick() => {}
            _ = shutdown.changed() => {}
        }
    }
}

async fn shutdown_signal(state: Arc<AppState>) {
    let operating_system_signal = async {
        #[cfg(unix)]
        {
            let mut terminate =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    .expect("SIGTERM handler");
            tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = terminate.recv() => {} }
        }
        #[cfg(not(unix))]
        {
            let _ = tokio::signal::ctrl_c().await;
        }
    };
    tokio::select! {
        _ = operating_system_signal => {}
        _ = internal_shutdown(state.clone()) => {}
    }
    state.begin_shutdown();
}

#[cfg(test)]
#[path = "account_persistence_tests.rs"]
mod account_persistence_tests;

#[cfg(test)]
mod http_tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::Request,
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn readiness_is_not_ready_when_postgres_is_not_configured() {
        let response = readiness_handler(State(state::test_support::state())).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn readiness_rejects_a_server_that_has_begun_shutdown() {
        let state = state::test_support::state();
        state.begin_shutdown();
        let response = readiness_handler(State(state)).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let value: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["storage"], "shutting_down");
    }

    #[tokio::test]
    async fn internal_shutdown_observes_existing_and_new_shutdown_requests() {
        let state = state::test_support::state();
        let pending = tokio::spawn(internal_shutdown(state.clone()));
        tokio::task::yield_now().await;
        assert!(!pending.is_finished());
        state.begin_shutdown();
        tokio::time::timeout(Duration::from_secs(1), pending)
            .await
            .unwrap()
            .unwrap();
        tokio::time::timeout(Duration::from_secs(1), internal_shutdown(state))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn periodic_checkpoints_observes_existing_and_new_shutdown_requests() {
        let state = state::test_support::state();
        let pending = tokio::spawn(periodic_checkpoints(state.clone()));
        tokio::task::yield_now().await;
        assert!(!pending.is_finished());
        state.begin_shutdown();
        tokio::time::timeout(Duration::from_secs(1), pending)
            .await
            .unwrap()
            .unwrap();
        tokio::time::timeout(Duration::from_secs(1), periodic_checkpoints(state))
            .await
            .unwrap();
    }

    async fn register(state: &Arc<AppState>, name: &str) -> (String, String) {
        let response = supabase_signup(
            State(state.clone()),
            Json(json!({"email":format!("{name}@players.test"),"password":"test-password"})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let value: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        (
            value["user"]["id"].as_str().unwrap().into(),
            value["access_token"].as_str().unwrap().into(),
        )
    }

    fn headers(token: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            format!("Bearer {token}").parse().unwrap(),
        );
        headers
    }

    #[tokio::test]
    async fn character_rest_cannot_read_others_or_write_save() {
        let state = state::test_support::state();
        let (uid, token) = register(&state, "alice").await;
        let before = state.accounts.get(&uid).unwrap().save.clone();
        let response = rest_post_characters(
            headers(&token),
            State(state.clone()),
            Json(json!({"user_id":uid,"save":{"stones":999999999}})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert_eq!(state.accounts.get(&uid).unwrap().save, before);
        let params = HashMap::from([("user_id".into(), "eq.someone-else".into())]);
        assert_eq!(
            rest_get_characters(headers(&token), Query(params.clone()), State(state.clone()))
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            rest_get_characters(HeaderMap::new(), Query(params), State(state.clone()))
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn reset_without_email_proof_cannot_change_password() {
        let state = state::test_support::state();
        let (uid, _) = register(&state, "alice").await;
        let before = state.accounts.get(&uid).unwrap().password_hash.clone();
        let response = api_account_dat_mat_khau(
            State(state.clone()),
            Json(json!({"ten":"alice","matKhau":"attacker-password","code":"123456"})),
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(state.accounts.get(&uid).unwrap().password_hash, before);
    }

    #[tokio::test]
    async fn login_rotates_token_and_rejects_legacy_guest_bypass() {
        let state = state::test_support::state();
        let (uid, old_token) = register(&state, "alice").await;
        assert!(state
            .accounts
            .get(&uid)
            .unwrap()
            .password_hash
            .starts_with("$argon2id$"));
        let body = json!({"email":"alice@players.test","password":"test-password"});
        assert_eq!(
            supabase_token(State(state.clone()), Json(body.clone()))
                .await
                .status(),
            StatusCode::OK
        );
        assert!(!state.token_index.contains_key(&old_token));
        state.accounts.get_mut(&uid).unwrap().password_hash = "guest".into();
        assert_eq!(
            supabase_token(State(state.clone()), Json(body))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn concurrent_registration_keeps_one_username() {
        let state = state::test_support::state();
        let body = json!({"email":"same@players.test","password":"test-password"});
        let (a, b) = tokio::join!(
            supabase_signup(State(state.clone()), Json(body.clone())),
            supabase_signup(State(state.clone()), Json(body))
        );
        assert_ne!(a.status() == StatusCode::OK, b.status() == StatusCode::OK);
        assert_eq!(state.accounts.len(), 1);
        assert_eq!(state.username_index.len(), 1);
    }

    #[tokio::test]
    async fn admin_paths_are_guarded_before_handlers() {
        let state = state::test_support::state();
        let app = Router::new()
            .route(
                "/api/admin/server-config",
                get(api_get_server_config).post(api_update_server_config),
            )
            .route("/api/db/status", get(api_db_status))
            .layer(axum::middleware::from_fn(http_security::protect_api))
            .with_state(state);
        for path in ["/api/admin/server-config", "/api/db/status"] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(path)
                        .header("Authorization", "Bearer tok_player")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
    }
}
