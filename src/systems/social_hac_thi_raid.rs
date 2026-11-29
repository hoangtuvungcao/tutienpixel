//! Public warning/confiscation/closure rules. The hidden raid trigger is
//! replaced by a disclosed local hourly schedule, shared across all khu.
use super::*;
use crate::systems::combat::send_to_player;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 86_400_000;
const VN: i64 = 25_200_000;

fn window(state: &AppState, now: i64) -> Option<(i64, i64)> {
    let local = now.saturating_add(VN);
    let hour = local.rem_euclid(DAY) / HOUR;
    if !(11..24).contains(&hour) {
        return None;
    }
    let start = local.div_euclid(HOUR) * HOUR - VN;
    let raid = start + 50 * 60_000;
    let end = raid + cfg(state)["KHAM_PHUT"].as_i64().unwrap_or(10).clamp(1, 10) * 60_000;
    let warning = cfg(state)["KHAM_BAO_TRUOC_GIAY"]
        .as_i64()
        .unwrap_or(60)
        .clamp(1, 60)
        * 1000;
    (now >= raid - warning && now < end).then_some((raid, end))
}

pub(super) fn snapshot(state: &AppState, now: i64) -> Value {
    window(state, now).map_or(
        Value::Null,
        |(raid, end)| json!({"bao":(raid-now).max(0),"conMs":(end-now).max(0),"local":true}),
    )
}

pub(super) fn closed(state: &AppState, now: i64) -> bool {
    window(state, now).is_some_and(|(raid, _)| now >= raid)
}

/// Called within the room's CombatDraft, including on reconnect. An expulsion
/// is a separate durable pending warp; it never overwrites activity journals.
pub(crate) fn tick_player(state: &AppState, p: &mut OnlinePlayer, now: i64) -> bool {
    if p.map_id != text(state, "MAP_CHO") {
        if p.save["hacThi"]["raidNotice"].is_null() {
            return false;
        }
        p.save["hacThi"]
            .as_object_mut()
            .map(|h| h.remove("raidNotice"));
        send_to_player(p, &json!({"op":"hacthi","act":"kham","kham":null}));
        return true;
    }
    let phase = window(state, now).map(|(raid, _)| json!({"at":raid,"active":now>=raid}));
    if phase.as_ref().unwrap_or(&Value::Null) == &p.save["hacThi"]["raidNotice"] {
        return false;
    }
    normalize(&mut p.save);
    p.save["hacThi"]["raidNotice"] = phase.unwrap_or(Value::Null);
    let kham = snapshot(state, now);
    send_to_player(p, &json!({"op":"hacthi","act":"kham","kham":kham}));
    if let Some((raid, _)) = window(state, now).filter(|(raid, _)| now >= *raid) {
        // Retrying a failed transfer, a socket reconnect, or a restarted tick
        // may see the same closed market. Confiscate only once per raid.
        if p.save["hacThi"]["lastConfiscatedRaid"].as_i64() != Some(raid) {
            let goods: Vec<_> = p.save["hacThi"]["tayNai"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(id, qty)| {
                    qty.as_u64()
                        .map(|n| (id.clone(), n.min(u32::MAX as u64) as u32))
                })
                .filter(|(_, qty)| *qty > 0)
                .collect();
            let mut lost = Vec::new();
            for (id, qty) in goods {
                let taken = qty / 2 + qty % 2;
                take_bundle(&mut p.save, &id, taken);
                lost.push(json!([id, taken]));
            }
            p.save["hacThi"]["lastConfiscatedRaid"] = json!(raid);
            let destination = text(state, "MAP_UUV");
            let spawn = state
                .find_map_def(destination)
                .map(|m| m["spawn"].clone())
                .unwrap_or_else(|| json!({"tx":8,"ty":8}));
            p.save["hacThi"]["raidWarp"] =
                json!({"map":destination,"khu":1,"tx":spawn["tx"],"ty":spawn["ty"]});
            send_to_player(
                p,
                &json!({"op":"toast","text":"Chấp Pháp khám chợ: tịch thu một nửa Tay Nải và giải ra Ma Động.","hang":lost}),
            );
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    // 14:00 Vietnam on an arbitrary day, without relying on the wall clock.
    const START: i64 = 100 * DAY + 7 * HOUR;

    #[tokio::test]
    async fn hacthi_native_sync_resends_current_raid_and_cargo_on_reconnect_without_reconfiscating()
    {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        p.map_id = "hac_thi".into();
        normalize(&mut p.save);
        p.save["hacThi"]["tayNai"] = json!({"linh_ngu":5});
        let at = START + 50 * 60_000;
        assert!(tick_player(&s, &mut p, at));
        while rx.try_recv().is_ok() {}
        let before = p.persisted_save();
        assert!(!tick_player(&s, &mut p, at + 1000));
        super::super::sync_packets(&s, &p, at + 1000);
        let raid: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        let glow: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        assert_eq!(raid["act"], "kham");
        assert_eq!(raid["kham"]["bao"], 0);
        assert_eq!(raid["kham"]["conMs"], 599000);
        assert_eq!(glow["act"], "sang");
        assert_eq!(glow["bac"], 1);
        assert_eq!(p.persisted_save(), before);
        let arc = s.get_or_create_room("hac_thi", 1);
        let room = arc.read().await;
        assert_eq!(
            crate::systems::social_activities::tam_ma_world_player(&room, &p)["tn"],
            1
        );
    }

    #[test]
    fn hacthi_raid_warning_closure_and_reopening_have_exact_public_durations() {
        let s = test_support::state();
        assert_eq!(snapshot(&s, START + 49 * 60_000 - 1), Value::Null);
        assert_eq!(snapshot(&s, START + 49 * 60_000)["bao"], 60_000);
        assert!(!closed(&s, START + 50 * 60_000 - 1));
        assert!(closed(&s, START + 50 * 60_000));
        assert_eq!(snapshot(&s, START + 50 * 60_000)["conMs"], 600_000);
        assert!(closed(&s, START + HOUR - 1));
        assert!(!closed(&s, START + HOUR));
        assert_eq!(snapshot(&s, START + HOUR), Value::Null);
        assert_eq!(snapshot(&s, START - 4 * HOUR + 50 * 60_000), Value::Null);
    }

    #[test]
    fn hacthi_raid_confiscates_ceil_half_bound_first_and_never_repeats_on_restart() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        p.map_id = text(&s, "MAP_CHO").into();
        p.save["svActivity"] = json!({"active":false,"audit":"preserve"});
        normalize(&mut p.save);
        p.save["hacThi"]["tayNai"] = json!({"linh_ngu":5,"co_bich_moc":4});
        p.save["hacThi"]["tayNaiKhoa"] = json!({"linh_ngu":4});
        super::super::super::transactions::enroll(&s, &p);
        let before = p.persisted_save();
        let at = START + 50 * 60_000;
        test_support::fail_writes(&s, true);
        assert!(s
            .transact_player_state(&mut p, |p| (json!({"ok":true}), tick_player(&s, p, at)))
            .is_err());
        assert_eq!(p.persisted_save(), before);
        test_support::fail_writes(&s, false);
        assert!(s
            .transact_player_state(&mut p, |p| (json!({"ok":true}), tick_player(&s, p, at)))
            .is_ok());
        assert_eq!(count(&p.save, "linh_ngu"), 2);
        assert_eq!(bound_count(&p.save, "linh_ngu"), 1);
        assert_eq!(count(&p.save, "co_bich_moc"), 2);
        assert_eq!(p.save["svActivity"]["audit"], "preserve");
        let after = p.persisted_save();
        let restarted = test_support::restart(&s);
        p.save = restarted.accounts.get(&p.user_id).unwrap().save.clone();
        assert!(!tick_player(&restarted, &mut p, at + 1));
        assert_eq!(p.persisted_save(), after);
        assert_eq!(p.save["hacThi"]["raidWarp"]["map"], "u_uynh_vuc");
        p.map_id = "u_uynh_vuc".into();
        assert!(tick_player(&restarted, &mut p, at + 2));
        assert_eq!(count(&p.save, "linh_ngu"), 2);
    }

    #[test]
    fn hacthi_raid_warning_stops_sales_but_allows_exit_and_reopens_entry() {
        let s = test_support::state();
        let mut p = test_support::player(&s);
        normalize(&mut p.save);
        p.map_id = "hac_thi".into();
        add_bag_item(&mut p.save, "quy_dien", 1);
        let warning = START + 49 * 60_000;
        assert!(map_entry_error(&s, &p.save, "hac_thi", warning).is_none());
        assert!(map_entry_error(&s, &p.save, "hac_thi", warning + 60_000).is_some());
        assert!(map_entry_error(&s, &p.save, "u_uynh_vuc", warning + 60_000).is_none());
        assert!(map_entry_error(&s, &p.save, "hac_thi", START + HOUR).is_none());
        for cmd in ["hacthi.ban", "hacthi.cong"] {
            let before = p.persisted_save();
            let r = handle_uncommitted(
                &s,
                &mut p,
                cmd,
                &json!({"itemId":"linh_ngu","qty":1}),
                warning,
            )
            .unwrap();
            assert_eq!(r["ok"], false);
            assert!(r["why"].as_str().unwrap().contains("khám chợ"));
            assert_eq!(p.persisted_save(), before);
        }
    }
}
