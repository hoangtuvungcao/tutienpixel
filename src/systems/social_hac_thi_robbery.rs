//! Hắc Phong Lĩnh is free PK. Only Tay Nải cargo drops; locked cargo is lost.
//! Native Túi Mù loot opens directly into Tay Nải, never the ordinary bag.
use super::*;
use crate::state::{GroundLoot, MapRoom};
use crate::systems::combat::{broadcast_room, send_to_player};
const BUNDLE_PREFIX: &str = "hacthi-cargo:";
const LOOT_MS: i64 = 180_000;

fn cargo(save: &Value) -> u64 {
    save["hacThi"]["tayNai"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(_, n)| n.as_u64().unwrap_or(0))
        .fold(0, u64::saturating_add)
}
fn robbed_today(save: &Value, now: i64) -> u64 {
    if save["hacThi"]["cuopNgay"]["ngay"].as_i64()
        == Some((now + 25_200_000).div_euclid(86_400_000))
    {
        save["hacThi"]["cuopNgay"]["n"].as_u64().unwrap_or(0)
    } else {
        0
    }
}
fn seasonal(state: &AppState, now: i64) -> bool {
    let event = &state.world_data["TopHacThi"];
    // Public #42: 20 Nov 2026 11:00 through 23 Nov 2026 00:00 Vietnam.
    // The disclosed local lifetime ranking does not extend this season.
    event["BAT_DAU"]
        .as_i64()
        .zip(event["KET_THUC"].as_i64())
        .or(Some((1_795_147_200_000, 1_795_366_800_000)))
        .is_some_and(|(start, end)| now >= start && now < end)
}
pub(crate) fn pvp(
    state: &AppState,
    room: &MapRoom,
    attacker: &str,
    target: &str,
    now: i64,
) -> Option<bool> {
    if room.map_id != text(state, "MAP_HPL") {
        return None;
    }
    let Some((a, b)) = room.players.get(attacker).zip(room.players.get(target)) else {
        return Some(false);
    };
    Some(
        attacker != target
            && !a.downed
            && !b.downed
            && !crate::systems::tournament::is_spectator(a)
            && !crate::systems::tournament::is_spectator(b)
            && a.map_id == room.map_id
            && b.map_id == room.map_id
            && a.khu == room.khu
            && b.khu == room.khu
            && !(seasonal(state, now)
                && cargo(&b.save) > 0
                && robbed_today(&a.save, now) >= cfg(state)["CUOP_NGAY"].as_u64().unwrap_or(5)),
    )
}

/// The caller owns CombatDraft. Never nest a storage transaction here: the
/// victim, killer, room loot and packets must publish in the same commit.
pub(crate) fn knockout(
    state: &AppState,
    room: &mut MapRoom,
    attacker: &str,
    target: &str,
    now: i64,
) {
    if room.map_id != text(state, "MAP_HPL") || attacker == target {
        return;
    }
    let Some(killer) = room.players.get(attacker) else {
        return;
    };
    let used = robbed_today(&killer.save, now);
    if used >= cfg(state)["CUOP_NGAY"].as_u64().unwrap_or(5) {
        return;
    }
    let Some(victim) = room
        .players
        .get_mut(target)
        .filter(|v| v.downed && cargo(&v.save) > 0)
    else {
        return;
    };
    normalize(&mut victim.save);
    let mut goods = serde_json::Map::new();
    for (id, n) in victim.save["hacThi"]["tayNai"]
        .as_object()
        .into_iter()
        .flatten()
    {
        let unbound = n
            .as_u64()
            .unwrap_or(0)
            .saturating_sub(u64::from(bound_count(&victim.save, id)));
        if unbound > 0 {
            goods.insert(id.clone(), json!(unbound));
        }
    }
    let (x, y) = (victim.x, victim.y);
    victim.save["hacThi"]["tayNai"] = json!({});
    victim.save["hacThi"]["tayNaiKhoa"] = json!({});
    send_to_player(victim, &json!({"op":"hacthi","act":"sang","bac":0}));
    push_player_state(victim, "hacthi.biCuop", None);
    let killer = room.players.get_mut(attacker).unwrap();
    normalize(&mut killer.save);
    killer.save["hacThi"]["cuopNgay"] =
        json!({"ngay":(now+25_200_000).div_euclid(86_400_000),"n":used+1});
    push_player_state(killer, "hacthi.cuop", None);
    if goods.is_empty() {
        return;
    }
    let id = format!("{BUNDLE_PREFIX}{}", uuid::Uuid::new_v4());
    let loot = GroundLoot {
        id: id.clone(),
        item_id: text(state, "TUI_MU").into(),
        qty: 1,
        x,
        y,
        owner_id: Some(attacker.into()),
        expires_at_ms: now + LOOT_MS,
    };
    room.social_runtime.insert(id.clone(), Value::Object(goods));
    let packet = loot.to_json();
    room.loot.insert(id, loot);
    broadcast_room(room, &json!({"op":"loot","l":[packet]}));
}

pub(crate) fn pick_loot(
    state: &AppState,
    room: &mut MapRoom,
    player_id: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    let id = payload["id"]
        .as_str()
        .or_else(|| payload["lootId"].as_str())?;
    if !id.starts_with(BUNDLE_PREFIX) {
        return None;
    }
    let Some(loot) = room.loot.get(id).cloned() else {
        return Some(fail("Túi Mù đã được nhặt hoặc đã biến mất."));
    };
    if room.map_id != text(state, "MAP_HPL") || loot.expires_at_ms <= now {
        return Some(fail("Túi Mù đã biến mất."));
    }
    if loot.owner_id.as_deref() != Some(player_id) {
        return Some(fail("Chỉ người hạ đối thủ mới nhặt được Túi Mù này."));
    }
    let goods = room.social_runtime.get(id)?.as_object()?.clone();
    let p = room.players.get_mut(player_id)?;
    if p.downed {
        return Some(fail("Đang trọng thương."));
    }
    if (p.x - loot.x).hypot(p.y - loot.y) > 40.0 {
        return Some(fail("Đứng gần hơn để nhặt Túi Mù."));
    }
    normalize(&mut p.save);
    let max_types = cfg(state)["TAY_NAI_O"].as_u64().unwrap_or(6) as usize;
    let max_total = cfg(state)["TAY_NAI_MON"].as_u64().unwrap_or(40);
    let mut free = max_total.saturating_sub(cargo(&p.save));
    let mut remainder = goods.clone();
    let mut awarded = Vec::new();
    for (item, qty) in goods {
        let n = qty.as_u64().unwrap_or(0).min(free);
        let types = p.save["hacThi"]["tayNai"].as_object().unwrap().len();
        if n == 0 || (count(&p.save, &item) == 0 && types >= max_types) {
            continue;
        }
        let old = u64::from(count(&p.save, &item));
        p.save["hacThi"]["tayNai"][&item] = json!(old + n);
        free -= n;
        let left = qty.as_u64().unwrap_or(0) - n;
        if left == 0 {
            remainder.remove(&item);
        } else {
            remainder.insert(item.clone(), json!(left));
        }
        awarded.push(json!([item, n]));
    }
    if awarded.is_empty() {
        return Some(fail("Tay Nải đã đầy; hãy dọn chỗ trước khi nhặt Túi Mù."));
    }
    send_to_player(
        p,
        &json!({"op":"hacthi","act":"khui","hang":awarded,"bac":1}),
    );
    send_to_player(p, &json!({"op":"hacthi","act":"sang","bac":super::glow(p)}));
    push_player_state(p, "hacthi.khui", None);
    if remainder.is_empty() {
        room.loot.remove(id);
        room.social_runtime.remove(id);
        broadcast_room(room, &json!({"op":"loot_gone","id":id,"by":player_id}));
    } else {
        room.social_runtime
            .insert(id.into(), Value::Object(remainder));
        broadcast_room(room, &json!({"op":"loot","l":[loot.to_json()]}));
    }
    Some(json!({"ok":true,"hang":awarded}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use crate::systems::combat::CombatDraft;
    async fn fixture() -> (
        std::sync::Arc<AppState>,
        std::sync::Arc<tokio::sync::RwLock<MapRoom>>,
    ) {
        let s = test_support::state();
        let arc = s.get_or_create_room("hac_phong_linh", 1);
        for id in ["killer", "victim", "other"] {
            let mut p = test_support::player(&s);
            p.id = id.into();
            p.user_id = id.into();
            p.map_id = "hac_phong_linh".into();
            p.x = 100.;
            p.y = 100.;
            normalize(&mut p.save);
            p.save["bag"] = json!({"linh_ngu":2});
            if id == "victim" {
                p.downed = true;
                p.save["hacThi"]["tayNai"] = json!({"linh_ngu":5,"co_bich_moc":2});
                p.save["hacThi"]["tayNaiKhoa"] = json!({"linh_ngu":2,"co_bich_moc":2});
            }
            super::super::super::transactions::enroll(&s, &p);
            arc.write().await.players.insert(id.into(), p);
        }
        (s, arc)
    }
    #[tokio::test]
    async fn hacthi_robbery_atomic_drop_bound_loss_bag_preservation_daily_cap_and_pickup() {
        let (s, arc) = fixture().await;
        let mut room = arc.write().await;
        let at = 18_000_000;
        assert_eq!(pvp(&s, &room, "killer", "victim", at), Some(false));
        room.players.get_mut("victim").unwrap().downed = false;
        assert_eq!(pvp(&s, &room, "killer", "victim", at), Some(true));
        room.players.get_mut("victim").unwrap().downed = true;
        let before = room.players["victim"].persisted_save();
        test_support::fail_writes(&s, true);
        let mut draft = CombatDraft::new(&room);
        knockout(&s, &mut draft.room, "killer", "victim", at);
        assert!(!draft.publish(&s, &mut room, "robbery-test"));
        assert_eq!(room.players["victim"].persisted_save(), before);
        assert!(room.loot.is_empty());
        test_support::fail_writes(&s, false);
        let mut draft = CombatDraft::new(&room);
        knockout(&s, &mut draft.room, "killer", "victim", at);
        assert!(draft.publish(&s, &mut room, "robbery-test"));
        assert_eq!(cargo(&room.players["victim"].save), 0);
        assert_eq!(bag_item_count(&room.players["victim"].save, "linh_ngu"), 2);
        assert_eq!(robbed_today(&room.players["killer"].save, at), 1);
        let id = room.loot.keys().next().unwrap().clone();
        assert_eq!(room.loot[&id].to_json()["tm"], 1);
        assert_eq!(
            pick_loot(&s, &mut room, "other", &json!({"id":id}), at).unwrap()["ok"],
            false
        );
        let mut draft = CombatDraft::new(&room);
        assert_eq!(
            pick_loot(&s, &mut draft.room, "killer", &json!({"id":id}), at).unwrap()["ok"],
            true
        );
        test_support::fail_writes(&s, true);
        assert!(!draft.publish(&s, &mut room, "pickup-test"));
        assert!(room.loot.contains_key(&id));
        assert_eq!(cargo(&room.players["killer"].save), 0);
        test_support::fail_writes(&s, false);
        let mut draft = CombatDraft::new(&room);
        pick_loot(&s, &mut draft.room, "killer", &json!({"id":id}), at);
        assert!(draft.publish(&s, &mut room, "pickup-test"));
        assert_eq!(count(&room.players["killer"].save, "linh_ngu"), 3);
        assert!(!room.loot.contains_key(&id));
        assert_eq!(bag_item_count(&room.players["killer"].save, "linh_ngu"), 2);
        assert_eq!(
            pick_loot(&s, &mut room, "killer", &json!({"id":id}), at).unwrap()["ok"],
            false
        );
        let restarted = test_support::restart(&s);
        assert_eq!(
            count(&restarted.accounts.get("killer").unwrap().save, "linh_ngu"),
            3
        );
    }
    #[tokio::test]
    async fn hacthi_robbery_real_damage_and_inventory_pipeline_are_atomic_and_exactly_once() {
        let (s, arc) = fixture().await;
        let at = AppState::now_ms();
        let id = {
            let mut room = arc.write().await;
            let victim = room.players.get_mut("victim").unwrap();
            victim.downed = false;
            victim.hp = 1.;
            victim.invuln_until_ms = 0;
            let before = victim.persisted_save();
            test_support::fail_writes(&s, true);
            let dealt = crate::systems::combat::damage_player_with_passives(
                &s, &mut room, "killer", "victim", 99999., at, false,
            );
            assert_eq!(dealt, 0.);
            assert_eq!(room.players["victim"].persisted_save(), before);
            assert!(room.loot.is_empty());
            test_support::fail_writes(&s, false);
            assert!(
                crate::systems::combat::damage_player_with_passives(
                    &s, &mut room, "killer", "victim", 99999., at, false
                ) > 0.
            );
            assert!(room.players["victim"].downed);
            assert_eq!(cargo(&room.players["victim"].save), 0);
            assert_eq!(room.loot.len(), 1);
            assert_eq!(
                crate::systems::combat::damage_player_with_passives(
                    &s,
                    &mut room,
                    "killer",
                    "victim",
                    99999.,
                    at + 1,
                    false
                ),
                0.
            );
            assert_eq!(room.loot.len(), 1);
            assert_eq!(robbed_today(&room.players["killer"].save, at), 1);
            room.loot.keys().next().unwrap().clone()
        };
        test_support::fail_writes(&s, true);
        let failed = crate::systems::inventory::handle_inventory_cmd(
            &s,
            &arc,
            "killer",
            "loot.pick",
            &json!({"id":id}),
        )
        .await
        .unwrap();
        assert_eq!(failed["ok"], false);
        assert!(arc.read().await.loot.contains_key(&id));
        assert_eq!(cargo(&arc.read().await.players["killer"].save), 0);
        test_support::fail_writes(&s, false);
        let picked = crate::systems::inventory::handle_inventory_cmd(
            &s,
            &arc,
            "killer",
            "loot.pick",
            &json!({"id":id}),
        )
        .await
        .unwrap();
        assert_eq!(picked["ok"], true, "{picked}");
        let room = arc.read().await;
        assert_eq!(count(&room.players["killer"].save, "linh_ngu"), 3);
        assert!(!room.loot.contains_key(&id));
        assert_eq!(bag_item_count(&room.players["killer"].save, "linh_ngu"), 2);
    }

    #[tokio::test]
    async fn hacthi_robbery_limit_retains_victim_goods_and_resets_at_vietnam_midnight() {
        let (s, arc) = fixture().await;
        let mut room = arc.write().await;
        let at: i64 = 18_000_000;
        room.players.get_mut("killer").unwrap().save["hacThi"]["cuopNgay"] =
            json!({"ngay":(at+25_200_000).div_euclid(86_400_000),"n":5});
        let before = room.players["victim"].persisted_save();
        knockout(&s, &mut room, "killer", "victim", at);
        assert_eq!(room.players["victim"].persisted_save(), before);
        assert!(room.loot.is_empty());
        knockout(&s, &mut room, "killer", "victim", 61_200_000);
        assert_eq!(cargo(&room.players["victim"].save), 0);
        assert_eq!(robbed_today(&room.players["killer"].save, 61_200_000), 1);
    }
    #[tokio::test]
    async fn hacthi_robbery_partial_pickup_obeys_cargo_capacity_and_keeps_remaining_ground_bundle()
    {
        let (s, arc) = fixture().await;
        let mut room = arc.write().await;
        let at = 18_000_000;
        knockout(&s, &mut room, "killer", "victim", at);
        let id = room.loot.keys().next().unwrap().clone();
        room.players.get_mut("killer").unwrap().save["hacThi"]["tayNai"] = json!({"nanh_ho":39});
        let result = pick_loot(&s, &mut room, "killer", &json!({"id":id}), at).unwrap();
        assert_eq!(result["ok"], true);
        assert_eq!(cargo(&room.players["killer"].save), 40);
        assert_eq!(room.social_runtime[&id]["linh_ngu"], 2);
        assert_eq!(
            pick_loot(&s, &mut room, "killer", &json!({"id":id}), at).unwrap()["ok"],
            false
        );
        room.players.get_mut("killer").unwrap().save["hacThi"]["tayNai"] = json!({});
        assert_eq!(
            pick_loot(&s, &mut room, "killer", &json!({"id":id}), at + LOOT_MS).unwrap()["ok"],
            false
        );
        assert_eq!(
            pick_loot(&s, &mut room, "killer", &json!({"id":id}), at + 1).unwrap()["ok"],
            true
        );
        assert!(!room.loot.contains_key(&id));
    }
}
