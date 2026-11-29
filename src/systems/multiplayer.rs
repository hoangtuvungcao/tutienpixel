use crate::state::{AppState, MapRoom};
use crate::systems::combat::{
    add_stones, broadcast_room, knock_down_player, push_player_state, send_to_player,
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Default)]
pub struct PartyRegistry {
    parties: HashMap<String, Party>,
    membership: HashMap<String, String>,
    invites: HashMap<String, PartyInvite>,
    last_invite: HashMap<String, i64>,
    recruitment: HashMap<String, Recruitment>,
    last_recruitment: HashMap<String, i64>,
}

impl PartyRegistry {
    /// Read while holding the registry guard, so a trade cannot award a
    /// client-forged party or race a membership change.
    pub(crate) fn market_escort_members(&self, seller: &str) -> Vec<String> {
        let Some(key) = self.membership.get(seller) else { return Vec::new(); };
        let Some(party) = self.parties.get(key).filter(|party| party.id == *key && party.members.iter().any(|id| id == seller)) else { return Vec::new(); };
        let mut seen = HashSet::new();
        party.members.iter().filter(|id| self.membership.get(*id) == Some(key) && seen.insert((*id).clone())).take(6).cloned().collect()
    }
}

struct Party {
    id: String,
    leader: String,
    members: Vec<String>,
    revision: u64,
}

struct PartyInvite {
    from: String,
    to: String,
    party: String,
    expires: i64,
}

#[derive(Clone)]
struct Recruitment {
    leader: String,
    party: String,
    dungeon: String,
    expires: i64,
}

async fn recruitment_error(state: &AppState, id: &str, dungeon:&str, now: i64) -> Option<&'static str> {
    let Some((map, khu)) = state.online_users.get(id).map(|v| v.value().clone()) else {
        return Some("Đạo hữu đã rời mạng.");
    };
    let Some(room) = state.rooms.get(&format!("{map}:{khu}")).map(|v|v.value().clone()) else {
        return Some("Chưa xác nhận được bản đồ.");
    };
    let room = room.read().await;
    let Some(player) = room.players.get(id) else { return Some("Đạo hữu vừa đổi bản đồ."); };
    crate::systems::social_activities::party_recruitment_error(state, player, dungeon, now)
}

async fn player_info(state: &AppState, id: &str) -> Option<Value> {
    let (map, khu) = state.online_users.get(id)?.value().clone();
    let room = state.rooms.get(&format!("{map}:{khu}"))?.value().clone();
    let room = room.read().await;
    let p = room.players.get(id)?;
    Some(json!({"id":p.id,"name":p.name,"hp":p.hp,"hpMax":p.hp_max,
        "mp":p.mp,"mpMax":p.mp_max,"realm":p.save["realm"],"mapId":p.map_id,
        "khu":p.khu,"x":p.x,"y":p.y,"downed":p.downed,"online":true}))
}

async fn send(state: &AppState, id: &str, value: Value) {
    let Some((map, khu)) = state.online_users.get(id).map(|v| v.value().clone()) else {
        return;
    };
    let Some(room) = state
        .rooms
        .get(&format!("{map}:{khu}"))
        .map(|v| v.value().clone())
    else {
        return;
    };
    let room = room.read().await;
    if let Some(p) = room.players.get(id) {
        send_to_player(p, &value);
    }
}

async fn set_party(state: &AppState, id: &str, party: Option<&str>) {
    let Some((map, khu)) = state.online_users.get(id).map(|v| v.value().clone()) else {
        return;
    };
    let Some(room) = state
        .rooms
        .get(&format!("{map}:{khu}"))
        .map(|v| v.value().clone())
    else {
        return;
    };
    let mut room = room.write().await;
    if let Some(p) = room.players.get_mut(id) {
        p.party_id = party.map(str::to_string);
    }
}

async fn publish(state: &AppState, party: &Party) {
    let mut members = Vec::new();
    let mut active_run = Value::Null;
    for (order, id) in party.members.iter().enumerate() {
        if let Some(mut info) = player_info(state, id).await {
            info["order"] = json!(order);
            members.push(info);
        }
        if active_run.is_null() {
            if let Some((map, khu)) = state.online_users.get(id).map(|v|v.value().clone()) {
                if let Some(room) = state.rooms.get(&format!("{map}:{khu}")).map(|v|v.value().clone()) {
                    if let Some(p) = room.read().await.players.get(id) {
                        let a = &p.save["svActivity"];
                        if (a["kind"] == "yenlang"||a["nativeHuyetXich"]==true) && a["active"] == true && a["end"].as_i64().unwrap_or(0) > AppState::now_ms() {
                            active_run = a["id"].clone();
                        }
                    }
                }
            }
        }
    }
    let packet = json!({"op":"party","act":"state","partyId":party.id,
        "leaderId":party.leader,"revision":party.revision,"members":members,"activeRunId":active_run});
    for id in &party.members {
        send(state, id, packet.clone()).await;
    }
}

fn sect_huyet_roster(
    state: &AppState,
    registry: &PartyRegistry,
    room: &MapRoom,
    entrant: &str,
) -> Option<(String, Vec<String>)> {
    let map = state.find_map_def(&room.map_id)?;
    if map["huyetSac"] != true || map["scope"] != "party" {
        return None;
    }
    let needed = state.world_data["Sect"]["HUYET_SAC_TO_DOI"]
        .as_u64()
        .filter(|n| *n > 0)? as usize;
    let party_id = registry.membership.get(entrant)?;
    let party = registry.parties.get(party_id)?;
    if &party.id != party_id {
        return None;
    }
    let mut seen = HashSet::new();
    let members: Vec<_> = party
        .members
        .iter()
        .filter(|id| seen.insert(id.as_str()))
        .filter(|id| registry.membership.get(id.as_str()) == Some(party_id))
        .filter(|id| {
            state
                .online_users
                .get(id.as_str())
                .is_some_and(|loc| loc.0 == room.map_id && loc.1 == room.khu)
        })
        .filter(|id| {
            room.players.get(id.as_str()).is_some_and(|p| {
                p.id == **id
                    && p.map_id == room.map_id
                    && p.khu == room.khu
                    && !p.downed
                    && p.hp.is_finite()
                    && p.hp > 0.0
            })
        })
        .cloned()
        .collect();
    if members.len() < needed || !members.iter().any(|id| id == entrant) {
        return None;
    }
    Some((party_id.clone(), members))
}

/// Call after a real server-authorized insertion into the destination room,
/// with every room/party/market guard released. Lock order is deliberately
/// market -> party -> room, matching party operations and durable sect writes.
/// This records the public four-person entry task, not dungeon completion.
pub async fn record_sect_huyet_entry(
    state: &Arc<AppState>,
    destination: &Arc<tokio::sync::RwLock<MapRoom>>,
    entrant: &str,
) -> usize {
    // Ordinary spawn/map/khu transitions never need the global transaction or
    // party locks. Recheck the actual destination and roster after locking.
    let Some((map, _)) = state
        .online_users
        .get(entrant)
        .map(|loc| loc.value().clone())
    else {
        return 0;
    };
    if !state
        .find_map_def(&map)
        .is_some_and(|map| map["huyetSac"] == true && map["scope"] == "party")
    {
        return 0;
    }
    let _market = state.market_lock.lock().await;
    let registry = state.parties.lock().await;
    let mut room = destination.write().await;
    let registered_room = state
        .rooms
        .get(&format!("{}:{}", room.map_id, room.khu))
        .map(|room| room.value().clone());
    if !registered_room.is_some_and(|room| Arc::ptr_eq(&room, destination)) {
        return 0;
    }
    let Some((party, members)) = sect_huyet_roster(state, &registry, &room, entrant) else {
        return 0;
    };
    let now = AppState::now_ms();
    let mut advanced = 0;
    for id in &members {
        let Some(player) = room.players.get_mut(id) else {
            continue;
        };
        match state.record_sect_huyet_progress(player, &party, &members, now) {
            Ok(true) => advanced += 1,
            Ok(false) => {}
            Err(error) => {
                tracing::error!(%error, player_id = id, "Cannot persist verified Huyet Sac task entry");
            }
        }
    }
    advanced
}

pub async fn handle_party(state: &Arc<AppState>, id: &str, msg: &Value) {
    let Some(me) = player_info(state, id).await else {
        return;
    };
    let act = msg["act"].as_str().unwrap_or("");
    let now = AppState::now_ms();
    let _market = if matches!(act, "enter_dungeon" | "leave_dungeon" | "huyet_harvest") {
        Some(state.market_lock.lock().await)
    } else { None };
    let mut registry = state.parties.lock().await;
    registry.recruitment.retain(|_, post| post.expires > now);
    let expired: Vec<_> = registry
        .invites
        .iter()
        .filter(|(_, v)| v.expires <= now)
        .map(|(key, v)| (key.clone(), v.from.clone(), v.to.clone()))
        .collect();
    for (key, from, to) in expired {
        registry.invites.remove(&key);
        for peer in [from, to] {
            send(
                state,
                &peer,
                json!({"op":"party","act":"invite_closed","inviteId":key,"why":"expired"}),
            )
            .await;
        }
    }
    let outcome: Result<(), &str> = match act {
        "tuyen" => {
            let dungeon = msg["dungeonId"].as_str().unwrap_or("");
            if !["yen_lang_son","rung_mang_xa"].contains(&dungeon) {
                Err("Bí cảnh này chưa có lời mời tuyển đội.")
            } else if let Some(why) = recruitment_error(state, id, dungeon, now).await {
                Err(why)
            } else if now.saturating_sub(registry.last_recruitment.get(id).copied().unwrap_or(0)) < 15_000 {
                Err("Chờ 15 giây trước khi đăng lời mời tiếp.")
            } else {
                let party_id = registry.membership.get(id).cloned().unwrap_or_else(||format!("pt_{}", Uuid::new_v4().simple()));
                if registry.parties.get(&party_id).is_some_and(|p|p.leader != id || p.members.len() >= 6) {
                    Err("Chỉ đội trưởng được tuyển; tổ đội tối đa 6 người.")
                } else {
                    if !registry.parties.contains_key(&party_id) {
                        registry.parties.insert(party_id.clone(), Party { id:party_id.clone(), leader:id.into(), members:vec![id.into()], revision:1 });
                        registry.membership.insert(id.into(), party_id.clone());
                        set_party(state, id, Some(&party_id)).await;
                    }
                    registry.recruitment.retain(|_,p|p.party != party_id);
                    let invitation = Uuid::new_v4().simple().to_string();
                    let expires = now + 120_000;
                    registry.recruitment.insert(invitation.clone(), Recruitment { leader:id.into(), party:party_id.clone(), dungeon:dungeon.into(), expires });
                    registry.last_recruitment.insert(id.into(), now);
                    let packet = json!({"op":"world_chat","id":id,"name":me["name"],"text":if dungeon=="yen_lang_son"{"Mời đạo hữu từ Luyện Khí tầng 7 lập đội vào Yên Lãng Sơn (2–6 người, miễn phí)."}else{"Mời đạo hữu từ Luyện Khí tầng 7 lập đội vào Huyết Xích Cấm Địa (1–6 người)."},"tuyen":{"id":invitation,"het":expires}});
                    let rooms:Vec<_> = state.rooms.iter().map(|r|r.value().clone()).collect();
                    for room in rooms { let room=room.read().await; broadcast_room(&room, &packet); }
                    publish(state, &registry.parties[&party_id]).await;
                    Ok(())
                }
            }
        }
        "vao_tuyen" => {
            let invitation = msg["inviteId"].as_str().unwrap_or("");
            if registry.membership.contains_key(id) {
                Err("Ngươi đã có tổ đội.")
            } else if let Some(post) = registry.recruitment.get(invitation).cloned() {
                let party_id = post.party.clone();
                let leader = post.leader.clone();
                if post.expires <= now || !["yen_lang_son","rung_mang_xa"].contains(&post.dungeon.as_str()) || !registry.parties.get(&party_id).is_some_and(|p|p.leader == leader && p.members.len() < 6 && registry.membership.get(&leader) == Some(&party_id)) {
                    registry.recruitment.remove(invitation);
                    Err("Lời mời đã hết hiệu lực hoặc tổ đội đã đủ người.")
                } else if let Some(why) = recruitment_error(state, id, &post.dungeon, now).await {
                    Err(why)
                } else if let Some(why) = recruitment_error(state, &leader, &post.dungeon, now).await {
                    Err(why)
                } else {
                    registry.membership.insert(id.into(), party_id.clone());
                    let party = registry.parties.get_mut(&party_id).unwrap();
                    party.members.push(id.into());
                    party.revision += 1;
                    set_party(state, id, Some(&party_id)).await;
                    publish(state, party).await;
                    for member in &party.members {
                        send(state, member, json!({"op":"party","act":"joined","id":id,"name":me["name"]})).await;
                    }
                    if party.members.len() >= 6 { registry.recruitment.retain(|_,p|p.party != party_id); }
                    Ok(())
                }
            } else {
                Err("Lời mời tuyển đội đã hết hiệu lực.")
            }
        }
        "enter_dungeon" => {
            let dungeon = msg["dungeonId"].as_str().unwrap_or("");
            if dungeon == "yen_lang_son" {
                let result = enter_yen_lang(state, &registry, id, now).await;
                if let Err(why) = result { send(state, id, json!({"op":"party","act":"deny","why":why})).await; }
                return;
            }
            if dungeon != "rung_mang_xa" {
                send(state, id, json!({"op":"party","act":"deny","why":"Không có bí cảnh này."})).await;
                return;
            }
            if !registry.membership.contains_key(id){
                let party_id=format!("pt_{}",Uuid::new_v4().simple());
                registry.parties.insert(party_id.clone(),Party{id:party_id.clone(),leader:id.into(),members:vec![id.into()],revision:1});
                registry.membership.insert(id.into(),party_id.clone());set_party(state,id,Some(&party_id)).await;
            }
            let party = registry
                .membership
                .get(id)
                .and_then(|key| registry.parties.get(key));
            if let Some(party) = party {
                if party.leader != id {
                    Err("Chỉ đội trưởng được mở Huyết Sắc Cấm Địa.")
                } else {
                    let map = me["mapId"].as_str().unwrap_or("");
                    let khu = me["khu"].as_u64().unwrap_or(1) as u32;
                    let Some(source) = state
                        .rooms
                        .get(&format!("{map}:{khu}"))
                        .map(|r| r.value().clone())
                    else {
                        return;
                    };
                    let mut room = source.write().await;
                    let valid = party.members.iter().all(|member| {
                        room.players.get(member).is_some_and(|p| {
                            p.map_id == map
                                && p.khu == khu
                                && !p.downed
                                && (p.x - me["x"].as_f64().unwrap_or(0.0))
                                    .hypot(p.y - me["y"].as_f64().unwrap_or(0.0))
                                    <= 240.0
                        })
                    });
                    if !valid {
                        Err("Cả tổ đội cần tập hợp gần đội trưởng, cùng khu và còn khoẻ.")
                    } else {
                        let mut players: Vec<_> = party
                            .members
                            .iter()
                            .map(|member| room.players[member].clone())
                            .collect();
                        if let Some(index)=players.iter().position(|p|p.id==id){players.swap(0,index);}
                        let result = crate::systems::social_activities::start_party_activity(
                            state,
                            &mut room,
                            &mut players,
                            now,
                        );
                        if result["ok"] == true || result["applied"] == true {
                            for mut p in players {
                                push_player_state(&mut p, "party.enter_dungeon", None);
                                send_to_player(
                                    &p,
                                    &json!({"op":"party","act":"dungeon","mapId":"rung_mang_xa","toast":"Đã mở Huyết Sắc; mỗi người dùng 100 Linh Thạch."}),
                                );
                                room.players.insert(p.id.clone(), p);
                            }
                            Ok(())
                        } else {
                            let why = result["why"]
                                .as_str()
                                .unwrap_or("Chưa vào được bí cảnh.")
                                .to_string();
                            if let Some(p) = room.players.get(id) {
                                send_to_player(p, &json!({"op":"party","act":"deny","why":why}));
                            }
                            Ok(())
                        }
                    }
                }
            } else {
                Err("Cần lập tổ đội trước khi vào Huyết Sắc.")
            }
        }
        "leave_dungeon" | "huyet_harvest" | "huyet_status" => {
            let map = me["mapId"].as_str().unwrap_or("");
            let khu = me["khu"].as_u64().unwrap_or(1);
            if let Some(room) = state.rooms.get(&format!("{map}:{khu}")).map(|r|r.value().clone()) {
                let mut room = room.write().await;
                let result = crate::systems::social_activities::party_dungeon_action(state, &mut room, id, act, msg, now);
                if result["ok"] != true {
                    if let Some(p) = room.players.get(id) { send_to_player(p, &json!({"op":"party","act":"deny","why":result["why"]})); }
                }
            }
            Ok(())
        }
        "invite" => {
            let target = msg["targetId"].as_str().unwrap_or("");
            let other = player_info(state, target).await;
            if target == id || other.is_none() {
                Err("Không tìm thấy đạo hữu.")
            } else if registry.membership.contains_key(target) {
                Err("Đạo hữu đã có tổ đội.")
            } else if now - registry.last_invite.get(id).copied().unwrap_or(0) < 1_500 {
                Err("Chờ một chút trước khi mời tiếp.")
            } else {
                let other = other.unwrap();
                let dist = (me["x"].as_f64().unwrap_or(0.0) - other["x"].as_f64().unwrap_or(0.0))
                    .hypot(me["y"].as_f64().unwrap_or(0.0) - other["y"].as_f64().unwrap_or(0.0));
                if me["mapId"] != other["mapId"] || me["khu"] != other["khu"] || dist > 180.0 {
                    Err("Đứng gần lại rồi hãy mời.")
                } else if me["downed"] == true || other["downed"] == true {
                    Err("Không thể mời khi trọng thương.")
                } else {
                    let party_id = registry
                        .membership
                        .get(id)
                        .cloned()
                        .unwrap_or_else(|| format!("pt_{}", Uuid::new_v4().simple()));
                    let allowed = registry
                        .parties
                        .get(&party_id)
                        .map(|p| p.leader == id && p.members.len() < 6)
                        .unwrap_or(true);
                    if !allowed {
                        Err("Chỉ đội trưởng được mời; tổ đội tối đa 6 người.")
                    } else {
                        if !registry.parties.contains_key(&party_id) {
                            registry.parties.insert(
                                party_id.clone(),
                                Party {
                                    id: party_id.clone(),
                                    leader: id.into(),
                                    members: vec![id.into()],
                                    revision: 1,
                                },
                            );
                            registry.membership.insert(id.into(), party_id.clone());
                            set_party(state, id, Some(&party_id)).await;
                        }
                        let invite_id = Uuid::new_v4().simple().to_string();
                        registry.invites.insert(
                            invite_id.clone(),
                            PartyInvite {
                                from: id.into(),
                                to: target.into(),
                                party: party_id.clone(),
                                expires: now + 30_000,
                            },
                        );
                        registry.last_invite.insert(id.into(), now);
                        send(state, target, json!({"op":"party","act":"invite","inviteId":invite_id,"fromId":id,"fromName":me["name"],"expiresAt":now+30_000})).await;
                        send(
                            state,
                            id,
                            json!({"op":"party","act":"sent","name":other["name"],"id":target}),
                        )
                        .await;
                        if let Some(party) = registry.parties.get(&party_id) {
                            publish(state, party).await;
                        }
                        Ok(())
                    }
                }
            }
        }
        "accept" | "decline" => {
            let invite_id = msg["inviteId"].as_str().unwrap_or("");
            if !registry
                .invites
                .get(invite_id)
                .is_some_and(|v| v.to == id && v.expires > now)
            {
                Err("Lời mời đã hết hiệu lực.")
            } else if act == "accept" && registry.membership.contains_key(id) {
                Err("Ngươi đã có tổ đội.")
            } else {
                let invite = registry.invites.remove(invite_id).unwrap();
                let can_join = registry
                    .parties
                    .get(&invite.party)
                    .is_some_and(|p| p.leader == invite.from && p.members.len() < 6);
                send(state, id, json!({"op":"party","act":"invite_closed","inviteId":invite_id,"why":if act=="accept" {"accepted"} else {"declined"}})).await;
                if act == "decline" {
                    send(
                        state,
                        &invite.from,
                        json!({"op":"party","act":"declined","name":me["name"]}),
                    )
                    .await;
                    Ok(())
                } else if !can_join {
                    Err("Tổ đội đã đủ người hoặc đổi đội trưởng.")
                } else {
                    registry.membership.insert(id.into(), invite.party.clone());
                    let party = registry.parties.get_mut(&invite.party).unwrap();
                    party.members.push(id.into());
                    party.revision += 1;
                    set_party(state, id, Some(&party.id)).await;
                    publish(state, party).await;
                    for member in &party.members {
                        send(
                            state,
                            member,
                            json!({"op":"party","act":"joined","id":id,"name":me["name"]}),
                        )
                        .await;
                    }
                    Ok(())
                }
            }
        }
        "leave" => {
            remove_member(state, &mut registry, id, "leave").await;
            Ok(())
        }
        "kick" | "promote" => {
            let target = msg["memberId"].as_str().unwrap_or("");
            let party_id = registry.membership.get(id).cloned().unwrap_or_default();
            let allowed = target != id
                && registry
                    .parties
                    .get(&party_id)
                    .is_some_and(|p| p.leader == id && p.members.iter().any(|v| v == target));
            if !allowed {
                Err("Chỉ đội trưởng được quản lý thành viên trong đội.")
            } else if act == "kick" {
                remove_member(state, &mut registry, target, "kicked").await;
                Ok(())
            } else {
                let party = registry.parties.get_mut(&party_id).unwrap();
                party.leader = target.into();
                party.revision += 1;
                publish(state, party).await;
                registry.recruitment.retain(|_,p|p.party != party_id);
                Ok(())
            }
        }
        "state" | "xem" => {
            if let Some(party) = registry
                .membership
                .get(id)
                .and_then(|key| registry.parties.get(key))
            {
                publish(state, party).await;
            } else {
                send(
                    state,
                    id,
                    json!({"op":"party","act":"clear","why":"solo_end"}),
                )
                .await;
            }
            Ok(())
        }
        _ => Err("Hoạt động tổ đội này chưa có đủ luật trên máy chủ."),
    };
    if let Err(why) = outcome {
        send(state, id, json!({"op":"party","act":"deny","why":why})).await;
    }
}

async fn remove_member(state: &AppState, registry: &mut PartyRegistry, id: &str, why: &str) {
    if let Some(key) = registry.membership.remove(id) {
        if let Some(mut party) = registry.parties.remove(&key) {
            party.members.retain(|v| v != id);
            party.revision += 1;
            if party.leader == id {
                party.leader = party.members.first().cloned().unwrap_or_default();
            }
            if !party.members.is_empty() {
                publish(state, &party).await;
                registry.parties.insert(key, party);
            }
        }
    }
    let invites: Vec<_> = registry
        .invites
        .iter()
        .filter(|(_, v)| v.to == id || v.from == id)
        .map(|(key, v)| (key.clone(), v.to.clone(), v.from.clone()))
        .collect();
    for (key, to, from) in invites {
        registry.invites.remove(&key);
        for peer in [to, from] {
            send(
                state,
                &peer,
                json!({"op":"party","act":"invite_closed","inviteId":key,"why":why}),
            )
            .await;
        }
    }
    set_party(state, id, None).await;
    send(state, id, json!({"op":"party","act":"clear","why":why})).await;
    registry.last_invite.remove(id);
    registry.recruitment.retain(|_,post|post.leader != id);
}

async fn enter_yen_lang(state: &Arc<AppState>, registry: &PartyRegistry, id: &str, now: i64) -> Result<(), String> {
    // A durable admission belongs to this character after logout, party
    // dissolution, or restart; unrelated current party members are irrelevant.
    if let Some((map,khu))=state.online_users.get(id).map(|v|v.value().clone()) {
        if let Some(source)=state.rooms.get(&format!("{map}:{khu}")).map(|r|r.value().clone()) {
            let mut room=source.write().await;
            if let Some(p)=room.players.get(id).filter(|p|p.save["svActivity"]["nativeYenLang"]==true&&p.save["svActivity"]["active"]==true&&p.save["svActivity"]["end"].as_i64().unwrap_or(0)>now) {
                let mut roster=vec![p.clone()];
                let result=crate::systems::social_activities::start_yen_lang_party(state,&mut roster,id,id,now);
                if result["ok"]!=true&&result["applied"]!=true{return Err(result["why"].as_str().unwrap_or("Chưa vào lại được Yên Lãng Sơn.").into());}
                let mut p=roster.remove(0);push_player_state(&mut p,"party.enter_dungeon",None);room.players.insert(id.into(),p);
                return Ok(());
            }
        }
    }
    let party = registry.membership.get(id).and_then(|key|registry.parties.get(key)).ok_or("Cần lập tổ đội 2–6 người.")?;
    // Re-entry belongs to the admitted roster and does not consume another turn.
    let members = party.members.clone();
    let mut locations = std::collections::BTreeMap::new();
    for member in &members {
        let (map,khu) = state.online_users.get(member).map(|v|v.value().clone()).ok_or("Có người trong đội đã rời mạng.")?;
        let key = format!("{map}:{khu}");
        let room = state.rooms.get(&key).map(|r|r.value().clone()).ok_or("Có người vừa đổi bản đồ.")?;
        locations.insert(key, room);
    }
    let rooms:Vec<_> = locations.values().cloned().collect();
    let mut guards = Vec::new();
    for room in &rooms { guards.push(room.write().await); }
    let mut roster = Vec::new();
    for member in &members {
        let p = guards.iter().find_map(|r|r.players.get(member)).ok_or("Có người vừa đổi bản đồ.")?;
        if registry.membership.get(member) != Some(&party.id) { return Err("Danh sách tổ đội vừa thay đổi.".into()); }
        roster.push(p.clone());
    }
    let result = crate::systems::social_activities::start_yen_lang_party(state, &mut roster, id, &party.leader, now);
    if result["ok"] != true && result["applied"] != true {
        return Err(result["why"].as_str().unwrap_or("Chưa vào được Yên Lãng Sơn.").into());
    }
    for mut p in roster {
        push_player_state(&mut p, "party.enter_dungeon", None);
        send_to_player(&p, &json!({"op":"party","act":"notice","text":result["toast"]}));
        if let Some(room) = guards.iter_mut().find(|r|r.players.contains_key(&p.id)) { room.players.insert(p.id.clone(), p); }
    }
    drop(guards);
    publish(state, party).await;
    Ok(())
}

pub async fn disconnect(state: &Arc<AppState>, id: &str) {
    let mut registry = state.parties.lock().await;
    remove_member(state, &mut registry, id, "offline").await;
}

pub async fn sync_parties(state: &Arc<AppState>) {
    let registry = state.parties.lock().await;
    for party in registry.parties.values() {
        publish(state, party).await;
    }
}

pub async fn party_chat(state: &Arc<AppState>, id: &str, text: &str) -> bool {
    let registry = state.parties.lock().await;
    let Some(party) = registry
        .membership
        .get(id)
        .and_then(|key| registry.parties.get(key))
    else {
        return false;
    };
    let Some(me) = player_info(state, id).await else {
        return false;
    };
    for member in &party.members {
        send(state, member, json!({"op":"party","act":"chat","id":id,"name":me["name"],"text":text,"at":AppState::now_ms()})).await;
    }
    true
}

/// Activate the public Đồ Sát rules under the room lock. The client never sets
/// the price or lifetime and a rejected attempt cannot change the balance.
pub fn handle_dosat(state: &AppState, room: &mut MapRoom, id: &str) {
    let now = AppState::now_ms();
    let Some(p) = room.players.get(id) else {
        return;
    };
    let config = state
        .game_data
        .pointer("/CONFIG/DO_SAT")
        .unwrap_or(&Value::Null);
    let price = config["LINH_THACH"].as_i64().unwrap_or(2000).max(0);
    let safe = config["SAFE_MAPS"].as_array().is_some_and(|maps| {
        maps.iter()
            .any(|m| m.as_str() == Some(room.map_id.as_str()))
    });
    let why = if p.do_sat && p.do_sat_until_ms > now {
        Some("Đang đồ sát rồi.")
    } else if p.downed {
        Some("Đang trọng thương, chưa ra tay được.")
    } else if p.duel_target_id.is_some() {
        Some("Đang trong một trận tỉ thí.")
    } else if safe {
        Some("Đất này có luật riêng, không đồ sát được.")
    } else if p.save["realm"].as_str().unwrap_or("pham_nhan") == "pham_nhan" {
        Some("Chưa nhập đạo thì chưa đồ sát được.")
    } else if p.save["stones"].as_i64().unwrap_or(0) < price {
        Some("Không đủ Linh Thạch để đồ sát.")
    } else {
        None
    };
    if let Some(why) = why {
        send_to_player(p, &json!({"op":"dosat","act":"deny","why":why}));
        return;
    }
    let p = room.players.get_mut(id).unwrap();
    let seconds = config["DURATION"].as_i64().unwrap_or(180).max(0);
    if let Err(error) = state.transact_player_state(p, |p| {
        add_stones(&mut p.save, -price);
        p.do_sat = true;
        p.do_sat_until_ms = now.saturating_add(seconds.saturating_mul(1000));
        (json!({"ok":true}), true)
    }) {
        tracing::error!(%error, player_id=id, published=error.published,
            "Cannot commit Do Sat activation");
        send_to_player(
            p,
            &json!({"op":"dosat","act":"deny",
            "applied":error.published,"pending":error.published,
            "why":if error.published {
                "Đồ Sát đã ghi nhận; đang đồng bộ lưu trữ. Hãy đồng bộ lại trạng thái."
            } else {
                "Chưa lưu được thao tác Đồ Sát; Linh Thạch chưa bị trừ. Hãy thử lại."
            }}),
        );
        if error.published {
            push_player_state(p, "dosat.persistencePending", None);
            broadcast_room(room, &json!({"op":"dosat","act":"flag","id":id,"on":true}));
        }
        return;
    }
    send_to_player(
        p,
        &json!({"op":"dosat","act":"start","until":p.do_sat_until_ms,"remain":seconds,"gia":price}),
    );
    push_player_state(p, "dosat", None);
    broadcast_room(room, &json!({"op":"dosat","act":"flag","id":id,"on":true}));
}

pub fn finish_duel(room: &mut MapRoom, loser: &str, why: &str) {
    if room
        .players
        .get(loser)
        .is_some_and(crate::systems::tournament::active)
    {
        return;
    }
    let Some(target) = room
        .players
        .get(loser)
        .and_then(|p| p.duel_target_id.clone())
    else {
        return;
    };
    for (id, foe, win) in [
        (loser, target.as_str(), false),
        (
            target.as_str(),
            loser,
            !matches!(why, "timeout_draw" | "leash"),
        ),
    ] {
        let name = room
            .players
            .get(foe)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        if let Some(p) = room.players.get_mut(id) {
            p.duel_target_id = None;
            p.skill_ready_at.remove("_duel");
            p.skill_ready_at.remove("_duel_damage");
            p.skill_ready_at.remove("_duel_far");
            send_to_player(
                p,
                &json!({"op":"duel","act":"end","id":foe,"name":name,"win":win,"why":why}),
            );
        }
    }
}

pub fn record_duel_damage(room: &mut MapRoom, attacker: &str, target: &str, damage: f64, now: i64) {
    if room
        .players
        .get(attacker)
        .is_some_and(crate::systems::tournament::active)
        || room
            .players
            .get(target)
            .is_some_and(crate::systems::tournament::active)
    {
        return;
    }
    let duel = room
        .players
        .get(attacker)
        .is_some_and(|p| p.duel_target_id.as_deref() == Some(target))
        && room
            .players
            .get(target)
            .is_some_and(|p| p.duel_target_id.as_deref() == Some(attacker));
    if !duel {
        return;
    }
    if let Some(p) = room.players.get_mut(attacker) {
        let total = p.skill_ready_at.entry("_duel_damage".into()).or_insert(0);
        *total = total.saturating_add(damage.max(0.0).round() as i64);
    }
    for (id, other) in [(attacker, target), (target, attacker)] {
        let foe_damage = room
            .players
            .get(other)
            .and_then(|p| p.skill_ready_at.get("_duel_damage"))
            .copied()
            .unwrap_or(0);
        if let Some(p) = room.players.get(id) {
            send_to_player(
                p,
                &json!({"op":"duel","act":"progress","id":other,
                "damage":p.skill_ready_at.get("_duel_damage").copied().unwrap_or(0),"foeDamage":foe_damage,
                "endsAt":p.skill_ready_at.get("_duel").copied().unwrap_or(now)}),
            );
        }
    }
    if room.players.get(target).is_some_and(|p| p.downed) {
        finish_duel(room, target, "downed");
    }
}

pub fn tick_duels(room: &mut MapRoom, now: i64) {
    let pairs: Vec<_> = room
        .players
        .iter()
        .filter_map(|(id, p)| {
            if crate::systems::tournament::active(p) {
                return None;
            }
            p.duel_target_id
                .as_ref()
                .map(|target| (id.clone(), target.clone()))
        })
        .collect();
    for (id, target) in pairs {
        let Some(p) = room.players.get(&id) else {
            continue;
        };
        if p.duel_target_id.as_deref() != Some(target.as_str()) {
            continue;
        }
        let Some(foe) = room.players.get(&target) else {
            finish_duel(room, &id, "left");
            continue;
        };
        if p.downed {
            finish_duel(room, &id, "downed");
            continue;
        }
        let expires = p.skill_ready_at.get("_duel").copied().unwrap_or(0);
        if now >= expires {
            let score = p.skill_ready_at.get("_duel_damage").copied().unwrap_or(0);
            let other = foe.skill_ready_at.get("_duel_damage").copied().unwrap_or(0);
            if score == other {
                finish_duel(room, &id, "timeout_draw");
            } else {
                let loser = if score < other { &id } else { &target };
                if let Some(p) = room.players.get_mut(loser) {
                    knock_down_player(p, now);
                }
                finish_duel(room, loser, "timeout");
            }
        } else {
            let far = (p.x - foe.x).hypot(p.y - foe.y) > 640.0;
            let p = room.players.get_mut(&id).unwrap();
            if !far {
                p.skill_ready_at.remove("_duel_far");
            } else if now
                >= *p
                    .skill_ready_at
                    .entry("_duel_far".into())
                    .or_insert(now + 8_000)
            {
                finish_duel(room, &id, "leash");
            }
        }
    }
}

pub fn handle_duel(room: &mut MapRoom, id: &str, msg: &Value) {
    let act = msg["act"].as_str().unwrap_or("");
    if act == "yield" {
        if room
            .players
            .get(id)
            .is_some_and(|p| p.duel_target_id.is_some())
        {
            if let Some(p) = room.players.get_mut(id) {
                knock_down_player(p, AppState::now_ms());
            }
            finish_duel(room, id, "yield");
        }
        return;
    }
    if act == "decline" {
        let target = msg["id"].as_str().unwrap_or("");
        if room
            .duel_invites
            .remove(&(target.into(), id.into()))
            .is_some()
        {
            let name = room
                .players
                .get(id)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            if let Some(p) = room.players.get(target) {
                send_to_player(
                    p,
                    &json!({"op":"duel","act":"declined","id":id,"name":name}),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "multiplayer_recruitment_tests.rs"]
mod recruitment_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::ServerConfig,
        state::{test_support, SectRecord},
    };

    #[tokio::test]
    async fn dosat_sql_failure_never_charges_or_broadcasts_and_success_survives_restart() {
        let state = test_support::state();
        let account = state.create_or_get_guest("durable-dosat", &ServerConfig::default());
        let mut player = test_support::player(&state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id;
        player.save["realm"] = json!("luyen_khi_1");
        player.save["stones"] = json!(5000);
        let id = player.id.clone();
        let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        let before = player.clone();
        let account_before = state.accounts.get(&id).unwrap().save.clone();
        let mut observer = test_support::player(&state);
        observer.id = "dosat-observer".into();
        let (tx, mut broadcasts) = tokio::sync::mpsc::unbounded_channel();
        observer.tx = tx;
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        room.players.insert(observer.id.clone(), observer);
        room.players.insert(id.clone(), player);

        test_support::fail_writes(&state, true);
        handle_dosat(&state, &mut room, &id);
        let player = &room.players[&id];
        assert_eq!(player.persisted_save(), before.persisted_save());
        assert_eq!(player.appearance, before.appearance);
        assert_eq!(player.state_q, before.state_q);
        assert_eq!(state.accounts.get(&id).unwrap().save, account_before);
        let denied: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
        assert_eq!(denied["act"], "deny");
        assert_eq!(denied["applied"], false);
        assert!(packets.try_recv().is_err());
        assert!(broadcasts.try_recv().is_err());

        test_support::fail_writes(&state, false);
        handle_dosat(&state, &mut room, &id);
        let player = &room.players[&id];
        let price = state.game_data["CONFIG"]["DO_SAT"]["LINH_THACH"]
            .as_i64()
            .unwrap();
        assert_eq!(player.save["stones"], 5000 - price);
        assert!(player.do_sat);
        assert!(player.do_sat_until_ms > AppState::now_ms());
        let start: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
        assert_eq!(start["act"], "start");
        assert_eq!(start["gia"], price);
        let saved: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
        assert_eq!(saved["op"], "state");
        let flag: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
        assert_eq!(flag["act"], "flag");
        assert_eq!(flag["on"], true);
        let broadcast: Value = serde_json::from_str(&broadcasts.try_recv().unwrap()).unwrap();
        assert_eq!(broadcast, flag);
        assert!(packets.try_recv().is_err());
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.accounts.get(&id).unwrap().save,
            player.persisted_save()
        );

        handle_dosat(&state, &mut room, &id);
        assert_eq!(room.players[&id].save["stones"], 5000 - price);
        let denied: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
        assert_eq!(denied["act"], "deny");
        assert!(broadcasts.try_recv().is_err());
    }

    #[tokio::test]
    async fn dosat_without_an_authenticated_account_never_activates_or_spends() {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        player.save["realm"] = json!("luyen_khi_1");
        player.save["stones"] = json!(5000);
        let id = player.id.clone();
        let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        let before = player.persisted_save();
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        room.players.insert(id.clone(), player);
        handle_dosat(&state, &mut room, &id);
        assert_eq!(room.players[&id].persisted_save(), before);
        let denied: Value = serde_json::from_str(&packets.try_recv().unwrap()).unwrap();
        assert_eq!(denied["act"], "deny");
        assert_eq!(denied["applied"], false);
        assert!(packets.try_recv().is_err());
    }

    async fn setup() -> Arc<AppState> {
        let state = test_support::state();
        let room = state.get_or_create_room("tan_vien", 1);
        for id in ["a", "b", "c"] {
            let mut p = test_support::player(&state);
            p.id = id.into();
            p.user_id = id.into();
            p.name = id.into();
            room.write().await.players.insert(id.into(), p);
            state.online_users.insert(id.into(), ("tan_vien".into(), 1));
        }
        state
    }

    async fn huyet_setup() -> (
        Arc<AppState>,
        Arc<tokio::sync::RwLock<MapRoom>>,
        Vec<String>,
    ) {
        let state = test_support::state();
        let room = state.get_or_create_room("rung_mang_xa", 7);
        let mut ids = Vec::new();
        for index in 0..5 {
            let account =
                state.create_or_get_guest(&format!("Huyet{index}"), &ServerConfig::default());
            let mut player = test_support::player(&state);
            player.id = account.user_id.clone();
            player.user_id = account.user_id.clone();
            player.map_id = "rung_mang_xa".into();
            player.khu = 7;
            player.party_id = Some("huyet-party".into());
            let sid = if index == 1 { "beta" } else { "alpha" };
            player.save["flags"]["sect_nv"] = json!({
                "dang":{"id":"to_doi_huyet_sac","sectId":sid,"nhanLuc":AppState::now_ms()},
                "xong":{}
            });
            ids.push(player.id.clone());
            state
                .online_users
                .insert(player.id.clone(), (player.map_id.clone(), 7));
            room.write().await.players.insert(player.id.clone(), player);
        }
        for (sid, leader, members) in [
            ("alpha", &ids[0], vec![&ids[0], &ids[2]]),
            ("beta", &ids[1], vec![&ids[1]]),
        ] {
            state.sects.insert(
                sid.into(),
                SectRecord {
                    id: sid.into(),
                    ten: sid.into(),
                    phe: "chinh_dao".into(),
                    chu_id: leader.clone(),
                    chu_ten: leader.clone(),
                    cap: 1,
                    quy: 0,
                    thong_bao: String::new(),
                    co: json!({}),
                    don_xin: vec![],
                    thanh_vien: members
                        .into_iter()
                        .map(|id| json!({"id":id,"chuc":"truyen_nhan","congHien":0}))
                        .collect(),
                },
            );
        }
        // A genuine party may include players from another sect or no sect.
        // The fifth player's copied party_id is deliberately unauthenticated.
        let mut registry = state.parties.lock().await;
        registry.parties.insert(
            "huyet-party".into(),
            Party {
                id: "huyet-party".into(),
                leader: ids[0].clone(),
                members: ids[..4].to_vec(),
                revision: 1,
            },
        );
        for id in &ids[..4] {
            registry.membership.insert(id.clone(), "huyet-party".into());
        }
        drop(registry);
        (state, room, ids)
    }

    #[tokio::test]
    async fn huyet_entry_requires_actual_unique_living_party_and_authoritative_location() {
        let (state, room, ids) = huyet_setup().await;
        let mut registry = state.parties.lock().await;
        let mut room = room.write().await;
        let roster = sect_huyet_roster(&state, &registry, &room, &ids[0])
            .unwrap()
            .1;
        assert_eq!(roster, ids[..4]);
        assert!(sect_huyet_roster(&state, &registry, &room, &ids[4]).is_none());
        for invalid in ["downed", "zero_hp", "nan_hp", "map", "khu", "online"] {
            let p = room.players.get_mut(&ids[3]).unwrap();
            match invalid {
                "downed" => p.downed = true,
                "zero_hp" => p.hp = 0.0,
                "nan_hp" => p.hp = f64::NAN,
                "map" => p.map_id = "mach_dat_dong".into(),
                "khu" => p.khu = 8,
                _ => {
                    state
                        .online_users
                        .insert(ids[3].clone(), ("rung_mang_xa".into(), 8));
                }
            }
            assert!(
                sect_huyet_roster(&state, &registry, &room, &ids[0]).is_none(),
                "{invalid}"
            );
            let p = room.players.get_mut(&ids[3]).unwrap();
            p.downed = false;
            p.hp = 100.0;
            p.map_id = "rung_mang_xa".into();
            p.khu = 7;
            state
                .online_users
                .insert(ids[3].clone(), ("rung_mang_xa".into(), 7));
        }
        registry
            .membership
            .insert(ids[3].clone(), "another-party".into());
        assert!(sect_huyet_roster(&state, &registry, &room, &ids[0]).is_none());
        registry
            .membership
            .insert(ids[3].clone(), "huyet-party".into());
        registry.parties.get_mut("huyet-party").unwrap().members = vec![
            ids[0].clone(),
            ids[1].clone(),
            ids[2].clone(),
            ids[2].clone(),
        ];
        assert!(sect_huyet_roster(&state, &registry, &room, &ids[0]).is_none());
        registry.parties.get_mut("huyet-party").unwrap().members = ids[..4].to_vec();
        room.map_id = "tan_vien".into();
        assert!(sect_huyet_roster(&state, &registry, &room, &ids[0]).is_none());
    }

    #[tokio::test]
    async fn huyet_entry_persists_only_active_sect_tasks_then_pays_once_via_journal() {
        let (state, room, ids) = huyet_setup().await;
        room.write().await.players.get_mut(&ids[2]).unwrap().save["flags"]["sect_nv"]["dang"]
            ["id"] = json!("tru_yeu");
        // A client action/count cannot invoke the room-entry hook or progress.
        handle_party(
            &state,
            &ids[0],
            &json!({"act":"enter_dungeon","dungeonId":"rung_mang_xa","co":1,"members":4}),
        )
        .await;
        assert!(
            room.read().await.players[&ids[0]].save["flags"]["sect_nv"]["dang"]["co"].is_null()
        );
        assert_eq!(record_sect_huyet_entry(&state, &room, &ids[4]).await, 0);
        assert_eq!(record_sect_huyet_entry(&state, &room, &ids[0]).await, 2);
        assert_eq!(record_sect_huyet_entry(&state, &room, &ids[0]).await, 0);
        {
            let locked = room.read().await;
            for id in &ids[..2] {
                let task = &locked.players[id].save["flags"]["sect_nv"]["dang"];
                assert_eq!(task["co"], 1);
                assert_eq!(task["huyetSac"]["members"], json!(&ids[..4]));
                assert_eq!(
                    state.accounts.get(id).unwrap().save["flags"]["sect_nv"]["dang"],
                    *task
                );
            }
            for id in &ids[2..] {
                assert!(locked.players[id].save["flags"]["sect_nv"]["dang"]["co"].is_null());
            }
        }
        let persisted: Vec<crate::state::AccountRecord> =
            crate::state::test_support::saved_accounts(&state);
        let account = persisted.iter().find(|p| p.user_id == ids[0]).unwrap();
        assert_eq!(account.save["flags"]["sect_nv"]["dang"]["co"], 1);
        let mut player = room.write().await.players.remove(&ids[0]).unwrap();
        // Simulate reconnection from the durable save before returning to NPC.
        player.save = account.save.clone();
        player.map_id = "bat_quai_thach_phan".into();
        player.khu = 1;
        player.x = 432.0;
        player.y = 608.0;
        let npc = state.get_or_create_room("bat_quai_thach_phan", 1);
        npc.write().await.players.insert(ids[0].clone(), player);
        state
            .online_users
            .insert(ids[0].clone(), ("bat_quai_thach_phan".into(), 1));
        for _ in 0..2 {
            let paid = crate::systems::social_activities::handle_social_cmd(
                &state,
                &npc,
                &ids[0],
                "sect.nv.nop",
                &json!({"requestId":"huyet-paid","co":999}),
            )
            .await
            .unwrap();
            assert_eq!(paid["ok"], true);
            assert_eq!(paid["congHien"], 50);
            assert_eq!(paid["kinhNghiem"], 100);
            assert_eq!(paid["chienHuan"], 3);
        }
        let p = &npc.read().await.players[&ids[0]];
        assert_eq!(
            crate::systems::combat::bag_item_count(&p.save, "chien_huan"),
            3
        );
        assert_eq!(p.save["flags"]["sect_nv"]["xong"]["to_doi_huyet_sac"], true);
        assert!(p.save["flags"]["sect_nv"]["dang"].is_null());
        let sect = state.sects.get("alpha").unwrap();
        assert_eq!(sect.co["congHien"], 50);
        assert_eq!(sect.co["kinhNghiem"], 100);
        assert_eq!(sect.co["lichSu"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn huyet_progress_recovery_failure_never_changes_or_announces_progress() {
        let (state, room, ids) = huyet_setup().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        room.write().await.players.get_mut(&ids[0]).unwrap().tx = tx;
        let before = room.read().await.players[&ids[0]].save.clone();
        crate::state::test_support::fail_writes(&state, true);
        assert_eq!(record_sect_huyet_entry(&state, &room, &ids[0]).await, 0);
        assert_eq!(room.read().await.players[&ids[0]].save, before);
        assert!(rx.try_recv().is_err());
        crate::state::test_support::fail_writes(&state, false);
        assert_eq!(record_sect_huyet_entry(&state, &room, &ids[0]).await, 3);
        let raw = rx.try_recv().unwrap();
        let packet: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(packet["op"], "sect");
        assert_eq!(packet["act"], "nv");
        assert_eq!(packet["nv"]["dang"]["co"], 1);
    }

    #[tokio::test]
    async fn duel_timeout_counts_actual_damage_and_yield_cannot_hurt_bystanders() {
        let state = setup().await;
        let room = state.get_or_create_room("tan_vien", 1);
        let mut room = room.write().await;
        let now = AppState::now_ms();
        for (id, foe) in [("a", "b"), ("b", "a")] {
            let p = room.players.get_mut(id).unwrap();
            p.duel_target_id = Some(foe.into());
            p.skill_ready_at.insert("_duel".into(), now + 90_000);
        }
        handle_duel(&mut room, "c", &json!({"act":"yield","id":"a"}));
        assert!(!room.players["a"].downed);
        record_duel_damage(&mut room, "a", "b", 13.0, now);
        record_duel_damage(&mut room, "b", "a", 4.0, now);
        tick_duels(&mut room, now + 90_001);
        assert!(room.players["b"].downed);
        assert!(!room.players["a"].downed);
        assert!(room.players["a"].duel_target_id.is_none());
        assert!(room.players["b"].duel_target_id.is_none());
    }

    #[tokio::test]
    async fn invite_requires_recipient_and_promote_kick_requires_leader() {
        let state = setup().await;
        handle_party(&state, "a", &json!({"act":"invite","targetId":"b"})).await;
        let invite = state
            .parties
            .lock()
            .await
            .invites
            .keys()
            .next()
            .unwrap()
            .clone();
        handle_party(&state, "c", &json!({"act":"accept","inviteId":invite})).await;
        assert!(!state.parties.lock().await.membership.contains_key("c"));
        handle_party(&state, "b", &json!({"act":"accept","inviteId":invite})).await;
        handle_party(&state, "b", &json!({"act":"kick","memberId":"a"})).await;
        assert!(state.parties.lock().await.membership.contains_key("a"));
        handle_party(&state, "a", &json!({"act":"promote","memberId":"b"})).await;
        handle_party(&state, "b", &json!({"act":"kick","memberId":"a"})).await;
        let registry = state.parties.lock().await;
        assert!(!registry.membership.contains_key("a"));
        let party = registry.parties.values().next().unwrap();
        assert_eq!(party.leader, "b");
        assert_eq!(party.members, vec!["b"]);
    }

    #[tokio::test]
    async fn party_survives_map_change_and_disconnect_promotes_remaining_member() {
        let state = setup().await;
        handle_party(&state, "a", &json!({"act":"invite","targetId":"b"})).await;
        let invite = state
            .parties
            .lock()
            .await
            .invites
            .keys()
            .next()
            .unwrap()
            .clone();
        handle_party(&state, "b", &json!({"act":"accept","inviteId":invite})).await;
        let old = state.get_or_create_room("tan_vien", 1);
        let mut p = old.write().await.players.remove("b").unwrap();
        p.khu = 2;
        state
            .get_or_create_room("tan_vien", 2)
            .write()
            .await
            .players
            .insert("b".into(), p);
        state
            .online_users
            .insert("b".into(), ("tan_vien".into(), 2));
        assert!(party_chat(&state, "b", "hello").await);
        disconnect(&state, "a").await;
        let registry = state.parties.lock().await;
        assert_eq!(registry.parties.values().next().unwrap().leader, "b");
        assert!(!registry.membership.contains_key("a"));
    }
}
