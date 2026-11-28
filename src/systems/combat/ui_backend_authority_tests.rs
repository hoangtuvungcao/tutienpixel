use super::*;
use crate::state::test_support;

fn drain(rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .map(|wire| serde_json::from_str(&wire).unwrap())
        .collect()
}

#[tokio::test]
async fn native_boss_ranking_uses_committed_capped_hp_loss_and_excludes_copies() {
    for natural in [true, false] {
        let state = test_support::state();
        let arc = state.get_or_create_room("thanh_truc_lam", 1);
        let mut room = arc.write().await;
        let (enemy_id, enemy) = room.enemies.iter_mut().next().unwrap();
        let enemy_id = enemy_id.clone();
        enemy.enemy_type = "than_thu_xich_long".into();
        enemy.natural_spawn = natural;
        enemy.is_boss = true;
        enemy.hp = 37.0;
        enemy.hp_max = 1_000.0;
        let mut player = test_support::player(&state);
        player.map_id = room.map_id.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        enroll_combat_player(&state, &player);
        let before = player.persisted_save();
        room.players.insert(player.id.clone(), player);

        test_support::fail_writes(&state, true);
        assert!(
            !apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 999.0, None).await
        );
        assert_eq!(room.enemies[&enemy_id].hp, 37.0);
        assert_eq!(room.players["test-player"].persisted_save(), before);
        assert!(drain(&mut rx).is_empty());

        test_support::fail_writes(&state, false);
        assert!(
            apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 999.0, None).await
        );
        let saved = state.accounts.get("test-player").unwrap().save.clone();
        let score = &saved["flags"]["svRankings"]["boss"]["current"]["score"];
        if natural {
            assert_eq!(score, &json!(37.0));
        } else {
            assert!(score.is_null());
        }
        assert_eq!(
            room.players["test-player"].save["flags"]["svRankings"],
            saved["flags"]["svRankings"]
        );
        let rankings = saved["flags"]["svRankings"].clone();
        apply_damage_to_enemy(&state, &mut room, "test-player", &enemy_id, 999.0, None).await;
        assert_eq!(
            room.players["test-player"].save["flags"]["svRankings"],
            rankings
        );
    }
}

#[tokio::test]
async fn native_human_activity_kill_and_ranking_share_rollback_and_exactly_once_commit() {
    let state = test_support::state();
    let arc = state.get_or_create_room("thanh_truc_lam", 1);
    let mut room = arc.write().await;
    let now = AppState::now_ms();
    let session = json!({"id":"real-human-match","kind":"huthien","active":true,
        "map":"thanh_truc_lam","khu":1,"end":now+60_000,
        "members":[{"id":"test-player"},{"id":"victim"}]});
    let mut killer = test_support::player(&state);
    killer.map_id = room.map_id.clone();
    killer.sect_id = Some("sect-a".into());
    killer.save["svActivity"] = session.clone();
    let mut victim = test_support::player(&state);
    victim.id = "victim".into();
    victim.user_id = victim.id.clone();
    victim.map_id = room.map_id.clone();
    victim.sect_id = Some("sect-b".into());
    victim.hp = 7.0;
    victim.bp = 0.0;
    victim.invuln_until_ms = 0;
    victim.save["svActivity"] = session;
    for player in [killer, victim] {
        enroll_combat_player(&state, &player);
        room.players.insert(player.id.clone(), player);
    }
    let before = room.players["test-player"].persisted_save();
    test_support::fail_writes(&state, true);
    assert_eq!(
        damage_player_with_passives(
            &state,
            &mut room,
            "test-player",
            "victim",
            999.0,
            now,
            false
        ),
        0.0
    );
    assert!(!room.players["victim"].downed);
    assert_eq!(room.players["test-player"].persisted_save(), before);

    test_support::fail_writes(&state, false);
    assert_eq!(
        damage_player_with_passives(
            &state,
            &mut room,
            "test-player",
            "victim",
            999.0,
            now,
            false
        ),
        7.0
    );
    assert!(room.players["victim"].downed);
    assert_eq!(
        room.players["test-player"].save["flags"]["svRankings"]["hasat"]["current"]["score"],
        1.0
    );
    assert_eq!(
        state.accounts.get("test-player").unwrap().save["flags"]["svRankings"],
        room.players["test-player"].save["flags"]["svRankings"]
    );
    let committed = room.players["test-player"].save["flags"]["svRankings"].clone();
    assert_eq!(
        damage_player_with_passives(
            &state,
            &mut room,
            "test-player",
            "victim",
            999.0,
            now + 1,
            false
        ),
        0.0
    );
    assert_eq!(
        room.players["test-player"].save["flags"]["svRankings"],
        committed
    );
}

#[tokio::test]
async fn tam_ma_native_snapshots_filter_per_recipient_and_clear_newly_hidden_actors() {
    let mut state = test_support::state();
    // A small valid open map isolates replication from the separately tested
    // public LOS geometry and makes the exact role-radius boundary explicit.
    Arc::get_mut(&mut state).unwrap().world_data["MapData"]["tam_ma"] = json!({
        "id":"tam_ma","width":32,"height":8,
        "ground":vec!["................................";8],"legend":{".":{"block":false}},
        "tm":{"nhin":vec![0;256],"bui":vec![0;256],"vien":vec![0;256]}
    });
    let arc = state.get_or_create_room("tam_ma", 1);
    let mut receivers = Vec::new();
    let now = AppState::now_ms();
    {
        let mut room = arc.write().await;
        room.enemies.clear();
        for (id, x) in [("student", 48.0), ("ma", 248.0)] {
            let mut player = test_support::player(&state);
            player.id = id.into();
            player.user_id = id.into();
            player.map_id = "tam_ma".into();
            player.x = x;
            player.y = 48.0;
            let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
            player.tx = tx;
            receivers.push(rx);
            enroll_combat_player(&state, &player);
            room.players.insert(id.into(), player);
        }
        room.social_runtime.insert("tamma".into(),json!({"phase":"dem","dead":[],
            "environment":{"enabled":true,"started":now,"ma":["ma"],"present":["student","ma"],"fog":false}}));
    }
    tick_room(&state, arc.clone(), now + 1, 0.1).await;
    let frames: Vec<Value> = receivers
        .iter_mut()
        .map(|rx| {
            drain(rx)
                .into_iter()
                .find(|packet| packet["op"] == "snap2")
                .unwrap()
        })
        .collect();
    let ids = |frame: &Value| {
        frame["pf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&frames[0]), vec!["student"]);
    assert_eq!(ids(&frames[1]).len(), 2);
    for frame in &frames {
        assert_eq!(frame["full"], true);
        assert!(!frame.to_string().contains("environment"));
        assert!(!frame.to_string().contains("started"));
    }
    {
        let mut room = arc.write().await;
        room.players.get_mut("ma").unwrap().x = 148.0;
    }
    tick_room(&state, arc.clone(), now + 2, 0.1).await;
    let near = drain(&mut receivers[0])
        .into_iter()
        .find(|packet| packet["op"] == "snap2")
        .unwrap();
    assert_eq!(ids(&near).len(), 2);
    drain(&mut receivers[1]);
    {
        let mut room = arc.write().await;
        room.players.get_mut("ma").unwrap().x = 248.0;
    }
    tick_room(&state, arc.clone(), now + 3, 0.1).await;
    let hidden = drain(&mut receivers[0])
        .into_iter()
        .find(|packet| packet["op"] == "snap2")
        .unwrap();
    assert_eq!(hidden["full"], true);
    assert_eq!(ids(&hidden), vec!["student"]);
    assert!(hidden["sq"].as_u64().unwrap() > near["sq"].as_u64().unwrap());
    assert_eq!(hidden["ep"], near["ep"]);
}
