use super::*;
use axum::body::to_bytes;

async fn response_json(response: Response) -> Value {
    serde_json::from_slice(&to_bytes(response.into_body(), 1024 * 1024).await.unwrap()).unwrap()
}

#[tokio::test]
async fn signup_storage_failure_never_publishes_an_account_or_reserves_its_name() {
    for native in [false, true] {
        let state = state::test_support::state();
        let path = state.data_dir.join("accounts.json");
        std::fs::create_dir(&path).unwrap();
        let response = if native {
            api_account_dang_ky(
                State(state.clone()),
                Json(json!({"ten":"retryuser","matKhau":"valid-password"})),
            )
            .await
        } else {
            supabase_signup(
                State(state.clone()),
                Json(json!({"email":"retryuser@players.test","password":"valid-password"})),
            )
            .await
        };
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = response_json(response).await;
        assert_eq!(body["code"], "persistence_unavailable");
        assert!(!body
            .to_string()
            .contains(&state.data_dir.display().to_string()));
        assert!(body.get("access_token").is_none());
        assert!(state.accounts.is_empty());
        assert!(state.username_index.is_empty());
        assert!(state.token_index.is_empty());
        std::fs::remove_dir(&path).unwrap();
        let response = if native {
            api_account_dang_ky(
                State(state.clone()),
                Json(json!({"ten":"retryuser","matKhau":"valid-password"})),
            )
            .await
        } else {
            supabase_signup(
                State(state.clone()),
                Json(json!({"email":"retryuser@players.test","password":"valid-password"})),
            )
            .await
        };
        assert_eq!(response.status(), StatusCode::OK);
        let saved: Vec<AccountRecord> =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].username, "retryuser");
        assert_eq!(state.username_index.len(), 1);
        assert_eq!(state.token_index.len(), 1);
    }
}

#[tokio::test]
async fn failed_login_preserves_the_previous_session_and_retry_commits_the_rotation() {
    let state = state::test_support::state();
    let signup = supabase_signup(
        State(state.clone()),
        Json(json!({"email":"loginuser@players.test","password":"valid-password"})),
    )
    .await;
    assert_eq!(signup.status(), StatusCode::OK);
    let body = response_json(signup).await;
    let uid = body["user"]["id"].as_str().unwrap();
    let old_token = body["access_token"].as_str().unwrap();
    // A legacy hash must also remain unchanged when its upgrade cannot commit.
    use sha2::{Digest, Sha256};
    let legacy = hex::encode(Sha256::digest(b"valid-password"));
    state.accounts.get_mut(uid).unwrap().password_hash = legacy.clone();
    state.try_save_accounts().unwrap();
    let path = state.data_dir.join("accounts.json");
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let credentials = json!({"email":"loginuser@players.test","password":"valid-password"});
    let response = supabase_token(State(state.clone()), Json(credentials.clone())).await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(response_json(response).await.get("access_token").is_none());
    assert_eq!(state.accounts.get(uid).unwrap().token, old_token);
    assert_eq!(state.accounts.get(uid).unwrap().password_hash, legacy);
    assert_eq!(state.token_index.get(old_token).unwrap().value(), uid);
    assert_eq!(state.token_index.len(), 1);
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, original).unwrap();
    let response = supabase_token(State(state.clone()), Json(credentials)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let rotated = response_json(response).await;
    let new_token = rotated["access_token"].as_str().unwrap();
    assert_ne!(new_token, old_token);
    assert!(!state.token_index.contains_key(old_token));
    let saved: Vec<AccountRecord> =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved[0].token, new_token);
    assert!(saved[0].password_hash.starts_with("$argon2id$"));
    assert!(verify_password("valid-password", &saved[0].password_hash).await);
}
