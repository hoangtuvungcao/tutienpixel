//! Public Talismans protocol, resource rules, and authoritative room effects.
use super::*;

const STATUS: &str = "svTalismanStatus";
const CDS: &str = "svTalismanCds";
const REQUESTS: &str = "svTalismanRequests";

fn failure(why: &str) -> Value {
    json!({"ok": false, "why": why})
}
fn num(value: &Value, key: &str) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn until(value: &Value) -> i64 {
    value.get("until").and_then(Value::as_i64).unwrap_or(0)
}

fn status_packet(p: &OnlinePlayer, now_ms: i64) -> Value {
    crate::systems::combat::status_packet(p, now_ms)
}

/// Advance shield regeneration using live simulation time, never disconnected time.
/// Absolute expiry and cooldown timestamps survive reconnects in the normal save.
pub fn tick_talisman_status(p: &mut OnlinePlayer, dt: f64, now_ms: i64) -> bool {
    let Some(mut status) = p.save.get(STATUS).and_then(Value::as_object).cloned() else {
        return false;
    };
    let before = status.clone();
    if p.downed {
        status.clear();
    } else {
        if let Some(shield) = status.get_mut("shield") {
            if until(shield) <= now_ms || num(shield, "hp") <= 0.0 {
                status.remove("shield");
            } else if dt > 0.0 {
                let last = shield
                    .get("lastTick")
                    .and_then(Value::as_i64)
                    .unwrap_or(now_ms);
                let regen_until = shield
                    .get("regenUntil")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let live_start = last.max(now_ms.saturating_sub((dt * 1000.0) as i64));
                let live_end = now_ms.min(regen_until);
                let live = live_end.saturating_sub(live_start).max(0) as f64 / 1000.0;
                let regen = num(shield, "regen");
                let hp = (num(shield, "hp")
                    + regen * live * crate::systems::combat::shield_healing_multiplier(p, now_ms))
                .min(num(shield, "cap"));
                shield["hp"] = json!(hp);
                // A static shield, or a completed regeneration interval, has
                // no timing progress left to persist. Keep advancing the exact
                // clock while regeneration can still affect a later tick,
                // including a future lastTick and the final partial overlap.
                if regen != 0.0 && (now_ms < regen_until || last < regen_until) {
                    shield["lastTick"] = json!(now_ms);
                }
            }
        }
        if status
            .get("haste")
            .map(|h| until(h) <= now_ms)
            .unwrap_or(false)
        {
            status.remove("haste");
        }
    }
    if status != before {
        p.save[STATUS] = Value::Object(status);
        send_to_player(p, &status_packet(p, now_ms));
        return true;
    }
    false
}

/// Return damage remaining after the temporary talisman shield absorbs the hit.
pub fn talisman_shield_absorb(p: &mut OnlinePlayer, damage: f64, now_ms: i64) -> f64 {
    if !damage.is_finite() || damage <= 0.0 {
        return 0.0;
    }
    let Some(shield) = p.save.get(STATUS).and_then(|s| s.get("shield")) else {
        return damage;
    };
    if until(shield) <= now_ms {
        return damage;
    }
    let shield_hp = num(shield, "hp").max(0.0);
    let absorbed = shield_hp.min(damage);
    if absorbed >= shield_hp {
        if let Some(status) = p.save.get_mut(STATUS).and_then(Value::as_object_mut) {
            status.remove("shield");
        }
    } else {
        p.save[STATUS]["shield"]["hp"] = json!(shield_hp - absorbed);
    }
    send_to_player(p, &status_packet(p, now_ms));
    damage - absorbed
}

fn validate<'a>(
    state: &'a AppState,
    p: &OnlinePlayer,
    payload: &Value,
) -> Result<(&'a Value, &'a str), String> {
    if !payload.is_object() {
        return Err("Gói rỗng.".into());
    }
    for key in [
        "dmg",
        "damage",
        "shield",
        "shieldAmount",
        "duration",
        "cooldown",
        "speedMult",
        "slowMult",
        "stunTime",
        "targetX",
        "targetY",
        "x",
        "y",
    ] {
        if payload.get(key).is_some() {
            return Err(format!("Gói mang trường máy chủ tự quyết: {}", key));
        }
    }
    if !payload
        .get("requestId")
        .and_then(Value::as_str)
        .map(|id| !id.is_empty() && id.chars().count() <= 64)
        .unwrap_or(false)
    {
        return Err("requestId không hợp lệ.".into());
    }
    let epoch = payload
        .get("mapEpoch")
        .and_then(Value::as_u64)
        .filter(|e| *e <= i32::MAX as u64)
        .ok_or("mapEpoch không hợp lệ.")?;
    if epoch != p.map_epoch as u64 {
        return Err("Bản đồ đã thay đổi, hãy dùng lại phù.".into());
    }
    let item = payload.get("itemId").and_then(Value::as_str).unwrap_or("");
    let (id, def) = state
        .game_data
        .pointer("/Talismans/DEFS")
        .and_then(Value::as_object)
        .and_then(|defs| {
            defs.iter()
                .find(|(_, def)| def.get("item").and_then(Value::as_str) == Some(item))
        })
        .ok_or("Không phải phù chú.")?;
    let finite = |key| {
        payload
            .get(key)
            .and_then(Value::as_f64)
            .filter(|n| n.is_finite())
    };
    let point = finite("aimX").zip(finite("aimY"));
    let dir = finite("dirX").zip(finite("dirY"));
    match def.get("aim").and_then(Value::as_str).unwrap_or("") {
        "self" if point.is_none() && dir.is_none() => {}
        "point" if point.is_some() && dir.is_none() => {}
        "dir" if point.is_none() && dir.map(|(x, y)| x.hypot(y) > 1e-4).unwrap_or(false) => {}
        _ => return Err("Điểm hoặc hướng ngắm không hợp lệ với lá phù.".into()),
    }
    Ok((def, id))
}

pub(super) fn use_talisman(
    state: &AppState,
    room: &mut MapRoom,
    player_id: &str,
    payload: &Value,
) -> Value {
    let Some(p) = room.players.get(player_id).cloned() else {
        return failure("Chưa có thân thể.");
    };
    let (def, id) = match validate(state, &p, payload) {
        Ok(v) => v,
        Err(why) => return failure(&why),
    };
    let request = payload.get("requestId").and_then(Value::as_str).unwrap();
    if let Some(remembered) = p
        .save
        .get(REQUESTS)
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter()
                .find(|r| r.get("id").and_then(Value::as_str) == Some(request))
        })
    {
        return if remembered.get("request") == Some(payload) {
            remembered
                .get("response")
                .cloned()
                .unwrap_or_else(|| failure("Yêu cầu không còn hiệu lực."))
        } else {
            failure("requestId đã dùng cho yêu cầu khác.")
        };
    }
    if crate::systems::tournament::is_spectator(&p)
        || crate::systems::combat::actions_blocked(&p, AppState::now_ms())
    {
        return failure("Đang trọng thương hoặc không thể hành động.");
    }
    let now = AppState::now_ms();
    let status = p.save.get(STATUS).unwrap_or(&Value::Null);
    if status.get("stunUntil").and_then(Value::as_i64).unwrap_or(0) > now {
        return failure("Đang choáng.");
    }
    let cooldown = p
        .save
        .get(CDS)
        .map(|cds| {
            cds.get(id)
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .max(cds.get("_chung").and_then(Value::as_i64).unwrap_or(0))
        })
        .unwrap_or(0);
    if cooldown > now {
        return failure("Phù chưa hồi.");
    }
    if let Some(required) = def.get("minRealm").and_then(Value::as_str) {
        if !realm_at_least(
            p.save
                .get("realm")
                .and_then(Value::as_str)
                .unwrap_or("pham_nhan"),
            required,
        ) {
            return failure("Cần Trúc Cơ Sơ Kỳ mới dùng được.");
        }
    }
    let item = def.get("item").and_then(Value::as_str).unwrap_or("");
    if bag_item_count(&p.save, item) == 0 {
        return failure("Trong túi không còn lá nào.");
    }
    let sp_cost = num(def, "sp");
    if p.sp < sp_cost {
        return failure("Thần Thức không đủ.");
    }
    let mut map_plan = None;
    match id {
        "thanh_tam" => {
            if p.mp_max <= 0.0 || p.mp >= p.mp_max {
                return failure("Linh Lực đang đầy.");
            }
        }
        "toc_hanh" => {
            if status.get("haste").map(until).unwrap_or(0) > now {
                return failure("Tốc Hành đang còn hiệu lực.");
            }
        }
        "kim_giap" | "kim_long" => {}
        "han_bang" | "loi_dong" | "hoa_phu" | "tho_don" | "kim_o" => {
            match crate::systems::combat::prepare_talisman(
                state, room, player_id, def, payload, now,
            ) {
                Ok(plan) => map_plan = Some(plan),
                Err(why) => return failure(&why),
            }
        }
        _ => return failure("Không phải phù chú."),
    }
    let p = room.players.get_mut(player_id).expect("validated player");
    if !remove_bag_item(&mut p.save, item, 1) {
        return failure("Trong túi không còn lá nào.");
    }
    p.sp = (p.sp - sp_cost).max(0.0);
    if !p.save.get(STATUS).map(Value::is_object).unwrap_or(false) {
        p.save[STATUS] = json!({});
    }
    let mut fx = json!({"k":format!("phu_{}", id),"x":p.x.round(),"y":p.y.round()});
    match id {
        "thanh_tam" => p.mp = (p.mp + num(def, "restoreMp")).min(p.mp_max),
        "toc_hanh" => {
            p.save[STATUS]["haste"] =
                json!({"mult":num(def,"speedMult"),"until":now+(num(def,"duration")*1000.0) as i64})
        }
        "kim_giap" | "kim_long" => {
            let long = id == "kim_long";
            let shield = if long {
                (p.skill_power * num(def, "coef")).round().max(1.0)
            } else {
                num(def, "shield")
            };
            let shield =
                (shield * crate::systems::combat::shield_healing_multiplier(p, now)).round();
            let regen = if long {
                (p.skill_power
                    * def
                        .pointer("/regen/dpsCoef")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0))
                .round()
                .max(1.0)
            } else {
                0.0
            };
            let regen_time = def
                .pointer("/regen/time")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            p.save[STATUS]["shield"] = json!({"hp":shield,"cap":shield,"until":now+(num(def,"duration")*1000.0) as i64,
                "regen":regen,"regenUntil":now+(regen_time*1000.0) as i64,"lastTick":now});
        }
        _ => {}
    }
    if id == "thanh_tam" {
        fx["k"] = json!("phu_thanh_tam");
    }
    if !p.save.get(CDS).map(Value::is_object).unwrap_or(false) {
        p.save[CDS] = json!({});
    }
    p.save[CDS][id] = json!(now + (num(def, "cooldown") * 1000.0) as i64);
    p.save[CDS]["_chung"] = json!(now + 1500);
    p.meditating = false;
    p.last_combat_ms = now;
    if p.state == "sit" {
        p.state = "idle".into();
    }
    send_to_player(p, &status_packet(p, now));
    send_to_player(
        p,
        &json!({"op":"you","hp":p.hp.round(),"mp":p.mp.round(),"sp":p.sp.round(),"bp":p.bp.round()}),
    );
    push_player_state(p, "talisman.use", None);
    if let Some(plan) = map_plan {
        fx = crate::systems::combat::commit_talisman(Some(state), room, player_id, plan, now);
    } else {
        crate::systems::combat::effect_fx(Some(state), room, player_id, fx.clone(), &[], now);
    }
    let p = room.players.get_mut(player_id).expect("validated player");
    let response = json!({"ok":true,"id":id,"itemId":item,"sp":p.sp,"mp":p.mp,"fx":fx});
    let mut remembered = p
        .save
        .get(REQUESTS)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    remembered.push(json!({"id":request,"request":payload,"response":response}));
    if remembered.len() > 32 {
        remembered.drain(..remembered.len() - 32);
    }
    p.save[REQUESTS] = json!(remembered);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    #[test]
    fn thanh_tam_uses_catalog_mp_and_sp_with_idempotent_requests() {
        let state = test_support::state();
        let room_arc = state.get_or_create_room("tan_vien", 1);
        let mut room = room_arc.try_write().unwrap();
        let mut p = test_support::player(&state);
        p.mp_max = 100.0;
        p.mp = 10.0;
        p.sp = 10.0;
        p.hp = 10.0;
        p.bp = 3.0;
        p.save["bag"]["phu_thanh_tam"] = json!(2);
        let epoch = p.map_epoch;
        room.players.insert("test-player".into(), p);
        let request = json!({"itemId":"phu_thanh_tam","mapEpoch":epoch,"requestId":"once"});
        let first = use_talisman(&state, &mut room, "test-player", &request);
        assert_eq!(first["ok"], true);
        let p = &room.players["test-player"];
        assert_eq!((p.mp, p.sp, p.hp, p.bp), (60.0, 8.0, 10.0, 3.0));
        assert_eq!(bag_item_count(&p.save, "phu_thanh_tam"), 1);
        let saved = p.save.clone();
        assert_eq!(
            use_talisman(&state, &mut room, "test-player", &request),
            first
        );
        assert_eq!(room.players["test-player"].save, saved);
        assert_eq!(
            use_talisman(
                &state,
                &mut room,
                "test-player",
                &json!({"itemId":"phu_thanh_tam","mapEpoch":epoch,"requestId":"next"})
            )["ok"],
            false
        );
        assert_eq!(room.players["test-player"].save, saved);
    }

    #[test]
    fn rejected_talisman_protocol_requests_are_nonconsuming() {
        let state = test_support::state();
        let room_arc = state.get_or_create_room("tan_vien", 1);
        let mut room = room_arc.try_write().unwrap();
        let mut p = test_support::player(&state);
        p.mp_max = 100.0;
        p.mp = 1.0;
        p.sp = 10.0;
        p.save["bag"] = json!({"phu_thanh_tam":2,"phu_hoa":2});
        let epoch = p.map_epoch;
        let before = p.save.clone();
        room.players.insert("test-player".into(), p);
        let requests = [
            json!({"itemId":"phu_thanh_tam","mapEpoch":epoch}),
            json!({"itemId":"phu_thanh_tam","mapEpoch":epoch+1,"requestId":"epoch"}),
            json!({"itemId":"phu_thanh_tam","mapEpoch":epoch,"requestId":"cheat","restoreMp":10000,"dmg":10000}),
            json!({"itemId":"phu_thanh_tam","mapEpoch":epoch,"requestId":"aim","aimX":1,"aimY":2}),
            json!({"itemId":"phu_hoa","mapEpoch":epoch,"requestId":"empty-dir","dirX":0,"dirY":0}),
        ];
        for request in requests {
            assert_eq!(
                use_talisman(&state, &mut room, "test-player", &request)["ok"],
                false
            );
            assert_eq!(room.players["test-player"].save, before);
            assert_eq!(room.players["test-player"].sp, 10.0);
        }
    }

    #[test]
    fn map_talisman_commits_one_projectile_and_one_cost_per_request() {
        let state = test_support::state();
        let room_arc = state.get_or_create_room("tan_vien", 1);
        let mut room = room_arc.try_write().unwrap();
        let mut p = test_support::player(&state);
        p.sp = 10.0;
        p.save["bag"]["phu_hoa"] = json!(2);
        let epoch = p.map_epoch;
        room.players.insert(p.id.clone(), p);
        let request =
            json!({"itemId":"phu_hoa","mapEpoch":epoch,"requestId":"map-fire","dirX":1,"dirY":0});
        let response = use_talisman(&state, &mut room, "test-player", &request);
        assert_eq!(response["ok"], true);
        assert_eq!(room.combat_effects.len(), 1);
        assert_eq!(room.players["test-player"].sp, 7.0);
        assert_eq!(
            bag_item_count(&room.players["test-player"].save, "phu_hoa"),
            1
        );
        assert_eq!(
            use_talisman(&state, &mut room, "test-player", &request),
            response
        );
        assert_eq!(room.combat_effects.len(), 1);
        let mut conflict = request.clone();
        conflict["dirY"] = json!(1);
        assert_eq!(
            use_talisman(&state, &mut room, "test-player", &conflict)["ok"],
            false
        );
        assert_eq!(room.players["test-player"].sp, 7.0);
        let next =
            json!({"itemId":"phu_hoa","mapEpoch":epoch,"requestId":"new-fire","dirX":1,"dirY":0});
        assert_eq!(
            use_talisman(&state, &mut room, "test-player", &next)["ok"],
            false
        );
        assert_eq!(room.combat_effects.len(), 1);
    }

    #[test]
    fn missing_map_target_is_rejected_before_consuming_item_sp_or_cooldown() {
        let state = test_support::state();
        let room_arc = state.get_or_create_room("tan_vien", 1);
        let mut room = room_arc.try_write().unwrap();
        room.enemies.clear();
        let mut p = test_support::player(&state);
        p.save["bag"]["phu_han_bang"] = json!(1);
        let epoch = p.map_epoch;
        let before = p.save.clone();
        let sp = p.sp;
        room.players.insert(p.id.clone(), p);
        let response = use_talisman(
            &state,
            &mut room,
            "test-player",
            &json!({"itemId":"phu_han_bang","mapEpoch":epoch,"requestId":"missing","aimX":272,"aimY":848}),
        );
        assert_eq!(response["ok"], false);
        assert_eq!(room.players["test-player"].save, before);
        assert_eq!(room.players["test-player"].sp, sp);
        assert!(room.combat_effects.is_empty());
    }

    #[test]
    fn kim_long_enforces_realm_and_uses_realm_skill_power() {
        let state = test_support::state();
        let room_arc = state.get_or_create_room("tan_vien", 1);
        let mut room = room_arc.try_write().unwrap();
        let mut p = test_support::player(&state);
        p.save["bag"]["phu_kim_long"] = json!(1);
        p.sp = 10.0;
        p.skill_power = 24.0;
        let epoch = p.map_epoch;
        let before = p.save.clone();
        room.players.insert("test-player".into(), p);
        let request = json!({"itemId":"phu_kim_long","mapEpoch":epoch,"requestId":"dragon"});
        assert_eq!(
            use_talisman(&state, &mut room, "test-player", &request)["ok"],
            false
        );
        assert_eq!(room.players["test-player"].save, before);
        room.players.get_mut("test-player").unwrap().save["realm"] = json!("truc_co_1");
        assert_eq!(
            use_talisman(&state, &mut room, "test-player", &request)["ok"],
            true
        );
        let p = &room.players["test-player"];
        assert_eq!(p.save[STATUS]["shield"]["hp"], 144.0);
        assert_eq!(p.save[STATUS]["shield"]["regen"], 19.0);
        assert_eq!(p.sp, 7.0);
    }

    #[test]
    fn kim_giap_and_toc_hanh_have_different_catalog_effects() {
        for (item, id) in [("phu_kim_giap", "kim_giap"), ("phu_toc_hanh", "toc_hanh")] {
            let state = test_support::state();
            let room_arc = state.get_or_create_room("tan_vien", 1);
            let mut room = room_arc.try_write().unwrap();
            let mut p = test_support::player(&state);
            p.sp = 10.0;
            p.save["bag"][item] = json!(1);
            let epoch = p.map_epoch;
            room.players.insert("test-player".into(), p);
            let now = AppState::now_ms();
            assert_eq!(
                use_talisman(
                    &state,
                    &mut room,
                    "test-player",
                    &json!({"itemId":item,"mapEpoch":epoch,"requestId":id})
                )["ok"],
                true
            );
            let p = &room.players["test-player"];
            if id == "kim_giap" {
                assert_eq!(p.save[STATUS]["shield"]["hp"], 20.0);
                assert!(p.save[STATUS].get("haste").is_none());
                assert_eq!(p.sp, 7.0);
            } else {
                assert_eq!(p.save[STATUS]["haste"]["mult"], 1.3);
                assert!(p.save[STATUS].get("shield").is_none());
                assert!(p.save[STATUS]["haste"]["until"].as_i64().unwrap() >= now + 8000);
                assert_eq!(p.sp, 8.0);
            }
        }
    }

    #[test]
    fn shield_damage_regeneration_and_expiry_are_persistent() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save[STATUS] = json!({"shield":{"hp":20.0,"cap":20.0,"until":12000,"regen":2.0,"regenUntil":7000,"lastTick":1000}});
        assert_eq!(talisman_shield_absorb(&mut p, 7.0, 1000), 0.0);
        assert_eq!(p.save[STATUS]["shield"]["hp"], 13.0);
        tick_talisman_status(&mut p, 1.0, 2000);
        assert_eq!(p.save[STATUS]["shield"]["hp"], 15.0);
        // A reconnect gap must not grant its ten seconds of missed regeneration.
        tick_talisman_status(&mut p, 0.1, 11000);
        assert_eq!(p.save[STATUS]["shield"]["hp"], 15.0);
        assert_eq!(talisman_shield_absorb(&mut p, 40.0, 12000), 40.0);
        tick_talisman_status(&mut p, 0.1, 12000);
        assert!(p.save[STATUS].get("shield").is_none());
    }

    #[test]
    fn shield_regeneration_counts_only_the_live_overlap_with_its_duration() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save[STATUS] = json!({"shield":{"hp":10.0,"cap":20.0,"until":12000,"regen":2.0,"regenUntil":7000,"lastTick":1000}});
        tick_talisman_status(&mut p, 0.1, 6500);
        assert_eq!(p.save[STATUS]["shield"]["hp"], 10.2);
        tick_talisman_status(&mut p, 1.0, 7500);
        assert_eq!(p.save[STATUS]["shield"]["hp"], 11.2);
    }

    #[test]
    fn static_and_finished_shields_do_not_change_only_the_tick_clock() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        for shield in [
            json!({"hp":20.0,"cap":20.0,"until":12000,"regen":0.0,"regenUntil":11000,"lastTick":1000}),
            json!({"hp":20.0,"cap":20.0,"until":12000,"regen":2.0,"regenUntil":7000,"lastTick":8000}),
        ] {
            p.save[STATUS] = json!({"shield":shield});
            let before = p.persisted_save();
            assert!(!tick_talisman_status(&mut p, 0.1, 9000));
            assert_eq!(p.persisted_save(), before);
            // Shield damage and expiry remain meaningful persistent updates.
            assert_eq!(talisman_shield_absorb(&mut p, 3.0, 9100), 0.0);
            assert_eq!(p.save[STATUS]["shield"]["hp"], 17.0);
            assert!(tick_talisman_status(&mut p, 0.1, 12000));
            assert!(p.save[STATUS].get("shield").is_none());
        }
    }

    #[test]
    fn regeneration_persists_the_final_partial_tick_then_stops_the_clock() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save[STATUS] = json!({"shield":{"hp":10.0,"cap":20.0,"until":12000,"regen":2.0,"regenUntil":7000,"lastTick":6500}});
        assert!(tick_talisman_status(&mut p, 1.0, 7500));
        assert_eq!(p.save[STATUS]["shield"]["hp"], 11.0);
        assert_eq!(p.save[STATUS]["shield"]["lastTick"], 7500);
        let before = p.persisted_save();
        assert!(!tick_talisman_status(&mut p, 0.1, 8000));
        assert_eq!(p.persisted_save(), before);
    }

    #[test]
    fn future_tick_clock_still_resumes_live_regeneration() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save[STATUS] = json!({"shield":{"hp":10.0,"cap":20.0,"until":12000,"regen":2.0,"regenUntil":7000,"lastTick":9000}});
        assert!(tick_talisman_status(&mut p, 0.1, 6000));
        assert_eq!(p.save[STATUS]["shield"]["hp"], 10.0);
        assert_eq!(p.save[STATUS]["shield"]["lastTick"], 6000);
        assert!(tick_talisman_status(&mut p, 1.0, 7000));
        assert_eq!(p.save[STATUS]["shield"]["hp"], 12.0);
        assert_eq!(p.save[STATUS]["shield"]["lastTick"], 7000);
    }

    #[test]
    fn depleted_shield_and_knockdown_clear_temporary_status() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save[STATUS] =
            json!({"shield":{"hp":20.0,"until":12000},"haste":{"mult":1.3,"until":12000}});
        p.save[CDS] = json!({"kim_giap":30000});
        assert_eq!(talisman_shield_absorb(&mut p, 25.0, 1000), 5.0);
        assert!(p.save[STATUS].get("shield").is_none());
        assert!(p.save[STATUS].get("haste").is_some());
        p.save[STATUS]["shield"] = json!({"hp":20.0,"until":12000});
        crate::systems::combat::knock_down_player(&mut p, 1000);
        assert!(p.downed);
        assert_eq!(p.save[STATUS], json!({}));
        assert_eq!(p.save[CDS]["kim_giap"], 30000);
    }
}
