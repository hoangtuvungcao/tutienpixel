use super::*;
use crate::state::{test_support, SectRecord};
use std::sync::Arc;

const AT: i64 = 1_800_000_000_000;
async fn fixture(n: usize) -> (Arc<AppState>, MapRoom, Vec<String>) {
    let state = test_support::state();
    let map = state.find_map_def("bat_quai_thach_phan").unwrap();
    let npc = map["props"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "tong_mon_quan_su")
        .unwrap();
    let mut room = state
        .get_or_create_room("bat_quai_thach_phan", 1)
        .read()
        .await
        .clone();
    let mut ids = vec![];
    for i in 0..n {
        let mut p = test_support::player(&state);
        p.id = format!("ll-native-{i}");
        p.user_id = p.id.clone();
        p.name = format!("Đồng môn {i}");
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
        p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
        p.hp = 1000.0;
        p.hp_max = 1000.0;
        p.invuln_until_ms = 0;
        p.save["realm"] = json!("luyen_khi_7");
        p.save["stones"] = json!(10_000);
        p.save["exp"] = json!(0);
        p.save[SAVE] = Value::Null;
        super::super::super::transactions::enroll(&state, &p);
        ids.push(p.id.clone());
        room.players.insert(p.id.clone(), p);
    }
    state.sects.insert("ll-guild".into(),SectRecord{id:"ll-guild".into(),ten:"Lãm Làng Tông".into(),phe:"chinh".into(),chu_id:ids[0].clone(),chu_ten:"Tông Chủ".into(),cap:1,quy:0,thong_bao:String::new(),co:json!({"congHien":0}),thanh_vien:ids.iter().enumerate().map(|(i,id)|json!({"id":id,"chuc":if i==0{"tong_chu"}else{"truyen_nhan"},"congHien":0})).collect(),don_xin:vec![]});
    (state, room, ids)
}
fn command(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    action: &str,
    payload: Value,
    now: i64,
) -> Value {
    handle(state, room, id, "lamlang", action, &payload, now).unwrap()
}
fn open_join(state: &AppState, room: &mut MapRoom, ids: &[String]) {
    let r = command(state, room, &ids[0], "mo", json!({}), AT);
    assert_eq!(r["ok"], true, "{r}");
    for id in &ids[1..] {
        let r = command(state, room, id, "vao", json!({}), AT + 1);
        assert_eq!(r["ok"], true, "{r}");
    }
}
fn transport(state: &AppState, room: &mut MapRoom) {
    let s = room.players.values().find(|p| managed(p)).unwrap().save[SAVE].clone();
    room.map_id = "lam_lang".into();
    room.khu = s["khu"].as_u64().unwrap() as u32;
    room.enemies.clear();
    room.loot.clear();
    room.social_runtime.clear();
    let mut ps: Vec<_> = room.players.values().cloned().collect();
    for p in &mut ps {
        if !managed(p) {
            continue;
        }
        p.map_id = room.map_id.clone();
        p.khu = room.khu;
        p.x = 8.0 * 32.0;
        p.y = 20.0 * 32.0;
        super::super::super::ack_activity_warp(p);
    }
    state
        .transact_players_state(&mut ps, |_| (json!({"ok":true}), true))
        .unwrap();
    for p in ps {
        room.players.insert(p.id.clone(), p);
    }
}
fn begin(state: &AppState, room: &mut MapRoom, ids: &[String]) {
    open_join(state, room, ids);
    transport(state, room);
    tick(state, room, AT + GATHER);
    assert_eq!(room.players[&ids[0]].save[SAVE]["phase"], "song_tuyen");
}

#[tokio::test]
async fn lam_lang_native_invites_individuals_requires_role_npc_and_atomic_crossroom_capacity() {
    let (state, mut room, ids) = fixture(16).await;
    assert_eq!(
        command(&state, &mut room, &ids[1], "mo", json!({}), AT)["ok"],
        false
    );
    let x = room.players[&ids[0]].x;
    room.players.get_mut(&ids[0]).unwrap().x = 0.0;
    assert_eq!(
        command(&state, &mut room, &ids[0], "mo", json!({}), AT)["ok"],
        false
    );
    room.players.get_mut(&ids[0]).unwrap().x = x;
    let r = command(&state, &mut room, &ids[0], "mo", json!({}), AT);
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(
        room.players[&ids[1]].save[SAVE],
        Value::Null,
        "Opening never auto-admits guildmates"
    );
    assert_eq!(
        preview(&state, &room.players[&ids[1]], AT)["run"]["conNhan"],
        true
    );
    let mut other = state.get_or_create_room("tan_vien", 2).read().await.clone();
    let mut p = room.players.remove(&ids[1]).unwrap();
    p.map_id = other.map_id.clone();
    p.khu = 2;
    other.players.insert(p.id.clone(), p);
    assert_eq!(
        command(&state, &mut other, &ids[1], "vao", json!({}), AT + 1)["ok"],
        true
    );
    for id in &ids[2..15] {
        assert_eq!(
            command(&state, &mut room, id, "vao", json!({}), AT + 2)["ok"],
            true
        );
    }
    assert_eq!(
        command(&state, &mut room, &ids[15], "vao", json!({}), AT + 3)["ok"],
        false
    );
    assert_eq!(
        state.runtime_document(&key("ll-guild", day(AT))).unwrap()["members"]
            .as_array()
            .unwrap()
            .len(),
        15
    );
    assert_eq!(usage(&room.players[&ids[0]], "lamlang", AT), 0);
}

#[tokio::test]
async fn lam_lang_native_gather_cancellation_is_free_and_reopen_keeps_canonical_revision() {
    let (state, mut room, ids) = fixture(2).await;
    open_join(&state, &mut room, &ids);
    transport(&state, &mut room);
    tick(&state, &mut room, AT + GATHER);
    let before = state.runtime_document(&key("ll-guild", day(AT))).unwrap();
    assert_eq!(before["done"], true);
    assert_eq!(before["admitted"], false);
    for id in &ids {
        assert_eq!(usage(&room.players[id], "lamlang", AT), 0);
        assert_eq!(room.players[id].save["stones"], 10_000);
        assert_eq!(room.players[id].save[SAVE]["rewarded"], true);
    }
    tick(&state, &mut room, AT + GATHER + CLOSE);
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.map_id = "bat_quai_thach_phan".into();
    p.khu = 1;
    let map = state.find_map_def(&p.map_id).unwrap();
    let npc = map["props"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "tong_mon_quan_su")
        .unwrap();
    p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
    p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
    let r = command(
        &state,
        &mut room,
        &ids[0],
        "mo",
        json!({}),
        AT + GATHER + CLOSE + 1,
    );
    assert_eq!(r["ok"], true, "{r}");
    let after = state.runtime_document(&key("ll-guild", day(AT))).unwrap();
    assert!(after["revision"].as_u64() > before["revision"].as_u64());
    assert_ne!(after["khu"], before["khu"]);
}

#[tokio::test]
async fn lam_lang_native_admission_debits_once_allows_late_join_and_blocks_boss_or_abandon_reentry()
{
    let (state, mut room, ids) = fixture(5).await;
    begin(&state, &mut room, &ids[..3]);
    for id in &ids[..3] {
        assert_eq!(usage(&room.players[id], "lamlang", AT), 1);
    }
    assert_eq!(
        state.sects.get("ll-guild").unwrap().co["lamLang"]["day"],
        day(AT)
    );
    let r = command(
        &state,
        &mut room,
        &ids[3],
        "vao",
        json!({}),
        AT + GATHER + 1,
    );
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(usage(&room.players[&ids[3]], "lamlang", AT), 1);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[3],
            "roi",
            json!({}),
            AT + GATHER + 2
        )["ok"],
        true
    );
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[3],
            "vao",
            json!({}),
            AT + GATHER + 3
        )["ok"],
        false
    );
    assert_eq!(
        command(&state, &mut room, &ids[4], "vao", json!({}), AT + 420001)["ok"],
        false
    );
}

#[tokio::test]
async fn lam_lang_native_oaths_down_fate_three_lives_and_revive_are_durable() {
    let (state, mut room, ids) = fixture(3).await;
    begin(&state, &mut room, &ids);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[0],
            "the",
            json!({"id":"menh"}),
            AT + GATHER + 1
        )["ok"],
        true
    );
    let p = room.players.get_mut(&ids[0]).unwrap();
    p.downed = true;
    p.hp = 0.0;
    p.downed_until_ms = AT + GATHER + 5000;
    tick(&state, &mut room, AT + GATHER + 2);
    assert_eq!(room.players[&ids[0]].save[SAVE]["lives"], 2);
    assert_eq!(room.players[&ids[0]].save[SAVE]["menh"], 97.5);
    tick(&state, &mut room, AT + GATHER + 3);
    assert_eq!(room.players[&ids[0]].save[SAVE]["menh"], 97.5);
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[0],
            "hoiSinh",
            json!({}),
            AT + GATHER + 4
        )["ok"],
        false
    );
    assert_eq!(
        command(
            &state,
            &mut room,
            &ids[0],
            "hoiSinh",
            json!({}),
            AT + GATHER + 5000
        )["ok"],
        true
    );
    assert!(!room.players[&ids[0]].downed);
    let mut restored = state.accounts.get(&ids[0]).unwrap().save.clone();
    recover_save(&state, &mut restored, &ids[0], AT + GATHER + 5001);
    assert_eq!(restored[SAVE]["lives"], 2);
    assert_eq!(restored[SAVE]["oath"], "menh");
}

#[tokio::test]
async fn lam_lang_native_win_rewards_contribution_buff_and_close_are_atomic_and_once() {
    let (state, mut room, ids) = fixture(3).await;
    begin(&state, &mut room, &ids);
    let mut draft = crate::systems::combat::CombatDraft::new(&room);
    let mut s = latest(&state, &draft.room, &draft.room.players[&ids[0]].save[SAVE]);
    s["done"] = json!(true);
    s["won"] = json!(true);
    s["reason"] = json!("Hạ Tà Soái.");
    finish(&mut draft.room, &mut s, AT + GATHER + 1);
    revision_room(&mut draft.room, &mut s);
    assert!(draft.publish(&state, &mut room, "test.ll.finish"));
    tick(&state, &mut room, AT + GATHER + 2);
    for id in &ids {
        assert_eq!(room.players[id].save["stones"], 11500);
        assert_eq!(
            crate::systems::combat::bag_item_count(&room.players[id].save, "chien_huan"),
            20
        );
        assert_eq!(room.players[id].save[SAVE]["rewarded"], true);
        assert!(room.players[id].save[SAVE]["pendingWarp"].is_null());
    }
    let sect = state.sects.get("ll-guild").unwrap().clone();
    assert_eq!(sect.co["congHien"], 180);
    assert_eq!(sect.thanh_vien[0]["congHien"], 60);
    assert_eq!(
        exp_multiplier(&state, &room.players[&ids[0]], AT + GATHER + 2),
        1.05
    );
    assert_eq!(
        loot_multiplier(&state, &room.players[&ids[0]], AT + GATHER + 2),
        1.01
    );
    let saves: Vec<_> = ids.iter().map(|id| room.players[id].save.clone()).collect();
    tick(&state, &mut room, AT + GATHER + 3);
    for (i, id) in ids.iter().enumerate() {
        assert_eq!(room.players[id].save["stones"], saves[i]["stones"]);
    }
    assert_eq!(*state.sects.get("ll-guild").unwrap(), sect);
    tick(&state, &mut room, AT + GATHER + 1 + CLOSE);
    for id in &ids {
        assert_eq!(room.players[id].save[SAVE]["active"], false);
        assert_eq!(
            room.players[id].save[SAVE]["pendingWarp"]["mapId"],
            "bat_quai_thach_phan"
        );
    }
}

#[tokio::test]
async fn lam_lang_native_failed_storage_and_receipt_replay_do_not_publish_or_duplicate() {
    let (state, mut room, ids) = fixture(3).await;
    state
        .active_sessions
        .insert(ids[0].clone(), "ll-native-session".into());
    let before = room.players[&ids[0]].save.clone();
    test_support::fail_writes(&state, true);
    let r = command(&state, &mut room, &ids[0], "mo", json!({"rid":1}), AT);
    assert_eq!(r["ok"], false);
    assert_eq!(room.players[&ids[0]].save, before);
    assert!(state.runtime_document(&key("ll-guild", day(AT))).is_none());
    test_support::fail_writes(&state, false);
    let r = command(&state, &mut room, &ids[0], "mo", json!({"rid":1}), AT + 1);
    assert_eq!(r["ok"], true, "{r}");
    let before = state.runtime_document(&key("ll-guild", day(AT))).unwrap();
    assert_eq!(
        command(&state, &mut room, &ids[0], "mo", json!({"rid":1}), AT + 2),
        r
    );
    assert_eq!(
        state.runtime_document(&key("ll-guild", day(AT))).unwrap(),
        before
    );
    assert_eq!(
        command(&state, &mut room, &ids[0], "vao", json!({"rid":1}), AT + 3)["ok"],
        false
    );
}

#[tokio::test]
async fn lam_lang_native_real_public_prop_id_channel_hits_and_storage_rollback(){
    let(state,mut room,ids)=fixture(3).await;begin(&state,&mut room,&ids);let id=&ids[0];
    let s=room.players[id].save[SAVE].clone();let target=s["mobs"].as_array().unwrap().iter().find(|m|m["kind"]=="lam_lang_ta_tu").unwrap();let enemy=target["id"].as_str().unwrap().to_owned();
    {let p=room.players.get_mut(id).unwrap();p.x=target["x"].as_f64().unwrap();p.y=target["y"].as_f64().unwrap();}
    let hp=room.enemies[&enemy].hp;assert!(super::super::hit(&state,&mut room,id,&enemy,10.0,AT+GATHER+1));assert!((room.enemies[&enemy].hp-(hp-11.5)).abs()<1e-6);
    let before=room.players[id].save.clone();test_support::fail_writes(&state,true);assert!(super::super::hit(&state,&mut room,id,&enemy,10.0,AT+GATHER+2));assert_eq!(room.players[id].save,before);test_support::fail_writes(&state,false);
    let mut s=latest(&state,&room,&room.players[id].save[SAVE]);let node=s["objectives"][0].clone();let guards=node["guards"].as_array().unwrap().clone();for m in s["mobs"].as_array_mut().unwrap(){if guards.iter().any(|id|*id==m["id"]){m["dead"]=json!(true);m["hp"]=json!(0);}}
    let mut draft=crate::systems::combat::CombatDraft::new(&room);revision_room(&mut draft.room,&mut s);assert!(draft.publish(&state,&mut room,"test.ll.guards"));
    {let p=room.players.get_mut(id).unwrap();p.x=node["x"].as_f64().unwrap();p.y=node["y"].as_f64().unwrap();}
    let out=command(&state,&mut room,id,"moLao",json!({"propId":node["id"]}),AT+GATHER+3);assert_eq!(out["ok"],true,"{out}");assert_eq!(out["channel"],2000);
    assert_eq!(command(&state,&mut room,id,"moLao",json!({"propId":node["id"],"phase":"finish"}),AT+GATHER+2002)["ok"],false);
    assert_eq!(command(&state,&mut room,id,"moLao",json!({"propId":node["id"],"phase":"finish"}),AT+GATHER+2003)["ok"],true);assert_eq!(room.players[id].save[SAVE]["objectives"][0]["done"],true);
}
