use super::*;
use crate::state::test_support;
use std::sync::Arc;

const AT: i64 = 1_800_000_000_000;

async fn fixture(vows: &[&str], stage: u64) -> (Arc<AppState>, MapRoom) {
    let state = test_support::state();
    let mut room = state
        .get_or_create_room("lam_lang", 1_000_001)
        .read()
        .await
        .clone();
    let members: Vec<_> = (0..vows.len())
        .map(|i| json!({"id":format!("lam-lang-{i}")}))
        .collect();
    let mut session = json!({"id":"lam-lang-test","kind":"lamlang","active":true,
        "map":"lam_lang","khu":1000001,"start":AT,"end":AT+900000,
        "power":100,"vitality":100,"members":members,"menh":80,
        "lives":3,"revision":1,"done":false,"won":false,"clock":AT});
    super::super::create_stage(&state, &mut session, stage);
    for (index, vow) in vows.iter().enumerate() {
        let mut p = test_support::player(&state);
        p.id = format!("lam-lang-{index}");
        p.user_id = p.id.clone();
        p.map_id = "lam_lang".into();
        p.khu = 1_000_001;
        p.hp = 50.0;
        p.hp_max = 100.0;
        p.save["realm"] = json!("luyen_khi_7");
        p.save[SAVE] = session.clone();
        if !vow.is_empty() {
            p.save[SAVE]["oath"] = json!(vow);
        }
        super::super::super::transactions::enroll(&state, &p);
        room.players.insert(p.id.clone(), p);
    }
    (state, room)
}

#[tokio::test]
async fn lam_lang_default_sword_oath_changes_real_durable_enemy_damage_only_in_its_trial() {
    let (state, mut room) = fixture(&[""], 3).await;
    let session = room.players["lam-lang-0"].save[SAVE].clone();
    super::super::load_stage(&state, &mut room, &session);
    let id = session["mobs"][0]["id"].as_str().unwrap();
    let before = session["mobs"][0]["hp"].as_f64().unwrap();
    assert!(super::super::hit(
        &state,
        &mut room,
        "lam-lang-0",
        id,
        100.0,
        AT + 1
    ));
    let hp = room.enemies[id].hp;
    assert!((before - hp - 115.0).abs() < 0.000001);
    assert_eq!(
        state.accounts.get("lam-lang-0").unwrap().save[SAVE]["mobs"][0]["hp"],
        json!(hp)
    );
    let p = room.players.get_mut("lam-lang-0").unwrap();
    p.save[SAVE]["oath"] = json!("xuan");
    assert_eq!(outgoing_damage(&state, p, 100.0), 100.0);
    p.save[SAVE]["oath"] = json!("kiem");
    p.save[SAVE]["kind"] = json!("huyetsac");
    assert_eq!(outgoing_damage(&state, p, 100.0), 100.0);
}

#[tokio::test]
async fn lam_lang_oath_choice_validates_stage_location_life_and_replay() {
    let (state, mut room) = fixture(&["kiem"], 1).await;
    state
        .active_sessions
        .insert("lam-lang-0".into(), "vow-session".into());
    let input = json!({"rid":1,"id":"xuan"});
    let result =
        super::super::handle(&state, &mut room, "lam-lang-0", "lamlang.the", &input, AT).unwrap();
    assert_eq!(result["ok"], true, "{result}");
    let player = &room.players["lam-lang-0"];
    assert_eq!(player.save[SAVE]["lamLangHealAt"], AT + 3000);
    let before = player.save.clone();
    let replay = super::super::handle(
        &state,
        &mut room,
        "lam-lang-0",
        "lamlang.the",
        &input,
        AT + 1000,
    )
    .unwrap();
    assert_eq!(replay, result);
    assert_eq!(room.players["lam-lang-0"].save, before);
    let p = room.players.get_mut("lam-lang-0").unwrap();
    for invalid in [json!({"id":"admin"}), json!({"id":null})] {
        assert_eq!(choose_oath(&state, p, &invalid, AT + 1)["ok"], false);
    }
    p.map_id = "tan_vien".into();
    assert_eq!(
        choose_oath(&state, p, &json!({"id":"menh"}), AT + 1)["ok"],
        false
    );
    p.map_id = "lam_lang".into();
    p.downed = true;
    assert_eq!(
        choose_oath(&state, p, &json!({"id":"menh"}), AT + 1)["ok"],
        false
    );
    p.downed = false;
    p.save[SAVE]["stage"] = json!(3);
    assert_eq!(
        choose_oath(&state, p, &json!({"id":"menh"}), AT + 1)["ok"],
        false
    );
    p.save[SAVE]["stage"] = json!(1);
    assert_eq!(
        choose_oath(&state, p, &json!({"id":"menh"}), AT + 900000)["ok"],
        false
    );
}

#[tokio::test]
async fn lam_lang_spring_heal_is_durable_no_catchup_and_rolls_back_with_storage_failure() {
    let (state, mut room) = fixture(&["xuan", "kiem"], 1).await;
    let session = room.players["lam-lang-0"].save[SAVE].clone();
    assert!(tick(&state, &mut room, &session, AT + 2999));
    assert_eq!(room.players["lam-lang-0"].hp, 50.0);
    test_support::fail_writes(&state, true);
    assert!(!tick(&state, &mut room, &session, AT + 3000));
    assert_eq!(room.players["lam-lang-0"].hp, 50.0);
    assert_eq!(
        room.players["lam-lang-0"].save[SAVE]["lamLangHealAt"],
        Value::Null
    );
    test_support::fail_writes(&state, false);
    assert!(tick(&state, &mut room, &session, AT + 3000));
    assert_eq!(room.players["lam-lang-0"].hp, 53.0);
    assert_eq!(room.players["lam-lang-1"].hp, 50.0);
    assert_eq!(
        state.accounts.get("lam-lang-0").unwrap().save[SAVE]["lamLangHealAt"],
        AT + 6000
    );
    let session = room.players["lam-lang-0"].save[SAVE].clone();
    assert!(tick(&state, &mut room, &session, AT + 3000));
    assert_eq!(room.players["lam-lang-0"].hp, 53.0);
    assert!(tick(&state, &mut room, &session, AT + 300000));
    assert_eq!(
        room.players["lam-lang-0"].hp, 56.0,
        "room pauses grant one pulse"
    );
    let p = room.players.get_mut("lam-lang-0").unwrap();
    p.downed = true;
    p.hp = 0.0;
    p.downed_until_ms = AT + 400000;
    let session = p.save[SAVE].clone();
    assert!(tick(&state, &mut room, &session, AT + 303000));
    assert_eq!(room.players["lam-lang-0"].hp, 0.0);
}

#[tokio::test]
async fn lam_lang_shared_fate_records_each_knockdown_once_and_guardian_halves_penalty() {
    let (state, mut room) = fixture(&["menh", "kiem"], 1).await;
    for p in room.players.values_mut() {
        p.downed = true;
        p.hp = 0.0;
        p.downed_until_ms = AT + 10000;
    }
    let session = room.players["lam-lang-0"].save[SAVE].clone();
    test_support::fail_writes(&state, true);
    assert!(!tick(&state, &mut room, &session, AT + 1));
    assert_eq!(room.players["lam-lang-0"].save[SAVE]["menh"], 80);
    test_support::fail_writes(&state, false);
    assert!(tick(&state, &mut room, &session, AT + 1));
    for p in room.players.values() {
        assert_eq!(p.save[SAVE]["menh"], 72.5);
        assert_eq!(p.save[SAVE]["lamLangDowns"]["lam-lang-0"], AT + 10000);
    }
    let session = room.players["lam-lang-0"].save[SAVE].clone();
    assert!(tick(&state, &mut room, &session, AT + 2));
    assert_eq!(room.players["lam-lang-0"].save[SAVE]["menh"], 72.5);
    let restarted = test_support::restart(&state);
    let mut recovered = room.clone();
    for p in recovered.players.values_mut() {
        p.save = restarted.accounts.get(&p.user_id).unwrap().save.clone();
    }
    assert!(tick(&restarted, &mut recovered, &session, AT + 3));
    assert_eq!(recovered.players["lam-lang-0"].save[SAVE]["menh"], 72.5);
}

#[tokio::test]
async fn lam_lang_zero_fate_ends_entire_roster_and_rescues_restore_it_once() {
    let (state, mut room) = fixture(&["kiem", "kiem"], 1).await;
    let mut session = room.players["lam-lang-0"].save[SAVE].clone();
    session["menh"] = json!(20);
    rescued(&state, &mut session, "ll_lao_1");
    rescued(&state, &mut session, "ll_lao_1");
    assert_eq!(session["menh"], 24.0);
    completed_stage(&state, &mut session, 1);
    assert_eq!(session["menh"], 44.0);
    session["stage"] = json!(2);
    enemy_defeated(&state, &mut session, "pillar", "tm_tru");
    enemy_defeated(&state, &mut session, "pillar", "tm_tru");
    assert_eq!(session["menh"], 49.0);
    session["menh"] = json!(5);
    for p in room.players.values_mut() {
        p.save[SAVE] = session.clone();
    }
    let p = room.players.get_mut("lam-lang-0").unwrap();
    p.downed = true;
    p.hp = 0.0;
    p.downed_until_ms = AT + 10000;
    assert!(tick(&state, &mut room, &session, AT + 1));
    for p in room.players.values() {
        assert_eq!(p.save[SAVE]["menh"], 0.0);
        assert_eq!(p.save[SAVE]["done"], true);
        assert_eq!(p.save[SAVE]["won"], false);
    }
}

#[tokio::test]
async fn lam_lang_abandonment_cannot_farm_tu_vi_and_legacy_projection_tracks_actual_stage() {
    let (state, mut room) = fixture(&["xuan"], 1).await;
    let p = room.players.get_mut("lam-lang-0").unwrap();
    let before = p.save["exp"].clone();
    p.save[SAVE]["done"] = json!(true);
    p.save[SAVE]["abandoned"] = json!(true);
    let result = super::super::settle(&state, p, AT + 1);
    assert_eq!(result["ok"], true);
    assert_eq!(p.save["exp"], before);
    assert_eq!(result["qua"], json!([]));
    let view = preview(&state, p, AT + 1);
    assert_eq!(view["local"], true);
    assert_eq!(view["buffDen"], 0);
    assert!(view["rules"]
        .as_str()
        .unwrap()
        .contains("không phát buff tông"));
    let packet = packet(&state, p, AT + 1);
    assert_eq!(packet["gd"], "xong");
    assert_eq!(packet["the"], "xuan");
    assert_eq!(packet["lao"][0]["tt"], "giam");
    assert_eq!(packet["tuyen1"], false);
}
