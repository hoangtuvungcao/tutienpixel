//! Public, same-room character inspection. Never serialize the account/save.
use crate::state::{get_realm_stats, AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::push_player_state;
use serde_json::{json, Value};

fn profile(state: &AppState, player: &OnlinePlayer) -> Value {
    let realm = player.save["realm"].as_str().unwrap_or("pham_nhan");
    let base = get_realm_stats(realm);
    let mut appearance = serde_json::Map::new();
    for key in [
        "name",
        "gender",
        "hair",
        "hairColor",
        "beard",
        "outfit",
        "eyeColor",
        "eyes",
        "shoes",
        "accessory",
        "hat",
        "bag",
        "skin",
        "aura",
        "weapon",
        "realm",
        "realmId",
    ] {
        if let Some(value) = player.appearance.get(key).filter(|v| v.is_string()) {
            appearance.insert(key.into(), value.clone());
        }
    }
    appearance.insert("name".into(), json!(player.name));
    appearance.insert("realmId".into(), json!(realm));
    let mut equipment = serde_json::Map::new();
    let mut resist = 0.0;
    for slot in [
        "vu_khi", "phap_bao", "phi_hanh", "mu", "ao", "giap", "giay", "phap_boi", "nhan", "hu_anh",
    ] {
        let item = player.save["equipment"][slot]
            .as_str()
            .filter(|id| state.game_data["ITEMS"].get(*id).is_some());
        equipment.insert(slot.into(), item.map_or(Value::Null, |id| json!(id)));
        if let Some(id) = item {
            resist += state.game_data["ITEMS"][id]["resistBonus"]
                .as_f64()
                .unwrap_or(0.0);
        }
    }
    let tong = state
        .sects
        .iter()
        .find(|s| s.chu_id == player.id || s.thanh_vien.iter().any(|m| m["id"] == player.id))
        .map(|s| super::rank::membership(state, &s, &player.id));
    json!({"id":player.id,"name":player.name,"realm":realm,"realmId":realm,"cfg":appearance,
        "equipment":equipment,"tong":tong,
        "bonus":{"hpBonus":(player.hp_max-base.hp_max).max(0.0),"mpBonus":(player.mp_max-base.mp_max).max(0.0),
            "spBonus":(player.sp_max-base.sp_max).max(0.0),"bpBonus":(player.bp_max-base.bp_max).max(0.0),
            "atkBonus":(player.atk-base.base_atk).max(0.0),"resist":resist.clamp(0.0,1.0)},
        "stats":{"hpMax":player.hp_max,"mpMax":player.mp_max,"spMax":player.sp_max,
            "bpMax":player.bp_max,"atk":player.atk,"skillPower":player.skill_power}})
}

pub(super) fn handle(
    state: &AppState,
    room: &mut MapRoom,
    requester: &str,
    payload: &Value,
) -> Value {
    let fail = |why| json!({"ok":false,"why":why});
    let target = payload
        .get("targetId")
        .or_else(|| payload.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if target == requester {
        return fail("Không thể soi thông tin chính mình.");
    }
    let Some(target) = room.players.get(target).filter(|p| {
        !p.tx.is_closed()
            && state.active_sessions.contains_key(&p.user_id)
            && state
                .online_users
                .get(&p.id)
                .is_some_and(|location| location.0 == room.map_id && location.1 == room.khu)
    }) else {
        return fail("Không tìm thấy đạo hữu trong khu vực này.");
    };
    let inspect = profile(state, target);
    let Some(player) = room.players.get_mut(requester) else {
        return fail("Không tìm thấy nhân vật.");
    };
    let cost = state.game_data["CONFIG"]["INSPECT"]["SP_COST"]
        .as_f64()
        .filter(|cost| cost.is_finite() && *cost > 0.0)
        .unwrap_or(5.0);
    if !player.sp.is_finite() || player.sp < cost {
        return fail("Thần Thức không đủ để xem thông tin.");
    }
    player.sp -= cost;
    push_player_state(player, "player.inspect", None);
    json!({"ok":true,"inspect":inspect,"sp":player.sp})
}
