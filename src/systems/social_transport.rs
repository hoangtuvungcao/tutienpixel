//! Public TruyenTong module #135 and the UI's ten-second stuck recovery.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::add_stones;
use serde_json::{json, Value};

fn error(why: &str) -> Value {
    json!({"ok":false,"why":why})
}
fn permitted(p: &OnlinePlayer, now: i64) -> Result<(), Value> {
    if super::tam_ma_active(p) {
        return Err(error("Đang trong trận Tâm Ma."));
    }
    if p.downed || p.hp <= 0.0 {
        return Err(error("Đang trọng thương."));
    }
    if p.duel_target_id.is_some() {
        return Err(error("Đang trong trận tỉ thí."));
    }
    if crate::systems::tournament::active(p) {
        return Err(error("Đang trong trận Đại Hội."));
    }
    if crate::systems::social_competitions::ladder_active(p) {
        return Err(error("Đang trong trận Chiến Bảng."));
    }
    if crate::systems::social_competitions::has_convoy(p) {
        return Err(error("Đang vận tiêu, hãy đi theo tuyến đường."));
    }
    if p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now {
        return Err(error("Đang bị giam."));
    }
    if crate::systems::combat::actions_blocked(p, now) {
        return Err(error("Đang bị khống chế."));
    }
    Ok(())
}

pub(super) fn handle(state: &AppState, p: &mut OnlinePlayer, cmd: &str, now: i64) -> Option<Value> {
    if !["truyentong.di", "thoatKet"].contains(&cmd) {
        return None;
    }
    if let Err(reply) = permitted(p, now) {
        return Some(reply);
    }
    if cmd == "thoatKet" {
        // Permitted room instances keep their own spawn.
        let spawn = state
            .find_map_def(&p.map_id)
            .and_then(|m| m.get("spawn").cloned())?;
        if !spawn["tx"].is_number() || !spawn["ty"].is_number() {
            return Some(error("Bản đồ không có điểm an toàn."));
        }
        p.save["svStuckRecovery"] = json!({"until":now.saturating_add(10_000),"map":p.map_id,"ep":p.map_epoch,"x":p.x,"y":p.y,"hp":p.hp,"spawn":spawn});
        return Some(json!({"ok":true,"giay":10}));
    }
    Some(match paid_warp(state, p, now) {
        Ok(warp) => json!({"ok":true,"cost":10,"_serverWarp":warp}),
        Err(reply) => reply,
    })
}

fn paid_warp(state: &AppState, p: &OnlinePlayer, now: i64) -> Result<Value, Value> {
    permitted(p, now)?;
    // These are the exact two pads, ellipse, fee and destinations in module #135.
    let (source_x, source_y, map, tx, ty) = match p.map_id.as_str() {
        "tan_vien" => (31.5 * 32.0, 12.5 * 32.0, "bat_quai_thach_phan", 33, 23),
        "bat_quai_thach_phan" => (33.5 * 32.0, 23.5 * 32.0, "tan_vien", 31, 12),
        _ => return Err(error("Ở đây không có Truyền Tống Trận.")),
    };
    if !p.x.is_finite()
        || !p.y.is_finite()
        || (p.x - source_x).powi(2) + (1.4 * (p.y - source_y)).powi(2) > 56.0_f64.powi(2)
    {
        return Err(error("Hãy đứng trong Truyền Tống Trận."));
    }
    if p.save["stones"].as_i64().unwrap_or(0) < 10 {
        return Err(error("Cần 10 Linh Thạch."));
    }
    if let Some(why) = super::map_entry_error(state, &p.save, map, now) {
        return Err(error(&why));
    }
    let session = state
        .active_sessions
        .get(&p.user_id)
        .map(|session| session.value().clone());
    Ok(json!({"map":map,"tx":tx,"ty":ty,"_paidTransport":{
        "cost":10,"sourceMap":p.map_id,"sourceKhu":p.khu,
        "sourceEpoch":p.map_epoch,"session":session
    }}))
}

/// Recheck the server-authored admission against the latest room player while
/// its transfer lock is held. Only the transfer's private clone is debited.
pub(super) fn validate_paid_warp(
    state: &AppState,
    player: &OnlinePlayer,
    warp: &Value,
    now: i64,
) -> Result<(), Value> {
    if warp.get("_paidTransport").is_none() {
        return Ok(());
    }
    if paid_warp(state, player, now)? != *warp {
        return Err(error("Truyền Tống Trận đã thay đổi, hãy thử lại."));
    }
    Ok(())
}

pub(super) fn apply_paid_warp(
    state: &AppState,
    player: &mut OnlinePlayer,
    warp: &Value,
    now: i64,
) -> Result<(), Value> {
    validate_paid_warp(state, player, warp, now)?;
    if warp.get("_paidTransport").is_some() {
        add_stones(&mut player.save, -10);
    }
    Ok(())
}

pub(super) fn pending_stuck(p: &mut OnlinePlayer, now: i64) -> Option<Value> {
    let pending = p
        .save
        .get("svStuckRecovery")
        .filter(|v| v.is_object())?
        .clone();
    let canceled = super::tam_ma_active(p)
        || p.downed
        || p.hp <= 0.0
        || p.hp < pending["hp"].as_f64().unwrap_or(p.hp)
        || pending["map"] != p.map_id
        || pending["ep"] != p.map_epoch
        || (p.x - pending["x"].as_f64().unwrap_or(p.x)).abs() > 4.0
        || (p.y - pending["y"].as_f64().unwrap_or(p.y)).abs() > 4.0
        || p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) > now;
    if !canceled && pending["until"].as_i64().unwrap_or(i64::MAX) > now {
        return None;
    }
    p.save.as_object_mut().unwrap().remove("svStuckRecovery");
    if canceled {
        return None;
    }
    Some(json!({"map":p.map_id,"tx":pending["spawn"]["tx"],"ty":pending["spawn"]["ty"]}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    #[test]
    fn pads_charge_exactly_and_never_trust_a_client_destination() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        let before = p.save.clone();
        assert_eq!(
            handle(&s, &mut p, "truyentong.di", 100_000).unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
        p.x = 31.5 * 32.0;
        p.y = 12.5 * 32.0;
        let reply = handle(&s, &mut p, "truyentong.di", 100_000).unwrap();
        assert_eq!(reply["_serverWarp"]["map"], "bat_quai_thach_phan");
        assert_eq!(reply["_serverWarp"]["tx"], 33);
        assert_eq!(reply["_serverWarp"]["ty"], 23);
        assert_eq!(reply["_serverWarp"]["_paidTransport"]["cost"], 10);
        assert_eq!(p.save, before, "dispatch must not debit the live player");
        let mut draft = p.clone();
        apply_paid_warp(&s, &mut draft, &reply["_serverWarp"], 100_000).unwrap();
        assert_eq!(
            draft.save["stones"],
            before["stones"].as_i64().unwrap() - 10
        );
        assert_eq!(p.save, before);
        p.save["hacThi"]["giamDen"] = json!(200_000);
        let before = p.save.clone();
        assert_eq!(
            handle(&s, &mut p, "truyentong.di", 100_000).unwrap()["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
    #[test]
    fn stuck_waits_then_uses_current_map_spawn_and_cancels_on_movement_or_damage() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        assert_eq!(handle(&s, &mut p, "thoatKet", 1_000).unwrap()["giay"], 10);
        assert!(pending_stuck(&mut p, 10_999).is_none());
        let warp = pending_stuck(&mut p, 11_000).unwrap();
        assert_eq!(warp["map"], "tan_vien");
        assert!(pending_stuck(&mut p, 11_001).is_none());
        handle(&s, &mut p, "thoatKet", 20_000);
        p.x += 5.0;
        assert!(pending_stuck(&mut p, 30_000).is_none());
        handle(&s, &mut p, "thoatKet", 40_000);
        p.hp -= 1.0;
        assert!(pending_stuck(&mut p, 50_000).is_none());
    }

    #[tokio::test]
    async fn tam_ma_stuck_recovery_public_command_and_heartbeat_honor_map_and_durable_lock() {
        for (map, activity, blocked) in [
            ("tam_ma", json!({}), true),
            ("tan_vien", json!({"kind":"tamma","active":true}), true),
            ("tan_vien", json!({"kind":"tamma","active":false}), false),
        ] {
            let state = test_support::state();
            let mut player = test_support::player(&state);
            player.map_id = map.into();
            player.save["svActivity"] = activity;
            let id = player.id.clone();
            let room = state.get_or_create_room(map, player.khu);
            room.write().await.players.insert(id.clone(), player);
            let reply = crate::systems::social_activities::handle_social_cmd(
                &state,
                &room,
                &id,
                "thoatKet",
                &json!({}),
            )
            .await
            .unwrap();
            assert_eq!(reply["ok"], !blocked);
            let mut locked = room.write().await;
            let player = locked.players.get_mut(&id).unwrap();
            if !blocked {
                let due = player.save["svStuckRecovery"]["until"].as_i64().unwrap();
                assert!(
                    crate::systems::social_activities::pending_stuck_warp(player, due - 1)
                        .is_none()
                );
                assert_eq!(
                    crate::systems::social_activities::pending_stuck_warp(player, due).unwrap()
                        ["map"],
                    map
                );
                continue;
            }
            assert!(player.save.get("svStuckRecovery").is_none());
            // Pre-existing requests must be canceled before or after their deadline,
            // including a durable admission lock before physical room transfer.
            for due in [1_000, 30_000] {
                player.save["svStuckRecovery"] = json!({
                    "until":due,"map":player.map_id,"ep":player.map_epoch,
                    "x":player.x,"y":player.y,"hp":player.hp,"spawn":{"tx":1,"ty":1}
                });
                assert!(
                    crate::systems::social_activities::pending_stuck_warp(player, 20_000).is_none()
                );
                assert!(player.save.get("svStuckRecovery").is_none());
            }
        }
    }
}
