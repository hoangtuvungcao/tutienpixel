//! Closed placements outlive account deletion; delivery stays in the player's
//! normal save draft, atomically with its paid receipt. Freezing a table never
//! marks a prize delivered, so a later inventory failure remains retryable.
use super::*;
use crate::systems::combat::add_stones;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const DOCUMENT: &str = "van_can_weekly";
// Local retention policy: one year of closed top-ten tables (at most 520 rows).
// The monotonic floor prevents an expired table from ever being reconstructed
// from a smaller set of surviving accounts and paying a new first prize.
const RETAIN_WEEKS: i64 = 52;

#[derive(Clone, Serialize, Deserialize)]
struct Standing {
    user_id: String,
    name: String,
    weight: u64,
    fish: String,
    at: i64,
}

#[derive(Serialize, Deserialize)]
struct ClosedStandings {
    version: u8,
    floor: i64,
    weeks: BTreeMap<i64, Vec<Standing>>,
}

pub(super) fn record(save: &Value, target: i64) -> Option<Value> {
    let stats = &save["flags"]["svVcStats"];
    let history = &stats["weeks"][target.to_string()];
    let record = if history.is_object() {
        history
    } else if stats["week"].as_i64() == Some(target) {
        &stats["tuan"]
    } else {
        return None;
    };
    let fish = record["ca"].as_str()?;
    (record["can"].as_u64()? > 0 && groups().iter().any(|(_, ids, _)| ids.contains(&fish)))
        .then(|| record.clone())
}

fn candidates(state: &AppState, p: Option<&OnlinePlayer>, target: i64) -> Vec<Standing> {
    let mut rows = Vec::new();
    for account in state.accounts.iter() {
        let live = p.filter(|p| account.user_id == p.user_id);
        let save = live.map(|p| &p.save).unwrap_or(&account.save);
        if let Some(record) = record(save, target) {
            let appearance = live.map(|p| &p.appearance).unwrap_or(&account.appearance);
            rows.push(Standing {
                user_id: account.user_id.clone(),
                name: appearance["name"]
                    .as_str()
                    .unwrap_or(&account.username)
                    .chars()
                    .take(80)
                    .collect(),
                weight: record["can"].as_u64().unwrap_or(0),
                fish: record["ca"].as_str().unwrap_or("").to_owned(),
                at: record["at"].as_i64().unwrap_or(i64::MAX),
            });
        }
    }
    rows.sort_by(|a, b| {
        b.weight
            .cmp(&a.weight)
            .then_with(|| a.at.cmp(&b.at))
            .then_with(|| a.user_id.cmp(&b.user_id))
    });
    rows.truncate(10);
    rows
}

fn closed_weeks(save: &Value, now: i64) -> BTreeSet<i64> {
    let mut weeks = BTreeSet::new();
    let stats = &save["flags"]["svVcStats"];
    if let Some(entries) = stats["weeks"].as_object() {
        weeks.extend(entries.keys().filter_map(|key| key.parse::<i64>().ok()));
    }
    if let Some(old) = stats["week"].as_i64() {
        weeks.insert(old);
    }
    weeks.retain(|old| {
        *old < week(now) && *old >= week(now) - RETAIN_WEEKS && record(save, *old).is_some()
    });
    weeks
}

fn prepare(
    state: &AppState,
    p: Option<&OnlinePlayer>,
    previous: Option<Value>,
    targets: &BTreeSet<i64>,
    now: i64,
) -> anyhow::Result<Value> {
    let mut book: ClosedStandings = match previous {
        Some(value) => serde_json::from_value(value)?,
        None => ClosedStandings {
            version: 1,
            floor: week(now) - RETAIN_WEEKS,
            weeks: BTreeMap::new(),
        },
    };
    anyhow::ensure!(
        book.version == 1 && book.weeks.len() <= RETAIN_WEEKS as usize,
        "Invalid closed fishing standings"
    );
    anyhow::ensure!(
        book.weeks.values().all(|rows| {
            let mut ids = BTreeSet::new();
            rows.len() <= 10
                && rows.iter().all(|row| {
                    !row.user_id.is_empty()
                        && row.user_id.len() <= 128
                        && row.name.chars().count() <= 80
                        && row.weight > 0
                        && ids.insert(&row.user_id)
                        && groups()
                            .iter()
                            .any(|(_, fish, _)| fish.contains(&row.fish.as_str()))
                })
        }),
        "Invalid closed fishing placements"
    );
    book.floor = book.floor.max(week(now) - RETAIN_WEEKS);
    book.weeks.retain(|target, _| *target >= book.floor);
    for target in targets
        .iter()
        .copied()
        .filter(|target| *target >= book.floor && *target < week(now))
    {
        book.weeks
            .entry(target)
            .or_insert_with(|| candidates(state, p, target));
    }
    anyhow::ensure!(
        book.weeks.len() <= RETAIN_WEEKS as usize,
        "Closed fishing standings retention exceeded"
    );
    Ok(serde_json::to_value(book)?)
}

fn freeze(
    state: &AppState,
    p: &OnlinePlayer,
    targets: &BTreeSet<i64>,
    now: i64,
) -> anyhow::Result<ClosedStandings> {
    let value = state.prepare_account_independent_document(DOCUMENT, |previous| {
        prepare(state, Some(p), previous, targets, now)
    })?;
    Ok(serde_json::from_value(value)?)
}

/// The caller already excludes account mutations/deletion with the exclusive
/// persistence barrier. Returning the document lets deletion commit it in the
/// very same transaction as removal, without taking the barrier recursively.
pub(crate) fn deletion_document(
    state: &AppState,
    save: &Value,
    now: i64,
) -> anyhow::Result<Option<(String, Value)>> {
    let targets = closed_weeks(save, now);
    let previous = state.runtime_document(DOCUMENT);
    if targets.is_empty() && previous.is_none() {
        return Ok(None);
    }
    let next = prepare(state, None, previous.clone(), &targets, now)?;
    Ok((previous.as_ref() != Some(&next)).then(|| (DOCUMENT.to_owned(), next)))
}

pub(super) fn ranks(state: &AppState, p: &OnlinePlayer, target: i64) -> Vec<(String, Value)> {
    let now = AppState::now_ms();
    let rows = if target >= week(now) {
        candidates(state, Some(p), target)
    } else {
        match freeze(state, p, &BTreeSet::from([target]), now) {
            Ok(book) => book.weeks.get(&target).cloned().unwrap_or_default(),
            Err(error) => {
                tracing::error!(%error, "Cannot freeze closed fishing standings");
                return Vec::new();
            }
        }
    };
    rows.into_iter().map(|row| {
        let public = json!({"ten":row.name,"can":row.weight,"ca":row.fish,"at":row.at,"la":row.user_id == p.user_id});
        (row.user_id, public)
    }).collect()
}

pub(super) fn due(p: &OnlinePlayer, now: i64) -> bool {
    !pending(p, now).is_empty()
}

fn pending(p: &OnlinePlayer, now: i64) -> BTreeSet<i64> {
    let mut weeks = closed_weeks(&p.save, now);
    weeks.retain(|old| p.save["flags"]["svVcWeeklyPaid"][old.to_string()].is_null());
    weeks
}

fn rewards(rank: usize) -> (i64, Vec<(&'static str, u32, bool)>) {
    match rank {
        1 => (
            3000,
            vec![
                ("danh_hieu_van_can_dieu_khach", 1, true),
                ("con_bang_giap", 1, false),
                ("ngu_lan", 60, true),
                ("phu_kim_o", 2, true),
                ("phu_kim_long", 2, true),
            ],
        ),
        2 => (
            2000,
            vec![
                ("ngu_lan", 45, true),
                ("yeu_dan_cap_3", 1, true),
                ("manh_yeu_dan_cap_3", 2, true),
                ("phu_kim_o", 1, true),
                ("phu_kim_long", 1, true),
                ("nguu_sung", 1, true),
                ("nanh_ho", 1, true),
            ],
        ),
        3 => (
            1500,
            vec![
                ("ngu_lan", 35, true),
                ("yeu_dan_cap_3", 1, true),
                ("manh_yeu_dan_cap_3", 1, true),
                ("phu_kim_o", 1, true),
                ("nguu_sung", 1, true),
                ("nanh_ho", 1, true),
            ],
        ),
        4..=6 => (
            1000,
            vec![
                ("ngu_lan", 20, true),
                ("manh_yeu_dan_cap_3", 1, true),
                ("phu_kim_giap", 2, true),
                ("nguu_sung", 1, true),
            ],
        ),
        7..=10 => (
            600,
            vec![
                ("ngu_lan", 20, true),
                ("manh_yeu_dan_cap_3", 1, true),
                ("phu_kim_giap", 1, true),
                ("nanh_ho", 1, true),
            ],
        ),
        _ => (0, vec![]),
    }
}

pub(super) fn claim(state: &AppState, p: &mut OnlinePlayer, now: i64) -> bool {
    let pending = pending(p, now);
    if pending.is_empty() {
        return false;
    }
    let book = match freeze(state, p, &pending, now) {
        Ok(book) => book,
        Err(error) => {
            tracing::error!(%error, "Cannot close fishing week before reward");
            return false;
        }
    };
    let mut changed = false;
    for old in pending.into_iter().take(16) {
        let rank = book
            .weeks
            .get(&old)
            .into_iter()
            .flatten()
            .position(|row| row.user_id == p.user_id)
            .map(|index| index + 1)
            .unwrap_or(0);
        let (stones, items) = rewards(rank);
        let grants: Vec<_> = items.iter().map(|(id, qty, _)| (*id, *qty)).collect();
        if !seed_rules::can_add(state, &p.save, &grants) {
            break;
        }
        add_stones(&mut p.save, stones);
        for (id, qty, bound) in items {
            add_bag_item(&mut p.save, id, qty);
            if bound {
                if !p.save["bound"].is_object() {
                    p.save["bound"] = json!({});
                }
                p.save["bound"][id] = json!(p.save["bound"][id]
                    .as_u64()
                    .unwrap_or(0)
                    .saturating_add(u64::from(qty))
                    .min(u64::from(bag_item_count(&p.save, id))));
            }
        }
        if !p.save["flags"]["svVcWeeklyPaid"].is_object() {
            p.save["flags"]["svVcWeeklyPaid"] = json!({});
        }
        p.save["flags"]["svVcWeeklyPaid"][old.to_string()] = json!({"rank":rank,"at":now});
        changed = true;
        if rank > 0 && rank <= 10 {
            packet(
                p,
                json!({"act":"thuongTuan","hang":rank,"tuan":old,"toast":format!("Đã nhận thưởng câu cá tuần hạng {rank}. ")}),
            );
        }
    }
    if changed {
        push_player_state(p, "vc.weekly", None);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;

    #[test]
    fn exact_public_reward_schedule_and_binding_are_materialized() {
        let state = test_support::state();
        for rank in 1..=10 {
            let (stones, rewards) = rewards(rank);
            assert!(stones > 0);
            for (id, qty, bound) in rewards {
                assert!(state.game_data["ITEMS"].get(id).is_some(), "{id}");
                assert!(qty > 0);
                assert_eq!(bound, id != "con_bang_giap");
            }
        }
        assert_eq!(rewards(1).0, 3000);
        assert_eq!(rewards(10).0, 600);
        assert!(rewards(11).1.is_empty());
    }

    #[test]
    fn closed_week_ranking_drives_each_prize_tier_and_excludes_eleventh_place() {
        let state = test_support::state();
        let now = AppState::now_ms();
        let old = week(now) - 1;
        let mut players = Vec::new();
        for index in 0..11 {
            let mut account = state
                .create_or_get_guest(&format!("fishing-weekly-rank-{index}"), &Default::default());
            let mut p = test_support::player(&state);
            p.user_id = account.user_id.clone();
            p.save["bag"] = json!({});
            p.save["bound"] = json!({});
            p.save["stones"] = json!(0);
            p.save["flags"]["svVcStats"] = json!({"week":old,
                "tuan":{"ca":LINH[0],"can":20_000-index,"at":now-WEEK_MS}});
            account.save = p.save.clone();
            state.accounts.insert(account.user_id.clone(), account);
            players.push(p);
        }
        for (index, mut p) in players.into_iter().enumerate() {
            let rank = index + 1;
            assert!(claim(&state, &mut p, now));
            let (stones, scales, fragment, armor) = match rank {
                1 => (3000, 60, 0, 1),
                2 => (2000, 45, 2, 0),
                3 => (1500, 35, 1, 0),
                4..=6 => (1000, 20, 1, 0),
                7..=10 => (600, 20, 1, 0),
                _ => (0, 0, 0, 0),
            };
            assert_eq!(p.save["stones"], stones, "rank {rank}");
            assert_eq!(bag_item_count(&p.save, "ngu_lan"), scales);
            assert_eq!(bag_item_count(&p.save, "manh_yeu_dan_cap_3"), fragment);
            assert_eq!(bag_item_count(&p.save, "con_bang_giap"), armor);
            assert!(p.save["bound"]["con_bang_giap"].is_null());
            assert_eq!(
                p.save["bound"]["ngu_lan"].as_u64().unwrap_or(0),
                u64::from(scales)
            );
            assert_eq!(
                p.save["flags"]["svVcWeeklyPaid"][old.to_string()]["rank"],
                if rank <= 10 { rank } else { 0 }
            );
            assert!(!claim(&state, &mut p, now + 1));
        }
    }

    fn competitor(
        state: &std::sync::Arc<AppState>,
        username: &str,
        weight: u64,
        now: i64,
    ) -> OnlinePlayer {
        let mut account = state.create_or_get_guest(username, &Default::default());
        let mut p = test_support::player(state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id.clone();
        p.map_id = "duoc_vien".into();
        p.save["bag"] = json!({});
        p.save["bound"] = json!({});
        p.save["stones"] = json!(0);
        let old = week(now) - 1;
        p.save["flags"]["svVcStats"] = json!({"week":old,
            "tuan":{"ca":LINH[0],"can":weight,"at":now-WEEK_MS}});
        account.save = p.persisted_save();
        account.map_id = p.map_id.clone();
        state.accounts.insert(account.user_id.clone(), account);
        p
    }

    async fn settle(state: &AppState, p: OnlinePlayer, now: i64) -> OnlinePlayer {
        let room = state.get_or_create_room("duoc_vien", 1);
        let mut room = room.write().await;
        let id = p.id.clone();
        room.players.insert(id.clone(), p);
        crate::systems::inventory::tick_fishing(state, &mut room, now);
        room.players.remove(&id).unwrap()
    }

    fn restore(state: &AppState, old: &OnlinePlayer) -> OnlinePlayer {
        let account = state.accounts.get(&old.user_id).unwrap();
        let mut p = old.clone();
        p.save = account.save.clone();
        p.appearance = account.appearance.clone();
        p
    }

    #[tokio::test]
    async fn first_prize_claim_then_account_deletion_and_restart_never_promotes_second_prize() {
        let state = test_support::state();
        let now = AppState::now_ms();
        let old = week(now) - 1;
        let first = competitor(&state, "weekly-closed-first", 20_000, now);
        let second = competitor(&state, "weekly-closed-second", 19_000, now);
        state.try_save_accounts().unwrap();

        let first = settle(&state, first, now).await;
        assert_eq!(first.save["stones"], 3000);
        assert_eq!(bag_item_count(&first.save, "con_bang_giap"), 1);
        let first_account = state.accounts.get(&first.user_id).unwrap().clone();
        state
            .delete_verified_account_durable(&first_account)
            .unwrap();

        let restarted = test_support::restart(&state);
        assert!(!restarted.accounts.contains_key(&first.user_id));
        let second = settle(&restarted, restore(&restarted, &second), now + 1).await;
        assert_eq!(second.save["stones"], 2000);
        assert_eq!(bag_item_count(&second.save, "ngu_lan"), 45);
        assert_eq!(bag_item_count(&second.save, "con_bang_giap"), 0);
        assert_eq!(
            second.save["flags"]["svVcWeeklyPaid"][old.to_string()]["rank"],
            2
        );
        let repeated = settle(&restarted, second.clone(), now + 2).await;
        assert_eq!(repeated.save, second.save);
    }

    #[tokio::test]
    async fn deletion_before_the_first_claim_freezes_the_original_closed_placements_atomically() {
        let state = test_support::state();
        let now = AppState::now_ms();
        let old = week(now) - 1;
        let first = competitor(&state, "weekly-delete-unclaimed-first", 20_000, now);
        let second = competitor(&state, "weekly-delete-unclaimed-second", 19_000, now);
        state.try_save_accounts().unwrap();
        let first_account = state.accounts.get(&first.user_id).unwrap().clone();

        test_support::fail_document(&state, DOCUMENT, true);
        assert!(state
            .delete_verified_account_durable(&first_account)
            .is_err());
        assert!(state.accounts.contains_key(&first.user_id));
        assert!(state.runtime_document(DOCUMENT).is_none());
        assert!(test_support::saved_accounts(&state)
            .iter()
            .any(|account| account.user_id == first.user_id));
        test_support::fail_document(&state, DOCUMENT, false);
        state
            .delete_verified_account_durable(&first_account)
            .unwrap();

        let restarted = test_support::restart(&state);
        let second = settle(&restarted, restore(&restarted, &second), now + 1).await;
        assert_eq!(second.save["stones"], 2000);
        assert_eq!(
            second.save["flags"]["svVcWeeklyPaid"][old.to_string()]["rank"],
            2
        );
    }

    #[tokio::test]
    async fn failed_table_or_reward_save_never_marks_delivery_and_retry_uses_the_frozen_rank() {
        let state = test_support::state();
        let now = AppState::now_ms();
        let old = week(now) - 1;
        let first = competitor(&state, "weekly-closed-save-failure", 20_000, now);
        state.try_save_accounts().unwrap();

        test_support::fail_document(&state, DOCUMENT, true);
        let untouched = settle(&state, first.clone(), now).await;
        assert_eq!(untouched.save, first.save);
        assert!(state.runtime_document(DOCUMENT).is_none());
        test_support::fail_document(&state, DOCUMENT, false);
        test_support::fail_writes(&state, true);
        let untouched = settle(&state, untouched, now + 1).await;
        assert_eq!(untouched.save, first.save);
        assert!(
            state.runtime_document(DOCUMENT).is_some(),
            "freezing contains no paid receipt and is safe before delivery"
        );
        assert!(untouched.save["flags"]["svVcWeeklyPaid"][old.to_string()].is_null());
        assert_eq!(
            test_support::saved_accounts(&state)
                .iter()
                .find(|account| account.user_id == first.user_id)
                .unwrap()
                .save["stones"],
            0
        );

        test_support::fail_writes(&state, false);
        let first = settle(&state, untouched, now + 2).await;
        assert_eq!(first.save["stones"], 3000);
        let restarted = test_support::restart(&state);
        let repeated = settle(&restarted, restore(&restarted, &first), now + 3).await;
        assert_eq!(repeated.save["stones"], 3000);
        assert_eq!(bag_item_count(&repeated.save, "con_bang_giap"), 1);
    }

    #[test]
    fn retained_tables_are_bounded_and_expired_weeks_cannot_be_rebuilt_or_rewarded() {
        let state = test_support::state();
        let now = AppState::now_ms();
        let mut p = competitor(&state, "weekly-closed-retention", 20_000, now);
        let row = candidates(&state, Some(&p), week(now) - 1).remove(0);
        let oldest = week(now) - RETAIN_WEEKS;
        let previous = ClosedStandings {
            version: 1,
            floor: oldest,
            weeks: (oldest..week(now))
                .map(|target| (target, vec![row.clone()]))
                .collect(),
        };
        let later = now + WEEK_MS;
        let value = prepare(
            &state,
            Some(&p),
            Some(serde_json::to_value(previous).unwrap()),
            &BTreeSet::from([oldest, week(now)]),
            later,
        )
        .unwrap();
        let book: ClosedStandings = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(book.weeks.len(), RETAIN_WEEKS as usize);
        assert_eq!(book.floor, oldest + 1);
        assert!(!book.weeks.contains_key(&oldest));
        state.save_runtime_document(DOCUMENT, &value).unwrap();
        p.save["flags"]["svVcStats"] = json!({"week":oldest,
            "tuan":{"ca":LINH[0],"can":20_000,"at":now-WEEK_MS}});
        assert!(!due(&p, later));
        assert!(!claim(&state, &mut p, later));
        assert!(ranks(&state, &p, oldest).is_empty());
        assert_eq!(p.save["stones"], 0);
    }
}
