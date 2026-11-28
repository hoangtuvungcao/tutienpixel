use super::*;

fn environment_fixture() -> (Arc<AppState>, Game, Vec<mpsc::UnboundedReceiver<String>>) {
    let (state, mut game, mut receivers) = playing();
    game.advanced = true;
    for receiver in &mut receivers {
        packets(receiver);
    }
    (state, game, receivers)
}

fn walkable(map: &Value, index: usize) -> bool {
    let width = map["width"].as_u64().unwrap() as usize;
    let row = &map["ground"][index / width];
    let key = row
        .as_str()
        .and_then(|row| row.chars().nth(index % width))
        .map(|key| key.to_string())
        .or_else(|| row[index % width].as_str().map(str::to_owned));
    key.is_some_and(|key| map["legend"][key]["block"] == false)
}

fn terrain(map: &Value, key: &str, index: usize) -> u64 {
    super::super::environment::tile_metadata(map, key, index)
        .expect("the captured public typed-array map has metadata for this tile")
}

fn tile_center(map: &Value, index: usize) -> (f64, f64) {
    let width = map["width"].as_u64().unwrap() as usize;
    (
        (index % width) as f64 * 32.0 + 16.0,
        (index / width) as f64 * 32.0 + 16.0,
    )
}

fn snow_step(state: &AppState) -> ((f64, f64), (f64, f64)) {
    let map = map_def(state, MAP).unwrap();
    let snow = map["tm"]["dao"]
        .as_array()
        .unwrap()
        .iter()
        .position(|island| island["id"] == "tuyet_dai")
        .unwrap() as u64
        + 1;
    let width = map["width"].as_u64().unwrap() as usize;
    let height = map["height"].as_u64().unwrap() as usize;
    let index = (0..width * height)
        .find(|index| {
            walkable(map, *index)
                && terrain(map, "daoO", *index) == snow
                && terrain(map, "nhin", *index) == 0
                && terrain(map, "bui", *index) == 0
        })
        .expect("public Tuyết Đài has walkable snow terrain");
    let center = tile_center(map, index);
    ((center.0 - 8.0, center.1), (center.0 + 8.0, center.1))
}

fn bridge_step(state: &AppState) -> (usize, (f64, f64), (f64, f64), (f64, f64)) {
    let map = map_def(state, MAP).unwrap();
    let width = map["width"].as_u64().unwrap() as usize;
    let height = map["height"].as_u64().unwrap() as usize;
    for index in 0..width * height {
        let Some(bridge) = terrain(map, "cauO", index).checked_sub(1) else {
            continue;
        };
        if !walkable(map, index) {
            continue;
        }
        let middle = &map["tm"]["cau"][bridge as usize]["giua"];
        let middle = (middle["x"].as_f64().unwrap(), middle["y"].as_f64().unwrap());
        let center = tile_center(map, index);
        if (center.0 - middle.0).hypot(center.1 - middle.1) <= 256.0 {
            return (
                bridge as usize,
                (center.0 - 8.0, center.1),
                (center.0 + 8.0, center.1),
                middle,
            );
        }
    }
    panic!("public Tâm Ma map has a walkable bridge");
}

fn open_corridor(state: &AppState) -> (f64, f64) {
    let map = map_def(state, MAP).unwrap();
    let width = map["width"].as_u64().unwrap() as usize;
    let height = map["height"].as_u64().unwrap() as usize;
    for y in 1..height - 1 {
        for x in 1..width - 7 {
            if (0..7).all(|offset| {
                let index = y * width + x + offset;
                walkable(map, index)
                    && terrain(map, "nhin", index) == 0
                    && terrain(map, "bui", index) == 0
            }) {
                return tile_center(map, y * width + x);
            }
        }
    }
    panic!("public Tâm Ma map has a clear seven-tile sight corridor");
}

fn place(game: &mut Game, member: usize, point: (f64, f64)) {
    game.members[member].x = point.0;
    game.members[member].y = point.1;
}

fn footprints(state: &AppState, game: &Game, viewer: usize, now: i64) -> Vec<Value> {
    let packet = game
        .footprint_packet(state, &game.members[viewer], now)
        .expect("an admitted advanced participant receives even an empty footprint clear");
    assert_eq!(packet["k"], "chan");
    packet["ds"].as_array().unwrap().clone()
}

fn effects(receiver: &mut mpsc::UnboundedReceiver<String>, kind: &str) -> Vec<Value> {
    packets(receiver)
        .into_iter()
        .filter(|packet| packet["k"].as_str() == Some(kind))
        .collect()
}

#[test]
fn tam_ma_environment_tile_metadata_reads_captured_typed_objects_and_plain_arrays_identically() {
    let (state, _, _) = environment_fixture();
    let map = map_def(&state, MAP).unwrap();
    let count = (map["width"].as_u64().unwrap() * map["height"].as_u64().unwrap()) as usize;
    let mut arrays = map.clone();
    for key in ["nhin", "bui", "daoO", "cauO", "vien"] {
        assert!(
            map["tm"][key].is_object(),
            "the SQL public capture is a typed numeric-key object"
        );
        arrays["tm"][key] = json!((0..count)
            .map(|index| terrain(map, key, index))
            .collect::<Vec<_>>());
        for index in 0..count {
            assert_eq!(
                super::super::environment::tile_metadata(&arrays, key, index),
                Some(terrain(map, key, index))
            );
        }
        assert_eq!(
            super::super::environment::tile_metadata(map, key, count),
            None
        );
    }
}

#[test]
fn tam_ma_environment_weather_windows_have_exact_public_edges_and_repeat_from_match_start() {
    let (state, mut game, _) = environment_fixture();
    for (offset, tide) in [
        (74_999, None),
        (75_000, Some((75_000, 115_000))),
        (114_999, Some((75_000, 115_000))),
        (115_000, None),
        (224_999, None),
        (225_000, Some((225_000, 265_000))),
        (265_000, None),
    ] {
        let now = NOW + offset;
        game.advance_environment(&state, now);
        let view = game.view("p1", now);
        match tide {
            Some((begin, end)) => {
                assert_eq!(view["vt"], json!({"bat":NOW + begin,"het":NOW + end}));
            }
            None => assert!(view["vt"].is_null(), "offset {offset}"),
        }
    }
    for (offset, warning, moon) in [
        (144_999, 0, None),
        (145_000, NOW + 150_000, None),
        (149_999, NOW + 150_000, None),
        (150_000, 0, Some((150_000, 180_000))),
        (179_999, 0, Some((150_000, 180_000))),
        (180_000, 0, None),
        (324_999, 0, None),
        (325_000, NOW + 330_000, None),
        (330_000, 0, Some((330_000, 360_000))),
        (360_000, 0, None),
    ] {
        let now = NOW + offset;
        game.advance_environment(&state, now);
        let view = game.view("p1", now);
        assert_eq!(view["hnSap"], warning, "offset {offset}");
        assert_eq!(game.blood_moon_active(now), moon.is_some());
        match moon {
            Some((begin, end)) => {
                assert_eq!(view["hn"], json!({"bat":NOW + begin,"het":NOW + end}));
            }
            None => assert!(view["hn"].is_null(), "offset {offset}"),
        }
    }
}

#[test]
fn tam_ma_environment_is_opt_in_phase_scoped_and_cannot_be_forged_by_command_fields() {
    let (state, mut game, _) = playing();
    for now in [NOW + 75_000, NOW + 145_000, NOW + 150_000] {
        game.advance_environment(&state, now);
        let view = game.view("p1", now);
        assert!(view["hn"].is_null());
        assert!(view["vt"].is_null());
        assert_eq!(view["hnSap"], 0);
        assert_eq!(game.kill_cooldown(now), 25_000);
        assert!(game
            .footprint_packet(&state, &game.members[1], now)
            .is_none());
    }
    game.advanced = true;
    let forged = json!({"viec":"not_assigned","pha":"xong","hn":{"het":i64::MAX},
        "vt":{"bat":0,"het":i64::MAX},"hnSap":i64::MAX,"started":0,"pheSau":0});
    assert_ne!(
        game.apply(&state, "p1", "tamma.lam", &forged, NOW + 20_000)["ok"],
        true
    );
    let view = game.view("p1", NOW + 20_000);
    assert!(view["hn"].is_null());
    assert!(view["vt"].is_null());
    assert_eq!(view["hnSap"], 0);
    assert_eq!(game.started, NOW);
    for phase in ["cho", "lo_vai", "hop", "xong"] {
        game.phase = phase;
        game.advance_environment(&state, NOW + 150_000);
        let view = game.view("p1", NOW + 150_000);
        assert!(view["hn"].is_null(), "phase {phase}");
        assert!(view["vt"].is_null(), "phase {phase}");
        assert_eq!(view["hnSap"], 0);
        assert!(!game.blood_moon_active(NOW + 150_000));
    }
    game.phase = "dem";
    assert_eq!(game.view("p1", NOW + 150_000)["hn"]["het"], NOW + 180_000);
}

#[test]
fn tam_ma_environment_moon_blocks_sabotage_and_only_shortens_accepted_kill_or_shield_cooldowns() {
    let (state, mut game, _) = environment_fixture();
    let moon = NOW + 150_000;
    game.sabotage_at = 0;
    let denied = game.apply(&state, "p0", "tamma.kiep", &json!({"loai":"am_vu"}), moon);
    assert_eq!(denied["code"], "huyet_nguyet");
    assert!(game.sabotage.is_none());
    assert_eq!(game.sabotage_at, 0);
    game.members[0].kill_at = 0;
    let denied = game.apply(&state, "p0", "tamma.phe", &json!({"id":"missing"}), moon);
    assert_eq!(denied["ok"], false);
    assert_eq!(game.members[0].kill_at, 0);
    assert_eq!(
        game.apply(&state, "p0", "tamma.phe", &json!({"id":"p1"}), moon)["ok"],
        true
    );
    assert!(!game.members[1].alive);
    assert_eq!(game.members[0].kill_at, moon + 15_000);
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.phe",
            &json!({"id":"p2"}),
            moon + 14_999
        )["code"],
        "dang_hoi"
    );
    assert!(game.members[2].alive);
    assert_eq!(game.members[0].kill_at, moon + 15_000);

    for (offset, cooldown) in [(150_000, 15_000), (180_000, 25_000)] {
        for talisman in [false, true] {
            let (state, mut game, _) = environment_fixture();
            let now = NOW + offset;
            game.members[0].kill_at = 0;
            game.members[1].guardian_shield = !talisman;
            game.members[1].talisman_shield = talisman;
            let result = game.apply(
                &state,
                "p0",
                "tamma.phe",
                &json!({"id":"p1","pheSau":0}),
                now,
            );
            assert_eq!(result["ok"], true);
            assert_eq!(result["duocChe"], true);
            assert!(game.members[1].alive);
            assert!(!game.members[1].guardian_shield);
            assert!(!game.members[1].talisman_shield);
            assert_eq!(game.members[0].kill_at, now + cooldown);
            assert_eq!(game.kill_cooldown(now), cooldown);
        }
    }
    let (state, mut game, _) = environment_fixture();
    assert_eq!(
        game.apply(
            &state,
            "p0",
            "tamma.kiep",
            &json!({"loai":"am_vu"}),
            NOW + 180_000
        )["ok"],
        true
    );
}

#[test]
fn tam_ma_environment_red_eyes_are_range_role_and_slot_scoped_without_disclosing_secrets() {
    let (state, mut game, mut receivers) = environment_fixture();
    let point = open_corridor(&state);
    place(&mut game, 0, point);
    place(&mut game, 1, (point.0 + 96.0, point.1));
    place(&mut game, 2, (point.0 + 96.01, point.1));
    place(&mut game, 3, (point.0 + 8.0, point.1));
    place(&mut game, 4, (point.0 + 12.0, point.1));
    game.members[3].alive = false;
    game.members[4].ma = true;
    let now = NOW + 150_000;
    game.advance_environment(&state, now);
    game.advance_environment(&state, now + 1);
    for (index, receiver) in receivers.iter_mut().enumerate() {
        let eyes = effects(receiver, "mat");
        if index == 1 {
            assert_eq!(eyes.len(), 2, "one event per visible Ma, once in the slot");
            let mut ids: Vec<_> = eyes.iter().map(|eye| eye["id"].as_str().unwrap()).collect();
            ids.sort_unstable();
            assert_eq!(ids, vec!["p0", "p4"]);
            for eye in eyes {
                for secret in ["mat", "vai", "x", "y", "cfg", "toi", "ds"] {
                    assert!(eye.get(secret).is_none(), "unexpected {secret}: {eye}");
                }
            }
        } else if index == 2 {
            assert_eq!(eyes.len(), 1, "p4 is nearby, but p0 is outside 96 units");
            assert_eq!(eyes[0]["id"], "p4");
        } else {
            assert!(
                eyes.is_empty(),
                "Ma and ghosts do not receive eye disclosures"
            );
        }
    }
    game.advance_environment(&state, now + 3_999);
    assert!(effects(&mut receivers[1], "mat").is_empty());
    game.advance_environment(&state, now + 4_000);
    assert_eq!(effects(&mut receivers[1], "mat").len(), 2);
    game.members[0].alive = false;
    game.members[4].in_room = false;
    game.advance_environment(&state, now + 8_000);
    assert!(effects(&mut receivers[1], "mat").is_empty());
}

#[test]
fn tam_ma_environment_snow_uses_true_mask_and_expires_without_idle_renewal() {
    let (state, mut game, _) = environment_fixture();
    let (first, second) = snow_step(&state);
    let real_mask = game.members[0].mask;
    game.members[0].disguise = Some(Disguise {
        mask: game.members[1].mask,
        until: NOW + 90_000,
    });
    place(&mut game, 0, first);
    place(&mut game, 1, first);
    game.advance_environment(&state, NOW + 20_000);
    assert!(footprints(&state, &game, 1, NOW + 20_000).is_empty());
    place(&mut game, 0, second);
    game.advance_environment(&state, NOW + 20_300);
    let tracks = footprints(&state, &game, 1, NOW + 20_300);
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0], json!([second.0, second.1, real_mask, 0]));
    game.advance_environment(&state, NOW + 20_900);
    let idle = footprints(&state, &game, 1, NOW + 20_900);
    assert_eq!(idle.len(), 1);
    assert_eq!(idle[0][2], real_mask);
    assert_eq!(idle[0][3], 6);
    assert_eq!(footprints(&state, &game, 1, NOW + 32_299).len(), 1);
    game.advance_environment(&state, NOW + 32_300);
    assert!(footprints(&state, &game, 1, NOW + 32_300).is_empty());
}

#[test]
fn tam_ma_environment_snow_rejects_ghost_offline_ferry_offmap_and_discontinuous_motion() {
    for excluded in [
        "ghost", "offline", "ferry", "offmap", "gap", "warp", "clock",
    ] {
        let (state, mut game, _) = environment_fixture();
        let (first, second) = snow_step(&state);
        place(&mut game, 0, first);
        place(&mut game, 1, first);
        match excluded {
            "ghost" => game.members[0].alive = false,
            "offline" => game.members[0].in_room = false,
            "ferry" => game.members[0].boat_seat = Some(0),
            "offmap" => place(&mut game, 0, (-1.0, -1.0)),
            "warp" => {
                let map = map_def(&state, MAP).unwrap();
                let width = map["width"].as_u64().unwrap() as usize;
                let height = map["height"].as_u64().unwrap() as usize;
                let snow_cell = (first.1 / 32.0) as usize * width + (first.0 / 32.0) as usize;
                let snow = terrain(map, "daoO", snow_cell);
                let distant = (0..width * height)
                    .find(|index| {
                        let point = tile_center(map, *index);
                        walkable(map, *index)
                            && terrain(map, "daoO", *index) == snow
                            && (point.0 - second.0).hypot(point.1 - second.1) > 128.0
                    })
                    .expect("two actual snow tiles are farther apart than one accepted movement");
                place(&mut game, 0, tile_center(map, distant));
            }
            _ => {}
        }
        game.advance_environment(&state, NOW + 20_000);
        place(&mut game, 0, second);
        let now = NOW
            + match excluded {
                "gap" => 21_501,
                "clock" => 19_999,
                _ => 20_300,
            };
        game.advance_environment(&state, now);
        assert!(footprints(&state, &game, 1, now).is_empty(), "{excluded}");
    }
}

#[test]
fn tam_ma_environment_snow_is_bounded_and_meetings_clear_history_without_restarting_weather() {
    let (state, mut game, _) = environment_fixture();
    let (first, second) = snow_step(&state);
    place(&mut game, 0, first);
    place(&mut game, 1, first);
    game.advance_environment(&state, NOW + 20_000);
    for step in 1..=MAX * 40 + 40 {
        place(&mut game, 0, if step % 2 == 1 { second } else { first });
        game.advance_environment(&state, NOW + 20_000 + step as i64 * 10);
    }
    let now = NOW + 20_000 + (MAX * 40 + 40) as i64 * 10;
    let tracks = footprints(&state, &game, 1, now);
    assert!(!tracks.is_empty());
    assert!(tracks.len() <= MAX * 40);
    game.phase = "hop";
    game.advance_environment(&state, now + 100);
    assert!(footprints(&state, &game, 1, now + 100).is_empty());
    game.phase = "dem";
    game.advance_environment(&state, now + 200);
    assert!(
        footprints(&state, &game, 1, now + 200).is_empty(),
        "meeting cleared unexpired history"
    );
    game.phase = "hop";
    game.advance_environment(&state, NOW + 150_000);
    game.phase = "dem";
    game.advance_environment(&state, NOW + 160_000);
    assert_eq!(game.view("p1", NOW + 160_000)["hn"]["het"], NOW + 180_000);
    assert_eq!(game.started, NOW);
}

#[test]
fn tam_ma_environment_chimes_require_real_bridge_motion_and_respect_shared_cooldown_and_hearing_range(
) {
    let (state, mut game, mut receivers) = environment_fixture();
    let (bridge, first, second, middle) = bridge_step(&state);
    place(&mut game, 0, first);
    place(&mut game, 1, (middle.0 + 384.0, middle.1));
    place(&mut game, 2, (middle.0 + 384.01, middle.1));
    place(&mut game, 3, first);
    game.advance_environment(&state, NOW + 20_000);
    assert!(
        effects(&mut receivers[1], "linh").is_empty(),
        "first observation is a baseline"
    );
    place(&mut game, 0, second);
    game.advance_environment(&state, NOW + 20_300);
    let chimes = effects(&mut receivers[1], "linh");
    assert_eq!(chimes.len(), 1);
    assert_eq!(chimes[0]["cau"], bridge);
    assert!(effects(&mut receivers[2], "linh").is_empty());
    // A second person cannot bypass the bridge's cooldown with their own track.
    place(&mut game, 3, second);
    game.advance_environment(&state, NOW + 20_600);
    assert!(effects(&mut receivers[1], "linh").is_empty());
    place(&mut game, 0, first);
    game.advance_environment(&state, NOW + 21_799);
    assert!(effects(&mut receivers[1], "linh").is_empty());
    place(&mut game, 0, second);
    game.advance_environment(&state, NOW + 21_800);
    assert_eq!(effects(&mut receivers[1], "linh").len(), 1);
}

#[test]
fn tam_ma_environment_chimes_reject_idle_ghost_offline_ferry_and_cut_bridge_sources() {
    for excluded in ["idle", "ghost", "offline", "ferry", "cut"] {
        let (state, mut game, mut receivers) = environment_fixture();
        let (bridge, first, second, middle) = bridge_step(&state);
        place(&mut game, 0, first);
        place(&mut game, 1, middle);
        match excluded {
            "ghost" => game.members[0].alive = false,
            "offline" => game.members[0].in_room = false,
            "ferry" => game.members[0].boat_seat = Some(0),
            "cut" => {
                game.sabotage = Some(Sabotage {
                    kind: "doan_kieu".into(),
                    until: NOW + 99_000,
                    bridge: Some(bridge),
                })
            }
            _ => {}
        }
        if excluded == "cut" {
            // The actual removed tiles, rather than the entire bridge, are authoritative.
            let map = map_def(&state, MAP).unwrap();
            let width = map["width"].as_u64().unwrap() as usize;
            let cut = map["tm"]["cau"][bridge]["cat"].as_array().unwrap();
            let index = cut
                .iter()
                .filter_map(Value::as_u64)
                .map(|i| i as usize)
                .find(|i| walkable(map, *i) && terrain(map, "cauO", *i) == (bridge + 1) as u64)
                .expect("cut bridge contains a public walkable bridge tile");
            let center = tile_center(map, index);
            assert!(index < width * map["height"].as_u64().unwrap() as usize);
            place(&mut game, 0, (center.0 - 8.0, center.1));
            game.advance_environment(&state, NOW + 20_000);
            place(&mut game, 0, (center.0 + 8.0, center.1));
        } else {
            game.advance_environment(&state, NOW + 20_000);
            if excluded != "idle" {
                place(&mut game, 0, second);
            }
        }
        game.advance_environment(&state, NOW + 20_300);
        assert!(effects(&mut receivers[1], "linh").is_empty(), "{excluded}");
    }
}

async fn sync_room_positions(game: &Game, arena: &Arc<RwLock<MapRoom>>) {
    let mut room = arena.write().await;
    for member in &game.members {
        let player = room.players.get_mut(&member.id).unwrap();
        player.x = member.x;
        player.y = member.y;
    }
}

fn terrain_rays(map: &Value, steps: usize) -> Vec<Vec<usize>> {
    let width = map["width"].as_u64().unwrap() as usize;
    let height = map["height"].as_u64().unwrap() as usize;
    let mut rays = Vec::new();
    for y in 0..height {
        for x in 0..width {
            for (dx, dy) in [(1_isize, 0_isize), (-1, 0), (0, 1), (0, -1)] {
                let end_x = x as isize + dx * steps as isize;
                let end_y = y as isize + dy * steps as isize;
                if end_x < 0 || end_y < 0 || end_x >= width as isize || end_y >= height as isize {
                    continue;
                }
                rays.push(
                    (0..=steps)
                        .map(|step| {
                            let px = (x as isize + dx * step as isize) as usize;
                            let py = (y as isize + dy * step as isize) as usize;
                            py * width + px
                        })
                        .collect(),
                );
            }
        }
    }
    rays
}

#[tokio::test]
async fn tam_ma_environment_cloud_rims_same_bush_and_walls_use_actual_public_terrain() {
    let (state, mut game, arena, ids) = quest_match_fixture();
    game.advanced = true;
    let map = map_def(&state, MAP).unwrap();
    let cloud = terrain_rays(map, 3)
        .into_iter()
        .find(|ray| {
            terrain(map, "vien", ray[0]) == 1
                && ray.iter().all(|index| {
                    walkable(map, *index)
                        && terrain(map, "nhin", *index) == 0
                        && terrain(map, "bui", *index) == 0
                })
        })
        .expect("public island rim has a clear inward sight line");
    let target = tile_center(map, cloud[0]);
    let observer = tile_center(map, *cloud.last().unwrap());
    place(&mut game, 0, target);
    place(&mut game, 1, observer);
    sync_room_positions(&game, &arena).await;
    mark_room(&state, &mut game).await;
    {
        let room = arena.read().await;
        assert!(super::super::visible_to(
            &state,
            &room,
            &ids[1],
            &room.players[&ids[0]],
            NOW + 74_999
        ));
        assert!(!super::super::visible_to(
            &state,
            &room,
            &ids[1],
            &room.players[&ids[0]],
            NOW + 75_000
        ));
    }
    let direction = (
        (observer.0 - target.0) / 96.0,
        (observer.1 - target.1) / 96.0,
    );
    for (distance, expected) in [(64.0, true), (64.01, false)] {
        place(
            &mut game,
            1,
            (
                target.0 + direction.0 * distance,
                target.1 + direction.1 * distance,
            ),
        );
        sync_room_positions(&game, &arena).await;
        let room = arena.read().await;
        assert_eq!(
            super::super::visible_to(&state, &room, &ids[1], &room.players[&ids[0]], NOW + 75_000),
            expected
        );
    }

    let same_bush = terrain_rays(map, 2)
        .into_iter()
        .find(|ray| {
            let bush = terrain(map, "bui", ray[0]);
            bush != 0
                && ray.iter().all(|index| {
                    walkable(map, *index)
                        && terrain(map, "nhin", *index) != 1
                        && terrain(map, "bui", *index) == bush
                })
        })
        .expect("public map has connected tall grass wider than the close-reveal radius");
    place(&mut game, 0, tile_center(map, same_bush[0]));
    place(&mut game, 1, tile_center(map, *same_bush.last().unwrap()));
    sync_room_positions(&game, &arena).await;
    {
        let room = arena.read().await;
        assert!(super::super::visible_to(
            &state,
            &room,
            &ids[1],
            &room.players[&ids[0]],
            NOW + 20_000
        ));
    }

    let wall = (2..=5)
        .find_map(|steps| {
            terrain_rays(map, steps).into_iter().find(|ray| {
                walkable(map, ray[0])
                    && walkable(map, *ray.last().unwrap())
                    && terrain(map, "bui", ray[0]) == 0
                    && terrain(map, "bui", *ray.last().unwrap()) == 0
                    && ray[1..ray.len() - 1]
                        .iter()
                        .any(|index| terrain(map, "nhin", *index) == 1)
            })
        })
        .expect("public solid terrain separates two nearby walkable positions");
    place(&mut game, 0, tile_center(map, wall[0]));
    place(&mut game, 1, tile_center(map, *wall.last().unwrap()));
    sync_room_positions(&game, &arena).await;
    let room = arena.read().await;
    assert!(!super::super::visible_to(
        &state,
        &room,
        &ids[1],
        &room.players[&ids[0]],
        NOW + 20_000
    ));
}

#[tokio::test]
async fn tam_ma_environment_visibility_is_recipient_scoped_and_preserves_basic_and_ghost_rules() {
    let (state, mut game, arena, ids) = quest_match_fixture();
    let point = open_corridor(&state);
    game.advanced = true;
    place(&mut game, 1, point);
    place(&mut game, 0, (point.0 + 150.0, point.1));
    sync_room_positions(&game, &arena).await;
    mark_room(&state, &mut game).await;
    {
        let room = arena.read().await;
        let target = &room.players[&ids[0]];
        assert!(super::super::visible_to(
            &state,
            &room,
            &ids[1],
            target,
            NOW + 20_000
        ));
        assert!(!super::super::visible_to(
            &state,
            &room,
            &ids[1],
            target,
            NOW + 150_000
        ));
        assert!(super::super::visible_to(
            &state,
            &room,
            &ids[0],
            target,
            NOW + 150_000
        ));
        assert!(!super::super::visible_to(
            &state,
            &room,
            "not_admitted",
            target,
            NOW + 150_000
        ));
    }
    game.advanced = false;
    mark_room(&state, &mut game).await;
    {
        let room = arena.read().await;
        assert!(super::super::visible_to(
            &state,
            &room,
            &ids[1],
            &room.players[&ids[0]],
            NOW + 150_000
        ));
    }
    game.advanced = true;
    game.members[1].alive = false;
    mark_room(&state, &mut game).await;
    {
        let room = arena.read().await;
        assert!(super::super::visible_to(
            &state,
            &room,
            &ids[1],
            &room.players[&ids[0]],
            NOW + 150_000
        ));
    }
    game.members[0].alive = false;
    mark_room(&state, &mut game).await;
    let room = arena.read().await;
    assert!(!super::super::visible_to(
        &state,
        &room,
        &ids[2],
        &room.players[&ids[0]],
        NOW + 20_000
    ));
}
