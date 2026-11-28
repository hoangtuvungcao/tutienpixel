use super::*;
use crate::state::{test_support, SectRecord};
use std::sync::Arc;

fn at() -> i64 {
    chrono::DateTime::parse_from_rfc3339("2026-11-26T20:16:00+07:00")
        .unwrap()
        .timestamp_millis()
}

async fn fixture() -> (Arc<AppState>, MapRoom, Vec<String>) {
    let state = test_support::state();
    let mut room = state
        .get_or_create_room("dong_mach_ngam", 1)
        .read()
        .await
        .clone();
    let mut ids = Vec::new();
    for i in 0..6 {
        let mut p = test_support::player(&state);
        p.id = format!("raid-person-{i}");
        p.user_id = p.id.clone();
        p.name = format!("Tu sĩ {i}");
        p.map_id = "dong_mach_ngam".into();
        p.khu = 1;
        p.x = 656.0;
        p.y = 480.0;
        p.atk = 40.0;
        p.save["realm"] = json!("luyen_khi_13");
        p.save[SAVE] = Value::Null;
        p.hp = 100.0;
        p.hp_max = 100.0;
        p.bp = 0.0;
        p.bp_max = 0.0;
        p.invuln_until_ms = 0;
        p.last_combat_ms = 0;
        p.sect_id = Some(format!("raid-sect-{}", i / 3));
        super::super::super::transactions::enroll(&state, &p);
        ids.push(p.id.clone());
        room.players.insert(p.id.clone(), p);
    }
    for side in 0..2 {
        let sect = SectRecord {
            id: format!("raid-sect-{side}"),
            ten: format!("Tông {side}"),
            phe: "chinh_dao".into(),
            chu_id: ids[side * 3].clone(),
            chu_ten: format!("Tu sĩ {}", side * 3),
            cap: 1,
            quy: 0,
            thong_bao: String::new(),
            co: json!({"taoLuc":at()-16*60_000-3*HOUR}),
            thanh_vien: ids[side * 3..side * 3 + 3]
                .iter()
                .map(|id| json!({"id":id,"vaoLuc":at()-16*60_000-3*HOUR}))
                .collect(),
            don_xin: vec![],
        };
        state.sects.insert(sect.id.clone(), sect);
    }
    state.try_save_sects().unwrap();
    let lock = lock_roster(&state, at() - 16 * 60_000).unwrap();
    assert_eq!(lock["postponed"], false);
    (state, room, ids)
}

fn enter_all(state: &AppState, room: &mut MapRoom, ids: &[String]) {
    for id in ids {
        let r = handle(state, room, id, "huthien", "vao", &json!({}), at()).unwrap();
        assert_eq!(r["ok"], true, "{r}");
    }
}

fn save_room(state: &AppState, room: &mut MapRoom) {
    let mut players: Vec<_> = room.players.values().cloned().collect();
    state
        .transact_players_state(&mut players, |_| (json!({"ok":true}), true))
        .unwrap();
    for p in players {
        room.players.insert(p.id.clone(), p);
    }
}

fn move_floor(state: &AppState, room: &mut MapRoom, stage: usize, now: i64) {
    let id = room.players.values().next().unwrap().save[SAVE]["id"].clone();
    let mut s = latest(state, room, &id).unwrap();
    for m in s["roster"].as_array_mut().unwrap() {
        m["stage"] = json!(stage);
    }
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    revision(&mut draft.room, &mut s);
    assert!(draft.publish(state, room, "huthien.test.floor"));
    room.map_id = MAPS[stage - 1].into();
    room.khu = s["khu"].as_u64().unwrap() as u32;
    room.enemies.clear();
    room.social_runtime.clear();
    for p in room.players.values_mut() {
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        p.x = 880.0;
        p.y = 624.0;
        super::super::super::ack_activity_warp(p);
    }
    save_room(state, room);
    tick(state, room, now);
}

fn edit_session(state: &AppState, room: &mut MapRoom, change: impl FnOnce(&mut Value)) {
    let id = room.players.values().next().unwrap().save[SAVE]["id"].clone();
    let mut s = latest(state, room, &id).unwrap();
    change(&mut s);
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    revision(&mut draft.room, &mut s);
    assert!(draft.publish(state, room, "huthien.test.state"));
}

#[test]
fn hu_thien_calendar_has_exact_lock_start_admission_and_end_boundaries() {
    let start = at();
    let ky = calendar(start);
    assert_eq!(ky["baoLuc"], start - 960_000);
    assert_eq!(ky["dongCuaLuc"], start + 1_200_000);
    assert_eq!(ky["ketThucLuc"], start + 1_800_000);
    assert_eq!(calendar(start - 1)["batDauLuc"], start);
    assert_eq!(calendar(start + 1_800_000)["batDauLuc"], start + 7 * DAY);
    assert!(minimum_age(Some(start - 3 * HOUR), start));
    assert!(!minimum_age(Some(start - 3 * HOUR + 1), start));
}

#[tokio::test]
async fn hu_thien_roster_locks_real_aged_sects_and_survives_membership_changes_and_restart() {
    let (state, _, ids) = fixture().await;
    let lock = state.runtime_document(JOURNAL).unwrap();
    assert_eq!(lock["teams"].as_array().unwrap().len(), 2);
    state
        .sects
        .get_mut("raid-sect-0")
        .unwrap()
        .thanh_vien
        .clear();
    assert_eq!(lock_roster(&state, at() + 1000).unwrap(), lock);
    let restarted = test_support::restart(&state);
    assert_eq!(restarted.runtime_document(JOURNAL), Some(lock));
    assert!(restarted.accounts.contains_key(&ids[0]));
}

#[tokio::test]
async fn hu_thien_admission_rejects_outsiders_clones_wrong_location_and_late_entry() {
    let (state, mut room, ids) = fixture().await;
    let before = room.players[&ids[0]].save.clone();
    room.players.get_mut(&ids[0]).unwrap().x = 0.0;
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "vao",
            &json!({}),
            at()
        )
        .unwrap()["ok"],
        false
    );
    room.players.get_mut(&ids[0]).unwrap().x = 656.0;
    room.players.get_mut(&ids[0]).unwrap().user_id = "npc".into();
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "vao",
            &json!({}),
            at()
        )
        .unwrap()["ok"],
        false
    );
    room.players.get_mut(&ids[0]).unwrap().user_id = ids[0].clone();
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "vao",
            &json!({}),
            at() + 1_200_000
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
    let mut outsider = room.players[&ids[0]].clone();
    outsider.id = "outsider".into();
    outsider.user_id = outsider.id.clone();
    super::super::super::transactions::enroll(&state, &outsider);
    room.players.insert(outsider.id.clone(), outsider);
    assert_eq!(
        handle(
            &state,
            &mut room,
            "outsider",
            "huthien",
            "vao",
            &json!({}),
            at()
        )
        .unwrap()["ok"],
        false
    );
}

#[tokio::test]
async fn hu_thien_admission_storage_failure_rolls_back_then_shared_raid_admits_opposing_sects() {
    let (state, mut room, ids) = fixture().await;
    let before = room.players[&ids[0]].save.clone();
    test_support::fail_writes(&state, true);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "vao",
            &json!({}),
            at()
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(room.players[&ids[0]].save, before);
    assert!(state
        .runtime_document(&document_key(&calendar(at())["id"]).unwrap())
        .is_none());
    test_support::fail_writes(&state, false);
    enter_all(&state, &mut room, &ids);
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert_eq!(s["roster"].as_array().unwrap().len(), 6);
    assert_ne!(s["roster"][0]["side"], s["roster"][3]["side"]);
    for id in &ids {
        assert_eq!(room.players[id].save[SAVE]["id"], s["id"]);
        assert_eq!(room.players[id].save[SAVE]["training"], false);
    }
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted
            .runtime_document(&document_key(&s["id"]).unwrap())
            .unwrap()["roster"],
        s["roster"]
    );
}

#[tokio::test]
async fn hu_thien_actual_guardian_damage_assigns_one_token_to_damage_owner_and_sect_gate_only() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 1, at() + 1);
    let guardians: Vec<_> = room.players[&ids[0]].save[SAVE]["raidFloors"][0]["mobs"]
        .as_array()
        .unwrap()
        .iter()
        .take(3)
        .map(|m| {
            (
                m["id"].as_str().unwrap().to_owned(),
                m["hp"].as_f64().unwrap(),
            )
        })
        .collect();
    let hp = guardians[0].1;
    hit(
        &state,
        &mut room,
        &ids[0],
        &guardians[0].0,
        hp * 0.75,
        at() + 2,
    );
    hit(&state, &mut room, &ids[3], &guardians[0].0, hp, at() + 3);
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert_eq!(member(&s, &ids[0]).unwrap()["tokens"], 1);
    assert_eq!(member(&s, &ids[3]).unwrap()["tokens"], 0);
    for (enemy, _) in guardians.iter().skip(1) {
        hit(&state, &mut room, &ids[0], enemy, 1e12, at() + 4);
    }
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert_eq!(member(&s, &ids[0]).unwrap()["tokens"], 3);
    assert!(gate(&s, &ids[0], 1, 2, at() + 5));
    assert!(!gate(&s, &ids[3], 1, 2, at() + 5));
    let rev = s["revision"].clone();
    hit(&state, &mut room, &ids[3], &guardians[0].0, 1e12, at() + 6);
    assert_eq!(latest(&state, &room, &s["id"]).unwrap()["revision"], rev);
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "htd_ngoc_phu"),
        0
    );
}

#[tokio::test]
async fn hu_thien_native_opposing_human_death_contribution_and_revive_commit_together() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    assert_eq!(activity_pvp(&room, &ids[0], &ids[1], at() + 2), Some(false));
    assert_eq!(activity_pvp(&room, &ids[0], &ids[3], at() + 2), Some(true));
    let before = room.players[&ids[3]].hp;
    test_support::fail_writes(&state, true);
    crate::systems::combat::damage_player_with_passives(
        &state,
        &mut room,
        &ids[0],
        &ids[3],
        10000.0,
        at() + 3,
        false,
    );
    assert_eq!(room.players[&ids[3]].hp, before);
    assert!(!room.players[&ids[3]].downed);
    test_support::fail_writes(&state, false);
    crate::systems::combat::damage_player_with_passives(
        &state,
        &mut room,
        &ids[0],
        &ids[3],
        10000.0,
        at() + 4,
        false,
    );
    assert!(room.players[&ids[3]].downed);
    assert_eq!(room.players[&ids[3]].downed_until_ms, at() + 10_004);
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert_eq!(member(&s, &ids[0]).unwrap()["kills"], 1);
    assert_eq!(member(&s, &ids[3]).unwrap()["deaths"], 1);
    assert!(
        member(&s, &ids[0]).unwrap()["contribution"]
            .as_f64()
            .unwrap()
            > 0.0
    );
    let victim = room.players[&ids[3]].clone();
    assert!(!super::super::super::rank::record_activity_kill(
        room.players.get_mut(&ids[0]).unwrap(),
        &victim,
        at() + 5
    ));
    tick(&state, &mut room, at() + 10_004);
    assert!(!room.players[&ids[3]].downed);
    let restarted = test_support::restart(&state);
    assert_eq!(
        restarted.accounts.get(&ids[0]).unwrap().save[SAVE]["kills"],
        1
    );
}

#[tokio::test]
async fn hu_thien_native_apex_uses_capped_actual_hp_loss_and_one_shared_finite_pool() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let m = room.players[&ids[0]].save[SAVE]["raidFloors"][2]["mobs"][0].clone();
    let enemy = m["id"].as_str().unwrap();
    let hp = m["hp"].as_f64().unwrap();
    hit(&state, &mut room, &ids[0], enemy, hp * 0.4, at() + 2);
    hit(&state, &mut room, &ids[3], enemy, hp * 100.0, at() + 3);
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert_eq!(s["raidLoot"].as_array().unwrap().len(), 3);
    assert!((member(&s, &ids[0]).unwrap()["bossDamage"].as_f64().unwrap() - hp * 0.4).abs() < 0.01);
    assert!((member(&s, &ids[3]).unwrap()["bossDamage"].as_f64().unwrap() - hp * 0.6).abs() < 0.01);
    assert!(reward_rows(&state, &s).unwrap().is_empty());
    hit(&state, &mut room, &ids[1], enemy, hp * 100.0, at() + 4);
    assert_eq!(
        latest(&state, &room, &s["id"]).unwrap()["raidLoot"],
        s["raidLoot"]
    );
    let mut missing = room.players[&ids[0]].clone();
    missing.id = "copy".into();
    missing.user_id = "different-account".into();
    room.players.insert("copy".into(), missing);
    assert_eq!(activity_pvp(&room, "copy", &ids[3], at() + 5), Some(false));
}

#[tokio::test]
async fn hu_thien_custody_requires_contribution_and_thirty_seconds_and_reward_is_exactly_once_after_retry(
) {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    edit_session(&state, &mut room, |s| {
        pool(s, 3, at());
        let i = member_index(s, &ids[0]).unwrap();
        s["roster"][i]["contribution"] = json!(100.0);
    });
    let key = room.players[&ids[0]].save[SAVE]["raidLoot"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[1],
            "huthien",
            "nhat",
            &json!({"id":key}),
            at() + 2000
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "nhat",
            &json!({"id":key}),
            at() + 2000
        )
        .unwrap()["ok"],
        true
    );
    assert!(!gate(
        &room.players[&ids[0]].save[SAVE],
        &ids[0],
        3,
        2,
        at() + 2001
    ));
    let initial =
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "manh_yeu_dan_cap_3");
    tick(&state, &mut room, at() + 31_999);
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "manh_yeu_dan_cap_3"),
        initial
    );
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, at() + 32_000);
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "manh_yeu_dan_cap_3"),
        initial
    );
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, at() + 32_001);
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "manh_yeu_dan_cap_3"),
        initial + 2
    );
    let restarted = test_support::restart(&state);
    let mut p = room.players[&ids[0]].clone();
    p.save = restarted.accounts.get(&ids[0]).unwrap().save.clone();
    assert_eq!(claim_owned(&restarted, &mut p)["ok"], true);
    assert_eq!(
        crate::systems::combat::bag_item_count(&p.save, "manh_yeu_dan_cap_3"),
        initial + 2
    );
    tick(&state, &mut room, at() + 32_002);
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, "manh_yeu_dan_cap_3"),
        initial + 2
    );
}

#[tokio::test]
async fn hu_thien_custody_drops_on_actual_death_and_sealed_lottery_excludes_moved_or_dead_players()
{
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    edit_session(&state, &mut room, |s| {
        pool(s, 3, at());
        for id in [&ids[0], &ids[3]] {
            let i = member_index(s, id).unwrap();
            s["roster"][i]["contribution"] = json!(100.0);
        }
    });
    let s = room.players[&ids[0]].save[SAVE].clone();
    let carry = s["raidLoot"][0]["id"].as_str().unwrap();
    let sealed = s["raidLoot"][2]["id"].as_str().unwrap();
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "nhat",
            &json!({"id":carry}),
            at() + 2000
        )
        .unwrap()["ok"],
        true
    );
    for id in [&ids[0], &ids[3]] {
        room.players.get_mut(id).unwrap().x = 928.0;
        assert_eq!(
            handle(
                &state,
                &mut room,
                id,
                "huthien",
                "nhat",
                &json!({"id":sealed}),
                at() + 2100
            )
            .unwrap()["ok"],
            true
        );
    }
    tick(&state, &mut room, at() + 5100);
    crate::systems::combat::damage_player_with_passives(
        &state,
        &mut room,
        &ids[3],
        &ids[0],
        10000.0,
        at() + 5200,
        false,
    );
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert!(s["raidLoot"][0]["carrier"].is_null());
    assert!(s["raidLoot"][2]["entries"][&ids[0]].is_null());
    tick(&state, &mut room, at() + 21_000);
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert_eq!(s["raidLoot"][2]["owner"], ids[3]);
    assert!(room.players[&ids[0]].save["flags"]["huthienOwned"][sealed].is_null());
}

#[tokio::test]
async fn hu_thien_same_revision_floor_claims_cannot_both_publish_and_canonical_survives_last_witness(
) {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    edit_session(&state, &mut room, |s| pool(s, 3, at()));
    let id = calendar(at())["id"].clone();
    let base = latest(&state, &room, &id).unwrap();
    let mut one = base.clone();
    let mut two = base;
    let mut first = crate::systems::combat::CombatDraft::new(&room);
    let mut second = crate::systems::combat::CombatDraft::new(&room);
    one["raidLoot"][0]["carrier"] = json!(ids[0]);
    two["raidLoot"][0]["carrier"] = json!(ids[3]);
    revision(&mut first.room, &mut one);
    revision(&mut second.room, &mut two);
    assert!(first.publish(&state, &mut room, "huthien.test.firstclaim"));
    assert!(!second.publish(&state, &mut room, "huthien.test.staleclaim"));
    assert_eq!(
        latest(&state, &room, &id).unwrap()["raidLoot"][0]["carrier"],
        ids[0]
    );
    for p in room.players.values_mut() {
        p.save[SAVE] = Value::Null;
    }
    save_room(&state, &mut room);
    let restarted = test_support::restart(&state);
    assert_eq!(
        latest(&restarted, &room, &id).unwrap()["raidLoot"][0]["carrier"],
        ids[0]
    );
}

#[tokio::test]
async fn hu_thien_frozen_membership_age_does_not_exempt_a_new_sect_leader() {
    let (state, _, ids) = fixture().await;
    let next = at() + 7 * DAY;
    let cutoff = next - 16 * 60_000;
    state.sects.get_mut("raid-sect-0").unwrap().thanh_vien[0]["vaoLuc"] =
        json!(cutoff - 3 * HOUR + 1);
    let lock = lock_roster(&state, next).unwrap();
    assert_eq!(lock["postponed"], true);
    assert!(!lock["teams"]
        .as_array()
        .unwrap()
        .iter()
        .any(|team| team["eligible"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id == &ids[0])));
}

#[tokio::test]
async fn hu_thien_portals_use_public_arrival_and_closed_barrier_remains_authoritative() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 1, at() + 1);
    edit_session(&state, &mut room, |s| {
        s["raidTeams"][0]["open"] = json!(true)
    });
    room.players.get_mut(&ids[0]).unwrap().x = 59.5 * 32.0;
    room.players.get_mut(&ids[0]).unwrap().y = 20.5 * 32.0;
    tick(&state, &mut room, at() + 2000);
    let save = &room.players[&ids[0]].save;
    assert_eq!(save[SAVE]["pendingWarp"]["mapId"], "hu_thien_2");
    assert_eq!(save[SAVE]["pendingWarp"]["tx"], 4.0);
    assert_eq!(save[SAVE]["pendingWarp"]["ty"], 18.0);
    assert_eq!(
        movement_allowed(save, MAPS[1], 30.5 * 32.0, 18.5 * 32.0, at() + 2001),
        Some(false)
    );
    assert_eq!(
        movement_allowed(save, MAPS[1], 29.5 * 32.0, 18.5 * 32.0, at() + 2001),
        Some(true)
    );
    let mut opened = save.clone();
    opened[SAVE]["raidFloors"][1]["cleared"] = json!(true);
    assert_eq!(
        movement_allowed(&opened, MAPS[1], 30.5 * 32.0, 18.5 * 32.0, at() + 2001),
        Some(true)
    );
    assert_eq!(
        movement_allowed(&opened, MAPS[1], f64::NAN, 100.0, at() + 2001),
        Some(false)
    );
    assert_eq!(
        movement_allowed(&opened, MAPS[1], 100.0, 100.0, at() + 1_800_000),
        Some(false)
    );
    assert_eq!(
        movement_allowed(&json!({}), MAPS[1], 100.0, 100.0, at()),
        Some(false)
    );
    assert_eq!(
        movement_allowed(&opened, "tan_vien", 100.0, 100.0, at()),
        None
    );
}

#[tokio::test]
async fn hu_thien_corridor_burn_uses_native_damage_rollback_and_real_death_even_while_flying() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 2, at() + 1);
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.x = 32.5 * 32.0;
    p.y = 18.5 * 32.0;
    p.fly = 1;
    tick(&state, &mut room, at() + 2000);
    let hp = room.players[&ids[0]].hp;
    assert!(hp < 100.0 && hp > 0.0);
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, at() + 3000);
    assert_eq!(room.players[&ids[0]].hp, hp);
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, at() + 3001);
    assert!(room.players[&ids[0]].hp < hp);
    room.players.get_mut(&ids[0]).unwrap().hp = 1.0;
    save_room(&state, &mut room);
    tick(&state, &mut room, at() + 4002);
    assert!(room.players[&ids[0]].downed);
    assert_eq!(room.players[&ids[0]].save[SAVE]["roster"][0]["deaths"], 1);
    assert_eq!(room.players[&ids[3]].save[SAVE]["kills"], 0);
}

#[tokio::test]
async fn hu_thien_full_bag_retains_ownership_and_claim_binds_only_new_copies_once() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let item = "manh_yeu_dan_cap_3";
    let fillers: Vec<_> = state.game_data["ITEMS"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|id| id.as_str() != item)
        .take(90)
        .cloned()
        .collect();
    assert_eq!(fillers.len(), 90);
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.save["bag"] = json!({});
    p.save["bound"] = json!({});
    p.save["bagSlots"] = json!(90);
    for filler in &fillers {
        p.save["bag"][filler] = json!(1);
    }
    save_room(&state, &mut room);
    edit_session(&state, &mut room, |s| {
        pool(s, 3, at());
        s["raidLoot"][0]["owner"] = json!(ids[0]);
    });
    let key = room.players[&ids[0]].save[SAVE]["raidLoot"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "thuong",
            &json!({}),
            at() + 2000
        )
        .unwrap()["ok"],
        false
    );
    assert!(!room.players[&ids[0]].save["flags"]["huthienOwned"][&key].is_null());
    assert_ne!(
        room.players[&ids[0]].save["flags"]["huthienClaimed"][&key],
        true
    );
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.save["bag"].as_object_mut().unwrap().remove(&fillers[0]);
    p.save["bag"][item] = json!(3);
    save_room(&state, &mut room);
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "thuong",
            &json!({}),
            at() + 2001
        )
        .unwrap()["ok"],
        true
    );
    assert_eq!(
        crate::systems::combat::bag_item_count(&room.players[&ids[0]].save, item),
        5
    );
    assert_eq!(room.players[&ids[0]].save["bound"][item], 2);
    let restarted = test_support::restart(&state);
    let mut restored = room.players[&ids[0]].clone();
    restored.save = restarted.accounts.get(&ids[0]).unwrap().save.clone();
    assert_eq!(claim_owned(&restarted, &mut restored)["ok"], true);
    assert_eq!(
        crate::systems::combat::bag_item_count(&restored.save, item),
        5
    );
    assert_eq!(restored.save["bound"][item], 2);
}

#[tokio::test]
async fn hu_thien_disconnect_drops_custody_releases_slot_and_reentry_preserves_contribution() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    edit_session(&state, &mut room, |s| {
        pool(s, 3, at());
        s["roster"][0]["contribution"] = json!(100.0);
    });
    let key = room.players[&ids[0]].save[SAVE]["raidLoot"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "nhat",
            &json!({"id":key}),
            at() + 2000
        )
        .unwrap()["ok"],
        true
    );
    tick(&state, &mut room, at() + 2500);
    let mut disconnected = room.players.remove(&ids[0]).unwrap();
    for id in ids.iter().skip(1) {
        state
            .online_users
            .insert(id.clone(), (room.map_id.clone(), room.khu));
    }
    tick(&state, &mut room, at() + 5001);
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert!(s["raidLoot"][0]["carrier"].is_null());
    assert_eq!(member(&s, &ids[0]).unwrap()["left"], true);
    assert_eq!(s["raidLoot"][0]["x"], 880.0);
    disconnected.map_id = "dong_mach_ngam".into();
    disconnected.khu = 1;
    disconnected.x = 656.0;
    disconnected.y = 480.0;
    disconnected.last_combat_ms = 0;
    let mut outside = state
        .get_or_create_room("dong_mach_ngam", 1)
        .read()
        .await
        .clone();
    outside.players.clear();
    outside.players.insert(ids[0].clone(), disconnected);
    assert_eq!(
        handle(
            &state,
            &mut outside,
            &ids[0],
            "huthien",
            "vao",
            &json!({}),
            at() + 6000
        )
        .unwrap()["ok"],
        true
    );
    let s = latest(&state, &outside, &calendar(at())["id"]).unwrap();
    assert_eq!(s["roster"].as_array().unwrap().len(), 6);
    assert_eq!(member(&s, &ids[0]).unwrap()["contribution"], 100.0);
    assert_eq!(member(&s, &ids[0]).unwrap()["left"], false);
    assert!(s["raidLoot"][0]["carrier"].is_null());
}

#[tokio::test]
async fn hu_thien_movement_cancels_sealed_entry_and_late_expiry_tick_cannot_award_pending_loot() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    edit_session(&state, &mut room, |s| {
        pool(s, 3, at());
        s["roster"][0]["contribution"] = json!(100.0);
    });
    let sealed = room.players[&ids[0]].save[SAVE]["raidLoot"][2]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    room.players.get_mut(&ids[0]).unwrap().x = 928.0;
    assert_eq!(
        handle(
            &state,
            &mut room,
            &ids[0],
            "huthien",
            "nhat",
            &json!({"id":sealed}),
            at() + 2000
        )
        .unwrap()["ok"],
        true
    );
    room.players.get_mut(&ids[0]).unwrap().x = 948.0;
    tick(&state, &mut room, at() + 5001);
    assert!(room.players[&ids[0]].save[SAVE]["raidLoot"][2]["entries"][&ids[0]].is_null());
    edit_session(&state, &mut room, |s| {
        s["raidLoot"][0]["carrier"] = json!(ids[0]);
        s["raidLoot"][0]["heldAt"] = json!(at() + 1_799_000);
        s["raidLoot"][2]["drawAt"] = json!(at() + 1_800_100);
        s["raidLoot"][2]["entries"][&ids[0]] =
            json!({"ready":true,"since":at(),"x":948.0,"y":624.0});
    });
    tick(&state, &mut room, at() + 1_840_000);
    let s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    assert_eq!(s["done"], true);
    assert!(s["raidLoot"][0]["owner"].is_null());
    assert!(s["raidLoot"][2]["owner"].is_null());
    assert!(room.players[&ids[0]].save["flags"]["huthienOwned"][&sealed].is_null());
}

#[test]
fn hu_thien_public_fog_ray_obeys_walls_corners_and_destination_convention() {
    let mut map = json!({"width":3,"height":3,"htNhin":[0,1,0,1,0,0,0,0,0]});
    assert!(!fog_ray(&map, 16.0, 16.0, 80.0, 16.0));
    assert!(!fog_ray(&map, 16.0, 16.0, 48.0, 48.0));
    map["htNhin"][3] = json!(0);
    assert!(fog_ray(&map, 16.0, 16.0, 48.0, 48.0));
    assert!(fog_ray(&map, 16.0, 16.0, 48.0, 16.0));
    assert!(fog_ray(&map, 35.0, 16.0, 45.0, 16.0));
}

#[tokio::test]
async fn hu_thien_server_fog_hides_far_and_silk_enemies_but_keeps_actual_sect_allies() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let map = state.find_map_def(MAPS[2]).unwrap();
    let width = map["width"].as_i64().unwrap();
    let height = map["height"].as_i64().unwrap();
    let (x, y) = (1..height - 1)
        .flat_map(|y| (1..width - 1).map(move |x| (x, y)))
        .find(|(x, y)| fog_cell(&map, *x, *y) == Some(0) && fog_cell(&map, *x + 1, *y) == Some(0))
        .unwrap();
    let (x, y) = (x as f64 * 32.0 + 16.0, y as f64 * 32.0 + 16.0);
    room.players.get_mut(&ids[0]).unwrap().x = x;
    room.players.get_mut(&ids[0]).unwrap().y = y;
    room.players.get_mut(&ids[3]).unwrap().x = x + 32.0;
    room.players.get_mut(&ids[3]).unwrap().y = y;
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[3]], at() + 2),
        Some(true)
    );
    room.players.get_mut(&ids[3]).unwrap().x = x + 225.0;
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[3]], at() + 2),
        Some(false)
    );
    room.players.get_mut(&ids[1]).unwrap().x = x + 1000.0;
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[1]], at() + 2),
        Some(true)
    );
    let (bx, by, ox) = (1..height - 1)
        .flat_map(|y| (2..width - 2).map(move |x| (x, y)))
        .find_map(|(x, y)| {
            (fog_cell(&map, x, y) == Some(2))
                .then(|| {
                    [x - 2, x + 2]
                        .into_iter()
                        .find(|ox| {
                            fog_cell(&map, *ox, y) == Some(0)
                                && fog_ray(
                                    &map,
                                    *ox as f64 * 32.0 + 16.0,
                                    y as f64 * 32.0 + 8.0,
                                    x as f64 * 32.0 + 16.0,
                                    y as f64 * 32.0 + 8.0,
                                )
                        })
                        .map(|ox| (x, y, ox))
                })
                .flatten()
        })
        .unwrap();
    room.players.get_mut(&ids[0]).unwrap().x = ox as f64 * 32.0 + 16.0;
    room.players.get_mut(&ids[0]).unwrap().y = by as f64 * 32.0 + 16.0;
    room.players.get_mut(&ids[3]).unwrap().x = bx as f64 * 32.0 + 16.0;
    room.players.get_mut(&ids[3]).unwrap().y = by as f64 * 32.0 + 16.0;
    let mut mob = room.enemies.values().next().unwrap().clone();
    mob.x = room.players[&ids[3]].x;
    mob.y = room.players[&ids[3]].y;
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[3]], at() + 2),
        Some(false)
    );
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &mob, at() + 2),
        Some(false)
    );
    room.players.get_mut(&ids[0]).unwrap().x =
        bx as f64 * 32.0 + 16.0 + (ox - bx).signum() as f64 * 32.0;
    assert_eq!(
        visible(&state, &room, &ids[0], &room.players[&ids[3]], at() + 2),
        Some(true)
    );
    assert_eq!(
        enemy_visible(&state, &room, &ids[0], &mob, at() + 2),
        Some(true)
    );
    assert_eq!(
        visible(&state, &room, "outsider", &room.players[&ids[3]], at() + 2),
        Some(false)
    );
}

#[tokio::test]
async fn hu_thien_world_enemy_targets_and_status_share_each_viewers_fog() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let now = at() + 2;
    let map = state.find_map_def(MAPS[2]).unwrap();
    let width = map["width"].as_i64().unwrap();
    let height = map["height"].as_i64().unwrap();
    let (x, y) = (1..height - 1)
        .flat_map(|y| (1..width - 1).map(move |x| (x, y)))
        .find(|(x, y)| fog_cell(&map, *x, *y) == Some(0) && fog_cell(&map, *x + 1, *y) == Some(0))
        .unwrap();
    let (x, y) = (x as f64 * 32.0 + 16.0, y as f64 * 32.0 + 16.0);
    let mut near = room.enemies.values().next().unwrap().clone();
    near.id = "act:huthien:sight:near".into();
    near.x = x + 32.0;
    near.y = y;
    let mut far = near.clone();
    far.id = "act:huthien:sight:far".into();
    far.x = x + 225.0;
    room.enemies.clear();
    room.enemies.insert(near.id.clone(), near.clone());
    room.enemies.insert(far.id.clone(), far.clone());
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.x = x;
    p.y = y;
    p.save[SAVE]["mobs"] = json!([
        {"id":near.id,"kind":near.enemy_type,"x":near.x,"y":near.y,"hp":near.hp,"max":near.hp_max},
        {"id":far.id,"kind":far.enemy_type,"x":far.x,"y":far.y,"hp":far.hp,"max":far.hp_max}
    ]);
    let save_before = p.save.clone();

    let world = crate::systems::combat::world_enemies_for(&state, &room, &ids[0], now);
    assert_eq!(world.len(), 1);
    assert_eq!(world[0]["id"], near.id);
    assert!(crate::systems::combat::client_target_visible(
        &state, &room, &ids[0], &near.id, now
    ));
    assert!(!crate::systems::combat::client_target_visible(
        &state, &room, &ids[0], &far.id, now
    ));
    let opponent = room.players.get_mut(&ids[3]).unwrap();
    opponent.x = far.x;
    opponent.y = far.y;
    assert!(!crate::systems::combat::client_target_visible(
        &state, &room, &ids[0], &ids[3], now
    ));
    room.players.get_mut(&ids[3]).unwrap().x = near.x;
    assert!(crate::systems::combat::client_target_visible(
        &state, &room, &ids[0], &ids[3], now
    ));
    assert!(crate::systems::combat::world_enemies_for(&state, &room, "outsider", now).is_empty());
    let activity = super::super::current(&state, &room.players[&ids[0]], now);
    assert_eq!(activity["enemies"].as_array().unwrap().len(), 1);
    assert_eq!(activity["enemies"][0]["id"], near.id);
    let status = legacy_status(&state, &room.players[&ids[0]], now).unwrap();
    assert_eq!(status["session"]["enemies"], activity["enemies"]);
    assert_eq!(room.players[&ids[0]].save, save_before);

    let p = room.players.get_mut(&ids[0]).unwrap();
    p.x = far.x;
    p.y = far.y;
    assert!(
        crate::systems::combat::world_enemies_for(&state, &room, &ids[0], now)
            .iter()
            .any(|e| e["id"] == far.id)
    );
    assert!(crate::systems::combat::client_target_visible(
        &state, &room, &ids[0], &far.id, now
    ));

    room.players.get_mut(&ids[0]).unwrap().map_id = MAPS[1].into();
    assert!(crate::systems::combat::world_enemies_for(&state, &room, &ids[0], now).is_empty());
    assert!(
        super::super::current(&state, &room.players[&ids[0]], now)["enemies"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn hu_thien_reconnect_recovers_canonical_revision_and_owned_inbox_without_granting_items() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let mut stale = room.players[&ids[0]].save.clone();
    let before = crate::systems::combat::bag_item_count(&stale, "manh_yeu_dan_cap_3");
    stale[SAVE]["end"] = json!(at() - 1);
    stale[SAVE]["active"] = json!(false);
    edit_session(&state, &mut room, |s| {
        pool(s, 3, at());
        s["raidLoot"][0]["owner"] = json!(ids[0]);
    });
    let key = room.players[&ids[0]].save[SAVE]["raidLoot"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let restarted = test_support::restart(&state);
    recover_save(&restarted, &mut stale, &ids[0], at() + 2);
    assert_eq!(
        stale[SAVE]["revision"],
        room.players[&ids[0]].save[SAVE]["revision"]
    );
    assert_eq!(stale[SAVE]["active"], true);
    assert_eq!(stale[SAVE]["end"], at() + 1_800_000);
    assert!(!stale["flags"]["huthienOwned"][&key].is_null());
    assert_eq!(
        crate::systems::combat::bag_item_count(&stale, "manh_yeu_dan_cap_3"),
        before
    );
    assert_ne!(stale["flags"]["huthienClaimed"][&key], true);
    recover_save(&restarted, &mut stale, &ids[0], at() + 1_800_000);
    assert_eq!(stale[SAVE]["active"], false);
    assert_eq!(stale[SAVE]["done"], true);
    let unchanged = stale.clone();
    recover_save(&restarted, &mut stale, "outsider", at() + 2);
    assert_eq!(stale, unchanged);
    let mut s = latest(&state, &room, &calendar(at())["id"]).unwrap();
    pool(&mut s, 4, at());
    publish_loot(&mut room, &s);
    let drops = room.social_runtime["huthien_loot_view"].as_array().unwrap();
    let sealed = drops.iter().find(|loot| loot["an"] == true).unwrap();
    assert_eq!(sealed["item"], "vn_quang_cau");
    assert!(sealed["pa"].is_null());
}

fn apex_fire(room: &MapRoom, id: &str) -> Value {
    room.players[id].save[SAVE]["raidFloors"][2]["mobs"][0]["fire"].clone()
}

fn fire_packets(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut result = Vec::new();
    while let Ok(raw) = rx.try_recv() {
        let packet: Value = serde_json::from_str(&raw).unwrap();
        if packet["k"] == "long_luu_tinh" {
            result.push(packet);
        }
    }
    result
}

#[tokio::test]
async fn hu_thien_apex_fire_triggers_from_real_low_hp_and_cancels_on_heal_death_or_close() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let boss = room.enemies.values().next().unwrap().clone();
    hit(
        &state,
        &mut room,
        &ids[0],
        &boss.id,
        boss.hp_max * 0.79,
        at() + 2,
    );
    tick(&state, &mut room, at() + 3);
    assert!(apex_fire(&room, &ids[0]).is_null());
    hit(
        &state,
        &mut room,
        &ids[0],
        &boss.id,
        boss.hp_max * 0.02,
        at() + 4,
    );
    tick(&state, &mut room, at() + 5);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 1);
    assert_eq!(apex_fire(&room, &ids[0])["impactAt"], at() + 2005);
    tick(&state, &mut room, at() + 6);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 1);
    edit_session(&state, &mut room, |s| {
        let max = s["raidFloors"][2]["mobs"][0]["max"].as_f64().unwrap();
        s["raidFloors"][2]["mobs"][0]["hp"] = json!(max * 0.5);
    });
    tick(&state, &mut room, at() + 7);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_null());
    edit_session(&state, &mut room, |s| {
        // Check the inclusive threshold with exactly representable values.
        s["raidFloors"][2]["mobs"][0]["max"] = json!(100.0);
        s["raidFloors"][2]["mobs"][0]["hp"] = json!(20.0);
    });
    tick(&state, &mut room, at() + 8);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 2);
    hit(&state, &mut room, &ids[0], &boss.id, 100.0, at() + 9);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_null());
    tick(&state, &mut room, at() + 3000);
    assert_eq!(room.players[&ids[0]].hp, 100.0);

    let lock = state.runtime_document(JOURNAL).unwrap();
    let fresh = new_session(&state, &lock, &room.players[&ids[0]]);
    assert!(fresh["raidFloors"][2]["mobs"][0]["fire"].is_null());
    edit_session(&state, &mut room, |s| {
        s["raidFloors"][2]["mobs"][0]["dead"] = json!(false);
        s["raidFloors"][2]["mobs"][0]["hp"] = json!(10.0);
    });
    tick(&state, &mut room, at() + 4000);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_i64());
    tick(&state, &mut room, at() + 1_800_000);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_null());
    assert_eq!(room.players[&ids[0]].hp, 100.0);
}

#[tokio::test]
async fn hu_thien_apex_fire_warns_only_eligible_local_viewers_and_hits_current_footprint() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let boss = room.enemies.values().next().unwrap().clone();
    for p in room.players.values_mut() {
        p.x = boss.x + 500.0;
        p.y = boss.y;
    }
    for id in &ids[..2] {
        let p = room.players.get_mut(id).unwrap();
        p.x = boss.x;
        p.y = boss.y;
    }
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.bp = 10.0;
    p.bp_max = 10.0;
    p.fly = 1;
    let (near_tx, mut near_rx) = tokio::sync::mpsc::unbounded_channel();
    p.tx = near_tx;
    let (far_tx, mut far_rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut(&ids[3]).unwrap().tx = far_tx;
    edit_session(&state, &mut room, |s| {
        s["raidFloors"][2]["mobs"][0]["hp"] = json!(boss.hp_max * 0.1);
    });
    let mut outsider = room.players[&ids[0]].clone();
    outsider.id = "fire-outsider".into();
    outsider.user_id = outsider.id.clone();
    outsider.save[SAVE] = Value::Null;
    let (outside_tx, mut outside_rx) = tokio::sync::mpsc::unbounded_channel();
    outsider.tx = outside_tx;
    super::super::super::transactions::enroll(&state, &outsider);
    room.players.insert(outsider.id.clone(), outsider);
    save_room(&state, &mut room);
    let start = at() + 2000;
    tick(&state, &mut room, start);
    let warnings = fire_packets(&mut near_rx);
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0]["op"], "act");
    assert_eq!(warnings[0]["w"], 2000);
    assert_eq!(warnings[0]["r"], 170.0);
    assert_eq!(warnings[0]["mau"], "xanh_tim");
    assert!(warnings[0]["id"].is_null() && warnings[0]["tu"].is_null());
    assert!(fire_packets(&mut far_rx).is_empty());
    assert!(fire_packets(&mut outside_rx).is_empty());
    tick(&state, &mut room, start + 1999);
    assert_eq!(room.players[&ids[0]].hp, 100.0);
    assert!(fire_packets(&mut near_rx).is_empty());
    room.players.get_mut(&ids[1]).unwrap().x = boss.x + APEX_FIRE_RADIUS + 1.0;
    room.players.get_mut(&ids[2]).unwrap().x = boss.x;
    tick(&state, &mut room, start + 2000);
    // One 20-HP native hit consumes the 10-point shield before HP, even in flight.
    assert_eq!(room.players[&ids[0]].bp, 0.0);
    assert_eq!(room.players[&ids[0]].hp, 90.0);
    assert_eq!(room.players[&ids[1]].hp, 100.0);
    // A previously distant player arriving at impact has not seen this warning.
    assert_eq!(room.players[&ids[2]].hp, 100.0);
    assert_eq!(room.players[&ids[3]].hp, 100.0);
    assert_eq!(room.players["fire-outsider"].hp, 100.0);
    tick(&state, &mut room, start + 7999);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 1);
    tick(&state, &mut room, start + 8000);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 2);
    assert_eq!(fire_packets(&mut near_rx).len(), 1);
    room.players.get_mut(&ids[0]).unwrap().hp = 1.0;
    save_room(&state, &mut room);
    tick(&state, &mut room, start + 10_000);
    assert!(room.players[&ids[0]].downed);
    assert_eq!(
        member(&room.players[&ids[0]].save[SAVE], &ids[0]).unwrap()["deaths"],
        1
    );
    assert_eq!(room.players[&ids[3]].save[SAVE]["kills"], 0);
}

#[tokio::test]
async fn hu_thien_apex_fire_canonical_and_warning_and_hp_roll_back_together() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    edit_session(&state, &mut room, |s| {
        let max = s["raidFloors"][2]["mobs"][0]["max"].as_f64().unwrap();
        s["raidFloors"][2]["mobs"][0]["hp"] = json!(max * 0.1);
    });
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut(&ids[0]).unwrap().tx = tx;
    let key = document_key(&calendar(at())["id"]).unwrap();
    let before = state.runtime_document(&key).unwrap();
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, at() + 2000);
    assert_eq!(state.runtime_document(&key).unwrap(), before);
    assert!(apex_fire(&room, &ids[0]).is_null());
    assert!(!room
        .social_runtime
        .contains_key("huthien_apex_fire_warning"));
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, at() + 2001);
    assert_eq!(fire_packets(&mut rx).len(), 1);
    let pending = state.runtime_document(&key).unwrap();
    assert_eq!(apex_fire(&room, &ids[0])["impactAt"], at() + 4001);
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, at() + 4001);
    assert_eq!(state.runtime_document(&key).unwrap(), pending);
    assert_eq!(room.players[&ids[0]].hp, 100.0);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_i64());
    assert!(rx.try_recv().is_err());
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, at() + 4002);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_null());
    tick(&state, &mut room, at() + 4003);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
}

#[tokio::test]
async fn hu_thien_apex_fire_restart_preserves_one_pending_cast_without_catch_up_bursts() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    let stale = room.players[&ids[0]].save.clone();
    edit_session(&state, &mut room, |s| {
        let max = s["raidFloors"][2]["mobs"][0]["max"].as_f64().unwrap();
        s["raidFloors"][2]["mobs"][0]["hp"] = json!(max * 0.1);
    });
    tick(&state, &mut room, at() + 2000);
    let restarted = test_support::restart(&state);
    room.social_runtime.clear();
    room.players.get_mut(&ids[0]).unwrap().save = stale;
    recover_save(
        &restarted,
        &mut room.players.get_mut(&ids[0]).unwrap().save,
        &ids[0],
        at() + 3000,
    );
    assert_eq!(apex_fire(&room, &ids[0])["impactAt"], at() + 4000);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut(&ids[0]).unwrap().tx = tx;
    tick(&restarted, &mut room, at() + 3000);
    let warnings = fire_packets(&mut rx);
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0]["w"], 1000);
    tick(&restarted, &mut room, at() + 4000);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    tick(&restarted, &mut room, at() + 4000);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    tick(&restarted, &mut room, at() + 10_000);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 2);
    let restarted = test_support::restart(&restarted);
    room.social_runtime.clear();
    tick(&restarted, &mut room, at() + 60_000);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 2);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_null());
    tick(&restarted, &mut room, at() + 60_001);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 2);
    tick(&restarted, &mut room, at() + 66_000);
    assert_eq!(apex_fire(&room, &ids[0])["sequence"], 3);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    let restarted = test_support::restart(&restarted);
    room.social_runtime.clear();
    // Even a short restart that resumes inside the 1s grace period cannot
    // hit actors whose warning cache disappeared with the old process.
    tick(&restarted, &mut room, at() + 68_001);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    assert!(apex_fire(&room, &ids[0])["impactAt"].is_null());
}

#[tokio::test]
async fn hu_thien_apex_fire_warning_is_bound_to_current_connection_and_map_epoch() {
    let (state, mut room, ids) = fixture().await;
    enter_all(&state, &mut room, &ids);
    move_floor(&state, &mut room, 3, at() + 1);
    edit_session(&state, &mut room, |s| {
        let max = s["raidFloors"][2]["mobs"][0]["max"].as_f64().unwrap();
        s["raidFloors"][2]["mobs"][0]["hp"] = json!(max * 0.1);
    });
    state
        .active_sessions
        .insert(ids[0].clone(), "old-socket".into());
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    room.players.get_mut(&ids[0]).unwrap().tx = tx;
    let start = at() + 2000;
    tick(&state, &mut room, start);
    assert_eq!(fire_packets(&mut rx).len(), 1);
    state
        .active_sessions
        .insert(ids[0].clone(), "new-socket".into());
    tick(&state, &mut room, start + 1500);
    let warning = fire_packets(&mut rx);
    assert_eq!(warning.len(), 1);
    assert_eq!(warning[0]["w"], 500);
    tick(&state, &mut room, start + 2000);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    tick(&state, &mut room, start + 8000);
    assert_eq!(fire_packets(&mut rx).len(), 1);
    // Replacing the authenticated socket at impact cannot inherit its
    // predecessor's already published warning receipt.
    state
        .active_sessions
        .insert(ids[0].clone(), "third-socket".into());
    tick(&state, &mut room, start + 10_000);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
    tick(&state, &mut room, start + 16_000);
    assert_eq!(fire_packets(&mut rx).len(), 1);
    room.players.get_mut(&ids[0]).unwrap().map_epoch += 1;
    tick(&state, &mut room, start + 18_000);
    assert_eq!(room.players[&ids[0]].hp, 80.0);
}
