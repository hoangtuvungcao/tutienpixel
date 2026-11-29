use super::*;
use crate::state::test_support;

fn seller() -> (std::sync::Arc<AppState>, OnlinePlayer, i64) {
    let state = test_support::state();
    let mut p = test_support::player(&state);
    p.map_id = text(&state, "MAP_CHO").into();
    let map = state.find_map_def(&p.map_id).unwrap();
    let npc = map["props"]
        .as_array()
        .unwrap()
        .iter()
        .find(|prop| prop["id"] == text(&state, "NPC_QUY_NHA"))
        .unwrap();
    p.x = (npc["tx"].as_f64().unwrap() + 0.5) * 32.0;
    p.y = (npc["ty"].as_f64().unwrap() + 1.0) * 32.0;
    normalize(&mut p.save);
    p.save["hacThi"]["danh"] = json!(100);
    p.save["hacThi"]["tayNai"] = json!({"linh_ngu":40,"nanh_ho":20});
    super::super::super::transactions::enroll(&state, &p);
    (state, p, 100 * DAY + 7 * 3_600_000)
}

#[test]
fn hacthi_demand_refills_continuously_across_midnight_without_daily_reset() {
    let mut save = json!({"hacThi":{"ho":{}}});
    let at = 100 * DAY + 17 * 3_600_000 - 1_000; // 23:59:59 Vietnam.
    jar(&save, "linh_ngu", at).consume(&mut save, "linh_ngu", 20);
    assert_eq!(jar(&save, "linh_ngu", at + 2_000).available(), 0);
    assert_eq!(jar(&save, "linh_ngu", at + DAY / 2).available(), 10);
    assert_eq!(jar(&save, "linh_ngu", at + DAY).available(), 20);
    assert_eq!(jar(&save, "linh_ngu", at + 2 * DAY).available(), 20);
    assert_eq!(jar(&save, "nanh_ho", at).available(), 20);
}

#[test]
fn hacthi_demand_marginal_batch_quote_matches_split_sales_and_rejects_prefix() {
    let mut save = json!({"hacThi":{"ho":{}}});
    let now = 100 * DAY;
    let full = jar(&save, "linh_ngu", now);
    assert_eq!(full.price(100), 100);
    let total = full.quote(100, 20).unwrap();
    assert!(total < 2_000 && total > 1_000);
    let mut singles = 0;
    for _ in 0..20 {
        let current = jar(&save, "linh_ngu", now);
        singles += current.quote(100, 1).unwrap();
        current.consume(&mut save, "linh_ngu", 1);
    }
    assert_eq!(total, singles);
    assert!(jar(&save, "linh_ngu", now).quote(100, 1).is_none());
    assert!(full.quote(100, 21).is_none());
    assert!(full.quote(100, 0).is_none());
}

#[test]
fn hacthi_demand_persists_fractional_refill_and_rejects_clock_rollback() {
    let mut save = json!({"hacThi":{"ho":{}}});
    let at = 100 * DAY;
    jar(&save, "linh_ngu", at).consume(&mut save, "linh_ngu", 20);
    let later = at + DAY / 4;
    jar(&save, "linh_ngu", later).consume(&mut save, "linh_ngu", 1);
    assert_eq!(jar(&save, "linh_ngu", at).available(), 4);
    jar(&save, "linh_ngu", at).consume(&mut save, "linh_ngu", 1);
    assert_eq!(save["hacThi"]["ho"]["linh_ngu"]["at"], later);
    assert_eq!(jar(&save, "linh_ngu", later).available(), 3);
    let native = json!({"hacThi":{"ho":{"linh_ngu":{"con":1.5,"at":later}}}});
    assert_eq!(jar(&native, "linh_ngu", later + DAY / 40).available(), 2);
}

#[test]
fn hacthi_demand_legacy_daily_quota_migrates_without_midnight_gift() {
    let day = 100;
    let save = json!({"hacThi":{"thuMua":{"ngay":day,"ban":{"linh_ngu":20},"cong":{"nanh_ho":7}}}});
    let midnight = (day + 1) * DAY - OFFSET;
    assert_eq!(jar(&save, "linh_ngu", midnight + 1_000).available(), 0);
    assert_eq!(jar(&save, "linh_ngu", midnight + DAY / 2).available(), 10);
    assert_eq!(contributed(&save, "nanh_ho", midnight - 1), 7);
    assert_eq!(contributed(&save, "nanh_ho", midnight + 1), 0);
}

#[test]
fn hacthi_demand_actual_sale_rolls_back_replays_and_survives_restart() {
    let (state, mut p, now) = seller();
    let command = json!({"itemId":"linh_ngu","qty":20,"requestId":"demand-sale"});
    let before = p.persisted_save();
    test_support::fail_writes(&state, true);
    assert_eq!(
        super::super::handle(&state, &mut p, "hacthi.ban", &command, now).unwrap()["ok"],
        false
    );
    assert_eq!(p.persisted_save(), before);
    test_support::fail_writes(&state, false);
    let reply = super::super::handle(&state, &mut p, "hacthi.ban", &command, now).unwrap();
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(jar(&p.save, "linh_ngu", now).available(), 0);
    assert_eq!(jar(&p.save, "nanh_ho", now).available(), 20);
    let once = p.persisted_save();
    assert_eq!(
        super::super::handle(&state, &mut p, "hacthi.ban", &command, now + 1).unwrap()["ok"],
        true
    );
    assert_eq!(p.persisted_save(), once);
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get(&p.user_id)
            .unwrap()
            .save,
        once
    );
    assert_eq!(
        super::super::handle(
            &state,
            &mut p,
            "hacthi.ban",
            &json!({"itemId":"linh_ngu","qty":1}),
            now + 2
        )
        .unwrap()["ok"],
        false
    );
    assert_eq!(p.persisted_save(), once);
    let earned = reply["sale"]["phieu"].as_f64().unwrap();
    assert!((p.save["hacThi"]["danh"].as_f64().unwrap() - 100.0 - earned).abs() < 0.001);
}

#[test]
fn hacthi_demand_contribution_requires_empty_jar_and_only_awards_ranking_points() {
    let (state, mut p, now) = seller();
    let payload = json!({"itemId":"linh_ngu","qty":1});
    let before = p.persisted_save();
    assert_eq!(
        super::super::handle(&state, &mut p, "hacthi.cong", &payload, now).unwrap()["ok"],
        false
    );
    assert_eq!(p.persisted_save(), before);
    jar(&p.save, "linh_ngu", now).consume(&mut p.save, "linh_ngu", 20);
    let before = p.persisted_save();
    let result = super::super::handle(&state, &mut p, "hacthi.cong", &payload, now).unwrap();
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(p.save["stones"], before["stones"]);
    assert_eq!(p.save["bag"], before["bag"]);
    assert_eq!(p.save["hacThi"]["danh"], before["hacThi"]["danh"]);
    assert!(p.save["hacThi"]["duaTop"].as_i64().unwrap() > 0);
    assert_eq!(contributed(&p.save, "linh_ngu", now), 1);
    assert_eq!(jar(&p.save, "linh_ngu", now).available(), 0);
    let result = super::super::handle(
        &state,
        &mut p,
        "hacthi.cong",
        &json!({"itemId":"linh_ngu","qty":2}),
        now,
    )
    .unwrap();
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(contributed(&p.save, "linh_ngu", now), 3);
    assert_eq!(p.save["hacThi"]["thuMua"]["cong"]["linh_ngu"], 3);
    assert_eq!(p.save["stones"], before["stones"]);
    assert_eq!(p.save["bag"], before["bag"]);
}
