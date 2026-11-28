//! Per-connection slow-consumer protection without changing OnlinePlayer::tx.
//!
//! The ingress channel remains unbounded for compatibility. These limits bound
//! this writer's pending frames (including its active send), and reject an
//! excessive ingress backlog when the writer runs. They are not a hard bound on
//! allocations made by producers between writer polls.

use axum::extract::ws::Message;
use futures::{Sink, SinkExt};
use serde::de::{IgnoredAny, SeqAccess, Visitor};
use serde::Deserialize;
use std::collections::VecDeque;
use std::fmt;
use std::time::Duration;
use tokio::sync::mpsc;

const RECEIVE_BATCH: usize = 32;

#[derive(Clone, Copy, Debug)]
pub(super) struct WriterLimits {
    /// Includes the one frame currently being sent to the socket.
    pub max_pending_messages: usize,
    /// String allocation capacities, including the frame currently being sent.
    pub max_pending_bytes: usize,
    /// A high-water check, not a capacity imposed on the unbounded channel.
    pub max_ingress_messages: usize,
    pub write_timeout: Duration,
}

impl Default for WriterLimits {
    fn default() -> Self {
        Self {
            max_pending_messages: 128,
            max_pending_bytes: 4 * 1024 * 1024,
            max_ingress_messages: 512,
            write_timeout: Duration::from_secs(10),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WriterExit {
    InputClosed,
    SocketError,
    WriteTimeout,
    SlowConsumer,
}

#[derive(Clone, Copy, Default)]
struct InFlight {
    messages: usize,
    bytes: usize,
}

#[derive(Clone, Copy)]
struct SnapshotKey {
    epoch: u32,
    sequence: u64,
}

#[derive(Clone, Copy)]
enum SnapshotKind {
    Unchecked,
    Full(SnapshotKey),
    Barrier,
}

struct PendingFrame {
    payload: String,
    snapshot: SnapshotKind,
}

impl PendingFrame {
    fn new(payload: String) -> Self {
        Self {
            payload,
            snapshot: SnapshotKind::Unchecked,
        }
    }

    fn snapshot_key(&mut self) -> Option<SnapshotKey> {
        if matches!(self.snapshot, SnapshotKind::Unchecked) {
            self.snapshot = full_snapshot_key(&self.payload)
                .map(SnapshotKind::Full)
                .unwrap_or(SnapshotKind::Barrier);
        }
        match self.snapshot {
            SnapshotKind::Full(key) => Some(key),
            SnapshotKind::Unchecked | SnapshotKind::Barrier => None,
        }
    }
}

struct PendingQueue {
    frames: VecDeque<PendingFrame>,
    bytes: usize,
    limits: WriterLimits,
}

impl PendingQueue {
    fn new(limits: WriterLimits) -> Self {
        Self {
            frames: VecDeque::new(),
            bytes: 0,
            limits,
        }
    }

    fn len(&self) -> usize {
        self.frames.len()
    }

    fn bytes(&self) -> usize {
        self.bytes
    }

    fn push(&mut self, payload: String, in_flight: InFlight) -> Result<(), WriterExit> {
        let mut incoming = PendingFrame::new(payload);
        // Classification is lazy: the normal no-backlog path does not parse a
        // second copy of every large room snapshot for every connected player.
        let replace_tail = self.frames.back_mut().is_some_and(|tail| {
            tail.snapshot_key().is_some_and(|old| {
                incoming
                    .snapshot_key()
                    .is_some_and(|new| old.epoch == new.epoch && new.sequence > old.sequence)
            })
        });
        let replaced_bytes = if replace_tail {
            self.frames.back().map_or(0, |tail| tail.payload.capacity())
        } else {
            0
        };
        let messages = self
            .len()
            .saturating_add(usize::from(!replace_tail))
            .saturating_add(in_flight.messages);
        let bytes = self
            .bytes()
            .saturating_sub(replaced_bytes)
            .saturating_add(incoming.payload.capacity());
        if messages > self.limits.max_pending_messages
            || bytes.saturating_add(in_flight.bytes) > self.limits.max_pending_bytes
        {
            return Err(WriterExit::SlowConsumer);
        }
        if replace_tail {
            *self.frames.back_mut().expect("replacement has a tail") = incoming;
        } else {
            self.frames.push_back(incoming);
        }
        self.bytes = bytes;
        Ok(())
    }

    fn pop_front(&mut self) -> Option<String> {
        let frame = self.frames.pop_front()?;
        self.bytes -= frame.payload.capacity();
        Some(frame.payload)
    }
}

// Only the currently documented, complete replication packet is replaceable.
// New fields, partial/delta snapshots, invalid JSON and all other operations
// fail closed as FIFO barriers. The large arrays are validated without copies.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FullSnapshotEnvelope<'a> {
    op: &'a str,
    full: bool,
    ep: u32,
    sq: u64,
    #[serde(rename = "t")]
    _time: i64,
    #[serde(rename = "pf", deserialize_with = "ignore_array")]
    _players: (),
    #[serde(rename = "ef", deserialize_with = "ignore_array")]
    _enemies: (),
}

fn ignore_array<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<(), D::Error> {
    struct ArrayVisitor;
    impl<'de> Visitor<'de> for ArrayVisitor {
        type Value = ();

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a full snapshot array")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<(), A::Error> {
            while sequence.next_element::<IgnoredAny>()?.is_some() {}
            Ok(())
        }
    }
    deserializer.deserialize_seq(ArrayVisitor)
}

fn full_snapshot_key(payload: &str) -> Option<SnapshotKey> {
    let packet: FullSnapshotEnvelope<'_> = serde_json::from_str(payload).ok()?;
    (packet.op == "snap2" && packet.full).then_some(SnapshotKey {
        epoch: packet.ep,
        sequence: packet.sq,
    })
}

/// Keep receiving while a socket write is pending, rather than allowing ten
/// seconds of unchecked backlog to accumulate behind every blocked send.
pub(super) async fn run_writer<S>(
    mut sink: S,
    mut rx: mpsc::UnboundedReceiver<String>,
    limits: WriterLimits,
) -> WriterExit
where
    S: Sink<Message> + Unpin,
{
    let mut pending = PendingQueue::new(limits);
    let mut input_closed = false;
    loop {
        if rx.len() > limits.max_ingress_messages {
            rx.close();
            return WriterExit::SlowConsumer;
        }
        if pending.len() == 0 {
            if input_closed {
                return WriterExit::InputClosed;
            }
            match rx.recv().await {
                Some(payload) => {
                    if let Err(reason) = pending.push(payload, InFlight::default()) {
                        rx.close();
                        return reason;
                    }
                }
                None => return WriterExit::InputClosed,
            }
        }

        // Bound each eager drain so a busy producer cannot starve the sink.
        for _ in 0..RECEIVE_BATCH {
            if rx.len() > limits.max_ingress_messages {
                rx.close();
                return WriterExit::SlowConsumer;
            }
            match rx.try_recv() {
                Ok(payload) => {
                    if let Err(reason) = pending.push(payload, InFlight::default()) {
                        rx.close();
                        return reason;
                    }
                }
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    input_closed = true;
                    break;
                }
            }
        }

        let payload = pending.pop_front().expect("one frame was received");
        let in_flight = InFlight {
            messages: 1,
            bytes: payload.capacity(),
        };
        // Never recreate this future when another frame arrives: send may have
        // already accepted the frame and only be waiting for the socket flush.
        // Pinning also preserves the original timeout during ingress traffic.
        let sending = tokio::time::timeout(limits.write_timeout, sink.send(Message::Text(payload)));
        tokio::pin!(sending);
        loop {
            if rx.len() > limits.max_ingress_messages {
                rx.close();
                return WriterExit::SlowConsumer;
            }
            tokio::select! {
                biased;
                result = &mut sending => {
                    match result {
                        Ok(Ok(())) => break,
                        Ok(Err(_)) => {
                            rx.close();
                            return WriterExit::SocketError;
                        }
                        Err(_) => {
                            rx.close();
                            return WriterExit::WriteTimeout;
                        }
                    }
                }
                packet = rx.recv(), if !input_closed => {
                    match packet {
                        Some(payload) => {
                            if let Err(reason) = pending.push(payload, in_flight) {
                                rx.close();
                                return reason;
                            }
                        }
                        None => input_closed = true,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "ws_transport_tests.rs"]
mod tests;
