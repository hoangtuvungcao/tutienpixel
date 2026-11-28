//! Integration checks for the real spawn/portal/socket territory hooks.
use super::*;
use crate::state::{test_support, SectRecord};
use tokio_tungstenite::{
    connect_async, tungstenite::Message as ClientMessage, MaybeTlsStream, WebSocketStream,
};

type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
const DAY: i64 = 86_400_000;

fn account(state: &Arc<AppState>, name: &str, map: &str, khu: u32) -> AccountRecord {
    let mut a = state.create_or_get_guest(name, &crate::config::ServerConfig::default());
    let mut p = test_support::player(state);
    p.id = a.user_id.clone();
    p.user_id = a.user_id.clone();
    p.hp = 37.0;
    p.bp = 11.0;
    p.map_id = map.into();
    p.khu = khu;
    p.save["realm"] = json!("truc_co_1");
    a.has_char = true;
    a.appearance = json!({"name":name,"gender":"male","outfit":"nam_luyen_khi_thanh_van"});
    a.save = p.persisted_save();
    a.map_id = map.into();
    a.khu = khu;
    let spawn = state.find_map_def(map).unwrap()["spawn"].clone();
    a.x = spawn["tx"].as_f64().unwrap_or(8.0) * 32.0 + 16.0;
    a.y = spawn["ty"].as_f64().unwrap_or(26.0) * 32.0 + 16.0;
    state.accounts.insert(a.user_id.clone(), a.clone());
    a
}

fn sect(state: &Arc<AppState>, sid: &str, founder: &str) {
    let now = AppState::now_ms();
    state.sects.insert(
        sid.into(),
        SectRecord {
            id: sid.into(),
            ten: format!("Tông {sid}"),
            phe: "chinh_dao".into(),
            chu_id: founder.into(),
            chu_ten: founder.into(),
            cap: 1,
            quy: 100_000,
            thong_bao: String::new(),
            co: json!({"taoLuc":now-2*DAY}),
            thanh_vien: vec![
                json!({"id":founder,"ten":founder,"chuc":"tong_chu","vaoLuc":now-2*DAY}),
            ],
            don_xin: vec![],
        },
    );
}

async fn owners(state: &Arc<AppState>, alpha_khu: Option<u32>, occupy_all: bool) {
    let now = AppState::now_ms();
    let mut rows = serde_json::Map::new();
    for khu in 1..=40 {
        if occupy_all || khu == 1 || Some(khu) == alpha_khu {
            let id = if Some(khu) == alpha_khu {
                "alpha"
            } else {
                "beta"
            };
            rows.insert(
                khu.to_string(),
                json!({"sect":id,"name":format!("Tông {id}"),"until":now+7*DAY}),
            );
        }
    }
    *state.territory.lock().await = serde_json::from_value(json!({"owners":rows})).unwrap();
}

fn messages(rx: &mut mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut packets = Vec::new();
    while let Ok(text) = rx.try_recv() {
        packets.push(serde_json::from_str(&text).unwrap());
    }
    packets
}

async fn packet(client: &mut Client, op: &str) -> Value {
    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        loop {
            if let ClientMessage::Text(text) = client.next().await.unwrap().unwrap() {
                let v: Value = serde_json::from_str(&text).unwrap();
                if v["op"] == op {
                    return v;
                }
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("No socket packet {op}"))
}

async fn network(state: &Arc<AppState>) -> (String, tokio::task::JoinHandle<()>) {
    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (format!("ws://{address}/"), task)
}

#[tokio::test]
async fn reconnect_to_foreign_land_chooses_owned_khu_40_and_preserves_vitals() {
    let state = test_support::state();
    let a = account(&state, "TerritoryOwner", "phong_dia", 1);
    sect(&state, "alpha", &a.user_id);
    sect(&state, "beta", "other-founder");
    owners(&state, Some(40), false).await;
    let (tx, mut rx) = mpsc::unbounded_channel();
    let room = spawn_player_into_world(&state, &a, tx, 7, None)
        .await
        .unwrap();
    let r = room.read().await;
    assert_eq!((r.map_id.as_str(), r.khu), ("phong_dia", 40));
    assert_eq!(
        (r.players[&a.user_id].hp, r.players[&a.user_id].bp),
        (37.0, 11.0)
    );
    assert_eq!(r.players[&a.user_id].map_epoch, 7);
    assert_eq!(
        state.online_users.get(&a.user_id).unwrap().value(),
        &("phong_dia".into(), 40)
    );
    assert_eq!(state.accounts.get(&a.user_id).unwrap().khu, 40);
    let packets = messages(&mut rx);
    let map = packets.iter().find(|p| p["op"] == "map").unwrap();
    assert_eq!(map["khu"], 40);
    assert_eq!(map["soKhu"], 40);
    assert_eq!(map["ep"], 7);
}

#[tokio::test]
async fn reconnect_without_any_eligible_territory_returns_to_home_spawn() {
    let state = test_support::state();
    let a = account(&state, "TerritoryOutsider", "phong_dia", 20);
    sect(&state, "beta", "other-founder");
    owners(&state, None, true).await;
    let (tx, mut rx) = mpsc::unbounded_channel();
    let room = spawn_player_into_world(&state, &a, tx, 2, None)
        .await
        .unwrap();
    let r = room.read().await;
    assert_eq!((r.map_id.as_str(), r.khu), ("tan_vien", 1));
    let p = &r.players[&a.user_id];
    let spawn = state.find_map_def("tan_vien").unwrap()["spawn"].clone();
    assert_eq!(
        (p.x, p.y),
        (
            spawn["tx"].as_f64().unwrap() * 32.0 + 16.0,
            spawn["ty"].as_f64().unwrap() * 32.0 + 16.0
        )
    );
    assert_eq!((p.hp, p.bp), (37.0, 11.0));
    assert_eq!(state.accounts.get(&a.user_id).unwrap().map_id, "tan_vien");
    assert_eq!(
        messages(&mut rx).iter().find(|p| p["op"] == "map").unwrap()["soKhu"],
        5
    );
}

#[tokio::test]
async fn live_portal_automatically_enters_owned_khu_and_lists_all_40_khu() {
    let state = test_support::state();
    let mut a = account(&state, "TerritoryPortal", "mieu_hoang", 1);
    sect(&state, "alpha", &a.user_id);
    sect(&state, "beta", "other-founder");
    owners(&state, Some(40), false).await;
    let map = state.find_map_def("mieu_hoang").unwrap();
    let gate = map["portals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["toMap"] == "phong_dia")
        .unwrap();
    a.x = gate["tx"].as_f64().unwrap() * 32.0 + 16.0;
    a.y = gate["ty"].as_f64().unwrap() * 32.0 + 16.0;
    state.accounts.insert(a.user_id.clone(), a.clone());
    let (url, task) = network(&state).await;
    let (mut client, _) = connect_async(&url).await.unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"hello","token":a.token}).to_string(),
        ))
        .await
        .unwrap();
    packet(&mut client, "status").await;
    client
        .send(ClientMessage::Text(
            json!({"op":"enter","mapId":"phong_dia","khu":0}).to_string(),
        ))
        .await
        .unwrap();
    let changed = packet(&mut client, "map").await;
    assert_eq!(changed["mapId"], "phong_dia");
    assert_eq!(changed["khu"], 40);
    assert_eq!(changed["soKhu"], 40);
    assert!(!state
        .get_or_create_room("mieu_hoang", 1)
        .read()
        .await
        .players
        .contains_key(&a.user_id));
    assert!(state
        .get_or_create_room("phong_dia", 40)
        .read()
        .await
        .players
        .contains_key(&a.user_id));
    packet(&mut client, "status").await;
    client
        .send(ClientMessage::Text(
            json!({"op":"khu","act":"xem"}).to_string(),
        ))
        .await
        .unwrap();
    let khu = packet(&mut client, "khu").await;
    assert_eq!(khu["soKhu"], 40);
    assert_eq!(khu["ds"].as_array().unwrap().len(), 40);
    assert_eq!(khu["ds"][39]["khu"], 40);
    client
        .send(ClientMessage::Text(
            json!({"op":"khu","act":"chon","khu":1}).to_string(),
        ))
        .await
        .unwrap();
    let denied = packet(&mut client, "err").await;
    assert!(!denied["msg"].as_str().unwrap().is_empty());
    assert!(state
        .get_or_create_room("phong_dia", 40)
        .read()
        .await
        .players
        .contains_key(&a.user_id));
    client.close(None).await.unwrap();
    task.abort();
}

#[tokio::test]
async fn territory_tick_and_spawn_entry_checks_complete_without_reversed_room_locks() {
    let state = test_support::state();
    let a = account(&state, "TerritoryLockOrder", "phong_dia", 1);
    sect(&state, "alpha", &a.user_id);
    sect(&state, "beta", "other-founder");
    owners(&state, Some(40), false).await;
    let tick_state = state.clone();
    let tick = tokio::spawn(async move {
        for _ in 0..20 {
            social_competitions::tick_territory(&tick_state, AppState::now_ms()).await;
            tokio::task::yield_now().await;
        }
    });
    let spawn_state = state.clone();
    let spawn = tokio::spawn(async move {
        let (tx, _) = mpsc::unbounded_channel();
        spawn_player_into_world(&spawn_state, &a, tx, 1, None).await
    });
    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        tick.await.unwrap();
        assert_eq!(spawn.await.unwrap().unwrap().read().await.khu, 40);
    })
    .await
    .expect("Registry/room lock inversion during concurrent spawn");
}
