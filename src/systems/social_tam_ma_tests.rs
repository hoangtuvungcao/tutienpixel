use super::*;
use crate::state::{test_support, AccountRecord, SectRecord};
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};

const NOW: i64 = 1_800_000_000_000;
type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

fn fixture(count: usize) -> (Arc<AppState>, Game, Vec<mpsc::UnboundedReceiver<String>>) {
    let state = test_support::state();
    let mut game = Game::new(2_100_000, false, "p0", NOW);
    let mut receivers = Vec::new();
    for index in 0..count {
        let (tx, rx) = mpsc::unbounded_channel();
        receivers.push(rx);
        game.members.push(Member {
            id: format!("p{index}"),
            name: format!("Người {index}"),
            mask: index,
            ma: false,
            berserk: false,
            secondary: None,
            guardian_used: false,
            guardian_shield: false,
            talisman: None,
            talisman_shield: false,
            inspect_charges: 0,
            ma_khi: 0,
            disguise: None,
            disguise_at: 0,
            observed: HashSet::new(),
            mirror: false,
            summon_used: false,
            food_used: false,
            boat_seat: None,
            boat_after: 0,
            position_dirty: false,
            alive: true,
            left: false,
            in_room: true,
            x: 1168.0,
            y: 1104.0,
            last_online: NOW,
            admitted: NOW,
            kill_at: 0,
            vent_at: 0,
            last_vent: None,
            bell_used: false,
            hold: None,
            chat_at: 0,
            tasks: Vec::new(),
            completion_pending: false,
            tx,
        });
    }
    (state, game, receivers)
}

fn playing() -> (Arc<AppState>, Game, Vec<mpsc::UnboundedReceiver<String>>) {
    let (state, mut game, receivers) = fixture(5);
    assert_eq!(game.start(NOW)["ok"], true);
    // Stable identities let the tests independently exercise every action.
    for p in &mut game.members {
        p.ma = p.id == "p0";
    }
    game.phase = "dem";
    (state, game, receivers)
}

fn packets(rx: &mut mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut values = Vec::new();
    while let Ok(raw) = rx.try_recv() {
        values.push(serde_json::from_str(&raw).unwrap());
    }
    values
}

fn complete_personal_tasks(state: &AppState, game: &mut Game, index: usize, mut at: i64) -> i64 {
    let id = game.members[index].id.clone();
    let tasks: Vec<_> = game.members[index]
        .tasks
        .iter()
        .filter(|task| !task.done)
        .map(|task| task.id.clone())
        .collect();
    for task in tasks {
        loop {
            let assigned = game.members[index]
                .tasks
                .iter()
                .find(|t| t.id == task)
                .unwrap();
            if assigned.done {
                break;
            }
            let point = map_point(state, task_current_point(assigned).unwrap()).unwrap();
            game.members[index].x = point.0;
            game.members[index].y = point.1;
            assert_eq!(
                game.apply(
                    state,
                    &id,
                    "tamma.lam",
                    &json!({"viec":task,"pha":"mo"}),
                    at
                )["ok"],
                true
            );
            at += match task.as_str() {
                "thap_huong" => 2_600,
                "quay_toi" => 3_600,
                "ganh_thuy" => 1_700,
                _ => TASK_MS,
            };
            assert_eq!(
                game.apply(
                    state,
                    &id,
                    "tamma.lam",
                    &json!({"viec":task,"pha":"xong"}),
                    at
                )["ok"],
                true
            );
            at += 1;
        }
    }
    at
}

#[test]
fn tam_ma_start_bounds_clamps_roles_and_never_discloses_other_roles_or_tasks() {
    for count in [4, 5, 6, 7, 10, 11, 15] {
        let (_, mut game, mut receivers) = fixture(count);
        let result = game.start(NOW);
        assert_eq!(result["ok"], count >= 5);
        if count < 5 {
            continue;
        }
        let ma = game.members.iter().filter(|p| p.ma).count();
        assert_eq!(
            ma,
            if count <= 6 {
                1
            } else if count <= 10 {
                2
            } else {
                3
            }
        );
        for (i, p) in game.members.iter().enumerate() {
            let view = game.view(&p.id, NOW);
            assert_eq!(view["op"], "sect");
            assert_eq!(view["act"], "tamma");
            assert_eq!(view["catCau"], -1);
            assert_eq!(view["toi"]["mat"], p.mask);
            assert_eq!(view["toi"]["viec"].as_array().unwrap().len(), 4);
            assert_eq!(view["cai"]["nangCao"], false);
            assert_eq!(
                view["toi"]["dong"].as_array().unwrap().len(),
                if p.ma { ma - 1 } else { 0 }
            );
            for entry in view["cho"].as_array().unwrap() {
                assert!(entry.get("vai").is_none());
                assert!(entry.get("viec").is_none());
            }
            let events = packets(&mut receivers[i]);
            assert_eq!(events.iter().filter(|e| e["k"] == "vai").count(), 1);
            assert_eq!(events[0]["mat"], p.mask);
        }
    }
    let (_, mut game, _) = fixture(5);
    game.setting_ma = 3;
    assert_eq!(game.start(NOW)["ok"], true);
    assert_eq!(game.ma_count, 2);
}

#[test]
fn tam_ma_settings_require_host_lobby_and_validate_atomically() {
    let (state, mut game, _) = fixture(5);
    assert_eq!(
        game.apply(&state, "p1", "tamma.khai", &json!({}), NOW)["ok"],
        false
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.caiDat", &json!({"soMa":2}), NOW)["ok"],
        false
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"soMa":2,"banGiay":1}),
            NOW
        )["ok"],
        false
    );
    assert_eq!(game.setting_ma, 0);
    assert_eq!(game.discussion_sec, 60);
    assert_eq!(
        game.apply(&state, "p0", "tamma.caiDat", &json!({"nangCao":"yes"}), NOW)["ok"],
        false
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"op":"cmd","cmd":"tamma.caiDat","rid":2,"banGiay":45}),
            NOW
        )["ok"],
        true
    );
    assert_eq!(game.discussion_sec, 45);
    assert_eq!(game.start(NOW)["ok"], true);
    assert_eq!(
        game.apply(&state, "p0", "tamma.caiDat", &json!({"soMa":2}), NOW)["ok"],
        false
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW)["ok"],
        false
    );
}

#[path = "social_tam_ma_advanced_tests.rs"]
mod advanced_tests;

#[path = "social_tam_ma_environment_tests.rs"]
mod environment_tests;

#[test]
fn tam_ma_secondary_role_settings_validate_atomically_and_assign_privately() {
    let (state, mut game, _) = fixture(9);
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"vaiPhu":"luon","loVai":"false","soMa":2}),
            NOW
        )["ok"],
        false
    );
    assert_eq!(game.secondary_mode, "tat");
    assert!(game.reveal_sealed);
    assert_eq!(game.setting_ma, 0);
    assert_eq!(
        game.apply(&state, "p1", "tamma.caiDat", &json!({"vaiPhu":"luon"}), NOW)["ok"],
        false
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"vaiPhu":"other"}),
            NOW
        )["ok"],
        false
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"vaiPhu":"tu","loVai":false}),
            NOW
        )["ok"],
        true
    );
    assert_eq!(game.start(NOW)["ok"], true);
    assert_eq!(
        game.members
            .iter()
            .filter(|p| p.secondary.is_some())
            .count(),
        3
    );
    for role in ["ho_phap", "van_hon", "chuong_dang"] {
        assert_eq!(
            game.members
                .iter()
                .filter(|p| p.secondary == Some(role))
                .count(),
            1
        );
    }
    assert!(game
        .members
        .iter()
        .filter(|p| p.ma)
        .all(|p| p.secondary.is_none()));
    for p in &game.members {
        let view = game.view(&p.id, NOW);
        assert_eq!(view["toi"]["phu"], json!(p.secondary));
        assert_eq!(view["cai"]["loVai"], false);
        assert_eq!(view["cai"]["nangCao"], false);
        assert_eq!(
            view["caiHoTro"],
            json!(["soMa", "banGiay", "vaiPhu", "loVai", "nangCao", "huong", "khuyen"])
        );
        assert!(view["cho"]
            .as_array()
            .unwrap()
            .iter()
            .all(|entry| entry.get("phu").is_none()));
    }
    for (count, mode, expected) in [(8, "tu", 0), (9, "tat", 0), (5, "luon", 3)] {
        let (_, mut game, _) = fixture(count);
        game.secondary_mode = mode.into();
        game.start(NOW);
        assert_eq!(
            game.members
                .iter()
                .filter(|p| p.secondary.is_some())
                .count(),
            expected
        );
    }
}

#[test]
fn tam_ma_guardian_checks_role_range_life_and_one_charge_per_round() {
    let (state, mut game, mut receivers) = playing();
    game.members[1].secondary = Some("ho_phap");
    assert_eq!(
        game.apply(
            &state,
            "p2",
            "tamma.hoPhap",
            &json!({"id":"p3"}),
            NOW + 13_000
        )["ma"],
        "khong_vai"
    );
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.hoPhap",
            &json!({"id":"p1"}),
            NOW + 13_000
        )["ma"],
        "khong_muc_tieu"
    );
    game.members[2].x += 97.0;
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.hoPhap",
            &json!({"id":"p2"}),
            NOW + 13_000
        )["ma"],
        "xa"
    );
    assert!(!game.members[1].guardian_used);
    game.members[2].x -= 97.0;
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.hoPhap",
            &json!({"id":"p2"}),
            NOW + 13_000
        ),
        json!({"ok":true,"mat":2})
    );
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.hoPhap",
            &json!({"id":"p3"}),
            NOW + 13_000
        )["ma"],
        "da_dung"
    );
    for rx in &mut receivers {
        packets(rx);
    }
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p2"}), NOW + 14_000)["duocChe"],
        true
    );
    assert!(game.members[2].alive);
    assert!(!game.members[2].guardian_shield);
    assert!(game.corpses.is_empty());
    assert_eq!(game.members[0].kill_at, NOW + 39_000);
    let events = packets(&mut receivers[2]);
    assert!(events.iter().any(|p| p["k"] == "doi"));
    assert!(!events.iter().any(|p| p["k"] == "chet" || p["k"] == "xac"));
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p2"}), NOW + 39_000)["ok"],
        true
    );
    assert!(!game.members[2].alive);
    game.begin_meeting(3, "bao", 2, NOW + 40_000);
    game.advance(&state, NOW + 100_000);
    game.advance(&state, NOW + 130_000);
    game.advance(&state, NOW + 136_000);
    assert!(!game.members[1].guardian_used);
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.hoPhap",
            &json!({"id":"p2"}),
            NOW + 137_000
        )["ma"],
        "khong_muc_tieu"
    );
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.hoPhap",
            &json!({"id":"p3"}),
            NOW + 137_000
        )["ok"],
        true
    );
    game.members[1].alive = false;
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.hoPhap",
            &json!({"id":"p4"}),
            NOW + 138_000
        )["ma"],
        "da_chet"
    );
}

#[test]
fn tam_ma_medium_uses_server_corpse_time_and_lamps_are_proximity_scoped() {
    let (state, mut game, _) = playing();
    game.members[1].secondary = Some("van_hon");
    game.members[2].secondary = Some("chuong_dang");
    assert_eq!(
        game.apply(&state, "p1", "tamma.vanHon", &json!({}), NOW + 14_000)["ma"],
        "xa"
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p3"}), NOW + 14_000)["ok"],
        true
    );
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.vanHon",
            &json!({"mat":0,"giay":99999}),
            NOW + 19_999
        ),
        json!({"ok":true,"mat":3,"giay":5})
    );
    assert_eq!(
        game.apply(&state, "p4", "tamma.vanHon", &json!({}), NOW + 20_000)["ma"],
        "khong_vai"
    );
    game.members[1].x += 81.0;
    assert_eq!(
        game.apply(&state, "p1", "tamma.vanHon", &json!({}), NOW + 20_000)["ma"],
        "xa"
    );
    // Only completed personal lamps enter the public wall; roles never do.
    game.members[3]
        .tasks
        .iter_mut()
        .find(|t| t.id == "thap_dang")
        .unwrap()
        .done = true;
    assert!(game.lamps(&state, &game.members[0], NOW + 20_000).is_none());
    let lamps = game.lamps(&state, &game.members[2], NOW + 20_000).unwrap();
    assert_eq!(lamps["co"], json!([3]));
    assert_eq!(lamps["tat"], json!([3]));
    assert!(lamps.get("phu").is_none());
    game.members[2].alive = false;
    assert!(game.lamps(&state, &game.members[2], NOW + 20_000).is_none());
    let point = map_point(&state, "hon_dang").unwrap();
    game.members[4].x = point.0;
    game.members[4].y = point.1;
    assert!(game.lamps(&state, &game.members[4], NOW + 20_000).is_some());
    game.begin_meeting(4, "bao", 3, NOW + 21_000);
    assert!(game.lamps(&state, &game.members[4], NOW + 21_000).is_none());
    assert!(game.corpses.is_empty());
}

#[test]
fn tam_ma_medium_selects_nearest_corpse_without_client_target_or_time() {
    let (state, mut game, _) = playing();
    game.members[1].secondary = Some("van_hon");
    game.members[4].x += 50.0;
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p3"}), NOW + 14_000)["ok"],
        true
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p4"}), NOW + 39_000)["ok"],
        true
    );
    let invented = json!({"mat":0,"giay":1234});
    assert_eq!(
        game.apply(&state, "p1", "tamma.vanHon", &invented, NOW + 44_000),
        json!({"ok":true,"mat":3,"giay":30})
    );
    game.members[1].x += 50.0;
    assert_eq!(
        game.apply(&state, "p1", "tamma.vanHon", &invented, NOW + 44_000),
        json!({"ok":true,"mat":4,"giay":5})
    );
}

#[test]
fn tam_ma_sealing_reveals_only_when_enabled_and_final_result_lists_roles() {
    for reveal in [false, true] {
        let (_, mut game, _) = playing();
        game.reveal_sealed = reveal;
        game.members[1].secondary = Some("ho_phap");
        game.begin_meeting(1, "chuong", -1, NOW + 20_000);
        let h = game.meeting.as_mut().unwrap();
        h.phase = "phieu";
        for id in ["p0", "p1", "p2", "p3", "p4"] {
            h.votes.insert(id.into(), 1);
        }
        game.tally(NOW + 80_000);
        let view = game.view("p2", NOW + 80_000);
        assert_eq!(
            view["hop"]["ketQua"].get("vai").and_then(Value::as_str),
            if reveal { Some("de_tu") } else { None }
        );
        assert!(view["hop"]["ds"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p.get("vai").is_none() && p.get("phu").is_none()));
        game.finish("de_tu", "test", NOW + 90_000);
        assert_eq!(game.result.as_ref().unwrap()["ds"][1]["phu"], "ho_phap");
    }
}

#[test]
fn tam_ma_tasks_enforce_assignment_position_duration_interrupt_and_duplicate() {
    let (state, mut game, _) = playing();
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.lam",
            &json!({"viec":"fake","pha":"mo"}),
            NOW
        )["ma"],
        "khong_viec"
    );
    let task = "thap_dang";
    let args = |phase: &str| json!({"viec":task,"pha":phase});
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("mo"), NOW)["ma"],
        "xa"
    );
    let point = map_point(&state, "hon_dang").unwrap();
    game.members[1].x = point.0;
    game.members[1].y = point.1;
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("xong"), NOW + 5000)["ma"],
        "chua_xong"
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("mo"), NOW + 5000)["ok"],
        true
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("xong"), NOW + 5100)["ma"],
        "chua_xong"
    );
    game.members[1].x += 41.0;
    game.advance(&state, NOW + 5200);
    game.members[1].x -= 41.0;
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("xong"), NOW + 6500)["ma"],
        "chua_xong"
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("mo"), NOW + 6500)["ok"],
        true
    );
    game.members[1].alive = false;
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("xong"), NOW + 8000)["ok"],
        true
    );
    let progress = game.progress();
    assert!(progress > 0);
    assert_eq!(
        game.apply(&state, "p1", "tamma.lam", &args("xong"), NOW + 9500)["ma"],
        "da_xong"
    );
    assert_eq!(game.progress(), progress);
    for p in game.members.iter_mut().filter(|p| !p.ma) {
        for task in &mut p.tasks {
            task.done = true;
        }
    }
    game.check_win(NOW + 10_000);
    assert_eq!(game.result.as_ref().unwrap()["thang"], "de_tu");
}

#[test]
fn tam_ma_linh_phu_requires_personal_tasks_and_one_valid_private_choice() {
    let (state, mut game, _) = playing();
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            NOW
        )["ma"],
        "chua_xong"
    );
    let at = complete_personal_tasks(&state, &mut game, 1, NOW + 1000);
    assert_eq!(game.phase, "dem");
    assert_eq!(game.view("p1", at)["toi"]["linhPhu"], "chon");
    assert!(game.view("p2", at)["toi"]["linhPhu"].is_null());
    for invalid in [json!({}), json!({"loai":"fake"}), json!({"loai":1})] {
        assert_eq!(
            game.apply(&state, "p1", "tamma.linhPhu", &invalid, at)["ma"],
            "khong_phu"
        );
        assert_eq!(game.members[1].talisman, Some("chon"));
    }
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            at
        )["ok"],
        true
    );
    let own = game.view("p1", at)["toi"].clone();
    assert_eq!(own["linhPhu"], "ho_than");
    assert_eq!(own["khienThan"], true);
    assert_eq!(own["chieuAnhCon"], 0);
    assert_eq!(game.settings()["nangCao"], false);
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"chieu_anh"}),
            at + 1
        )["ma"],
        "da_chon"
    );
    assert_eq!(game.view("p1", at + 1)["toi"], own);
    let other = game.view("p2", at);
    assert_eq!(other["toi"]["khienThan"], false);
    assert!(other["cho"]
        .as_array()
        .unwrap()
        .iter()
        .all(|p| p.get("linhPhu").is_none()));
}

#[test]
fn tam_ma_linh_phu_excludes_ma_ghosts_and_finished_matches() {
    let (state, mut game, _) = playing();
    complete_personal_tasks(&state, &mut game, 0, NOW + 1000);
    assert!(game.members[0].talisman.is_none());
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            NOW + 10_000
        )["ma"],
        "khong_phai_de_tu"
    );
    game.members[1].alive = false;
    complete_personal_tasks(&state, &mut game, 1, NOW + 10_000);
    assert!(game.members[1].talisman.is_none());
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            NOW + 20_000
        )["ma"],
        "da_chet"
    );
    complete_personal_tasks(&state, &mut game, 2, NOW + 20_000);
    game.members[2].in_room = false;
    assert_eq!(
        game.apply(
            &state,
            "p2",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            NOW + 30_000
        )["ma"],
        "khong_trong"
    );
    assert_eq!(game.members[2].talisman, Some("chon"));
    game.members[2].in_room = true;
    game.begin_meeting(2, "chuong", -1, NOW + 30_000);
    assert_eq!(
        game.apply(
            &state,
            "p2",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            NOW + 30_001
        )["ma"],
        "sai_luc"
    );
    assert_eq!(game.members[2].talisman, Some("chon"));

    let (state, mut game, _) = playing();
    for p in game.members.iter_mut().filter(|p| !p.ma && p.id != "p1") {
        for task in &mut p.tasks {
            task.done = true;
        }
    }
    let at = complete_personal_tasks(&state, &mut game, 1, NOW + 1000);
    assert_eq!(game.phase, "xong");
    assert!(game.members[1].talisman.is_none());
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            at
        )["ma"],
        "sai_luc"
    );
}

#[test]
fn tam_ma_ho_than_absorbs_one_hit_after_guardian_and_preserves_kill_cooldown() {
    let (state, mut game, mut receivers) = playing();
    let at = complete_personal_tasks(&state, &mut game, 1, NOW + 1000);
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            at
        )["ok"],
        true
    );
    game.members[1].x = game.members[0].x;
    game.members[1].y = game.members[0].y;
    game.members[2].secondary = Some("ho_phap");
    assert_eq!(
        game.apply(
            &state,
            "p2",
            "tamma.hoPhap",
            &json!({"id":"p1"}),
            NOW + 19_000
        )["ok"],
        true
    );
    game.members[0].x += 57.0;
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW + 20_000)["ma"],
        "xa"
    );
    assert!(game.members[1].guardian_shield && game.members[1].talisman_shield);
    game.members[0].x -= 57.0;
    for rx in &mut receivers {
        packets(rx);
    }
    for (at, personal_shield) in [(NOW + 20_000, true), (NOW + 45_000, false)] {
        assert_eq!(
            game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), at)["duocChe"],
            true
        );
        assert!(game.members[1].alive);
        assert!(!game.members[1].guardian_shield);
        assert_eq!(game.members[1].talisman_shield, personal_shield);
        assert_eq!(game.members[0].kill_at, at + 25_000);
        assert!(game.corpses.is_empty());
        assert_eq!(
            game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), at + 1)["ma"],
            "dang_hoi"
        );
    }
    for rx in &mut receivers {
        let events = packets(rx);
        assert_eq!(events.iter().filter(|p| p["k"] == "doi").count(), 2);
        assert!(events.iter().all(|p| p["k"] != "chet" && p["k"] != "xac"));
    }
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW + 70_000)["ok"],
        true
    );
    assert!(!game.members[1].alive);
    assert_eq!(game.members[1].talisman, Some("ho_than"));
}

#[test]
fn tam_ma_chieu_anh_validates_target_and_consumes_only_an_accepted_inspection() {
    let (state, mut game, mut receivers) = playing();
    let at = complete_personal_tasks(&state, &mut game, 1, NOW + 1000);
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"chieu_anh"}),
            at
        )["ok"],
        true
    );
    game.members[1].x = game.members[0].x;
    game.members[1].y = game.members[0].y;
    for target in ["p1", "missing"] {
        assert_eq!(
            game.apply(&state, "p1", "tamma.chieuAnh", &json!({"id":target}), at)["ma"],
            "khong_muc_tieu"
        );
    }
    game.members[2].alive = false;
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuAnh", &json!({"id":"p2"}), at)["ma"],
        "khong_muc_tieu"
    );
    game.members[2].alive = true;
    game.members[2].left = true;
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuAnh", &json!({"id":"p2"}), at)["ma"],
        "khong_muc_tieu"
    );
    game.members[2].left = false;
    game.members[2].in_room = false;
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuAnh", &json!({"id":"p2"}), at)["ma"],
        "khong_muc_tieu"
    );
    game.members[2].in_room = true;
    game.members[2].x += INSPECT_RANGE + 1.0;
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuAnh", &json!({"id":"p2"}), at)["ma"],
        "xa"
    );
    game.members[2].x -= INSPECT_RANGE + 1.0;
    assert_eq!(game.members[1].inspect_charges, 1);
    game.members[1].alive = false;
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuAnh", &json!({"id":"p2"}), at)["ma"],
        "da_chet"
    );
    assert_eq!(game.view("p1", at)["toi"]["chieuAnhCon"], 0);
    game.members[1].alive = true;
    for rx in &mut receivers {
        packets(rx);
    }
    // A kill/vent cooldown is not proof of an accepted Ma Ấn action.
    game.members[0].vent_at = at + 20_000;
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.chieuAnh",
            &json!({"id":"p0","co":true}),
            at
        ),
        json!({"ok":true,"mat":0,"co":false})
    );
    assert_eq!(game.members[1].inspect_charges, 0);
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuAnh", &json!({"id":"p0"}), at + 1)["ma"],
        "khong_phu"
    );
    for rx in &mut receivers {
        let events = packets(rx);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["k"], "chieu");
        assert!(events[0].get("co").is_none() && events[0].get("mat").is_none());
    }
    assert_eq!(game.view("p2", at)["toi"]["chieuAnhCon"], 0);
    assert!(game.view("p0", at)["toi"].get("last_vent").is_none());
}

#[test]
fn tam_ma_chieu_anh_uses_successful_server_vent_history_and_exact_lookback() {
    for (after, expected) in [(0, true), (30_000, true), (30_001, false)] {
        let (state, mut game, _) = playing();
        let at = complete_personal_tasks(&state, &mut game, 1, NOW + 1000);
        assert_eq!(
            game.apply(
                &state,
                "p1",
                "tamma.linhPhu",
                &json!({"loai":"chieu_anh"}),
                at
            )["ok"],
            true
        );
        assert_eq!(
            game.apply(&state, "p0", "tamma.don", &json!({}), NOW + 20_000)["ma"],
            "xa"
        );
        assert!(game.members[0].last_vent.is_none());
        let marks = map_def(&state, MAP).unwrap()["tm"]["maAn"]
            .as_array()
            .unwrap();
        game.members[0].x = marks[0]["x"].as_f64().unwrap();
        game.members[0].y = marks[0]["y"].as_f64().unwrap();
        let vented = game.apply(&state, "p0", "tamma.don", &json!({}), NOW + 20_000);
        assert_eq!(vented["ok"], true);
        assert_eq!(game.members[0].last_vent, Some(NOW + 20_000));
        game.members[0].x = vented["_tamMaPosition"]["x"].as_f64().unwrap();
        game.members[0].y = vented["_tamMaPosition"]["y"].as_f64().unwrap();
        game.members[1].x = game.members[0].x + INSPECT_RANGE;
        game.members[1].y = game.members[0].y;
        assert_eq!(
            game.apply(
                &state,
                "p1",
                "tamma.chieuAnh",
                &json!({"id":"p0"}),
                NOW + 20_000 + after
            ),
            json!({"ok":true,"mat":0,"co":expected})
        );
        assert_eq!(game.members[1].inspect_charges, 0);
    }
}

#[test]
fn tam_ma_talismans_survive_meetings_but_reset_with_vent_history_between_matches() {
    let (state, mut game, _) = playing();
    let at = complete_personal_tasks(&state, &mut game, 1, NOW + 1000);
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.linhPhu",
            &json!({"loai":"ho_than"}),
            at
        )["ok"],
        true
    );
    game.members[1].guardian_shield = true;
    game.members[0].last_vent = Some(NOW + 10_000);
    game.begin_meeting(2, "chuong", -1, NOW + 11_000);
    assert!(game.members[1].talisman_shield);
    assert!(!game.members[1].guardian_shield);
    game.finish("de_tu", "test", NOW + 12_000);
    game.advance(&state, NOW + 26_000);
    assert_eq!(game.phase, "cho");
    let clean = |p: &Member| {
        p.talisman.is_none()
            && !p.talisman_shield
            && p.inspect_charges == 0
            && p.last_vent.is_none()
    };
    assert!(game.members.iter().all(clean));
    for p in &mut game.members {
        p.talisman = Some("chieu_anh");
        p.talisman_shield = true;
        p.inspect_charges = 1;
        p.last_vent = Some(NOW);
    }
    assert_eq!(game.start(NOW + 27_000)["ok"], true);
    assert!(game.members.iter().all(clean));
}

#[test]
fn tam_ma_kill_cooldown_range_ally_and_ghost_actions_are_server_authoritative() {
    let (state, mut game, mut receivers) = playing();
    assert_eq!(
        game.apply(&state, "p1", "tamma.phe", &json!({"id":"p2"}), NOW + 13_000)["ma"],
        "khong_phai_ma"
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW + 100)["ma"],
        "dang_hoi"
    );
    game.members[1].x += 57.0;
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW + 13_000)["ma"],
        "xa"
    );
    game.members[1].x -= 57.0;
    for rx in &mut receivers {
        packets(rx);
    }
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW + 13_000)["ok"],
        true
    );
    assert!(!game.members[1].alive);
    assert_eq!(game.corpses.len(), 1);
    assert_eq!(game.members[0].kill_at, NOW + 38_000);
    let victim = packets(&mut receivers[1]);
    assert!(victim.iter().any(|p| p["k"] == "chet"));
    assert_eq!(
        game.apply(&state, "p1", "tamma.bao", &json!({}), NOW + 13_100)["ma"],
        "da_chet"
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p2"}), NOW + 13_100)["ma"],
        "dang_hoi"
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p0"}), NOW + 40_000)["ma"],
        "khong_muc_tieu"
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p2"}), NOW + 40_000)["ok"],
        true
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p3"}), NOW + 66_000)["ok"],
        true
    );
    assert_eq!(game.result.as_ref().unwrap()["thang"], "ma");
}

#[test]
fn tam_ma_meeting_range_vote_phases_private_votes_tie_and_resume() {
    let (state, mut game, _) = playing();
    assert_eq!(
        game.apply(&state, "p1", "tamma.chuong", &json!({}), NOW + 10_000)["ma"],
        "dang_hoi"
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.chuong", &json!({}), NOW + 20_000)["ma"],
        "xa"
    );
    let point = map_point(&state, "chuong").unwrap();
    game.members[1].x = point.0;
    game.members[1].y = point.1;
    assert_eq!(
        game.apply(&state, "p1", "tamma.chuong", &json!({}), NOW + 20_000)["ok"],
        true
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.phieu", &json!({"mat":0}), NOW + 21_000)["ok"],
        false
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p2"}), NOW + 21_000)["ok"],
        false
    );
    game.advance(&state, NOW + 80_000);
    assert_eq!(game.meeting.as_ref().unwrap().phase, "phieu");
    for (id, mat) in [("p0", 1), ("p1", 0), ("p2", 1), ("p3", 0), ("p4", -1)] {
        assert_eq!(
            game.apply(&state, id, "tamma.phieu", &json!({"mat":mat}), NOW + 81_000)["ok"],
            true
        );
    }
    let view = game.view("p4", NOW + 81_000);
    assert_eq!(view["hop"]["phieuCuaToi"], -1);
    assert!(view["hop"]["ketQua"].is_null());
    for p in view["hop"]["ds"].as_array().unwrap() {
        assert!(p.get("phieu").is_none());
    }
    game.advance(&state, NOW + 86_000);
    assert_eq!(
        game.meeting.as_ref().unwrap().result.as_ref().unwrap()["an"],
        -1
    );
    assert!(game.members.iter().all(|p| p.alive));
    assert_eq!(
        game.apply(&state, "p0", "tamma.phieu", &json!({"mat":1}), NOW + 86_100)["ok"],
        false
    );
    game.advance(&state, NOW + 92_000);
    assert_eq!(game.phase, "dem");
    assert_eq!(game.members[0].kill_at, NOW + 104_000);
    assert_eq!(
        game.apply(&state, "p1", "tamma.chuong", &json!({}), NOW + 108_000)["ma"],
        "da_goi"
    );
}

#[test]
fn tam_ma_ghost_voice_never_reaches_living_or_living_meeting_history() {
    let (state, mut game, mut receivers) = playing();
    game.members[1].alive = false;
    for rx in &mut receivers {
        packets(rx);
    }
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.noi",
            &json!({"text":"bí mật của hồn"}),
            NOW + 20_000
        )["ok"],
        true
    );
    assert!(packets(&mut receivers[0]).is_empty());
    assert_eq!(packets(&mut receivers[1])[0]["hon"], true);
    assert_eq!(
        game.apply(
            &state,
            "p2",
            "tamma.noi",
            &json!({"text":"sống"}),
            NOW + 20_000
        )["ok"],
        false
    );
    game.begin_meeting(2, "chuong", -1, NOW + 21_000);
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.noi",
            &json!({"text":"chỉ hồn nghe"}),
            NOW + 22_000
        )["ok"],
        true
    );
    assert_eq!(game.view("p2", NOW + 22_000)["hop"]["noi"], json!([]));
    assert_eq!(
        game.view("p1", NOW + 22_000)["hop"]["noi"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.phieu", &json!({"mat":0}), NOW + 22_000)["ma"],
        "da_chet"
    );
}

#[test]
fn tam_ma_sabotage_requires_real_holders_in_range_and_timeout_finishes_match() {
    let (state, mut game, _) = playing();
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.kiep",
            &json!({"loai":"tran_nhan"}),
            NOW + 21_000
        )["ma"],
        "khong_phai_ma"
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"tran_nhan"}),
            NOW + 21_000
        )["ok"],
        true
    );
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.giu",
            &json!({"bat":true}),
            NOW + 22_000
        )["ma"],
        "xa"
    );
    for (i, key) in [(1, "tran_nhan_tay"), (2, "tran_nhan_dong")] {
        let point = map_point(&state, key).unwrap();
        game.members[i].x = point.0;
        game.members[i].y = point.1;
        assert_eq!(
            game.apply(
                &state,
                &format!("p{i}"),
                "tamma.giu",
                &json!({"bat":true}),
                NOW + 22_000
            )["ok"],
            true
        );
    }
    game.members[2].x += 49.0;
    game.advance(&state, NOW + 23_000);
    assert!(game.sabotage.is_some());
    assert!(game.members[2].hold.is_none());
    game.members[2].x -= 49.0;
    assert_eq!(
        game.apply(
            &state,
            "p2",
            "tamma.giu",
            &json!({"bat":true}),
            NOW + 23_000
        )["ok"],
        true
    );
    game.advance(&state, NOW + 24_000);
    assert!(game.sabotage.is_none());
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"am_vu"}),
            NOW + 25_000
        )["ma"],
        "dang_hoi"
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"tran_nhan"}),
            NOW + 55_000
        )["ok"],
        true
    );
    game.advance(&state, NOW + 100_000);
    assert_eq!(game.result.as_ref().unwrap()["thang"], "ma");
}

#[test]
fn tam_ma_fog_repair_and_vent_pair_validate_proximity_and_cooldown() {
    let (state, mut game, _) = playing();
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"am_vu"}),
            NOW + 21_000
        )["ok"],
        true
    );
    let point = map_point(&state, "den_linh_quang").unwrap();
    game.members[1].x = point.0;
    game.members[1].y = point.1;
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.giu",
            &json!({"bat":true}),
            NOW + 22_000
        )["ok"],
        true
    );
    game.advance(&state, NOW + 24_000);
    assert!(game.sabotage.is_some());
    game.advance(&state, NOW + 25_000);
    assert!(game.sabotage.is_none());
    assert_eq!(
        game.apply(&state, "p0", "tamma.don", &json!({}), NOW + 26_000)["ma"],
        "xa"
    );
    let marks = map_def(&state, MAP).unwrap()["tm"]["maAn"]
        .as_array()
        .unwrap();
    game.members[0].x = marks[0]["x"].as_f64().unwrap();
    game.members[0].y = marks[0]["y"].as_f64().unwrap();
    let target = marks[0]["toi"].as_u64().unwrap() as usize;
    let result = game.apply(&state, "p0", "tamma.don", &json!({}), NOW + 26_000);
    assert_eq!(result["ok"], true);
    assert_eq!(
        result["_tamMaPosition"]["x"].as_f64(),
        marks[target]["x"].as_f64()
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.don", &json!({}), NOW + 26_100)["ma"],
        "dang_hoi"
    );
}

#[test]
fn tam_ma_leave_reassigns_host_parity_and_result_returns_to_clean_lobby() {
    let (state, mut game, _) = playing();
    game.leave("p0", NOW + 20_000);
    assert_eq!(game.host, "p1");
    assert_eq!(game.result.as_ref().unwrap()["thang"], "de_tu");
    game.advance(&state, NOW + 34_000);
    assert_eq!(game.phase, "cho");
    assert_eq!(game.active_count(), 4);
    assert!(game
        .members
        .iter()
        .all(|p| p.tasks.is_empty() && !p.ma && p.alive));
    assert!(game.meeting.is_none() && game.result.is_none() && game.corpses.is_empty());
    let (state, mut game, _) = playing();
    game.advance(&state, NOW + MATCH_MS);
    assert_eq!(game.result.as_ref().unwrap()["thang"], "ma");
}

#[test]
fn tam_ma_matchmaking_starts_only_when_ten_present_after_countdown() {
    let (state, mut game, _) = fixture(10);
    game.random = true;
    game.advance(&state, NOW);
    assert_eq!(game.auto_start, NOW + 10_000);
    game.advance(&state, NOW + 9_000);
    assert_eq!(game.phase, "cho");
    game.members[9].in_room = false;
    game.advance(&state, NOW + 10_000);
    assert_eq!(game.phase, "cho");
    game.members[9].in_room = true;
    game.advance(&state, NOW + 10_100);
    assert_eq!(game.phase, "lo_vai");
    assert_eq!(game.ma_count, 2);
}

fn sect_fixture(
    state: &Arc<AppState>,
    count: usize,
) -> Vec<(
    AccountRecord,
    Arc<RwLock<MapRoom>>,
    mpsc::UnboundedReceiver<String>,
)> {
    let maps = state.world_data["MapData"].as_object().unwrap();
    let (map, npc) = maps
        .values()
        .find_map(|m| {
            m["props"]
                .as_array()?
                .iter()
                .find(|p| p["id"] == "tong_mon_quan_su")
                .map(|p| (m["id"].as_str().unwrap().to_string(), p.clone()))
        })
        .unwrap();
    let mut result = Vec::new();
    let mut roster = Vec::new();
    for i in 0..count {
        let mut account = state.create_or_get_guest(&format!("tamma-{i}"), &Default::default());
        let mut p = test_support::player(state);
        p.id = account.user_id.clone();
        p.user_id = p.id.clone();
        p.name = format!("Tâm{i}");
        p.map_id = map.clone();
        p.x = npc["tx"].as_f64().unwrap() * 32.0 + 16.0;
        p.y = npc["ty"].as_f64().unwrap() * 32.0 + 16.0;
        p.appearance = json!({"name":p.name,"gender":"male","outfit":"nam_luyen_khi_thanh_van"});
        account.has_char = true;
        account.map_id = map.clone();
        account.khu = 1;
        account.x = p.x;
        account.y = p.y;
        account.appearance = p.appearance.clone();
        account.save = p.persisted_save();
        state.accounts.insert(p.id.clone(), account.clone());
        let (tx, rx) = mpsc::unbounded_channel();
        p.tx = tx;
        roster.push(json!({"id":p.id,"ten":p.name,"chuc":if i==0{"tong_chu"}else{"thanh_vien"}}));
        let room = state.get_or_create_room(&map, 1);
        state.online_users.insert(p.id.clone(), (map.clone(), 1));
        room.try_write().unwrap().players.insert(p.id.clone(), p);
        result.push((account, room, rx));
    }
    state.sects.insert(
        "tam-ma-test".into(),
        SectRecord {
            id: "tam-ma-test".into(),
            ten: "Cổ Viện".into(),
            phe: "chinh_dao".into(),
            chu_id: result[0].0.user_id.clone(),
            chu_ten: "Tâm0".into(),
            cap: 1,
            quy: 0,
            thong_bao: String::new(),
            co: json!({}),
            thanh_vien: roster,
            don_xin: Vec::new(),
        },
    );
    state.try_save_accounts().unwrap();
    result
}

fn quest_match_fixture() -> (Arc<AppState>, Game, Arc<RwLock<MapRoom>>, Vec<String>) {
    let (state, mut game, _) = playing();
    let arena = state.get_or_create_room(MAP, game.khu);
    let mut ids = Vec::new();
    for index in 0..game.members.len() {
        let mut account =
            state.create_or_get_guest(&format!("tamma-quest-{index}"), &Default::default());
        let id = account.user_id.clone();
        let mut p = test_support::player(&state);
        p.id = id.clone();
        p.user_id = id.clone();
        p.map_id = MAP.into();
        p.khu = game.khu;
        p.save["stage"] = json!(29);
        p.save["svActivity"] = json!({"kind":"tamma","active":true,"khu":game.khu});
        p.tx = game.members[index].tx.clone();
        account.has_char = true;
        account.map_id = MAP.into();
        account.khu = game.khu;
        account.save = p.persisted_save();
        state.accounts.insert(id.clone(), account);
        state
            .online_users
            .insert(id.clone(), (MAP.into(), game.khu));
        arena.try_write().unwrap().players.insert(id.clone(), p);
        game.members[index].id = id.clone();
        ids.push(id);
    }
    game.host = ids[0].clone();
    state.try_save_accounts().unwrap();
    (state, game, arena, ids)
}

#[tokio::test]
async fn tam_ma_completed_match_durably_credits_stage29_living_ghost_and_both_teams_not_early_leave(
) {
    let (state, mut game, arena, ids) = quest_match_fixture();
    let stones: Vec<_> = ids
        .iter()
        .map(|id| state.accounts.get(id).unwrap().save["stones"].clone())
        .collect();
    game.members[1].alive = false;
    game.leave(&ids[4], NOW + 10_000);
    assert_eq!(game.phase, "dem");
    mark_room(&state, &mut game).await;
    assert!(ids
        .iter()
        .all(|id| state.accounts.get(id).unwrap().save["flags"]["xong_huyen_khong"] != true));
    game.finish("ma", "test completed result", NOW + 11_000);
    mark_room(&state, &mut game).await;
    let room = arena.read().await;
    for (index, id) in ids.iter().enumerate() {
        let expected = index != 4;
        assert_eq!(
            room.players[id].save["flags"]["xong_huyen_khong"] == true,
            expected
        );
        assert_eq!(
            state.accounts.get(id).unwrap().save["flags"]["xong_huyen_khong"] == true,
            expected
        );
        assert_eq!(
            state.accounts.get(id).unwrap().save["stones"],
            stones[index]
        );
        assert!(!game.members[index].completion_pending);
    }
}

#[tokio::test]
async fn tam_ma_completed_quest_credit_rolls_back_and_retries_after_lobby_reset() {
    let (state, mut game, arena, ids) = quest_match_fixture();
    game.finish("de_tu", "test", NOW + 10_000);
    test_support::fail_writes(&state, true);
    mark_room(&state, &mut game).await;
    assert!(game.members.iter().all(|p| p.completion_pending));
    {
        let room = arena.read().await;
        for id in &ids {
            assert_ne!(room.players[id].save["flags"]["xong_huyen_khong"], true);
            assert_ne!(
                state.accounts.get(id).unwrap().save["flags"]["xong_huyen_khong"],
                true
            );
        }
    }
    game.advance(&state, NOW + 24_000);
    assert_eq!(game.phase, "cho");
    assert!(game.members.iter().all(|p| p.completion_pending));
    test_support::fail_writes(&state, false);
    mark_room(&state, &mut game).await;
    assert!(game.members.iter().all(|p| !p.completion_pending));
    assert!(ids
        .iter()
        .all(|id| state.accounts.get(id).unwrap().save["flags"]["xong_huyen_khong"] == true));
    let committed: Vec<_> = ids
        .iter()
        .map(|id| state.accounts.get(id).unwrap().save.clone())
        .collect();
    mark_room(&state, &mut game).await;
    for (id, save) in ids.iter().zip(committed) {
        assert_eq!(state.accounts.get(id).unwrap().save, save);
    }
}

#[tokio::test]
async fn tam_ma_completed_quest_credit_includes_offline_grace_but_excludes_expiry_before_result() {
    let (state, mut game, arena, ids) = quest_match_fixture();
    for index in [1, 4] {
        arena.write().await.players.remove(&ids[index]);
        state.online_users.remove(&ids[index]);
    }
    game.members[4].last_online = NOW - OFFLINE_MS;
    game.deadline = NOW + 10_000;
    {
        let mut reg = state.tam_ma.lock().await;
        for id in &ids {
            reg.membership.insert(id.clone(), "quest-match".into());
        }
        reg.games.insert("quest-match".into(), game);
    }
    test_support::fail_writes(&state, true);
    {
        let mut reg = state.tam_ma.lock().await;
        sweep(&state, &mut reg, NOW + 10_000).await;
        let game = &reg.games["quest-match"];
        assert_eq!(game.phase, "xong");
        assert!(!game.members[1].left && game.members[1].completion_pending);
        assert!(game.members[4].left && !game.members[4].completion_pending);
    }
    assert_ne!(
        state.accounts.get(&ids[1]).unwrap().save["flags"]["xong_huyen_khong"],
        true
    );
    test_support::fail_writes(&state, false);
    {
        let mut reg = state.tam_ma.lock().await;
        let game = reg.games.get_mut("quest-match").unwrap();
        mark_room(&state, game).await;
        assert!(!game.members[1].completion_pending);
    }
    for (index, id) in ids.iter().enumerate() {
        assert_eq!(
            state.accounts.get(id).unwrap().save["flags"]["xong_huyen_khong"] == true,
            index != 4
        );
    }
}

#[tokio::test]
async fn tam_ma_completed_quest_credit_is_preserved_by_automatic_lobby_timeout_return() {
    let (state, mut game, _, ids) = quest_match_fixture();
    game.finish("de_tu", "test", NOW + 10_000);
    test_support::fail_writes(&state, true);
    mark_room(&state, &mut game).await;
    assert!(game.members.iter().all(|p| p.completion_pending));
    game.advance(&state, NOW + 24_000);
    game.until = NOW + 30_000;
    {
        let mut reg = state.tam_ma.lock().await;
        for id in &ids {
            reg.membership.insert(id.clone(), "quest-match".into());
        }
        reg.games.insert("quest-match".into(), game);
    }
    test_support::fail_writes(&state, false);
    {
        let mut reg = state.tam_ma.lock().await;
        sweep(&state, &mut reg, NOW + 31_000).await;
    }
    assert!(state.tam_ma.lock().await.games.is_empty());
    for id in &ids {
        let save = state.accounts.get(id).unwrap().save.clone();
        assert_eq!(save["flags"]["xong_huyen_khong"], true);
        assert_eq!(save["svActivity"]["active"], false);
        assert_eq!(save["svActivity"]["pendingWarp"], return_warp());
    }
}

#[tokio::test]
async fn tam_ma_completed_quest_credit_and_return_commit_together_but_early_return_has_no_credit() {
    for completed in [false, true] {
        let (state, mut game, arena, ids) = quest_match_fixture();
        let id = &ids[0];
        if completed {
            game.finish("ma", "test", NOW + 10_000);
        }
        {
            let mut reg = state.tam_ma.lock().await;
            reg.last_sweep = AppState::now_ms();
            for id in &ids {
                reg.membership.insert(id.clone(), "quest-match".into());
            }
            reg.games.insert("quest-match".into(), game);
        }
        test_support::fail_writes(&state, true);
        let rejected = handle(&state, &arena, id, "tamma.roi", &json!({"rid":1})).await;
        assert_eq!(rejected["ok"], false);
        assert!(rejected.get("_serverWarp").is_none());
        assert_eq!(
            state.accounts.get(id).unwrap().save["svActivity"]["active"],
            true
        );
        assert_ne!(
            state.accounts.get(id).unwrap().save["flags"]["xong_huyen_khong"],
            true
        );
        assert!(state.tam_ma.lock().await.membership.contains_key(id));
        test_support::fail_writes(&state, false);
        let accepted = handle(&state, &arena, id, "tamma.roi", &json!({"rid":2})).await;
        assert_eq!(accepted["ok"], true);
        assert_eq!(accepted["_serverWarp"]["map"], RETURN_MAP);
        let save = state.accounts.get(id).unwrap().save.clone();
        assert_eq!(save["flags"]["xong_huyen_khong"] == true, completed);
        assert_eq!(save["svActivity"]["active"], false);
        assert_eq!(save["svActivity"]["pendingWarp"], return_warp());
        assert!(!state.tam_ma.lock().await.membership.contains_key(id));
        assert_eq!(
            handle(&state, &arena, id, "tamma.roi", &json!({"rid":2})).await,
            accepted
        );
        assert_eq!(state.accounts.get(id).unwrap().save, save);
    }
}

#[tokio::test]
async fn tam_ma_admission_capacity_replay_and_no_orphan_private_map_access() {
    let state = test_support::state();
    let mut people = sect_fixture(&state, 16);
    let host = people[0].0.user_id.clone();
    let first = handle(&state, &people[0].1, &host, "tamma.mo", &json!({"rid":1})).await;
    assert_eq!(first["ok"], true);
    assert_eq!(
        state.accounts.get(&host).unwrap().save["svActivity"]["active"],
        true
    );
    let saved = state.accounts.get(&host).unwrap().save.clone();
    assert!(saved["svActivity"].get("vai").is_none());
    let before = state.tam_ma.lock().await.games.len();
    assert_eq!(
        handle(&state, &people[0].1, &host, "tamma.mo", &json!({"rid":1})).await,
        first
    );
    assert_eq!(state.tam_ma.lock().await.games.len(), before);
    for (account, room, _) in people.iter().skip(1).take(14) {
        assert_eq!(
            handle(
                &state,
                room,
                &account.user_id,
                "tamma.vao",
                &json!({"rid":1})
            )
            .await["ok"],
            true
        );
    }
    let full = handle(
        &state,
        &people[15].1,
        &people[15].0.user_id,
        "tamma.vao",
        &json!({"rid":1}),
    )
    .await;
    assert_eq!(full["ma"], "het_cho");
    assert_ne!(
        state.accounts.get(&people[15].0.user_id).unwrap().save["svActivity"]["active"],
        true
    );
    assert!(packets(&mut people[1].2)
        .iter()
        .any(|p| p["op"] == "sect" && p["act"] == "tamma" && p["k"] == "moi"));
    let lobby = state.tam_ma.lock().await.membership[&host].clone();
    let khu = state.tam_ma.lock().await.games[&lobby].khu;
    assert!(super::super::activity_entry_error(&json!({}), MAP, khu, AppState::now_ms()).is_some());
    let left = handle(&state, &people[0].1, &host, "tamma.roi", &json!({"rid":2})).await;
    assert_eq!(left["ok"], true);
    let replay = handle(&state, &people[0].1, &host, "tamma.mo", &json!({"rid":1})).await;
    assert_eq!(replay["ok"], false);
    assert!(replay.get("_serverWarp").is_none());
    assert_ne!(
        state.accounts.get(&host).unwrap().save["svActivity"]["active"],
        true
    );
}

#[tokio::test]
async fn tam_ma_rejected_admission_and_live_or_orphan_return_never_publish_success() {
    for orphan in [false, true] {
        let state = test_support::state();
        let mut people = sect_fixture(&state, 1);
        let id = people[0].0.user_id.clone();
        let room = people[0].1.clone();
        state.active_sessions.insert(id.clone(), "session-a".into());
        let before = state.accounts.get(&id).unwrap().save.clone();
        test_support::fail_writes(&state, true);
        let rejected = handle(&state, &room, &id, "tamma.mo", &json!({"rid":1})).await;
        assert_eq!(rejected["ok"], false);
        assert!(rejected.get("_serverWarp").is_none());
        assert!(state.tam_ma.lock().await.membership.is_empty());
        assert!(state.tam_ma.lock().await.games.is_empty());
        assert_eq!(state.accounts.get(&id).unwrap().save, before);
        assert_eq!(room.read().await.players[&id].persisted_save(), before);
        assert!(packets(&mut people[0].2).iter().all(|p| p["k"] != "st"));
        test_support::fail_writes(&state, false);
        assert_eq!(
            handle(&state, &room, &id, "tamma.mo", &json!({"rid":2})).await["ok"],
            true
        );
        packets(&mut people[0].2);
        let admitted = state.accounts.get(&id).unwrap().save.clone();
        if orphan {
            let mut reg = state.tam_ma.lock().await;
            reg.membership.clear();
            reg.games.clear();
        }
        test_support::fail_writes(&state, true);
        let rejected = handle(&state, &room, &id, "tamma.roi", &json!({"rid":3})).await;
        assert_eq!(rejected["ok"], false);
        assert!(rejected.get("_serverWarp").is_none());
        assert_eq!(state.accounts.get(&id).unwrap().save, admitted);
        assert_eq!(room.read().await.players[&id].persisted_save(), admitted);
        assert_eq!(
            state.tam_ma.lock().await.membership.contains_key(&id),
            !orphan
        );
        assert!(packets(&mut people[0].2).iter().all(|p| p["k"] != "roi"));
        test_support::fail_writes(&state, false);
        let accepted = handle(&state, &room, &id, "tamma.roi", &json!({"rid":4})).await;
        assert_eq!(accepted["ok"], true);
        assert_eq!(
            state.accounts.get(&id).unwrap().save["svActivity"]["active"],
            false
        );
        assert_eq!(
            state.accounts.get(&id).unwrap().save["svActivity"]["pendingWarp"]["map"],
            RETURN_MAP
        );
        assert!(!state.tam_ma.lock().await.membership.contains_key(&id));
        assert_eq!(
            packets(&mut people[0].2)
                .iter()
                .filter(|p| p["k"] == "roi")
                .count(),
            1
        );
    }
}

#[tokio::test]
async fn tam_ma_request_receipts_bind_session_command_and_payload() {
    let state = test_support::state();
    let people = sect_fixture(&state, 1);
    let id = people[0].0.user_id.clone();
    let room = people[0].1.clone();
    state.active_sessions.insert(id.clone(), "session-a".into());
    assert_eq!(
        handle(&state, &room, &id, "tamma.mo", &json!({})).await["ok"],
        false
    );
    assert_eq!(
        handle(&state, &room, &id, "tamma.mo", &json!({"rid":1})).await["ok"],
        true
    );
    let conflict = handle(&state, &room, &id, "tamma.tim", &json!({"rid":1})).await;
    assert_eq!(conflict["ma"], "request");
    let configured = handle(
        &state,
        &room,
        &id,
        "tamma.caiDat",
        &json!({"rid":5,"banGiay":45}),
    )
    .await;
    assert_eq!(configured["ok"], true);
    assert_eq!(
        handle(
            &state,
            &room,
            &id,
            "tamma.caiDat",
            &json!({"rid":5,"banGiay":45})
        )
        .await,
        configured
    );
    assert_eq!(
        handle(
            &state,
            &room,
            &id,
            "tamma.caiDat",
            &json!({"rid":5,"banGiay":90})
        )
        .await["ma"],
        "request"
    );
    assert_eq!(
        handle(
            &state,
            &room,
            &id,
            "tamma.caiDat",
            &json!({"rid":4,"banGiay":90})
        )
        .await["ma"],
        "request"
    );
    state.active_sessions.insert(id.clone(), "session-b".into());
    assert_eq!(
        handle(
            &state,
            &room,
            &id,
            "tamma.caiDat",
            &json!({"rid":1,"banGiay":90})
        )
        .await["ok"],
        true
    );
    let reg = state.tam_ma.lock().await;
    assert_eq!(reg.games[&reg.membership[&id]].discussion_sec, 90);
    assert_eq!(reg.games.len(), 1);
}

#[tokio::test]
async fn tam_ma_expired_runtime_receipts_cannot_reopen_or_leave_a_later_match() {
    let state = test_support::state();
    let mut people = sect_fixture(&state, 2);
    let id = people[0].0.user_id.clone();
    let other = people[1].0.user_id.clone();
    let room = people[0].1.clone();
    state.active_sessions.insert(id.clone(), "session-a".into());
    assert_eq!(
        handle(&state, &room, &id, "tamma.mo", &json!({"rid":1})).await["ok"],
        true
    );
    assert_eq!(
        handle(&state, &room, &other, "tamma.vao", &json!({"rid":1})).await["ok"],
        true
    );
    {
        let mut room = room.write().await;
        state
            .transact_player_state(room.players.get_mut(&id).unwrap(), |p| {
                super::super::ack_activity_warp(p);
                (json!({"ok":true}), true)
            })
            .unwrap();
    }
    let replay = handle(&state, &room, &id, "tamma.mo", &json!({"rid":1})).await;
    assert_eq!(replay["ok"], true);
    assert!(replay.get("_serverWarp").is_none());
    assert_eq!(
        handle(&state, &room, &id, "tamma.roi", &json!({"rid":2})).await["ok"],
        true
    );
    assert_eq!(
        handle(&state, &room, &id, "tamma.mo", &json!({"rid":3})).await["ok"],
        true
    );
    let replay = handle(&state, &room, &id, "tamma.roi", &json!({"rid":2})).await;
    assert_eq!(replay["ma"], "request");
    assert!(replay.get("_serverWarp").is_none());
    assert!(state.tam_ma.lock().await.membership.contains_key(&id));
    assert_eq!(
        handle(&state, &room, &id, "tamma.roi", &json!({"rid":4})).await["ok"],
        true
    );
    {
        let mut reg = state.tam_ma.lock().await;
        reg.receipts.clear();
        reg.latest.clear();
    }
    let replay = handle(&state, &room, &id, "tamma.mo", &json!({"rid":1})).await;
    assert_eq!(replay["ma"], "request");
    assert!(replay.get("_serverWarp").is_none());
    assert!(!state.tam_ma.lock().await.membership.contains_key(&id));
    assert_eq!(
        state.accounts.get(&id).unwrap().save["svActivity"]["active"],
        false
    );
    assert_eq!(
        handle(&state, &room, &id, "tamma.mo", &json!({"rid":5})).await["ok"],
        true
    );
    let before = state.accounts.get(&id).unwrap().save.clone();
    packets(&mut people[0].2);
    {
        let mut reg = state.tam_ma.lock().await;
        reg.receipts.clear();
        reg.latest.clear();
    }
    let replay = handle(&state, &room, &id, "tamma.roi", &json!({"rid":4})).await;
    assert_eq!(replay["ma"], "request");
    assert!(replay.get("_serverWarp").is_none());
    assert!(state.tam_ma.lock().await.membership.contains_key(&id));
    assert_eq!(state.accounts.get(&id).unwrap().save, before);
    assert!(packets(&mut people[0].2).iter().all(|p| p["k"] != "roi"));
}

#[tokio::test]
async fn tam_ma_disconnect_grace_reconnect_and_restart_recovery_do_not_grant_rewards() {
    let state = test_support::state();
    let mut people = sect_fixture(&state, 1);
    let id = people[0].0.user_id.clone();
    let room = people[0].1.clone();
    assert_eq!(
        handle(&state, &room, &id, "tamma.mo", &json!({"rid":1})).await["ok"],
        true
    );
    let before = state.accounts.get(&id).unwrap().save["stones"].clone();
    let key = state.tam_ma.lock().await.membership[&id].clone();
    state.online_users.remove(&id);
    {
        let mut reg = state.tam_ma.lock().await;
        let at = AppState::now_ms();
        reg.last_sweep = 0;
        reg.games.get_mut(&key).unwrap().last_tick = 0;
        sweep(&state, &mut reg, at + 30_000).await;
        assert!(reg.membership.contains_key(&id));
    }
    let p = room.write().await.players.remove(&id).unwrap();
    let khu = p.save["svActivity"]["khu"].as_u64().unwrap() as u32;
    let target = state.get_or_create_room(MAP, khu);
    let (tx, rx) = mpsc::unbounded_channel();
    people[0].2 = rx;
    let mut p = p;
    p.map_id = MAP.into();
    p.khu = khu;
    p.tx = tx;
    target.write().await.players.insert(id.clone(), p);
    state.online_users.insert(id.clone(), (MAP.into(), khu));
    {
        let mut reg = state.tam_ma.lock().await;
        refresh(&state, reg.games.get_mut(&key).unwrap(), AppState::now_ms()).await;
    }
    assert!(packets(&mut people[0].2).iter().any(|p| p["k"] == "st"));
    state.tam_ma.lock().await.games.clear();
    state.tam_ma.lock().await.membership.clear();
    tick(&state, &id).await;
    let save = state.accounts.get(&id).unwrap().save.clone();
    assert_eq!(save["svActivity"]["active"], false);
    assert_eq!(save["svActivity"]["pendingWarp"]["map"], RETURN_MAP);
    assert_eq!(save["stones"], before);
    assert!(packets(&mut people[0].2).iter().all(|p| p["k"] != "ket"));
}

#[tokio::test]
async fn ordinary_world_tam_ma_heartbeat_skips_the_global_registry_lock() {
    let state = test_support::state();
    let id = "ordinary-world-player";
    state.online_users.insert(id.into(), ("tan_vien".into(), 1));

    // The world hook is invoked for every authenticated session. An unrelated
    // map must not wait behind an activity registry operation.
    let _registry = state.tam_ma.lock().await;
    tokio::time::timeout(std::time::Duration::from_millis(100), tick(&state, id))
        .await
        .expect("ordinary-world heartbeat must bypass the Tâm Ma registry");
}

async fn wire_where(client: &mut Client, mut predicate: impl FnMut(&Value) -> bool) -> Value {
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while let Some(message) = client.next().await {
            if let Message::Text(raw) = message.unwrap() {
                let v: Value = serde_json::from_str(&raw).unwrap();
                if predicate(&v) {
                    return v;
                }
            }
        }
        panic!("socket closed before expected Tâm Ma packet")
    })
    .await
    .expect("Tâm Ma websocket timed out")
}

#[tokio::test]
async fn tam_ma_world_roster_hides_only_dead_or_departed_members() {
    let state = test_support::state();
    let arena = state.get_or_create_room(MAP, 2_100_000);
    let mut room = arena.write().await;
    let mut living = test_support::player(&state);
    living.id = "living".into();
    let mut dead = living.clone();
    dead.id = "dead".into();
    let mut departed = living.clone();
    departed.id = "departed".into();
    // Before a game has published its roster, ordinary arrivals stay visible.
    assert!(visible_in_world(&room, &living));
    room.social_runtime.insert(
        "tamma".into(),
        json!({"phase":"dem","dead":["dead","departed"]}),
    );
    assert!(visible_in_world(&room, &living));
    assert!(!visible_in_world(&room, &dead));
    assert!(!visible_in_world(&room, &departed));
    room.social_runtime
        .insert("tamma".into(), json!({"phase":"cho","dead":[]}));
    assert!(visible_in_world(&room, &living));
    assert!(visible_in_world(&room, &dead));
    // The activity's transient metadata never hides ordinary-world players.
    room.map_id = RETURN_MAP.into();
    room.social_runtime.insert(
        "tamma".into(),
        json!({"phase":"dem","dead":["living","dead","departed"]}),
    );
    assert!(visible_in_world(&room, &living));
    assert!(visible_in_world(&room, &dead));
    assert!(visible_in_world(&room, &departed));
}

#[tokio::test]
async fn tam_ma_real_websocket_lobby_roles_kill_report_snapshot_and_return() {
    let state = test_support::state();
    let people = sect_fixture(&state, 5);
    // Real hello creates these online players, not the setup helper's channels.
    for (account, room, _) in &people {
        room.write().await.players.remove(&account.user_id);
        state.online_users.remove(&account.user_id);
    }
    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let mut clients = Vec::new();
    for (account, _, _) in &people {
        let (mut client, _) = connect_async(format!("ws://{address}/")).await.unwrap();
        client
            .send(Message::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        wire_where(&mut client, |p| p["op"] == "status").await;
        clients.push(client);
    }
    for (i, client) in clients.iter_mut().enumerate() {
        client
            .send(Message::Text(
                json!({"op":"cmd","cmd":if i==0{"tamma.mo"}else{"tamma.vao"},"rid":1}).to_string(),
            ))
            .await
            .unwrap();
        let ack = wire_where(client, |p| p["op"] == "ack" && p["rid"] == 1).await;
        assert_eq!(ack["ok"], true, "admission {i}: {ack}");
        assert_eq!(state.online_users.get(&people[i].0.user_id).unwrap().0, MAP);
    }
    let (map, khu) = state
        .online_users
        .get(&people[0].0.user_id)
        .unwrap()
        .value()
        .clone();
    let arena = state
        .rooms
        .get(&format!("{map}:{khu}"))
        .unwrap()
        .value()
        .clone();
    let before = arena.read().await.players[&people[0].0.user_id].clone();
    for op in [
        "attack",
        "skill",
        "dosat",
        "duel",
        "party",
        "formation",
        "daihoi",
    ] {
        clients[0]
            .send(Message::Text(
                json!({"op":op,"act":"invite",
            "id":people[1].0.user_id,"targetId":people[1].0.user_id,
            "s":"loi_chuong"})
                .to_string(),
            ))
            .await
            .unwrap();
        let denied = wire_where(&mut clients[0], |p| p["op"] == "err").await;
        assert_eq!(denied["code"], "activity", "{op}: {denied}");
    }
    {
        let room = arena.read().await;
        let after = &room.players[&people[0].0.user_id];
        assert_eq!(
            (after.hp, after.mp, after.sp),
            (before.hp, before.mp, before.sp)
        );
        assert_eq!(after.save["stones"], before.save["stones"]);
        assert_eq!(after.party_id, None);
        assert_eq!(after.duel_target_id, None);
        assert!(!after.do_sat);
        assert!(room.duel_invites.is_empty());
    }
    clients[0]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.khai","rid":2}).to_string(),
        ))
        .await
        .unwrap();
    let mut roles = Vec::new();
    for client in &mut clients {
        let role = wire_where(client, |p| {
            p["op"] == "sect" && p["act"] == "tamma" && p["k"] == "vai"
        })
        .await;
        assert!(role.get("viec").is_none());
        roles.push(role);
    }
    assert_eq!(roles.iter().filter(|p| p["vai"] == "ma").count(), 1);
    let killer = roles.iter().position(|p| p["vai"] == "ma").unwrap();
    let victim = (0..5).find(|i| *i != killer).unwrap();
    let reporter = (0..5).find(|i| *i != killer && *i != victim).unwrap();
    {
        let mut reg = state.tam_ma.lock().await;
        let game = reg.games.values_mut().next().unwrap();
        game.phase = "dem";
        game.members.iter_mut().for_each(|p| p.kill_at = 0);
    }
    clients[killer]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.phe","rid":3,"id":people[victim].0.user_id}).to_string(),
        ))
        .await
        .unwrap();
    let killed = wire_where(&mut clients[victim], |p| {
        p["op"] == "sect" && p["act"] == "tamma" && p["k"] == "chet"
    })
    .await;
    assert_eq!(killed["boi"], "tam_ma");
    // The victim event is queued during game.apply; the killer ACK is sent
    // only after handle_inner has published the room's dead-member roster.
    let kill_ack = wire_where(&mut clients[killer], |p| p["op"] == "ack" && p["rid"] == 3).await;
    assert_eq!(
        kill_ack["ok"], true,
        "kill must finish before resync: {kill_ack}"
    );
    // Drain snapshots queued by earlier room admission before requesting a
    // new snapshot. WebSocket ordering makes this pong a definitive barrier.
    clients[reporter]
        .send(Message::Text(json!({"op":"ping","t":77003}).to_string()))
        .await
        .unwrap();
    wire_where(&mut clients[reporter], |p| {
        p["op"] == "pong" && p["t"] == 77003
    })
    .await;
    clients[reporter]
        .send(Message::Text(json!({"op":"resync"}).to_string()))
        .await
        .unwrap();
    let snapshot = wire_where(&mut clients[reporter], |p| p["op"] == "snap2").await;
    assert_eq!(snapshot["full"], true);
    assert_eq!(snapshot["pf"].as_array().unwrap().len(), 4);
    assert!(snapshot["pf"]
        .as_array()
        .unwrap()
        .iter()
        .all(|p| p["id"] != people[victim].0.user_id));
    for (index, person) in people.iter().enumerate() {
        if index != victim {
            assert!(snapshot["pf"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"] == person.0.user_id));
        }
    }
    clients[reporter]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.bao","rid":4}).to_string(),
        ))
        .await
        .unwrap();
    let meeting = wire_where(&mut clients[reporter], |p| {
        p["op"] == "sect" && p["act"] == "tamma" && p["k"] == "st" && p["gd"] == "hop"
    })
    .await;
    assert_eq!(meeting["hop"]["loai"], "bao");
    assert_eq!(meeting["hop"]["pha"], "ban");
    clients[victim]
        .send(Message::Text(
            json!({"op":"chat","text":"Du Hồn giữ bí mật"}).to_string(),
        ))
        .await
        .unwrap();
    let voice = wire_where(&mut clients[victim], |p| {
        p["k"] == "noi" && p["hon"] == true
    })
    .await;
    assert_eq!(voice["text"], "Du Hồn giữ bí mật");
    let account = state.accounts.get(&people[victim].0.user_id).unwrap();
    assert_eq!(account.save["stones"], people[victim].0.save["stones"]);
    assert!(account.save["svActivity"].get("vai").is_none());
    drop(account);
    clients[victim]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.roi","rid":5}).to_string(),
        ))
        .await
        .unwrap();
    let returned = wire_where(&mut clients[victim], |p| p["op"] == "ack" && p["rid"] == 5).await;
    assert_eq!(returned["ok"], true);
    assert_eq!(
        state.online_users.get(&people[victim].0.user_id).unwrap().0,
        RETURN_MAP
    );
    for mut client in clients {
        let _ = client.close(None).await;
    }
    server.abort();
}

#[tokio::test]
async fn tam_ma_real_websocket_ferry_rejects_aboard_movement_and_restores_after_disembark() {
    let state = test_support::state();
    let people = sect_fixture(&state, 5);
    for (account, room, _) in &people {
        room.write().await.players.remove(&account.user_id);
        state.online_users.remove(&account.user_id);
    }
    let app = axum::Router::new()
        .route("/", axum::routing::get(crate::root_or_ws_handler))
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let mut clients = Vec::new();
    for (account, _, _) in &people {
        let (mut client, _) = connect_async(format!("ws://{address}/")).await.unwrap();
        client
            .send(Message::Text(
                json!({"op":"hello","token":account.token}).to_string(),
            ))
            .await
            .unwrap();
        wire_where(&mut client, |p| p["op"] == "status").await;
        clients.push(client);
    }
    for (index, client) in clients.iter_mut().enumerate() {
        client
            .send(Message::Text(
                json!({"op":"cmd","cmd":if index==0 {"tamma.mo"}else{"tamma.vao"},"rid":1})
                    .to_string(),
            ))
            .await
            .unwrap();
        assert_eq!(
            wire_where(client, |p| p["op"] == "ack" && p["rid"] == 1).await["ok"],
            true
        );
    }
    clients[0]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.caiDat","nangCao":true,"rid":2}).to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(
        wire_where(&mut clients[0], |p| p["op"] == "ack" && p["rid"] == 2).await["ok"],
        true
    );
    clients[0]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.khai","rid":3}).to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(
        wire_where(&mut clients[0], |p| p["op"] == "ack" && p["rid"] == 3).await["ok"],
        true
    );
    let id = &people[0].0.user_id;
    let (map, khu) = state.online_users.get(id).unwrap().value().clone();
    let arena = state
        .rooms
        .get(&format!("{map}:{khu}"))
        .unwrap()
        .value()
        .clone();
    let dock = map_def(&state, MAP).unwrap()["tm"]["do"]["benA"].clone();
    {
        let mut reg = state.tam_ma.lock().await;
        let game = reg.games.values_mut().next().unwrap();
        game.phase = "dem";
        game.ferry = Some(advanced::Ferry::new(AppState::now_ms()));
        let mut room = arena.write().await;
        for p in room.players.values_mut() {
            p.x = dock["x"].as_f64().unwrap();
            p.y = dock["y"].as_f64().unwrap();
        }
    }
    clients[0]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.thuyen","rid":4,"x":9999,"y":9999}).to_string(),
        ))
        .await
        .unwrap();
    let boarded = wire_where(&mut clients[0], |p| p["op"] == "ack" && p["rid"] == 4).await;
    assert_eq!(boarded["ok"], true);
    assert_eq!(boarded["len"], true);
    assert!(transport_locked(&*arena.read().await, id));
    clients[0]
        .send(Message::Text(
            json!({"op":"move","x":9999,"y":9999,"state":"run"}).to_string(),
        ))
        .await
        .unwrap();
    let corrected = wire_where(&mut clients[0], |p| p["op"] == "you" && p["fix"] == true).await;
    assert_ne!(corrected["x"], 9999);
    assert_ne!(corrected["y"], 9999);
    assert!(arena.read().await.players[id].x < 2500.0);
    clients[0]
        .send(Message::Text(
            json!({"op":"cmd","cmd":"tamma.thuyen","rid":5}).to_string(),
        ))
        .await
        .unwrap();
    let landed = wire_where(&mut clients[0], |p| p["op"] == "ack" && p["rid"] == 5).await;
    assert_eq!(landed["ok"], true);
    assert_eq!(landed["len"], false);
    assert!(!transport_locked(&*arena.read().await, id));
    let (x, y) = {
        let room = arena.read().await;
        (room.players[id].x, room.players[id].y)
    };
    assert_eq!(
        (x, y),
        (dock["x"].as_f64().unwrap(), dock["y"].as_f64().unwrap())
    );
    tokio::time::sleep(std::time::Duration::from_millis(30)).await;
    clients[0]
        .send(Message::Text(
            json!({"op":"move","x":x+1.0,"y":y,"state":"walk"}).to_string(),
        ))
        .await
        .unwrap();
    clients[0]
        .send(Message::Text(json!({"op":"ping","t":90315}).to_string()))
        .await
        .unwrap();
    wire_where(&mut clients[0], |p| p["op"] == "pong" && p["t"] == 90315).await;
    assert_eq!(
        arena.read().await.players[id].x,
        x + 1.0,
        "ordinary one-pixel land movement resumes after disembarkation"
    );
    for mut client in clients {
        let _ = client.close(None).await;
    }
    server.abort();
}
