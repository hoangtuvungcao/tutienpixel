//! Server evaluation of Quest.objectives and STAGE_REWARD from the public client.
//! Flags are read only here: the activity that owns an objective must record it.
use super::*;

fn number(save: &Value, key: &str) -> u64 {
    save.get("flags")
        .and_then(|f| f.get(key))
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

fn skill_tier(save: &Value) -> u64 {
    save.pointer("/flags/dot_pha_chieu/c")
        .and_then(Value::as_object)
        .map(|skills| {
            skills
                .values()
                .filter_map(|v| v.get("t").and_then(Value::as_u64))
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

fn knows_dao(save: &Value) -> bool {
    // ChinhDao.dao derives the path from the carried relic, including old saves
    // created before the local backend began persisting flags.dao.
    [
        "hon_phien",
        "kiem_hap",
        "thiet_hoan",
        "hong_loan_ket",
        "van_khuc_thu",
        "huyet_phach_chau",
        "van_doc_ho_lo",
        "bo_de_niem_chau",
    ]
    .iter()
    .any(|id| bag_item_count(save, id) > 0)
}

/// Invoked only from the authoritative lethal-hit transaction, never a quest
/// packet. Stage gates mirror the public Quest progress recorders.
pub(super) fn record_monster_kill(save: &mut Value, kind: &str, mutant: bool, natural: bool) {
    if !natural {
        return;
    }
    if mutant {
        let counter = match (save["stage"].as_i64(), kind) {
            (Some(28), "xuyen_son_giap") => Some(("ha_xsg_bien_di", 5)),
            (Some(36), "thach_quy") => Some(("ha_tq_bien_di", 100)),
            _ => None,
        };
        if let Some((key, cap)) = counter {
            increment_capped(save, key, cap);
        }
    }
    let key = match (save["stage"].as_i64(), kind) {
        (Some(23), "than_thu_xich_long") => Some("ha_xich_long"),
        (Some(24..=34), "linh_ho_tran_son") => Some("ha_linh_ho"),
        _ => None,
    };
    if let Some(key) = key {
        set_flag(save, key);
    }
}

/// Read the server's encounter checkpoint, including bosses killed before a
/// later stage is lost. Reconciliation is idempotent and shares its commit.
pub(super) fn record_encounter_progress(save: &mut Value) {
    if save["svActivity"]["spectator"] == true || save["svActivity"]["abandoned"] == true {
        return;
    }
    let key = match (save["stage"].as_i64(), save["svActivity"]["kind"].as_str()) {
        (Some(21), Some("huyetsac")) if save["svActivity"]["questBossKilled"] == true => {
            Some("huyet_sac_boss")
        }
        (Some(22), Some("daiphu")) if save["svActivity"]["won"] == true => Some("thang_dai_phu"),
        (Some(30), Some("yenlang")) if save["svActivity"]["defeated"]["yl_toc_truong"] == true => {
            Some("ha_toc_truong")
        }
        (Some(31), Some("lamlang")) if save["svActivity"]["defeated"]["hoang_cuu_bao"] == true => {
            Some("ha_hoang_cuu_bao")
        }
        _ => None,
    };
    if let Some(key) = key {
        set_flag(save, key);
    }
}

fn increment_capped(save: &mut Value, key: &str, cap: u64) {
    let count = number(save, key).saturating_add(1).min(cap);
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    save["flags"][key] = json!(count);
}

pub(super) fn record_convoy_delivery(save: &mut Value, rank: &str) {
    if save["stage"].as_i64().unwrap_or(0) <= 25 {
        increment_capped(save, "van_tieu_giao", 3);
    }
    if matches!(rank, "do" | "vang") {
        increment_capped(save, "tieu_do_giao", 3);
    }
}

pub(super) fn record_tam_ma_completion(save: &mut Value) -> bool {
    if !save["stage"]
        .as_i64()
        .is_some_and(|stage| (26..=31).contains(&stage))
        || flag(save, "xong_huyen_khong")
    {
        return false;
    }
    set_flag(save, "xong_huyen_khong");
    true
}

pub(super) fn later_stage_complete(state: &AppState, p: &OnlinePlayer, stage: i64) -> bool {
    let save = &p.save;
    let has = |id, n| bag_item_count(save, id) >= n;
    let realm = save
        .get("realm")
        .and_then(Value::as_str)
        .unwrap_or("pham_nhan");
    let at = |r| realm_at_least(realm, r);
    match stage {
        19 => {
            flag(save, "tan_tu_chien_bang_xong")
                && has("phong_linh_thao", 10)
                && has("nam_linh_chi", 5)
        }
        20 => {
            (flag(save, "hang_dong_da_lay_ruong") || flag(save, "qua_hang_dong"))
                && flag(save, "ren_vu_khi_chinh")
        }
        21 => {
            flag(save, "huyet_sac_boss")
                && (flag(save, "dai_hoi_thang") || number(save, "dai_hoi_tham_gia") >= 3)
        }
        22 => at("luyen_khi_10") && flag(save, "thang_dai_phu"),
        23 => flag(save, "ha_xich_long"),
        24 => {
            let used = flag(save, "dung_dan_ngu_hanh")
                || food_active(save)
                    .get("dan_ngu_hanh")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    > AppState::now_ms();
            let formation = state
                .game_data
                .pointer("/Formations/DEFS")
                .and_then(Value::as_object)
                .map(|defs| {
                    defs.values()
                        .filter_map(|d| d.get("item").and_then(Value::as_str))
                        .any(|id| has(id, 1))
                })
                .unwrap_or(false);
            at("truc_co_1") && used && formation
        }
        25 => at("truc_co_1") && number(save, "van_tieu_giao") >= 3,
        26 => (flag(save, "co_tong_mon") || p.sect_id.is_some()) && knows_dao(save),
        27 => has("nguu_sung", 3) && has("nanh_ho", 3) && skill_tier(save) >= 1,
        28 => number(save, "ha_xsg_bien_di") >= 5 && has("xuyen_son_giap_phien", 10),
        29 => {
            has("tay_tam_dan", 3)
                && save
                    .pointer("/flags/nguPho")
                    .and_then(Value::as_object)
                    .map(|fish| {
                        fish.values()
                            .filter_map(Value::as_f64)
                            .any(|weight| weight >= 10_000.0)
                    })
                    .unwrap_or(false)
        }
        30 => flag(save, "ha_toc_truong"),
        31 => flag(save, "ha_hoang_cuu_bao") && flag(save, "xong_huyen_khong"),
        32 => at("truc_co_1") && (flag(save, "doc_am_hieu") || has("quy_dien", 1)),
        33 => flag(save, "giao_chuyen_dau"),
        34 => {
            (at("truc_co_2")
                || flag(save, "luyen_ngung_nguyen")
                || has("ngung_nguyen_dan", 1)
                || flag(save, "doi_huyet_ngoc_chi")
                || has("huyet_ngoc_chi", 1))
                && (flag(save, "ha_linh_ho") || flag(save, "ha_ma_bao"))
        }
        35 => at("truc_co_2") && skill_tier(save) >= 3,
        36 => {
            number(save, "tieu_do_giao") >= 3
                && number(save, "ha_tq_bien_di") >= 100
                && (has("tru_ma_lenh", 50) || has("tu_si_hon", 50))
                && has("thuy_mach_bi_phien", 5)
                && has("xich_diem_quy_dan", 2)
        }
        37 => at("truc_co_3") || has("dinh_co_dan", 1),
        38 => at("truc_co_3"),
        _ => false,
    }
}

pub(super) fn turn_in_npc(stage: i64) -> Option<&'static str> {
    match stage {
        6 => Some("ly_thanh"),
        13 | 16 => Some("dai_phu"),
        15 => Some("tang_kinh_lao_nhan"),
        23 => Some("tho_ren"),
        27 | 28 | 29 | 36 => Some("tong_mon_quan_su"),
        _ => None,
    }
}

pub(super) fn apply_stage_reward(save: &mut Value, stage: i64) -> Result<(), String> {
    let (done, costs, items): (&str, &[(&str, u32)], &[(&str, u32)]) = match stage {
        6 => ("bao_cong_3", &[], &[("truc_diep_boi", 1)]),
        13 => (
            "bao_cong_4",
            &[],
            &[
                ("duoc_y_boi", 1),
                ("hat_linh_diep", 3),
                ("hat_huyet_thao", 3),
            ],
        ),
        15 => (
            "bao_cong_yeu_cot",
            &[],
            &[
                ("phu_thanh_tam", 2),
                ("phu_toc_hanh", 1),
                ("hat_linh_diep", 2),
                ("hat_huyet_thao", 2),
            ],
        ),
        16 => (
            "bao_cong_doc_dang",
            &[],
            &[
                ("phu_kim_giap", 2),
                ("phu_hoa", 1),
                ("hat_thanh_tam", 2),
                ("hat_linh_diep", 2),
            ],
        ),
        23 => (
            "bao_cong_xich_long",
            &[],
            &[("co_bich_moc", 3), ("tran_than_thach", 3)],
        ),
        27 => (
            "bao_cong_nop_tong_mon",
            &[("nguu_sung", 3), ("nanh_ho", 3)],
            &[],
        ),
        28 => ("bao_cong_xuyen_son", &[("xuyen_son_giap_phien", 10)], &[]),
        29 => ("bao_cong_tay_tam", &[("tay_tam_dan", 3)], &[]),
        36 => (
            "bao_cong_lap_cong_hau_ky",
            &[("thuy_mach_bi_phien", 5), ("xich_diem_quy_dan", 2)],
            &[],
        ),
        _ => return Ok(()),
    };
    if flag(save, done) {
        return Ok(());
    }
    let mut costs = costs.to_vec();
    if stage == 36 {
        let dao = save
            .pointer("/flags/dao")
            .and_then(Value::as_str)
            .unwrap_or("");
        let order = if ["ma", "hop", "huyet", "doc"].contains(&dao) {
            ["tu_si_hon", "tru_ma_lenh"]
        } else {
            ["tru_ma_lenh", "tu_si_hon"]
        };
        let currency = order
            .into_iter()
            .find(|id| bag_item_count(save, id) >= 50)
            .ok_or("Chưa đủ 50 lệnh cùng loại.")?;
        costs.push((currency, 50));
    }
    // Validate every debit and credit before changing the save.
    if costs.iter().any(|(id, n)| bag_item_count(save, id) < *n) {
        return Err("Chưa đủ vật phẩm nộp nhiệm vụ.".into());
    }
    for (id, n) in items {
        if stage == 6 && flag(save, "bao_cong_2") {
            continue;
        }
        if bag_item_count(save, id).checked_add(*n).is_none() {
            return Err("Túi vật phẩm đã đạt giới hạn.".into());
        }
    }
    for (id, n) in costs {
        remove_bag_item(save, id, n);
    }
    for (id, n) in items {
        if stage != 6 || !flag(save, "bao_cong_2") {
            add_bag_item(save, id, *n);
        }
    }
    set_flag(save, done);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kill_progress_requires_matching_stage_and_natural_mutants_and_caps() {
        let mut save = json!({"stage":28,"flags":{}});
        for (mutant, natural) in [(false, true), (true, false)] {
            record_monster_kill(&mut save, "xuyen_son_giap", mutant, natural);
        }
        assert_eq!(number(&save, "ha_xsg_bien_di"), 0);
        for _ in 0..8 {
            record_monster_kill(&mut save, "xuyen_son_giap", true, true);
        }
        assert_eq!(number(&save, "ha_xsg_bien_di"), 5);
        save["stage"] = json!(36);
        record_monster_kill(&mut save, "xuyen_son_giap", true, true);
        assert_eq!(number(&save, "ha_tq_bien_di"), 0);
        for _ in 0..105 {
            record_monster_kill(&mut save, "thach_quy", true, true);
        }
        assert_eq!(number(&save, "ha_tq_bien_di"), 100);
        for (stage, kind, key) in [
            (23, "than_thu_xich_long", "ha_xich_long"),
            (24, "linh_ho_tran_son", "ha_linh_ho"),
            (34, "linh_ho_tran_son", "ha_linh_ho"),
        ] {
            save["stage"] = json!(stage);
            record_monster_kill(&mut save, kind, false, true);
            assert!(flag(&save, key));
        }
        record_monster_kill(&mut save, "song_duc_ma_bao", false, true);
        assert!(
            !flag(&save, "ha_ma_bao"),
            "the legacy flag is not a new alternative kill objective"
        );
    }

    #[test]
    fn convoy_credits_match_public_early_delivery_and_red_gold_rules() {
        let mut save = json!({"stage":20,"flags":{}});
        record_convoy_delivery(&mut save, "trang");
        assert_eq!(number(&save, "van_tieu_giao"), 1);
        assert_eq!(number(&save, "tieu_do_giao"), 0);
        for rank in ["do", "vang", "do", "vang"] {
            record_convoy_delivery(&mut save, rank);
        }
        assert_eq!(number(&save, "van_tieu_giao"), 3);
        assert_eq!(number(&save, "tieu_do_giao"), 3);
        save = json!({"stage":36,"flags":{}});
        record_convoy_delivery(&mut save, "do");
        assert_eq!(number(&save, "van_tieu_giao"), 0);
        assert_eq!(number(&save, "tieu_do_giao"), 1);
    }

    #[test]
    fn encounter_flags_require_authoritative_matching_objective_and_participation() {
        for (stage, kind, key, checkpoint) in [
            (
                21,
                "huyetsac",
                "huyet_sac_boss",
                json!({"questBossKilled":true}),
            ),
            (22, "daiphu", "thang_dai_phu", json!({"won":true})),
            (
                30,
                "yenlang",
                "ha_toc_truong",
                json!({"defeated":{"yl_toc_truong":true}}),
            ),
            (
                31,
                "lamlang",
                "ha_hoang_cuu_bao",
                json!({"defeated":{"hoang_cuu_bao":true}}),
            ),
        ] {
            let mut save = json!({"stage":stage,"flags":{},"svActivity":checkpoint});
            save["svActivity"]["kind"] = json!(kind);
            save["svActivity"]["spectator"] = json!(true);
            record_encounter_progress(&mut save);
            assert!(!flag(&save, key));
            save["svActivity"]["spectator"] = json!(false);
            save["svActivity"]["abandoned"] = json!(true);
            record_encounter_progress(&mut save);
            assert!(!flag(&save, key));
            save["svActivity"]["abandoned"] = json!(false);
            record_encounter_progress(&mut save);
            assert!(flag(&save, key));
            let done = save.clone();
            record_encounter_progress(&mut save);
            assert_eq!(save, done);
        }
    }
    #[test]
    fn submission_costs_are_atomic_and_do_not_merge_pvp_currencies() {
        let mut save = json!({"flags":{},"bag":{"thuy_mach_bi_phien":5,"xich_diem_quy_dan":2,"tru_ma_lenh":25,"tu_si_hon":25}});
        let before = save.clone();
        assert!(apply_stage_reward(&mut save, 36).is_err());
        assert_eq!(save, before);
        save["bag"]["tu_si_hon"] = json!(50);
        apply_stage_reward(&mut save, 36).unwrap();
        assert_eq!(bag_item_count(&save, "tru_ma_lenh"), 25);
        assert_eq!(bag_item_count(&save, "tu_si_hon"), 0);
        let done = save.clone();
        apply_stage_reward(&mut save, 36).unwrap();
        assert_eq!(save, done);
    }

    #[test]
    fn legacy_reward_flag_avoids_duplicate_bamboo_charm() {
        let mut save = json!({"flags":{"bao_cong_2":true},"bag":{}});
        apply_stage_reward(&mut save, 6).unwrap();
        assert_eq!(bag_item_count(&save, "truc_diep_boi"), 0);
        assert!(flag(&save, "bao_cong_3"));
    }
}
