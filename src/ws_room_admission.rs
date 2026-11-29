//! Cancellation-safe slots spanning travel persistence and room insertion.
use crate::state::{AccountCommitError, AppState, MapRoom};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::RwLock;

pub(super) const FULL_MESSAGE: &str =
    "Khu vực đã đủ người. Vui lòng chọn khu khác hoặc thử lại sau.";

pub(super) fn full_packet() -> serde_json::Value {
    serde_json::json!({"op":"err","code":"room_full","msg":FULL_MESSAGE})
}

pub(super) struct Reservation {
    room: Arc<RwLock<MapRoom>>,
    pending: Arc<Mutex<HashMap<String, usize>>>,
    player_id: String,
}

impl Reservation {
    pub(super) fn matches(&self, room: &Arc<RwLock<MapRoom>>) -> bool {
        Arc::ptr_eq(&self.room, room)
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        let mut pending = self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(holders) = pending.get_mut(&self.player_id) {
            *holders -= 1;
            if *holders == 0 {
                pending.remove(&self.player_id);
            }
        }
    }
}

fn public_room(map: &str, khu: u32) -> bool {
    !crate::systems::social_activities::private_activity_room(map, khu)
        // Tournament entrants and match returns share an event-owned lobby.
        // Its registration limits cannot safely become a public khu limit.
        && !matches!(map, "dai_hoi_cho" | "dai_hoi_dau" | "dai_hoi_doi" | "chien_bang_dai")
}

pub(super) async fn reserve(
    state: &AppState,
    room: &Arc<RwLock<MapRoom>>,
    player_id: &str,
) -> Result<Reservation, AccountCommitError> {
    let limit = state.config.read().await.server.max_players_per_khu;
    let locked = room.write().await;
    let reservations = locked.admission_reservations.clone();
    let mut pending = reservations
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let occupied = locked.players.len()
        + pending
            .keys()
            .filter(|id| !locked.players.contains_key(*id))
            .count();
    let already_admitted =
        locked.players.contains_key(player_id) || pending.contains_key(player_id);
    if public_room(&locked.map_id, locked.khu) && !already_admitted && occupied >= limit {
        return Err(AccountCommitError::RoomFull);
    }
    *pending.entry(player_id.to_owned()).or_default() += 1;
    drop(pending);
    Ok(Reservation {
        room: room.clone(),
        pending: reservations,
        player_id: player_id.to_owned(),
    })
}
