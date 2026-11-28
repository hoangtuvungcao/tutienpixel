use super::*;
use crate::state::{test_support, AppState};
use axum::{http::StatusCode, routing::get, Extension, Router};
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Error, Message},
    MaybeTlsStream, WebSocketStream,
};

type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

struct Network {
    state: Arc<AppState>,
    pool: Admission,
    url: String,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Network {
    fn drop(&mut self) {
        self.state.begin_shutdown();
        self.task.abort();
    }
}

async fn network(limit: usize) -> Network {
    let state = test_support::state();
    let pool = Admission::new(limit);
    let app = Router::new()
        .route("/", get(crate::root_or_ws_handler))
        .route("/ws", get(crate::ws_handler))
        .route("/health", get(crate::health_handler))
        .layer(Extension(pool.clone()))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    Network {
        state,
        pool,
        url: format!("ws://{address}"),
        task,
    }
}

async fn wait_for_permits(pool: &Admission, expected: usize) {
    tokio::time::timeout(Duration::from_secs(3), async {
        while pool.permits.available_permits() != expected {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the socket must release its admission permit");
}

fn assert_server_full(error: Error) {
    let Error::Http(response) = error else {
        panic!("expected an HTTP admission refusal, got {error}");
    };
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = response.body().as_deref().expect("friendly refusal body");
    let body: Value = serde_json::from_slice(body).unwrap();
    assert_eq!(body["ok"], false);
    assert_eq!(body["code"], "server_full");
    assert!(body["error"].as_str().unwrap().contains("thử lại"));
}

async fn packet(client: &mut Client, operation: &str) -> Value {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if let Message::Text(raw) = client.next().await.unwrap().unwrap() {
                let value: Value = serde_json::from_str(&raw).unwrap();
                if value["op"] == operation {
                    return value;
                }
            }
        }
    })
    .await
    .expect("websocket packet before deadline")
}

#[test]
fn admission_configuration_rejects_invalid_or_out_of_range_values() {
    assert_eq!(parse_limit(None).unwrap(), 512);
    for value in ["1", "50", "512", "10000"] {
        assert_eq!(
            parse_limit(Some(OsStr::new(value))).unwrap(),
            value.parse::<usize>().unwrap()
        );
    }
    for value in [
        "",
        "0",
        "10001",
        "-1",
        "+1",
        "1.0",
        " 20",
        "20 ",
        "unlimited",
        "9999999999999999999999999999999999999999999999",
    ] {
        let error = parse_limit(Some(OsStr::new(value))).unwrap_err();
        assert!(error.to_string().contains("WS_MAX_CONNECTIONS"), "{value}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        assert!(parse_limit(Some(OsStr::from_bytes(&[0xff]))).is_err());
    }
}

#[test]
fn production_requires_an_explicit_connection_ceiling_but_local_modes_keep_defaults() {
    assert_eq!(parse_limit_for_environment(None, None).unwrap(), 512);
    assert_eq!(
        parse_limit_for_environment(Some("test"), None).unwrap(),
        512
    );
    assert!(parse_limit_for_environment(Some("production"), None).is_err());
    assert!(parse_limit_for_environment(Some("staging"), None).is_err());
    assert_eq!(
        parse_limit_for_environment(Some("production"), Some(OsStr::new("25"))).unwrap(),
        25
    );
}

#[tokio::test]
async fn admission_owned_permit_is_released_when_a_socket_task_is_cancelled() {
    let pool = Admission::new(1);
    let permit = pool.try_acquire().unwrap();
    let socket_task = tokio::spawn(async move {
        let _connection_permit = permit;
        std::future::pending::<()>().await;
    });
    assert!(pool.try_acquire().is_err());
    socket_task.abort();
    assert!(socket_task.await.unwrap_err().is_cancelled());
    assert!(pool.try_acquire().is_ok());
}

#[tokio::test]
async fn admission_both_upgrade_paths_share_capacity_and_disconnect_releases_it() {
    let network = network(1).await;
    let (mut first, _) = connect_async(format!("{}/", network.url)).await.unwrap();
    assert_eq!(network.pool.permits.available_permits(), 0);
    for suffix in ["/", "/ws"] {
        assert_server_full(
            connect_async(format!("{}{suffix}", network.url))
                .await
                .unwrap_err(),
        );
    }
    let http_url = network.url.replacen("ws://", "http://", 1);
    assert_eq!(
        reqwest::get(format!("{http_url}/health"))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    // The fixture intentionally has no web/index.html. A normal GET must
    // retain its ordinary static response even while WebSocket slots are full.
    assert_eq!(
        reqwest::get(format!("{http_url}/")).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(network.pool.permits.available_permits(), 0);
    first.close(None).await.unwrap();
    wait_for_permits(&network.pool, 1).await;
    let (second, _) = connect_async(format!("{}/ws", network.url)).await.unwrap();
    assert_server_full(
        connect_async(format!("{}/", network.url))
            .await
            .unwrap_err(),
    );
    drop(second);
    wait_for_permits(&network.pool, 1).await;
    assert!(network.state.active_sessions.is_empty());
}

#[tokio::test]
async fn admission_concurrent_upgrades_never_exceed_the_shared_ceiling() {
    let network = network(4).await;
    let attempts = (0..16).map(|index| {
        let url = format!(
            "{}{}",
            network.url,
            if index % 2 == 0 { "/" } else { "/ws" }
        );
        async move { connect_async(url).await }
    });
    let mut clients = Vec::new();
    let mut refused = 0;
    for result in futures::future::join_all(attempts).await {
        match result {
            Ok((client, _)) => clients.push(client),
            Err(error) => {
                assert_server_full(error);
                refused += 1;
            }
        }
    }
    assert_eq!(clients.len(), 4);
    assert_eq!(refused, 12);
    assert_eq!(network.pool.permits.available_permits(), 0);
    drop(clients);
    wait_for_permits(&network.pool, 4).await;
}

#[tokio::test]
async fn admission_unauthenticated_deadline_cannot_be_extended_by_ping_or_invalid_hello() {
    let network = network(2).await;
    let (mut idle, _) = connect_async(format!("{}/", network.url)).await.unwrap();
    let started = tokio::time::Instant::now();
    let account = network
        .state
        .create_or_get_guest("admission", &Default::default());
    let (mut authenticated, _) = connect_async(format!("{}/ws", network.url)).await.unwrap();
    authenticated
        .send(Message::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
    packet(&mut authenticated, "welcome").await;
    tokio::time::sleep(Duration::from_millis(7500)).await;
    idle.send(Message::Text(json!({"op":"ping","t":1}).to_string()))
        .await
        .unwrap();
    assert_eq!(packet(&mut idle, "pong").await["t"], 1);
    idle.send(Message::Text(
        json!({"op":"hello","token":"invalid"}).to_string(),
    ))
    .await
    .unwrap();
    assert_eq!(packet(&mut idle, "err").await["code"], "auth");
    tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            match idle.next().await {
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                Some(Ok(_)) => {}
            }
        }
    })
    .await
    .expect("unauthenticated socket must close at the original deadline");
    assert!(started.elapsed() >= Duration::from_secs(9));
    wait_for_permits(&network.pool, 1).await;
    assert!(network.state.active_sessions.contains_key(&account.user_id));
    authenticated
        .send(Message::Text(json!({"op":"ping","t":99}).to_string()))
        .await
        .unwrap();
    assert_eq!(packet(&mut authenticated, "pong").await["t"], 99);
    authenticated.close(None).await.unwrap();
    wait_for_permits(&network.pool, 2).await;
}
