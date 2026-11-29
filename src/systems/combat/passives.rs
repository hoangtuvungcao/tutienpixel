//! Public deterministic passive rules. Runtime is server-owned, epoch-scoped,
//! and cleared with the other combat statuses on downing or map departure.
use super::*;

const RUNTIME: &str = "passiveRuntime";

/// Observation history still advances on every staged tick, but need not force
/// a durable account transaction by itself. Rewards, resource schedules,
/// cooldowns, status lifetimes and unknown fields always remain durable.
#[cfg(test)]
pub(super) fn same_durable_progress(left: &Value, right: &Value) -> bool {
    same_durable_save(left, right, false)
}

/// An unequipped Tu Linh phase cannot grant resources. Keep its exact phase in
/// the live room for a later equip, but do not commit an otherwise idle tick
/// solely to advance it. Both sides use the canonical selection/realm rules;
/// equipping, unequipping and all active schedules remain fully durable.
pub(super) fn same_durable_player_progress(
    state: &AppState,
    left: &OnlinePlayer,
    right: &OnlinePlayer,
) -> bool {
    let phase_changed = left.save[COMBAT_STATUS][RUNTIME]["tuLinhNext"]
        != right.save[COMBAT_STATUS][RUNTIME]["tuLinhNext"];
    let ignore_inactive_phase =
        phase_changed && !active(state, left, "tu_linh") && !active(state, right, "tu_linh");
    same_durable_save(&left.save, &right.save, ignore_inactive_phase)
}

fn same_durable_save(left: &Value, right: &Value, ignore_inactive_phase: bool) -> bool {
    let (Some(left), Some(right)) = (left.as_object(), right.as_object()) else {
        return left == right;
    };
    left.len() - usize::from(left.contains_key("_serverRuntime"))
        == right.len() - usize::from(right.contains_key("_serverRuntime"))
        && left.iter().all(|(key, value)| {
            if key == "_serverRuntime" {
                // OnlinePlayer::persisted_save overwrites this exact root key.
                true
            } else if key == COMBAT_STATUS {
                right
                    .get(key)
                    .is_some_and(|other| same_combat_progress(value, other, ignore_inactive_phase))
            } else {
                right.get(key) == Some(value)
            }
        })
}

fn same_combat_progress(left: &Value, right: &Value, ignore_inactive_phase: bool) -> bool {
    let (Some(left), Some(right)) = (left.as_object(), right.as_object()) else {
        return left == right;
    };
    left.len() == right.len()
        && left.iter().all(|(key, value)| {
            if key == RUNTIME {
                right
                    .get(key)
                    .is_some_and(|other| same_passive_progress(value, other, ignore_inactive_phase))
            } else {
                right.get(key) == Some(value)
            }
        })
}

fn same_passive_progress(left: &Value, right: &Value, ignore_inactive_phase: bool) -> bool {
    let (Some(left), Some(right)) = (left.as_object(), right.as_object()) else {
        return left == right;
    };
    let observation = |key: &str| {
        matches!(key, "lastTick" | "x" | "y" | "observedAt" | "stillSince")
            || (ignore_inactive_phase && key == "tuLinhNext")
    };
    left.keys().filter(|key| !observation(key)).count()
        == right.keys().filter(|key| !observation(key)).count()
        && left
            .iter()
            .all(|(key, value)| observation(key) || right.get(key) == Some(value))
}

pub(super) fn active(state: &AppState, p: &OnlinePlayer, id: &str) -> bool {
    !p.downed
        && !crate::systems::tournament::is_spectator(p)
        // An explicit loadout cannot equip an ID it does not contain. Reject
        // that common case before resolving ownership/realm for every passive;
        // positive matches still use the canonical first-five selection below.
        && p.save["flags"]["bi_dong_chon"]
            .as_array()
            .is_none_or(|selected| selected.iter().any(|entry| entry.as_str() == Some(id)))
        && crate::systems::cultivation::equipped_passive_skills(state, &p.save)
            .iter()
            .any(|known| known == id)
}

fn def<'a>(state: &'a AppState, p: &OnlinePlayer, id: &str) -> Option<&'a Value> {
    active(state, p, id).then(|| &state.game_data["Skills_PASSIVES"][id])
}

fn runtime_value(p: &OnlinePlayer, key: &str) -> Value {
    let runtime = &p.save[COMBAT_STATUS][RUNTIME];
    if runtime["ep"].as_u64() == Some(p.map_epoch as u64) {
        runtime[key].clone()
    } else {
        Value::Null
    }
}

fn set_runtime(p: &mut OnlinePlayer, key: &str, value: Value) {
    if !p.save[COMBAT_STATUS].is_object() {
        p.save[COMBAT_STATUS] = json!({});
    }
    if p.save[COMBAT_STATUS][RUNTIME]["ep"].as_u64() != Some(p.map_epoch as u64) {
        p.save[COMBAT_STATUS][RUNTIME] = json!({"ep":p.map_epoch,"until":i64::MAX});
    }
    p.save[COMBAT_STATUS][RUNTIME][key] = value;
}

fn cooldown_ready(p: &OnlinePlayer, id: &str, now: i64) -> bool {
    runtime_value(p, &format!("cd:{id}")).as_i64().unwrap_or(0) <= now
}

fn start_cooldown(p: &mut OnlinePlayer, id: &str, seconds: f64, now: i64) {
    set_runtime(
        p,
        &format!("cd:{id}"),
        json!(now.saturating_add((seconds.max(0.0) * 1000.0) as i64)),
    );
}

fn spend(p: &mut OnlinePlayer, rule: &Value) -> bool {
    let cost = number(rule, "sp").max(0.0);
    if !p.sp.is_finite() || p.sp + 0.000_001 < cost {
        return false;
    }
    p.sp = (p.sp - cost).max(0.0);
    true
}

pub(super) fn send_vitals(p: &OnlinePlayer) {
    send_to_player(
        p,
        &json!({"op":"you","hp":p.hp.round(),"mp":p.mp.round(),"sp":p.sp.round(),"bp":p.bp.round()}),
    );
}

fn fx(p: &OnlinePlayer, id: &str, extra: Value, observer_fx: &mut Vec<Value>) {
    let mut packet = json!({"op":"act","id":p.id,"k":"bi_dong","s":id});
    if let Some(fields) = extra.as_object() {
        for (key, value) in fields {
            packet[key] = value.clone();
        }
    }
    send_to_player(p, &packet);
    observer_fx.push(packet);
}

/// Forward an already-authoritative event exactly once to the other players in
/// the current locked room. The stack-local sink never enters a persisted save.
pub(super) fn fanout(state: Option<&AppState>, room: &MapRoom, observer_fx: Vec<Value>, now: i64) {
    for packet in observer_fx {
        let owner = packet["id"].as_str().unwrap_or("");
        let text = packet.to_string();
        for p in room
            .players
            .values()
            .filter(|p| p.id != owner && combat_actor_visible_to(state, room, &p.id, owner, now))
        {
            let _ = p.tx.send(text.clone());
        }
    }
}

/// Public giamSatThuong runs before form shields, talismans, BP and HP.
pub(super) fn reduce_damage(
    state: &AppState,
    p: &mut OnlinePlayer,
    raw: f64,
    over_time: bool,
    now: i64,
    observer_fx: &mut Vec<Value>,
) -> f64 {
    let mut damage = raw;
    if runtime_value(p, "hoTamUntil").as_i64().unwrap_or(0) > now {
        damage *=
            1.0 - number(&state.game_data["Skills_PASSIVES"]["ho_tam"], "reduce").clamp(0.0, 1.0);
    }
    if let Some(rule) = def(state, p, "ma_khi") {
        if !over_time && p.hp_max > 0.0 && raw >= p.hp_max * number(rule, "heavy") {
            if runtime_value(p, "maKhiUntil").as_i64().unwrap_or(0) > now && spend(p, rule) {
                let blocked = damage * number(rule, "reduce").clamp(0.0, 1.0);
                damage -= blocked;
                fx(p, "ma_khi", json!({"w":blocked.round()}), observer_fx);
            }
            set_runtime(
                p,
                "maKhiUntil",
                json!(now.saturating_add((number(rule, "window") * 1000.0) as i64)),
            );
        }
    }
    if (damage - raw).abs() > f64::EPSILON {
        damage.round().max(0.0)
    } else {
        raw
    }
}

/// Only the first available health defense fires, after BP absorption.
/// Return (remaining HP damage, healing to apply after the hit, passive ID).
pub(super) fn health_defense(
    state: &AppState,
    p: &mut OnlinePlayer,
    damage: f64,
    now: i64,
) -> (f64, f64, Option<&'static str>) {
    if damage <= 0.0 {
        return (damage, 0.0, None);
    }
    for id in ["kim_quang_chao", "moc_xuan"] {
        let Some(rule) = def(state, p, id) else {
            continue;
        };
        if !cooldown_ready(p, id, now) || !spend(p, rule) {
            continue;
        }
        start_cooldown(p, id, number(rule, "cooldown"), now);
        let amount = (p.skill_power * number(rule, "amountCoef"))
            .round()
            .max(1.0);
        return if rule["kind"] == "shield" {
            (
                damage
                    - (amount * effects::shield_healing_multiplier(p, now))
                        .round()
                        .min(damage),
                0.0,
                Some(id),
            )
        } else {
            (damage, amount, Some(id))
        };
    }
    (damage, 0.0, None)
}

pub(super) fn health_defense_fx(
    p: &OnlinePlayer,
    id: &str,
    blocked: f64,
    healed: f64,
    observer_fx: &mut Vec<Value>,
) {
    if blocked > 0.0 || healed > 0.0 {
        fx(
            p,
            id,
            json!({"w":blocked.round(),"g":healed.round()}),
            observer_fx,
        );
    }
}

pub(super) fn after_damage(
    state: &AppState,
    p: &mut OnlinePlayer,
    now: i64,
    observer_fx: &mut Vec<Value>,
) {
    let Some(rule) = def(state, p, "ho_tam") else {
        return;
    };
    if p.hp <= 0.0
        || p.hp_max <= 0.0
        || p.hp >= p.hp_max * number(rule, "below")
        || runtime_value(p, "hoTamUntil").as_i64().unwrap_or(0) > now
        || !cooldown_ready(p, "ho_tam", now)
        || !spend(p, rule)
    {
        return;
    }
    set_runtime(
        p,
        "hoTamUntil",
        json!(now.saturating_add((number(rule, "time") * 1000.0) as i64)),
    );
    start_cooldown(p, "ho_tam", number(rule, "cooldown"), now);
    fx(p, "ho_tam", json!({}), observer_fx);
}

pub(super) fn control_duration(
    state: &AppState,
    p: &mut OnlinePlayer,
    duration: f64,
    now: i64,
    observer_fx: &mut Vec<Value>,
) -> f64 {
    let Some(rule) = def(state, p, "bang_tam") else {
        return duration;
    };
    if cooldown_ready(p, "bang_tam", now) {
        if !spend(p, rule) {
            return duration;
        }
        start_cooldown(p, "bang_tam", number(rule, "cooldown"), now);
        fx(p, "bang_tam", json!({}), observer_fx);
        send_vitals(p);
    }
    duration * (1.0 - number(rule, "reduce").clamp(0.0, 1.0))
}

pub(super) fn movement_bonus(state: &AppState, p: &OnlinePlayer) -> f64 {
    if p.fly == 0 {
        def(state, p, "phong_hanh")
            .map(|rule| 1.0 + number(rule, "speed").max(0.0))
            .unwrap_or(1.0)
    } else {
        1.0
    }
}

/// No client timestamp or offline catch-up can produce periodic resources.
pub(super) fn tick_player(
    state: &AppState,
    p: &mut OnlinePlayer,
    now: i64,
    observer_fx: &mut Vec<Value>,
) -> bool {
    if p.downed || crate::systems::tournament::is_spectator(p) {
        return false;
    }
    let previous = runtime_value(p, "lastTick").as_i64();
    let fresh = previous.is_none_or(|at| now < at || now.saturating_sub(at) > 1000);
    if runtime_value(p, "observedAt").is_null() {
        set_runtime(p, "observedAt", json!(now));
    }
    set_runtime(p, "lastTick", json!(now));
    let previous_x = runtime_value(p, "x").as_f64();
    let previous_y = runtime_value(p, "y").as_f64();
    let stationary = !fresh
        && previous_x.is_some_and(|x| (p.x - x).abs() < 0.5)
        && previous_y.is_some_and(|y| (p.y - y).abs() < 0.5);
    set_runtime(p, "x", json!(p.x));
    set_runtime(p, "y", json!(p.y));
    if !stationary || runtime_value(p, "stillSince").is_null() {
        set_runtime(p, "stillSince", json!(now));
    }
    if fresh || runtime_value(p, "tuLinhNext").is_null() {
        let interval = number(&state.game_data["Skills_PASSIVES"]["tu_linh"], "every");
        set_runtime(
            p,
            "tuLinhNext",
            json!(now.saturating_add((interval * 1000.0) as i64)),
        );
    }
    let mut changed = false;
    if runtime_value(p, "tuLinhNext")
        .as_i64()
        .is_some_and(|next| now >= next)
    {
        let rule = &state.game_data["Skills_PASSIVES"]["tu_linh"];
        set_runtime(
            p,
            "tuLinhNext",
            json!(now.saturating_add((number(rule, "every") * 1000.0) as i64)),
        );
        let amount = (p.mp_max * number(rule, "pct"))
            .round()
            .max(0.0)
            .min((p.mp_max - p.mp).max(0.0));
        if amount > 0.0 && active(state, p, "tu_linh") && spend(p, rule) {
            p.mp += amount;
            fx(p, "tu_linh", json!({"m":amount}), observer_fx);
            changed = true;
        }
    }
    if let Some(rule) = def(state, p, "tho_thuan") {
        let ready = now.saturating_sub(runtime_value(p, "stillSince").as_i64().unwrap_or(now))
            as f64
            >= number(rule, "still") * 1000.0;
        let shield = &p.save["svTalismanStatus"]["shield"];
        let full = shield["until"].as_i64().unwrap_or(0) > now
            && number(shield, "hp") >= number(rule, "amount");
        if ready && !full && cooldown_ready(p, "tho_thuan", now) && spend(p, rule) {
            effects::give_skill_shield(p, number(rule, "amount"), number(rule, "time"), now);
            start_cooldown(p, "tho_thuan", number(rule, "cooldown"), now);
            set_runtime(p, "stillSince", json!(now));
            fx(
                p,
                "tho_thuan",
                json!({"w":number(rule, "amount")}),
                observer_fx,
            );
            changed = true;
        }
    }
    if changed {
        send_vitals(p);
    }
    changed
}

pub(super) fn spell_cost(
    state: &AppState,
    p: &OnlinePlayer,
    mp: f64,
    sp: f64,
    now: i64,
) -> (f64, f64, bool) {
    let Some(rule) = def(state, p, "tinh_tam") else {
        return (mp, sp, false);
    };
    let last = runtime_value(p, "lastCastAt")
        .as_i64()
        .or_else(|| runtime_value(p, "observedAt").as_i64())
        .unwrap_or(now);
    if now.saturating_sub(last) as f64 >= number(rule, "idle") * 1000.0 {
        let discount = 1.0 - number(rule, "discount").clamp(0.0, 1.0);
        let reduced_mp = (mp * discount).round();
        let reduced_sp = (sp * discount).round() + number(rule, "sp");
        if p.mp + 0.000_001 >= reduced_mp && p.sp + 0.000_001 >= reduced_sp {
            return (reduced_mp, reduced_sp, true);
        }
    }
    (mp, sp, false)
}

pub(super) fn record_spell(
    p: &mut OnlinePlayer,
    now: i64,
    discounted: bool,
    observer_fx: &mut Vec<Value>,
) {
    set_runtime(p, "lastCastAt", json!(now));
    if discounted {
        fx(p, "tinh_tam", json!({}), observer_fx);
    }
}

pub(super) fn on_monster_kill(
    state: &AppState,
    p: &mut OnlinePlayer,
    now: i64,
    observer_fx: &mut Vec<Value>,
) {
    let Some(rule) = def(state, p, "moc_sinh") else {
        return;
    };
    if p.hp >= p.hp_max && p.mp >= p.mp_max {
        return;
    }
    if !spend(p, rule) {
        return;
    }
    let hp = (p.hp_max * number(rule, "hpPct") * healing_multiplier(p, now))
        .round()
        .max(0.0)
        .min((p.hp_max - p.hp).max(0.0));
    let mp = (p.mp_max * number(rule, "mpPct"))
        .round()
        .max(0.0)
        .min((p.mp_max - p.mp).max(0.0));
    p.hp += hp;
    p.mp += mp;
    fx(p, "moc_sinh", json!({"g":hp,"m":mp}), observer_fx);
    send_vitals(p);
}

pub(super) fn sword_hit(
    state: &AppState,
    p: &mut OnlinePlayer,
    damage: f64,
    now: i64,
    observer_fx: &mut Vec<Value>,
) -> f64 {
    let sword = p.save["equipment"]["vu_khi"]
        .as_str()
        .is_some_and(|id| id.contains("kiem"));
    let Some(rule) = def(state, p, "kiem_y").filter(|_| sword) else {
        set_runtime(p, "swordCount", json!(0));
        return damage;
    };
    let count = if runtime_value(p, "swordUntil").as_i64().unwrap_or(0) > now {
        runtime_value(p, "swordCount").as_u64().unwrap_or(0)
    } else {
        0
    };
    let every = rule["every"].as_u64().unwrap_or(4).max(1);
    let boosted = count >= every - 1 && spend(p, rule);
    set_runtime(
        p,
        "swordCount",
        json!(if boosted { 0 } else { count.saturating_add(1) }),
    );
    set_runtime(
        p,
        "swordUntil",
        json!(now.saturating_add((number(rule, "window") * 1000.0) as i64)),
    );
    if boosted {
        fx(p, "kiem_y", json!({}), observer_fx);
        send_vitals(p);
        (damage * (1.0 + number(rule, "bonus"))).round()
    } else {
        damage
    }
}

pub(super) fn missed_attack(p: &mut OnlinePlayer) {
    if runtime_value(p, "swordCount").as_u64().unwrap_or(0) > 0 {
        set_runtime(p, "swordCount", json!(0));
    }
}

pub(super) fn fire_effect(
    state: &AppState,
    p: &mut OnlinePlayer,
    skill: &Value,
    observer_fx: &mut Vec<Value>,
) -> Value {
    let original = doc_stacks::skill_effect(skill);
    let Some(rule) = def(state, p, "hoa_mach").filter(|_| skill["element"] == "Hỏa") else {
        return original;
    };
    let burns = original
        .as_array()
        .map(|items| items.iter().any(|item| item["kind"] == "burn"))
        .unwrap_or(original["kind"] == "burn");
    let chance = number(rule, "chance").clamp(0.0, 1.0);
    if !burns || chance <= 0.0 || rand::thread_rng().gen::<f64>() >= chance || !spend(p, rule) {
        return original;
    }
    let extend = |effect: &mut Value| {
        if effect["kind"] == "burn" {
            effect["time"] = json!(number(effect, "time") + number(rule, "extra"));
        }
    };
    let mut modified = original;
    if let Some(effects) = modified.as_array_mut() {
        for effect in effects {
            extend(effect);
        }
    } else {
        extend(&mut modified);
    }
    fx(p, "hoa_mach", json!({}), observer_fx);
    send_vitals(p);
    modified
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    fn player(state: &Arc<AppState>, ids: &[&str]) -> OnlinePlayer {
        let mut p = test_support::player(state);
        p.save["realm"] = json!("truc_co_1");
        p.save["flags"]["bi_dong_chon"] = json!(ids);
        for id in ids {
            let book = state.game_data["Skills_PASSIVES"][*id]["book"]
                .as_str()
                .unwrap();
            p.save["flags"]["linhNgo"][book] = json!(1);
        }
        p.skill_power = 10.0;
        enroll_combat_player(state, &p);
        p
    }

    fn progress_save() -> Value {
        json!({
            "exp":12,"stones":30,"bag":{"ore":2},
            "_serverRuntime":{"hp":80},
            "svCombatStatus":{
                "passiveRuntime":{
                    "ep":1,"until":i64::MAX,
                    "lastTick":1000,"x":24,"y":48,"observedAt":100,"stillSince":500,
                    "tuLinhNext":6000,"cd:moc_xuan":8000,"lastCastAt":200,
                    "hoTamUntil":9000,"maKhiUntil":7000,"swordCount":2,"swordUntil":8000,
                    "unknown":13
                },
                "burn":{"until":10000,"dps":5}
            }
        })
    }

    #[test]
    fn passive_progress_ignores_only_whitelisted_observations_and_root_runtime() {
        let before = progress_save();
        assert!(same_durable_progress(&before, &before));
        for key in ["lastTick", "x", "y", "observedAt", "stillSince"] {
            let mut changed = before.clone();
            changed[COMBAT_STATUS][RUNTIME][key] = json!(99999);
            assert!(same_durable_progress(&before, &changed), "{key}");
            assert!(same_durable_progress(&changed, &before), "{key}");
            changed[COMBAT_STATUS][RUNTIME]
                .as_object_mut()
                .unwrap()
                .remove(key);
            assert!(same_durable_progress(&before, &changed), "removed {key}");
            assert!(same_durable_progress(&changed, &before), "added {key}");
        }
        let mut changed = before.clone();
        changed["_serverRuntime"] = json!({"hp":1,"downed":true});
        assert!(same_durable_progress(&before, &changed));
        changed.as_object_mut().unwrap().remove("_serverRuntime");
        assert!(same_durable_progress(&before, &changed));
        assert!(same_durable_progress(&changed, &before));
    }

    #[test]
    fn passive_progress_keeps_timers_rewards_unknown_fields_and_other_paths_durable() {
        let before = progress_save();
        for path in [
            "/exp",
            "/stones",
            "/bag/ore",
            "/svCombatStatus/burn/until",
            "/svCombatStatus/burn/dps",
            "/svCombatStatus/passiveRuntime/ep",
            "/svCombatStatus/passiveRuntime/until",
            "/svCombatStatus/passiveRuntime/tuLinhNext",
            "/svCombatStatus/passiveRuntime/cd:moc_xuan",
            "/svCombatStatus/passiveRuntime/lastCastAt",
            "/svCombatStatus/passiveRuntime/hoTamUntil",
            "/svCombatStatus/passiveRuntime/maKhiUntil",
            "/svCombatStatus/passiveRuntime/swordCount",
            "/svCombatStatus/passiveRuntime/swordUntil",
            "/svCombatStatus/passiveRuntime/unknown",
        ] {
            let mut changed = before.clone();
            *changed.pointer_mut(path).unwrap() = json!(99999);
            assert!(!same_durable_progress(&before, &changed), "{path}");
            assert!(!same_durable_progress(&changed, &before), "{path}");
        }
        for key in ["lastTick", "x", "y", "observedAt", "stillSince"] {
            let mut changed = before.clone();
            changed[key] = json!(1);
            assert!(!same_durable_progress(&before, &changed), "root {key}");
            let mut changed = before.clone();
            changed[COMBAT_STATUS][key] = json!(1);
            assert!(!same_durable_progress(&before, &changed), "status {key}");
        }
        let mut changed = before.clone();
        changed[COMBAT_STATUS][RUNTIME]["_serverRuntime"] = json!({"hp":1});
        assert!(!same_durable_progress(&before, &changed));
        let mut changed = before.clone();
        changed[COMBAT_STATUS][RUNTIME]
            .as_object_mut()
            .unwrap()
            .remove("tuLinhNext");
        assert!(!same_durable_progress(&before, &changed));
        assert!(!same_durable_progress(&changed, &before));
    }

    #[test]
    fn passive_progress_requires_exact_nonobject_shapes() {
        for value in [Value::Null, json!(3), json!([]), json!("runtime")] {
            assert!(same_durable_progress(&value, &value));
            assert!(!same_durable_progress(&value, &json!({})));
            assert!(!same_durable_progress(&json!({}), &value));
            let before = progress_save();
            for path in ["/svCombatStatus", "/svCombatStatus/passiveRuntime"] {
                let mut changed = before.clone();
                *changed.pointer_mut(path).unwrap() = value.clone();
                assert!(!same_durable_progress(&before, &changed), "{path}");
                assert!(!same_durable_progress(&changed, &before), "{path}");
            }
        }
        let before = progress_save();
        let mut changed = before.clone();
        changed[COMBAT_STATUS]
            .as_object_mut()
            .unwrap()
            .remove(RUNTIME);
        assert!(!same_durable_progress(&before, &changed));
    }

    #[test]
    fn passive_inactive_phase_exemption_uses_canonical_selection_on_both_sides() {
        let state = test_support::state();
        let mut before = player(&state, &["tu_linh"]);
        set_runtime(&mut before, "tuLinhNext", json!(6000));
        let shifted = |p: &OnlinePlayer| {
            let mut next = p.clone();
            set_runtime(&mut next, "tuLinhNext", json!(11000));
            next
        };
        assert!(active(&state, &before, "tu_linh"));
        assert!(!same_durable_player_progress(
            &state,
            &before,
            &shifted(&before)
        ));
        before.save["flags"]
            .as_object_mut()
            .unwrap()
            .remove("bi_dong_chon");
        assert!(
            active(&state, &before, "tu_linh"),
            "automatic selection remains durable"
        );
        assert!(!same_durable_player_progress(
            &state,
            &before,
            &shifted(&before)
        ));
        before.save["flags"]["bi_dong_chon"] = json!([]);
        let after = shifted(&before);
        assert!(!active(&state, &before, "tu_linh"));
        assert!(same_durable_player_progress(&state, &before, &after));
        assert!(same_durable_player_progress(&state, &after, &before));

        let mut equipped = after.clone();
        equipped.save["flags"]["bi_dong_chon"] = json!(["tu_linh"]);
        assert!(!same_durable_player_progress(&state, &before, &equipped));
        assert!(!same_durable_player_progress(&state, &equipped, &before));

        let mut locked = equipped.clone();
        locked.save["realm"] = json!("pham_nhan");
        assert!(!active(&state, &locked, "tu_linh"));
        assert!(same_durable_player_progress(
            &state,
            &locked,
            &shifted(&locked)
        ));
        let mut unknown = equipped.clone();
        unknown.save["flags"]["linhNgo"] = json!({});
        assert!(!active(&state, &unknown, "tu_linh"));
        assert!(same_durable_player_progress(
            &state,
            &unknown,
            &shifted(&unknown)
        ));

        for key in ["cd:tu_linh", "hoTamUntil", "unknown"] {
            let mut changed = after.clone();
            set_runtime(&mut changed, key, json!(99999));
            assert!(
                !same_durable_player_progress(&state, &before, &changed),
                "{key}"
            );
        }
        let mut changed = after.clone();
        changed.save["stones"] = json!(99999);
        assert!(!same_durable_player_progress(&state, &before, &changed));
    }

    #[test]
    fn passive_selection_shortcut_preserves_auto_selection_and_first_five_limit() {
        let state = test_support::state();
        let ids = [
            "kim_quang_chao",
            "moc_xuan",
            "tu_linh",
            "ho_tam",
            "phong_hanh",
            "kiem_y",
        ];
        let mut p = player(&state, &ids);
        for id in &ids[..5] {
            assert!(active(&state, &p, id), "selected known passive {id}");
        }
        assert!(!active(&state, &p, ids[5]), "sixth entry stays unequipped");
        p.save["flags"]["bi_dong_chon"] = json!([]);
        assert!(ids.iter().all(|id| !active(&state, &p, id)));
        p.save["flags"]
            .as_object_mut()
            .unwrap()
            .remove("bi_dong_chon");
        for id in &ids[..5] {
            assert!(active(&state, &p, id), "automatic passive {id}");
        }
        assert!(!active(&state, &p, ids[5]));
        p.save["flags"]["bi_dong_chon"] = json!([null, 7, "unknown", "moc_xuan"]);
        assert!(active(&state, &p, "moc_xuan"));
        assert!(!active(&state, &p, "kim_quang_chao"));
    }

    #[test]
    fn passive_selection_shortcut_keeps_cooldowns_and_live_defenses_on_unequip() {
        let state = test_support::state();
        let mut p = player(&state, &["ho_tam", "moc_xuan"]);
        set_runtime(&mut p, "hoTamUntil", json!(9000));
        set_runtime(&mut p, "cd:moc_xuan", json!(8000));
        set_runtime(&mut p, "stillSince", json!(1000));
        p.save["flags"]["bi_dong_chon"] = json!([]);
        let before = p.persisted_save();
        assert!(!active(&state, &p, "ho_tam"));
        assert!(!cooldown_ready(&p, "moc_xuan", 2000));
        let damage = reduce_damage(&state, &mut p, 100.0, false, 2000, &mut Vec::new());
        let reduction = number(&state.game_data["Skills_PASSIVES"]["ho_tam"], "reduce");
        assert_eq!(damage, (100.0 * (1.0 - reduction.clamp(0.0, 1.0))).round());
        assert_eq!(p.persisted_save(), before);
        p.save["flags"]["bi_dong_chon"] = json!(["moc_xuan", "ho_tam"]);
        assert!(active(&state, &p, "moc_xuan"));
        assert!(active(&state, &p, "ho_tam"));
        assert!(!cooldown_ready(&p, "moc_xuan", 2000));
        assert_eq!(runtime_value(&p, "stillSince"), 1000);
        assert_eq!(runtime_value(&p, "hoTamUntil"), 9000);
    }

    fn continuous_ticks(state: &AppState, p: &mut OnlinePlayer, from: i64, to: i64) {
        for now in (from..=to).step_by(500) {
            tick_player(state, p, now, &mut Vec::new());
        }
    }

    fn receiving_player(
        state: &Arc<AppState>,
        ids: &[&str],
        id: &str,
    ) -> (OnlinePlayer, tokio::sync::mpsc::UnboundedReceiver<String>) {
        let mut p = player(state, ids);
        p.id = id.into();
        p.user_id = id.into();
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        enroll_combat_player(state, &p);
        (p, rx)
    }

    fn packets(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
        let mut packets = Vec::new();
        while let Ok(text) = rx.try_recv() {
            packets.push(serde_json::from_str(&text).unwrap());
        }
        packets
    }

    fn passive_packets(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
        packets(rx)
            .into_iter()
            .filter(|packet| packet["op"] == "act" && packet["k"] == "bi_dong")
            .collect()
    }

    fn assert_one_shared_fx(
        own: &mut tokio::sync::mpsc::UnboundedReceiver<String>,
        observer: &mut tokio::sync::mpsc::UnboundedReceiver<String>,
        skill: &str,
    ) {
        let own = passive_packets(own);
        let observed = passive_packets(observer);
        assert_eq!(own.len(), 1, "self should receive one {skill} event");
        assert_eq!(
            observed, own,
            "observer should receive the same {skill} event once"
        );
        assert_eq!(own[0]["s"], skill);
    }

    #[tokio::test]
    async fn passive_runtime_health_defenses_only_charge_after_bp_and_follow_public_priority() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        let mut p = player(&state, &["moc_xuan", "kim_quang_chao"]);
        p.bp = 20.0;
        room.players.insert(p.id.clone(), p);
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                15.0,
                1000,
                false
            ),
            15.0
        );
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.bp, p.sp), (100.0, 5.0, 100.0));
        assert!(runtime_value(p, "cd:kim_quang_chao").is_null());

        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                35.0,
                1100,
                false
            ),
            8.0
        );
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.bp, p.sp), (97.0, 0.0, 99.0));
        assert_eq!(runtime_value(p, "cd:kim_quang_chao"), 6100);
        assert!(runtime_value(p, "cd:moc_xuan").is_null());

        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                10.0,
                1200,
                false
            ),
            10.0
        );
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.sp), (100.0, 98.0));
        assert_eq!(runtime_value(p, "cd:moc_xuan"), 8200);
    }

    #[tokio::test]
    async fn passive_runtime_moc_xuan_heals_before_downing_and_respects_wounds_and_invulnerability()
    {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        let mut p = player(&state, &["moc_xuan"]);
        p.hp = 5.0;
        p.bp = 0.0;
        p.invuln_until_ms = 1500;
        put_status(&mut p, "wound", json!({"until":10000,"heal":0.25}), 1000);
        room.players.insert(p.id.clone(), p);
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                50.0,
                1000,
                false
            ),
            0.0
        );
        assert_eq!(room.players["test-player"].sp, 100.0);
        assert!(runtime_value(&room.players["test-player"], "cd:moc_xuan").is_null());
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                50.0,
                2000,
                false
            ),
            5.0
        );
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.sp, p.downed), (5.0, 99.0, false));
        room.players.get_mut("test-player").unwrap().sp = 0.0;
        damage_player_with_passives(
            &state,
            &mut room,
            "enemy",
            "test-player",
            50.0,
            10000,
            false,
        );
        assert!(room.players["test-player"].downed);
        assert_eq!(room.players["test-player"].save[COMBAT_STATUS], json!({}));
    }

    #[test]
    fn passive_runtime_ma_khi_ignores_dot_and_ho_tam_obeys_threshold_duration_and_cooldown() {
        let state = test_support::state();
        let mut p = player(&state, &["ma_khi"]);
        assert_eq!(
            reduce_damage(&state, &mut p, 20.0, false, 1000, &mut Vec::new()),
            20.0
        );
        assert_eq!(runtime_value(&p, "maKhiUntil"), 16000);
        assert_eq!(
            reduce_damage(&state, &mut p, 20.0, true, 2000, &mut Vec::new()),
            20.0
        );
        assert_eq!(runtime_value(&p, "maKhiUntil"), 16000);
        assert_eq!(
            reduce_damage(&state, &mut p, 20.0, false, 3000, &mut Vec::new()),
            15.0
        );
        assert_eq!(p.sp, 96.0);
        assert_eq!(
            reduce_damage(&state, &mut p, 20.0, false, 19000, &mut Vec::new()),
            20.0
        );
        assert_eq!(p.sp, 96.0);

        let mut p = player(&state, &["ho_tam"]);
        p.hp = 30.0;
        after_damage(&state, &mut p, 1000, &mut Vec::new());
        assert_eq!(p.sp, 100.0);
        p.hp = 29.0;
        after_damage(&state, &mut p, 1000, &mut Vec::new());
        assert_eq!(p.sp, 97.0);
        assert_eq!(
            reduce_damage(&state, &mut p, 20.0, true, 4999, &mut Vec::new()),
            17.0
        );
        assert_eq!(
            reduce_damage(&state, &mut p, 20.0, false, 5000, &mut Vec::new()),
            20.0
        );
        after_damage(&state, &mut p, 5000, &mut Vec::new());
        assert_eq!(p.sp, 97.0);
        after_damage(&state, &mut p, 31000, &mut Vec::new());
        assert_eq!(p.sp, 94.0);
        p.map_epoch += 1;
        assert_eq!(
            reduce_damage(&state, &mut p, 20.0, false, 31001, &mut Vec::new()),
            20.0
        );
    }

    #[tokio::test]
    async fn passive_runtime_bang_tam_charges_once_per_window_after_immunity_check() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        let mut p = player(&state, &["bang_tam"]);
        put_status(&mut p, "immune", json!({"until":2000}), 1000);
        room.players.insert(p.id.clone(), p);
        let root = json!({"kind":"root","time":5});
        apply_status_with_passives(&state, &mut room, "enemy", "test-player", &root, 10.0, 1000);
        assert_eq!(room.players["test-player"].sp, 100.0);
        assert!(!status_active(&room.players["test-player"], "root", 1000));
        apply_status_with_passives(&state, &mut room, "enemy", "test-player", &root, 10.0, 2100);
        assert_eq!(
            room.players["test-player"].save[COMBAT_STATUS]["root"]["until"],
            6100
        );
        assert_eq!(room.players["test-player"].sp, 98.0);
        apply_status_with_passives(
            &state,
            &mut room,
            "enemy",
            "test-player",
            &json!({"kind":"slow","time":10,"mult":0.5}),
            10.0,
            2200,
        );
        assert_eq!(
            room.players["test-player"].save[COMBAT_STATUS]["slow"]["until"],
            10200
        );
        assert_eq!(room.players["test-player"].sp, 98.0);
        apply_status_with_passives(
            &state,
            &mut room,
            "enemy",
            "test-player",
            &json!({"kind":"freeze","time":5}),
            10.0,
            2300,
        );
        assert_eq!(
            room.players["test-player"].save[COMBAT_STATUS]["freeze"]["until"],
            6300
        );
        for kind in ["fear", "me", "ngu", "cam_an"] {
            apply_status_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                &json!({"kind":kind,"time":5}),
                10.0,
                2400,
            );
            assert_eq!(
                room.players["test-player"].save[COMBAT_STATUS][kind]["until"],
                6400
            );
        }
        assert_eq!(room.players["test-player"].sp, 98.0);
        room.players.get_mut("test-player").unwrap().sp = 0.0;
        apply_status_with_passives(
            &state,
            &mut room,
            "enemy",
            "test-player",
            &json!({"kind":"stun","time":5}),
            10.0,
            4000,
        );
        assert_eq!(
            room.players["test-player"].save[COMBAT_STATUS]["stun"]["until"],
            9000
        );
    }

    #[test]
    fn passive_runtime_tu_linh_never_charges_full_or_poor_players_and_does_not_catch_up() {
        let state = test_support::state();
        let mut p = player(&state, &["tu_linh"]);
        p.mp = 98.0;
        continuous_ticks(&state, &mut p, 1000, 5500);
        assert_eq!((p.mp, p.sp), (98.0, 100.0));
        tick_player(&state, &mut p, 6000, &mut Vec::new());
        assert_eq!((p.mp, p.sp), (100.0, 98.0));
        continuous_ticks(&state, &mut p, 6500, 11000);
        assert_eq!((p.mp, p.sp), (100.0, 98.0));
        p.mp = 50.0;
        p.sp = 1.0;
        continuous_ticks(&state, &mut p, 11500, 16000);
        assert_eq!((p.mp, p.sp), (50.0, 1.0));
        p.sp = 100.0;
        tick_player(&state, &mut p, 100000, &mut Vec::new());
        assert_eq!((p.mp, p.sp), (50.0, 100.0));
        assert_eq!(runtime_value(&p, "tuLinhNext"), 105000);
        p.map_epoch += 1;
        tick_player_status(&mut p, 100500);
        tick_player(&state, &mut p, 100500, &mut Vec::new());
        assert_eq!(runtime_value(&p, "tuLinhNext"), 105500);
        assert_eq!((p.mp, p.sp), (50.0, 100.0));
    }

    #[test]
    fn passive_runtime_tho_thuan_requires_stillness_and_preserves_a_stronger_live_shield() {
        let state = test_support::state();
        let mut p = player(&state, &["tho_thuan"]);
        continuous_ticks(&state, &mut p, 1000, 2500);
        assert!(p.save["svTalismanStatus"]["shield"].is_null());
        p.x += 1.0;
        tick_player(&state, &mut p, 3000, &mut Vec::new());
        continuous_ticks(&state, &mut p, 3500, 4500);
        assert_eq!(p.sp, 100.0);
        tick_player(&state, &mut p, 5000, &mut Vec::new());
        assert_eq!(p.save["svTalismanStatus"]["shield"]["hp"], 20.0);
        assert_eq!(p.sp, 96.0);
        effects::give_skill_shield(&mut p, 30.0, 30.0, 5500);
        continuous_ticks(&state, &mut p, 5500, 15000);
        assert_eq!(p.save["svTalismanStatus"]["shield"]["hp"], 30.0);
        assert_eq!(p.sp, 96.0);
        p.save["svTalismanStatus"]["shield"]["hp"] = json!(10);
        tick_player(&state, &mut p, 15500, &mut Vec::new());
        assert_eq!(p.save["svTalismanStatus"]["shield"]["hp"], 20.0);
        assert_eq!(p.sp, 92.0);
    }

    #[test]
    fn passive_runtime_spell_cost_uses_public_affordability_fallback_and_only_success_resets_idle()
    {
        let state = test_support::state();
        let mut p = player(&state, &["tinh_tam"]);
        tick_player(&state, &mut p, 1000, &mut Vec::new());
        assert_eq!(
            spell_cost(&state, &p, 20.0, 10.0, 4999),
            (20.0, 10.0, false)
        );
        assert_eq!(spell_cost(&state, &p, 20.0, 10.0, 5000), (16.0, 11.0, true));
        p.sp = 10.0;
        assert_eq!(
            spell_cost(&state, &p, 20.0, 10.0, 5000),
            (20.0, 10.0, false)
        );
        p.mp = 18.0;
        p.sp = 11.0;
        assert_eq!(spell_cost(&state, &p, 20.0, 10.0, 5000), (16.0, 11.0, true));
        assert!(runtime_value(&p, "lastCastAt").is_null());
        record_spell(&mut p, 5000, true, &mut Vec::new());
        assert_eq!(
            spell_cost(&state, &p, 20.0, 10.0, 5001),
            (20.0, 10.0, false)
        );
    }

    #[test]
    fn passive_runtime_advanced_spell_surcharge_is_rounded_before_tinh_tam_discount() {
        let state = test_support::state();
        for starter in [
            "hoa_cau",
            "phong_nhan",
            "bang_thau",
            "dia_thich",
            "xich_chan",
            "kim_mang",
            "thanh_dang",
            "thuy_tien",
            "loi_xa",
            "ngu_kiem_thuat",
            "dinh_than",
            "kim_chung_trao",
            "su_tu_hong",
            "loi_chuong",
        ] {
            assert_eq!(skill_base_cost(starter, 14.0, 6.0), (14.0, 6.0));
        }
        let (mp, sp) = skill_base_cost("van_kiem_quy_tong", 21.0, 11.0);
        assert_eq!((mp, sp), (25.0, 13.0));
        let mut p = player(&state, &["tinh_tam"]);
        tick_player(&state, &mut p, 1000, &mut Vec::new());
        assert_eq!(spell_cost(&state, &p, mp, sp, 5000), (20.0, 13.0, true));
        assert_eq!(spell_cost(&state, &p, mp, sp, 4999), (25.0, 13.0, false));
    }

    #[tokio::test]
    async fn passive_runtime_invalid_cast_does_not_pay_or_reset_tinh_tam() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        {
            let mut room = room.write().await;
            room.enemies.clear();
            let mut p = player(&state, &["tinh_tam"]);
            p.save["learnedSkills"] = json!(["hoa_cau"]);
            set_runtime(&mut p, "observedAt", json!(AppState::now_ms() - 5000));
            room.players.insert(p.id.clone(), p);
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"hoa_cau","targetId":"missing","ep":1}),
        )
        .await;
        {
            let room = room.read().await;
            let p = &room.players["test-player"];
            assert_eq!((p.mp, p.sp), (100.0, 100.0));
            assert!(runtime_value(p, "lastCastAt").is_null());
        }
        handle_skill(
            &state,
            &room,
            "test-player",
            &json!({"skillId":"hoa_cau","hx":304,"hy":848,"ep":1}),
        )
        .await;
        let room = room.read().await;
        let p = &room.players["test-player"];
        let mp = number(&state.game_data["Skills_DEFS"]["hoa_cau"], "mp");
        let sp = number(&state.game_data["Skills_DEFS"]["hoa_cau"], "sp");
        assert_eq!(
            (p.mp, p.sp),
            (100.0 - (mp * 0.8).round(), 100.0 - (sp * 0.8).round() - 3.0)
        );
        assert!(runtime_value(p, "lastCastAt").as_i64().is_some());
    }

    #[test]
    fn passive_runtime_sword_fourth_connected_hit_respects_misses_timeout_weapon_and_sp() {
        let state = test_support::state();
        let mut p = player(&state, &["kiem_y"]);
        p.save["equipment"]["vu_khi"] = json!("kiem_go");
        for now in [1000, 1500, 2000] {
            assert_eq!(
                sword_hit(&state, &mut p, 100.0, now, &mut Vec::new()),
                100.0
            );
        }
        assert_eq!(p.sp, 100.0);
        assert_eq!(
            sword_hit(&state, &mut p, 100.0, 2500, &mut Vec::new()),
            112.0
        );
        assert_eq!(p.sp, 97.0);
        for now in [3000, 3500, 4000] {
            sword_hit(&state, &mut p, 100.0, now, &mut Vec::new());
        }
        missed_attack(&mut p);
        assert_eq!(
            sword_hit(&state, &mut p, 100.0, 4500, &mut Vec::new()),
            100.0
        );
        for now in [5000, 5500] {
            sword_hit(&state, &mut p, 100.0, now, &mut Vec::new());
        }
        assert_eq!(
            sword_hit(&state, &mut p, 100.0, 9000, &mut Vec::new()),
            100.0
        );
        p.save["equipment"]["vu_khi"] = json!("dao_go");
        sword_hit(&state, &mut p, 100.0, 9500, &mut Vec::new());
        assert_eq!(runtime_value(&p, "swordCount"), 0);
        p.save["equipment"]["vu_khi"] = json!("kiem_go");
        for now in [10000, 10500, 11000] {
            sword_hit(&state, &mut p, 100.0, now, &mut Vec::new());
        }
        p.sp = 2.0;
        assert_eq!(
            sword_hit(&state, &mut p, 100.0, 11500, &mut Vec::new()),
            100.0
        );
        assert_eq!(p.sp, 2.0);
        p.sp = 3.0;
        assert_eq!(
            sword_hit(&state, &mut p, 100.0, 12000, &mut Vec::new()),
            112.0
        );
        assert_eq!(p.sp, 0.0);
    }

    #[test]
    fn passive_runtime_hoa_mach_keeps_unknown_zero_rate_and_extends_only_verified_burns() {
        let mut state = test_support::state();
        let mut p = player(&state, &["hoa_mach"]);
        let skill = json!({"element":"Hỏa","effect":[{"kind":"burn","time":3,"dps":4},{"kind":"slow","time":2,"mult":0.5}]});
        assert_eq!(state.game_data["Skills_PASSIVES"]["hoa_mach"]["chance"], 0);
        assert_eq!(
            fire_effect(&state, &mut p, &skill, &mut Vec::new()),
            skill["effect"]
        );
        assert_eq!(p.sp, 100.0);
        // A trusted catalog fixture proves the hook without inventing a live rate.
        Arc::get_mut(&mut state).unwrap().game_data["Skills_PASSIVES"]["hoa_mach"]["chance"] =
            json!(1);
        let effect = fire_effect(&state, &mut p, &skill, &mut Vec::new());
        assert_eq!(effect[0]["time"], 4.0);
        assert_eq!(effect[1], skill["effect"][1]);
        assert_eq!(p.sp, 97.0);
        let non_fire = json!({"element":"Mộc","effect":skill["effect"]});
        assert_eq!(
            fire_effect(&state, &mut p, &non_fire, &mut Vec::new()),
            non_fire["effect"]
        );
        assert_eq!(p.sp, 97.0);
    }

    #[test]
    fn passive_runtime_phong_hanh_only_boosts_ground_movement_and_locked_or_unequipped_books_do_nothing(
    ) {
        let state = test_support::state();
        let mut p = player(&state, &["phong_hanh"]);
        assert_eq!(movement_multiplier_with_passives(&state, &p, 1000), 1.05);
        p.save["svTalismanStatus"] = json!({"haste":{"mult":1.3,"until":5000}});
        put_status(&mut p, "slow", json!({"until":5000,"mult":0.5}), 1000);
        assert!((movement_multiplier_with_passives(&state, &p, 1000) - 0.6825).abs() < 0.000001);
        p.fly = 1;
        assert_eq!(movement_multiplier_with_passives(&state, &p, 1000), 0.5);
        p.fly = 0;
        p.save["realm"] = json!("pham_nhan");
        assert_eq!(movement_bonus(&state, &p), 1.0);
        p.save["realm"] = json!("truc_co_1");
        p.save["flags"]["bi_dong_chon"] = json!([]);
        assert_eq!(movement_bonus(&state, &p), 1.0);
        p.save["flags"]["bi_dong_chon"] = json!(["phong_hanh"]);
        p.downed = true;
        assert_eq!(movement_bonus(&state, &p), 1.0);
    }

    #[tokio::test]
    async fn passive_runtime_moc_sinh_runs_once_for_a_real_kill_and_not_a_corpse_or_full_player() {
        let state = test_support::state();
        let enemy = state
            .get_or_create_room("thanh_truc_lam", 1)
            .read()
            .await
            .enemies
            .values()
            .next()
            .unwrap()
            .clone();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        room.enemies.clear();
        let mut enemy = enemy;
        enemy.hp = 1.0;
        let enemy_id = enemy.id.clone();
        room.enemies.insert(enemy_id.clone(), enemy);
        let mut p = player(&state, &["moc_sinh"]);
        p.hp = 50.0;
        p.mp = 50.0;
        put_status(
            &mut p,
            "wound",
            json!({"until":AppState::now_ms()+10000,"heal":0.5}),
            AppState::now_ms(),
        );
        room.players.insert(p.id.clone(), p);
        apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 5.0, None).await;
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.mp, p.sp), (52.0, 52.0, 98.0));
        apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 5.0, None).await;
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.mp, p.sp), (52.0, 52.0, 98.0));
        let p = room.players.get_mut("test-player").unwrap();
        p.hp = p.hp_max;
        p.mp = p.mp_max;
        on_monster_kill(&state, p, AppState::now_ms(), &mut Vec::new());
        assert_eq!(p.sp, 98.0);
    }

    #[tokio::test]
    async fn passive_runtime_dot_tick_does_not_arm_or_consume_ma_khi() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        let mut owner = player(&state, &[]);
        owner.id = "owner".into();
        owner.user_id = "owner".into();
        enroll_combat_player(&state, &owner);
        owner.duel_target_id = Some("test-player".into());
        owner.skill_ready_at.insert("_duel".into(), 100000);
        let mut p = player(&state, &["ma_khi"]);
        p.bp = 0.0;
        p.duel_target_id = Some("owner".into());
        p.skill_ready_at.insert("_duel".into(), 100000);
        room.players.insert(owner.id.clone(), owner);
        room.players.insert(p.id.clone(), p);
        apply_status_with_passives(
            &state,
            &mut room,
            "owner",
            "test-player",
            &json!({"kind":"burn","dps":20,"time":3}),
            10.0,
            1000,
        );
        tick_effects(&state, &mut room, 2000).await;
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.sp), (80.0, 100.0));
        assert!(runtime_value(p, "maKhiUntil").is_null());
        damage_player_with_passives(&state, &mut room, "owner", "test-player", 20.0, 2100, false);
        assert_eq!(
            runtime_value(&room.players["test-player"], "maKhiUntil"),
            17100
        );
        tick_effects(&state, &mut room, 3000).await;
        let p = &room.players["test-player"];
        assert_eq!((p.hp, p.sp), (40.0, 100.0));
        assert_eq!(runtime_value(p, "maKhiUntil"), 17100);
    }

    #[tokio::test]
    async fn passive_runtime_observer_damage_and_control_fx_are_once_and_stay_in_the_room() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let other_room = state.get_or_create_room("tan_vien", 2);
        let (mut p, mut own_rx) =
            receiving_player(&state, &["kim_quang_chao", "bang_tam"], "victim");
        p.bp = 0.0;
        let (observer, mut observer_rx) = receiving_player(&state, &[], "observer");
        let (mut elsewhere, mut elsewhere_rx) = receiving_player(&state, &[], "elsewhere");
        elsewhere.khu = 2;
        other_room
            .write()
            .await
            .players
            .insert(elsewhere.id.clone(), elsewhere);
        let mut room = room.write().await;
        room.players.insert(p.id.clone(), p);
        room.players.insert(observer.id.clone(), observer);
        damage_player_with_passives(&state, &mut room, "enemy", "victim", 10.0, 1000, false);
        assert_one_shared_fx(&mut own_rx, &mut observer_rx, "kim_quang_chao");
        assert!(passive_packets(&mut elsewhere_rx).is_empty());
        apply_status_with_passives(
            &state,
            &mut room,
            "enemy",
            "victim",
            &json!({"kind":"root","time":5}),
            10.0,
            1100,
        );
        assert_one_shared_fx(&mut own_rx, &mut observer_rx, "bang_tam");
        apply_status_with_passives(
            &state,
            &mut room,
            "enemy",
            "victim",
            &json!({"kind":"slow","time":5}),
            10.0,
            1200,
        );
        assert!(passive_packets(&mut own_rx).is_empty());
        assert!(passive_packets(&mut observer_rx).is_empty());
        assert!(passive_packets(&mut elsewhere_rx).is_empty());
    }

    #[tokio::test]
    async fn passive_runtime_observer_fx_survives_downing_and_nhap_dinh_early_return() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let (mut p, mut own_rx) = receiving_player(&state, &["ma_khi"], "victim");
        p.bp = 0.0;
        let (observer, mut observer_rx) = receiving_player(&state, &[], "observer");
        let mut room = room.write().await;
        room.players.insert(p.id.clone(), p);
        room.players.insert(observer.id.clone(), observer);
        damage_player_with_passives(&state, &mut room, "enemy", "victim", 20.0, 1000, false);
        assert!(passive_packets(&mut own_rx).is_empty());
        assert!(passive_packets(&mut observer_rx).is_empty());
        room.players.get_mut("victim").unwrap().hp = 1.0;
        damage_player_with_passives(&state, &mut room, "enemy", "victim", 20.0, 1100, false);
        assert!(room.players["victim"].downed);
        assert_eq!(room.players["victim"].save[COMBAT_STATUS], json!({}));
        assert_one_shared_fx(&mut own_rx, &mut observer_rx, "ma_khi");

        let p = room.players.get_mut("victim").unwrap();
        p.downed = false;
        p.hp = 100.0;
        put_status(p, "nhapDinh", json!({"until":10000,"absorbed":0}), 2000);
        damage_player_with_passives(&state, &mut room, "enemy", "victim", 20.0, 2000, false);
        assert!(passive_packets(&mut own_rx).is_empty());
        assert!(passive_packets(&mut observer_rx).is_empty());
        assert_eq!(
            damage_player_with_passives(&state, &mut room, "enemy", "victim", 20.0, 2100, false),
            0.0
        );
        assert_eq!(room.players["victim"].hp, 100.0);
        assert_eq!(
            room.players["victim"].save[COMBAT_STATUS]["nhapDinh"]["absorbed"],
            35.0
        );
        assert_one_shared_fx(&mut own_rx, &mut observer_rx, "ma_khi");
    }

    #[tokio::test]
    async fn passive_runtime_observer_tinh_tam_fx_is_once_on_every_successful_cast_path() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        for skill in [
            "kim_chung_trao",
            "kim_cuong_hoa_than",
            "phan_am_tran",
            "hoa_cau",
            "dia_thich",
            "loi_chuong",
        ] {
            let (mut p, mut own_rx) = receiving_player(&state, &["tinh_tam"], "caster");
            p.save["learnedSkills"] = json!([skill]);
            if let Some(dao) = state.game_data["Skills_DEFS"][skill]["dao"].as_str() {
                p.save["flags"]["dao"] = json!(dao);
                let relic = state.world_data["ChinhDao"]["TIN_VAT_DAO"][dao]
                    .as_str()
                    .unwrap();
                add_bag_item(&mut p.save, relic, 1);
            }
            set_runtime(&mut p, "observedAt", json!(AppState::now_ms() - 5000));
            let (observer, mut observer_rx) = receiving_player(&state, &[], "observer");
            {
                let mut room = room.write().await;
                room.enemies.clear();
                room.combat_effects.clear();
                room.players.clear();
                room.players.insert(p.id.clone(), p);
                room.players.insert(observer.id.clone(), observer);
            }
            let msg = json!({"skillId":skill,"hx":304,"hy":848,"ep":1});
            handle_skill(&state, &room, "caster", &msg).await;
            assert_one_shared_fx(&mut own_rx, &mut observer_rx, "tinh_tam");
            handle_skill(&state, &room, "caster", &msg).await;
            assert!(
                passive_packets(&mut own_rx).is_empty(),
                "rejected duplicate {skill}"
            );
            assert!(
                passive_packets(&mut observer_rx).is_empty(),
                "rejected duplicate {skill}"
            );
        }
    }

    #[tokio::test]
    async fn passive_runtime_observer_periodic_fx_fans_out_once_per_actual_tick_proc() {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let other_room = state.get_or_create_room("tan_vien", 2);
        let (mut p, mut own_rx) = receiving_player(&state, &["tu_linh", "tho_thuan"], "caster");
        p.mp = 98.0;
        let (observer, mut observer_rx) = receiving_player(&state, &[], "observer");
        let (mut elsewhere, mut elsewhere_rx) = receiving_player(&state, &[], "elsewhere");
        elsewhere.khu = 2;
        {
            let mut other_room = other_room.write().await;
            other_room.enemies.clear();
            other_room.players.insert(elsewhere.id.clone(), elsewhere);
        }
        {
            let mut room = room.write().await;
            room.enemies.clear();
            let now = AppState::now_ms();
            let (x, y) = (p.x, p.y);
            set_runtime(&mut p, "lastTick", json!(now));
            set_runtime(&mut p, "tuLinhNext", json!(now - 1));
            set_runtime(&mut p, "stillSince", json!(now - 2100));
            set_runtime(&mut p, "x", json!(x));
            set_runtime(&mut p, "y", json!(y));
            room.players.insert(p.id.clone(), p);
            room.players.insert(observer.id.clone(), observer);
        }
        tick_world(&state).await;
        let own = passive_packets(&mut own_rx);
        let observed = passive_packets(&mut observer_rx);
        assert_eq!(
            own.iter()
                .map(|p| p["s"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["tu_linh", "tho_thuan"]
        );
        assert_eq!(observed, own);
        assert!(passive_packets(&mut elsewhere_rx).is_empty());
        tick_world(&state).await;
        assert!(passive_packets(&mut own_rx).is_empty());
        assert!(passive_packets(&mut observer_rx).is_empty());
        assert!(passive_packets(&mut elsewhere_rx).is_empty());
    }

    #[tokio::test]
    async fn passive_runtime_observer_sword_and_kill_fx_each_arrive_once_through_real_attack_handler(
    ) {
        let state = test_support::state();
        let mut enemy = state
            .get_or_create_room("thanh_truc_lam", 1)
            .read()
            .await
            .enemies
            .values()
            .next()
            .unwrap()
            .clone();
        enemy.x = 304.0;
        enemy.y = 848.0;
        enemy.hp = 100.0;
        let enemy_id = enemy.id.clone();
        let room = state.get_or_create_room("tan_vien", 1);
        let (mut p, mut own_rx) = receiving_player(&state, &["kiem_y", "moc_sinh"], "attacker");
        p.save["equipment"]["vu_khi"] = json!("truc_kiem");
        p.hp = 50.0;
        p.mp = 50.0;
        let (observer, mut observer_rx) = receiving_player(&state, &[], "observer");
        {
            let mut room = room.write().await;
            room.enemies.clear();
            room.enemies.insert(enemy_id.clone(), enemy);
            room.players.insert(p.id.clone(), p);
            room.players.insert(observer.id.clone(), observer);
        }
        let msg = json!({"targetId":enemy_id,"ep":1});
        for _ in 0..3 {
            handle_attack(&state, &room, "attacker", &msg).await;
            room.write()
                .await
                .players
                .get_mut("attacker")
                .unwrap()
                .skill_ready_at
                .remove("_attack");
        }
        assert!(passive_packets(&mut own_rx).is_empty());
        assert!(passive_packets(&mut observer_rx).is_empty());
        room.write().await.enemies.get_mut(&enemy_id).unwrap().hp = 1.0;
        handle_attack(&state, &room, "attacker", &msg).await;
        let own = passive_packets(&mut own_rx);
        let observed = passive_packets(&mut observer_rx);
        assert_eq!(
            own.iter()
                .map(|p| p["s"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["kiem_y", "moc_sinh"]
        );
        assert_eq!(observed, own);
        let room = room.read().await;
        assert!(room.enemies[&enemy_id].dead);
        assert_eq!(room.players["attacker"].save["totalKills"], 1);
    }

    #[tokio::test]
    async fn passive_runtime_positive_direct_hits_wake_sleep_before_shields_but_keep_independent_stun(
    ) {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut p = player(&state, &[]);
        put_status(&mut p, "ngu", json!({"until":10000}), 1000);
        put_status(&mut p, "stun", json!({"until":6000}), 1000);
        effects::give_skill_shield(&mut p, 100.0, 10.0, 1000);
        let mut room = room.write().await;
        room.players.insert(p.id.clone(), p);
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                0.0,
                1100,
                false
            ),
            0.0
        );
        assert!(status_active(&room.players["test-player"], "ngu", 1100));
        room.players.get_mut("test-player").unwrap().invuln_until_ms = 2000;
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                10.0,
                1200,
                false
            ),
            0.0
        );
        assert!(status_active(&room.players["test-player"], "ngu", 1200));
        assert_eq!(
            damage_player_with_passives(
                &state,
                &mut room,
                "enemy",
                "test-player",
                10.0,
                2100,
                false
            ),
            0.0
        );
        let p = &room.players["test-player"];
        assert!(!status_active(p, "ngu", 2100));
        assert!(status_active(p, "stun", 2100));
        assert_eq!((p.hp, p.bp), (100.0, 40.0));
        assert_eq!(p.save["svTalismanStatus"]["shield"]["hp"], 90.0);
        let p = room.players.get_mut("test-player").unwrap();
        put_status(p, "ngu", json!({"until":10000}), 2200);
        put_status(p, "nhapDinh", json!({"until":10000,"absorbed":0}), 2200);
        damage_player_with_passives(&state, &mut room, "enemy", "test-player", 10.0, 2300, false);
        let p = &room.players["test-player"];
        assert!(!status_active(p, "ngu", 2300));
        assert!(status_active(p, "stun", 2300));
        assert_eq!(p.save[COMBAT_STATUS]["nhapDinh"]["absorbed"], 10.0);
        assert_eq!(p.save["svTalismanStatus"]["shield"]["hp"], 90.0);
    }

    #[tokio::test]
    async fn passive_runtime_positive_burn_and_wound_ticks_wake_sleep_even_when_fully_shielded() {
        for kind in ["burn", "wound"] {
            let state = test_support::state();
            let room = state.get_or_create_room("tan_vien", 1);
            let mut room = room.write().await;
            let mut owner = player(&state, &[]);
            owner.id = "owner".into();
            owner.user_id = "owner".into();
            enroll_combat_player(&state, &owner);
            owner.duel_target_id = Some("test-player".into());
            owner.skill_ready_at.insert("_duel".into(), 100000);
            let mut p = player(&state, &[]);
            p.duel_target_id = Some("owner".into());
            p.skill_ready_at.insert("_duel".into(), 100000);
            put_status(&mut p, "ngu", json!({"until":10000}), 1000);
            put_status(&mut p, "stun", json!({"until":6000}), 1000);
            effects::give_skill_shield(&mut p, 100.0, 10.0, 1000);
            room.players.insert(owner.id.clone(), owner);
            room.players.insert(p.id.clone(), p);
            apply_status_with_passives(
                &state,
                &mut room,
                "owner",
                "test-player",
                &json!({"kind":kind,"dps":10,"time":3}),
                10.0,
                1000,
            );
            tick_effects(&state, &mut room, 2000).await;
            let p = &room.players["test-player"];
            assert!(!status_active(p, "ngu", 2000), "{kind} should wake sleep");
            assert!(status_active(p, "stun", 2000));
            assert_eq!((p.hp, p.bp), (100.0, 40.0));
            assert_eq!(p.save["svTalismanStatus"]["shield"]["hp"], 90.0);
        }
    }
}
