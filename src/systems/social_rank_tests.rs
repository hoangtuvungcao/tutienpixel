use super::*;
use crate::state::test_support;

const AT: i64 = 1_795_900_000_000;

fn actor(state: &std::sync::Arc<AppState>, name: &str) -> OnlinePlayer {
    let account = state.create_or_get_guest(name, &Default::default());
    let mut player = test_support::player(state);
    player.id = account.user_id.clone();
    player.user_id = account.user_id.clone();
    player.name = name.into();
    player.appearance["name"] = json!(name);
    player.save["realm"] = json!("truc_co_1");
    super::super::transactions::enroll(state, &player);
    state.accounts.get_mut(&player.user_id).unwrap().has_char = true;
    player
}

fn publish(state: &AppState, player: &OnlinePlayer) {
    let mut account = state.accounts.get_mut(&player.user_id).unwrap();
    account.save = player.save.clone();
    account.appearance = player.appearance.clone();
}

fn score(save: &Value, kind: &str, at: i64) -> f64 {
    metric(save, kind, period(kind, at).unwrap().id)
        .map(|b| positive(&b["score"]))
        .unwrap_or(0.0)
}

#[test]
fn all_nine_tabs_keep_complete_sorted_rows_for_client_pagination_and_private_fields_out() {
    let state = test_support::state();
    let mut own = actor(&state, "Reader");
    for i in 0..24 {
        let mut player = actor(&state, &format!("Rank{i:02}"));
        record_boss_damage(
            &mut player.save,
            "than_thu_xich_long",
            true,
            (i + 1) as f64,
            AT,
        );
        player.save["token"] = json!("private-token-must-not-leak");
        player.save["bag"]["secret-item"] = json!(900);
        publish(&state, &player);
    }
    own.save["kills"] = json!(999_999);
    own.save["stones"] = json!(999_999);
    record_boss_damage(&mut own.save, "linh_ho_tran_son", true, 0.5, AT);
    let before = own.save.clone();
    let result = handle_at(&state, &own, "xephang.xem", &json!({"dayDu":true}), AT);
    assert_eq!(result["tuSi"].as_array().unwrap().len(), 25);
    assert_eq!(result["boss"]["ds"].as_array().unwrap().len(), 25);
    assert_eq!(result["boss"]["ds"][0]["ten"], "Rank23");
    assert_eq!(result["boss"]["hang"], 25);
    assert_eq!(result["boss"]["dmg"], 0.5);
    assert_eq!(result["boss"]["ds"][24]["la"], true);
    for name in ["haSat", "dinh", "chienTruong", "tmc", "vetNut", "daiHoi"] {
        assert!(result[name]["ds"].as_array().unwrap().is_empty());
        assert!(result[name]["hang"].is_null());
        assert!(result[name]["chotLuc"].as_i64().unwrap() > AT);
    }
    let public = result.to_string();
    for private in [
        "private-token-must-not-leak",
        "secret-item",
        "svRankings",
        "sources",
        "username",
        "password",
    ] {
        assert!(!public.contains(private), "{private}");
    }
    assert_eq!(own.save, before);
}

#[test]
fn boss_damage_uses_only_real_hp_loss_and_period_rollover_never_invents_awarded_history() {
    let state = test_support::state();
    let mut own = actor(&state, "BossReader");
    let before = own.save.clone();
    for (kind, natural, loss) in [
        ("than_thu_xich_long", false, 10.0),
        ("wild_boar", true, 10.0),
        ("linh_ho_tran_son", true, f64::NAN),
        ("song_duc_ma_bao", true, f64::INFINITY),
        ("song_duc_ma_bao", true, -5.0),
    ] {
        assert!(!record_boss_damage(&mut own.save, kind, natural, loss, AT));
    }
    assert_eq!(own.save, before);
    assert!(record_boss_damage(
        &mut own.save,
        "song_duc_ma_bao",
        true,
        17.25,
        AT
    ));
    assert_eq!(score(&own.save, "boss", AT), 17.25);
    let end = period("boss", AT).unwrap().ends;
    assert!(record_boss_damage(
        &mut own.save,
        "song_duc_ma_bao",
        true,
        3.0,
        end
    ));
    assert_eq!(score(&own.save, "boss", end), 3.0);
    assert_eq!(score(&own.save, "boss", end - 1), 17.25);
    let result = handle_at(&state, &own, "xephang.xem", &json!({}), end);
    assert_eq!(result["boss"]["dmg"], 3.0);
    assert!(result["boss"]["ngoi"].is_null());
    assert!(result["danhHieu"]["boss"].is_null());
    assert!(record_boss_damage(
        &mut own.save,
        "song_duc_ma_bao",
        true,
        1.0,
        end + 2 * WEEK
    ));
    assert!(own.save["flags"][LEDGER]["boss"]["previous"].is_null());
}

#[test]
fn human_boards_require_real_admitted_opponents_and_deduplicate_each_victim_per_battle() {
    let state = test_support::state();
    let mut killer = actor(&state, "HumanKiller");
    let mut victim = actor(&state, "HumanVictim");
    let session = json!({"id":"server-encounter","kind":"chientruong","active":true,
        "map":"chien_truong","khu":1000001,"end":AT+60_000,
        "members":[{"id":killer.id},{"id":victim.id}]});
    for p in [&mut killer, &mut victim] {
        p.map_id = "chien_truong".into();
        p.khu = 1000001;
        p.save["svActivity"] = session.clone();
    }
    let before = killer.save.clone();
    assert!(!record_activity_kill(&mut killer, &victim, AT));
    victim.downed = true;
    victim.hp = 0.0;
    victim.downed_until_ms = AT + 5000;
    victim.save["svActivity"]["spectator"] = json!(true);
    assert!(!record_activity_kill(&mut killer, &victim, AT));
    assert_eq!(killer.save, before);
    victim.save["svActivity"]["spectator"] = json!(false);
    assert!(record_activity_kill(&mut killer, &victim, AT));
    victim.downed_until_ms += 5000;
    assert!(!record_activity_kill(&mut killer, &victim, AT + 1));
    assert_eq!(score(&killer.save, "chientruong", AT), 1.0);
    killer.save["svActivity"]["id"] = json!("second-server-encounter");
    victim.save["svActivity"]["id"] = json!("second-server-encounter");
    assert!(record_activity_kill(&mut killer, &victim, AT + 2));
    assert_eq!(score(&killer.save, "chientruong", AT), 2.0);
    killer.save["svActivity"]["kind"] = json!("huthien");
    victim.save["svActivity"]["kind"] = json!("huthien");
    assert!(!record_activity_kill(&mut killer, &victim, AT + 3));
    killer.sect_id = Some("sect-a".into());
    victim.sect_id = Some("sect-b".into());
    assert!(record_activity_kill(&mut killer, &victim, AT + 3));
    assert!(!record_activity_kill(&mut killer, &victim, AT + 3));
    assert_eq!(score(&killer.save, "hasat", AT), 1.0);
    victim.user_id = "training-bot".into();
    assert!(!record_activity_kill(&mut killer, &victim, AT + 4));
}

#[test]
fn public_tournament_points_scale_placement_separately_from_match_wins_and_replay_once() {
    let mut save = json!({"flags":{}});
    assert!(!record_tournament_result(
        &mut save,
        "lk",
        "luyen_khi",
        2,
        0,
        false,
        false,
        16,
        AT
    ));
    assert!(!record_tournament_result(
        &mut save, "bye", "truc_co", 0, 1, true, false, 16, AT
    ));
    assert!(record_tournament_result(
        &mut save, "match-1", "truc_co", 1, 0, false, false, 8, AT
    ));
    assert!(record_tournament_result(
        &mut save, "match-2", "truc_co", 1, 0, false, false, 8, AT
    ));
    assert!(record_tournament_result(
        &mut save,
        "placement",
        "truc_co",
        2,
        1,
        true,
        false,
        8,
        AT
    ));
    assert!(!record_tournament_result(
        &mut save,
        "placement",
        "truc_co",
        2,
        1,
        true,
        false,
        8,
        AT
    ));
    assert_eq!(score(&save, "daihoi", AT), 70.0);
    let bucket = metric(&save, "daihoi", period("daihoi", AT).unwrap().id).unwrap();
    assert_eq!(bucket["thang"], 2);
    assert_eq!(bucket["vd"], 1);
    let mut team = json!({"flags":{}});
    record_tournament_result(&mut team, "win", "truc_co", 1, 0, false, true, 16, AT);
    record_tournament_result(&mut team, "place", "truc_co", 1, 1, true, true, 16, AT);
    assert_eq!(score(&team, "daihoi", AT), 60.0);
}

#[test]
fn encounter_damage_is_cumulative_actual_hp_loss_and_idempotent_across_serialization() {
    let mut session = json!({"id":"encounter-dinh","kind":"huthien","stage":3});
    let mut save = json!({"flags":{}});
    record_encounter_hit(&mut session, "p", "htd_hu_anh", 12.5, AT);
    record_encounter_hit(&mut session, "other", "htd_hu_anh", 7.0, AT);
    record_encounter_hit(&mut session, "p", "htd_thu_ve", 99.0, AT);
    assert!(record_encounter_damage(&mut save, "p", &session));
    assert!(!record_encounter_damage(&mut save, "p", &session));
    assert_eq!(score(&save, "dinh", AT), 12.5);
    let mut restored: Value = serde_json::from_str(&save.to_string()).unwrap();
    assert!(!record_encounter_damage(&mut restored, "p", &session));
    record_encounter_hit(&mut session, "p", "htd_hu_anh", 2.0, AT + 1);
    assert!(record_encounter_damage(&mut restored, "p", &session));
    assert_eq!(score(&restored, "dinh", AT), 14.5);
}

#[test]
fn vinh_danh_reads_durable_tournament_team_champions_and_ladder_history_without_snapshots() {
    let state = test_support::state();
    let own = actor(&state, "Champion");
    state.save_runtime_document("tournaments",&json!({
        "current":{"schedule":{"ends":AT},"brackets":{"truc_co":{"done":true,"champion":"team-1",
        "teams":{"team-1":[own.id,"ally"]},"entrants":[{"id":own.id,"name":"Champion"},{"id":"ally","name":"Ally"}]}}},
        "previous":{"schedule":{"ends":AT-DAY},"brackets":{"truc_co":{"done":true,"champion":"old",
        "entrants":[{"id":"old","name":"Prior"}]}}}})).unwrap();
    state
        .save_runtime_document(
            "ladder",
            &json!({"boards":{"tan":{"champion":"Champion",
        "history":[{"ngay":20000,"ten":"Champion"},{"ngay":19999,"ten":"PriorLadder"}],
        "seats":[{"save":{"password":"must-not-leak"}}]}}}),
        )
        .unwrap();
    let result = handle_at(&state, &own, "vinhdanh.xem", &json!({}), AT);
    assert_eq!(result["muc"][1]["nguoi"], "Champion · Ally");
    assert_eq!(result["muc"][1]["la"], true);
    assert_eq!(result["muc"][1]["cu"][0]["nguoi"], "Prior");
    assert_eq!(result["muc"][4]["nguoi"], "Champion");
    assert_eq!(result["muc"][4]["cu"][0]["nguoi"], "PriorLadder");
    assert!(!result.to_string().contains("must-not-leak"));
}

#[test]
fn timed_title_projection_never_grants_ownership_and_missing_names_do_not_leak_logins() {
    let state = test_support::state();
    let mut own = actor(&state, "TitleReader");
    own.save["flags"]["danhHieuHan"] = json!([
        {"id":"hang_long_phuc_ho","han":AT+1},
        {"id":"van_dao_chan_quan","han":AT-1}
    ]);
    let account = state.create_or_get_guest("private-login-only", &Default::default());
    {
        let mut account = state.accounts.get_mut(&account.user_id).unwrap();
        account.has_char = true;
        account.appearance = json!({});
    }
    let result = handle_at(&state, &own, "xephang.xem", &json!({}), AT);
    assert_eq!(result["danhHieu"]["boss"]["ten"], "TitleReader");
    assert_eq!(result["danhHieu"]["boss"]["la"], true);
    assert!(result["danhHieu"]["tusi"].is_null());
    assert!(!result.to_string().contains("private-login-only"));
}
