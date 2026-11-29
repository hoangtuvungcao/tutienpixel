use super::*;
use crate::state::{test_support, SectRecord};

const TUESDAY: i64 = 20_753 * DAY + 21 * HOUR - VN;
const SATURDAY: i64 = 20_750 * DAY + 21 * HOUR - VN;

async fn fixture(
    guild_count: usize,
    at: i64,
) -> (
    Arc<AppState>,
    Vec<tokio::sync::mpsc::UnboundedReceiver<String>>,
) {
    let state = test_support::state();
    let mut receivers = vec![];
    for g in 0..guild_count {
        let guild = format!("scheduled-guild-{g}");
        let mut members = vec![];
        for n in 0..3 {
            let mut p = test_support::player(&state);
            p.id = format!("scheduled-{g}-{n}");
            p.user_id = p.id.clone();
            p.name = p.id.clone();
            p.khu = (g * 3 + n) as u32 % 4 + 1;
            p.sect_id = Some(guild.clone());
            p.save["realm"] = json!("luyen_khi_13");
            p.save[SAVE] = Value::Null;
            let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
            p.tx = tx;
            receivers.push(rx);
            members.push(json!({"id":p.id,"ten":p.name,"chuc":if n==0{"tong_chu"}else{"truong_lao"},"vaoLuc":at-MEMBER_AGE-1}));
            crate::systems::social_activities::transactions::enroll(&state, &p);
            state
                .active_sessions
                .insert(p.id.clone(), format!("auth-{}", p.id));
            state
                .online_users
                .insert(p.id.clone(), (p.map_id.clone(), p.khu));
            state
                .get_or_create_room(&p.map_id, p.khu)
                .write()
                .await
                .players
                .insert(p.id.clone(), p);
        }
        state.sects.insert(
            guild.clone(),
            SectRecord {
                id: guild,
                ten: format!("Tông Lịch {g}"),
                phe: "chinh".into(),
                chu_id: format!("scheduled-{g}-0"),
                chu_ten: format!("scheduled-{g}-0"),
                cap: 1,
                quy: 0,
                thong_bao: String::new(),
                co: json!({}),
                thanh_vien: members,
                don_xin: vec![],
            },
        );
    }
    (state, receivers)
}

async fn finish_wave(state: &Arc<AppState>, now: i64) {
    let event = current_event(state).unwrap();
    let mut sessions = HashMap::new();
    for m in event["matches"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["done"] != true)
    {
        let mut s = m["session"].clone();
        let n = s["stagePlan"].as_array().unwrap().len();
        s["results"] = json!(vec!["a"; n]);
        for m in s["roster"].as_array_mut().unwrap() {
            m["played"] = json!(true);
            m["selected"] = json!(true);
            m["alive"] = json!(m["side"] == 0);
            m["kills"] = json!(u64::from(m["side"] == 0));
            m["deaths"] = json!(u64::from(m["side"] == 1));
        }
        finish(&mut s, now);
        s["revision"] = json!(s["revision"].as_u64().unwrap() + 10);
        sessions.insert(s["id"].as_str().unwrap().to_owned(), s);
    }
    let arcs: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
    for arc in arcs {
        let mut r = arc.write().await;
        let mut changed: Vec<_> = r.players.values().cloned().collect();
        for p in &mut changed {
            if let Some(s) = p.save[SAVE]["id"].as_str().and_then(|id| sessions.get(id)) {
                p.save[SAVE] = s.clone();
                project_save(&mut p.save, &p.id, s);
            }
        }
        state
            .transact_players_state(&mut changed, |_| (json!({"ok":true}), true))
            .unwrap();
        for p in changed {
            r.players.insert(p.id.clone(), p);
        }
    }
}

#[test]
fn tmc_schedule_public_vn_calendar_has_exact_open_duration_and_rollover() {
    let c = calendar(TUESDAY - 900_001);
    assert_eq!(c["id"], format!("tmc:{TUESDAY}"));
    assert_eq!(c["bayGio"], TUESDAY - 900_001);
    assert_eq!(c["giaiDoan"], "NGHI");
    assert_eq!(c["batDauLuc"], TUESDAY);
    assert_eq!(calendar(TUESDAY - 900_000)["giaiDoan"], "DANG_KY");
    assert_eq!(calendar(TUESDAY)["giaiDoan"], "DANG_DAU");
    assert_eq!(c["ketThucLuc"], TUESDAY + 1_800_000);
    let sat = calendar(SATURDAY);
    assert_eq!(sat["theThuc"], "bang");
    assert_eq!(sat["ketThucLuc"], SATURDAY + 2_400_000);
    assert_ne!(calendar(TUESDAY + 1_800_000)["id"], c["id"]);
}

#[tokio::test]
async fn tmc_schedule_auto_admission_is_cross_room_authenticated_and_atomic() {
    let (state, mut receivers) = fixture(2, TUESDAY).await;
    tick_global(&state, TUESDAY - 1).await;
    assert!(current_event(&state).is_none());
    test_support::fail_writes(&state, true);
    tick_global(&state, TUESDAY).await;
    assert!(current_event(&state).is_none());
    assert!(state.accounts.iter().all(|a| a.save[SAVE].is_null()));
    assert!(receivers.iter_mut().all(|rx| rx.try_recv().is_err()));
    test_support::fail_writes(&state, false);
    tick_global(&state, TUESDAY).await;
    let e = current_event(&state).unwrap();
    assert_eq!(e["guilds"].as_array().unwrap().len(), 2);
    for account in state.accounts.iter() {
        assert_eq!(account.save[SAVE]["scheduledTmc"], true);
        assert_eq!(account.save[SAVE]["phase"], "waiting");
        assert_eq!(account.save[SAVE]["pendingWarp"]["mapId"], "tmc_cho");
    }
    tick_global(&state, TUESDAY + 3_000).await;
    let e = current_event(&state).unwrap();
    assert_eq!(e["matches"].as_array().unwrap().len(), 1);
    assert_eq!(e["matches"][0]["session"]["stagePlan"], json!([1, 2, 3]));
    assert_eq!(
        e["matches"][0]["session"]["roster"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    assert!(state
        .accounts
        .iter()
        .all(|a| a.save[SAVE]["pendingWarp"]["mapId"] == "san_dau_vip"));
}

#[tokio::test]
async fn tmc_schedule_admission_excludes_missing_auth_underage_and_busy_members() {
    let (state, _receivers) = fixture(4, TUESDAY).await;
    state.active_sessions.remove("scheduled-0-0");
    state.sects.get_mut("scheduled-guild-1").unwrap().thanh_vien[0]["vaoLuc"] =
        json!(TUESDAY - MEMBER_AGE + 1);
    let arc = state.get_or_create_room("tan_vien", 3);
    arc.write()
        .await
        .players
        .get_mut("scheduled-2-0")
        .unwrap()
        .downed = true;
    tick_global(&state, TUESDAY).await;
    let e = current_event(&state).unwrap();
    assert_eq!(e["guilds"].as_array().unwrap().len(), 1);
    assert_eq!(e["guilds"][0]["id"], "scheduled-guild-3");
}

#[tokio::test]
async fn tmc_schedule_five_matches_reuse_three_duels_and_commit_rewards_once() {
    let (state, _receivers) = fixture(2, TUESDAY).await;
    tick_global(&state, TUESDAY).await;
    let mut now = TUESDAY + 3_000;
    tick_global(&state, now).await;
    for round in 1..=5 {
        let e = current_event(&state).unwrap();
        assert_eq!(e["round"], round);
        assert_eq!(e["matches"].as_array().unwrap().len(), round as usize);
        assert_eq!(
            e["matches"][round as usize - 1]["session"]["stagePlan"],
            json!([1, 2, 3])
        );
        finish_wave(&state, now + 100).await;
        now += 1_100;
        tick_global(&state, now).await;
        now = current_event(&state).unwrap()["nextAt"].as_i64().unwrap();
        tick_global(&state, now).await;
    }
    let e = current_event(&state).unwrap();
    assert_eq!(e["done"], true);
    assert!(e["guilds"]
        .as_array()
        .unwrap()
        .iter()
        .all(|g| g["luot"] == 5));
    let before: Vec<_> = state
        .accounts
        .iter()
        .map(|a| (a.user_id.clone(), a.save.clone()))
        .collect();
    tick_global(&state, now + 60_000).await;
    for (id, save) in before {
        assert_eq!(state.accounts.get(&id).unwrap().save, save);
        assert!(save["flags"]["tmcMatchFinals"]
            .as_object()
            .is_none_or(|rows| rows.is_empty()));
        let pending = &save["flags"][REWARDS];
        assert_eq!(pending.as_object().unwrap().len(), 5);
        assert!(pending
            .as_object()
            .unwrap()
            .values()
            .all(|r| r["claimed"] == true));
    }
    assert!(state
        .sects
        .iter()
        .all(|s| s.co["combatRewardReceipts"].as_object().unwrap().len() == 5));
}

#[tokio::test]
async fn tmc_schedule_saturday_groups_then_real_bracket_and_native_ui() {
    let (state, _receivers) = fixture(8, SATURDAY).await;
    tick_global(&state, SATURDAY).await;
    let e = current_event(&state).unwrap();
    assert_eq!(e["phase"], "bang");
    assert_eq!(
        groups(&e).iter().map(Vec::len).collect::<Vec<_>>(),
        vec![4, 4]
    );
    let mut now = SATURDAY + 3_000;
    tick_global(&state, now).await;
    for _ in 0..3 {
        finish_wave(&state, now + 100).await;
        now += 1_100;
        tick_global(&state, now).await;
        now = current_event(&state).unwrap()["nextAt"].as_i64().unwrap();
        tick_global(&state, now).await;
    }
    let e = current_event(&state).unwrap();
    assert_eq!(e["phase"], "nhanh");
    assert_eq!(e["seeds"].as_array().unwrap().len(), 4);
    assert_eq!(e["bracketRounds"].as_array().unwrap().len(), 1);
    assert!(e["matches"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["gd"] == "nhanh")
        .all(|m| m["session"]["stagePlan"] == json!([1, 2, 3])));
    for _ in 0..2 {
        finish_wave(&state, now + 100).await;
        now += 1_100;
        tick_global(&state, now).await;
        now = current_event(&state).unwrap()["nextAt"].as_i64().unwrap();
        tick_global(&state, now).await;
    }
    let e = current_event(&state).unwrap();
    assert_eq!(e["done"], true);
    assert!(e["champion"].is_string());
    assert!(e["guilds"]
        .as_array()
        .unwrap()
        .iter()
        .all(|g| g["luot"].as_u64().unwrap_or(0) >= 5));
    assert_eq!(e["bracketRounds"].as_array().unwrap().len(), 2);
    assert_eq!(group_projection(&e)["nhanh"]["K"], 4);
    let arc = state.get_or_create_room("tan_vien", 1);
    let r = arc.read().await;
    let p = r.players.values().next().unwrap();
    let packet = native_status(&state, &r, p, now).unwrap();
    assert_eq!(packet["local"], false);
    assert_eq!(packet["xong"], true);
    assert_eq!(packet["tongs"].as_array().unwrap().len(), 8);
    assert_eq!(packet["bang"]["bang"].as_array().unwrap().len(), 2);
    assert_eq!(packet["bang"]["nhanh"]["vong"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn tmc_schedule_limits_simultaneous_pairs_and_persists_every_waiting_pair() {
    let (state, _receivers) = fixture(66, TUESDAY).await;
    tick_global(&state, TUESDAY).await;
    tick_global(&state, TUESDAY + 3_000).await;
    let event = current_event(&state).unwrap();
    assert_eq!(live_match_count(&event), 32);
    assert_eq!(event["pendingMatches"].as_array().unwrap().len(), 1);
    assert_eq!(
        test_support::restart(&state).runtime_document(DOCUMENT),
        state.runtime_document(DOCUMENT)
    );
    finish_wave(&state, TUESDAY + 3_100).await;
    tick_global(&state, TUESDAY + 4_100).await;
    let event = current_event(&state).unwrap();
    assert_eq!(event["matches"].as_array().unwrap().len(), 33);
    assert_eq!(live_match_count(&event), 1);
    assert!(event["pendingMatches"].as_array().unwrap().is_empty());
    assert_eq!(event["round"], 1);
    let mut all: Vec<_> = event["matches"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| {
            [
                m["a"].as_str().unwrap().to_owned(),
                m["b"].as_str().unwrap().to_owned(),
            ]
        })
        .collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 66);
}

#[tokio::test]
async fn tmc_schedule_final_at_exact_cutoff_still_commits_champion_and_placement() {
    let (state, _receivers) = fixture(8, SATURDAY).await;
    tick_global(&state, SATURDAY).await;
    let mut now = SATURDAY + 3_000;
    tick_global(&state, now).await;
    for _ in 0..4 {
        finish_wave(&state, now + 100).await;
        now += 1_100;
        tick_global(&state, now).await;
        now = current_event(&state).unwrap()["nextAt"].as_i64().unwrap();
        tick_global(&state, now).await;
    }
    let event = current_event(&state).unwrap();
    assert_eq!(event["round"], 2);
    assert_eq!(event["phase"], "nhanh");
    let end = event["calendar"]["ketThucLuc"].as_i64().unwrap();
    finish_wave(&state, end - 1).await;
    tick_global(&state, end).await;
    let event = current_event(&state).unwrap();
    assert_eq!(event["done"], true);
    let champion = event["champion"].as_str().unwrap();
    assert_eq!(state.sects.get(champion).unwrap().co["tmc"]["nhanh"], 150);
    assert_eq!(state.sects.get(champion).unwrap().co["tmc"]["voDich"], 1);
    let arc = state.get_or_create_room("tan_vien", 1);
    let room = arc.read().await;
    let p = room.players.values().next().unwrap();
    let packet = native_status(&state, &room, p, end).unwrap();
    assert_ne!(packet["lich"]["id"], event["id"]);
    assert_eq!(packet["bangTruoc"]["ds"].as_array().unwrap().len(), 8);
    drop(room);
    let before = state.sects.get(champion).unwrap().clone();
    tick_global(&state, end + 1_000).await;
    assert_eq!(state.sects.get(champion).unwrap().co, before.co);
}

#[tokio::test]
async fn tmc_schedule_public_packet_has_previous_envelope_and_isolates_local_caps() {
    let (state, _receivers) = fixture(8, SATURDAY).await;
    tick_global(&state, SATURDAY).await;
    let mut document = state.runtime_document(DOCUMENT).unwrap();
    document["previous"] = document["current"].clone();
    state.save_runtime_document(DOCUMENT, &document).unwrap();
    let arc = state.get_or_create_room("tan_vien", 1);
    let mut room = arc.read().await.clone();
    let p = room.players.values().next().unwrap().clone();
    let packet = native_status(&state, &room, &p, SATURDAY + 1_000).unwrap();
    assert_eq!(packet["lich"]["id"], format!("tmc:{SATURDAY}"));
    assert_eq!(packet["lich"]["bayGio"], SATURDAY + 1_000);
    assert!(packet["bang"]["nhanh"].is_null());
    assert!(packet["bang"]["bang"][0]["id"].is_number());
    assert_eq!(packet["bangTruoc"]["ds"].as_array().unwrap().len(), 8);
    assert!(packet["bangTruoc"]["bang"]["bang"].is_array());
    tick_global(&state, SATURDAY + 3_000).await;
    let event = current_event(&state).unwrap();
    let s = event["matches"][0]["session"].clone();
    let mut unrelated = test_support::player(&state);
    unrelated.id = "unrelated-practice".into();
    unrelated.save[SAVE] = s.clone();
    unrelated.save[SAVE]["id"] = json!("local-unrelated-cap");
    unrelated.save[SAVE]["scheduledTmc"] = json!(false);
    room.players.insert(unrelated.id.clone(), unrelated);
    let packet = native_status(&state, &room, &p, SATURDAY + 3_100).unwrap();
    assert_eq!(packet["local"], false);
    assert!(!packet["caps"].as_array().unwrap().is_empty());
    assert!(packet["caps"]
        .as_array()
        .unwrap()
        .iter()
        .all(|cap| cap["ketQua"].as_array().unwrap().is_empty()));
    assert!(packet["caps"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c["local"] == false));
    let mut viewer = test_support::player(&state);
    viewer.id = "outside-scheduled-viewer".into();
    viewer.user_id = viewer.id.clone();
    viewer.save[SAVE] = s.clone();
    viewer.save[SAVE]["tmcViewer"] = json!(true);
    let packet = native_status(&state, &room, &viewer, SATURDAY + 3_100).unwrap();
    assert_eq!(packet["xem"]["capId"], s["id"]);
    assert_eq!(tran(&s, SATURDAY + 3_100)["ky"], event["id"]);
    assert!(tran(&s, SATURDAY + 3_100)["tenVong"]
        .as_str()
        .unwrap()
        .starts_with("Vòng bảng"));
    let (small, _receivers) = fixture(2, SATURDAY).await;
    tick_global(&small, SATURDAY).await;
    let arc = small.get_or_create_room("tan_vien", 1);
    let room = arc.read().await;
    let p = room.players.values().next().unwrap();
    let packet = native_status(&small, &room, p, SATURDAY).unwrap();
    assert_eq!(packet["lich"]["theThuc"], "bang");
    assert_eq!(packet["theThuc"], "thuysi");
    assert!(packet["bang"].is_null());
}

#[tokio::test]
async fn tmc_schedule_native_weekly_board_is_scoped_and_preserves_lifetime_reputation() {
    let (state, _receivers) = fixture(2, TUESDAY).await;
    tick_global(&state, TUESDAY).await;
    tick_global(&state, TUESDAY + 3_000).await;
    finish_wave(&state, TUESDAY + 3_100).await;
    tick_global(&state, TUESDAY + 4_100).await;
    let arc = state.get_or_create_room("tan_vien", 1);
    let mut room = arc.write().await;
    let id = room.players.keys().next().unwrap().clone();
    let packet = super::super::handle(
        &state,
        &mut room,
        &id,
        "tmc",
        "bang",
        &json!({}),
        TUESDAY + 4_100,
    )
    .unwrap();
    assert_eq!(packet["bang"]["local"], false);
    assert_eq!(packet["bang"]["tuan"], week_id(TUESDAY));
    assert_eq!(packet["bang"]["ds"].as_array().unwrap().len(), 2);
    let next = board(&state, &room.players[&id], TUESDAY + 7 * DAY).unwrap();
    assert!(next["ds"].as_array().unwrap().is_empty());
    assert!(state
        .sects
        .iter()
        .any(|s| s.co["tmc"]["diem"].as_u64().unwrap_or(0) > 0));
}

#[tokio::test]
async fn tmc_schedule_native_bracket_keeps_bye_rows_and_original_size() {
    let state = test_support::state();
    let mut room = state.get_or_create_room("tan_vien", 1).read().await.clone();
    let ids = vec!["bye-guild-a", "bye-guild-b", "bye-guild-c"];
    let guilds: Vec<_> = ids
        .iter()
        .map(|id| json!({"id":id,"ten":id,"roster":[],"capId":null,"diem":0,"luot":0}))
        .collect();
    let mut event = json!({"id":"tmc:bye-test","calendar":calendar(SATURDAY),"phase":"nhanh","round":0,"nextAt":SATURDAY,
        "groups":[ids],"seeds":ids,"guilds":guilds,"matches":[],"pendingMatches":[],"bracketRounds":[],"bracketK":4,"done":false});
    advance(&state, &mut event, &mut room, &mut HashMap::new(), SATURDAY);
    let projection = group_projection(&event);
    assert_eq!(projection["nhanh"]["K"], 4);
    let caps = projection["nhanh"]["vong"][0].as_array().unwrap();
    assert_eq!(caps.len(), 2);
    assert_eq!(
        caps.iter()
            .filter(|cap| cap["b"].is_null() && cap["qua"] == cap["a"] && cap["dang"] == false)
            .count(),
        1
    );
}

#[tokio::test]
async fn tmc_schedule_completion_failure_retains_live_match_and_retries_after_restart() {
    let (state, _receivers) = fixture(2, TUESDAY).await;
    tick_global(&state, TUESDAY).await;
    tick_global(&state, TUESDAY + 3_000).await;
    finish_wave(&state, TUESDAY + 3_100).await;
    let before = state.runtime_document(DOCUMENT);
    test_support::fail_writes(&state, true);
    tick_global(&state, TUESDAY + 4_100).await;
    assert_eq!(state.runtime_document(DOCUMENT), before);
    assert!(state.sects.iter().all(|s| s.quy == 0));
    test_support::fail_writes(&state, false);
    tick_global(&state, TUESDAY + 4_100).await;
    let saved = state.runtime_document(DOCUMENT);
    let restart = test_support::restart(&state);
    assert_eq!(restart.runtime_document(DOCUMENT), saved);
    assert!(restart
        .accounts
        .iter()
        .all(|a| a.save["flags"][REWARDS].as_object().unwrap().len() == 1));
    let mut save = restart.accounts.get("scheduled-0-0").unwrap().save.clone();
    recover_save(&restart, &mut save, "scheduled-0-0", TUESDAY + 4_200);
    assert_eq!(save[SAVE]["phase"], "waiting");
}

#[test]
fn tmc_schedule_pending_rewards_never_partial_claim_and_replay() {
    let state = test_support::state();
    let event = json!({"id":"test-reward-event"});
    let mut save = json!({"bag":{},"flags":{}});
    reward_receipt(
        &mut save,
        "one",
        &event,
        vec![json!({"id":"chien_huan","n":10})],
    );
    assert!(grant_pending(&state, &mut save));
    assert_eq!(save["bag"]["chien_huan"], 10);
    assert!(!grant_pending(&state, &mut save));
    reward_receipt(
        &mut save,
        "one",
        &event,
        vec![json!({"id":"chien_huan","n":999})],
    );
    assert_eq!(save["bag"]["chien_huan"], 10);
    reward_receipt(
        &mut save,
        "bad",
        &event,
        vec![
            json!({"id":"chien_huan","n":10}),
            json!({"id":"missing-item-test","n":1}),
        ],
    );
    assert!(!grant_pending(&state, &mut save));
    assert_eq!(save["bag"]["chien_huan"], 10);
    assert_eq!(save["flags"][REWARDS]["bad"]["claimed"], false);
}

#[tokio::test]
async fn tmc_schedule_waiting_heartbeat_and_single_melee_use_native_result_slots() {
    let (state, _receivers) = fixture(8, SATURDAY).await;
    tick_global(&state, SATURDAY).await;
    let e = current_event(&state).unwrap();
    let mut room = state
        .get_or_create_room("tmc_cho", e["lobbyKhu"].as_u64().unwrap() as u32)
        .read()
        .await
        .clone();
    let source = state.get_or_create_room("tan_vien", 1);
    let p = source.read().await.players.values().next().unwrap().clone();
    let id = p.id.clone();
    let mut p = p;
    p.map_id = room.map_id.clone();
    p.khu = room.khu;
    room.players.insert(id.clone(), p);
    super::super::tick(&state, &mut room, SATURDAY + 1_000);
    assert_eq!(room.players[&id].save[SAVE]["phase"], "waiting");
    assert_ne!(room.players[&id].save[SAVE]["done"], true);
    tick_global(&state, SATURDAY + 3_000).await;
    let e = current_event(&state).unwrap();
    let mut s = e["matches"][0]["session"].clone();
    assert_eq!(s["stagePlan"], json!([3]));
    assert_eq!(s["stage"], 3);
    for m in s["roster"].as_array_mut().unwrap() {
        if m["side"] == 1 {
            m["abandoned"] = json!(true);
            m["alive"] = json!(false);
        }
    }
    forfeit_absent_guild(&mut s, SATURDAY + 3_100);
    assert_eq!(s["results"], json!(["a"]));
    assert_eq!(scores(&s).0, [3, 0]);
    let packet = tran(&s, SATURDAY + 3_100);
    assert_eq!(packet["dsTran"], json!([3]));
    assert_eq!(packet["ketQua"], json!([null, null, "a"]));
}
