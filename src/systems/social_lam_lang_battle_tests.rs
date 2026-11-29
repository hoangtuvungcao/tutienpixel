use super::*;
use crate::state::test_support;
use std::sync::Arc;

async fn fixture() -> (Arc<AppState>, MapRoom, Value, i64) {
    let state = test_support::state();
    let now = 1_000_000;
    let arc = state.get_or_create_room("lam_lang", 88);
    let mut room = arc.read().await.clone();
    room.enemies.clear();
    room.players.clear();
    room.loot.clear();
    room.social_runtime
        .insert(crate::systems::combat::COMBAT_STAGED.into(), json!(true));
    let members: Vec<_> = ["ll-a", "ll-b", "ll-c"]
        .iter()
        .map(|id| json!({"id":id,"oath":"kiem","lives":3,"abandoned":false,"healAt":now+63000}))
        .collect();
    let mut s = json!({"id":"ll-battle-test","kind":"lamlang","nativeLamLang":true,"human":true,"active":true,"admitted":true,"members":members,"phase":"tap_hop","map":"lam_lang","khu":88,"start":now,"gatherEnd":now+60000,"bossAt":now+420000,"end":now+900000,"menh":100,"done":false,"mobs":[],"objectives":[]});
    initialize(&state, &mut s, now);
    for id in ["ll-a", "ll-b", "ll-c"] {
        let mut p = test_support::player(&state);
        p.id = id.into();
        p.user_id = id.into();
        p.map_id = "lam_lang".into();
        p.khu = 88;
        p.hp = 1000.;
        p.hp_max = 1000.;
        p.bp = 0.;
        p.bp_max = 0.;
        p.atk = 1000.;
        p.x = 400.;
        p.y = 832.;
        p.save[SAVE] = s.clone();
        room.players.insert(id.into(), p);
    }
    (state, room, s, now)
}
fn index(s: &Value, id: &str) -> usize {
    rows(s).iter().position(|m| m["id"] == id).unwrap()
}
fn aim(room: &mut MapRoom, s: &Value, id: &str) {
    let i = index(s, id);
    let p = room.players.get_mut("ll-a").unwrap();
    p.x = n(&s["mobs"][i], "x");
    p.y = n(&s["mobs"][i], "y");
}
fn strike(state: &AppState, room: &mut MapRoom, s: &mut Value, id: &str, damage: f64, now: i64) {
    aim(room, s, id);
    assert!(hit(state, room, s, "ll-a", id, damage, now));
}
fn start(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    tick(state, room, s, now + 60000);
}
fn summon(state: &AppState, room: &mut MapRoom, s: &mut Value, now: i64) {
    start(state, room, s, now);
    spawn_boss(state, room, s, now + 60001);
}

#[tokio::test]
async fn lamlang_battle_real_public_geometry_waits_for_gather_and_runs_both_routes() {
    let (state, mut room, mut s, now) = fixture().await;
    assert_eq!(rows(&s).len(), 17);
    assert_eq!(s["objectives"].as_array().unwrap().len(), 3);
    assert_eq!(pillar_count(&s), 2);
    let before = s.clone();
    initialize(&state, &mut s, now + 1);
    assert_eq!(s, before);
    sync_room(&state, &mut room, &s);
    assert!(room.enemies.is_empty());
    start(&state, &mut room, &mut s, now);
    assert_eq!(s["phase"], "song_tuyen");
    assert_eq!(room.enemies.len(), 17);
    assert!((room.enemies["ll_tru_1"].x - 21.5 * 32.).abs() < 0.01);
    assert_eq!(s["objectives"][0]["guards"].as_array().unwrap().len(), 3);
    assert_eq!(s["objectives"][0]["x"], 47.5 * 32.);
    assert!(room.enemies.values().all(|e| !e.aggressive
        && e.speed == 0.
        && e.range == 0.
        && !e.natural_spawn
        && e.exp == 0));
    assert!(s["llBattle"]["balance"]["source"]
        .as_str()
        .unwrap()
        .contains("unpublished"));
}

#[tokio::test]
async fn lamlang_battle_native_controls_root_allows_hits_charm_suppresses_and_damage_wakes_sleep() {
    let (state, mut room, mut s, now) = fixture().await;
    start(&state, &mut room, &mut s, now);
    let t = now + 65000;
    let mut mob = rows(&s)
        .iter()
        .find(|m| m["static"] != true)
        .unwrap()
        .clone();
    mob["nextAttack"] = json!(0);
    let id = mob["id"].as_str().unwrap().to_owned();
    let (x, y) = (n(&mob, "x"), n(&mob, "y"));
    s["mobs"] = json!([mob]);
    room.players.retain(|id, _| id == "ll-a");
    let p = room.players.get_mut("ll-a").unwrap();
    p.x = x + 20.;
    p.y = y;
    p.hp = 1000.;
    p.invuln_until_ms = 0;
    sync_room(&state, &mut room, &s);
    crate::systems::combat::apply_status(
        &mut room,
        "ll-a",
        &id,
        &json!({"kind":"root","time":3.}),
        100.,
        t,
    );
    ai(&state, &mut room, &mut s, t + 1, 0.1);
    assert!(room.players["ll-a"].hp < 1000.);
    assert_eq!((n(&s["mobs"][0], "x"), n(&s["mobs"][0], "y")), (x, y));
    s["mobs"][0]["nextAttack"] = json!(0);
    crate::systems::combat::apply_status(
        &mut room,
        "ll-a",
        &id,
        &json!({"kind":"me","time":3.}),
        100.,
        t + 2,
    );
    let hp = room.players["ll-a"].hp;
    ai(&state, &mut room, &mut s, t + 3, 0.1);
    assert_eq!(room.players["ll-a"].hp, hp);
    assert_eq!(s["mobs"][0]["state"], "idle");
    crate::systems::combat::apply_status(
        &mut room,
        "ll-a",
        &id,
        &json!({"kind":"ngu","time":3.}),
        100.,
        t + 4,
    );
    assert!(room.enemies[&id].stun_t > 0.);
    let before = n(&s["mobs"][0], "hp");
    assert!(hit(&state, &mut room, &mut s, "ll-a", &id, 10., t + 5));
    assert!(n(&s["mobs"][0], "hp") < before);
    assert_eq!(room.enemies[&id].stun_t, 0.);
    assert!(!room
        .combat_effects
        .contains_key(&format!("enemy_control:{id}:ngu")));
}

#[tokio::test]
async fn lamlang_battle_cages_require_guards_range_deadline_and_rescue_once() {
    let (state, mut room, mut s, now) = fixture().await;
    start(&state, &mut room, &mut s, now);
    let o = s["objectives"][0].clone();
    let p = room.players.get_mut("ll-a").unwrap();
    p.x = n(&o, "x");
    p.y = n(&o, "y");
    assert_eq!(
        rescue(&state, &mut room, &mut s, "ll-a", "ll_lao_1", now + 60001)["ok"],
        false
    );
    for id in o["guards"].as_array().unwrap() {
        strike(
            &state,
            &mut room,
            &mut s,
            id.as_str().unwrap(),
            1e9,
            now + 60002,
        );
    }
    room.players.get_mut("ll-a").unwrap().x = 0.;
    assert_eq!(
        rescue(&state, &mut room, &mut s, "ll-a", "ll_lao_1", now + 60003)["ok"],
        false
    );
    let p = room.players.get_mut("ll-a").unwrap();
    p.x = n(&o, "x");
    p.y = n(&o, "y");
    s["menh"] = json!(50.);
    assert_eq!(
        rescue(&state, &mut room, &mut s, "ll-a", "ll_lao_1", now + 60004)["ok"],
        true
    );
    assert_eq!(n(&s, "menh"), 54.);
    assert_eq!(
        rescue(&state, &mut room, &mut s, "ll-a", "ll_lao_1", now + 60005)["ok"],
        false
    );
    assert_eq!(s["objectives"][0]["tt"], "cuu");
}

#[tokio::test]
async fn lamlang_battle_parallel_completion_warns_then_spawns_real_scaled_boss_early() {
    let (state, mut room, mut s, now) = fixture().await;
    start(&state, &mut room, &mut s, now);
    let ids: Vec<_> = rows(&s)
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    for id in ids {
        strike(&state, &mut room, &mut s, &id, 1e9, now + 60001);
    }
    for i in 0..3 {
        let o = s["objectives"][i].clone();
        let p = room.players.get_mut("ll-a").unwrap();
        p.x = n(&o, "x");
        p.y = n(&o, "y");
        assert_eq!(
            rescue(
                &state,
                &mut room,
                &mut s,
                "ll-a",
                o["id"].as_str().unwrap(),
                now + 60002
            )["ok"],
            true
        );
    }
    assert_eq!(lines(&s), (true, true));
    tick(&state, &mut room, &mut s, now + 60003);
    assert_eq!(s["llBattle"]["bossSpawnAt"], now + 65003);
    assert!(boss(&s).is_none());
    tick(&state, &mut room, &mut s, now + 65003);
    assert_eq!(s["phase"], "quyet_chien");
    let b = boss(&s).unwrap();
    assert_eq!(n(&s["mobs"][b], "max"), 36000.);
    assert!(room.enemies.contains_key("ll_ta_soai"));
}

#[tokio::test]
async fn lamlang_battle_sacrifice_and_deadline_spawn_are_real_and_once_only() {
    let (state, mut room, mut s, now) = fixture().await;
    start(&state, &mut room, &mut s, now);
    tick(&state, &mut room, &mut s, now + 150000);
    assert_eq!(s["objectives"][0]["tt"], "chet");
    assert_eq!(n(&s, "menh"), 90.);
    assert_eq!(shadow_count(&s), 1);
    tick(&state, &mut room, &mut s, now + 150001);
    assert_eq!(n(&s, "menh"), 90.);
    assert_eq!(shadow_count(&s), 1);
    tick(&state, &mut room, &mut s, now + 420000);
    assert!(boss(&s).is_some());
    assert_eq!(s["phase"], "quyet_chien");
    assert_eq!(pillar_count(&s), 2);
    assert_eq!(armor(&state, &s), 0.8);
}

#[tokio::test]
async fn lamlang_battle_oaths_armor_and_pillar_break_change_actual_damage() {
    let (state, mut room, mut s, now) = fixture().await;
    summon(&state, &mut room, &mut s, now);
    let b = boss(&s).unwrap();
    let before = n(&s["mobs"][b], "hp");
    strike(&state, &mut room, &mut s, "ll_ta_soai", 100., now + 60002);
    assert!((before - n(&s["mobs"][b], "hp") - 23.).abs() < 1e-6);
    strike(&state, &mut room, &mut s, "ll_tru_1", 1e9, now + 60003);
    strike(&state, &mut room, &mut s, "ll_tru_2", 1e9, now + 60004);
    let before = n(&s["mobs"][b], "hp");
    strike(&state, &mut room, &mut s, "ll_ta_soai", 100., now + 60005);
    assert!((before - n(&s["mobs"][b], "hp") - 207.).abs() < 1e-6);
    strike(&state, &mut room, &mut s, "ll_ta_soai", 1e9, now + 60006);
    assert_eq!(s["done"], true);
    assert_eq!(s["won"], true);
    assert_eq!(s["phase"], "xong");
    assert!(room.loot.is_empty());
}

#[tokio::test]
async fn lamlang_battle_player_count_rescales_health_without_healing_percent() {
    let (state, mut room, mut s, now) = fixture().await;
    start(&state, &mut room, &mut s, now);
    let i = index(&s, "ll_tru_1");
    s["mobs"][i]["hp"] = json!(n(&s["mobs"][i], "max") * 0.5);
    for j in 0..5 {
        s["members"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":format!("extra-{j}"),"oath":"kiem"}));
    }
    tick(&state, &mut room, &mut s, now + 60001);
    assert_eq!(n(&s["mobs"][i], "max"), 12000.);
    assert_eq!(n(&s["mobs"][i], "hp"), 6000.);
}

#[tokio::test]
async fn lamlang_battle_telegraphs_resolve_current_positions_and_apply_native_control() {
    let (state, mut room, mut s, now) = fixture().await;
    start(&state, &mut room, &mut s, now);
    queue(
        &mut s,
        json!({"kind":"area","at":now+61000,"pts":[{"x":400,"y":832}],"r":72,"pct":0.25,"root":2.5,"by":"ll_ta_soai"}),
    );
    room.players.get_mut("ll-b").unwrap().x = 600.;
    hazard_tick(&state, &mut room, &mut s, now + 61000);
    assert_eq!(room.players["ll-a"].hp, 750.);
    assert_eq!(room.players["ll-b"].hp, 1000.);
    assert_eq!(
        room.players["ll-a"].save["svCombatStatus"]["stun"]["until"],
        now + 63500
    );
    hazard_tick(&state, &mut room, &mut s, now + 62000);
    assert_eq!(room.players["ll-a"].hp, 750.);
}

#[tokio::test]
async fn lamlang_battle_pha_the_succeeds_from_real_damage_and_failure_costs_fate() {
    let (state, mut room, mut s, now) = fixture().await;
    summon(&state, &mut room, &mut s, now);
    s["menh"] = json!(50.);
    start_coop(&state, &room, &mut s, "pha_the", now + 60002);
    assert!(n(&s["llBattle"]["mechanic"], "need") > 0.);
    strike(&state, &mut room, &mut s, "ll_ta_soai", 10000., now + 60003);
    coop(&state, &mut room, &mut s, now + 60004, 1);
    assert!(s["llBattle"]["mechanic"].is_null());
    assert_eq!(n(&s, "menh"), 53.);
    assert_eq!(s["llBattle"]["stunUntil"], now + 65004);
    start_coop(&state, &room, &mut s, "pha_the", now + 70000);
    coop(&state, &mut room, &mut s, now + 80000, 1000);
    assert_eq!(n(&s, "menh"), 45.);
    assert!(room.players["ll-a"].hp <= 500.);
}

#[tokio::test]
async fn lamlang_battle_tran_nhan_requires_simultaneous_occupancy_for_public_hold_time() {
    let (state, mut room, mut s, now) = fixture().await;
    summon(&state, &mut room, &mut s, now);
    s["menh"] = json!(50.);
    start_coop(&state, &room, &mut s, "tran_nhan", now + 60002);
    let pts = s["llBattle"]["mechanic"]["points"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(pts.len(), 2);
    for (id, q) in ["ll-a", "ll-b"].iter().zip(pts) {
        let p = room.players.get_mut(*id).unwrap();
        p.x = n(&q, "x");
        p.y = n(&q, "y");
    }
    for t in 1..=6 {
        coop(&state, &mut room, &mut s, now + 60002 + t * 1000, 1000);
        assert!(!s["llBattle"]["mechanic"].is_null());
    }
    coop(&state, &mut room, &mut s, now + 66502, 500);
    assert!(s["llBattle"]["mechanic"].is_null());
    assert_eq!(n(&s, "menh"), 54.);
}

#[tokio::test]
async fn lamlang_battle_huyet_an_and_xich_use_real_shared_targets_and_oath_mitigation() {
    let (state, mut room, mut s, now) = fixture().await;
    summon(&state, &mut room, &mut s, now);
    s["members"][0]["oath"] = json!("menh");
    s["members"][1]["oath"] = json!("xuan");
    s["llBattle"]["next_huyet_an"] = json!(i64::MAX);
    s["llBattle"]["next_xich"] = json!(i64::MAX);
    s["llBattle"]["an"] =
        json!([{"target":"ll-a","until":now+61000,"need":2,"players":3,"max":1000}]);
    coop(&state, &mut room, &mut s, now + 61000, 1000);
    assert!(room.players["ll-a"].hp > room.players["ll-c"].hp);
    assert!(room.players["ll-c"].hp > 800.);
    s["llBattle"]["xich"] = json!({"until":now+62000,"pairs":[{"a":"ll-a","b":"ll-b"}]});
    room.players.get_mut("ll-b").unwrap().x = 1000.;
    let before = room.players["ll-a"].hp;
    coop(&state, &mut room, &mut s, now + 62000, 1000);
    assert!(room.players["ll-a"].hp < before);
    assert!(s["llBattle"]["xich"].is_null());
}

#[tokio::test]
async fn lamlang_battle_towers_projectile_travel_and_ramp_are_authoritative() {
    let (state, mut room, mut s, now) = fixture().await;
    start(&state, &mut room, &mut s, now);
    let tower = s["mobs"][index(&s, "ll_tru_1")].clone();
    s["mobs"] = json!([tower]);
    let p = room.players.get_mut("ll-a").unwrap();
    p.x = n(&s["mobs"][0], "x") + 100.;
    p.y = n(&s["mobs"][0], "y");
    ai(&state, &mut room, &mut s, now + 60001, 0.1);
    assert_eq!(room.players["ll-a"].hp, 1000.);
    hazard_tick(&state, &mut room, &mut s, now + 60300);
    assert_eq!(room.players["ll-a"].hp, 1000.);
    hazard_tick(&state, &mut room, &mut s, now + 60301);
    let first = 1000. - room.players["ll-a"].hp;
    assert!(first > 0.);
    ai(&state, &mut room, &mut s, now + 61201, 0.1);
    hazard_tick(&state, &mut room, &mut s, now + 61501);
    let second = 1000. - first - room.players["ll-a"].hp;
    assert!((second / first - 1.4).abs() < 1e-6);
}

#[tokio::test]
async fn lamlang_battle_invalid_hits_timeout_and_xuan_pulses_do_not_replay() {
    let (state, mut room, mut s, now) = fixture().await;
    let before = s["mobs"][0]["hp"].clone();
    let id = s["mobs"][0]["id"].as_str().unwrap().to_owned();
    strike(&state, &mut room, &mut s, &id, 1e9, now + 1);
    assert_eq!(s["mobs"][0]["hp"], before);
    start(&state, &mut room, &mut s, now);
    strike(&state, &mut room, &mut s, &id, f64::NAN, now + 60001);
    assert_eq!(s["mobs"][0]["hp"], before);
    s["members"][0]["oath"] = json!("xuan");
    s["members"][0]["healAt"] = json!(now + 63000);
    let p = room.players.get_mut("ll-a").unwrap();
    p.x = 400.;
    p.y = 832.;
    p.hp = 100.;
    tick(&state, &mut room, &mut s, now + 63000);
    assert_eq!(room.players["ll-a"].hp, 130.);
    tick(&state, &mut room, &mut s, now + 100000);
    assert_eq!(room.players["ll-a"].hp, 160.);
    tick(&state, &mut room, &mut s, now + 900000);
    assert_eq!(s["done"], true);
    assert_eq!(s["won"], false);
    assert_eq!(s["reason"], "het_gio");
}

#[tokio::test]
async fn lamlang_battle_reconnect_replays_only_live_warnings_without_advancing_them() {
    let (state, mut room, mut s, now) = fixture().await;
    summon(&state, &mut room, &mut s, now);
    let t = now + 65000;
    s["llBattle"]["mechanic"] = json!({"kind":"pha_the","until":t+4000,"need":400,"damage":125});
    s["llBattle"]["an"] = json!([{"target":"ll-a","until":t+1500,"need":2,"x":1,"y":2}]);
    s["llBattle"]["xich"] = json!({"until":t+3000,"pairs":[{"a":"ll-a","b":"ll-b"}]});
    s["llBattle"]["kimCuongUntil"] = json!(t + 2500);
    room.players.get_mut("ll-a").unwrap().x = 515.;
    schedule_area(
        &mut s,
        &room,
        "ll_ta_hoa",
        vec![json!({"x":50,"y":60})],
        72.,
        2000,
        0.2,
        0.,
        t,
    );
    let before = s.clone();
    let packets = replay_packets(&room, &s, t + 500);
    assert_eq!(s, before, "reconnect must not reset any live mechanic");
    assert_eq!(packets.len(), 5);
    let pt = packets.iter().find(|p| p["k"] == "ll_hl_pt").unwrap();
    assert_eq!(pt["w"], 3500);
    assert_eq!(pt["d"], 125);
    let an = packets.iter().find(|p| p["k"] == "ll_hl_an").unwrap();
    assert_eq!(an["tx"], 515.);
    assert_eq!(an["w"], 1000);
    assert!(packets
        .iter()
        .all(|p| p["op"] == "act" && p["replay"] == true));
    assert!(replay_packets(&room, &s, t + 5000).is_empty());
}

#[tokio::test]
async fn lamlang_battle_reconnect_restores_ring_progress_and_boss_weapon_metadata() {
    let (state, mut room, mut s, now) = fixture().await;
    summon(&state, &mut room, &mut s, now);
    let t = now + 65000;
    s["llBattle"]["lastTick"] = json!(t);
    s["llBattle"]["mechanic"] =
        json!({"kind":"tran_nhan","until":t+9000,"points":[{"x":400,"y":832}],"progress":3250});
    sync_room(&state, &mut room, &s);
    let boss = &room.enemies["ll_ta_soai"];
    assert_eq!(enemy_metadata(&s, boss)["vk"], s["llBattle"]["weapon"]);
    assert!(enemy_metadata(&s, &room.enemies["ll_tru_1"])
        .as_object()
        .unwrap()
        .is_empty());
    let packets = replay_packets(&room, &s, t);
    assert_eq!(packets[0]["k"], "ll_hl_tn");
    assert_eq!(packets[1]["k"], "ll_hl_tn_cn");
    assert_eq!(packets[1]["p"][0], 0.5);
    assert_eq!(packets[1]["c"][0], 3);
}
