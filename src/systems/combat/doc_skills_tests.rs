use super::*;
use crate::state::test_support;

async fn fixture() -> (Arc<AppState>, Arc<tokio::sync::RwLock<MapRoom>>, String) {
    let state = test_support::state();
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let id;
    {
        let mut room = arc.write().await;
        let mut e = room.enemies.values().next().unwrap().clone();
        e.x = 430.0;
        e.y = 400.0;
        e.hp = 100000.0;
        e.hp_max = 100000.0;
        e.dead = false;
        e.speed = 30.0;
        e.is_boss = false;
        id = e.id.clone();
        room.enemies.clear();
        room.enemies.insert(id.clone(), e);
        let mut p = test_support::player(&state);
        p.x = 400.0;
        p.y = 400.0;
        p.map_id = room.map_id.clone();
        p.save["realm"] = json!("truc_co_3");
        p.save["flags"]["dao"] = json!("doc");
        p.save["bag"] = json!({"van_doc_ho_lo":1});
        p.skill_power = 100.0;
        p.mp = 10000.0;
        p.sp = 10000.0;
        p.save["learnedSkills"] = json!(state.game_data["Skills_DEFS"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, d)| d["dao"] == "doc")
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>());
        enroll_combat_player(&state, &p);
        room.players.insert(p.id.clone(), p);
    }
    (state, arc, id)
}
async fn start(
    state: &Arc<AppState>,
    arc: &Arc<tokio::sync::RwLock<MapRoom>>,
    id: &str,
    target: &str,
    now: i64,
) -> bool {
    let mut room = arc.write().await;
    let mut d = CombatDraft::new(&room);
    let def = &state.game_data["Skills_DEFS"][id];
    let pos = target_position(&d.room, target).unwrap();
    assert!(begin(
        state,
        &mut d.room,
        "test-player",
        def,
        pos.0,
        pos.1,
        Some(target),
        100.0,
        now
    ));
    d.publish(state, &mut room, "doc.skill.start")
}
async fn phase(state: &Arc<AppState>, arc: &Arc<tokio::sync::RwLock<MapRoom>>, now: i64) -> bool {
    let mut room = arc.write().await;
    let mut d = CombatDraft::new(&room);
    tick(state, &mut d.room, now).await;
    d.publish(state, &mut room, "doc.skill.tick")
}

#[tokio::test]
async fn doc_skills_real_catalog_cast_uses_server_schedule_and_owned_explosion() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    {
        let mut room = arc.write().await;
        doc_stacks::attach(&state, &mut room, "test-player", &e, 5, 100.0, now);
    }
    assert!(start(&state, &arc, "thanh_xa_tho_tin", &e, now).await);
    assert_eq!(arc.read().await.enemies[&e].hp, 100000.0);
    assert!(phase(&state, &arc, now + 1500).await);
    let room = arc.read().await;
    assert_eq!(room.enemies[&e].hp, 99450.0);
    assert_eq!(doc_stacks::owned(&room, "test-player", &e, now + 1500), 0);
    assert!(room.enemies[&e].stun_t >= 2.0);
    drop(room);
    assert!(phase(&state, &arc, now + 2500).await);
    let room = arc.read().await;
    assert_eq!(room.enemies[&e].hp, 99400.0);
    assert_eq!(doc_stacks::owned(&room, "test-player", &e, now + 2500), 1);
    drop(room);
    // Thanh Xà's four-second field begins when the delayed strike lands,
    // unlike the cast-position concealment cloud which starts immediately.
    for dt in [3500, 4500, 5500] {
        assert!(phase(&state, &arc, now + dt).await);
    }
    let room = arc.read().await;
    assert_eq!(room.enemies[&e].hp, 99250.0);
    assert_eq!(doc_stacks::owned(&room, "test-player", &e, now + 5500), 4);
    assert!(read(&room.players["test-player"]).pending.is_empty());
    drop(room);
    assert!(phase(&state, &arc, now + 6500).await);
    assert_eq!(arc.read().await.enemies[&e].hp, 99250.0);
}

#[tokio::test]
async fn doc_skills_three_and_four_beats_apply_each_stack_without_catchup_burst() {
    for (skill, beats, total, n) in [
        ("van_xa_quat_dia", vec![800, 1050, 1300], 970.0, 3),
        ("ngu_doc_trieu_tong", vec![360, 500, 640, 1000], 1700.0, 7),
    ] {
        let (state, arc, e) = fixture().await;
        let now = AppState::now_ms();
        assert!(start(&state, &arc, skill, &e, now).await);
        let mut t = now;
        for dt in beats.iter() {
            t = now + dt;
            assert!(phase(&state, &arc, t).await);
        }
        let room = arc.read().await;
        assert!(
            (room.enemies[&e].hp - (100000.0 - total)).abs() <= 2.0,
            "{skill}"
        );
        assert_eq!(doc_stacks::owned(&room, "test-player", &e, t), n);
        drop(room);
    }
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    start(&state, &arc, "van_xa_quat_dia", &e, now).await;
    phase(&state, &arc, now + 10000).await;
    let hp = arc.read().await.enemies[&e].hp;
    phase(&state, &arc, now + 10001).await;
    assert_eq!(arc.read().await.enemies[&e].hp, hp);
}

#[tokio::test]
async fn doc_skills_cloud_actual_lock_visibility_reveal_vigor_and_trail() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    {
        let mut room = arc.write().await;
        let mut p = test_support::player(&state);
        p.id = "observer".into();
        p.x = 700.0;
        p.y = 400.0;
        p.map_id = room.map_id.clone();
        room.players.insert(p.id.clone(), p);
    }
    start(&state, &arc, "van_doc_chuong_vu", &e, now).await;
    {
        let mut room = arc.write().await;
        assert!(!target_visible(&room, "observer", "test-player", now + 1));
        reveal(&mut room, "test-player", now + 1);
        assert!(target_visible(&room, "observer", "test-player", now + 1000));
        assert!(!target_visible(
            &room,
            "observer",
            "test-player",
            now + 1600
        ));
        assert!(target_visible(&room, "observer", "test-player", now + 3001));
    }
    start(&state, &arc, "hu_kim_chuong", &e, now).await;
    {
        let mut room = arc.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        assert_eq!(movement_multiplier(p, now), 1.3);
        assert_eq!(healing_multiplier(p, now), 1.3);
        put_status(p, "slow", json!({"until":now+3000,"mult":0.6}), now);
        assert!((movement_multiplier(p, now) - 1.092).abs() < 0.001);
        p.x = 448.0;
    }
    phase(&state, &arc, now + 100).await;
    phase(&state, &arc, now + 1100).await;
    assert!(doc_stacks::owned(&*arc.read().await, "test-player", &e, now + 1100) > 0);
}

#[tokio::test]
async fn doc_skills_pull_shadow_hold_crystal_and_plague_are_authoritative() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    {
        arc.write().await.enemies.get_mut(&e).unwrap().x = 540.0;
    }
    start(&state, &arc, "thuc_kim_trung_trieu", &e, now).await;
    phase(&state, &arc, now + 450).await;
    assert_eq!(arc.read().await.enemies[&e].x, 450.0);
    start(&state, &arc, "bich_lan_phi_cham", &e, now + 1000).await;
    phase(&state, &arc, now + 2200).await;
    {
        let mut room = arc.write().await;
        doc_stacks::attach(&state, &mut room, "test-player", &e, 10, 100.0, now + 2250);
    }
    phase(&state, &arc, now + 2300).await;
    assert!(arc.read().await.enemies[&e].stun_t >= 1.0);
    phase(&state, &arc, now + 3300).await;
    assert_eq!(
        doc_stacks::owned(&*arc.read().await, "test-player", &e, now + 3300),
        0
    );
    {
        let mut room = arc.write().await;
        let mut other = room.enemies[&e].clone();
        other.id = "plague-other".into();
        other.x = 460.0;
        room.enemies.insert(other.id.clone(), other);
    }
    start(&state, &arc, "cuu_doc_on_dich", &e, now + 4000).await;
    phase(&state, &arc, now + 5200).await;
    phase(&state, &arc, now + 13200).await;
    assert_eq!(
        doc_stacks::owned(
            &*arc.read().await,
            "test-player",
            "plague-other",
            now + 13200
        ),
        2
    );
}

#[tokio::test]
async fn doc_skills_plague_cancels_when_living_target_pvp_permission_ends_but_spreads_on_death() {
    for (dead, offset) in [(false, 3000), (false, 10000), (true, 3000)] {
        let (state, arc, e) = fixture().await;
        let now = AppState::now_ms();
        let bystander = {
            let mut room = arc.write().await;
            let bystander = room.enemies.remove(&e).unwrap();
            let mut target = test_support::player(&state);
            target.id = "plague-player".into();
            target.user_id = target.id.clone();
            target.map_id = room.map_id.clone();
            target.x = 430.0;
            target.y = 400.0;
            target.hp = 100000.0;
            target.hp_max = 100000.0;
            target.duel_target_id = Some("test-player".into());
            target.skill_ready_at.insert("_duel".into(), now + 2000);
            enroll_combat_player(&state, &target);
            room.players.insert(target.id.clone(), target);
            let p = room.players.get_mut("test-player").unwrap();
            p.duel_target_id = Some("plague-player".into());
            p.skill_ready_at.insert("_duel".into(), now + 2000);
            bystander
        };
        start(&state, &arc, "cuu_doc_on_dich", "plague-player", now).await;
        phase(&state, &arc, now + 1200).await;
        {
            let mut room = arc.write().await;
            assert_eq!(read(&room.players["test-player"]).marks.len(), 1);
            room.enemies.insert(e.clone(), bystander);
            let p = room.players.get_mut("plague-player").unwrap();
            p.hp = if dead { 0.0 } else { 50000.0 };
            p.downed = dead;
        }
        phase(&state, &arc, now + offset).await;
        let room = arc.read().await;
        assert_eq!(
            doc_stacks::owned(&room, "test-player", &e, now + offset),
            if dead { 2 } else { 0 }
        );
        assert!(read(&room.players["test-player"]).marks.is_empty());
    }
}

#[tokio::test]
async fn doc_skills_bugs_conserve_eight_bites_and_wait_for_real_targets() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    start(&state, &arc, "loan_kinh_co", &e, now).await;
    for dt in [2200, 3000, 3800, 4600, 5400, 6200, 7000, 7800] {
        phase(&state, &arc, now + dt).await;
    }
    let room = arc.read().await;
    assert_eq!(room.enemies[&e].hp, 100000.0 - 8.0 * 104.0);
    assert_eq!(doc_stacks::owned(&room, "test-player", &e, now + 7800), 8);
    assert!(read(&room.players["test-player"]).pending.is_empty());
}

#[tokio::test]
async fn doc_skills_form_guard_shell_basic_poison_retaliation_and_immunity() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    start(&state, &arc, "kim_thien_doc_than", &e, now).await;
    {
        let mut room = arc.write().await;
        let p = &room.players["test-player"];
        assert_eq!(form_poison(&state, p, now), 1);
        assert!(doc_stacks::immune(&state, p, now));
        retaliate(&state, &mut room, &e, "test-player", now);
        assert_eq!(doc_stacks::owned(&room, "test-player", &e, now), 1);
    }
    phase(&state, &arc, now + 500).await;
    assert_eq!(
        doc_stacks::owned(&*arc.read().await, "test-player", &e, now + 500),
        4
    );
}

#[tokio::test]
async fn doc_skills_shell_cleanses_shadow_hold_poison_and_ma_burn_but_preserves_ordinary_burn_and_slow(
) {
    for ma in [false, true] {
        let (state, arc, e) = fixture().await;
        let now = AppState::now_ms();
        {
            let mut room = arc.write().await;
            apply_status_with_passives(
                &state,
                &mut room,
                "test-player",
                "test-player",
                &json!([
                    {"kind":"burn","time":10,"dps":2,"ma":ma},
                    {"kind":"poison","time":10,"dps":2},
                    {"kind":"slow","time":10,"mult":0.5},
                    {"kind":"giuBong","time":10}
                ]),
                100.0,
                now,
            );
            assert_eq!(room.combat_effects["dot:test-player:burn"]["ma"], ma);
        }
        start(&state, &arc, "kim_thien_doc_than", &e, now).await;
        let room = arc.read().await;
        let p = &room.players["test-player"];
        assert!(!status_active(p, "giuBong", now));
        assert!(!status_active(p, "poison", now));
        assert!(status_active(p, "slow", now));
        assert_eq!(status_active(p, "burn", now), !ma);
        assert_eq!(
            room.combat_effects.contains_key("dot:test-player:burn"),
            !ma
        );
        assert!(!room.combat_effects.contains_key("dot:test-player:poison"));
    }
}

#[tokio::test]
async fn doc_skills_failed_storage_and_stale_epoch_cancel_all_damage_marks_and_native_state() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    test_support::fail_writes(&state, true);
    assert!(!start(&state, &arc, "cuu_doc_on_dich", &e, now).await);
    assert!(arc.read().await.players["test-player"].save[SAVE].is_null());
    test_support::fail_writes(&state, false);
    assert!(start(&state, &arc, "thuc_kim_trung_trieu", &e, now).await);
    let before = arc.read().await.players["test-player"].save[SAVE].clone();
    test_support::fail_writes(&state, true);
    assert!(!phase(&state, &arc, now + 450).await);
    assert_eq!(arc.read().await.enemies[&e].hp, 100000.0);
    assert_eq!(arc.read().await.players["test-player"].save[SAVE], before);
    test_support::fail_writes(&state, false);
    {
        arc.write()
            .await
            .players
            .get_mut("test-player")
            .unwrap()
            .map_epoch += 1;
    }
    phase(&state, &arc, now + 500).await;
    assert_eq!(arc.read().await.enemies[&e].hp, 100000.0);
    assert!(arc.read().await.players["test-player"].save[SAVE].is_null());
}

#[tokio::test]
async fn doc_skills_network_cast_spends_once_and_shadow_hold_only_blocks_displacement() {
    let (state, arc, e) = fixture().await;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    arc.write().await.players.get_mut("test-player").unwrap().tx = tx;
    let before = {
        let room = arc.read().await;
        (
            room.players["test-player"].mp,
            room.players["test-player"].sp,
        )
    };
    let packet = json!({"skillId":"thuc_kim_trung_trieu","targetId":e});
    handle_skill(&state, &arc, "test-player", &packet).await;
    let mut frames = Vec::new();
    while let Ok(frame) = rx.try_recv() {
        frames.push(serde_json::from_str::<Value>(&frame).unwrap());
    }
    let cast = frames
        .iter()
        .find(|f| f["op"] == "act" && f["k"] == "spell")
        .unwrap();
    assert_eq!(cast["s"], "thuc_kim_trung_trieu");
    assert_eq!(cast["t"], e);
    assert_eq!(
        (cast["ax"].as_f64(), cast["ay"].as_f64()),
        (Some(430.0), Some(400.0))
    );
    let (next, after) = {
        let room = arc.read().await;
        let p = &room.players["test-player"];
        let r = read(p);
        assert_eq!(r.pending.len(), 1);
        assert_eq!(room.enemies[&e].hp, 100000.0);
        (r.pending[0]["next"].as_i64().unwrap(), (p.mp, p.sp))
    };
    assert!(after.0 < before.0 && after.1 < before.1);
    handle_skill(&state, &arc, "test-player", &packet).await;
    {
        let room = arc.read().await;
        assert_eq!(
            (
                room.players["test-player"].mp,
                room.players["test-player"].sp
            ),
            after
        );
        assert_eq!(read(&room.players["test-player"]).pending.len(), 1);
    }
    phase(&state, &arc, next).await;
    assert!(arc.read().await.enemies[&e].hp < 100000.0);
    let now = AppState::now_ms();
    {
        let mut room = arc.write().await;
        let mut p = test_support::player(&state);
        p.id = "duel-target".into();
        p.user_id = "duel-target".into();
        p.map_id = room.map_id.clone();
        p.x = 440.0;
        p.y = 400.0;
        p.hp = 100000.0;
        p.hp_max = 100000.0;
        p.duel_target_id = Some("test-player".into());
        p.skill_ready_at.insert("_duel".into(), now + 60000);
        enroll_combat_player(&state, &p);
        room.players.insert(p.id.clone(), p);
        let own = room.players.get_mut("test-player").unwrap();
        own.duel_target_id = Some("duel-target".into());
        own.skill_ready_at.insert("_duel".into(), now + 60000);
    }
    start(&state, &arc, "doan_truong_doc_trach", "duel-target", now).await;
    {
        let room = arc.read().await;
        let target = &room.players["duel-target"];
        assert!(status_active(target, "giuBong", now));
        assert_eq!(movement_multiplier(target, now), 1.0);
        assert!(prepare_talisman(
            &state,
            &room,
            "duel-target",
            &state.game_data["Talismans"]["DEFS"]["tho_don"],
            &json!({"dirX":1,"dirY":0}),
            now
        )
        .is_err());
    }
    phase(&state, &arc, now + 800).await;
    assert_eq!(
        doc_stacks::owned(&*arc.read().await, "test-player", "duel-target", now + 800),
        2
    );
}

#[tokio::test]
async fn doc_skills_network_waiting_bugs_cannot_stack_after_cooldown_or_reconnect() {
    let (state, arc, _) = fixture().await;
    arc.write().await.enemies.clear();
    let packet = json!({"skillId":"loan_kinh_co","hx":400,"hy":400});
    handle_skill(&state, &arc, "test-player", &packet).await;
    let (after, original) = {
        let room = arc.read().await;
        let p = &room.players["test-player"];
        let r = read(p);
        assert_eq!(r.pending.len(), 1);
        assert_eq!(r.pending[0]["kind"], "wait");
        ((p.mp, p.sp), r.pending[0].clone())
    };
    {
        let mut room = arc.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        // Advance past ordinary CD without sleeping: the persisted waiting
        // trap still has its independent sixty-second server deadline.
        p.skill_ready_at.clear();
        let restarted = test_support::restart(&state);
        p.save = restarted.accounts.get("test-player").unwrap().save.clone();
        enroll_combat_player(&state, p);
    }
    handle_skill(&state, &arc, "test-player", &packet).await;
    let room = arc.read().await;
    let p = &room.players["test-player"];
    assert_eq!((p.mp, p.sp), after);
    assert_eq!(read(p).pending, vec![original]);
}

#[tokio::test]
async fn doc_skills_network_shell_escapes_controls_but_not_meditation_or_death() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    let before = {
        let mut room = arc.write().await;
        let p = room.players.get_mut("test-player").unwrap();
        for kind in ["stun", "freeze", "ngu", "cam_an"] {
            put_status(p, kind, json!({"until":now+60_000}), now);
        }
        enroll_combat_player(&state, p);
        (p.mp, p.sp)
    };
    handle_skill(
        &state,
        &arc,
        "test-player",
        &json!({"skillId":"thuc_kim_trung_trieu","targetId":e}),
    )
    .await;
    assert_eq!(arc.read().await.players["test-player"].mp, before.0);
    assert!(read(&arc.read().await.players["test-player"])
        .pending
        .is_empty());
    handle_skill(
        &state,
        &arc,
        "test-player",
        &json!({"skillId":"kim_thien_doc_than"}),
    )
    .await;
    let room = arc.read().await;
    let p = &room.players["test-player"];
    assert!(p.mp < before.0 && p.sp < before.1);
    assert!(status_active(p, "form", now));
    for kind in ["stun", "freeze", "ngu", "cam_an"] {
        assert!(!status_active(p, kind, now), "{kind}");
    }
    drop(room);
    for downed in [false, true] {
        let (state, arc, _) = fixture().await;
        let before = {
            let mut room = arc.write().await;
            let p = room.players.get_mut("test-player").unwrap();
            p.downed = downed;
            if !downed {
                put_status(p, "nhapDinh", json!({"until":now+60_000}), now);
            }
            enroll_combat_player(&state, p);
            (p.mp, p.sp)
        };
        handle_skill(
            &state,
            &arc,
            "test-player",
            &json!({"skillId":"kim_thien_doc_than"}),
        )
        .await;
        let room = arc.read().await;
        let p = &room.players["test-player"];
        assert_eq!((p.mp, p.sp), before);
        assert!(!status_active(p, "form", now));
    }
}

#[tokio::test]
async fn doc_skills_split_bug_group_conserves_damage_and_never_exceeds_three_targets() {
    let (state, arc, e) = fixture().await;
    let now = AppState::now_ms();
    {
        let mut room = arc.write().await;
        for i in 0..4 {
            let mut other = room.enemies[&e].clone();
            other.id = format!("bugs-{i}");
            other.x = 450.0 + i as f64 * 15.0;
            room.enemies.insert(other.id.clone(), other);
        }
    }
    start(&state, &arc, "loan_kinh_co", &e, now).await;
    for dt in (2200..12000).step_by(100) {
        phase(&state, &arc, now + dt).await;
    }
    let room = arc.read().await;
    let hit: Vec<_> = room.enemies.values().filter(|e| e.hp < 100000.0).collect();
    assert!(hit.len() <= 3);
    assert_eq!(hit.iter().map(|e| 100000.0 - e.hp).sum::<f64>(), 832.0);
    assert!(read(&room.players["test-player"]).pending.is_empty());
}
