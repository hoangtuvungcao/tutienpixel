//! Public enemy controls that need more than the legacy shared stun timer.
//!
//! The ledger is room-owned so native activity enemies and ordinary map enemies
//! can use the same controls without extending every EnemyInstance literal.
use super::*;

fn key(target: &str, kind: &str) -> String {
    format!("enemy_control:{target}:{kind}")
}

fn active<'a>(room: &'a MapRoom, target: &str, kind: &str, now: i64) -> Option<&'a Value> {
    room.combat_effects
        .get(&key(target, kind))
        .filter(|fx| fx["until"].as_i64().unwrap_or(0) > now)
}

fn deadline(now: i64, seconds: f64) -> i64 {
    now.saturating_add((seconds.max(0.0) * 1000.0) as i64)
}

/// Apply before the caller borrows the enemy for its ordinary status match.
///
/// Returns true for controls completely handled here, including immune targets.
/// Ordinary stun/freeze return false, but first preserve their independent
/// deadline so waking from sleep cannot remove a subsequently applied stun.
pub(super) fn apply(
    room: &mut MapRoom,
    owner: &str,
    target: &str,
    kind: &str,
    duration: f64,
    now: i64,
) -> bool {
    let handled = matches!(kind, "root" | "fear" | "me" | "ngu");
    if !handled && !matches!(kind, "stun" | "freeze") {
        return false;
    }
    let sleep_key = key(target, "ngu");
    if let Some(stale) = room
        .combat_effects
        .get(&sleep_key)
        .filter(|fx| fx["until"].as_i64().unwrap_or(0) <= now)
        .cloned()
    {
        room.combat_effects.remove(&sleep_key);
        expire(room, &stale, now);
    }
    let Some(enemy) = room.enemies.get(target) else {
        return false;
    };
    if enemy.dead || !duration.is_finite() || duration <= 0.0 {
        return handled;
    }
    if !handled {
        if let Some(sleep) = room.combat_effects.get_mut(&key(target, "ngu")) {
            if sleep["until"].as_i64().unwrap_or(0) > now {
                sleep["stunUntil"] = json!(sleep["stunUntil"]
                    .as_i64()
                    .unwrap_or(now)
                    .max(deadline(now, duration)));
            }
        }
        return false;
    }
    // The public applyEffect permits rooting bosses, but fear/charm/sleep also
    // ignore elite enemies identified by their public display-name family.
    if kind != "root" && (enemy.is_boss || enemy.name.contains("Yêu Thú Cấp")) {
        return true;
    }
    let (anchor_x, anchor_y, epoch) = room
        .players
        .get(owner)
        .map(|p| (p.x, p.y, p.map_epoch))
        .unwrap_or((enemy.x, enemy.y, 0));
    let old = active(room, target, kind, now);
    let until = deadline(now, duration).max(old.and_then(|fx| fx["until"].as_i64()).unwrap_or(now));
    let stun_until = old
        .and_then(|fx| fx["stunUntil"].as_i64())
        .unwrap_or_else(|| deadline(now, enemy.stun_t));
    let mut fx = json!({
        "kind":"enemy_status", "status":kind, "ownerId":owner,
        "ep":epoch, "targetId":target, "until":until
    });
    if kind == "me" {
        // Reapplying charm refreshes the anchor even when its shorter duration
        // does not extend the existing timer, matching public applyEffect.
        fx["mx"] = json!(anchor_x);
        fx["my"] = json!(anchor_y);
    } else if kind == "ngu" {
        fx["stunUntil"] = json!(stun_until);
        if let Some(enemy) = room.enemies.get_mut(target) {
            enemy.stun_t = enemy.stun_t.max((until - now) as f64 / 1000.0);
        }
    }
    room.combat_effects.insert(key(target, kind), fx);
    true
}

/// Call only after accepting a positive damage hit, before applying its effect.
/// Sleep supplies the shared stun timer temporarily; ordinary stuns retain
/// their own absolute deadline, including any applied after sleep began.
pub(crate) fn wake_positive(room: &mut MapRoom, target: &str, now: i64) {
    let Some(sleep) = room.combat_effects.remove(&key(target, "ngu")) else {
        return;
    };
    restore_stun(room, target, &sleep, now);
}

/// Reconcile a sleep ledger that the effect ticker has already removed.
/// Absolute deadlines also expire sleep correctly after a stalled world tick.
pub(crate) fn expire(room: &mut MapRoom, fx: &Value, now: i64) {
    if fx["kind"] == "enemy_status"
        && fx["status"] == "ngu"
        && fx["until"].as_i64().unwrap_or(0) <= now
    {
        if let Some(target) = fx["targetId"].as_str() {
            restore_stun(room, target, fx, now);
        }
    }
}

fn restore_stun(room: &mut MapRoom, target: &str, sleep: &Value, now: i64) {
    if let Some(enemy) = room.enemies.get_mut(target) {
        enemy.stun_t = sleep["stunUntil"]
            .as_i64()
            .unwrap_or(now)
            .saturating_sub(now)
            .max(0) as f64
            / 1000.0;
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct EnemyMotion {
    /// Root prevents ordinary walking/pounce starts, but does not prevent hits.
    pub rooted: bool,
    /// Charm/fear cancel ordinary attack/telegraph AI even while rooted.
    pub suppress_attacks: bool,
    /// Requested destination; the caller still applies map/wall collision.
    pub forced: Option<(f64, f64)>,
    /// Distance for ordinary movement this frame, including slow and root.
    pub step: f64,
}

/// Inspect one enemy before a mutable AI pass. Pass its BASE speed: this helper
/// applies active ledger slow, the legacy slow fallback, and root itself.
#[allow(clippy::too_many_arguments)]
pub(crate) fn motion(
    room: &MapRoom,
    target: &str,
    x: f64,
    y: f64,
    speed: f64,
    home_x: f64,
    home_y: f64,
    aggro_xy: Option<(f64, f64)>,
    now: i64,
    dt: f64,
) -> EnemyMotion {
    let rooted = active(room, target, "root", now).is_some();
    let mut result = EnemyMotion {
        rooted,
        ..Default::default()
    };
    // The absolute sleep deadline is authoritative if a native AI's floating
    // stun timer reaches zero slightly before its ledger deadline.
    if active(room, target, "ngu", now).is_some() {
        result.suppress_attacks = true;
        result.forced = Some((x, y));
        return result;
    }
    let mut slow = None::<f64>;
    for fx in room.combat_effects.values().filter(|fx| {
        fx["kind"] == "enemy_status"
            && fx["status"] == "slow"
            && fx["targetId"].as_str() == Some(target)
            && fx["until"].as_i64().unwrap_or(0) > now
    }) {
        if let Some(mult) = fx["mult"].as_f64().filter(|v| v.is_finite()) {
            slow = Some(slow.unwrap_or(1.0).min(mult.clamp(0.0, 1.0)));
        }
    }
    let slow = slow.unwrap_or_else(|| {
        if room.enemies.get(target).is_some_and(|e| e.slow_t > 0.0) {
            0.5
        } else {
            1.0
        }
    });
    let step = if rooted || !speed.is_finite() || !dt.is_finite() {
        0.0
    } else {
        speed.max(0.0) * dt.max(0.0) * slow
    };
    result.step = step;
    if let Some(charm) = active(room, target, "me", now) {
        let dx = charm["mx"].as_f64().unwrap_or(x) - x;
        let dy = charm["my"].as_f64().unwrap_or(y) - y;
        let distance = dx.hypot(dy);
        result.suppress_attacks = true;
        result.forced = Some(if distance > 18.0 {
            (x + dx / distance * step, y + dy / distance * step)
        } else {
            (x, y)
        });
    } else if active(room, target, "fear", now).is_some() {
        // Public fear only takes over AI while its player target is alive;
        // callers omit downed/invalid targets from aggro_xy.
        if let Some((tx, ty)) = aggro_xy {
            let (mut dx, mut dy) = (x - tx, y - ty);
            let mut distance = dx.hypot(dy);
            if distance < 0.5 {
                dx = x - home_x;
                if dx == 0.0 {
                    dx = 1.0;
                }
                dy = y - home_y;
                distance = dx.hypot(dy);
            }
            result.suppress_attacks = true;
            result.forced = Some((x + dx / distance * step, y + dy / distance * step));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use tokio::sync::RwLock;

    fn fixture() -> (Arc<RwLock<MapRoom>>, String) {
        let state = test_support::state();
        let room = state.get_or_create_room("thanh_truc_lam", 1);
        let target;
        {
            let mut room = room.try_write().unwrap();
            let mut enemy = room.enemies.values().next().unwrap().clone();
            enemy.dead = false;
            enemy.is_boss = false;
            enemy.name = "Quái thử".into();
            enemy.x = 100.0;
            enemy.y = 100.0;
            enemy.stun_t = 0.0;
            enemy.slow_t = 0.0;
            target = enemy.id.clone();
            room.enemies.clear();
            room.enemies.insert(target.clone(), enemy);
            let mut owner = test_support::player(&state);
            owner.id = "controller".into();
            owner.x = 0.0;
            owner.y = 100.0;
            room.players.insert(owner.id.clone(), owner);
        }
        (room, target)
    }

    #[tokio::test]
    async fn enemy_controls_root_stops_movement_without_suppressing_attacks() {
        let (room, target) = fixture();
        let mut room = room.write().await;
        assert!(apply(&mut room, "controller", &target, "root", 3.0, 1000));
        assert_eq!(room.enemies[&target].stun_t, 0.0);
        let m = motion(
            &room,
            &target,
            100.0,
            100.0,
            80.0,
            0.0,
            0.0,
            Some((110.0, 100.0)),
            1500,
            0.5,
        );
        assert!(m.rooted);
        assert!(!m.suppress_attacks);
        assert_eq!(m.forced, None);
        assert!(!motion(&room, &target, 100.0, 100.0, 80.0, 0.0, 0.0, None, 4000, 0.5).rooted);
    }

    #[tokio::test]
    async fn enemy_controls_charm_keeps_cast_anchor_and_stops_inside_eighteen_pixels() {
        let (room, target) = fixture();
        let mut room = room.write().await;
        apply(&mut room, "controller", &target, "me", 3.0, 1000);
        room.players.get_mut("controller").unwrap().x = 500.0;
        let m = motion(
            &room,
            &target,
            100.0,
            100.0,
            80.0,
            0.0,
            0.0,
            Some((500.0, 100.0)),
            1500,
            0.5,
        );
        assert!(m.suppress_attacks);
        assert_eq!(m.forced, Some((60.0, 100.0)));
        assert_eq!(
            motion(&room, &target, 15.0, 100.0, 80.0, 0.0, 0.0, None, 1500, 0.5).forced,
            Some((15.0, 100.0))
        );
        apply(&mut room, "controller", &target, "me", 0.5, 1500);
        assert_eq!(
            active(&room, &target, "me", 2500).unwrap()["mx"],
            json!(500.0)
        );
    }

    #[tokio::test]
    async fn enemy_controls_fear_respects_slow_root_and_home_fallback() {
        let (room, target) = fixture();
        let mut room = room.write().await;
        apply(&mut room, "controller", &target, "fear", 3.0, 1000);
        room.combat_effects.insert("enemy_slow:test".into(), json!({"kind":"enemy_status","status":"slow","targetId":target,"mult":0.25,"until":4000}));
        let m = motion(
            &room,
            &target,
            100.0,
            100.0,
            80.0,
            0.0,
            100.0,
            Some((200.0, 100.0)),
            1500,
            0.5,
        );
        assert_eq!(m.forced, Some((90.0, 100.0)));
        assert_eq!(m.step, 10.0);
        assert!(m.suppress_attacks);
        let fallback = motion(
            &room,
            &target,
            100.0,
            100.0,
            80.0,
            100.0,
            100.0,
            Some((100.0, 100.0)),
            1500,
            0.5,
        );
        assert_eq!(fallback.forced, Some((110.0, 100.0)));
        apply(&mut room, "controller", &target, "root", 1.0, 1500);
        let rooted = motion(
            &room,
            &target,
            100.0,
            100.0,
            80.0,
            0.0,
            100.0,
            Some((200.0, 100.0)),
            1500,
            0.5,
        );
        assert_eq!(rooted.forced, Some((100.0, 100.0)));
        assert!(rooted.suppress_attacks);
        assert_eq!(rooted.step, 0.0);
    }

    #[tokio::test]
    async fn enemy_controls_boss_and_elite_immunity_still_permits_root() {
        let (room, target) = fixture();
        let mut room = room.write().await;
        for boss in [true, false] {
            let enemy = room.enemies.get_mut(&target).unwrap();
            enemy.is_boss = boss;
            enemy.name = if boss { "Boss" } else { "Yêu Thú Cấp 7" }.into();
            for kind in ["fear", "me", "ngu"] {
                assert!(apply(&mut room, "controller", &target, kind, 3.0, 1000));
                assert!(active(&room, &target, kind, 1000).is_none());
            }
            assert_eq!(room.enemies[&target].stun_t, 0.0);
            assert!(apply(&mut room, "controller", &target, "root", 3.0, 1000));
            assert!(active(&room, &target, "root", 1000).is_some());
        }
    }

    #[tokio::test]
    async fn enemy_controls_sleep_wake_preserves_existing_and_later_stuns() {
        let (room, target) = fixture();
        let mut room = room.write().await;
        room.enemies.get_mut(&target).unwrap().stun_t = 3.0;
        apply(&mut room, "controller", &target, "ngu", 5.0, 1000);
        assert_eq!(room.enemies[&target].stun_t, 5.0);
        room.enemies.get_mut(&target).unwrap().stun_t = 0.0;
        let sleeping = motion(
            &room, &target, 100.0, 100.0, 80.0, 0.0, 0.0, None, 1500, 0.5,
        );
        assert!(sleeping.suppress_attacks);
        assert_eq!(sleeping.forced, Some((100.0, 100.0)));
        wake_positive(&mut room, &target, 2000);
        assert_eq!(room.enemies[&target].stun_t, 2.0);
        apply(&mut room, "controller", &target, "ngu", 5.0, 2000);
        assert!(!apply(&mut room, "controller", &target, "stun", 4.0, 3000));
        // The ordinary status caller still owns its shared-timer assignment.
        room.enemies.get_mut(&target).unwrap().stun_t = 4.0;
        assert!(!apply(
            &mut room,
            "controller",
            &target,
            "freeze",
            1.0,
            3500
        ));
        apply(&mut room, "controller", &target, "ngu", 1.0, 4000);
        wake_positive(&mut room, &target, 4500);
        assert_eq!(room.enemies[&target].stun_t, 2.5);
        assert!(active(&room, &target, "ngu", 4500).is_none());
        wake_positive(&mut room, &target, 4600);
        assert_eq!(room.enemies[&target].stun_t, 2.5);

        // A stalled world must expire sleep by wall clock, rather than leaving
        // the shared floating timer asleep for another five seconds.
        room.enemies.get_mut(&target).unwrap().stun_t = 1.0;
        apply(&mut room, "controller", &target, "ngu", 5.0, 10_000);
        let expired = room.combat_effects.remove(&key(&target, "ngu")).unwrap();
        expire(&mut room, &expired, 16_000);
        assert_eq!(room.enemies[&target].stun_t, 0.0);

        apply(&mut room, "controller", &target, "ngu", 5.0, 20_000);
        assert!(!apply(
            &mut room,
            "controller",
            &target,
            "stun",
            3.0,
            26_000
        ));
        room.enemies.get_mut(&target).unwrap().stun_t = 3.0;
        wake_positive(&mut room, &target, 27_000);
        assert_eq!(room.enemies[&target].stun_t, 3.0);
    }
}
