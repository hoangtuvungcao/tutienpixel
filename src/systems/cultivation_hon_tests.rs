use super::*;
use crate::state::test_support;
use crate::systems::cultivation::handle_cultivation_cmd;
use std::sync::Arc;

fn player(state: &Arc<AppState>, kind: Path) -> OnlinePlayer {
    let account = state.create_or_get_guest(
        &format!("hon-{}", uuid::Uuid::new_v4()),
        &Default::default(),
    );
    let mut p = test_support::player(state);
    p.id = account.user_id.clone();
    p.user_id = account.user_id;
    p.save["realm"] = json!("truc_co_1");
    p.save["stage"] = json!(26);
    p.save["bag"] = json!({kind.relic:1,"pham_hon":5000,"oan_hon":1000,"tu_si_hon":100,
        "chinh_khi":5000,"hiep_nghia_lenh":1000,"tru_ma_lenh":100,
        "thu_hon_3":10,"thu_hon_4":10,"thu_hon_6":50,"unrelated":17});
    p.save["flags"]["untouched"] = json!({"keep":true});
    p
}

fn call(state: &Arc<AppState>, p: &mut OnlinePlayer, cmd: &str, payload: Value) -> Value {
    handle_cultivation_cmd(state, p, cmd, &payload).unwrap()
}

#[test]
fn all_eight_paths_train_exactly_next_member_using_all_five_public_recipes() {
    let state = test_support::state();
    let fields = ["am", "kl", "qa", "md", "mc", "hy", "tk", "bd"];
    for (index, kind) in PATHS.into_iter().enumerate() {
        let mut p = player(&state, kind);
        let public_module = if kind.righteous {
            "ChinhDao"
        } else {
            "LuyenQuy"
        };
        for next in 1..=5 {
            let before = p.save.clone();
            let requirements = recipe(kind, next);
            let public = &state.world_data[public_module]["CONG_THUC_CON"][next as usize - 1];
            assert_eq!(public, &json!(requirements), "{} #{next}", kind.dao);
            let result = call(
                &state,
                &mut p,
                "hon.luyen",
                json!({"congThuc":"tiep",
                "dao":"forged","itemId":"linh_thach","n":9999,"cost":0,"conThu":1}),
            );
            assert_eq!(result["ok"], true, "{} #{next}: {result}", kind.dao);
            assert_eq!(result["conThu"], next);
            assert_eq!(result["con"], next);
            assert_eq!(result["itemId"], kind.swarm);
            assert_eq!(result["hon"]["dao"], kind.dao);
            assert_eq!(result["hon"][fields[index]], next);
            assert_eq!(result["hon"]["tran"], 5);
            assert!(result["hon"]["moc"]["phanPhe"].is_number());
            for (id, needed) in requirements {
                assert_eq!(
                    bag_item_count(&p.save, id),
                    bag_item_count(&before, id) - needed
                );
            }
            assert_eq!(bag_item_count(&p.save, kind.relic), 1);
            assert_eq!(bag_item_count(&p.save, "unrelated"), 17);
            assert_eq!(p.save["stones"], before["stones"]);
            assert_eq!(p.save["flags"]["untouched"], before["flags"]["untouched"]);
        }
        let before = p.persisted_save();
        assert_eq!(call(&state, &mut p, "hon.luyen", json!({}))["ok"], false);
        assert_eq!(p.persisted_save(), before);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            before
        );
    }
}

#[test]
fn training_rejects_forged_ownership_unknown_recipe_shortages_and_full_bags_atomically() {
    let state = test_support::state();
    let mut p = player(&state, PATHS[0]);
    p.save["bag"].as_object_mut().unwrap().remove("hon_phien");
    p.save["flags"]["dao"] = json!("ma");
    for payload in [json!({}), json!({"dao":"ma","phien":1,"am":0,"cost":0})] {
        let before = p.save.clone();
        assert_eq!(call(&state, &mut p, "hon.luyen", payload)["ok"], false);
        assert_eq!(p.save, before);
    }
    add_bag_item(&mut p.save, "hon_phien", 1);
    for value in [json!("free"), json!(0), json!({"cost":0}), Value::Null] {
        let before = p.save.clone();
        assert_eq!(
            call(&state, &mut p, "hon.luyen", json!({"congThuc":value}))["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
    // A missing last ingredient must not consume any earlier ingredient.
    p.save["bag"]["am_hon"] = json!(2);
    p.save["bag"]["thu_hon_3"] = json!(0);
    let before = p.save.clone();
    let result = call(&state, &mut p, "hon.luyen", json!({"congThuc":"tiep"}));
    assert_eq!(result["ok"], false);
    assert!(result["why"].as_str().unwrap().contains("Thú Hồn Cấp 3"));
    assert_eq!(p.save, before);

    // Use known public item slots so capacity cannot be bypassed by aliases.
    let mut bag = serde_json::Map::new();
    for id in state.game_data["ITEMS"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|id| !["am_hon", "hon_phien", "pham_hon"].contains(&id.as_str()))
        .take(88)
    {
        bag.insert(id.clone(), json!(1));
    }
    bag.insert("hon_phien".into(), json!(1));
    bag.insert("pham_hon".into(), json!(81));
    p.save["bag"] = Value::Object(bag);
    let before = p.save.clone();
    assert_eq!(call(&state, &mut p, "hon.luyen", json!({}))["ok"], false);
    assert_eq!(p.save, before);
    // Spending the final stack frees exactly one slot for the permanent soul.
    p.save["bag"]["pham_hon"] = json!(80);
    assert_eq!(call(&state, &mut p, "hon.luyen", json!({}))["ok"], true);
    assert_eq!(bag_item_count(&p.save, "pham_hon"), 0);
    assert_eq!(bag_item_count(&p.save, "am_hon"), 1);
}

#[test]
fn auto_state_and_returned_relics_have_real_persisted_effects_on_all_paths() {
    let state = test_support::state();
    for kind in PATHS {
        let mut p = player(&state, kind);
        p.save["bag"][kind.swarm] = json!(4);
        p.save["bound"] = json!({kind.swarm:2,kind.relic:1});
        p.save["flags"]["dao"] = json!(kind.dao);
        for value in [json!(2), json!(-1), json!("true"), Value::Null] {
            let before = p.save.clone();
            assert_eq!(
                call(&state, &mut p, "hon.tuDong", json!({"bat":value}))["ok"],
                false
            );
            assert_eq!(p.save, before);
        }
        let on = call(&state, &mut p, "hon.tuDong", json!({"bat":1}));
        assert_eq!(on["ok"], true);
        assert_eq!(on["hon"]["tuDong"], true);
        assert_eq!(p.save["flags"]["honTuDong"], true);
        let off = call(&state, &mut p, "hon.tuDong", json!({"bat":false}));
        assert_eq!(off["ok"], true);
        assert_eq!(off["hon"]["tuDong"], false);
        let material = p.save["bag"]["pham_hon"].clone();
        let returned = call(&state, &mut p, "hon.traVat", json!({"mat":0,"keep":true}));
        assert_eq!(returned["ok"], true, "{}: {returned}", kind.dao);
        assert_eq!(returned["mat"], 4);
        assert_eq!(returned["hon"]["dao"], "");
        assert_eq!(bag_item_count(&p.save, kind.swarm), 0);
        assert_eq!(bag_item_count(&p.save, kind.relic), 0);
        assert!(p.save["bound"][kind.swarm].is_null());
        assert!(p.save["bound"][kind.relic].is_null());
        assert!(p.save["flags"]["dao"].is_null());
        assert_eq!(p.save["bag"]["pham_hon"], material);
        let before = p.save.clone();
        assert_eq!(call(&state, &mut p, "hon.traVat", json!({}))["ok"], false);
        assert_eq!(p.save, before);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            p.persisted_save()
        );
    }
}

#[test]
fn training_toggle_and_return_roll_back_storage_failure_and_retry_without_publishing() {
    let state = test_support::state();
    for (cmd, payload) in [
        ("hon.luyen", json!({})),
        ("hon.tuDong", json!({"bat":1})),
        ("hon.traVat", json!({})),
    ] {
        let mut p = player(&state, PATHS[0]);
        p.save["bag"]["am_hon"] = json!(1);
        let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let before = p.clone();
        let account_before = state.accounts.get(&p.user_id).unwrap().save.clone();
        test_support::fail_writes(&state, true);
        let failed = call(&state, &mut p, cmd, payload.clone());
        assert_eq!(failed["ok"], false, "{cmd}: {failed}");
        assert_eq!(failed["applied"], false);
        assert_eq!(p.persisted_save(), before.persisted_save());
        assert_eq!(p.state_q, before.state_q);
        assert_eq!(p.appearance, before.appearance);
        assert_eq!(state.accounts.get(&p.user_id).unwrap().save, account_before);
        assert!(packets.try_recv().is_err());
        test_support::fail_writes(&state, false);
        let success = call(&state, &mut p, cmd, payload);
        assert_eq!(success["ok"], true, "{cmd}: {success}");
        let delivered: Vec<Value> = std::iter::from_fn(|| packets.try_recv().ok())
            .map(|packet| serde_json::from_str(&packet).unwrap())
            .collect();
        assert!(delivered.iter().any(|packet| packet["op"] == "state"));
        assert!(delivered
            .iter()
            .any(|packet| packet["op"] == "hon" && packet["act"] == "phien"));
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            p.persisted_save()
        );
    }
}

#[test]
fn hon_receipts_use_authenticated_session_and_survive_storage_restart_without_double_training() {
    let state = test_support::state();
    let mut p = player(&state, PATHS[0]);
    state
        .active_sessions
        .insert(p.user_id.clone(), "real-session".into());
    let request = json!({"congThuc":"tiep","rid":31,"_serverSession":"forged"});
    let accepted = call(&state, &mut p, "hon.luyen", request.clone());
    assert_eq!(accepted["ok"], true);
    let committed = p.persisted_save();
    assert_eq!(call(&state, &mut p, "hon.luyen", request.clone()), accepted);
    assert_eq!(p.save["bag"], committed["bag"]);
    assert_eq!(
        call(&state, &mut p, "hon.tuDong", json!({"rid":31,"bat":1}))["ok"],
        false
    );
    assert!(p.save["flags"]["honTuDong"].is_null());
    let restarted = test_support::restart(&state);
    restarted
        .active_sessions
        .insert(p.user_id.clone(), "real-session".into());
    let mut reconnected = p.clone();
    reconnected.save = restarted.accounts.get(&p.user_id).unwrap().save.clone();
    assert_eq!(
        call(&restarted, &mut reconnected, "hon.luyen", request),
        accepted
    );
    assert_eq!(reconnected.save["bag"], committed["bag"]);
    assert_eq!(
        call(&restarted, &mut reconnected, "hon.luyen", json!({"rid":32}))["ok"],
        true
    );
    assert_eq!(bag_item_count(&reconnected.save, "am_hon"), 2);
    // A fresh server-owned session may restart rid numbering, unlike forged JSON.
    restarted
        .active_sessions
        .insert(p.user_id.clone(), "new-session".into());
    assert_eq!(
        call(
            &restarted,
            &mut reconnected,
            "hon.tuDong",
            json!({"rid":1,"bat":1})
        )["ok"],
        true
    );
    assert_eq!(reconnected.save["flags"]["honTuDong"], true);
    let before = reconnected.save.clone();
    assert_eq!(
        call(&restarted, &mut reconnected, "hon.luyen", json!({"rid":0}))["ok"],
        false
    );
    assert_eq!(reconnected.save, before);
}

#[test]
fn bounded_hon_receipts_reject_evicted_transport_replays() {
    let state = test_support::state();
    let mut p = player(&state, PATHS[0]);
    state
        .active_sessions
        .insert(p.user_id.clone(), "one-session".into());
    for rid in 1..=132 {
        let request = request(&state, &p, "hon.luyen", &json!({"rid":rid}))
            .unwrap()
            .unwrap();
        remember(&mut p.save, &request, &json!({"ok":true,"n":rid}));
    }
    assert_eq!(
        p.save["flags"][RECEIPTS]["receipts"]
            .as_object()
            .unwrap()
            .len(),
        128
    );
    let old = request(&state, &p, "hon.luyen", &json!({"rid":1}))
        .unwrap()
        .unwrap();
    assert_eq!(receipt(&p.save, &old).unwrap()["ok"], false);
    let recent = request(&state, &p, "hon.luyen", &json!({"rid":132}))
        .unwrap()
        .unwrap();
    assert_eq!(receipt(&p.save, &recent).unwrap()["n"], 132);
    let new = request(&state, &p, "hon.luyen", &json!({"rid":133}))
        .unwrap()
        .unwrap();
    assert!(receipt(&p.save, &new).is_none());
}

#[test]
fn path_switch_converts_real_relic_swarm_bound_formation_skills_and_allocated_robe_for_all_paths() {
    let state = test_support::state();
    for (target_index, to) in PATHS.into_iter().enumerate() {
        let from_index = (target_index + 1) % PATHS.len();
        let from = PATHS[from_index];
        let mut p = player(&state, from);
        let gender = if target_index % 2 == 0 {
            "female"
        } else {
            "male"
        };
        p.appearance["gender"] = json!(gender);
        let old_robe = state.world_data["ChinhDao"]["AO_DAO"][from.dao][gender]
            .as_str()
            .unwrap();
        let new_robe = state.world_data["ChinhDao"]["AO_DAO"][to.dao][gender]
            .as_str()
            .unwrap();
        p.save["equipment"]["ao"] = json!(old_robe);
        p.save["bag"][old_robe] = json!(2);
        p.save["flags"]["aoDao"] =
            json!({"dao":from.dao,"id":old_robe,"them":1,"truoc":"nam_luyen_khi_bach_y"});
        p.save["bag"]["chuyen_dao_dan"] = json!(2);
        p.save["bag"][from.swarm] = json!(4);
        let old_formation = if from.righteous {
            "tran_ban_dao_gia"
        } else {
            "tran_ban_ma_dao"
        };
        let new_formation = if to.righteous {
            "tran_ban_dao_gia"
        } else {
            "tran_ban_ma_dao"
        };
        p.save["bag"][old_formation] = json!(3);
        p.save["bound"] = json!({from.swarm:2,old_formation:1});
        p.save["flags"]["linhNgo"] = json!({});
        for group in SKILL_GROUPS {
            let source = group[from_index];
            let old_book = book(&state, source).unwrap();
            p.save["flags"]["linhNgo"][old_book] = json!(1);
            p.save["flags"][format!("learned_{old_book}")] = json!(true);
        }
        p.save["learnedSkills"] = json!(["loi_chuong", SKILL_GROUPS[0][from_index]]);
        p.save["flags"]["phap_thuat_dung"] = json!(SKILL_GROUPS[0][from_index]);
        p.save["flags"]["vong_cung"] =
            json!(["loi_chuong", SKILL_GROUPS[0][from_index], null, null]);
        p.save["activeSkills"] = json!(["loi_chuong", SKILL_GROUPS[0][from_index]]);
        let result = call(
            &state,
            &mut p,
            "hon.doiDao",
            json!({"sang":to.dao,"tu":"forged","cost":0,"con":999}),
        );
        assert_eq!(result["ok"], true, "{} -> {}: {result}", from.dao, to.dao);
        assert_eq!(result["con"], 4);
        assert_eq!(result["chieu"], 11);
        assert_eq!(result["hon"]["dao"], to.dao);
        assert_eq!(active_dao(&p.save), Some(to.dao));
        assert_eq!(bag_item_count(&p.save, from.relic), 0);
        assert_eq!(bag_item_count(&p.save, to.relic), 1);
        assert_eq!(bag_item_count(&p.save, from.swarm), 0);
        assert_eq!(bag_item_count(&p.save, to.swarm), 4);
        assert_eq!(p.save["bound"][to.swarm], 2);
        assert_eq!(bag_item_count(&p.save, new_formation), 3);
        assert_eq!(p.save["bound"][new_formation], 1);
        assert_eq!(bag_item_count(&p.save, "chuyen_dao_dan"), 1);
        assert_eq!(p.save["equipment"]["ao"], new_robe);
        assert_eq!(
            bag_item_count(&p.save, old_robe),
            2,
            "owned copies survive allocation reclaim"
        );
        assert_eq!(p.save["flags"]["aoDao"]["id"], new_robe);
        assert_eq!(p.save["flags"]["aoDao"]["them"], 1);
        assert_eq!(
            p.save["flags"]["vong_cung"][1],
            SKILL_GROUPS[0][target_index]
        );
        assert_eq!(p.save["activeSkills"][1], SKILL_GROUPS[0][target_index]);
        for group in SKILL_GROUPS {
            assert!(crate::systems::combat::skill_is_learned(
                &p.save,
                &state.game_data,
                group[target_index]
            ));
            assert!(!crate::systems::combat::skill_is_learned(
                &p.save,
                &state.game_data,
                group[from_index]
            ));
        }
        let before = p.save.clone();
        assert_eq!(
            call(&state, &mut p, "hon.doiDao", json!({"sang":from.dao}))["ok"],
            false
        );
        assert_eq!(p.save, before, "cooldown cannot debit twice");
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            p.persisted_save()
        );
    }
}

#[test]
fn switching_preserves_bag_book_binding_and_returns_duplicate_theo_dao_mastery() {
    let state = test_support::state();
    let mut p = player(&state, PATHS[1]);
    p.save["bag"]["chuyen_dao_dan"] = json!(1);
    let old_bag_book = book(&state, SKILL_GROUPS[0][1]).unwrap();
    let new_bag_book = book(&state, SKILL_GROUPS[0][0]).unwrap();
    p.save["bag"][old_bag_book] = json!(3);
    p.save["bound"][old_bag_book] = json!(2);
    let old_follow = book(&state, SKILL_GROUPS[8][1]).unwrap();
    let new_follow = book(&state, SKILL_GROUPS[8][0]).unwrap();
    p.save["flags"]["linhNgo"] = json!({old_follow:1,new_follow:1});
    let bag_follow = book(&state, SKILL_GROUPS[9][1]).unwrap();
    let new_bag_follow = book(&state, SKILL_GROUPS[9][0]).unwrap();
    p.save["bag"][bag_follow] = json!(1);
    let result = call(&state, &mut p, "hon.doiDao", json!({"sang":"ma"}));
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(bag_item_count(&p.save, old_bag_book), 2);
    assert_eq!(p.save["bound"][old_bag_book], 1);
    assert_eq!(bag_item_count(&p.save, new_bag_book), 1);
    assert_eq!(p.save["bound"][new_bag_book], 1);
    assert!(p.save["flags"]["linhNgo"][old_follow].is_null());
    assert_eq!(p.save["flags"]["linhNgo"][new_follow], 1);
    assert_eq!(bag_item_count(&p.save, old_follow), 1);
    assert_eq!(bag_item_count(&p.save, new_bag_follow), 1);
    assert_eq!(bag_item_count(&p.save, bag_follow), 0);
}

#[test]
fn relic_acquisition_grants_matching_robe_once_and_rejects_dirty_sword_path() {
    let state = test_support::state();
    let commands = [
        "hon.thinhPhien",
        "hon.thinhHap",
        "hon.thinhHoan",
        "hon.thinhKet",
        "hon.thinhThu",
        "hon.thinhChau",
        "hon.thinhHoLo",
        "hon.thinhNiemChau",
    ];
    for (kind, command) in PATHS.into_iter().zip(commands) {
        let mut p = player(&state, kind);
        p.save["bag"].as_object_mut().unwrap().remove(kind.relic);
        p.save["stones"] = json!(5000);
        let previous = p.save["equipment"]["ao"].as_str().unwrap().to_owned();
        let result = call(
            &state,
            &mut p,
            command,
            json!({"itemId":"linh_thach","cost":0}),
        );
        assert_eq!(result["ok"], true, "{command}: {result}");
        assert_eq!(p.save["stones"], 556);
        assert_eq!(result["hon"]["dao"], kind.dao);
        assert_eq!(
            p.save["equipment"]["ao"],
            state.world_data["ChinhDao"]["AO_DAO"][kind.dao]["male"]
        );
        assert_eq!(bag_item_count(&p.save, &previous), 1);
        assert_eq!(p.save["bound"][&previous], 1);
        let before = p.save.clone();
        assert_eq!(call(&state, &mut p, command, json!({}))["ok"], false);
        assert_eq!(p.save, before);
    }
    let mut p = player(&state, PATHS[1]);
    p.save["bag"].as_object_mut().unwrap().remove("kiem_hap");
    p.save["stones"] = json!(5000);
    p.save["satNghiep"] = json!(1);
    let before = p.save.clone();
    assert_eq!(call(&state, &mut p, "hon.thinhHap", json!({}))["ok"], false);
    assert_eq!(p.save, before);
}

#[test]
fn switching_rejects_flags_only_same_path_missing_pill_and_storage_failure_without_loss() {
    let state = test_support::state();
    let mut p = player(&state, PATHS[0]);
    p.save["bag"].as_object_mut().unwrap().remove("hon_phien");
    p.save["flags"]["dao"] = json!("ma");
    p.save["bag"]["chuyen_dao_dan"] = json!(1);
    let before = p.save.clone();
    assert_eq!(
        call(&state, &mut p, "hon.doiDao", json!({"sang":"chinh"}))["ok"],
        false
    );
    assert_eq!(p.save, before);
    add_bag_item(&mut p.save, "hon_phien", 1);
    for payload in [
        json!({"sang":"ma"}),
        json!({"sang":"fake"}),
        json!({"sang":0}),
    ] {
        let before = p.save.clone();
        assert_eq!(call(&state, &mut p, "hon.doiDao", payload)["ok"], false);
        assert_eq!(p.save, before);
    }
    remove_bag_item(&mut p.save, "chuyen_dao_dan", 1);
    let before = p.save.clone();
    assert_eq!(
        call(&state, &mut p, "hon.doiDao", json!({"sang":"chinh"}))["ok"],
        false
    );
    assert_eq!(p.save, before, "missing pill cannot replace the real relic");
    add_bag_item(&mut p.save, "chuyen_dao_dan", 1);
    p.save["bag"]["am_hon"] = json!(4);
    let before = p.clone();
    let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
    p.tx = tx;
    test_support::fail_writes(&state, true);
    let failed = call(&state, &mut p, "hon.doiDao", json!({"sang":"chinh"}));
    assert_eq!(failed["ok"], false);
    assert_eq!(failed["applied"], false);
    assert_eq!(p.persisted_save(), before.persisted_save());
    assert_eq!(p.appearance, before.appearance);
    assert!(packets.try_recv().is_err());
    test_support::fail_writes(&state, false);
    assert_eq!(
        call(&state, &mut p, "hon.doiDao", json!({"sang":"chinh"}))["ok"],
        true
    );
    assert_eq!(bag_item_count(&p.save, "kiem_linh"), 4);
}

#[test]
fn return_removes_locked_equipment_and_snapshots_use_real_sect_karma_thresholds() {
    let state = test_support::state();
    let mut p = player(&state, PATHS[0]);
    p.save["equipment"]["vu_khi"] = json!("tu_van_phien");
    p.save["flags"]["honTuDong"] = json!(true);
    p.save["bag"]["am_hon"] = json!(3);
    p.save["satNghiep"] = json!(25);
    p.save["flags"]["dao"] = json!("chinh");
    let normal = snapshot(&state, &p);
    assert_eq!(normal["moc"], json!({"tenDo":20,"tamMa":40,"phanPhe":60}));
    assert_eq!(normal["dao"], "ma");
    assert_eq!(normal["dang"], 3);
    p.downed = true;
    assert_eq!(snapshot(&state, &p)["dang"], 0);
    p.downed = false;
    let sect = crate::state::SectRecord {
        id: "hon-ma-sect".into(),
        ten: "Test".into(),
        phe: "ma_dao".into(),
        chu_id: p.id.clone(),
        chu_ten: p.name.clone(),
        cap: 1,
        quy: 0,
        thong_bao: String::new(),
        co: json!({}),
        thanh_vien: vec![],
        don_xin: vec![],
    };
    p.sect_id = Some(sect.id.clone());
    state.sects.insert(sect.id.clone(), sect);
    let evil = snapshot(&state, &p);
    assert_eq!(evil["maDao"], 1);
    assert_eq!(evil["moc"], json!({"tenDo":30,"tamMa":50,"phanPhe":70}));
    let result = call(&state, &mut p, "hon.traVat", json!({}));
    assert_eq!(result["ok"], true, "{result}");
    assert!(p.save["equipment"]["vu_khi"].is_null());
    assert_eq!(bag_item_count(&p.save, "tu_van_phien"), 1);
    assert_eq!(p.save["bound"]["tu_van_phien"], 1);
    assert_eq!(result["hon"]["dang"], 0);
    assert_eq!(result["hon"]["dao"], "");
    assert_eq!(
        test_support::restart(&state)
            .accounts
            .get(&p.user_id)
            .unwrap()
            .save,
        p.persisted_save()
    );
}

#[test]
fn karma_offerings_match_public_point_price_selection_affordability_and_display_fields() {
    let state = test_support::state();
    for (debt, stones, requested, removed, price) in [
        (50, 10_000, 1, 1, 500),
        (50, 10_000, 10, 10, 5_000),
        (50, 10_000, 0, 20, 10_000),
        (3, 10_000, 10, 3, 1_500),
        (50, 999, 10, 1, 500),
    ] {
        let mut p = player(&state, PATHS[0]);
        p.save["satNghiep"] = json!(debt);
        p.save["stones"] = json!(stones);
        let result = call(
            &state,
            &mut p,
            "nghiep.cung",
            json!({"diem":requested,"gia":0,"con":0}),
        );
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(result["diem"], removed);
        assert_eq!(result["gia"], price);
        assert_eq!(result["con"], debt - removed);
        assert_eq!(p.save["stones"], stones - price);
        assert_eq!(result["hon"]["nghiep"], debt - removed);
        assert_eq!(
            test_support::restart(&state)
                .accounts
                .get(&p.user_id)
                .unwrap()
                .save,
            p.persisted_save()
        );
    }
    let mut p = player(&state, PATHS[0]);
    p.save["stones"] = json!(10_000);
    p.save["bag"]["tay_tam_dan"] = json!(2);
    for cmd in ["nghiep.cung", "nghiep.uongDan"] {
        p.save["satNghiep"] = json!(0);
        let before = p.save.clone();
        assert_eq!(call(&state, &mut p, cmd, json!({"diem":1}))["ok"], false);
        assert_eq!(p.save, before, "zero karma consumes no money or potion");
    }
    for debt in [35, 200] {
        p.save["satNghiep"] = json!(debt);
        let result = call(&state, &mut p, "nghiep.uongDan", json!({"bot":9999}));
        assert_eq!(result["ok"], true);
        assert_eq!(result["bot"], debt.min(100));
        assert_eq!(result["con"], debt - debt.min(100));
    }
    assert_eq!(bag_item_count(&p.save, "tay_tam_dan"), 0);
    for value in [json!(-1), json!("all"), json!(1.5), Value::Null] {
        let before = p.save.clone();
        assert_eq!(
            call(&state, &mut p, "nghiep.cung", json!({"diem":value}))["ok"],
            false
        );
        assert_eq!(p.save, before);
    }
}

#[test]
fn karma_mutations_roll_back_failed_commit_and_receipts_replay_with_current_hon_projection() {
    let state = test_support::state();
    let mut p = player(&state, PATHS[0]);
    p.save["satNghiep"] = json!(150);
    p.save["stones"] = json!(10_000);
    p.save["bag"]["tay_tam_dan"] = json!(1);
    state
        .active_sessions
        .insert(p.user_id.clone(), "karma-session".into());
    let (tx, mut packets) = tokio::sync::mpsc::unbounded_channel();
    p.tx = tx;
    for (cmd, payload) in [
        ("nghiep.cung", json!({"rid":1,"diem":10})),
        ("nghiep.uongDan", json!({"rid":2})),
    ] {
        let before = p.clone();
        test_support::fail_writes(&state, true);
        let failed = call(&state, &mut p, cmd, payload.clone());
        assert_eq!(failed["ok"], false);
        assert_eq!(failed["applied"], false);
        assert_eq!(p.persisted_save(), before.persisted_save());
        assert!(packets.try_recv().is_err());
        test_support::fail_writes(&state, false);
        let result = call(&state, &mut p, cmd, payload.clone());
        assert_eq!(result["ok"], true);
        while packets.try_recv().is_ok() {}
        let bag = p.save["bag"].clone();
        let stones = p.save["stones"].clone();
        assert_eq!(call(&state, &mut p, cmd, payload)["con"], result["con"]);
        assert_eq!(p.save["bag"], bag);
        assert_eq!(p.save["stones"], stones);
        while packets.try_recv().is_ok() {}
    }
    assert_eq!(p.save["satNghiep"], 40);
    let old = call(&state, &mut p, "nghiep.cung", json!({"rid":1,"diem":10}));
    assert_eq!(old["con"], 140, "stable transaction outcome");
    assert_eq!(
        old["hon"]["nghiep"], 40,
        "current projection must not rewind the panel"
    );
    assert_eq!(p.save["satNghiep"], 40);
}
