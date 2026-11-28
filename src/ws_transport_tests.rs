use super::{run_writer, InFlight, PendingQueue, WriterExit, WriterLimits};
use axum::extract::ws::Message;
use futures::{Sink, SinkExt, StreamExt};
use serde_json::json;
use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;
use tokio::sync::{mpsc, Notify};
use tokio_tungstenite::{connect_async, tungstenite::Message as ClientMessage};

fn limits() -> WriterLimits {
    WriterLimits {
        max_pending_messages: 128,
        max_pending_bytes: 1024 * 1024,
        max_ingress_messages: 1024,
        write_timeout: Duration::from_secs(2),
    }
}

fn snapshot(epoch: u32, sequence: u64) -> String {
    format!(r#"{{"op":"snap2","full":true,"sq":{sequence},"ep":{epoch},"t":1234,"pf":[],"ef":[]}}"#)
}

fn push(queue: &mut PendingQueue, payload: &str) {
    assert!(queue.push(payload.to_owned(), InFlight::default()).is_ok());
}

fn assert_contents(queue: &mut PendingQueue, expected: &[String]) {
    assert_eq!(queue.len(), expected.len());
    let mut remaining: usize = expected.iter().map(String::len).sum();
    assert_eq!(queue.bytes(), remaining);
    for payload in expected {
        assert_eq!(queue.pop_front().as_ref(), Some(payload));
        remaining -= payload.len();
        assert_eq!(queue.bytes(), remaining);
    }
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.bytes(), 0);
    assert!(queue.pop_front().is_none());
}

#[test]
fn consecutive_full_snapshots_keep_only_the_strictly_newer_tail() {
    let mut queue = PendingQueue::new(limits());
    for sequence in [10, 11, 18] {
        push(&mut queue, &snapshot(7, sequence));
    }
    assert_contents(&mut queue, &[snapshot(7, 18)]);
}

#[test]
fn ack_state_and_map_are_fifo_barriers_with_exact_original_bytes() {
    let ack = " { \"op\" : \"ack\", \"rid\" : 41, \"toast\" : \"Đã nhận\" } \n".to_owned();
    let state = "{\"op\":\"state\",\"q\":9,\"save\":{\"text\":\"a\\nb\"}}".to_owned();
    let map = "{ \"op\": \"map\", \"ep\": 8, \"mapId\": \"lam_lang\" }".to_owned();
    let packets = vec![
        snapshot(7, 10),
        ack.clone(),
        snapshot(7, 11),
        snapshot(7, 12),
        state.clone(),
        snapshot(7, 13),
        map.clone(),
        snapshot(8, 1),
        snapshot(8, 2),
    ];
    let mut queue = PendingQueue::new(limits());
    for packet in &packets {
        push(&mut queue, packet);
    }
    assert_contents(
        &mut queue,
        &[
            snapshot(7, 10),
            ack,
            snapshot(7, 12),
            state,
            snapshot(7, 13),
            map,
            snapshot(8, 2),
        ],
    );
}

#[test]
fn changed_epochs_and_equal_or_backwards_sequences_are_not_replaced() {
    let packets = vec![
        snapshot(7, 10),
        snapshot(8, 11),
        snapshot(8, 11),
        snapshot(8, 10),
        snapshot(7, 9),
    ];
    let mut queue = PendingQueue::new(limits());
    for packet in &packets {
        push(&mut queue, packet);
    }
    assert_contents(&mut queue, &packets);
}

#[test]
fn malformed_unknown_legacy_and_delta_packets_are_preserved_as_barriers() {
    let barriers = [
        "not json",
        "{\"op\":\"snap2\",",
        r#"{"op":"future","full":true,"sq":11,"ep":7}"#,
        r#"{"op":"snap","full":true,"sq":11,"ep":7,"p":[],"e":[]}"#,
        r#"{"op":"snap2","full":false,"sq":11,"ep":7,"p":[]}"#,
        r#"{"op":"snap2","full":false,"sq":11,"ep":7,"t":1234,"pf":[],"ef":[]}"#,
        r#"{"op":"snap2","full":false,"sq":11,"ep":7,"t":1234,"p":[{"id":"p1","x":4}],"e":[{"id":"e1","hp":2}]}"#,
        r#"{"op":"snap2","sq":11,"ep":7,"p":[]}"#,
        r#"{"op":"snap2","full":true,"sq":"11","ep":7}"#,
        r#"{"op":"snap2","full":true,"sq":11}"#,
        r#"{"op":"snap2","full":true,"ep":7}"#,
    ];
    for barrier in barriers {
        let packets = vec![snapshot(7, 10), barrier.to_owned(), snapshot(7, 12)];
        let mut queue = PendingQueue::new(limits());
        for packet in &packets {
            push(&mut queue, packet);
        }
        assert_contents(&mut queue, &packets);
    }
}

#[test]
fn replacing_a_snapshot_at_the_message_limit_does_not_reject_it() {
    let mut capped = limits();
    capped.max_pending_messages = 1;
    let mut queue = PendingQueue::new(capped);
    push(&mut queue, &snapshot(7, 10));
    push(&mut queue, &snapshot(7, 11));
    assert_eq!(queue.len(), 1);
    assert_eq!(queue.bytes(), snapshot(7, 11).len());
    assert!(matches!(
        queue.push(r#"{"op":"ack","rid":1}"#.into(), InFlight::default()),
        Err(WriterExit::SlowConsumer)
    ));
}

#[test]
fn pending_message_limit_includes_the_socket_message_in_flight() {
    let mut capped = limits();
    capped.max_pending_messages = 2;
    let mut queue = PendingQueue::new(capped);
    assert!(queue
        .push(
            "first".into(),
            InFlight {
                messages: 1,
                bytes: 3,
            },
        )
        .is_ok());
    assert!(matches!(
        queue.push(
            "second".into(),
            InFlight {
                messages: 1,
                bytes: 3,
            },
        ),
        Err(WriterExit::SlowConsumer)
    ));
}

#[test]
fn byte_limit_counts_utf8_bytes_and_the_message_in_flight() {
    let payload = "Đạo hữu";
    let mut capped = limits();
    capped.max_pending_bytes = payload.len() + 5;
    let mut queue = PendingQueue::new(capped);
    assert!(queue
        .push(
            payload.into(),
            InFlight {
                messages: 1,
                bytes: 5,
            },
        )
        .is_ok());
    assert_eq!(queue.bytes(), payload.len());
    assert!(matches!(
        queue.push(
            "!".into(),
            InFlight {
                messages: 1,
                bytes: 5,
            },
        ),
        Err(WriterExit::SlowConsumer)
    ));
}

#[test]
fn byte_limit_charges_reserved_string_capacity() {
    let mut payload = String::with_capacity(4096);
    payload.push_str("ack");
    let reserved = payload.capacity();
    let mut capped = limits();
    capped.max_pending_bytes = reserved - 1;
    let mut queue = PendingQueue::new(capped);
    assert!(matches!(
        queue.push(payload, InFlight::default()),
        Err(WriterExit::SlowConsumer)
    ));
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.bytes(), 0);
}

#[derive(Default)]
struct SinkState {
    started: Vec<String>,
    pending: Vec<String>,
    delivered: Vec<String>,
    blocked: bool,
    flush_waiting: bool,
    flush_polls: usize,
    fail: bool,
    dropped: bool,
    waker: Option<Waker>,
}

#[derive(Clone)]
struct SinkProbe {
    state: Arc<Mutex<SinkState>>,
    changed: Arc<Notify>,
}

impl SinkProbe {
    async fn wait_for_blocked_flush(&self) {
        self.wait_for_flush_polls(1).await;
    }

    async fn wait_for_flush_polls(&self, minimum: usize) {
        tokio::time::timeout(Duration::from_millis(500), async {
            loop {
                let changed = self.changed.notified();
                let ready = {
                    let state = self.state.lock().unwrap();
                    state.flush_waiting && state.flush_polls >= minimum
                };
                if ready {
                    return;
                }
                changed.await;
            }
        })
        .await
        .expect("the writer never reached the stalled socket flush");
    }

    fn delivered(&self) -> Vec<String> {
        self.state.lock().unwrap().delivered.clone()
    }

    fn dropped(&self) -> bool {
        self.state.lock().unwrap().dropped
    }

    fn started(&self) -> Vec<String> {
        self.state.lock().unwrap().started.clone()
    }

    fn unblock(&self) {
        let waker = {
            let mut state = self.state.lock().unwrap();
            state.blocked = false;
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn fail(&self) {
        let waker = {
            let mut state = self.state.lock().unwrap();
            state.fail = true;
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

struct FakeSink {
    probe: SinkProbe,
}

impl FakeSink {
    fn new(blocked: bool) -> (Self, SinkProbe) {
        let probe = SinkProbe {
            state: Arc::new(Mutex::new(SinkState {
                blocked,
                ..SinkState::default()
            })),
            changed: Arc::new(Notify::new()),
        };
        (
            Self {
                probe: probe.clone(),
            },
            probe,
        )
    }
}

impl Sink<Message> for FakeSink {
    type Error = io::Error;

    fn poll_ready(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        // Accept another frame even while flush is blocked. This catches a
        // cancelled-and-recreated send future duplicating its start_send call.
        Poll::Ready(Ok(()))
    }

    fn start_send(self: Pin<&mut Self>, message: Message) -> Result<(), Self::Error> {
        let Message::Text(payload) = message else {
            panic!("the text writer emitted a non-text websocket frame");
        };
        let mut state = self.probe.state.lock().unwrap();
        state.started.push(payload.clone());
        state.pending.push(payload);
        Ok(())
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        let mut state = self.probe.state.lock().unwrap();
        state.flush_polls += 1;
        if state.fail {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "fake socket",
            )));
        }
        if state.blocked && !state.pending.is_empty() {
            state.flush_waiting = true;
            state.waker = Some(cx.waker().clone());
            self.probe.changed.notify_one();
            return Poll::Pending;
        }
        state.flush_waiting = false;
        let pending = std::mem::take(&mut state.pending);
        state.delivered.extend(pending);
        Poll::Ready(Ok(()))
    }

    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.poll_flush(cx)
    }
}

impl Drop for FakeSink {
    fn drop(&mut self) {
        self.probe.state.lock().unwrap().dropped = true;
        self.probe.changed.notify_one();
    }
}

struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[tokio::test]
async fn closed_input_drains_packets_in_fifo_order_and_preserves_bytes() {
    let packets = vec![
        snapshot(7, 10),
        " { \"op\" : \"ack\", \"rid\" : 41, \"toast\" : \"Đã nhận\" } \n".into(),
        snapshot(7, 11),
        r#"{"op":"state","q":9,"save":{"n":1}}"#.into(),
        r#"{"op":"map","ep":8,"mapId":"lam_lang"}"#.into(),
        snapshot(8, 1),
        "an unknown packet must survive unchanged".into(),
    ];
    let (tx, rx) = mpsc::unbounded_channel();
    for packet in &packets {
        tx.send(packet.clone()).unwrap();
    }
    drop(tx);
    let (sink, probe) = FakeSink::new(false);
    let exit = tokio::time::timeout(Duration::from_millis(500), run_writer(sink, rx, limits()))
        .await
        .expect("the writer did not drain a closed input");
    assert!(matches!(exit, WriterExit::InputClosed));
    assert_eq!(probe.delivered(), packets);
    assert!(probe.dropped());
}

#[tokio::test]
async fn stalled_flush_keeps_receiving_and_detects_overload_before_write_timeout() {
    let (tx, rx) = mpsc::unbounded_channel();
    tx.send(r#"{"op":"ack","rid":0}"#.into()).unwrap();
    let (sink, probe) = FakeSink::new(true);
    let mut capped = limits();
    capped.max_pending_messages = 2;
    let writer = tokio::spawn(run_writer(sink, rx, capped));
    probe.wait_for_blocked_flush().await;

    tx.send(r#"{"op":"state","q":1,"save":{}}"#.into()).unwrap();
    tx.send(r#"{"op":"ack","rid":1}"#.into()).unwrap();
    let exit = tokio::time::timeout(Duration::from_millis(500), writer)
        .await
        .expect("a stalled flush stopped the writer from receiving queued input")
        .expect("writer task panicked");
    assert!(matches!(exit, WriterExit::SlowConsumer));
    assert!(probe.delivered().is_empty());
    assert_eq!(probe.started(), [r#"{"op":"ack","rid":0}"#]);
    assert!(probe.dropped());
    assert!(tx.is_closed());
}

#[tokio::test]
async fn new_ingress_does_not_restart_a_send_waiting_for_flush() {
    let packets = vec![
        r#"{"op":"ack","rid":0}"#.to_owned(),
        r#"{"op":"state","q":1,"save":{}}"#.to_owned(),
        r#"{"op":"ack","rid":1}"#.to_owned(),
    ];
    let (tx, rx) = mpsc::unbounded_channel();
    tx.send(packets[0].clone()).unwrap();
    let (sink, probe) = FakeSink::new(true);
    let writer = tokio::spawn(run_writer(sink, rx, limits()));
    probe.wait_for_blocked_flush().await;
    for packet in &packets[1..] {
        tx.send(packet.clone()).unwrap();
    }
    probe.wait_for_flush_polls(3).await;
    assert_eq!(probe.started(), packets[..1]);
    drop(tx);
    probe.unblock();
    let exit = tokio::time::timeout(Duration::from_millis(500), writer)
        .await
        .expect("the writer did not resume after flush was released")
        .expect("writer task panicked");
    assert!(matches!(exit, WriterExit::InputClosed));
    assert_eq!(probe.started(), packets);
    assert_eq!(probe.delivered(), packets);
}

#[tokio::test]
async fn stalled_socket_times_out_and_closes_input_even_while_the_sender_is_idle() {
    let (tx, rx) = mpsc::unbounded_channel();
    tx.send(r#"{"op":"ack","rid":1}"#.into()).unwrap();
    let (sink, probe) = FakeSink::new(true);
    let mut timed = limits();
    timed.write_timeout = Duration::from_millis(30);
    let exit = tokio::time::timeout(Duration::from_millis(500), run_writer(sink, rx, timed))
        .await
        .expect("the write timeout left an idle sender's writer alive");
    assert!(matches!(exit, WriterExit::WriteTimeout));
    assert!(probe.dropped());
    assert!(tx.is_closed());
    assert!(tx.send("after timeout".into()).is_err());
}

#[tokio::test]
async fn continuing_snapshot_ingress_does_not_refresh_the_write_deadline() {
    let (tx, rx) = mpsc::unbounded_channel();
    tx.send(r#"{"op":"ack","rid":1}"#.into()).unwrap();
    let (sink, probe) = FakeSink::new(true);
    let mut timed = limits();
    timed.write_timeout = Duration::from_millis(30);
    let writer = tokio::spawn(run_writer(sink, rx, timed));
    probe.wait_for_blocked_flush().await;
    let traffic = tx.clone();
    let _feeder = AbortOnDrop(tokio::spawn(async move {
        let mut sequence = 0;
        loop {
            if traffic.send(snapshot(7, sequence)).is_err() {
                return;
            }
            sequence += 1;
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }));
    let exit = tokio::time::timeout(Duration::from_millis(500), writer)
        .await
        .expect("continuing ingress refreshed the blocked write's deadline")
        .expect("writer task panicked");
    assert!(matches!(exit, WriterExit::WriteTimeout));
    assert_eq!(probe.started(), [r#"{"op":"ack","rid":1}"#]);
    assert!(probe.dropped());
    assert!(tx.is_closed());
}

#[tokio::test]
async fn preexisting_ingress_overflow_disconnects_before_sending_it() {
    let (tx, rx) = mpsc::unbounded_channel();
    for rid in 0..3 {
        tx.send(format!(r#"{{"op":"ack","rid":{rid}}}"#)).unwrap();
    }
    let (sink, probe) = FakeSink::new(false);
    let mut capped = limits();
    capped.max_ingress_messages = 2;
    let exit = tokio::time::timeout(Duration::from_millis(500), run_writer(sink, rx, capped))
        .await
        .expect("the ingress high-water check did not terminate");
    assert!(matches!(exit, WriterExit::SlowConsumer));
    assert!(probe.started().is_empty());
    assert!(probe.dropped());
    assert!(tx.is_closed());
}

#[tokio::test]
async fn socket_error_wakes_a_stalled_writer_and_releases_its_input() {
    let (tx, rx) = mpsc::unbounded_channel();
    tx.send(r#"{"op":"ack","rid":1}"#.into()).unwrap();
    let (sink, probe) = FakeSink::new(true);
    let writer = tokio::spawn(run_writer(sink, rx, limits()));
    probe.wait_for_blocked_flush().await;
    probe.fail();
    let exit = tokio::time::timeout(Duration::from_millis(500), writer)
        .await
        .expect("the socket error did not wake the writer")
        .expect("writer task panicked");
    assert!(matches!(exit, WriterExit::SocketError));
    assert!(probe.delivered().is_empty());
    assert!(probe.dropped());
    assert!(tx.is_closed());
}

#[tokio::test(flavor = "current_thread")]
async fn overflow_cleans_up_an_idle_authenticated_session_without_client_input() {
    let state = crate::state::test_support::state();
    let mut account = state.create_or_get_guest("slow-writer", &Default::default());
    account.has_char = true;
    account.appearance = json!({"name":"SlowWriter","gender":"male"});
    account.map_id = "tan_vien".into();
    let player_id = account.user_id.clone();
    state.accounts.insert(player_id.clone(), account.clone());
    state.try_save_accounts().unwrap();

    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let _server = AbortOnDrop(tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    }));
    let (mut client, _) = connect_async(format!("ws://{address}/")).await.unwrap();
    client
        .send(ClientMessage::Text(
            json!({"op":"hello","token":account.token}).to_string(),
        ))
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(3), async {
        while let Some(message) = client.next().await {
            if let ClientMessage::Text(raw) = message.unwrap() {
                let packet: serde_json::Value = serde_json::from_str(&raw).unwrap();
                assert_ne!(packet["op"], "err", "unexpected login error: {packet}");
                if packet["op"] == "snap2" {
                    return;
                }
            }
        }
        panic!("the session closed before its initial snapshot");
    })
    .await
    .expect("the test session did not finish joining its room");

    let room = state.get_or_create_room("tan_vien", 1);
    let player_tx = {
        let room = room.read().await;
        room.players
            .get(&player_id)
            .expect("the authenticated player was not inserted into the room")
            .tx
            .clone()
    };
    assert!(state.online_users.contains_key(&player_id));
    assert!(state.active_sessions.contains_key(&player_id));

    // No await on this current-thread runtime: all 600 critical frames enter
    // ingress before the writer can run its default 512-frame high-water check.
    // The client stays open and sends nothing, so cleanup must come from the
    // writer closing its receiver rather than an incoming frame or peer close.
    for rid in 0..600 {
        player_tx
            .send(format!(r#"{{"op":"ack","rid":{rid},"ok":true}}"#))
            .unwrap();
    }
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let room_empty = !room.read().await.players.contains_key(&player_id);
            if room_empty
                && !state.online_users.contains_key(&player_id)
                && !state.active_sessions.contains_key(&player_id)
            {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("writer failure left the idle player's room, online entry, or session claim alive");
    assert!(player_tx.is_closed());
    drop(client);
}
