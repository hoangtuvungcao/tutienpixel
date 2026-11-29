//! Public Hắc Thị escort bonus: ten percent, shared by the seller's actual
//! party members present in the market. Pending delivery is account durable.
use super::*;
use crate::state::MapRoom;
use crate::systems::combat::send_to_player;
use std::{collections::BTreeMap, sync::Arc};

fn pending_cents(save: &Value) -> u64 {
    save["hacThi"]["escortPendingCents"].as_u64().unwrap_or(0)
}

pub(super) fn pending(save: &Value) -> Value {
    let cents = pending_cents(save);
    if cents == 0 {
        Value::Null
    } else {
        json!({"phieu":cents as f64 / 100.0,"items":[]})
    }
}

fn wallet_cents(state: &AppState, save: &Value) -> u64 {
    u64::from(bag_item_count(save, text(state, "HAC_PHIEU"))) * 100
        + save["hacThi"]["le"].as_u64().unwrap_or(0).min(99)
}

pub(super) fn claim(state: &AppState, p: &mut OnlinePlayer, now: i64) -> Value {
    if p.map_id != text(state, "MAP_CHO") || !near_npc(state, p, text(state, "NPC_QUY_NHA")) {
        return fail("Lại gần Quỷ Nha Lão Nhân để nhận thưởng hộ tống.");
    }
    let cents = pending_cents(&p.save);
    if cents == 0 {
        return fail("Không có thưởng hộ tống đang chờ.");
    }
    let Some(total) = cents.checked_add(p.save["hacThi"]["le"].as_u64().unwrap_or(0).min(99))
    else {
        return fail("Số thưởng chưa hợp lệ.");
    };
    let Ok(tickets) = u32::try_from(total / 100) else {
        return fail("Hãy liên hệ quản trị để nhận phần thưởng lớn này.");
    };
    if tickets > 0 && !can_add(state, &p.save, text(state, "HAC_PHIEU"), tickets) {
        return fail("Túi không đủ chỗ; thưởng hộ tống vẫn được giữ chờ.");
    }
    add_bag_item(&mut p.save, text(state, "HAC_PHIEU"), tickets);
    p.save["hacThi"]["le"] = json!(total % 100);
    p.save["hacThi"]["escortPendingCents"] = json!(0);
    let mut result = snapshot(state, &p.save, now);
    result["nhan"] = json!({"phieu":cents as f64 / 100.0,"items":[]});
    result["toast"] = json!(format!(
        "Đã nhận {} Hắc Phiếu thưởng hộ tống.",
        cents as f64 / 100.0
    ));
    result
}

fn sell_roster(state: &AppState, players: &mut [OnlinePlayer], payload: &Value, now: i64) -> Value {
    let result = state.transact_players_state(players, |players| {
        let Some((seller, escorts)) = players.split_first_mut() else {
            return (fail("Không tìm thấy người bán."), false);
        };
        super::super::transactions::stage(state, seller, "hacthi.ban", payload, |seller| {
            let before = wallet_cents(state, &seller.save);
            let result = handle_uncommitted(state, seller, "hacthi.ban", payload, now)
                .unwrap_or_else(|| fail("Không có thao tác bán hàng này."));
            if result["ok"] != true || escorts.is_empty() {
                return result;
            }
            // A cached request changes no wallet, and therefore creates no
            // second escort bonus, even when retried with a new socket RID.
            let earned = wallet_cents(state, &seller.save).saturating_sub(before);
            let rate = cfg(state)["TIEU_SU_THUONG"]
                .as_f64()
                .filter(|n| n.is_finite() && (0.0..=1.0).contains(n))
                .unwrap_or(0.1);
            let bonus = (earned as f64 * rate).round() as u64;
            let each = bonus / escorts.len() as u64;
            let remainder = bonus % escorts.len() as u64;
            for (index, escort) in escorts.iter_mut().enumerate() {
                normalize(&mut escort.save);
                let credit = each + u64::from((index as u64) < remainder);
                let Some(total) = pending_cents(&escort.save).checked_add(credit) else {
                    return fail("Thưởng hộ tống vượt giới hạn; chưa ghi nhận chuyến hàng.");
                };
                escort.save["hacThi"]["escortPendingCents"] = json!(total);
            }
            result
        })
    });
    match result {
        Ok(reply) => reply,
        Err(error) => {
            tracing::error!(%error,published=error.published,"Cannot commit Hắc Thị escort sale");
            json!({"ok":false,"applied":error.published,"pending":error.published,"why":if error.published{"Chuyến hàng đã ghi nhận; đang đồng bộ lưu trữ."}else{"Chưa ghi nhận chuyến hàng và thưởng hộ tống. Hãy thử lại."}})
        }
    }
}

/// Lock the canonical party before rooms, then all affected market rooms in
/// sorted order. Sale and every recipient's pending credit commit together.
pub(crate) async fn handle_sale(
    state: &Arc<AppState>,
    source: &Arc<tokio::sync::RwLock<MapRoom>>,
    seller: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let registry = state.parties.lock().await;
    let members = registry.market_escort_members(seller);
    let mut rooms = BTreeMap::new();
    {
        let room = source.read().await;
        if !room.players.contains_key(seller) {
            return fail("Đạo hữu vừa chuyển bản đồ; hãy mở lại quầy.");
        }
        rooms.insert(format!("{}:{}", room.map_id, room.khu), source.clone());
    }
    for id in &members {
        if let Some(location) = state.online_users.get(id).map(|v| v.value().clone()) {
            if location.0 != text(state, "MAP_CHO") {
                continue;
            }
            let key = format!("{}:{}", location.0, location.1);
            if let Some(room) = state.rooms.get(&key).map(|v| v.value().clone()) {
                rooms.entry(key).or_insert(room);
            }
        }
    }
    let arcs: Vec<_> = rooms.into_values().collect();
    let mut guards = Vec::new();
    for room in &arcs {
        guards.push(room.write().await);
    }
    let Some(owner) = guards
        .iter()
        .find_map(|room| room.players.get(seller))
        .cloned()
    else {
        return fail("Đạo hữu vừa chuyển bản đồ.");
    };
    let mut players = vec![owner];
    for id in members.into_iter().filter(|id| id != seller) {
        let Some(p) = guards
            .iter()
            .find_map(|room| {
                room.players.get(&id).filter(|p| {
                    room.map_id == text(state, "MAP_CHO")
                        && p.map_id == room.map_id
                        && p.khu == room.khu
                        && state.online_users.get(&id).is_some_and(|location| {
                            location.0 == room.map_id && location.1 == room.khu
                        })
                        && !p.downed
                        && p.hp > 0.0
                        && p.save["hacThi"]["giamDen"].as_i64().unwrap_or(0) <= now
                })
            })
            .cloned()
        else {
            continue;
        };
        players.push(p);
    }
    let pending_before: Vec<_> = players.iter().map(|p| pending_cents(&p.save)).collect();
    let reply = sell_roster(state, &mut players, payload, now);
    if reply["ok"] == true || reply["applied"] == true {
        for (index, mut p) in players.into_iter().enumerate() {
            push_player_state(&mut p, "hacthi.ban", None);
            super::sync_packets(state, &p, now);
            if p.id != seller && pending_cents(&p.save) > pending_before[index] {
                send_to_player(
                    &p,
                    &json!({"op":"toast","text":"Quỷ Nha đã giữ thưởng hộ tống; tới quầy nhận đồ đang chờ."}),
                );
            }
            if let Some(room) = guards
                .iter_mut()
                .find(|room| room.players.contains_key(&p.id))
            {
                room.players.insert(p.id.clone(), p);
            }
        }
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    fn roster(n: usize) -> (Arc<AppState>, Vec<OnlinePlayer>, i64) {
        let state = test_support::state();
        let map = state.find_map_def(text(&state, "MAP_CHO")).unwrap();
        let npc = map["props"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == text(&state, "NPC_QUY_NHA"))
            .unwrap();
        let mut players = Vec::new();
        for index in 0..n {
            let mut p = test_support::player(&state);
            p.id = format!("hacthi-escort-{index}");
            p.user_id = p.id.clone();
            p.name = p.id.clone();
            p.map_id = text(&state, "MAP_CHO").into();
            p.khu = 1;
            p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
            p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
            p.save["realm"] = json!("truc_co_1");
            p.save["bag"] = json!({});
            p.save["hacThi"]["danh"] = json!(100);
            normalize(&mut p.save);
            super::super::super::transactions::enroll(&state, &p);
            players.push(p);
        }
        players[0].save["hacThi"]["tayNai"]["linh_ngu"] = json!(4);
        // 14:00 Vietnam, inside the published opening hours.
        (state, players, 100 * 86_400_000 + 7 * 3_600_000)
    }

    #[test]
    fn hacthi_escort_sale_bonus_is_atomic_fractional_and_idempotent() {
        let (state, mut players, now) = roster(4);
        state
            .active_sessions
            .insert(players[0].user_id.clone(), "escort-sale-session".into());
        let request = json!({"itemId":"linh_ngu","qty":1,"requestId":"escort-sale-1","rid":1});
        let before: Vec<_> = players.iter().map(OnlinePlayer::persisted_save).collect();
        test_support::fail_writes(&state, true);
        assert_eq!(
            sell_roster(&state, &mut players, &request, now)["ok"],
            false
        );
        assert_eq!(
            players
                .iter()
                .map(OnlinePlayer::persisted_save)
                .collect::<Vec<_>>(),
            before
        );
        test_support::fail_writes(&state, false);
        let first = sell_roster(&state, &mut players, &request, now);
        assert_eq!(first["ok"], true, "{first}");
        assert_eq!(wallet_cents(&state, &players[0].save), 400);
        assert_eq!(
            players[0].save["stones"].as_i64().unwrap() - before[0]["stones"].as_i64().unwrap(),
            20
        );
        assert_eq!(
            players
                .iter()
                .skip(1)
                .map(|p| pending_cents(&p.save))
                .collect::<Vec<_>>(),
            vec![14, 13, 13]
        );
        let saved: Vec<_> = players.iter().map(OnlinePlayer::persisted_save).collect();
        assert_eq!(
            sell_roster(&state, &mut players, &request, now + 1)["ok"],
            true
        );
        assert_eq!(
            players
                .iter()
                .map(OnlinePlayer::persisted_save)
                .collect::<Vec<_>>(),
            saved
        );
        let mut retry = request.clone();
        retry["rid"] = json!(2);
        assert_eq!(
            sell_roster(&state, &mut players, &retry, now + 2)["ok"],
            true
        );
        assert_eq!(
            players
                .iter()
                .skip(1)
                .map(|p| pending_cents(&p.save))
                .collect::<Vec<_>>(),
            vec![14, 13, 13]
        );
        let snapshot: Vec<_> = players.iter().map(OnlinePlayer::persisted_save).collect();
        retry["qty"] = json!(2);
        assert_eq!(
            sell_roster(&state, &mut players, &retry, now + 3)["ok"],
            false
        );
        assert_eq!(
            players
                .iter()
                .map(OnlinePlayer::persisted_save)
                .collect::<Vec<_>>(),
            snapshot
        );
        let restarted = test_support::restart(&state);
        for p in &players {
            assert_eq!(
                restarted.accounts.get(&p.user_id).unwrap().save,
                p.persisted_save()
            );
        }
    }

    #[test]
    fn hacthi_escort_pending_claim_preserves_full_bag_rolls_back_and_replays_once() {
        let (state, mut players, now) = roster(2);
        let p = &mut players[1];
        p.save["hacThi"]["escortPendingCents"] = json!(250);
        p.save["hacThi"]["le"] = json!(80);
        p.save["bag"][text(&state, "HAC_PHIEU")] = json!(9999);
        state
            .active_sessions
            .insert(p.user_id.clone(), "escort-claim-session".into());
        let request = json!({"rid":1,"requestId":"escort-claim-1"});
        let before = p.persisted_save();
        assert_eq!(
            super::super::handle(&state, p, "hacthi.nhan", &request, now).unwrap()["ok"],
            false
        );
        assert_eq!(p.persisted_save(), before);
        p.save["bag"] = json!({});
        let before = p.persisted_save();
        test_support::fail_writes(&state, true);
        assert_eq!(
            super::super::handle(&state, p, "hacthi.nhan", &request, now).unwrap()["ok"],
            false
        );
        assert_eq!(p.persisted_save(), before);
        test_support::fail_writes(&state, false);
        let reply = super::super::handle(&state, p, "hacthi.nhan", &request, now).unwrap();
        assert_eq!(reply["ok"], true, "{reply}");
        assert_eq!(reply["nhan"]["phieu"], 2.5);
        assert_eq!(wallet_cents(&state, &p.save), 330);
        assert_eq!(pending(&p.save), Value::Null);
        let saved = p.persisted_save();
        assert_eq!(
            super::super::handle(&state, p, "hacthi.nhan", &request, now + 1).unwrap()["ok"],
            true
        );
        assert_eq!(p.persisted_save(), saved);
        assert_eq!(
            super::super::handle(&state, p, "hacthi.nhan", &json!({"rid":2}), now + 2).unwrap()
                ["ok"],
            false
        );
        assert_eq!(p.persisted_save(), saved);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            saved
        );
    }

    #[test]
    fn hacthi_escort_claim_requires_real_market_npc_and_contribution_has_no_bonus() {
        let (state, mut players, now) = roster(2);
        let jar = demand::jar(&players[0].save, "linh_ngu", now);
        jar.consume(&mut players[0].save, "linh_ngu", demand::CAPACITY);
        players[1].save["hacThi"]["escortPendingCents"] = json!(50);
        players[1].x = -1000.0;
        let before = players[1].persisted_save();
        assert_eq!(
            super::super::handle(&state, &mut players[1], "hacthi.nhan", &json!({}), now).unwrap()
                ["ok"],
            false
        );
        assert_eq!(players[1].persisted_save(), before);
        let result = super::super::handle(
            &state,
            &mut players[0],
            "hacthi.cong",
            &json!({"itemId":"linh_ngu","qty":1,"requestId":"donation"}),
            now,
        )
        .unwrap();
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(wallet_cents(&state, &players[0].save), 0);
        assert_eq!(pending_cents(&players[1].save), 50);
    }

    #[tokio::test]
    async fn hacthi_escort_real_party_market_presence_including_other_khu() {
        let (state, mut players, now) = roster(3);
        let seller = players[0].id.clone();
        let escort = players[1].id.clone();
        let forged = players[2].id.clone();
        players[2].party_id = Some("client-forged-party".into());
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        players[1].tx = tx;
        let room = state.get_or_create_room(text(&state, "MAP_CHO"), 1);
        for p in players {
            state
                .online_users
                .insert(p.id.clone(), (p.map_id.clone(), p.khu));
            room.write().await.players.insert(p.id.clone(), p);
        }
        crate::systems::multiplayer::handle_party(
            &state,
            &seller,
            &json!({"act":"invite","targetId":escort}),
        )
        .await;
        let mut invite = None;
        while let Ok(raw) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&raw).unwrap();
            if packet["act"] == "invite" {
                invite = packet["inviteId"].as_str().map(str::to_owned);
            }
        }
        crate::systems::multiplayer::handle_party(
            &state,
            &escort,
            &json!({"act":"accept","inviteId":invite.unwrap()}),
        )
        .await;
        {
            let mut room = room.write().await;
            let party = room.players[&seller].party_id.clone();
            room.players.get_mut(&forged).unwrap().party_id = party;
        }
        let seller_wallet = wallet_cents(&state, &room.read().await.players[&seller].save);
        let result = handle_sale(
            &state,
            &room,
            &seller,
            &json!({"itemId":"linh_ngu","qty":1,"requestId":"party-sale-1"}),
            now,
        )
        .await;
        assert_eq!(result["ok"], true, "{result}");
        let earned = wallet_cents(&state, &room.read().await.players[&seller].save) - seller_wallet;
        let mut expected_pending = (earned as f64 * 0.1).round() as u64;
        assert!(expected_pending > 0);
        assert_eq!(
            pending_cents(&room.read().await.players[&escort].save),
            expected_pending
        );
        assert_eq!(pending_cents(&room.read().await.players[&forged].save), 0);
        let second = state.get_or_create_room(text(&state, "MAP_CHO"), 2);
        let mut moved = room.write().await.players.remove(&escort).unwrap();
        moved.khu = 2;
        state
            .online_users
            .insert(escort.clone(), (moved.map_id.clone(), 2));
        second.write().await.players.insert(escort.clone(), moved);
        let seller_wallet = wallet_cents(&state, &room.read().await.players[&seller].save);
        assert_eq!(
            handle_sale(
                &state,
                &room,
                &seller,
                &json!({"itemId":"linh_ngu","qty":1,"requestId":"party-sale-2"}),
                now + 1
            )
            .await["ok"],
            true
        );
        let earned = wallet_cents(&state, &room.read().await.players[&seller].save) - seller_wallet;
        expected_pending += (earned as f64 * 0.1).round() as u64;
        assert_eq!(
            pending_cents(&second.read().await.players[&escort].save),
            expected_pending
        );
        let mut moved = second.write().await.players.remove(&escort).unwrap();
        moved.map_id = "tan_vien".into();
        moved.khu = 1;
        state
            .online_users
            .insert(escort.clone(), ("tan_vien".into(), 1));
        state
            .get_or_create_room("tan_vien", 1)
            .write()
            .await
            .players
            .insert(escort.clone(), moved);
        assert_eq!(
            handle_sale(
                &state,
                &room,
                &seller,
                &json!({"itemId":"linh_ngu","qty":1,"requestId":"party-sale-3"}),
                now + 2
            )
            .await["ok"],
            true
        );
        assert_eq!(
            state.accounts.get(&escort).unwrap().save["hacThi"]["escortPendingCents"],
            expected_pending
        );
        assert_eq!(pending_cents(&room.read().await.players[&forged].save), 0);
        // A stale in-room copy after logout is not a present online escort.
        let outside = state.get_or_create_room("tan_vien", 1);
        let mut moved = outside.write().await.players.remove(&escort).unwrap();
        moved.map_id = text(&state, "MAP_CHO").into();
        moved.khu = 1;
        state.online_users.remove(&escort);
        room.write().await.players.insert(escort.clone(), moved);
        assert_eq!(
            handle_sale(
                &state,
                &room,
                &seller,
                &json!({"itemId":"linh_ngu","qty":1,"requestId":"party-sale-4"}),
                now + 3
            )
            .await["ok"],
            true
        );
        assert_eq!(
            pending_cents(&room.read().await.players[&escort].save),
            expected_pending
        );
    }
}
