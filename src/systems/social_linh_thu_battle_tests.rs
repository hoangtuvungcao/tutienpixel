use super::*;
use crate::state::test_support;
use std::sync::Arc;

async fn fixture(clones: bool) -> (Arc<AppState>, MapRoom, Value, i64) {
    let state = test_support::state();
    let now = 1_000_000;
    let arc = state.get_or_create_room("linh_thu", 89);
    let mut room = arc.read().await.clone();
    room.players.clear();
    room.enemies.clear();
    room.loot.clear();
    room.social_runtime
        .insert(crate::systems::combat::COMBAT_STAGED.into(), json!(true));
    let mut members = Vec::new();
    let mut roster = Vec::new();
    for d in 0..2 {
        for i in 0..3 {
            let id = format!("lt-{d}-{i}");
            members.push(json!({"id":id,"name":id,"realm":"luyen_khi_7"}));
            roster.push(json!({"id":id,"name":id,"realm":"luyen_khi_7","side":d,"clone":false,"alive":true,"abandoned":false,"bia":true,"played":true,"respawnAt":0,"streak":0,"stats":{"giuMs":0,"ha":0,"chet":0,"tro":0,"sat":0,"an":0,"can":0,"tam":0,"bay":0,"vu":0,"bia":0,"activeMs":0}}));
        }
    }
    if clones {
        for d in 0..2 {
            roster.push(json!({"id":format!("ltc:owner-{d}"),"owner":format!("owner-{d}"),"name":format!("Phân thân {d}"),"realm":"luyen_khi_7","side":d,"clone":true,"alive":true,"abandoned":false,"bia":true,"streak":0,"template":{"hp":1000,"atk":100,"def":0,"speed":140,"appearance":{"weapon":"kiem"}},"stats":{}}));
        }
    }
    let mut s = json!({"id":"lt-battle-test","kind":"linhthu","nativeLinhThu":true,"human":true,"active":true,"admitted":true,"map":"linh_thu","khu":89,"start":now,"readyAt":now+30000,"end":now+930000,"phase":"prepare","scores":[0,0],"winner":null,"teams":[{"guildId":"west","name":"Tây"},{"guildId":"east","name":"Đông"}],"members":members,"roster":roster,"mobs":[],"done":false});
    initialize(&state, &mut s, now);
    for d in 0..2 {
        for i in 0..3 {
            let id = format!("lt-{d}-{i}");
            let mut p = test_support::player(&state);
            p.id = id.clone();
            p.user_id = id.clone();
            p.name = id.clone();
            p.map_id = "linh_thu".into();
            p.khu = 89;
            p.hp = 1000.;
            p.hp_max = 1000.;
            p.bp = 0.;
            p.bp_max = 0.;
            p.atk = 100.;
            p.invuln_until_ms = 0;
            p.x = if d == 0 { 7.5 * 32. } else { 76.5 * 32. };
            p.y = 13. * 32.;
            p.save[SAVE] = s.clone();
            room.players.insert(id, p);
        }
    }
    (state, room, s, now)
}
fn begin(room: &mut MapRoom, s: &mut Value, now: i64) {
    s["phase"] = json!("battle");
    s["ltBattle"]["lastTick"] = json!(now + 30000);
    for p in room.players.values_mut() {
        p.save[SAVE]["phase"] = json!("battle");
    }
}
fn place(room: &mut MapRoom, id: &str, x: f64, y: f64) {
    let p = room.players.get_mut(id).unwrap();
    p.x = x * 32.;
    p.y = y * 32.;
}
fn at_rule(state: &AppState, room: &mut MapRoom, id: &str, key: &str, index: usize) {
    let (x, y) = point(state, key, index, (0., 0.));
    let p = room.players.get_mut(id).unwrap();
    p.x = x;
    p.y = y;
}

#[tokio::test]
async fn linhthu_battle_public_geometry_and_native_clones_are_real_idempotent_and_no_loot() {
    let (state, mut room, mut s, now) = fixture(true).await;
    assert_eq!(rules(&state)["W"], 84);
    assert_eq!(rules(&state)["DIEM_THANG"], 600);
    assert_eq!(s["mobs"].as_array().unwrap().len(), 2);
    assert_eq!(s["mobs"][0]["max"], 700.);
    let old = s.clone();
    initialize(&state, &mut s, now + 1);
    assert_eq!(old, s);
    sync_room(&state, &mut room, &s);
    assert_eq!(room.enemies.len(), 2);
    assert!(room.enemies.values().all(|e| e.exp == 0
        && !e.natural_spawn
        && !e.aggressive
        && e.speed == 0.
        && e.atk == 0.));
    assert_eq!(
        enemy_metadata(&s, "ltc:owner-0")["appearance"]["weapon"],
        "kiem"
    );
    assert_eq!(
        state.accounts.len(),
        0,
        "Native clones never create accounts"
    );
}

#[tokio::test]
async fn linhthu_battle_missing_dead_clone_projection_waits_for_canonical_respawn() {
    let (state, mut room, mut s, now) = fixture(true).await;
    begin(&mut room, &mut s, now);
    let id = "ltc:owner-0";
    let i = ri(&s, id).unwrap();
    s["roster"][i]["alive"] = json!(false);
    s["roster"][i]["respawnAt"] = json!(now + 40000);
    s["mobs"].as_array_mut().unwrap().retain(|m| m["id"] != id);
    initialize(&state, &mut s, now + 35000);
    let j = mi(&s, id).unwrap();
    assert_eq!(s["mobs"][j]["dead"], true);
    assert_eq!(s["mobs"][j]["hp"], 0.);
    assert_eq!(s["mobs"][j]["protectedUntil"], 0);
    sync_room(&state, &mut room, &s);
    assert!(room.enemies[id].dead);
    assert!(!actors(&room, &s).iter().any(|a| a.id == id));
    revives(&state, &mut room, &mut s, now + 39999);
    assert_eq!(s["mobs"][j]["dead"], true);
    revives(&state, &mut room, &mut s, now + 40000);
    assert_eq!(s["mobs"][j]["dead"], false);
    assert_eq!(s["mobs"][j]["hp"], 700.);
}

#[tokio::test]
async fn linhthu_battle_tree_needs_two_is_contested_and_scales_with_connected_roots() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    place(&mut room, "lt-0-0", 40., 13.);
    tree_tick(&state, &room, &mut s, 1000);
    assert_eq!(s["scores"][0], 0);
    place(&mut room, "lt-0-1", 40., 14.);
    tree_tick(&state, &room, &mut s, 1000);
    assert_eq!(s["ltBattle"]["tree"]["toc"], 0.5);
    tree_tick(&state, &room, &mut s, 1000);
    assert_eq!(s["scores"][0], 1);
    place(&mut room, "lt-0-2", 41., 15.);
    tree_tick(&state, &room, &mut s, 1000);
    assert_eq!(s["scores"][0], 2);
    s["ltBattle"]["roots"][0][0]["con"] = json!(false);
    s["ltBattle"]["roots"][0][1]["con"] = json!(false);
    tree_tick(&state, &room, &mut s, 3000);
    assert_eq!(s["scores"][0], 3);
    place(&mut room, "lt-1-0", 44., 13.);
    tree_tick(&state, &room, &mut s, 1000);
    assert_eq!(s["ltBattle"]["tree"]["tranh"], true);
    assert_eq!(s["scores"][0], 3);
}

#[tokio::test]
async fn linhthu_battle_root_cut_repair_contest_and_partial_decay_follow_public_rules() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    let (x, y) = position(&rules(&state)["LINH_CAN"][0][0], (21.5, 3.5));
    let p = room.players.get_mut("lt-1-0").unwrap();
    p.x = x;
    p.y = y;
    roots(&state, &room, &mut s, now, 5000);
    assert_eq!(s["ltBattle"]["roots"][0][0]["con"], true);
    roots(&state, &room, &mut s, now + 1000, 1000);
    assert_eq!(s["ltBattle"]["roots"][0][0]["con"], false);
    assert_eq!(s["roster"][3]["stats"]["can"], 1.);
    place(&mut room, "lt-1-0", 76., 13.);
    let p = room.players.get_mut("lt-0-0").unwrap();
    p.x = x;
    p.y = y;
    roots(&state, &room, &mut s, now + 2000, 3000);
    assert_eq!(s["ltBattle"]["roots"][0][0]["con"], false);
    roots(&state, &room, &mut s, now + 3000, 1000);
    assert_eq!(s["ltBattle"]["roots"][0][0]["con"], true);
}

#[tokio::test]
async fn linhthu_battle_fruit_needs_three_stationary_plates_and_grants_consumable_team_shields() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    s["ltBattle"]["fruit"]["chin"] = json!(true);
    for i in 0..3 {
        at_rule(&state, &mut room, &format!("lt-0-{i}"), "PHIEN", i);
    }
    for j in 0..=6 {
        let t = now + 31000 + j * 1000;
        anchors(&room, &mut s, t, 1000);
        fruit(&state, &mut room, &mut s, t, 1000);
    }
    assert_eq!(s["ltBattle"]["fruit"]["chin"], false);
    for i in 0..3 {
        let p = room.players.get_mut(&format!("lt-0-{i}")).unwrap();
        assert_eq!(p.save[SAVE]["ltFruitShield"]["hp"], 200.);
        assert_eq!(absorb_player_shield(p, 150., now + 38000), 0.);
        assert_eq!(absorb_player_shield(p, 100., now + 38001), 50.);
        assert_eq!(p.bp, 0.);
    }
    assert_eq!(s["roster"][0]["stats"]["an"], 1.);
}

#[tokio::test]
async fn linhthu_battle_moving_or_actual_damage_interrupts_fruit_and_tam_channels() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    s["ltBattle"]["fruit"]["chin"] = json!(true);
    for i in 0..3 {
        at_rule(&state, &mut room, &format!("lt-0-{i}"), "PHIEN", i);
    }
    for j in 0..4 {
        anchors(&room, &mut s, now + 31000 + j * 1000, 1000);
        fruit(&state, &mut room, &mut s, now + 31000 + j * 1000, 1000);
    }
    assert!(at(&s["ltBattle"]["fruit"], "ms") > 0);
    room.players.get_mut("lt-0-0").unwrap().x += 4.;
    anchors(&room, &mut s, now + 35000, 1000);
    fruit(&state, &mut room, &mut s, now + 35000, 1000);
    assert_eq!(s["ltBattle"]["fruit"]["ms"], 0);
    record_damage(
        &mut room,
        &mut s,
        "lt-1-0",
        "lt-0-1",
        1.,
        false,
        now + 35001,
    );
    anchors(&room, &mut s, now + 36000, 1000);
    fruit(&state, &mut room, &mut s, now + 36000, 1000);
    assert_eq!(s["ltBattle"]["fruit"]["ms"], 0);
}

#[tokio::test]
async fn linhthu_battle_tree_heart_appears_last_two_minutes_is_once_only_and_awards_fifty() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    place(&mut room, "lt-0-0", 42., 13.);
    let t = now + 810000;
    tam(&state, &room, &mut s, t - 1, 1000);
    assert_eq!(s["ltBattle"]["tam"]["co"], false);
    for j in 0..=9 {
        anchors(&room, &mut s, t + j * 1000, 1000);
        tam(&state, &room, &mut s, t + j * 1000, 1000);
    }
    assert_eq!(s["ltBattle"]["tam"]["xong"], 0);
    assert_eq!(s["scores"][0], 50);
    tam(&state, &room, &mut s, t + 20000, 1000);
    assert_eq!(s["scores"][0], 50);
}

#[tokio::test]
async fn linhthu_battle_traps_are_team_private_deploy_consume_root_reveal_and_expire() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    at_rule(&state, &mut room, "lt-0-0", "TRAN_BAN", 0);
    for j in 0..=4 {
        let t = now + 31000 + j * 1000;
        anchors(&room, &mut s, t, 1000);
        traps(&state, &mut room, &mut s, t, 1000);
    }
    assert_eq!(s["ltBattle"]["traps"][0]["con"][0], true);
    let own = status(&state, &s, "lt-0-1", now + 36000);
    let enemy = status(&state, &s, "lt-1-1", now + 36000);
    assert_eq!(own["bay"]["con"][0], true);
    assert_eq!(enemy["bay"]["con"][0], false);
    let (x, y) = position(&rules(&state)["LOI_PHU"][0][0], (15.5, 22.));
    let p = room.players.get_mut("lt-1-0").unwrap();
    p.x = x;
    p.y = y;
    p.bp_max = 5000.;
    traps(&state, &mut room, &mut s, now + 36000, 1000);
    assert_eq!(room.players["lt-1-0"].hp, 850.);
    assert_eq!(s["ltBattle"]["traps"][0]["con"][0], false);
    assert_eq!(s["ltBattle"]["revealed"]["lt-1-0"], now + 41000);
    assert!(crate::systems::combat::status_active(
        &room.players["lt-1-0"],
        "root",
        now + 36001
    ));
    traps(&state, &mut room, &mut s, now + 37000, 1000);
    assert_eq!(room.players["lt-1-0"].hp, 850.);
}

#[tokio::test]
async fn linhthu_battle_fog_hides_only_from_outside_and_hits_or_bounties_reveal() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    at_rule(&state, &mut room, "lt-0-0", "BANH_XE", 0);
    for j in 0..=4 {
        let t = now + 31000 + j * 1000;
        anchors(&room, &mut s, t, 1000);
        fog(&state, &room, &mut s, t, 1000);
    }
    place(&mut room, "lt-1-0", 28., 5.);
    assert!(!visible(&room, &s, "lt-0-1", "lt-1-0", now + 36000));
    assert!(visible(&room, &s, "lt-0-0", "lt-1-0", now + 36000));
    assert!(visible(&room, &s, "lt-1-1", "lt-1-0", now + 36000));
    record_damage(
        &mut room,
        &mut s,
        "lt-1-0",
        "lt-0-1",
        1.,
        false,
        now + 36000,
    );
    assert!(visible(&room, &s, "lt-0-1", "lt-1-0", now + 36001));
    assert!(!visible(&room, &s, "lt-0-1", "lt-1-0", now + 39001));
    s["roster"][3]["streak"] = json!(3);
    assert!(visible(&room, &s, "lt-0-1", "lt-1-0", now + 39001));
    assert!(visible(&room, &s, "lt-0-1", "lt-1-0", now + 60000));
}

#[tokio::test]
async fn linhthu_battle_actual_world_tick_sends_recipient_private_fog_snapshots() {
    let (state, mut room, mut s, _) = fixture(true).await;
    let now = AppState::now_ms();
    s["start"] = json!(now - 2000);
    s["readyAt"] = json!(now - 1000);
    s["end"] = json!(now + 900000);
    s["phase"] = json!("battle");
    s["ltBattle"]["lastTick"] = json!(now);
    s["ltBattle"]["fog"][0]["until"] = json!(now + 60000);
    place(&mut room, "lt-0-0", 12., 13.);
    place(&mut room, "lt-0-1", 28., 5.);
    place(&mut room, "lt-1-0", 29., 5.);
    place(&mut room, "lt-1-1", 72., 13.);
    for (id, x) in [("ltc:owner-0", 27.), ("ltc:owner-1", 30.)] {
        let i = mi(&s, id).unwrap();
        s["mobs"][i]["x"] = json!(x * TILE);
        s["mobs"][i]["y"] = json!(5. * TILE);
    }
    for p in room.players.values_mut() {
        p.save[SAVE] = s.clone();
    }
    sync_room(&state, &mut room, &s);
    room.social_runtime.clear();
    let (west_tx, mut west_rx) = tokio::sync::mpsc::unbounded_channel();
    let (east_tx, mut east_rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut("lt-0-0").unwrap().tx = west_tx;
    room.players.get_mut("lt-1-1").unwrap().tx = east_tx;
    for p in room.players.values() {
        crate::systems::social_activities::transactions::enroll(&state, p);
    }
    let actual_room = state.get_or_create_room("linh_thu", 89);
    *actual_room.write().await = room;
    crate::systems::combat::tick_world(&state).await;
    let snapshot = |rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>| {
        let mut found = None;
        while let Ok(wire) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&wire).unwrap();
            if packet["op"] == "snap2" {
                found = Some(packet);
            }
        }
        found.expect("actual world tick must replicate a snapshot")
    };
    let west = snapshot(&mut west_rx);
    let east = snapshot(&mut east_rx);
    let has = |packet: &Value, field: &str, id: &str| {
        packet[field]
            .as_array()
            .expect("private full keyframe array")
            .iter()
            .any(|a| a["id"] == id)
    };
    assert_eq!(west["full"], true);
    assert_eq!(east["full"], true);
    assert!(
        !has(&west, "pf", "lt-1-0"),
        "hidden enemy human leaked: {west}"
    );
    assert!(
        !has(&west, "ef", "ltc:owner-1"),
        "hidden enemy clone leaked: {west}"
    );
    assert!(has(&west, "pf", "lt-0-1"), "own human must remain visible");
    assert!(
        has(&west, "ef", "ltc:owner-0"),
        "own clone must remain visible"
    );
    assert!(has(&east, "pf", "lt-1-0"), "east must see its own human");
    assert!(
        has(&east, "ef", "ltc:owner-1"),
        "east must see its own clone"
    );
    assert!(
        !has(&east, "pf", "lt-0-1"),
        "east cannot inherit west visibility"
    );
    assert!(
        !has(&east, "ef", "ltc:owner-0"),
        "east cannot inherit west clone visibility"
    );
}

#[tokio::test]
async fn linhthu_battle_actual_damage_kills_assists_streak_bounty_and_replays_are_exact() {
    let (_state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    s["roster"][3]["streak"] = json!(4);
    record_damage(
        &mut room,
        &mut s,
        "lt-0-0",
        "lt-1-0",
        100.,
        false,
        now + 31000,
    );
    record_damage(
        &mut room,
        &mut s,
        "lt-0-1",
        "lt-1-0",
        900.,
        true,
        now + 32000,
    );
    assert_eq!(s["scores"][0], 17);
    assert_eq!(s["roster"][0]["stats"]["tro"], 1.);
    assert_eq!(s["roster"][1]["stats"]["ha"], 1.);
    assert_eq!(s["roster"][3]["stats"]["chet"], 1.);
    assert_eq!(s["roster"][0]["stats"]["sat"], 0.1);
    assert_eq!(s["roster"][3]["respawnAt"], now + 37000);
    let old = s.clone();
    record_damage(
        &mut room,
        &mut s,
        "lt-0-1",
        "lt-1-0",
        900.,
        true,
        now + 32001,
    );
    assert_eq!(old, s);
}

#[tokio::test]
async fn linhthu_battle_comeback_reduces_damage_revives_fast_at_toggleable_destroyable_beacon() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    room.players.remove("lt-0-2");
    assert!((incoming_multiplier(&room, &s, "lt-0-0", now) - 0.94).abs() < 1e-9);
    s["scores"][1] = json!(40);
    record_damage(
        &mut room,
        &mut s,
        "lt-1-0",
        "lt-0-0",
        1000.,
        true,
        now + 31000,
    );
    assert_eq!(s["roster"][0]["respawnAt"], now + 34000);
    revives(&state, &mut room, &mut s, now + 33999);
    assert!(room.players["lt-0-0"].downed);
    revives(&state, &mut room, &mut s, now + 34000);
    assert!(!room.players["lt-0-0"].downed);
    assert!(room.players["lt-0-0"].x > 20. * 32.);
    assert_eq!(room.players["lt-0-0"].invuln_until_ms, now + 37000);
    s["ltBattle"]["beacons"][0]["tat"] = json!(now + 100000);
    record_damage(
        &mut room,
        &mut s,
        "lt-1-0",
        "lt-0-0",
        1000.,
        true,
        now + 38000,
    );
    revives(&state, &mut room, &mut s, now + 41000);
    assert!(room.players["lt-0-0"].x < 10. * 32.);
}

#[tokio::test]
async fn linhthu_battle_beacon_requires_eight_seconds_uncontested_and_returns_after_sixty() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    let (x, y) = position(&rules(&state)["BIA"][0]["pha"], (22., 13.5));
    let p = room.players.get_mut("lt-1-0").unwrap();
    p.x = x;
    p.y = y;
    beacons(&state, &room, &mut s, now + 31000, 7000);
    assert_eq!(s["ltBattle"]["beacons"][0]["tat"], 0);
    beacons(&state, &room, &mut s, now + 32000, 1000);
    assert_eq!(s["ltBattle"]["beacons"][0]["tat"], now + 92000);
    assert_eq!(s["roster"][3]["stats"]["bia"], 1.);
    place(&mut room, "lt-1-0", 76., 13.);
    beacons(&state, &room, &mut s, now + 92000, 1000);
    assert_eq!(s["ltBattle"]["beacons"][0]["tat"], 0);
}

#[tokio::test]
async fn linhthu_battle_clones_navigate_walkable_map_attack_die_and_respawn_without_fake_accounts()
{
    let (state, mut room, mut s, now) = fixture(true).await;
    begin(&mut room, &mut s, now);
    let id = "ltc:owner-0";
    let i = mi(&s, id).unwrap();
    let before = n(&s["mobs"][i], "x");
    clone_ai(&state, &mut room, &mut s, now + 35000, 1000);
    assert_ne!(n(&s["mobs"][i], "x"), before);
    assert!(walkable(
        &state,
        (n(&s["mobs"][i], "x") / 32.) as i32,
        (n(&s["mobs"][i], "y") / 32.) as i32
    ));
    let p = room.players.get_mut("lt-1-0").unwrap();
    p.x = n(&s["mobs"][i], "x") + 20.;
    p.y = n(&s["mobs"][i], "y");
    clone_ai(&state, &mut room, &mut s, now + 36000, 1000);
    assert!(room.players["lt-1-0"].hp < 1000.);
    let p = room.players.get_mut("lt-1-1").unwrap();
    p.x = n(&s["mobs"][i], "x");
    p.y = n(&s["mobs"][i], "y");
    assert!(hit(
        &state,
        &mut room,
        &mut s,
        "lt-1-1",
        id,
        1e9,
        now + 37000
    ));
    assert_eq!(s["mobs"][i]["dead"], true);
    assert_eq!(s["scores"][1], 5);
    revives(&state, &mut room, &mut s, now + 42000);
    assert_eq!(s["mobs"][i]["dead"], false);
    assert_eq!(s["mobs"][i]["hp"], 700.);
}

#[tokio::test]
async fn linhthu_battle_clone_snapshots_face_motion_and_bound_attack_then_return_to_idle() {
    let (state, mut room, mut s, now) = fixture(true).await;
    begin(&mut room, &mut s, now);
    let id = "ltc:owner-0";
    let i = mi(&s, id).unwrap();
    s["mobs"][i]["x"] = json!(40.5 * TILE);
    s["mobs"][i]["y"] = json!(13.5 * TILE);
    s["mobs"][i]["path"] = json!([{"x":41.5*TILE,"y":13.5*TILE}]);
    s["mobs"][i]["planAt"] = json!(now + 100000);
    clone_ai(&state, &mut room, &mut s, now + 35000, 100);
    assert_eq!(s["mobs"][i]["state"], "walk");
    assert_eq!(s["mobs"][i]["dir"], 2);
    sync_room(&state, &mut room, &s);
    assert_eq!(room.enemies[id].state, "walk");
    assert_eq!(room.enemies[id].dir, 2);
    s["mobs"][i]["path"] = json!([]);
    clone_ai(&state, &mut room, &mut s, now + 35100, 100);
    assert_eq!(s["mobs"][i]["state"], "idle");
    let p = room.players.get_mut("lt-1-0").unwrap();
    p.x = n(&s["mobs"][i], "x") - 20.;
    p.y = n(&s["mobs"][i], "y");
    clone_ai(&state, &mut room, &mut s, now + 36000, 100);
    s["ltBattle"]["lastTick"] = json!(now + 36000);
    assert!(room.players["lt-1-0"].hp < 1000.);
    assert_eq!(s["mobs"][i]["state"], "attack");
    assert_eq!(s["mobs"][i]["dir"], 1);
    assert_eq!(enemy_metadata(&s, id)["tg"], true);
    sync_room(&state, &mut room, &s);
    assert_eq!(room.enemies[id].state, "attack");
    assert_eq!(room.enemies[id].dir, 1);
    clone_ai(&state, &mut room, &mut s, now + 36200, 100);
    assert_eq!(s["mobs"][i]["state"], "attack");
    clone_ai(&state, &mut room, &mut s, now + 36500, 100);
    s["ltBattle"]["lastTick"] = json!(now + 36500);
    assert_eq!(s["mobs"][i]["state"], "idle");
    assert_eq!(enemy_metadata(&s, id)["tg"], false);
}

#[tokio::test]
async fn linhthu_battle_home_healing_turret_half_second_pulses_are_real() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    room.players.get_mut("lt-0-0").unwrap().hp = 100.;
    room.players.get_mut("lt-0-0").unwrap().bp_max = 5000.;
    room.players.get_mut("lt-0-1").unwrap().bp_max = 5000.;
    place(&mut room, "lt-0-1", 79.5, 13.);
    homes(&state, &mut room, &mut s, now + 31000, 1000);
    assert_eq!(room.players["lt-0-0"].hp, 220.);
    assert_eq!(room.players["lt-0-1"].hp, 650.);
    homes(&state, &mut room, &mut s, now + 31499, 0);
    assert_eq!(room.players["lt-0-1"].hp, 650.);
    homes(&state, &mut room, &mut s, now + 31500, 0);
    assert_eq!(room.players["lt-0-1"].hp, 300.);
}

#[tokio::test]
async fn linhthu_battle_native_controls_root_allows_hits_charm_suppresses_and_damage_wakes_sleep() {
    let (state, mut room, mut s, now) = fixture(true).await;
    begin(&mut room, &mut s, now);
    let id = "ltc:owner-0";
    let i = mi(&s, id).unwrap();
    let t = now + 35000;
    s["mobs"][i]["x"] = json!(42.5 * TILE);
    s["mobs"][i]["y"] = json!(13.5 * TILE);
    s["mobs"][i]["nextAttack"] = json!(0);
    let p = room.players.get_mut("lt-1-0").unwrap();
    p.x = 42.5 * TILE + 20.;
    p.y = 13.5 * TILE;
    sync_room(&state, &mut room, &s);
    crate::systems::combat::apply_status(
        &mut room,
        "lt-1-0",
        id,
        &json!({"kind":"root","time":3.}),
        100.,
        t,
    );
    let position = (s["mobs"][i]["x"].clone(), s["mobs"][i]["y"].clone());
    clone_ai(&state, &mut room, &mut s, t + 1, 100);
    assert!(room.players["lt-1-0"].hp < 1000.);
    assert_eq!(
        (s["mobs"][i]["x"].clone(), s["mobs"][i]["y"].clone()),
        position
    );
    s["mobs"][i]["nextAttack"] = json!(0);
    crate::systems::combat::apply_status(
        &mut room,
        "lt-1-0",
        id,
        &json!({"kind":"me","time":3.}),
        100.,
        t + 2,
    );
    let hp = room.players["lt-1-0"].hp;
    clone_ai(&state, &mut room, &mut s, t + 3, 100);
    assert_eq!(room.players["lt-1-0"].hp, hp);
    assert_eq!(s["mobs"][i]["state"], "idle");
    crate::systems::combat::apply_status(
        &mut room,
        "lt-1-0",
        id,
        &json!({"kind":"ngu","time":3.}),
        100.,
        t + 4,
    );
    assert!(room.enemies[id].stun_t > 0.);
    let before = n(&s["mobs"][i], "hp");
    assert!(hit(&state, &mut room, &mut s, "lt-1-0", id, 10., t + 5));
    assert!(n(&s["mobs"][i], "hp") < before);
    assert_eq!(room.enemies[id].stun_t, 0.);
    assert!(!room
        .combat_effects
        .contains_key(&format!("enemy_control:{id}:ngu")));
}

#[tokio::test]
async fn linhthu_battle_six_hundred_wins_timeout_ties_and_no_offline_score_backlog() {
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    for i in 0..3 {
        place(&mut room, &format!("lt-0-{i}"), 40. + i as f64, 14.);
    }
    s["scores"][0] = json!(599);
    tick(&state, &mut room, &mut s, now + 60000);
    assert_eq!(s["scores"][0], 600);
    assert_eq!(s["winner"], 0);
    assert_eq!(s["done"], true);
    let (_state2, mut room2, mut s2, now2) = fixture(false).await;
    begin(&mut room2, &mut s2, now2);
    tick(&state, &mut room2, &mut s2, now2 + 930001);
    assert_eq!(s2["winner"], -1);
    assert_eq!(s2["reason"], "het_gio");
}

#[tokio::test]
async fn linhthu_battle_canonical_damage_applies_minority_and_consumable_shield_once_even_internal()
{
    let (state, mut room, mut s, now) = fixture(false).await;
    begin(&mut room, &mut s, now);
    room.players.remove("lt-0-2");
    let p = room.players.get_mut("lt-0-0").unwrap();
    p.save[SAVE]["ltFruitShield"] = json!({"hp":200.,"until":now+60000});
    room.social_runtime.insert(INTERNAL.into(), json!(true));
    let dealt = damage_player_with_passives(
        &state,
        &mut room,
        "lt-1-0",
        "lt-0-0",
        300.,
        now + 31000,
        false,
    );
    assert!(
        (dealt - 82.).abs() < 1e-8,
        "300 × .94 minority − 200 shield; got {dealt}"
    );
    assert!((room.players["lt-0-0"].hp - 918.).abs() < 1e-8);
    assert_eq!(room.players["lt-0-0"].save[SAVE]["ltFruitShield"]["hp"], 0.);
    let next = damage_player_with_passives(
        &state,
        &mut room,
        "lt-1-0",
        "lt-0-0",
        100.,
        now + 32000,
        false,
    );
    assert!(
        (next - 94.).abs() < 1e-8,
        "shield must consume once, minority once"
    );
    room.players.get_mut("lt-0-0").unwrap().invuln_until_ms = now + 40000;
    assert_eq!(
        damage_player_with_passives(
            &state,
            &mut room,
            "lt-1-0",
            "lt-0-0",
            100.,
            now + 33000,
            false
        ),
        0.
    );
    room.social_runtime.remove(INTERNAL);
}
