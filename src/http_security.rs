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

/// Only generated content-addressed URLs may be kept across deployments.
/// Stable entrypoints must revalidate so a release never pins an old module graph.
fn static_cache_control(path: &str) -> Option<&'static str> {
    let generated = ["/app/chunks/", "/app/media/", "/app/workers/", "/js/"]
        .iter()
        .any(|prefix| path.starts_with(prefix));
    let hashed = path
        .rsplit('/')
        .next()
        .and_then(|name| name.rsplit_once('.'))
        .and_then(|(stem, _)| stem.rsplit_once('-'))
        .is_some_and(|(_, hash)| {
            (8..=32).contains(&hash.len()) && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        });
    if generated && hashed {
        Some("public, max-age=31536000, immutable")
    } else if matches!(path, "/" | "/admin" | "/admin/")
        || [".html", ".js", ".mjs", ".css", ".webmanifest"]
            .iter()
            .any(|extension| path.ends_with(extension))
    {
        Some("no-cache")
    } else if path == "/frontend-release.json" {
        Some("no-store")
    } else {
        None
    }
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
    let static_cache = static_cache_control(path);
    let mut response = next.run(request).await;
    if private {
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    } else if response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED {
        if let Some(policy) = static_cache {
            let headers = response.headers_mut();
            headers.insert(header::CACHE_CONTROL, policy.parse().unwrap());
            // ServeDir negotiates precompressed sidecars without adding Vary.
            // Identity responses need the same cache key as their encoded peers.
            let varies_on_encoding = headers
                .get_all(header::VARY)
                .iter()
                .filter_map(|value| value.to_str().ok())
                .flat_map(|value| value.split(','))
                .map(str::trim)
                .any(|value| value == "*" || value.eq_ignore_ascii_case("accept-encoding"));
            if !varies_on_encoding {
                headers.append(header::VARY, "Accept-Encoding".parse().unwrap());
            }
        }
    }
    response
        .headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vary_tokens(headers: &HeaderMap) -> Vec<String> {
        headers
            .get_all(header::VARY)
            .iter()
            .flat_map(|value| value.to_str().unwrap().split(','))
            .map(|value| value.trim().to_ascii_lowercase())
            .collect()
    }

    #[tokio::test]
    async fn static_vary_preserves_existing_lists_and_wildcards_without_duplicates() {
        use axum::{body::Body, Router};
        use tower::ServiceExt;

        for existing in [
            vec![],
            vec!["Origin, Accept-Language"],
            vec!["Origin, aCcEpT-EnCoDiNg"],
            vec!["Origin", "Accept-Encoding, Accept-Language"],
            vec!["*"],
            vec!["Origin, *"],
        ] {
            let mut initial = HeaderMap::new();
            for value in &existing {
                initial.append(header::VARY, value.parse().unwrap());
            }
            let needs_encoding = !vary_tokens(&initial)
                .iter()
                .any(|value| value == "*" || value == "accept-encoding");
            let app = Router::new()
                .fallback(move || {
                    let headers = initial.clone();
                    async move { (headers, "fixture") }
                })
                .layer(axum::middleware::from_fn(protect_api));
            let response = app
                .oneshot(
                    Request::builder()
                        .uri("/js/app.js")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let actual: Vec<_> = response
                .headers()
                .get_all(header::VARY)
                .iter()
                .map(|value| value.to_str().unwrap())
                .collect();
            let mut expected = existing;
            if needs_encoding {
                expected.push("Accept-Encoding");
            }
            assert_eq!(actual, expected);
        }
    }

    struct StaticFixture(std::path::PathBuf);

    impl StaticFixture {
        fn new() -> Self {
            let root =
                std::env::temp_dir().join(format!("pixel-static-vary-{}", uuid::Uuid::new_v4()));
            for path in ["js/app.js", "js/engine-a1234567.js", "styles/delivery.css"] {
                let file = root.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(&file, STATIC_BODY).unwrap();
                std::fs::write(root.join(format!("{path}.br")), BROTLI_BODY).unwrap();
                std::fs::write(root.join(format!("{path}.gz")), GZIP_BODY).unwrap();
            }
            Self(root)
        }

        fn app(&self) -> axum::Router {
            axum::Router::new()
                .route("/api/notices", axum::routing::get(|| async { "private" }))
                .fallback_service(
                    tower_http::services::ServeDir::new(&self.0)
                        .append_index_html_on_directories(true)
                        .precompressed_br()
                        .precompressed_gzip(),
                )
                .layer(axum::middleware::from_fn(protect_api))
                .layer(
                    crate::deployment::cors_layer(
                        Some("production"),
                        Some("https://delivery.example"),
                    )
                    .unwrap(),
                )
        }
    }

    impl Drop for StaticFixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const STATIC_BODY: &[u8] =
        b"/* production delivery fixture with real precompressed sidecars */\n\
/* production delivery fixture with real precompressed sidecars */\n\
/* production delivery fixture with real precompressed sidecars */\n\
/* production delivery fixture with real precompressed sidecars */\n";
    // Valid Brotli/gzip representations of STATIC_BODY, fixed to avoid test-only dependencies.
    const BROTLI_BODY: &[u8] = &[
        27, 11, 1, 56, 44, 18, 236, 88, 39, 160, 198, 173, 195, 71, 168, 244, 86, 121, 49, 131, 83,
        10, 32, 13, 66, 38, 135, 167, 210, 228, 186, 12, 132, 174, 46, 108, 192, 1, 123, 176, 192,
        132, 19, 37, 236, 247, 12, 28, 113, 248, 104, 21, 43, 240, 168, 34, 105, 73, 50, 121, 15,
        130, 89, 190, 103, 47, 35, 2, 62, 64, 12,
    ];
    const GZIP_BODY: &[u8] = &[
        31, 139, 8, 0, 0, 0, 0, 0, 0, 3, 221, 204, 203, 13, 128, 32, 16, 4, 208, 187, 85, 204, 217,
        11, 53, 17, 118, 140, 155, 160, 144, 89, 240, 211, 189, 125, 248, 10, 120, 105, 69, 87,
        179, 89, 134, 183, 19, 198, 234, 23, 245, 98, 243, 103, 76, 17, 183, 143, 29, 98, 174, 232,
        98, 105, 71, 23, 35, 104, 8, 55, 150, 172, 192, 154, 150, 244, 151, 226, 3, 240, 145, 197,
        7, 12, 1, 0, 0,
    ];

    fn assert_static_headers(response: &Response, policy: &str) {
        let tokens = vary_tokens(response.headers());
        for expected in [
            "accept-encoding",
            "origin",
            "access-control-request-method",
            "access-control-request-headers",
        ] {
            assert_eq!(tokens.iter().filter(|value| *value == expected).count(), 1);
        }
        assert_eq!(response.headers()[header::CACHE_CONTROL], policy);
        assert_eq!(
            response.headers()[header::X_CONTENT_TYPE_OPTIONS],
            "nosniff"
        );
        assert_eq!(
            response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            "https://delivery.example"
        );
    }

    #[tokio::test]
    async fn precompressed_static_delivery_keeps_vary_through_production_middleware() {
        use axum::{body::to_bytes, body::Body, http::Method};
        use tower::ServiceExt;

        let fixture = StaticFixture::new();
        let app = fixture.app();
        for (path, policy) in [
            ("/js/app.js", "no-cache"),
            (
                "/js/engine-a1234567.js",
                "public, max-age=31536000, immutable",
            ),
            ("/styles/delivery.css", "no-cache"),
        ] {
            for (encoding, content_encoding, expected) in [
                ("identity", None, STATIC_BODY),
                ("br", Some("br"), BROTLI_BODY),
                ("gzip", Some("gzip"), GZIP_BODY),
            ] {
                let request = |method: Method| {
                    Request::builder()
                        .method(method)
                        .uri(path)
                        .header(header::ACCEPT_ENCODING, encoding)
                        .header(header::ORIGIN, "https://delivery.example")
                };
                let mut last_modified = None;
                for method in [Method::GET, Method::HEAD] {
                    let response = app
                        .clone()
                        .oneshot(request(method.clone()).body(Body::empty()).unwrap())
                        .await
                        .unwrap();
                    assert_eq!(response.status(), StatusCode::OK);
                    assert_static_headers(&response, policy);
                    assert_eq!(
                        response
                            .headers()
                            .get(header::CONTENT_ENCODING)
                            .map(|value| value.to_str().unwrap()),
                        content_encoding
                    );
                    assert_eq!(
                        response.headers()[header::CONTENT_LENGTH],
                        expected.len().to_string()
                    );
                    last_modified = Some(response.headers()[header::LAST_MODIFIED].clone());
                    let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
                    assert_eq!(
                        bytes.as_ref(),
                        if method == Method::HEAD {
                            &[]
                        } else {
                            expected
                        }
                    );
                }
                let response = app
                    .clone()
                    .oneshot(
                        request(Method::GET)
                            .header(header::RANGE, "bytes=0-5")
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
                assert_static_headers(&response, policy);
                assert_eq!(
                    response.headers()[header::CONTENT_RANGE],
                    format!("bytes 0-5/{}", expected.len())
                );
                assert_eq!(
                    to_bytes(response.into_body(), 1024).await.unwrap().as_ref(),
                    &expected[..6]
                );
                let response = app
                    .clone()
                    .oneshot(
                        request(Method::GET)
                            .header(header::IF_MODIFIED_SINCE, last_modified.unwrap())
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
                assert_static_headers(&response, policy);
                assert!(to_bytes(response.into_body(), 1024)
                    .await
                    .unwrap()
                    .is_empty());
            }
        }
        for (path, status, cache) in [
            ("/api/notices", StatusCode::OK, Some("no-store")),
            ("/js/missing-a1234567.js", StatusCode::NOT_FOUND, None),
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), status);
            assert_eq!(
                response
                    .headers()
                    .get(header::CACHE_CONTROL)
                    .map(|value| value.to_str().unwrap()),
                cache
            );
            assert!(!vary_tokens(response.headers())
                .iter()
                .any(|value| value == "accept-encoding"));
        }
    }

    #[test]
    fn immutable_caching_requires_a_generated_hashed_url() {
        for path in [
            "/app/chunks/game-ab12cd34.js",
            "/app/workers/parser-a1234567.js",
            "/app/media/ui-a1234567.css",
            "/js/engine-network-ui-a1234567.js",
        ] {
            assert_eq!(
                static_cache_control(path),
                Some("public, max-age=31536000, immutable"),
                "{path}"
            );
        }
        for path in [
            "/",
            "/admin",
            "/index.html",
            "/app/main.js",
            "/js/app.js",
            "/sw.js",
            "/app/chunks/game-short.js",
            "/app/chunks/game-Ab-cd123.js",
            "/app/chunks/game-Ab12_c34.js",
        ] {
            assert_eq!(static_cache_control(path), Some("no-cache"), "{path}");
        }
        assert_eq!(
            static_cache_control("/frontend-release.json"),
            Some("no-store")
        );
        assert_eq!(static_cache_control("/assets/avatar-a1234567.webp"), None);
        assert_eq!(static_cache_control("/api/notices"), None);
    }

    #[tokio::test]
    async fn cache_headers_preserve_private_routes_and_do_not_cache_missing_chunks() {
        use axum::{body::Body, Router};
        use tower::ServiceExt;
        let app = Router::new()
            .fallback(|| async { "fixture" })
            .layer(axum::middleware::from_fn(protect_api));
        for (path, expected) in [
            ("/api/notices", "no-store"),
            ("/app/main.js", "no-cache"),
            (
                "/js/engine-a1234567.js",
                "public, max-age=31536000, immutable",
            ),
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.headers()[header::CACHE_CONTROL], expected);
        }
        let missing = Router::new()
            .fallback(|| async { StatusCode::NOT_FOUND })
            .layer(axum::middleware::from_fn(protect_api));
        let response = missing
            .oneshot(
                Request::builder()
                    .uri("/js/missing-a1234567.js")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert!(!response.headers().contains_key(header::CACHE_CONTROL));
    }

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
