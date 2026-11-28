//! The public client's 30-day check-in calendar, committed before replying.
use crate::state::{AppState, OnlinePlayer};
use crate::systems::combat::add_stones;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    flag: String,
    minimum_realm: String,
    tournament_flag: String,
    rewards: Vec<Vec<Reward>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Reward {
    id: String,
    n: u32,
}

fn rules(state: &AppState) -> Option<Rules> {
    let rules: Rules = serde_json::from_value(state.runtime_document("daily_checkin")?).ok()?;
    if rules.flag.is_empty()
        || rules.tournament_flag.is_empty()
        || rules.flag == rules.tournament_flag
        || rules.rewards.len() != 30
        || rules.rewards.iter().any(|day| {
            day.is_empty()
                || day.iter().any(|reward| {
                    reward.n == 0
                        || reward.n > 9999
                        || state.game_data["ITEMS"].get(&reward.id).is_none()
                })
        })
    {
        return None;
    }
    Some(rules)
}

pub(super) fn handle(
    state: &AppState,
    player: &mut OnlinePlayer,
    payload: &Value,
    now: i64,
) -> Value {
    super::commit_gameplay(state, player, "phucloi.diemdanh", payload, |player| {
        let Some(rules) = rules(state) else {
            return super::public_rules::fail("Lịch điểm danh chưa được cấu hình hợp lệ.");
        };
        let Some(realms) = state.game_data["REALMS"].as_array() else {
            return super::public_rules::fail("Danh mục cảnh giới chưa hợp lệ.");
        };
        let Some(required) = realms
            .iter()
            .position(|realm| realm["id"] == rules.minimum_realm)
        else {
            return super::public_rules::fail("Cảnh giới điểm danh chưa được cấu hình hợp lệ.");
        };
        let eligible = realms
            .iter()
            .position(|realm| realm["id"] == player.save["realm"])
            .is_some_and(|index| index >= required);
        if !eligible {
            let name = realms[required]["name"]
                .as_str()
                .unwrap_or("Luyện Khí tầng 7");
            return json!({"ok":false,"why":format!("Cần đạt {name} mới điểm danh được.")});
        }
        let today = (now + 25_200_000).div_euclid(86_400_000);
        let saved = &player.save["flags"][&rules.flag];
        // Do not grant a second reward on the day of an older server's claim.
        if saved["ngay"].as_i64() == Some(today)
            || player.save["svDiemDanh"].as_i64() == Some(today)
        {
            return super::public_rules::fail("Hôm nay đã điểm danh rồi.");
        }
        if player.save["flags"][&rules.tournament_flag].as_i64() != Some(today) {
            return super::public_rules::fail(
                "Hôm nay cần dự một kỳ Đại Hội Tu Tiên (vào đài ít nhất một trận) mới điểm danh được.",
            );
        }
        let total = saved["tong"].as_u64().unwrap_or(0);
        let Some(next_total) = total
            .checked_add(1)
            .filter(|value| *value <= i32::MAX as u64)
        else {
            return super::public_rules::fail("Sổ điểm danh không hợp lệ.");
        };
        let index = (total % rules.rewards.len() as u64) as usize;
        let rewards = &rules.rewards[index];
        for reward in rewards {
            if reward.id == "linh_thach" {
                let Some(stones) = player.save["stones"].as_i64().filter(|value| *value >= 0)
                else {
                    return super::public_rules::fail("Số Linh Thạch không hợp lệ.");
                };
                if stones.checked_add(i64::from(reward.n)).is_none() {
                    return super::public_rules::fail("Số Linh Thạch đã đạt giới hạn.");
                }
                add_stones(&mut player.save, i64::from(reward.n));
            } else {
                if !super::public_rules::can_add(state, &player.save, &reward.id, reward.n) {
                    let name = state.game_data["ITEMS"][&reward.id]["name"]
                        .as_str()
                        .unwrap_or(&reward.id);
                    return json!({"ok":false,"why":format!("Túi đã đầy {name}.")});
                }
                super::public_rules::add_bound(&mut player.save, &reward.id, reward.n);
            }
        }
        super::public_rules::flags(&mut player.save)[&rules.flag] =
            json!({"ngay":today,"tong":next_total});
        if let Some(save) = player.save.as_object_mut() {
            save.remove("svDiemDanh");
        }
        json!({"ok":true,"ngay":index+1,"tong":next_total,"qua":rewards})
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use std::sync::Arc;

    const NOW: i64 = 1_795_838_400_000;

    fn fixture() -> (Arc<AppState>, OnlinePlayer) {
        let state = test_support::state();
        let seed =
            serde_json::from_str(crate::database::seed_document_text("daily_checkin").unwrap())
                .unwrap();
        state.save_runtime_document("daily_checkin", &seed).unwrap();
        let mut player = test_support::player(&state);
        player.save["realm"] = json!("luyen_khi_7");
        player.save["stones"] = json!(0);
        player.save["flags"]["dai_hoi_ngay"] = json!((NOW + 25_200_000) / 86_400_000);
        super::super::transactions::enroll(&state, &player);
        (state, player)
    }

    #[test]
    fn daily_checkin_checks_realm_and_actual_tournament_participation() {
        let (state, mut player) = fixture();
        player.save["realm"] = json!("luyen_khi_6");
        let before = player.save.clone();
        assert_eq!(
            handle(&state, &mut player, &json!({"realm":"ket_dan_1"}), NOW)["ok"],
            false
        );
        assert_eq!(player.save, before);
        player.save["realm"] = json!("luyen_khi_7");
        player.save["flags"]["dai_hoi_ngay"] = json!(0);
        assert_eq!(
            handle(
                &state,
                &mut player,
                &json!({"dai_hoi_ngay":(NOW+25_200_000)/86_400_000}),
                NOW
            )["ok"],
            false
        );
        assert_eq!(player.save["stones"], 0);
        assert!(player.save["flags"]["phuc_loi_diem_danh"].is_null());
    }

    #[test]
    fn daily_checkin_matches_calendar_binds_items_and_wraps_without_resetting_on_missed_days() {
        let (state, mut player) = fixture();
        let first = handle(
            &state,
            &mut player,
            &json!({"ngay":30,"qua":[{"id":"linh_thach","n":9999}]}),
            NOW,
        );
        assert_eq!(
            first,
            json!({"ok":true,"ngay":1,"tong":1,"qua":[{"id":"linh_thach","n":200}]})
        );
        assert_eq!(player.save["stones"], 200);
        let skipped_days = NOW + 3 * 86_400_000;
        player.save["flags"]["dai_hoi_ngay"] = json!((skipped_days + 25_200_000) / 86_400_000);
        assert_eq!(
            handle(&state, &mut player, &json!({}), skipped_days)["ngay"],
            2
        );
        assert_eq!(player.save["bag"]["pha_canh_dan"], 1);
        assert_eq!(player.save["bound"]["pha_canh_dan"], 1);

        player.save["flags"]["phuc_loi_diem_danh"] = json!({"tong":29,"ngay":0});
        assert_eq!(
            handle(&state, &mut player, &json!({}), skipped_days)["ngay"],
            30
        );
        assert_eq!(player.save["bag"]["hop_y_phuc"], 1);
        assert_eq!(player.save["bound"]["hop_y_phuc"], 1);
        let next_day = skipped_days + 86_400_000;
        player.save["flags"]["dai_hoi_ngay"] = json!((next_day + 25_200_000) / 86_400_000);
        let wrapped = handle(&state, &mut player, &json!({}), next_day);
        assert_eq!(wrapped["ngay"], 1);
        assert_eq!(wrapped["tong"], 31);
        assert_eq!(player.save["stones"], 400);
    }

    #[test]
    fn daily_checkin_receipt_survives_retry_and_restart_and_blocks_duplicate_claim() {
        let (state, mut player) = fixture();
        state
            .active_sessions
            .insert(player.user_id.clone(), "checkin-session".into());
        let payload = json!({"rid":1});
        let first = handle(&state, &mut player, &payload, NOW);
        assert_eq!(first["ok"], true);
        assert_eq!(handle(&state, &mut player, &payload, NOW), first);
        assert_eq!(player.save["stones"], 200);
        let restored = test_support::restart(&state);
        player.save = restored.accounts.get(&player.user_id).unwrap().save.clone();
        restored
            .active_sessions
            .insert(player.user_id.clone(), "checkin-session".into());
        assert_eq!(handle(&restored, &mut player, &payload, NOW), first);
        assert_eq!(
            handle(&restored, &mut player, &json!({"rid":2}), NOW)["ok"],
            false
        );
        assert_eq!(player.save["stones"], 200);
        assert_eq!(player.save["flags"]["phuc_loi_diem_danh"]["tong"], 1);

        player.save["realm"] = json!("luyen_khi_6");
        assert_eq!(handle(&restored, &mut player, &payload, NOW), first);
        restored
            .save_runtime_document("daily_checkin", &Value::Null)
            .unwrap();
        assert_eq!(handle(&restored, &mut player, &payload, NOW), first);
        assert_eq!(
            handle(&restored, &mut player, &json!({"rid":3}), NOW)["ok"],
            false
        );
        assert_eq!(player.save["stones"], 200);
    }

    #[test]
    fn daily_checkin_rejected_storage_or_full_bag_leaves_no_reward_or_claim() {
        let (state, mut player) = fixture();
        let before = player.save.clone();
        test_support::fail_writes(&state, true);
        assert_eq!(handle(&state, &mut player, &json!({}), NOW)["ok"], false);
        assert_eq!(player.save, before);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["stones"],
            0
        );
        test_support::fail_writes(&state, false);
        player.save["flags"]["phuc_loi_diem_danh"] = json!({"ngay":0,"tong":6});
        player.save["bag"]["manh_yeu_dan_cap_3"] = json!(9999);
        let full = player.save.clone();
        assert_eq!(handle(&state, &mut player, &json!({}), NOW)["ok"], false);
        assert_eq!(player.save, full);
    }

    #[test]
    fn daily_checkin_rolls_back_partial_rewards_and_keeps_the_request_retryable() {
        let (state, mut player) = fixture();
        state
            .active_sessions
            .insert(player.user_id.clone(), "checkin-session".into());
        player.save["flags"]["phuc_loi_diem_danh"] = json!({"ngay":0,"tong":6});
        player.save["stones"] = json!(i64::MAX);
        let before = player.save.clone();
        let account_before = state.accounts.get(&player.user_id).unwrap().save.clone();
        let payload = json!({"rid":1});
        assert_eq!(handle(&state, &mut player, &payload, NOW)["ok"], false);
        assert_eq!(player.save, before);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save,
            account_before
        );

        player.save["stones"] = json!(0);
        let result = handle(&state, &mut player, &payload, NOW);
        assert_eq!(
            result,
            json!({"ok":true,"ngay":7,"tong":7,"qua":[
                {"id":"manh_yeu_dan_cap_3","n":1},{"id":"linh_thach","n":500}
            ]})
        );
        assert_eq!(player.save["stones"], 500);
        assert_eq!(player.save["bag"]["manh_yeu_dan_cap_3"], 1);
        assert_eq!(player.save["bound"]["manh_yeu_dan_cap_3"], 1);
        assert_eq!(handle(&state, &mut player, &payload, NOW), result);
        assert_eq!(player.save["bag"]["manh_yeu_dan_cap_3"], 1);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["stones"],
            500
        );
    }

    #[test]
    fn daily_checkin_changes_day_at_vietnam_midnight_and_respects_legacy_claims() {
        let (state, mut player) = fixture();
        let midnight = 20_000 * 86_400_000 - 25_200_000;
        player.save["flags"]["dai_hoi_ngay"] = json!(19_999);
        player.save["svDiemDanh"] = json!(19_999);
        assert_eq!(
            handle(&state, &mut player, &json!({}), midnight - 1)["ok"],
            false
        );
        player.save["flags"]["dai_hoi_ngay"] = json!(20_000);
        assert_eq!(
            handle(&state, &mut player, &json!({}), midnight)["ok"],
            true
        );
        assert!(player.save.get("svDiemDanh").is_none());
        assert_eq!(player.save["flags"]["phuc_loi_diem_danh"]["ngay"], 20_000);
    }
}
