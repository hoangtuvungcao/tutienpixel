//! Email proof and account removal use the same durable boundary as gameplay.
use crate::{
    account_commit_error,
    password::{hash_password, valid_password, verify_password},
    request_user,
    state::{AccountCommitError, AccountRecord, AppState},
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::Arc;

#[derive(Clone, Serialize, Deserialize)]
struct Challenge {
    purpose: String,
    email: String,
    salt: String,
    digest: String,
    expires: i64,
    sent: i64,
    attempts: u8,
    password_hash: Option<String>,
}

fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({"ok":false,"error":message}))).into_response()
}
fn email(value: &Value) -> Option<String> {
    let address = value["email"].as_str()?.trim().to_lowercase();
    let (local, domain) = address.split_once('@')?;
    (!local.is_empty()
        && !domain.starts_with('.')
        && domain.contains('.')
        && !domain.ends_with('.')
        && address.len() <= 254
        && !address.chars().any(|c| c.is_whitespace() || c.is_control())
        && !domain.contains('@')
        && domain != "players.phamnhan.game")
        .then_some(address)
}
fn digest(salt: &str, code: &str) -> String {
    hex::encode(Sha256::digest(format!("{salt}:{code}").as_bytes()))
}
fn challenge(account: &AccountRecord) -> Option<Challenge> {
    serde_json::from_str(account.recovery_code.as_deref()?).ok()
}
fn proof(challenge: &Challenge, code: &str, now: i64) -> bool {
    let provided = digest(&challenge.salt, code);
    challenge.expires > now
        && challenge.attempts < 5
        && code.len() == 6
        && provided
            .bytes()
            .zip(challenge.digest.bytes())
            .fold(0u8, |v, (a, b)| v | (a ^ b))
            == 0
}

/// HTTP mail providers (including Resend) receive requests only after a user
/// invokes an account flow. Development outbox is local and never public.
async fn deliver(state: &AppState, address: &str, code: &str, purpose: &str) -> anyhow::Result<()> {
    let message = json!({"from":std::env::var("ACCOUNT_MAIL_FROM").unwrap_or_else(|_|"Tu Tien Pixel <noreply@localhost>".into()),
        "to":[address],"subject":"Mã xác minh Tu Tiên Pixel",
        "text":format!("Mã xác minh {purpose}: {code}. Mã hết hạn sau 10 phút. Nếu không yêu cầu, hãy bỏ qua thư này.")});
    let provider = if cfg!(test) {
        None
    } else {
        std::env::var("ACCOUNT_MAIL_URL").ok()
    };
    if let Some(url) = provider {
        let parsed = reqwest::Url::parse(&url)?;
        anyhow::ensure!(
            parsed.scheme() == "https"
                || parsed
                    .host_str()
                    .is_some_and(|h| h == "127.0.0.1" || h == "localhost"),
            "Mail provider requires HTTPS"
        );
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()?;
        let mut request = client.post(parsed).json(&message);
        if let Ok(key) = std::env::var("ACCOUNT_MAIL_KEY") {
            request = request.bearer_auth(key);
        }
        request.send().await?.error_for_status()?;
    } else {
        let outbox = state.data_dir.join("mail-outbox");
        std::fs::create_dir_all(&outbox)?;
        let path = outbox.join(format!("{}.json", uuid::Uuid::new_v4()));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        use std::io::Write;
        let mut file = options.open(path)?;
        file.write_all(serde_json::to_string_pretty(&message)?.as_bytes())?;
        file.sync_all()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;

    fn headers(token: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("authorization", format!("Bearer {token}").parse().unwrap());
        h
    }
    fn code(state: &AppState, purpose: &str) -> String {
        std::fs::read_dir(state.data_dir.join("mail-outbox"))
            .unwrap()
            .filter_map(|entry| {
                let value: Value =
                    serde_json::from_slice(&std::fs::read(entry.unwrap().path()).unwrap()).unwrap();
                let text = value["text"].as_str()?;
                text.contains(&format!("{purpose}:"))
                    .then(|| text.split(": ").nth(1).unwrap()[..6].to_owned())
            })
            .last()
            .unwrap()
    }
    async fn register(state: &Arc<AppState>, name: &str) -> (String, String) {
        let response = crate::supabase_signup(
            State(state.clone()),
            Json(
                json!({"email":format!("{name}@players.phamnhan.game"),"password":"old-password"}),
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1_000_000).await.unwrap())
                .unwrap();
        (
            body["user"]["id"].as_str().unwrap().into(),
            body["access_token"].as_str().unwrap().into(),
        )
    }

    #[tokio::test]
    async fn email_proof_reset_and_deletion_are_durable_and_revoke_old_credentials() {
        let state = crate::state::test_support::state();
        let (uid, token) = register(&state, "emailowner").await;
        let response = link(
            headers(&token),
            State(state.clone()),
            Json(json!({"email":"owner@example.test","matKhau":"old-password"})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(!state.accounts.get(&uid).unwrap().linked_email_verified);
        assert!(
            !std::fs::read_to_string(state.data_dir.join("accounts.json"))
                .unwrap()
                .contains(&code(&state, "link"))
        );
        assert_eq!(
            verify_link(
                headers(&token),
                State(state.clone()),
                Json(json!({"ma":code(&state,"link")}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert!(state.accounts.get(&uid).unwrap().linked_email_verified);
        assert_eq!(
            forgot(State(state.clone()), Json(json!({"ten":"emailowner"})))
                .await
                .status(),
            StatusCode::OK
        );
        let reset_code = code(&state, "reset");
        assert_eq!(
            reset(
                State(state.clone()),
                Json(json!({"ten":"emailowner","ma":"wrong","matKhau":"new-password"}))
            )
            .await
            .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            reset(
                State(state.clone()),
                Json(json!({"ten":"emailowner","ma":reset_code,"matKhau":"new-password"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert!(!state.token_index.contains_key(&token));
        assert_eq!(
            reset(
                State(state.clone()),
                Json(json!({"ten":"emailowner","ma":reset_code,"matKhau":"third-password"}))
            )
            .await
            .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            crate::supabase_token(
                State(state.clone()),
                Json(json!({"email":"owner@example.test","password":"old-password"}))
            )
            .await
            .status(),
            StatusCode::BAD_REQUEST
        );
        let login = crate::supabase_token(
            State(state.clone()),
            Json(json!({"email":"owner@example.test","password":"new-password"})),
        )
        .await;
        assert_eq!(login.status(), StatusCode::OK);
        let body: Value =
            serde_json::from_slice(&to_bytes(login.into_body(), 1_000_000).await.unwrap()).unwrap();
        let token = body["access_token"].as_str().unwrap();
        assert_eq!(
            delete(
                headers(token),
                State(state.clone()),
                Json(json!({"matKhau":"wrong"}))
            )
            .await
            .status(),
            StatusCode::FORBIDDEN
        );
        assert!(state.accounts.contains_key(&uid));
        assert_eq!(
            delete(
                headers(token),
                State(state.clone()),
                Json(json!({"matKhau":"new-password"}))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert!(!state.accounts.contains_key(&uid));
        assert!(!state.username_index.contains_key("emailowner"));
        let saved: Vec<AccountRecord> =
            serde_json::from_slice(&std::fs::read(state.data_dir.join("accounts.json")).unwrap())
                .unwrap();
        assert!(saved.is_empty());
    }

    #[test]
    fn verification_expires_limits_attempts_and_requires_six_digits() {
        let c = Challenge {
            purpose: "link".into(),
            email: "a@example.test".into(),
            salt: "salt".into(),
            digest: digest("salt", "012345"),
            expires: 1_000,
            sent: 0,
            attempts: 0,
            password_hash: None,
        };
        assert!(proof(&c, "012345", 999));
        assert!(!proof(&c, "012345", 1_000));
        assert!(!proof(&c, "12345", 0));
        let mut exhausted = c;
        exhausted.attempts = 5;
        assert!(!proof(&exhausted, "012345", 0));
    }
}

async fn issue(
    state: &AppState,
    account: AccountRecord,
    address: String,
    purpose: &str,
    password_hash: Option<String>,
) -> Response {
    let now = AppState::now_ms();
    if challenge(&account).is_some_and(|c| now - c.sent < 60_000) {
        return error(
            StatusCode::TOO_MANY_REQUESTS,
            "Vui lòng đợi 60 giây trước khi gửi lại mã.",
        );
    }
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    let salt = uuid::Uuid::new_v4().to_string();
    let candidate = Challenge {
        purpose: purpose.into(),
        email: address.clone(),
        digest: digest(&salt, &code),
        salt,
        expires: now + 600_000,
        sent: now,
        attempts: 0,
        password_hash,
    };
    let serialized = serde_json::to_string(&candidate).unwrap();
    if let Err(failure) = state.update_account_durable(&account.user_id, |current| {
        if current.token != account.token
            || current.password_hash != account.password_hash
            || challenge(current).is_some_and(|c| now - c.sent < 60_000)
        {
            return Err(AccountCommitError::Stale);
        }
        current.recovery_code = Some(serialized);
        Ok(())
    }) {
        return account_commit_error(failure);
    }
    if let Err(failure) = deliver(state, &address, &code, purpose).await {
        tracing::error!(%failure,"Account verification delivery failed");
        return error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Chưa gửi được thư xác minh. Vui lòng thử lại sau.",
        );
    }
    Json(json!({"ok":true,"expiresIn":600,"retryAfter":60})).into_response()
}

pub async fn find_login(State(_state): State<Arc<AppState>>, Json(_body): Json<Value>) -> Response {
    // Login resolves verified email directly; never publish another user's login.
    Json(json!({"ok":true})).into_response()
}

pub async fn forgot(State(state): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    let login = body["ten"].as_str().unwrap_or("").trim().to_lowercase();
    let account = state
        .accounts
        .iter()
        .find(|a| {
            a.username == login
                || (a.linked_email_verified && a.linked_email.as_deref() == Some(login.as_str()))
        })
        .map(|a| a.value().clone());
    if let Some(account) = account.filter(|a| a.linked_email_verified) {
        if let Some(address) = account.linked_email.clone() {
            let _ = issue(&state, account, address, "reset", None).await;
        }
    }
    Json(json!({"ok":true,"message":"Nếu tài khoản đã liên kết email, mã xác minh đã được gửi."}))
        .into_response()
}

pub async fn reset(State(state): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    let login = body["ten"].as_str().unwrap_or("").trim().to_lowercase();
    let code = body["ma"]
        .as_str()
        .or_else(|| body["code"].as_str())
        .unwrap_or("");
    let password = body["matKhau"].as_str().unwrap_or("");
    if !valid_password(password) {
        return error(StatusCode::BAD_REQUEST, "Mật khẩu mới phải từ 6 ký tự.");
    }
    let account = state
        .accounts
        .iter()
        .find(|a| {
            a.username == login
                || (a.linked_email_verified && a.linked_email.as_deref() == Some(login.as_str()))
        })
        .map(|a| a.value().clone());
    let Some(account) = account else {
        return error(
            StatusCode::BAD_REQUEST,
            "Mã xác minh không đúng hoặc đã hết hạn.",
        );
    };
    let new_hash = match hash_password(password).await {
        Ok(h) => h,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let now = AppState::now_ms();
    let result = state.update_account_durable(&account.user_id, |current| {
        let Some(mut pending) = challenge(current).filter(|c| c.purpose == "reset") else {
            return Ok(false);
        };
        if !proof(&pending, code, now) {
            pending.attempts = pending.attempts.saturating_add(1);
            current.recovery_code = Some(serde_json::to_string(&pending).unwrap());
            return Ok(false);
        }
        current.password_hash = new_hash;
        current.recovery_code = None;
        current.token = format!("tok_{}", uuid::Uuid::new_v4().simple());
        Ok(true)
    });
    match result {
        Ok(true) => Json(json!({"ok":true})).into_response(),
        Ok(false) => error(
            StatusCode::BAD_REQUEST,
            "Mã xác minh không đúng hoặc đã hết hạn.",
        ),
        Err(e) => account_commit_error(e),
    }
}

pub async fn link(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    let Some(uid) = request_user(&headers, &state) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let account = state.accounts.get(&uid).unwrap().value().clone();
    let Some(address) = email(&body) else {
        return error(
            StatusCode::BAD_REQUEST,
            "Hãy nhập địa chỉ email thật hợp lệ.",
        );
    };
    if state.accounts.iter().any(|a| {
        a.user_id != uid
            && a.linked_email_verified
            && a.linked_email.as_deref() == Some(address.as_str())
    }) {
        return error(
            StatusCode::CONFLICT,
            "Email đã được liên kết với tài khoản khác.",
        );
    }
    let authorized = if account.guest {
        body["daoHieu"]
            .as_str()
            .is_some_and(|name| account.appearance["name"].as_str() == Some(name))
    } else {
        false
    } || verify_password(
        body["matKhau"].as_str().unwrap_or(""),
        &account.password_hash,
    )
    .await;
    if !authorized {
        return (StatusCode::FORBIDDEN,Json(json!({"ok":false,"can":if account.guest{"daoHieu"}else{"matKhau"},"error":"Cần xác nhận tài khoản hiện tại."}))).into_response();
    }
    let password = body["matKhauMoi"].as_str().unwrap_or("");
    if (account.guest || !password.is_empty()) && !valid_password(password) {
        return error(StatusCode::BAD_REQUEST, "Mật khẩu mới phải từ 6 ký tự.");
    }
    let new_hash = if password.is_empty() {
        None
    } else {
        match hash_password(password).await {
            Ok(hash) => Some(hash),
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    };
    issue(&state, account, address, "link", new_hash).await
}

pub async fn verify_link(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    let Some(uid) = request_user(&headers, &state) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let code = body["ma"].as_str().unwrap_or("");
    let result = state.update_account_durable(&uid, |current| {
        let Some(mut pending) = challenge(current).filter(|c| c.purpose == "link") else {
            return Ok(false);
        };
        if !proof(&pending, code, AppState::now_ms()) {
            pending.attempts = pending.attempts.saturating_add(1);
            current.recovery_code = Some(serde_json::to_string(&pending).unwrap());
            return Ok(false);
        }
        current.linked_email = Some(pending.email.clone());
        current.email = pending.email;
        current.linked_email_verified = true;
        current.guest = false;
        current.recovery_code = None;
        if let Some(hash) = pending.password_hash {
            current.password_hash = hash;
        }
        Ok(true)
    });
    match result {
        Ok(true) => Json(json!({"ok":true})).into_response(),
        Ok(false) => error(
            StatusCode::BAD_REQUEST,
            "Mã xác minh không đúng hoặc đã hết hạn.",
        ),
        Err(e) => account_commit_error(e),
    }
}

pub async fn resend(headers: HeaderMap, State(state): State<Arc<AppState>>) -> Response {
    let Some(uid) = request_user(&headers, &state) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let account = state.accounts.get(&uid).unwrap().value().clone();
    let Some(pending) = challenge(&account).filter(|c| c.purpose == "link") else {
        return error(StatusCode::BAD_REQUEST, "Chưa có email chờ xác minh.");
    };
    issue(
        &state,
        account,
        pending.email,
        "link",
        pending.password_hash,
    )
    .await
}

pub async fn delete(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> Response {
    let Some(uid) = request_user(&headers, &state) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let account = state.accounts.get(&uid).unwrap().value().clone();
    let verified = if account.guest {
        body["daoHieu"].as_str().is_some_and(|name| {
            account.appearance["name"]
                .as_str()
                .unwrap_or(&account.username)
                == name
        })
    } else {
        verify_password(
            body["matKhau"].as_str().unwrap_or(""),
            &account.password_hash,
        )
        .await
    };
    if !verified {
        return (StatusCode::FORBIDDEN,Json(json!({"ok":false,"can":if account.guest{"daoHieu"}else{"matKhau"},"error":"Xác nhận tài khoản không đúng."}))).into_response();
    }
    if state
        .sects
        .iter()
        .any(|s| s.chu_id == uid && s.thanh_vien.len() > 1)
    {
        return error(
            StatusCode::CONFLICT,
            "Hãy chuyển chức Tông Chủ hoặc giải tán tông môn trước khi xóa tài khoản.",
        );
    }
    if state.market.iter().any(|lot| {
        lot.auction
            .as_ref()
            .is_some_and(|a| a.to_string().contains(&uid))
    }) {
        return error(
            StatusCode::CONFLICT,
            "Hãy nhận hoặc chờ kết thúc các phiên đấu giá trước khi xóa tài khoản.",
        );
    }
    let _market = state.market_lock.lock().await;
    let location = state
        .online_users
        .get(&uid)
        .map(|loc| (loc.0.clone(), loc.1));
    let room = location.as_ref().and_then(|(map, khu)| {
        state
            .rooms
            .get(&format!("{map}:{khu}"))
            .map(|r| r.value().clone())
    });
    let mut locked = if let Some(room) = &room {
        Some(room.write().await)
    } else {
        None
    };
    match state.delete_account_durable(&uid, &account.token) {
        Ok(()) => {
            if let Some(room) = locked.as_mut() {
                if let Some(player) = room.players.remove(&uid) {
                    let _ = player.tx.send(
                        json!({"op":"err","code":"account_deleted","msg":"Tài khoản đã được xóa."})
                            .to_string(),
                    );
                }
            }
            state.online_users.remove(&uid);
            state.active_sessions.remove(&uid);
            state.admin_warps.remove(&uid);
            Json(json!({"ok":true})).into_response()
        }
        Err(e) => account_commit_error(e),
    }
}
