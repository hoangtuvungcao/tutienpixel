use super::*;

#[test]
fn tam_ma_advanced_neutral_assignment_is_private_and_only_sealing_grants_solo_win() {
    for count in [5, 9, 15] {
        let (_, mut game, _) = fixture(count);
        game.advanced = true;
        game.secondary_mode = "luon".into();
        game.start(NOW);
        let neutral = game.members.iter().position(|p| p.berserk).unwrap();
        assert_eq!(game.members.iter().filter(|p| p.berserk).count(), 1);
        assert!(!game.members[neutral].ma);
        assert_eq!(game.members[neutral].secondary, None);
        assert_eq!(game.own(&game.members[neutral])["vai"], "tau_hoa");
        let observer = (neutral + 1) % count;
        let view = game.view(&game.members[observer].id, NOW);
        assert!(view["cho"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p.get("vai").is_none()));
        for p in &mut game.members {
            for t in &mut p.tasks {
                t.done = !p.berserk;
            }
        }
        assert_eq!(
            game.progress(),
            100,
            "neutral fake tasks never hold student progress hostage"
        );
        game.phase = "dem";
        game.begin_meeting(observer, "chuong", -1, NOW + 5_000);
        let mask = game.members[neutral].mask as i64;
        let h = game.meeting.as_mut().unwrap();
        for p in &game.members {
            h.votes.insert(p.id.clone(), mask);
        }
        game.tally(NOW + 100_000);
        assert_eq!(game.result.as_ref().unwrap()["thang"], "tau_hoa");
    }
    let (state, mut game, _) = playing();
    game.advanced = true;
    game.members[1].berserk = true;
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW + 20_000)["ok"],
        true
    );
    assert!(
        game.result.is_none(),
        "being killed cannot satisfy the neutral sealing condition"
    );
}

#[test]
fn tam_ma_incense_proves_only_an_assigned_verified_task_and_water_requires_three_places() {
    let (state, mut game, mut receivers) = fixture(5);
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"huong":true,"khuyen":"yes"}),
            NOW
        )["ok"],
        false
    );
    assert!(!game.incense);
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"nangCao":true,"huong":true,"khuyen":true}),
            NOW
        )["ok"],
        true
    );
    game.start(NOW);
    game.phase = "dem";
    for p in &game.members {
        assert_eq!(
            p.tasks.iter().any(|t| t.id == "thap_huong"),
            !p.ma && !p.berserk
        );
        assert_eq!(p.tasks.len(), 5);
    }
    let index = game
        .members
        .iter()
        .position(|p| !p.ma && !p.berserk)
        .unwrap();
    let id = game.members[index].id.clone();
    let point = map_point(&state, "thap_huong").unwrap();
    game.members[index].x = point.0;
    game.members[index].y = point.1;
    assert_eq!(
        game.apply(
            &state,
            &id,
            "tamma.lam",
            &json!({"viec":"thap_huong","pha":"xong","proof":true}),
            NOW + 5_000
        )["ma"],
        "chua_xong"
    );
    assert_eq!(
        game.apply(
            &state,
            &id,
            "tamma.lam",
            &json!({"viec":"thap_huong","pha":"mo"}),
            NOW + 5_000
        )["ok"],
        true
    );
    assert_eq!(
        game.apply(
            &state,
            &id,
            "tamma.lam",
            &json!({"viec":"thap_huong","pha":"xong"}),
            NOW + 7_599
        )["ma"],
        "chua_xong"
    );
    assert_eq!(
        game.apply(
            &state,
            &id,
            "tamma.lam",
            &json!({"viec":"thap_huong","pha":"xong"}),
            NOW + 7_600
        )["ok"],
        true
    );
    for rx in &mut receivers {
        assert!(packets(rx).iter().any(|p| p["k"] == "tin"
            && p["text"]
                .as_str()
                .is_some_and(|text| text.contains("Hương Tổ Sư"))));
    }
    for (step, key) in ["gieng", "do_dan", "do_vien"].into_iter().enumerate() {
        let point = map_point(&state, key).unwrap();
        game.members[index].x = point.0;
        game.members[index].y = point.1;
        let at = NOW + 10_000 + step as i64 * 3_000;
        assert_eq!(
            game.apply(
                &state,
                &id,
                "tamma.lam",
                &json!({"viec":"ganh_thuy","pha":"mo"}),
                at
            )["ok"],
            true
        );
        assert_eq!(
            game.apply(
                &state,
                &id,
                "tamma.lam",
                &json!({"viec":"ganh_thuy","pha":"xong"}),
                at + 1_699
            )["ma"],
            "chua_xong"
        );
        assert_eq!(
            game.apply(
                &state,
                &id,
                "tamma.lam",
                &json!({"viec":"ganh_thuy","pha":"xong","buoc":99}),
                at + 1_700
            )["ok"],
            true
        );
        let task = game.members[index]
            .tasks
            .iter()
            .find(|t| t.id == "ganh_thuy")
            .unwrap();
        assert_eq!(task.step, step + 1);
        assert_eq!(task.done, step == 2);
    }
    assert!(game.members[index].talisman.is_none());
}

#[test]
fn tam_ma_ferry_uses_authoritative_route_seats_docks_pause_and_reboard_cooldown() {
    let (state, mut game, _) = fixture(5);
    game.advanced = true;
    game.start(NOW);
    game.phase = "dem";
    let dock = map_def(&state, MAP).unwrap()["tm"]["do"].clone();
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.thuyen",
            &json!({"x":dock["benA"]["x"],"y":dock["benA"]["y"]}),
            NOW + 4_000
        )["ma"],
        "xa"
    );
    game.members[0].x = dock["benA"]["x"].as_f64().unwrap();
    game.members[0].y = dock["benA"]["y"].as_f64().unwrap();
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.thuyen",
            &json!({"seat":99}),
            NOW + 4_000
        )["len"],
        true
    );
    assert_eq!(game.own(&game.members[0])["thuyenSo"], 0);
    game.advance(&state, NOW + 11_000);
    assert_eq!(game.view("p0", NOW + 11_000)["thuyen"]["pha"], "di");
    assert_eq!(
        game.apply(&state, "p0", "tamma.thuyen", &json!({}), NOW + 11_000)["ma"],
        "thuyen_di"
    );
    let ma = game.members.iter().position(|p| p.ma).unwrap();
    let ma_id = game.members[ma].id.clone();
    // The Ma may sabotage from land; aboard actions remain transport-limited.
    game.members[ma].boat_seat = None;
    game.sabotage_at = 0;
    assert_eq!(
        game.apply(
            &state,
            &ma_id,
            "tamma.kiep",
            &json!({"loai":"ket_thuyen"}),
            NOW + 11_000
        )["ok"],
        true
    );
    let paused = game.view("p1", NOW + 11_000)["thuyen"]["tu"].clone();
    game.advance(&state, NOW + 25_999);
    assert_eq!(game.view("p1", NOW + 25_999)["thuyen"]["tu"], paused);
    game.advance(&state, NOW + 26_000);
    assert_eq!(game.view("p1", NOW + 26_000)["thuyen"]["pha"], "di");
    assert!(game.sabotage.is_none());
    game.advance(&state, NOW + 39_000);
    assert_eq!(game.view("p1", NOW + 39_000)["thuyen"]["ben"], "B");
    // Reattach the test rider if shuffled Ma happened to occupy p0.
    game.members[0].boat_seat = Some(0);
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.thuyen",
            &json!({"len":true}),
            NOW + 39_000
        )["len"],
        false
    );
    assert_eq!(
        (game.members[0].x, game.members[0].y),
        (
            dock["benB"]["x"].as_f64().unwrap(),
            dock["benB"]["y"].as_f64().unwrap()
        )
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.thuyen", &json!({}), NOW + 39_001)["ma"],
        "cho_chuyen"
    );
}

#[test]
fn tam_ma_hound_routes_on_land_bounds_chase_barks_and_accepts_one_server_checked_food() {
    let (state, mut game, mut receivers) = playing();
    game.advanced = true;
    game.hound_enabled = true;
    let spawn = map_point(&state, "chuong").unwrap();
    game.members[0].x = spawn.0 + 64.0;
    game.members[0].y = spawn.1;
    for p in game.members.iter_mut().skip(1) {
        p.x = spawn.0;
        p.y = spawn.1;
    }
    game.members[4].x = 32.0;
    game.members[4].y = 32.0;
    game.advance(&state, NOW + 20_000);
    let first = game.hound.as_ref().unwrap().packet(NOW + 20_000);
    assert_eq!(first["tt"], "duoi");
    assert!(first.get("target").is_none());
    assert!(packets(&mut receivers[1]).iter().any(|p| p["k"] == "sua"));
    assert!(!packets(&mut receivers[4]).iter().any(|p| p["k"] == "sua"));
    game.advance(&state, NOW + 20_300);
    let second = game.hound.as_ref().unwrap().packet(NOW + 20_300);
    let distance = (second["x"].as_f64().unwrap() - first["x"].as_f64().unwrap())
        .hypot(second["y"].as_f64().unwrap() - first["y"].as_f64().unwrap());
    assert!(distance > 0.0 && distance <= 68.0 * 0.8 * 0.3 + 0.001);
    assert!(!packets(&mut receivers[1]).iter().any(|p| p["k"] == "sua"));
    game.advance(&state, NOW + 26_000);
    assert_eq!(
        game.hound.as_ref().unwrap().packet(NOW + 26_000)["tt"],
        "ngu"
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.banhBao", &json!({}), NOW + 26_000)["ma"],
        "khong_phai_ma"
    );
    game.members[0].x = 0.0;
    game.members[0].y = 0.0;
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.banhBao",
            &json!({"x":spawn.0,"y":spawn.1}),
            NOW + 26_000
        )["ma"],
        "xa"
    );
    game.members[0].x = spawn.0;
    game.members[0].y = spawn.1;
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.banhBao",
            &json!({"until":i64::MAX}),
            NOW + 26_000
        )["ok"],
        true
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.banhBao", &json!({}), NOW + 26_001)["ma"],
        "da_dung"
    );
    game.advance(&state, NOW + 55_999);
    assert_eq!(
        game.hound.as_ref().unwrap().packet(NOW + 55_999)["tt"],
        "an"
    );
    game.advance(&state, NOW + 56_000);
    assert_ne!(
        game.hound.as_ref().unwrap().packet(NOW + 56_000)["tt"],
        "an"
    );
    let point = game.hound.as_ref().unwrap().packet(NOW + 56_000);
    let tile = (
        point["x"].as_f64().unwrap() as usize / 32,
        point["y"].as_f64().unwrap() as usize / 32,
    );
    let map = map_def(&state, MAP).unwrap();
    let key = map["ground"][tile.1]
        .as_str()
        .unwrap()
        .chars()
        .nth(tile.0)
        .unwrap()
        .to_string();
    assert_eq!(map["legend"][key]["block"], false);
}

#[test]
fn tam_ma_advanced_settings_remain_host_only_boolean_atomic_and_opt_in() {
    let (state, mut game, _) = fixture(5);
    assert!(!game.advanced);
    assert_eq!(
        game.apply(&state, "p1", "tamma.caiDat", &json!({"nangCao":true}), NOW)["ma"],
        "khong_chu"
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.caiDat",
            &json!({"nangCao":true,"banGiay":1}),
            NOW
        )["ok"],
        false
    );
    assert!(!game.advanced);
    assert_eq!(
        game.apply(&state, "p0", "tamma.caiDat", &json!({"nangCao":true}), NOW)["ok"],
        true
    );
    assert_eq!(game.view("p1", NOW)["cai"]["nangCao"], true);
    assert!(game.view("p1", NOW)["caiHoTro"]
        .as_array()
        .unwrap()
        .contains(&json!("nangCao")));
    game.start(NOW);
    assert_eq!(
        game.apply(&state, "p0", "tamma.caiDat", &json!({"nangCao":false}), NOW)["ma"],
        "sai_luc"
    );
    assert!(game.advanced);
}

#[test]
fn tam_ma_huyen_requires_server_verified_tasks_alive_observed_target_and_exact_cooldown() {
    let (state, mut game, mut receivers) = playing();
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.huyen",
            &json!({"mat":1,"maKhi":99}),
            NOW + 20_000
        )["ma"],
        "nang_cao"
    );
    game.advanced = true;
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.huyen",
            &json!({"mat":0,"maKhi":99}),
            NOW + 20_000
        )["ma"],
        "khong_phai_ma"
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.huyen",
            &json!({"mat":1,"maKhi":99}),
            NOW + 20_000
        )["ma"],
        "chua_mo_khoa"
    );
    complete_personal_tasks(&state, &mut game, 0, NOW + 20_000);
    assert_eq!(game.members[0].ma_khi, 2);
    for p in &mut game.members {
        p.x = 1168.0;
        p.y = 1104.0;
    }
    for invalid in [
        json!({"mat":0}),
        json!({"mat":15}),
        json!({"mat":1.5}),
        json!({"mat":"1"}),
        json!({"mat":1}),
    ] {
        assert_eq!(
            game.apply(&state, "p0", "tamma.huyen", &invalid, NOW + 30_000)["ma"],
            "khong_muc_tieu"
        );
    }
    game.advance(&state, NOW + 30_000);
    for (alive, left, in_room) in [
        (false, false, true),
        (true, true, true),
        (true, false, false),
    ] {
        game.members[1].alive = alive;
        game.members[1].left = left;
        game.members[1].in_room = in_room;
        assert_eq!(
            game.apply(&state, "p0", "tamma.huyen", &json!({"mat":1}), NOW + 30_000)["ma"],
            "khong_muc_tieu"
        );
    }
    game.members[1].alive = true;
    game.members[1].left = false;
    game.members[1].in_room = true;
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.huyen",
            &json!({"mat":1,"het":i64::MAX}),
            NOW + 30_000
        )["ok"],
        true
    );
    assert_eq!(
        game.own(&game.members[0])["huyen"],
        json!({"mat":1,"het":NOW+50_000})
    );
    assert_eq!(game.own(&game.members[0])["huyenSau"], NOW + 70_000);
    assert!(game.view("p1", NOW + 30_000)["toi"]["huyen"].is_null());
    assert!(!game.view("p1", NOW + 30_000).to_string().contains("\"ke\""));
    assert_eq!(
        game.apply(&state, "p0", "tamma.huyen", &json!({"mat":2}), NOW + 31_000)["ma"],
        "dang_hoi"
    );
    game.advance(&state, NOW + 49_999);
    assert!(game.members[0].disguise.is_some());
    game.advance(&state, NOW + 50_000);
    assert!(game.members[0].disguise.is_none());
    assert_eq!(
        game.apply(&state, "p0", "tamma.huyen", &json!({"mat":2}), NOW + 69_999)["ma"],
        "dang_hoi"
    );
    assert_eq!(
        game.apply(&state, "p0", "tamma.huyen", &json!({"mat":2}), NOW + 70_000)["ok"],
        true
    );
    assert!(packets(&mut receivers[1])
        .iter()
        .any(|p| p["k"] == "khoiMa"));
    assert_eq!(
        game.members[0].ma_khi, 2,
        "the local task threshold unlocks, rather than spends, Ma Khí"
    );
}

#[test]
fn tam_ma_huyen_breaks_on_valid_attack_shield_meeting_death_leave_and_lobby_reset() {
    let (state, mut game, _) = playing();
    game.advanced = true;
    game.members[0].ma_khi = 2;
    game.advance(&state, NOW + 30_000);
    assert_eq!(
        game.apply(&state, "p0", "tamma.huyen", &json!({"mat":1}), NOW + 30_000)["ok"],
        true
    );
    game.members[1].guardian_shield = true;
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), NOW + 30_000)["duocChe"],
        true
    );
    assert!(game.members[0].disguise.is_none());
    game.members[0].disguise = Some(Disguise {
        mask: 2,
        until: NOW + 99_000,
    });
    game.begin_meeting(1, "chuong", -1, NOW + 31_000);
    assert!(game.members[0].disguise.is_none());
    game.phase = "dem";
    game.meeting = None;
    game.members[0].disguise = Some(Disguise {
        mask: 2,
        until: NOW + 99_000,
    });
    game.leave("p0", NOW + 32_000);
    assert!(game.members[0].disguise.is_none());
    game.advance(&state, NOW + 46_000);
    assert_eq!(game.phase, "cho");
    assert!(game
        .members
        .iter()
        .all(|p| p.disguise.is_none() && p.ma_khi == 0 && !p.mirror));
}

#[test]
fn tam_ma_advanced_bridge_and_cloudy_mirror_validate_kinds_indices_repairs_and_deadlines() {
    let (state, mut game, _) = playing();
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"doan_kieu","cau":0}),
            NOW + 21_000
        )["ma"],
        "nang_cao"
    );
    game.advanced = true;
    for index in [json!(-1), json!(99), json!(0.5), json!("0")] {
        assert_eq!(
            game.apply(
                &state,
                "p0",
                "tamma.kiep",
                &json!({"loai":"doan_kieu","cau":index}),
                NOW + 21_000
            )["ma"],
            "khong_muc_tieu"
        );
    }
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"ket_thuyen"}),
            NOW + 21_000
        )["ma"],
        "thuyen_di"
    );
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"doan_kieu","cau":0}),
            NOW + 21_000
        )["ok"],
        true
    );
    assert_eq!(game.view("p1", NOW + 21_000)["catCau"], 0);
    assert_eq!(game.view("p1", NOW + 21_000)["kiep"]["het"], NOW + 46_000);
    let point = repair_point(&state, "bridge:0:dauA").unwrap().0;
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
    game.advance(&state, NOW + 33_999);
    assert!(game.sabotage.is_some());
    game.advance(&state, NOW + 34_000);
    assert!(game.sabotage.is_none());
    assert_eq!(game.view("p1", NOW + 34_000)["catCau"], -1);
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"duc_kinh"}),
            NOW + 64_000
        )["ok"],
        true
    );
    assert_eq!(game.view("p1", NOW + 64_000)["kiep"]["het"], NOW + 104_000);
    game.advance(&state, NOW + 103_999);
    assert!(game.sabotage.is_some());
    game.advance(&state, NOW + 104_000);
    assert!(game.sabotage.is_none());
    assert_eq!(game.phase, "dem");
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"duc_kinh"}),
            NOW + 134_000
        )["ok"],
        true
    );
    let point = map_point(&state, "lau_kinh").unwrap();
    game.members[1].x = point.0;
    game.members[1].y = point.1;
    game.apply(
        &state,
        "p1",
        "tamma.giu",
        &json!({"bat":true}),
        NOW + 135_000,
    );
    game.advance(&state, NOW + 137_999);
    assert!(game.sabotage.is_some());
    game.advance(&state, NOW + 138_000);
    assert!(game.sabotage.is_none());
}

#[test]
fn tam_ma_mirror_is_proximity_scoped_clouds_hide_regions_and_leaving_stops_feed() {
    let (state, mut game, mut receivers) = playing();
    game.advanced = true;
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.soi",
            &json!({"bat":true}),
            NOW + 21_000
        )["ma"],
        "xa"
    );
    let def = map_def(&state, MAP).unwrap();
    let point = &def["tm"]["kinh"]["soi"];
    game.members[1].x = point["x"].as_f64().unwrap();
    game.members[1].y = point["y"].as_f64().unwrap();
    let region = &def["tm"]["kinh"]["vung"][0];
    game.members[2].x = region["x"].as_f64().unwrap();
    game.members[2].y = region["y"].as_f64().unwrap();
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.soi",
            &json!({"bat":true,"vung":["fake"]}),
            NOW + 21_000
        )["vung"],
        def["tm"]["kinh"]["vung"]
    );
    for receiver in &mut receivers {
        packets(receiver);
    }
    game.publish(&state, NOW + 21_000);
    for (index, receiver) in receivers.iter_mut().enumerate() {
        let private: Vec<_> = packets(receiver)
            .into_iter()
            .filter(|p| p["k"] == "kinh")
            .collect();
        assert_eq!(private.len(), usize::from(index == 1));
        if index == 1 {
            assert!(private[0]["vung"][region["id"].as_str().unwrap()]
                .as_array()
                .unwrap()
                .iter()
                .any(|dot| dot[2] == 2));
        }
    }
    game.apply(
        &state,
        "p0",
        "tamma.kiep",
        &json!({"loai":"duc_kinh"}),
        NOW + 22_000,
    );
    let cloudy = game.mirror_packet(&state, NOW + 22_000).unwrap();
    assert_eq!(cloudy["duc"], true);
    assert!(cloudy["vung"]
        .as_object()
        .unwrap()
        .values()
        .all(|dots| dots.as_array().unwrap().is_empty()));
    assert_eq!(
        game.apply(
            &state,
            "p2",
            "tamma.soi",
            &json!({"bat":true}),
            NOW + 22_000
        )["ma"],
        "duc"
    );
    game.members[1].x += MIRROR_RANGE + 1.0;
    game.advance(&state, NOW + 22_001);
    assert!(!game.members[1].mirror);
    assert!(packets(&mut receivers[1])
        .iter()
        .any(|p| p["k"] == "kinh" && p["tat"] == true));
    assert_eq!(game.view("p1", NOW + 22_001)["gon"], false);
}

#[test]
fn tam_ma_chieu_hon_uses_real_ghost_position_one_match_charge_and_public_range() {
    let (state, mut game, mut receivers) = playing();
    game.advanced = true;
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuHon", &json!({}), NOW + 21_000)["ma"],
        "sai_luc"
    );
    game.members[1].alive = false;
    game.members[2].x = game.members[1].x + 192.0;
    game.members[3].x = game.members[1].x + 192.01;
    for receiver in &mut receivers {
        packets(receiver);
    }
    assert_eq!(
        game.apply(
            &state,
            "p1",
            "tamma.chieuHon",
            &json!({"x":0,"y":0}),
            NOW + 21_000
        )["ok"],
        true
    );
    assert_eq!(
        game.apply(&state, "p1", "tamma.chieuHon", &json!({}), NOW + 21_001)["ma"],
        "da_dung"
    );
    for (index, receiver) in receivers.iter_mut().enumerate() {
        let effects: Vec<_> = packets(receiver)
            .into_iter()
            .filter(|p| p["k"] == "chieu")
            .collect();
        assert_eq!(effects.len(), usize::from(index != 3));
        if index != 3 {
            assert_eq!(effects[0]["x"], game.members[1].x);
        }
    }
}

#[tokio::test]
async fn tam_ma_disguise_and_bridge_runtime_only_transform_copied_world_snapshots() {
    let (state, mut game, arena, ids) = quest_match_fixture();
    game.advanced = true;
    game.members[0].disguise = Some(Disguise {
        mask: game.members[1].mask,
        until: NOW + 99_000,
    });
    {
        let mut room = arena.write().await;
        room.players.get_mut(&ids[0]).unwrap().appearance = json!({"skin":"real"});
        room.players.get_mut(&ids[1]).unwrap().appearance = json!({"skin":"borrowed"});
        room.players.get_mut(&ids[0]).unwrap().name = "Tên thật".into();
        room.players.get_mut(&ids[1]).unwrap().name = "Tên đội lốt".into();
    }
    game.sabotage = Some(Sabotage {
        kind: "doan_kieu".into(),
        until: NOW + 99_000,
        bridge: Some(0),
    });
    mark_room(&state, &mut game).await;
    {
        let room = arena.read().await;
        let real = &room.players[&ids[0]];
        let out = world_player(&room, real);
        assert_eq!(out["name"], room.players[&ids[1]].name);
        assert_eq!(out["cfg"], json!({"skin":"borrowed"}));
        assert_eq!(real.appearance, json!({"skin":"real"}));
        assert_eq!(real.id, out["id"]);
        assert_ne!(real.name, out["name"]);
        assert!(!cut_tiles(&room, &ids[0]).is_empty());
        assert!(cut_tiles(&room, "unknown").is_empty());
    }
    game.sabotage = None;
    game.members[0].disguise = None;
    mark_room(&state, &mut game).await;
    let mut room = arena.write().await;
    assert_eq!(
        world_player(&room, &room.players[&ids[0]])["cfg"],
        json!({"skin":"real"})
    );
    assert!(cut_tiles(&room, &ids[0]).is_empty());
    room.social_runtime.get_mut("tamma").unwrap()["cutTiles"] =
        json!([-1, "5", 0, 0, 4523, 999999]);
    let cuts = cut_tiles(&room, &ids[0]);
    assert_eq!(cuts, vec![(0, 0), (77, 57)]);
}

#[tokio::test]
async fn tam_ma_stuck_recovery_cannot_bypass_cut_bridge_or_paused_ferry() {
    async fn assert_recovery_blocked(
        state: &Arc<AppState>,
        arena: &Arc<RwLock<MapRoom>>,
        id: &str,
        now: i64,
    ) {
        let reply = crate::systems::social_activities::handle_social_cmd(
            state,
            arena,
            id,
            "thoatKet",
            &json!({}),
        )
        .await
        .unwrap();
        assert_eq!(reply["ok"], false);
        let mut room = arena.write().await;
        let player = room.players.get_mut(id).unwrap();
        let position = (player.x, player.y);
        player.save["svStuckRecovery"] = json!({
            "until":now,"map":player.map_id,"ep":player.map_epoch,
            "x":player.x,"y":player.y,"hp":player.hp,"spawn":{"tx":36,"ty":34}
        });
        assert!(crate::systems::social_activities::pending_stuck_warp(player, now).is_none());
        assert!(player.save.get("svStuckRecovery").is_none());
        assert_eq!((player.x, player.y), position);
    }

    let (state, mut game, arena, ids) = quest_match_fixture();
    game.advanced = true;
    game.sabotage = Some(Sabotage {
        kind: "doan_kieu".into(),
        until: NOW + 99_000,
        bridge: Some(0),
    });
    mark_room(&state, &mut game).await;
    assert!(!cut_tiles(&*arena.read().await, &ids[1]).is_empty());
    assert_recovery_blocked(&state, &arena, &ids[1], NOW + 10_000).await;

    game.sabotage = None;
    game.ferry = Some(advanced::Ferry::new(NOW));
    let dock = map_def(&state, MAP).unwrap()["tm"]["do"]["benA"].clone();
    game.members[1].x = dock["x"].as_f64().unwrap();
    game.members[1].y = dock["y"].as_f64().unwrap();
    assert_eq!(
        game.apply(&state, &ids[1], "tamma.thuyen", &json!({}), NOW + 4_000)["len"],
        true
    );
    game.advance_advanced(&state, NOW + 11_000);
    assert!(game.ferry.as_mut().unwrap().pause(NOW + 11_000));
    game.sabotage = Some(Sabotage {
        kind: "ket_thuyen".into(),
        until: NOW + 26_000,
        bridge: None,
    });
    game.advance_advanced(&state, NOW + 22_000);
    mark_room(&state, &mut game).await;
    assert_eq!(game.view(&ids[1], NOW + 22_000)["thuyen"]["pha"], "ket");
    assert!(transport_locked(&*arena.read().await, &ids[1]));
    assert_recovery_blocked(&state, &arena, &ids[1], NOW + 22_000).await;
    assert!(transport_locked(&*arena.read().await, &ids[1]));
}
