use axum::{
    extract::Request,
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;

static AUTH_REQUESTS: Semaphore = Semaphore::const_new(4);

pub fn admin_authorized(headers: &HeaderMap, expected: Option<&str>) -> bool {
    let Some(expected) = expected.filter(|s| s.len() >= 32) else {
        return false;
    };
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|s| s.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    let provided = headers
        .get("x-admin-auth")
        .and_then(|s| s.to_str().ok())
        .or(bearer);
    provided
        .map(|provided| {
            let a = Sha256::digest(expected.as_bytes());
            let b = Sha256::digest(provided.as_bytes());
            a.iter()
                .zip(b.iter())
                .fold(0u8, |diff, (a, b)| diff | (a ^ b))
                == 0
        })
        .unwrap_or(false)
}

pub async fn protect_api(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if path == "/api/admin" || path.starts_with("/api/admin/") || path == "/api/db/status" {
        let expected = std::env::var("ADMIN_TOKEN").ok();
        if !admin_authorized(request.headers(), expected.as_deref()) {
            return (StatusCode::UNAUTHORIZED, Json(json!({"ok": false, "error": "Yêu cầu khóa quản trị ADMIN_TOKEN hợp lệ (ít nhất 32 ký tự)."}))).into_response();
        }
    }
    let is_auth = path.starts_with("/auth/") || path.starts_with("/api/account/");
    let _permit = if is_auth {
        match AUTH_REQUESTS.try_acquire() {
            Ok(permit) => Some(permit),
            Err(_) => {
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(json!({"error": "Vui lòng thử lại sau."})),
                )
                    .into_response()
            }
        }
    } else {
        None
    };
    let private =
        path.starts_with("/api/") || path.starts_with("/auth/") || path.starts_with("/rest/");
    let mut response = next.run(request).await;
    if private {
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    }
    response
        .headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admin_is_opt_in_and_never_a_player_session() {
        let key = "test-admin-key-with-at-least-32-bytes";
        let mut headers = HeaderMap::new();
        assert!(!admin_authorized(&headers, None));
        assert!(!admin_authorized(&headers, Some(key)));
        headers.insert(header::AUTHORIZATION, "Bearer tok_player".parse().unwrap());
        assert!(!admin_authorized(&headers, Some(key)));
        headers.insert("x-admin-auth", key.parse().unwrap());
        assert!(admin_authorized(&headers, Some(key)));
        assert!(!admin_authorized(&headers, Some("short")));
    }
}
