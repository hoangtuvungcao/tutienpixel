use super::*;
use crate::{config::ServerConfig, state::test_support};
use tokio::sync::mpsc::UnboundedReceiver;

async fn fixture(count: usize) -> (Arc<AppState>, Vec<String>, Vec<UnboundedReceiver<String>>) {
    let state = test_support::state();
    let room = state.get_or_create_room("mieu_hoang", 1);
    let map = state.find_map_def("mieu_hoang").unwrap();
    let npc = map["props"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "nu_tu_mieu_hoang")
        .unwrap();
    let mut ids = Vec::new();
    let mut receivers = Vec::new();
    for index in 0..count {
        let account =
            state.create_or_get_guest(&format!("Recruit{index}"), &ServerConfig::default());
        let mut p = test_support::player(&state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id;
        p.name = format!("Recruit {index}");
        p.map_id = "mieu_hoang".into();
        p.khu = 1;
        p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
        p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
        p.save["realm"] = json!("luyen_khi_7");
        p.save["stones"] = json!(1000);
        p.last_combat_ms = 0;
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        ids.push(p.id.clone());
        receivers.push(rx);
        state
            .online_users
            .insert(p.id.clone(), ("mieu_hoang".into(), 1));
        room.write().await.players.insert(p.id.clone(), p);
    }
    (state, ids, receivers)
}

fn packets(receiver: &mut UnboundedReceiver<String>) -> Vec<Value> {
    let mut result = Vec::new();
    while let Ok(packet) = receiver.try_recv() {
        result.push(serde_json::from_str(&packet).unwrap());
    }
    result
}

async fn post(state: &Arc<AppState>, id: &str, dungeon: &str) -> String {
    handle_party(state, id, &json!({"act":"tuyen","dungeonId":dungeon})).await;
    state
        .parties
        .lock()
        .await
        .recruitment
        .keys()
        .next()
        .unwrap()
        .clone()
}

#[tokio::test]
async fn party_recruitment_public_cards_join_real_roster_for_both_dungeons() {
    for dungeon in ["yen_lang_son", "rung_mang_xa"] {
        let (state, ids, mut rx) = fixture(2).await;
        let card = post(&state, &ids[0], dungeon).await;
        let published = packets(&mut rx[1]);
        let packet = published.iter().find(|p| p["op"] == "world_chat").unwrap();
        assert_eq!(packet["tuyen"]["id"], card);
        assert!(packet["tuyen"]["het"].as_i64().unwrap() > AppState::now_ms());
        handle_party(
            &state,
            &ids[1],
            &json!({"act":"vao_tuyen","inviteId":card,"leaderId":"forged","partyId":"forged"}),
        )
        .await;
        let registry = state.parties.lock().await;
        let party_id = &registry.membership[&ids[0]];
        assert_eq!(registry.membership.get(&ids[1]), Some(party_id));
        assert_eq!(registry.parties[party_id].members, ids);
        assert_eq!(registry.parties[party_id].leader, ids[0]);
        drop(registry);
        let room = state.get_or_create_room("mieu_hoang", 1);
        let room = room.read().await;
        assert_eq!(
            room.players[&ids[0]].party_id,
            room.players[&ids[1]].party_id
        );
        assert_eq!(room.players[&ids[1]].save["stones"], 1000);
        assert!(packets(&mut rx[1])
            .iter()
            .any(|p| p["act"] == "state" && p["members"].as_array().is_some_and(|m| m.len() == 2)));
    }
}

#[tokio::test]
async fn party_recruitment_rejects_forged_expired_and_ineligible_members_without_spending() {
    let (state, ids, _) = fixture(3).await;
    let card = post(&state, &ids[0], "yen_lang_son").await;
    handle_party(
        &state,
        &ids[1],
        &json!({"act":"vao_tuyen","inviteId":"invented"}),
    )
    .await;
    assert!(!state.parties.lock().await.membership.contains_key(&ids[1]));
    let room = state.get_or_create_room("mieu_hoang", 1);
    room.write().await.players.get_mut(&ids[1]).unwrap().save["realm"] = json!("luyen_khi_6");
    handle_party(&state, &ids[1], &json!({"act":"vao_tuyen","inviteId":card})).await;
    assert!(!state.parties.lock().await.membership.contains_key(&ids[1]));
    state
        .parties
        .lock()
        .await
        .recruitment
        .get_mut(&card)
        .unwrap()
        .expires = AppState::now_ms() - 1;
    handle_party(&state, &ids[2], &json!({"act":"vao_tuyen","inviteId":card})).await;
    assert!(!state.parties.lock().await.membership.contains_key(&ids[2]));
    for id in &ids {
        assert_eq!(room.read().await.players[id].save["stones"], 1000);
    }
}

#[tokio::test]
async fn party_recruitment_enforces_six_unique_members_and_invalidates_promoted_leader_card() {
    let (state, ids, _) = fixture(7).await;
    let card = post(&state, &ids[0], "yen_lang_son").await;
    for id in &ids[1..6] {
        handle_party(&state, id, &json!({"act":"vao_tuyen","inviteId":card})).await;
        handle_party(&state, id, &json!({"act":"vao_tuyen","inviteId":card})).await;
    }
    handle_party(&state, &ids[6], &json!({"act":"vao_tuyen","inviteId":card})).await;
    let mut registry = state.parties.lock().await;
    let party_id = registry.membership[&ids[0]].clone();
    assert_eq!(registry.parties[&party_id].members.len(), 6);
    assert!(!registry.membership.contains_key(&ids[6]));
    assert!(!registry.recruitment.contains_key(&card));
    registry.parties.get_mut(&party_id).unwrap().members.pop();
    registry.membership.remove(&ids[5]);
    registry.last_recruitment.remove(&ids[0]);
    drop(registry);
    let old_card = post(&state, &ids[0], "yen_lang_son").await;
    handle_party(&state, &ids[0], &json!({"act":"promote","memberId":ids[1]})).await;
    handle_party(
        &state,
        &ids[6],
        &json!({"act":"vao_tuyen","inviteId":old_card}),
    )
    .await;
    let registry = state.parties.lock().await;
    assert_eq!(registry.parties[&party_id].leader, ids[1]);
    assert!(!registry.membership.contains_key(&ids[6]));
    assert!(!registry.recruitment.contains_key(&old_card));
}

#[tokio::test]
async fn party_recruitment_invalid_dungeon_never_falls_back_and_huyet_solo_is_native() {
    let (state, ids, _) = fixture(1).await;
    let room = state.get_or_create_room("mieu_hoang", 1);
    let before = room.read().await.players[&ids[0]].persisted_save();
    for act in ["tuyen", "enter_dungeon"] {
        handle_party(&state, &ids[0], &json!({"act":act,"dungeonId":"unknown"})).await;
        assert_eq!(room.read().await.players[&ids[0]].persisted_save(), before);
        assert!(state.parties.lock().await.membership.is_empty());
    }
    handle_party(
        &state,
        &ids[0],
        &json!({"act":"enter_dungeon","dungeonId":"rung_mang_xa"}),
    )
    .await;
    let room = room.read().await;
    let p = &room.players[&ids[0]];
    assert_eq!(p.save["svActivity"]["nativeHuyetXich"], true);
    assert_eq!(p.save["svActivity"]["pendingWarp"]["mapId"], "rung_mang_xa");
    assert_eq!(p.save["stones"], 900);
    assert_eq!(p.save["flags"]["huyetSacCount"], 1);
}
