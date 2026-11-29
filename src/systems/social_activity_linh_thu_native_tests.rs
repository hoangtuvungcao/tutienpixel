use super::*;
use crate::state::{test_support, ConnectionMetadata, SectRecord};
use std::sync::Arc;

const AT: i64 = 1_800_000_000_000;
async fn fixture(guilds: usize, each: usize) -> (Arc<AppState>, MapRoom, Vec<String>, i64) {
    let state = test_support::state();
    let mut room = state.get_or_create_room("tan_vien", 1).read().await.clone();
    let now = calendar(AT)["moDangKyLuc"].as_i64().unwrap() + 1;
    let mut ids = Vec::new();
    for g in 0..guilds {
        let guild = format!("lt-guild-{g}");
        let mut members = Vec::new();
        for i in 0..each {
            let mut p = test_support::player(&state);
            p.id = format!("lt-real-{g}-{i}");
            p.user_id = p.id.clone();
            p.name = format!("Đồng môn {g}-{i}");
            p.appearance["name"] = json!(p.name);
            p.save["realm"] = json!("luyen_khi_7");
            p.save["stones"] = json!(10000);
            p.save[SAVE] = Value::Null;
            p.map_id = room.map_id.clone();
            p.khu = room.khu;
            p.hp = 1000.0;
            p.hp_max = 1000.0;
            p.atk = 20.0;
            p.last_combat_ms = 0;
            p.invuln_until_ms = 0;
            super::super::super::transactions::enroll(&state, &p);
            state.connection_metadata.insert(
                p.id.clone(),
                ConnectionMetadata {
                    session_id: format!("session-{}", p.id),
                    peer_ip: format!("10.{}.0.{}", g + 1, i + 1).parse().unwrap(),
                    protocol: 1,
                },
            );
            members.push(json!({"id":p.id,"chuc":if i==0{"tong_chu"}else{"thanh_vien"},"vaoLuc":now-AGE,"onlineCuoi":now}));
            ids.push(p.id.clone());
            room.players.insert(p.id.clone(), p);
        }
        state.sects.insert(
            guild.clone(),
            SectRecord {
                id: guild,
                ten: format!("Tông {g}"),
                phe: "chinh".into(),
                chu_id: ids[g * each].clone(),
                chu_ten: "Chủ".into(),
                cap: 1,
                quy: 0,
                thong_bao: String::new(),
                co: json!({"linhThu":{"hang":g+1}}),
                thanh_vien: members,
                don_xin: vec![],
            },
        );
    }
    (state, room, ids, now)
}
fn command(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    payload: Value,
    now: i64,
) -> Value {
    handle(state, room, id, "linhthu", action, &payload, now).unwrap()
}
fn register(state: &AppState, room: &mut MapRoom, ids: &[String], now: i64) {
    for id in ids {
        let out = command(state, room, id, "ghiDanh", json!({}), now);
        assert_eq!(out["ok"], true, "{out}");
    }
}
fn begin(state: &AppState, room: &mut MapRoom, ids: &[String], now: i64) -> i64 {
    register(state, room, ids, now);
    let lock = calendar(now)["khoaLuc"].as_i64().unwrap();
    tick(state, room, lock);
    let s = room.players[&ids[0]].save[SAVE].clone();
    assert_eq!(s["nativeLinhThu"], true);
    room.map_id = "linh_thu".into();
    room.khu = s["khu"].as_u64().unwrap() as u32;
    room.enemies.clear();
    room.loot.clear();
    room.social_runtime.clear();
    let mut players: Vec<_> = room.players.values().cloned().collect();
    for p in &mut players {
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        p.x = p.save[SAVE]["pendingWarp"]["tx"].as_f64().unwrap() * 32.0;
        p.y = p.save[SAVE]["pendingWarp"]["ty"].as_f64().unwrap() * 32.0;
        super::super::super::ack_activity_warp(p);
    }
    state
        .transact_players_state(&mut players, |_| (json!({"ok":true}), true))
        .unwrap();
    for p in players {
        room.players.insert(p.id.clone(), p);
    }
    let ready = lock + 30000;
    tick(state, room, ready);
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "battle");
    ready
}
fn mutate_match(state: &AppState, room: &mut MapRoom, id: &str, f: impl FnOnce(&mut Value)) {
    let seed = room.players[id].save[SAVE].clone();
    let mut r = load_registry(state, room, seed["registry"].as_str().unwrap()).unwrap();
    let mut s = r["matches"][seed["id"].as_str().unwrap()].clone();
    f(&mut s);
    let mut draft = crate::systems::combat::CombatDraft::new(room);
    store(&mut draft.room, &mut r, Some(&mut s));
    assert!(draft.publish(state, room, "test.linhthu.mutate"));
}

#[test]
fn linh_thu_native_calendar_matches_public_vietnam_windows() {
    let s = calendar(AT);
    let lock = s["khoaLuc"].as_i64().unwrap();
    assert!(matches!(
        ((lock + OFFSET).div_euclid(DAY) + 4).rem_euclid(7),
        2 | 6
    ));
    assert_eq!((lock + OFFSET).rem_euclid(DAY), 20 * 3600000 + 16 * 60000);
    assert_eq!(s["khoiLuc"], lock + 30000);
    assert_eq!(s["ketThucLuc"], lock + 930000);
    assert_eq!(s["hetCuaSoLuc"], lock + 990000);
    assert_eq!(calendar(lock - 960001)["giaiDoan"], "CHUA_MO");
    assert_eq!(calendar(lock - 960000)["giaiDoan"], "DANG_KY");
    assert_eq!(calendar(lock)["giaiDoan"], "CHUAN_BI");
    assert_eq!(calendar(lock + 30000)["giaiDoan"], "DANG_DAU");
}

#[tokio::test]
async fn linh_thu_native_registration_validates_age_real_ip_cap_window_and_rollback() {
    let (state, mut room, ids, now) = fixture(1, 5).await;
    let lock = calendar(now)["khoaLuc"].as_i64().unwrap();
    let ip = "192.0.2.1".parse().unwrap();
    for id in &ids {
        state.connection_metadata.get_mut(id).unwrap().peer_ip = ip;
    }
    assert_eq!(
        command(&state, &mut room, &ids[0], "ghiDanh", json!({}), now - 2)["ok"],
        false
    );
    state.sects.get_mut("lt-guild-0").unwrap().thanh_vien[0]["vaoLuc"] = json!(now - AGE + 1);
    assert_eq!(
        command(&state, &mut room, &ids[0], "ghiDanh", json!({}), now)["ok"],
        false
    );
    state.sects.get_mut("lt-guild-0").unwrap().thanh_vien[0]["vaoLuc"] = json!(now - AGE);
    register(&state, &mut room, &ids[..3], now);
    assert_eq!(
        room.players[&ids[0]].save["flags"]["linhThu"]["registration"]["registry"],
        registry_key(&calendar(now))
    );
    assert_ne!(room.players[&ids[0]].save[SAVE]["active"], true);
    assert_eq!(
        command(&state, &mut room, &ids[3], "ghiDanh", json!({}), now)["ok"],
        false
    );
    assert_eq!(
        command(&state, &mut room, &ids[1], "huy", json!({}), now + 1)["ok"],
        true
    );
    test_support::fail_writes(&state, true);
    assert_eq!(
        command(&state, &mut room, &ids[3], "ghiDanh", json!({}), now + 2)["ok"],
        false
    );
    test_support::fail_writes(&state, false);
    assert!(state
        .runtime_document(&registry_key(&calendar(now)))
        .unwrap()["entries"][&ids[3]]
        .is_null());
    assert!(room.players[&ids[3]].save["flags"]["linhThu"]["registration"].is_null());
    assert_eq!(
        command(&state, &mut room, &ids[3], "ghiDanh", json!({}), lock)["ok"],
        false,
        "stored calendar phase must not allow late registration"
    );
    let st = status(&state, &room, &room.players[&ids[0]], now);
    assert_eq!(st["tong"]["id"], "lt-guild-0");
    assert_eq!(st["doiHinh"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn linh_thu_native_requires_three_real_players_and_pairs_odd_guild_priority() {
    let (state, mut room, ids, now) = fixture(3, 3).await;
    register(&state, &mut room, &ids, now);
    let lock = calendar(now)["khoaLuc"].as_i64().unwrap();
    tick(&state, &mut room, lock);
    let r = state
        .runtime_document(&registry_key(&calendar(now)))
        .unwrap();
    assert_eq!(r["matches"].as_object().unwrap().len(), 1);
    let s = r["matches"].as_object().unwrap().values().next().unwrap();
    assert_eq!(s["teams"][0]["guildId"], "lt-guild-0");
    assert_eq!(s["teams"][1]["guildId"], "lt-guild-1");
    assert_eq!(s["roster"].as_array().unwrap().len(), 6);
    assert_eq!(r["entries"][&ids[6]]["reason"], "khong_duoc_chon");
    assert_eq!(
        state.sects.get("lt-guild-2").unwrap().co["linhThu"]["uuTien"],
        true
    );
    let (state, mut room, ids, now) = fixture(2, 2).await;
    register(&state, &mut room, &ids, now);
    tick(
        &state,
        &mut room,
        calendar(now)["khoaLuc"].as_i64().unwrap(),
    );
    let r = state
        .runtime_document(&registry_key(&calendar(now)))
        .unwrap();
    assert!(r["matches"].as_object().unwrap().is_empty());
    assert_eq!(r["entries"][&ids[0]]["reason"], "thieu_nguoi");
}

#[tokio::test]
async fn linh_thu_native_freeze_rechecks_rejoined_members_and_other_live_modes() {
    let (state, mut room, ids, now) = fixture(2, 6).await;
    register(&state, &mut room, &ids, now);
    let lock = calendar(now)["khoaLuc"].as_i64().unwrap();
    state.sects.get_mut("lt-guild-0").unwrap().thanh_vien[0]["vaoLuc"] = json!(lock - AGE + 1);
    room.players
        .get_mut(&ids[1])
        .unwrap()
        .skill_ready_at
        .insert("_tournament".into(), lock);
    room.players.get_mut(&ids[2]).unwrap().save["svChienBang"] = json!({"id":"ladder"});
    room.players.get_mut(&ids[3]).unwrap().save["svVanTieu"] = json!({"id":"convoy"});
    tick(&state, &mut room, lock);
    let r = state
        .runtime_document(&registry_key(&calendar(now)))
        .unwrap();
    assert!(r["matches"].as_object().unwrap().is_empty());
    assert_eq!(r["entries"][&ids[0]]["reason"], "doi_tong");
    for id in &ids[1..4] {
        assert_eq!(r["entries"][id]["reason"], "ban");
    }
    for id in &ids[4..6] {
        assert_eq!(r["entries"][id]["reason"], "thieu_nguoi");
    }
}

#[tokio::test]
async fn linh_thu_native_offline_clones_are_actual_recent_accounts_without_personal_rewards() {
    let (state, mut room, ids, now) = fixture(2, 3).await;
    for i in 0..12 {
        let mut p = test_support::player(&state);
        p.id = format!("lt-offline-{i:02}");
        p.user_id = p.id.clone();
        p.save["realm"] = json!("luyen_khi_7");
        p.appearance["name"] = json!(format!("Phân thân {i}"));
        super::super::super::transactions::enroll(&state, &p);
        state
            .sects
            .get_mut("lt-guild-0")
            .unwrap()
            .thanh_vien
            .push(json!({"id":p.id,"vaoLuc":now-AGE,"onlineCuoi":now-i*1000}));
    }
    let ready = begin(&state, &mut room, &ids, now);
    let s = &room.players[&ids[0]].save[SAVE];
    let clones: Vec<_> = s["roster"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["clone"] == true)
        .collect();
    assert_eq!(clones.len(), 10);
    assert_eq!(clones[0]["owner"], "lt-offline-00");
    assert!(room
        .enemies
        .values()
        .all(|e| e.enemy_type == "lt_phan_than"));
    assert_eq!(room.enemies.len(), 10);
    let clone_id = clones[0]["id"].as_str().unwrap();
    assert_eq!(reward_rows(s, clone_id).0, "afk");
    assert!(
        enemy_snapshot(&room, room.enemies.values().next().unwrap()).unwrap()["appearance"]
            .is_object()
    );
    assert_eq!(
        command(&state, &mut room, &ids[0], "roi", json!({}), ready + 1)["ok"],
        false
    );
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[0],
            "hoiSinh",
            json!({"bia":false}),
            ready + 1
        )["ok"],
        true
    );
    assert_eq!(room.players[&ids[0]].save[SAVE]["roster"][0]["bia"], false);
}

#[tokio::test]
async fn linh_thu_native_late_lock_cancels_and_training_is_explicit() {
    let (state, mut room, ids, now) = fixture(2, 3).await;
    assert!(handle(
        &state,
        &mut room,
        &ids[0],
        "linhthu",
        "vao",
        &json!({"training":true}),
        now
    )
    .is_none());
    register(&state, &mut room, &ids, now);
    let lock = calendar(now)["khoaLuc"].as_i64().unwrap();
    tick(&state, &mut room, lock + 120001);
    let r = state
        .runtime_document(&registry_key(&calendar(now)))
        .unwrap();
    assert!(r["matches"].as_object().unwrap().is_empty());
    assert_eq!(r["entries"][&ids[0]]["reason"], "qua_gio");
    assert!(room.players.values().all(|p| p.save[SAVE].is_null()));
}

#[tokio::test]
async fn linh_thu_native_real_pvp_records_canonical_kill_and_rejects_stale_save() {
    let (state, mut room, ids, now) = fixture(2, 3).await;
    let ready = begin(&state, &mut room, &ids, now);
    let a = &ids[0];
    let b = &ids[3];
    assert_eq!(pvp(&room, a, b, ready + 3001), Some(true));
    assert_eq!(allied(&room.players[a], &room.players[&ids[1]]), Some(true));
    assert_eq!(allied(&room.players[a], &room.players[b]), Some(false));
    {
        let p = room.players.get_mut(a).unwrap();
        p.x = 1300.0;
        p.y = 400.0;
    }
    {
        let p = room.players.get_mut(b).unwrap();
        p.x = 1310.0;
        p.y = 400.0;
        p.hp = 10.0;
        p.bp = 0.0;
        p.invuln_until_ms = 0;
    }
    let mut draft = crate::systems::combat::CombatDraft::new(&room);
    crate::systems::combat::damage_player_with_passives(
        &state,
        &mut draft.room,
        a,
        b,
        50.0,
        ready + 3001,
        false,
    );
    assert!(draft.publish(&state, &mut room, "test.linhthu.pvp"));
    let seed = &room.players[a].save[SAVE];
    let r = state
        .runtime_document(seed["registry"].as_str().unwrap())
        .unwrap();
    let s = &r["matches"][seed["id"].as_str().unwrap()];
    assert_eq!(member(s, a).unwrap()["stats"]["ha"], 1.0);
    assert_eq!(s["scores"][0], 5);
    assert!(member(s, b).unwrap()["respawnAt"].as_i64().unwrap() > ready + 3001);
    let before = room.players[a].save.clone();
    test_support::fail_writes(&state, true);
    let out = command(
        &state,
        &mut room,
        a,
        "hoiSinh",
        json!({"bia":false}),
        ready + 3002,
    );
    assert_eq!(out["ok"], false);
    assert_eq!(room.players[a].save, before);
    test_support::fail_writes(&state, false);
}

#[tokio::test]
async fn linh_thu_native_rewards_are_bound_exact_atomic_and_never_recredited_after_pointer_change()
{
    let (state, mut room, ids, now) = fixture(2, 3).await;
    let ready = begin(&state, &mut room, &ids, now);
    let id = &ids[0];
    mutate_match(&state, &mut room, id, |s| {
        s["done"] = json!(true);
        s["winner"] = json!(0);
        s["reason"] = json!("het_gio");
        s["roster"][0]["stats"]["giuMs"] = json!(30000);
    });
    test_support::fail_writes(&state, true);
    tick(&state, &mut room, ready + 40000);
    assert_eq!(room.players[id].save["stones"], 10000);
    assert_eq!(state.sects.get("lt-guild-0").unwrap().quy, 0);
    test_support::fail_writes(&state, false);
    tick(&state, &mut room, ready + 40001);
    assert_eq!(room.players[id].save["stones"], 11500);
    assert_eq!(room.players[id].save["bag"]["chien_huan"], 10);
    assert_eq!(room.players[id].save["bound"]["phu_thanh_tam"], 3);
    assert_eq!(room.players[id].save["bound"]["phu_kim_o"], 1);
    assert_eq!(state.sects.get("lt-guild-0").unwrap().quy, 10000);
    assert_eq!(state.sects.get("lt-guild-1").unwrap().quy, 0);
    assert_eq!(
        state.sects.get("lt-guild-0").unwrap().co["linhThu"]["thang"],
        1
    );
    assert_eq!(
        state.sects.get("lt-guild-1").unwrap().co["linhThu"]["thua"],
        1
    );
    assert_eq!(
        state.sects.get("lt-guild-0").unwrap().co["lichSu"][0]["viec"],
        "linh_thu"
    );
    let run = room.players[id].save[SAVE]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(claimed(&room.players[id].save, &run));
    assert_eq!(
        command(&state, &mut room, id, "nhan", json!({}), ready + 40002)["ok"],
        true
    );
    assert_eq!(room.players[id].save["stones"], 11500);
    tick(&state, &mut room, ready + 85001);
    assert_eq!(room.players[id].save[SAVE]["active"], false);
    room.players.get_mut(id).unwrap().save[SAVE] = json!({"kind":"tamlo","active":true});
    let original = room.players[id].save[SAVE].clone();
    tick(&state, &mut room, ready + 85002);
    assert_eq!(room.players[id].save[SAVE], original);
    assert_eq!(state.sects.get("lt-guild-0").unwrap().quy, 10000);
    assert_eq!(
        state.sects.get("lt-guild-0").unwrap().co["linhThu"]["thang"],
        1
    );
}

#[tokio::test]
async fn linh_thu_native_reconnect_recovers_new_assignment_without_overwriting_busy_or_claimed_run()
{
    let (state, mut room, ids, now) = fixture(2, 3).await;
    let ready = begin(&state, &mut room, &ids, now);
    let id = &ids[0];
    let mut save = room.players[id].save.clone();
    save[SAVE] = Value::Null;
    recover_save(&state, &mut save, id, ready + 1);
    assert_eq!(save[SAVE]["nativeLinhThu"], true);
    assert_eq!(save[SAVE]["active"], true);
    assert_eq!(save[SAVE]["pendingWarp"]["mapId"], "linh_thu");
    let mut overdue = room.players[id].save.clone();
    let mut old = overdue[SAVE].clone();
    old["id"] = json!("lt:older:0");
    old["registry"] = json!("older-linh-thu-registry");
    old["done"] = json!(true);
    old["active"] = json!(false);
    old["rewarded"] = json!(true);
    state
        .save_runtime_document(
            "older-linh-thu-registry",
            &json!({"id":"older-linh-thu-registry","matches":{"lt:older:0":old}}),
        )
        .unwrap();
    overdue[SAVE] = old;
    overdue["flags"]["linhThu"]["claimed"]["lt:older:0"] = json!({"qua":[]});
    recover_save(&state, &mut overdue, id, ready + 15 * DAY);
    assert_eq!(overdue[SAVE]["nativeLinhThu"], true);
    assert_eq!(overdue[SAVE]["active"], true);
    assert_eq!(overdue[SAVE]["id"], save[SAVE]["id"]);
    assert_eq!(overdue[SAVE]["pendingWarp"]["mapId"], "bat_quai_thach_phan");
    save[SAVE] = json!({"kind":"tamlo","active":true});
    recover_save(&state, &mut save, id, ready + 1);
    assert_eq!(save[SAVE]["kind"], "tamlo");
    let mut missing = json!({"svActivity":{"kind":"linhthu","nativeLinhThu":true,"active":true,"registry":"missing-journal","id":"lost","return":{"mapId":"bat_quai_thach_phan","khu":1,"tx":13,"ty":20}}});
    recover_save(&state, &mut missing, "not-registered", ready + 1);
    assert_eq!(missing[SAVE]["active"], false);
    assert_eq!(missing[SAVE]["reason"], "tho_chet");
    assert_eq!(missing[SAVE]["pendingWarp"]["mapId"], "bat_quai_thach_phan");
    assert!(missing["flags"]["linhThu"].is_null());
}

#[tokio::test]
async fn linh_thu_native_full_item_stack_preserves_claim_and_returns_after_linger() {
    let (state, mut room, ids, now) = fixture(2, 3).await;
    let ready = begin(&state, &mut room, &ids, now);
    let id = &ids[0];
    mutate_match(&state, &mut room, id, |s| {
        s["done"] = json!(true);
        s["winner"] = json!(0);
        s["roster"][0]["stats"]["giuMs"] = json!(30000);
    });
    {
        let p = room.players.get_mut(id).unwrap();
        p.save["bag"]["phu_thanh_tam"] = json!(9999);
        state
            .transact_player_state(p, |_| (json!({"ok":true}), true))
            .unwrap();
    }
    tick(&state, &mut room, ready + 40000);
    assert_eq!(room.players[id].save["stones"], 10000);
    assert_eq!(room.players[id].save[SAVE]["rewarded"], false);
    assert_eq!(state.sects.get("lt-guild-0").unwrap().quy, 10000);
    tick(&state, &mut room, ready + 85000);
    assert_eq!(room.players[id].save[SAVE]["active"], true);
    assert_eq!(
        room.players[id].save[SAVE]["pendingWarp"]["mapId"],
        "bat_quai_thach_phan"
    );
    {
        let p = room.players.get_mut(id).unwrap();
        p.save["bag"]["phu_thanh_tam"] = json!(0);
        state
            .transact_player_state(p, |_| (json!({"ok":true}), true))
            .unwrap();
    }
    assert_eq!(
        command(&state, &mut room, id, "nhan", json!({}), ready + 85001)["ok"],
        true
    );
    tick(&state, &mut room, ready + 85002);
    assert_eq!(room.players[id].save["stones"], 11500);
    assert_eq!(room.players[id].save["bag"]["phu_thanh_tam"], 3);
    assert_eq!(room.players[id].save[SAVE]["active"], false);
    assert_eq!(state.sects.get("lt-guild-0").unwrap().quy, 10000);
}
