//! Local annual New Year rules. The shared counter and player grants use one
//! durable transaction; the room dispatcher holds the ledger lock before entry.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::{bag_item_count, push_player_state, remove_bag_item};
use chrono::{Datelike, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const BOOK: &str = "svTanNien";
const LEDGER: &str = "tan_nien_ledger";
const FIREWORK: &str = "phao_hoa_tan_nien";
const SAFE_INTEGER: u64 = 9_007_199_254_740_991;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Reward {
    id: String,
    n: u32,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    enabled: bool,
    id: String,
    year: i32,
    begins: i64,
    midnight: i64,
    ends: i64,
    minimum_realm: String,
    daily_fireworks: u32,
    minimum_fired: u64,
    cooldown_ms: i64,
    midnight_window_ms: i64,
    thresholds: Vec<u64>,
    milestone_rewards: Vec<Vec<Reward>>,
    midnight_rewards: Vec<Reward>,
}

fn fail(code: &str, why: &str) -> Value {
    json!({"ok":false,"code":code,"why":why})
}

fn default_rules(now: i64) -> Option<Rules> {
    let local = Utc
        .timestamp_millis_opt(now.checked_add(25_200_000)?)
        .single()?;
    let year = if local.month() == 1 && local.day() <= 3 {
        local.year()
    } else {
        local.year().checked_add(1)?
    };
    let at = |y, m, d, h| {
        Utc.with_ymd_and_hms(y, m, d, h, 0, 0)
            .single()
            .map(|t| t.timestamp_millis())
    };
    serde_json::from_value(json!({
        "enabled":true,"id":format!("tan_nien_{year}"),"year":year,
        "begins":at(year-1,12,31,5)?,"midnight":at(year-1,12,31,17)?,"ends":at(year,1,1,17)?,
        "minimumRealm":"luyen_khi_7","dailyFireworks":10,"minimumFired":3,
        "cooldownMs":1500,"midnightWindowMs":300_000,"thresholds":[10,50,200],
        "milestoneRewards":[[{"id":"linh_thach","n":200}],[{"id":"pha_canh_dan","n":1}],[{"id":"yeu_dan_cap_1","n":1}]],
        "midnightRewards":[{"id":"linh_thach","n":500},{"id":"danh_hieu_tan_nien_khach","n":1}]
    })).ok()
}

fn rules(state: &AppState, now: i64) -> Option<Rules> {
    let rules: Rules = match state
        .runtime_document("public_events")
        .and_then(|d| d.get("tanNien").cloned())
    {
        Some(value) => serde_json::from_value(value).ok()?,
        None => default_rules(now)?,
    };
    let reward_valid = |rewards: &[Reward]| {
        !rewards.is_empty()
            && rewards.len() <= 16
            && rewards
                .iter()
                .all(|r| (1..=9999).contains(&r.n) && state.game_data["ITEMS"].get(&r.id).is_some())
    };
    if !super::safe_id(&rules.id)
        || !(1970..=9998).contains(&rules.year)
        || rules.begins < 0
        || rules.midnight < rules.begins
        || rules.ends <= rules.midnight
        || rules.ends.saturating_sub(rules.begins) > 90 * 86_400_000
        || !(1..=1000).contains(&rules.daily_fireworks)
        || !(1..=1_000_000).contains(&rules.minimum_fired)
        || !(200..=60_000).contains(&rules.cooldown_ms)
        || !(1000..=86_400_000).contains(&rules.midnight_window_ms)
        || rules.thresholds.is_empty()
        || rules.thresholds.len() > 16
        || rules.thresholds[0] == 0
        || rules.thresholds.last().is_some_and(|n| *n > 1_000_000_000)
        || rules.thresholds.windows(2).any(|p| p[0] >= p[1])
        || rules.milestone_rewards.len() != rules.thresholds.len()
        || !rules.milestone_rewards.iter().all(|r| reward_valid(r))
        || !reward_valid(&rules.midnight_rewards)
        || !state.game_data["REALMS"]
            .as_array()?
            .iter()
            .any(|r| r["id"] == rules.minimum_realm)
    {
        return None;
    }
    Some(rules)
}

fn eligible(state: &AppState, player: &OnlinePlayer, rules: &Rules) -> bool {
    let Some(realms) = state.game_data["REALMS"].as_array() else {
        return false;
    };
    let Some(required) = realms.iter().position(|r| r["id"] == rules.minimum_realm) else {
        return false;
    };
    realms
        .iter()
        .position(|r| r["id"] == player.save["realm"])
        .is_some_and(|n| n >= required)
}

fn saved(player: &OnlinePlayer, rules: &Rules) -> Value {
    if player.save[BOOK]["id"] == rules.id {
        player.save[BOOK].clone()
    } else {
        json!({"id":rules.id,"p":0,"m":0,"g":false,"lastAt":0})
    }
}

fn counter(state: &AppState, rules: &Rules) -> Option<u64> {
    let Some(ledger) = state.runtime_document(LEDGER) else {
        return Some(0);
    };
    if !ledger.is_object() {
        return None;
    }
    if ledger["id"] != rules.id {
        return Some(0);
    }
    ledger["fired"].as_u64().filter(|n| *n <= SAFE_INTEGER)
}

fn view(state: &AppState, player: &OnlinePlayer, rules: &Rules, fired: u64, now: i64) -> Value {
    let book = saved(player, rules);
    json!({"ok":true,"local":true,"enabled":rules.enabled,"id":rules.id,"nam":rules.year,
        "bd":rules.begins,"gt":rules.midnight,"kt":rules.ends,"serverNow":now,
        "phaoNgay":rules.daily_fireworks,"toiThieu":rules.minimum_fired,"dem":fired,
        "moc":rules.thresholds,"dat":rules.thresholds.iter().filter(|n| fired >= **n).count(),
        "quaMoc":rules.milestone_rewards.iter().map(|r| r.iter().map(|r| &r.id).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "quaGt":rules.midnight_rewards.iter().map(|r| &r.id).collect::<Vec<_>>(),
        "phanThuongMoc":rules.milestone_rewards,"phanThuongGt":rules.midnight_rewards,
        "duCanhGioi":eligible(state,player,rules),"canhGioi":rules.minimum_realm,
        "tenCanhGioi":state.game_data["REALMS"].as_array().and_then(|r| r.iter().find(|r| r["id"] == rules.minimum_realm)).map(|r| &r["name"]),
        "p":book["p"].as_u64().unwrap_or(0),"m":book["m"].as_u64().unwrap_or(0),
        "n":book["dailyDay"],"g":book["g"] == true,"con":bag_item_count(&player.save,FIREWORK),
        "pending":book["presentAt"].is_i64() && book["g"] != true})
}

fn give(state: &AppState, player: &mut OnlinePlayer, rewards: &[Reward]) -> Result<(), Value> {
    for reward in rewards {
        if reward.id == "linh_thach" {
            let next = player.save["stones"]
                .as_i64()
                .filter(|n| *n >= 0)
                .and_then(|n| n.checked_add(i64::from(reward.n)))
                .ok_or_else(|| fail("limit", "Linh Thạch đã đạt giới hạn."))?;
            player.save["stones"] = json!(next);
        } else {
            if !super::super::public_rules::can_add(state, &player.save, &reward.id, reward.n) {
                return Err(fail("inventory","Túi đã đầy hoặc vật phẩm đạt giới hạn. Dọn túi rồi mở lại Sự Kiện để nhận quà."));
            }
            super::super::public_rules::add_bound(&mut player.save, &reward.id, reward.n);
        }
    }
    Ok(())
}

fn in_midnight_window(rules: &Rules, now: i64) -> bool {
    now >= rules.midnight
        && now
            < rules
                .midnight
                .saturating_add(rules.midnight_window_ms)
                .min(rules.ends)
}

/// Pure draft mutation: combat persists the presence marker and reward with its
/// own atomic frame. Do not start a nested transaction from the combat draft.
pub(super) fn mark_presence(state: &AppState, player: &mut OnlinePlayer, now: i64) -> bool {
    // Most frames are outside the attendance window. Avoid allocating reward
    // tables or parsing the annual configuration in the ordinary combat tick.
    if let Some(configured) = state
        .runtime_document("public_events")
        .and_then(|d| d.get("tanNien").cloned())
    {
        let (Some(midnight), Some(window), Some(ends)) = (
            configured["midnight"].as_i64(),
            configured["midnightWindowMs"].as_i64(),
            configured["ends"].as_i64(),
        ) else {
            return false;
        };
        if configured["enabled"] != true
            || now < midnight
            || now >= midnight.saturating_add(window).min(ends)
            || (player.save[BOOK]["id"] == configured["id"]
                && player.save[BOOK]["presentAt"].is_i64())
        {
            return false;
        }
    } else {
        let Some(local_ms) = now.checked_add(25_200_000) else {
            return false;
        };
        if local_ms.rem_euclid(86_400_000) >= 300_000 {
            return false;
        }
        let Some(local) = Utc.timestamp_millis_opt(local_ms).single() else {
            return false;
        };
        if local.month() != 1
            || local.day() != 1
            || (player.save[BOOK]["id"] == format!("tan_nien_{}", local.year())
                && player.save[BOOK]["presentAt"].is_i64())
        {
            return false;
        }
    }
    let Some(rules) = rules(state, now) else {
        return false;
    };
    if !rules.enabled || !in_midnight_window(&rules, now) || !eligible(state, player, &rules) {
        return false;
    }
    let mut book = saved(player, &rules);
    if book["presentAt"].is_i64() || book["g"] == true {
        return false;
    }
    book["presentAt"] = json!(now);
    let mut staged = player.clone();
    if give(state, &mut staged, &rules.midnight_rewards).is_ok() {
        book["g"] = json!(true);
        *player = staged;
    }
    player.save[BOOK] = book;
    true
}

pub(super) fn preview(state: &AppState, player: &OnlinePlayer, now: i64) -> Value {
    let Some(rules) = rules(state, now) else {
        return fail("configuration", "Lịch Tân Niên chưa hợp lệ.");
    };
    let Some(fired) = counter(state, &rules) else {
        return fail("configuration", "Sổ pháo hoa chưa hợp lệ.");
    };
    view(state, player, &rules, fired, now)
}

/// Returns whether this call committed a new launch. Retries return the exact
/// recorded reply without sending another room effect or incrementing counters.
pub(super) fn handle(
    state: &AppState,
    player: &mut OnlinePlayer,
    command: &str,
    payload: &Value,
    now: i64,
) -> (Value, bool) {
    if player.id != player.user_id
        || player.tx.is_closed()
        || !state.accounts.contains_key(&player.user_id)
        || !state.active_sessions.contains_key(&player.user_id)
        || crate::admin::is_banned(state, &player.user_id)
    {
        return (
            fail("auth", "Vui lòng đăng nhập để tham gia Tân Niên."),
            false,
        );
    }
    let Some(rules) = rules(state, now) else {
        return (fail("configuration", "Lịch Tân Niên chưa hợp lệ."), false);
    };
    let Some(fired) = counter(state, &rules) else {
        return (fail("configuration", "Sổ pháo hoa chưa hợp lệ."), false);
    };
    let launch = command == "tanNien.phong";
    if !launch && command != "tanNien.xem" {
        return (fail("invalid", "Lệnh Tân Niên không hợp lệ."), false);
    }
    let session = state
        .active_sessions
        .get(&player.user_id)
        .map(|s| format!("{:x}", Sha256::digest(s.as_bytes())))
        .unwrap();
    let Some(rid) = payload["rid"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= SAFE_INTEGER)
    else {
        return (fail("invalid", "Mã yêu cầu Tân Niên không hợp lệ."), false);
    };
    let mut book = saved(player, &rules);
    if launch && book["session"] == session {
        if let Some(reply) = book["receipts"].get(rid.to_string()).cloned() {
            let result = state.transact_player_state(player, |_| (reply, false));
            return (
                result.unwrap_or_else(|_| fail("storage", "Đang đồng bộ pháo hoa. Hãy thử lại.")),
                false,
            );
        }
        if book["lastRid"].as_u64().is_some_and(|last| rid <= last) {
            return (fail("stale", "Yêu cầu đã cũ. Hãy mở lại Sự Kiện."), false);
        }
    }
    let mut staged = player.clone();
    let open = rules.enabled && now >= rules.begins && now < rules.ends;
    let qualified = eligible(state, player, &rules);
    if launch
        && (!open || !qualified || player.downed || !player.hp.is_finite() || player.hp <= 0.0)
    {
        return (
            fail(
                "not_open",
                if !open {
                    "Tân Niên chưa mở hoặc đã kết thúc."
                } else {
                    "Cần đủ cảnh giới và không trọng thương để phóng pháo."
                },
            ),
            false,
        );
    }
    let mut changed = false;
    if open && qualified {
        let today = (now + 25_200_000).div_euclid(86_400_000);
        if book["dailyDay"].as_i64() != Some(today)
            && (!launch || bag_item_count(&staged.save, FIREWORK) == 0)
        {
            if let Err(error) = give(
                state,
                &mut staged,
                &[Reward {
                    id: FIREWORK.into(),
                    n: rules.daily_fireworks,
                }],
            ) {
                return (error, false);
            }
            book["dailyDay"] = json!(today);
            changed = true;
        }
        if in_midnight_window(&rules, now) && !book["presentAt"].is_i64() {
            book["presentAt"] = json!(now);
            changed = true;
        }
    }
    let mut next_fired = fired;
    let mut color = 0;
    if launch {
        if book["lastAt"]
            .as_i64()
            .is_some_and(|at| at > 0 && now.saturating_sub(at) < rules.cooldown_ms)
        {
            return (
                fail("cooldown", "Chờ một chút trước khi phóng pháo tiếp."),
                false,
            );
        }
        if !remove_bag_item(&mut staged.save, FIREWORK, 1) {
            return (fail("inventory", "Không còn Pháo Hoa Tân Niên."), false);
        }
        let Some(next) = fired.checked_add(1).filter(|n| *n <= SAFE_INTEGER) else {
            return (fail("limit", "Sổ pháo hoa đã đầy."), false);
        };
        let Some(personal) = book["p"]
            .as_u64()
            .and_then(|n| n.checked_add(1))
            .filter(|n| *n <= SAFE_INTEGER)
        else {
            return (fail("limit", "Sổ pháo hoa cá nhân chưa hợp lệ."), false);
        };
        next_fired = next;
        color = (next % 6) as u8;
        book["p"] = json!(personal);
        book["lastAt"] = json!(now);
        changed = true;
    }
    if qualified && rules.enabled {
        let reached = rules
            .thresholds
            .iter()
            .filter(|n| next_fired >= **n)
            .count();
        let claimed = book["m"].as_u64().unwrap_or(0) as usize;
        if claimed > rules.milestone_rewards.len() {
            return (fail("configuration", "Sổ Lì Xì chưa hợp lệ."), false);
        }
        if book["p"].as_u64().unwrap_or(0) >= rules.minimum_fired {
            for rewards in rules.milestone_rewards.iter().take(reached).skip(claimed) {
                if let Err(error) = give(state, &mut staged, rewards) {
                    return (error, false);
                }
            }
            if reached > claimed {
                book["m"] = json!(reached);
                changed = true;
            }
        }
        if book["presentAt"].is_i64() && book["g"] != true {
            if let Err(error) = give(state, &mut staged, &rules.midnight_rewards) {
                return (error, false);
            }
            book["g"] = json!(true);
            changed = true;
        }
    }
    staged.save[BOOK] = book.clone();
    let mut reply = view(state, &staged, &rules, next_fired, now);
    if launch {
        // Keep retry receipts small: the bag launch callback needs only these
        // counters and the effect color; the full calendar is fetched by xem.
        reply = json!({"ok":true,"id":rules.id,"p":book["p"],"dem":next_fired,
            "m":color,"con":bag_item_count(&staged.save,FIREWORK),"serverNow":now});
        if book["session"] != session {
            book["receipts"] = json!({});
        }
        book["session"] = json!(session);
        book["lastRid"] = json!(rid);
        book["receipts"][rid.to_string()] = reply.clone();
        let rows = book["receipts"].as_object_mut().unwrap();
        while rows.len() > 64 {
            let key = rows
                .keys()
                .min_by_key(|k| k.parse::<u64>().unwrap_or(0))
                .cloned()
                .unwrap();
            rows.remove(&key);
        }
        staged.save[BOOK] = book;
    }
    let ledger = json!({"id":rules.id,"fired":next_fired});
    match state.transact_player_document_state(player, LEDGER, &ledger, |player| {
        if changed {
            *player = staged;
        }
        (reply, changed)
    }) {
        Ok(reply) => {
            if changed {
                push_player_state(player, command, None);
            }
            (reply, launch)
        }
        Err(error) => {
            tracing::error!(%error,command,published=error.published,"New Year transaction failed");
            if error.published {
                push_player_state(player, command, None);
            }
            (
                json!({"ok":false,"code":"storage","pending":error.published,"applied":error.published,
                "why":if error.published {"Pháo hoa đã ghi nhận, đang đồng bộ lưu trữ. Hãy thử lại cùng yêu cầu."} else {"Chưa lưu được pháo hoa. Vật phẩm và quà chưa thay đổi; hãy thử lại."}}),
                false,
            )
        }
    }
}

#[cfg(test)]
#[path = "social_tan_nien_tests.rs"]
mod tests;
