//! Public TruyenTong module #135 and the UI's ten-second stuck recovery.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{add_stones, push_player_state};
use serde_json::{json, Value};

fn error(why: &str) -> Value {
    json!({"ok":false,"why":why})
}
fn permitted(p: &OnlinePlayer, now: i64) -> Result<(), Value> {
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
        // Room instances keep their own spawn; recovery never exits an activity.
        let spawn = state
            .find_map_def(&p.map_id)
            .and_then(|m| m.get("spawn").cloned())?;
        if !spawn["tx"].is_number() || !spawn["ty"].is_number() {
            return Some(error("Bản đồ không có điểm an toàn."));
        }
        p.save["svStuckRecovery"] = json!({"until":now.saturating_add(10_000),"map":p.map_id,"ep":p.map_epoch,"x":p.x,"y":p.y,"hp":p.hp,"spawn":spawn});
        return Some(json!({"ok":true,"giay":10}));
    }
    // These are the exact two pads, ellipse, fee and destinations in module #135.
    let (source_x, source_y, map, tx, ty) = match p.map_id.as_str() {
        "tan_vien" => (31.5 * 32.0, 12.5 * 32.0, "bat_quai_thach_phan", 33, 23),
        "bat_quai_thach_phan" => (33.5 * 32.0, 23.5 * 32.0, "tan_vien", 31, 12),
        _ => return Some(error("Ở đây không có Truyền Tống Trận.")),
    };
    if !p.x.is_finite()
        || !p.y.is_finite()
        || (p.x - source_x).powi(2) + (1.4 * (p.y - source_y)).powi(2) > 56.0_f64.powi(2)
    {
        return Some(error("Hãy đứng trong Truyền Tống Trận."));
    }
    if p.save["stones"].as_i64().unwrap_or(0) < 10 {
        return Some(error("Cần 10 Linh Thạch."));
    }
    if let Some(why) = super::map_entry_error(state, &p.save, map, now) {
        return Some(error(&why));
    }
    add_stones(&mut p.save, -10);
    push_player_state(p, cmd, None);
    Some(
        json!({"ok":true,"cost":10,"stones":p.save["stones"],"_serverWarp":{"map":map,"tx":tx,"ty":ty}}),
    )
}

pub(super) fn pending_stuck(p: &mut OnlinePlayer, now: i64) -> Option<Value> {
    let pending = p
        .save
        .get("svStuckRecovery")
        .filter(|v| v.is_object())?
        .clone();
    let canceled = p.downed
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
        assert_eq!(
            reply["_serverWarp"],
            json!({"map":"bat_quai_thach_phan","tx":33,"ty":23})
        );
        assert_eq!(p.save["stones"], before["stones"].as_i64().unwrap() - 10);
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
}
