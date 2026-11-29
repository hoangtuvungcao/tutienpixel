use super::*;
use crate::state::test_support;
use std::sync::Arc;

async fn fixture() -> (Arc<AppState>, MapRoom, Value, i64) {
    let state = test_support::state();
    let now = 1_000_000;
    let arc = state.get_or_create_room("tam_lo", 77);
    let mut room = arc.read().await.clone();
    room.enemies.clear();
    room.loot.clear();
    room.players.clear();
    room.social_runtime
        .insert(crate::systems::combat::COMBAT_STAGED.into(), json!(true));
    let mut roster_rows = Vec::new();
    for (id, side) in [("tl-blue", 0), ("tl-red", 1)] {
        let mut p = test_support::player(&state);
        p.id = id.into();
        p.user_id = id.into();
        p.name = id.into();
        p.map_id = "tam_lo".into();
        p.khu = 77;
        p.x = 1792.;
        p.y = 1792.;
        p.hp = 400.;
        p.hp_max = 400.;
        p.mp = 100.;
        p.mp_max = 100.;
        p.sp = 100.;
        p.sp_max = 100.;
        p.bp = 0.;
        p.bp_max = 100.;
        p.atk = 20.;
        p.skill_power = 20.;
        roster_rows.push(json!({"id":id,"name":id,"side":side,"alive":true,"kills":0,"deaths":0,"assists":0,"damage":0,"buffs":{}}));
        room.players.insert(id.into(), p);
    }
    let mut s = json!({"kind":"tamlo","human":true,"nativeTamLo":true,"active":true,"id":"test-lanes","map":"tam_lo","khu":77,
        "phase":"battle","readyAt":now,"start":now-25_000,"battleEnd":now+1_500_000,"end":now+1_560_000,"done":false,
        "power":20.,"vitality":400.,"roster":roster_rows,"mobs":[]});
    initialize(&state, &mut s, now);
    for p in room.players.values_mut() {
        p.save["svActivity"] = s.clone();
    }
    (state, room, s, now)
}

fn index(s: &Value, suffix: &str) -> usize {
    let id = id(s, suffix);
    rows(s).iter().position(|m| m["id"] == id).unwrap()
}
fn aim(room: &mut MapRoom, s: &Value, id: &str, i: usize) {
    let p = room.players.get_mut(id).unwrap();
    p.x = n(&s["mobs"][i], "x");
    p.y = n(&s["mobs"][i], "y");
}
fn strike(state: &AppState, room: &mut MapRoom, s: &mut Value, who: &str, i: usize, now: i64) {
    aim(room, s, who, i);
    let id = s["mobs"][i]["id"].as_str().unwrap().to_owned();
    assert!(hit(state, room, s, who, &id, 1e9, now));
}

#[tokio::test]
async fn tamlo_native_geometry_has_exact_public_twenty_four_structures_and_twelve_camps() {
    let (state, mut room, mut s, now) = fixture().await;
    assert_eq!(rows(&s).len(), 58);
    assert_eq!(rows(&s).iter().filter(|m| structure(m)).count(), 24);
    assert_eq!(s["battle"]["camps"].as_object().unwrap().len(), 12);
    for t in 0..2 {
        assert_eq!(
            rows(&s)
                .iter()
                .filter(|m| side(m) == t && structure(m))
                .count(),
            12
        );
    }
    for lane in 0..3 {
        for tier in 1..=3 {
            let a = &s["mobs"][index(&s, &format!("tru_0_{lane}_{tier}"))];
            let b = &s["mobs"][index(&s, &format!("tru_1_{lane}_{tier}"))];
            // Lanes 0 and 2 are mirror partners; middle mirrors itself.
            let partner = if lane == 0 {
                2
            } else if lane == 2 {
                0
            } else {
                1
            };
            let mirror = &s["mobs"][index(&s, &format!("tru_1_{partner}_{tier}"))];
            assert!((n(a, "hp") - n(b, "hp")).abs() < 0.01);
            assert!((n(a, "x") + n(mirror, "x") - 112. * O).abs() < 0.01);
            assert!((n(a, "y") + n(mirror, "y") - 112. * O).abs() < 0.01);
        }
    }
    let before = s.clone();
    initialize(&state, &mut s, now + 50_000);
    assert_eq!(s, before, "recovery cannot recreate objectives");
    sync_room(&state, &mut room, &s);
    assert_eq!(room.enemies.len(), 24);
    assert!(room.enemies.values().all(|e| !e.aggressive
        && e.speed == 0.
        && e.range == 0.
        && !e.natural_spawn
        && e.exp == 0));
    assert!(s["battle"]["balance"]["source"]
        .as_str()
        .unwrap()
        .contains("unpublished"));
}

#[tokio::test]
async fn tamlo_native_controls_root_allows_hits_charm_suppresses_and_damage_wakes_sleep() {
    let (state, mut room, mut s, now) = fixture().await;
    let t = now + 20000;
    let mut mob = rows(&s).iter().find(|m| side(m) < 0).unwrap().clone();
    mob["spawnAt"] = json!(now);
    mob["active"] = json!(true);
    mob["nextAttack"] = json!(0);
    mob["aggro"] = json!("tl-blue");
    let id = mob["id"].as_str().unwrap().to_owned();
    let (x, y) = (n(&mob, "x"), n(&mob, "y"));
    s["mobs"] = json!([mob]);
    room.players.retain(|id, _| id == "tl-blue");
    let p = room.players.get_mut("tl-blue").unwrap();
    p.x = x + 20.;
    p.y = y;
    p.invuln_until_ms = 0;
    sync_room(&state, &mut room, &s);
    crate::systems::combat::apply_status(
        &mut room,
        "tl-blue",
        &id,
        &json!({"kind":"root","time":3.}),
        100.,
        t,
    );
    fight(&state, &mut room, &mut s, t + 1, 0.1);
    assert!(room.players["tl-blue"].hp < 400.);
    assert_eq!((n(&s["mobs"][0], "x"), n(&s["mobs"][0], "y")), (x, y));
    s["mobs"][0]["nextAttack"] = json!(0);
    crate::systems::combat::apply_status(
        &mut room,
        "tl-blue",
        &id,
        &json!({"kind":"me","time":3.}),
        100.,
        t + 2,
    );
    let hp = room.players["tl-blue"].hp;
    fight(&state, &mut room, &mut s, t + 3, 0.1);
    assert_eq!(room.players["tl-blue"].hp, hp);
    assert_eq!(s["mobs"][0]["state"], "idle");
    crate::systems::combat::apply_status(
        &mut room,
        "tl-blue",
        &id,
        &json!({"kind":"ngu","time":3.}),
        100.,
        t + 4,
    );
    assert!(room.enemies[&id].stun_t > 0.);
    let before = n(&s["mobs"][0], "hp");
    assert!(hit(&state, &mut room, &mut s, "tl-blue", &id, 10., t + 5));
    assert!(n(&s["mobs"][0], "hp") < before);
    assert_eq!(room.enemies[&id].stun_t, 0.);
    assert!(!room
        .combat_effects
        .contains_key(&format!("enemy_control:{id}:ngu")));
}

#[tokio::test]
async fn tamlo_waves_obey_first_clock_stagger_cannon_cadence_growth_and_lane_polylines() {
    let (state, mut room, mut s, now) = fixture().await;
    tick(&state, &mut room, &mut s, now + 14_999);
    assert_eq!(s["battle"]["wave"], 0);
    tick(&state, &mut room, &mut s, now + 15_000);
    assert_eq!(s["battle"]["wave"], 1);
    let first: Vec<_> = rows(&s).iter().filter(|m| m["wave"] == 1).collect();
    assert_eq!(first.len(), 30);
    let a = first
        .iter()
        .find(|m| m["side"] == 0 && m["lane"] == 0)
        .unwrap();
    assert!(
        (n(a, "x") - 11.5 * O).abs() < 0.01,
        "top lane initially travels straight up"
    );
    assert_eq!(first.iter().filter(|m| m["active"] == true).count(), 6);
    assert_eq!(
        first
            .iter()
            .filter(|m| m["spawnAt"] == now + 15_900)
            .count(),
        6
    );
    tick(&state, &mut room, &mut s, now + 45_000);
    tick(&state, &mut room, &mut s, now + 75_000);
    let third: Vec<_> = rows(&s).iter().filter(|m| m["wave"] == 3).collect();
    assert_eq!(third.len(), 36);
    assert_eq!(third.iter().filter(|m| kind(m) == "linh_phao").count(), 6);
    let m = third.iter().find(|m| kind(m) == "linh_can").unwrap();
    assert!((n(m, "baseMax") - 5.5 * 20. * 1.05).abs() < 0.01);
    assert_eq!(s["battle"]["nextWave"], now + 105_000);
    // A resumed room launches one fresh wave instead of replaying a backlog.
    tick(&state, &mut room, &mut s, now + 500_000);
    assert_eq!(s["battle"]["wave"], 4);
    assert!(rows(&s).len() <= MAX_UNITS);
}

#[tokio::test]
async fn tamlo_structure_chain_blocks_friendly_remote_early_and_forged_hits_then_real_nexus_wins() {
    let (state, mut room, mut s, now) = fixture().await;
    let outer = index(&s, "tru_1_1_1");
    let inner = index(&s, "tru_1_1_2");
    let nexus = index(&s, "nha_1");
    let before = s["mobs"][inner]["hp"].clone();
    strike(&state, &mut room, &mut s, "tl-blue", inner, now + 1);
    assert_eq!(s["mobs"][inner]["hp"], before);
    let own = index(&s, "tru_0_1_1");
    let before = s["mobs"][own]["hp"].clone();
    strike(&state, &mut room, &mut s, "tl-blue", own, now + 1);
    assert_eq!(s["mobs"][own]["hp"], before);
    let target = s["mobs"][outer]["id"].as_str().unwrap().to_owned();
    room.players.get_mut("tl-blue").unwrap().x = 0.;
    room.players.get_mut("tl-blue").unwrap().y = 0.;
    let before = s["mobs"][outer]["hp"].clone();
    assert!(hit(
        &state,
        &mut room,
        &mut s,
        "tl-blue",
        &target,
        1e9,
        now + 1
    ));
    assert_eq!(s["mobs"][outer]["hp"], before);
    aim(&mut room, &s, "tl-blue", outer);
    s["phase"] = json!("prepare");
    assert!(hit(&state, &mut room, &mut s, "tl-blue", &target, 1e9, now));
    assert_eq!(s["mobs"][outer]["hp"], before);
    s["phase"] = json!("battle");
    assert!(hit(
        &state,
        &mut room,
        &mut s,
        "tl-blue",
        &target,
        f64::INFINITY,
        now + 1
    ));
    assert_eq!(s["mobs"][outer]["hp"], before);
    strike(&state, &mut room, &mut s, "tl-blue", outer, now + 1);
    strike(&state, &mut room, &mut s, "tl-blue", inner, now + 2);
    let third = index(&s, "tru_1_1_3");
    strike(&state, &mut room, &mut s, "tl-blue", third, now + 3);
    assert_eq!(s["battle"]["destroyed"][0], 3);
    assert!(protected(&s, &s["mobs"][nexus]));
    for k in 0..2 {
        let i = index(&s, &format!("tru_1_nha_{k}"));
        assert!(!protected(&s, &s["mobs"][i]));
        strike(&state, &mut room, &mut s, "tl-blue", i, now + 4 + k);
    }
    assert!(!protected(&s, &s["mobs"][nexus]));
    strike(&state, &mut room, &mut s, "tl-blue", nexus, now + 6);
    assert_eq!(s["winner"], 0);
    assert_eq!(s["done"], true);
    assert_eq!(s["phase"], "result");
    assert_eq!(s["reason"], "nha");
    assert_eq!(s["battle"]["destroyed"][0], 5);
}

#[tokio::test]
async fn tamlo_jungle_spawns_and_all_dead_camp_respawns_once_with_real_bound_buffs() {
    let (state, mut room, mut s, now) = fixture().await;
    tick(&state, &mut room, &mut s, now + 11_999);
    assert_eq!(
        rows(&s)
            .iter()
            .filter(|m| m["camp"].is_string() && m["active"] == true)
            .count(),
        0
    );
    tick(&state, &mut room, &mut s, now + 12_000);
    assert_eq!(
        rows(&s)
            .iter()
            .filter(|m| m["camp"].is_string() && m["active"] == true)
            .count(),
        34
    );
    let bag = room.players["tl-blue"].save["bag"].clone();
    let camp: Vec<_> = rows(&s)
        .iter()
        .enumerate()
        .filter(|(_, m)| m["camp"] == "bai_lam_0")
        .map(|(i, _)| i)
        .collect();
    strike(&state, &mut room, &mut s, "tl-blue", camp[0], now + 12_001);
    assert!(buff(&s, "tl-blue", "lam", now + 12_002));
    assert_eq!(movement_multiplier(&s, "tl-blue", now + 12_002), 1.12);
    for i in camp.iter().skip(1) {
        strike(&state, &mut room, &mut s, "tl-blue", *i, now + 12_002);
    }
    assert_eq!(s["battle"]["camps"]["bai_lam_0"]["spawnAt"], now + 162_002);
    tick(&state, &mut room, &mut s, now + 162_001);
    assert!(camp.iter().all(|i| s["mobs"][*i]["dead"] == true));
    tick(&state, &mut room, &mut s, now + 162_002);
    assert!(camp.iter().all(|i| s["mobs"][*i]["dead"] == false));
    assert_eq!(
        room.players["tl-blue"].save["bag"], bag,
        "native battlefield units never award map loot"
    );
    assert_eq!(movement_multiplier(&s, "tl-blue", now + 162_002), 1.);
}

#[tokio::test]
async fn tamlo_dragon_and_baron_have_real_spawn_clocks_team_buffs_limits_and_minion_empowerment() {
    let (state, mut room, mut s, now) = fixture().await;
    tick(&state, &mut room, &mut s, now + 179_999);
    assert!(!rows(&s).iter().any(|m| kind(m) == "rong"));
    tick(&state, &mut room, &mut s, now + 180_000);
    let dragon = rows(&s).iter().position(|m| kind(m) == "rong").unwrap();
    strike(&state, &mut room, &mut s, "tl-blue", dragon, now + 180_001);
    assert_eq!(s["battle"]["dragon"]["dd"], json!([1, 0]));
    assert!((damage_multiplier(&s, "tl-blue", now + 180_002) - 1.04).abs() < 1e-9);
    assert!((damage_reduction(&s, "tl-blue", now + 180_002) - 0.04).abs() < 1e-9);
    assert_eq!(s["battle"]["dragon"]["spawnAt"], now + 420_001);
    tick(&state, &mut room, &mut s, now + 480_000);
    let baron = rows(&s).iter().position(|m| kind(m) == "baron").unwrap();
    strike(&state, &mut room, &mut s, "tl-blue", baron, now + 480_001);
    assert_eq!(s["battle"]["baron"]["den"], json!([now + 660_001, 0]));
    assert!((damage_multiplier(&s, "tl-blue", now + 480_002) - 1.19).abs() < 1e-9);
    tick(&state, &mut room, &mut s, now + 480_002);
    assert!(rows(&s)
        .iter()
        .any(|m| minion(m) && side(m) == 0 && m["empowered"] == true));
    assert!(!rows(&s)
        .iter()
        .any(|m| minion(m) && side(m) == 1 && m["empowered"] == true));
    for expected in 2..=4 {
        let at = ms(&s["battle"]["dragon"], "spawnAt").max(ms(&s["battle"], "lastTick") + 1);
        tick(&state, &mut room, &mut s, at);
        let i = rows(&s).iter().position(|m| kind(m) == "rong").unwrap();
        strike(&state, &mut room, &mut s, "tl-blue", i, at + 1);
        assert_eq!(s["battle"]["dragon"]["kills"], expected);
    }
    assert_eq!(s["battle"]["dragon"]["kills"], 4);
    assert_eq!(s["battle"]["dragon"]["spawnAt"], i64::MAX);
}

#[tokio::test]
async fn tamlo_native_lanes_fight_each_other_and_towers_prioritize_minions_then_ramp_player_hits() {
    let (state, mut room, mut s, now) = fixture().await;
    let original = s.clone();
    let outer = index(&s, "tru_0_1_1");
    let tower = s["mobs"][outer].clone();
    let (x, y) = (n(&tower, "x"), n(&tower, "y"));
    let mut creep = unit(&state, &s, "test-creep", "linh_can", 1, x + 80., y, now);
    creep["active"] = json!(true);
    s["mobs"] = json!([tower, creep]);
    room.players.get_mut("tl-red").unwrap().x = x + 50.;
    room.players.get_mut("tl-red").unwrap().y = y;
    let hp = room.players["tl-red"].hp;
    tick(&state, &mut room, &mut s, now + 1);
    assert!(n(&s["mobs"][1], "hp") < n(&original, "power") * 5.5);
    assert_eq!(room.players["tl-red"].hp, hp);
    s["mobs"][1]["dead"] = json!(true);
    s["mobs"][1]["hp"] = json!(0.);
    tick(&state, &mut room, &mut s, now + 1001);
    assert!((room.players["tl-red"].hp - (hp - 32.)).abs() < 0.001);
    tick(&state, &mut room, &mut s, now + 2001);
    assert!((room.players["tl-red"].hp - (hp - 80.)).abs() < 0.001);
    let mut a = unit(&state, &s, "a", "linh_can", 0, 1700., 1700., now);
    let mut b = unit(&state, &s, "b", "linh_can", 1, 1730., 1700., now);
    a["active"] = json!(true);
    b["active"] = json!(true);
    a["hp"] = json!(8.);
    b["hp"] = json!(8.);
    s["mobs"] = json!([a, b]);
    for p in room.players.values_mut() {
        p.x = 500.;
        p.y = 500.;
    }
    tick(&state, &mut room, &mut s, now + 3001);
    assert!(rows(&s).iter().any(|m| m["dead"] == true));
    assert!(room
        .enemies
        .values()
        .filter(|e| e.id.contains(":tl:a") || e.id.contains(":tl:b"))
        .all(|e| e.hp == 0. || e.hp == 8.));
}

#[tokio::test]
async fn tamlo_fountains_apply_exact_half_second_healing_and_hostile_damage_without_backlog() {
    let (state, mut room, mut s, now) = fixture().await;
    for p in room.players.values_mut() {
        p.x = 6.5 * O;
        p.y = 105.5 * O;
    }
    {
        let p = room.players.get_mut("tl-blue").unwrap();
        p.hp = 100.;
        p.mp = 0.;
        p.sp = 0.;
        p.bp = 0.;
    }
    tick(&state, &mut room, &mut s, now + 500);
    assert!((room.players["tl-blue"].hp - 148.).abs() < 0.01);
    assert!((room.players["tl-blue"].mp - 12.).abs() < 0.01);
    assert!((room.players["tl-red"].hp - 260.).abs() < 0.01);
    tick(&state, &mut room, &mut s, now + 600);
    assert!((room.players["tl-blue"].hp - 148.).abs() < 0.01);
    assert!((room.players["tl-red"].hp - 260.).abs() < 0.01);
    tick(&state, &mut room, &mut s, now + 1000);
    assert!((room.players["tl-blue"].hp - 196.).abs() < 0.01);
    assert!((room.players["tl-red"].hp - 120.).abs() < 0.01);
    tick(&state, &mut room, &mut s, now + 20_000);
    assert!(room.players["tl-red"].downed);
    assert!(
        (room.players["tl-blue"].hp - 244.).abs() < 0.01,
        "resume applies one fountain pulse"
    );
    room.players.get_mut("tl-blue").unwrap().x = 1792.;
    room.players.get_mut("tl-blue").unwrap().y = 1792.;
    tick(&state, &mut room, &mut s, now + 21_000);
    assert_eq!(s["roster"][0]["insideFountain"], false);
    assert_eq!(
        room.players["tl-blue"].invuln_until_ms,
        now + 23_000,
        "leaving the fountain grants the complete two-second shield"
    );
}

#[tokio::test]
async fn tamlo_kill_buffs_transfer_and_assist_heals_do_not_duplicate_wrapper_score_counters() {
    let (_state, mut room, mut s, now) = fixture().await;
    s["roster"].as_array_mut().unwrap().push(json!({"id":"tl-assist","side":0,"alive":true,"kills":0,"deaths":0,"assists":0,"damage":0,"buffs":{}}));
    s["roster"][1]["buffs"] = json!({"lam":now+50_000,"xich":now+40_000});
    record_player_damage(&mut s, "tl-assist", "tl-red", 10., false, now - 500);
    record_player_damage(&mut s, "tl-blue", "tl-red", 100., true, now);
    assert_eq!(s["roster"][0]["kills"], 0);
    assert_eq!(s["roster"][1]["deaths"], 0);
    assert_eq!(s["roster"][2]["assists"], 0);
    assert_eq!(s["roster"][0]["buffs"]["satKhi"], 1);
    assert_eq!(s["roster"][0]["healPending"], 0.25);
    assert_eq!(s["roster"][2]["healPending"], 0.12);
    assert!(buff(&s, "tl-blue", "lam", now));
    assert!(buff(&s, "tl-blue", "xich", now));
    assert!(!buff(&s, "tl-red", "lam", now));
    let before = s.clone();
    record_player_kill(&mut s, "tl-blue", "tl-red", now);
    assert_eq!(s, before);
    assert!((damage_multiplier(&s, "tl-blue", now) - 1.25).abs() < 1e-9);
    room.players.get_mut("tl-blue").unwrap().hp = 100.;
}

#[tokio::test]
async fn tamlo_native_metadata_and_team_vision_match_rendered_structure_and_baron_states() {
    let (state, mut room, s, now) = fixture().await;
    let inner = index(&s, "tru_1_1_2");
    let eid = s["mobs"][inner]["id"].as_str().unwrap();
    let meta = enemy_metadata(&s, eid);
    assert_eq!(meta["tm"], 1);
    assert_eq!(meta["tg2"], 2);
    assert_eq!(meta["kh"], true);
    assert!(!visible(&state, &room, &s, "tl-blue", eid));
    aim(&mut room, &s, "tl-blue", inner);
    assert!(visible(&state, &room, &s, "tl-blue", eid));
    assert!(visible(&state, &room, &s, "tl-red", eid));
    assert!(enemy_metadata(&s, "forged").is_null());
    assert_eq!(ms(&s["battle"], "lastTick"), now);
}

#[tokio::test]
async fn tamlo_timeout_uses_public_towers_then_player_kills_then_nexus_health_tiebreaks() {
    let (state, room, base, now) = fixture().await;
    for mode in 0..4 {
        let mut s = base.clone();
        let mut room = room.clone();
        if mode == 0 {
            s["battle"]["destroyed"] = json!([0, 1]);
        }
        if mode == 1 {
            s["roster"][0]["kills"] = json!(2);
            s["roster"][1]["kills"] = json!(1);
        }
        if mode == 2 {
            let i = index(&s, "nha_0");
            s["mobs"][i]["hp"] = json!(n(&s["mobs"][i], "max") * 0.5);
        }
        tick(&state, &mut room, &mut s, now + 1_500_000);
        assert_eq!(s["done"], true);
        assert_eq!(
            s["winner"],
            match mode {
                0 | 2 => 1,
                1 => 0,
                _ => -1,
            }
        );
        assert_eq!(s["reason"], "het_gio");
    }
}

#[tokio::test]
async fn tamlo_spawn_hits_and_deaths_do_not_leak_through_team_fog() {
    let (state, mut room, mut s, now) = fixture().await;
    let target = s["mobs"][index(&s, "tru_1_1_1")].clone();
    let eid = target["id"].as_str().unwrap().to_owned();
    s["mobs"] = json!([target]);
    let (blue_tx, mut blue_rx) = tokio::sync::mpsc::unbounded_channel();
    let (red_tx, mut red_rx) = tokio::sync::mpsc::unbounded_channel();
    let (spectator_tx, mut spectator_rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut("tl-blue").unwrap().tx = blue_tx;
    room.players.get_mut("tl-red").unwrap().tx = red_tx;
    let mut spectator = room.players["tl-blue"].clone();
    spectator.id = "tl-spectator".into();
    spectator.user_id = spectator.id.clone();
    spectator.tx = spectator_tx;
    spectator.save["svActivity"]["spectator"] = json!(true);
    room.players.insert(spectator.id.clone(), spectator);
    assert!(!visible(&state, &room, &s, "tl-blue", &eid));
    sync_room(&state, &mut room, &s);
    hurt_unit(&state, &mut room, &mut s, 0, "unseen-creep", 0, 1., now + 1);
    hurt_unit(
        &state,
        &mut room,
        &mut s,
        0,
        "unseen-creep",
        0,
        1e9,
        now + 2,
    );
    assert!(
        blue_rx.try_recv().is_err(),
        "hidden units publish no side channel packets"
    );
    for receiver in [&mut red_rx, &mut spectator_rx] {
        let packets: Vec<Value> = std::iter::from_fn(|| receiver.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert_eq!(
            packets
                .iter()
                .map(|v| v["op"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["spawn", "hit", "hit", "kill"]
        );
        assert_eq!(packets[0]["e"]["id"], eid);
    }
    room.players.get_mut("tl-red").unwrap().save["svActivity"]["id"] = json!("other-session");
    assert!(!visible(&state, &room, &s, "tl-red", &eid));
}

#[tokio::test]
async fn tamlo_minions_resume_the_route_without_teleporting_after_a_target_detour() {
    let (state, mut room, mut s, now) = fixture().await;
    let (x, y, _) = lane_point(&state, 1, 0.25);
    let mut creep = unit(&state, &s, "detour-creep", "linh_can", 0, x, y, now);
    creep["lane"] = json!(1);
    creep["f"] = json!(0.1);
    s["mobs"] = json!([creep]);
    let red = room.players.get_mut("tl-red").unwrap();
    red.x = x + 200.;
    red.y = y;
    tick(&state, &mut room, &mut s, now + 1000);
    let (after_x, after_y) = (n(&s["mobs"][0], "x"), n(&s["mobs"][0], "y"));
    assert!((after_x - x).hypot(after_y - y) <= 90.0001);
    assert!(n(&s["mobs"][0], "f") > 0.25);
    room.players.get_mut("tl-red").unwrap().x = 0.;
    room.players.get_mut("tl-red").unwrap().y = 0.;
    tick(&state, &mut room, &mut s, now + 2000);
    assert!((n(&s["mobs"][0], "x") - after_x).hypot(n(&s["mobs"][0], "y") - after_y) <= 90.0001);
    assert!(n(&s["mobs"][0], "f") > 0.25);
}
