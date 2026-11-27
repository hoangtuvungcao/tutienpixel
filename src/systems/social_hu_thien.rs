//! Read-only Sỹ Sách Điện calendar and basic eligibility from public module 74.
//! There is no encounter/roster ledger yet: never advertise an open entrance,
//! create a fictional roster, spend resources or issue loot from this catalogue.
use crate::state::{AppState, OnlinePlayer, SectRecord};
use serde_json::{json, Value};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const VN_OFFSET: i64 = 7 * HOUR;
const BLOCKED: &str = "Sỹ Sách Điện chưa mở trên máy chủ này: chưa có sổ phiên và đội hình quái được xác minh. Lịch và điều kiện dưới đây chỉ để tra cứu; chưa nhận người hoặc phát thưởng.";

fn calendar(now: i64) -> Value {
    let today = (now + VN_OFFSET).div_euclid(DAY);
    for offset in 0..8 {
        let day = today + offset;
        if (day + 4).rem_euclid(7) != 4 {
            continue;
        }
        let starts = day * DAY - VN_OFFSET + 20 * HOUR + 16 * 60_000;
        if now < starts + 30 * 60_000 {
            return json!({
                "id":format!("htd:{starts}"),
                "ngay":crate::state::vn_day(starts),
                "baoLuc":starts-16*60_000,
                "batDauLuc":starts,
                "dongCuaLuc":starts+20*60_000,
                "ketThucLuc":starts+30*60_000,
            });
        }
    }
    unreachable!("a Thursday exists within eight days")
}

fn member(state: &AppState, player: &str) -> Option<SectRecord> {
    state
        .sects
        .iter()
        .find(|s| s.chu_id == player || s.thanh_vien.iter().any(|m| m["id"] == player))
        .map(|s| s.value().clone())
}

fn old_enough(since: Option<i64>, now: i64) -> bool {
    since.is_some_and(|since| since > 0 && now.saturating_sub(since) >= 3 * HOUR)
}

fn basic_error(
    state: &AppState,
    p: &OnlinePlayer,
    sect: Option<&SectRecord>,
    now: i64,
) -> Option<&'static str> {
    let Some(sect) = sect else {
        return Some("khong_o_tong");
    };
    if !old_enough(sect.co["taoLuc"].as_i64(), now) {
        return Some("tong_non");
    }
    let joined = sect
        .thanh_vien
        .iter()
        .find(|m| m["id"] == p.id)
        .and_then(|m| m["vaoLuc"].as_i64())
        .or_else(|| {
            (sect.chu_id == p.id)
                .then(|| sect.co["taoLuc"].as_i64())
                .flatten()
        });
    if !old_enough(joined, now) {
        return Some("moi_vao_tong");
    }
    let realm = p.save["realm"].as_str().unwrap_or("");
    let known = state.game_data["REALMS"]
        .as_array()
        .is_some_and(|realms| realms.iter().any(|r| r["id"].as_str() == Some(realm)));
    if !known || !crate::systems::inventory::realm_at_least(realm, "luyen_khi_7") {
        return Some("chua_du_canh_gioi");
    }
    if p.downed || !p.hp.is_finite() || p.hp <= 0.0 {
        return Some("trong_thuong");
    }
    None
}

fn status(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let ky = calendar(now);
    let phase = if now < ky["baoLuc"].as_i64().unwrap() {
        "NGHI"
    } else if now < ky["batDauLuc"].as_i64().unwrap() {
        "BAO"
    } else {
        "MO"
    };
    let sect = member(state, &p.id);
    let basic = basic_error(state, p, sect.as_ref(), now);
    // A current roster cannot be reconstructed from today's membership after
    // the 20:00 lock. Report it as absent until a durable roster writer exists.
    let code = basic.unwrap_or("chua_co_bang");
    let rules = &state.world_data["HuThien"];
    json!({
        "serverNow":now,"ky":ky,"gd":phase,"chiDoc":true,
        "lyDoDong":BLOCKED,"moCua":false,"conNhan":false,
        "lichConNhan":phase=="MO" && now<ky["dongCuaLuc"].as_i64().unwrap(),
        "coBang":false,"hoan":false,"thu":false,"bang":[],"daVao":false,
        "dangTrong":rules["MAPS"].as_array().is_some_and(|maps| maps.iter().any(|map| map.as_str()==Some(p.map_id.as_str()))),
        "toiDaMoiTong":rules["TOI_DA_MOI_TONG"],"ai1DongPhut":15,
        "pk":rules["PK_AI"],"pkDinh":1,
        "hoiSinh":{"dau":10,"moiLan":10,"toiDa":90},
        "toi":{
            "coTong":sect.is_some(),"tongId":sect.as_ref().map(|s| &s.id),
            "tongTen":sect.as_ref().map(|s| &s.ten),
            "duDieuKienCoBan":basic.is_none(),"ly":code,
            "lyText":rules["LOI"][code].as_str().unwrap_or("Chưa đủ điều kiện."),
        },
        "luat":{
            "tuoiTongMs":rules["TUOI_TONG_MS"],"tuoiThanhVienMs":rules["TUOI_THANH_VIEN_MS"],
            "tongToiThieu":rules["TONG_TOI_THIEU"],"tongToiThieuKy":rules["TONG_TOI_THIEU_KY"],
            "canCanhGioi":rules["CAN_CANH_GIOI"],"canNgocPhu":rules["CAN_NGOC_PHU"],
            "ngocPhuToiDa":rules["NGOC_PHU_TOI_DA"],"camMs":rules["CAM_MS"],"pk":rules["PK_AI"],
        },
        "chuaSanSang":["roster_journal","verified_spawn_roster","loot_distribution","weekly_claim_ledger"],
    })
}

pub(super) fn handle(state: &AppState, p: &OnlinePlayer, cmd: &str, now: i64) -> Option<Value> {
    if !cmd.starts_with("huthien.") {
        return None;
    }
    let ht = status(state, p, now);
    Some(if cmd == "huthien.xem" {
        json!({"ok":true,"ht":ht})
    } else {
        json!({"ok":false,"ma":"chua_ho_tro","why":BLOCKED,"ht":ht})
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use std::sync::Arc;

    fn at(value: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(value)
            .unwrap()
            .timestamp_millis()
    }
    fn now() -> i64 {
        at("2026-11-26T20:16:00+07:00")
    }
    fn ready() -> (Arc<AppState>, OnlinePlayer, SectRecord) {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        p.save["realm"] = json!("luyen_khi_7");
        let sect = SectRecord {
            id: "test-sect".into(),
            ten: "Tông Kiểm Thử".into(),
            phe: "chinh_dao".into(),
            chu_id: p.id.clone(),
            chu_ten: p.name.clone(),
            cap: 1,
            quy: 0,
            thong_bao: String::new(),
            co: json!({"taoLuc":now()-3*HOUR}),
            thanh_vien: vec![json!({"id":p.id,"vaoLuc":now()-3*HOUR})],
            don_xin: vec![],
        };
        state.sects.insert(sect.id.clone(), sect.clone());
        (state, p, sect)
    }

    #[test]
    fn calendar_matches_public_thursday_schedule_and_boundary_rollover() {
        let (state, p, _) = ready();
        let start = now();
        for (stamp, phase, calendar_admission) in [
            (start - 16 * 60_000 - 1, "NGHI", false),
            (start - 16 * 60_000, "BAO", false),
            (start - 1, "BAO", false),
            (start, "MO", true),
            (start + 20 * 60_000 - 1, "MO", true),
            (start + 20 * 60_000, "MO", false),
            (start + 30 * 60_000 - 1, "MO", false),
        ] {
            let value = status(&state, &p, stamp);
            assert_eq!(value["gd"], phase);
            assert_eq!(value["lichConNhan"], calendar_admission);
            assert_eq!(value["ky"]["batDauLuc"], start);
            assert_eq!(
                value["moCua"], false,
                "calendar never opens an unimplemented encounter"
            );
            assert_eq!(value["conNhan"], false);
        }
        assert_eq!(calendar(start + 30 * 60_000)["batDauLuc"], start + 7 * DAY);
        assert_eq!(
            calendar(at("2026-11-27T12:00:00+07:00"))["batDauLuc"],
            start + 7 * DAY
        );
    }

    #[test]
    fn basic_eligibility_uses_actual_roster_age_and_known_realm() {
        let (state, mut p, mut sect) = ready();
        assert_eq!(basic_error(&state, &p, Some(&sect), now()), None);
        assert_eq!(
            basic_error(&state, &p, Some(&sect), now() - 1),
            Some("tong_non")
        );
        sect.co["taoLuc"] = json!(now() - 4 * HOUR);
        sect.thanh_vien[0]["vaoLuc"] = json!(now() - 3 * HOUR + 1);
        assert_eq!(
            basic_error(&state, &p, Some(&sect), now()),
            Some("moi_vao_tong")
        );
        sect.thanh_vien[0]["vaoLuc"] = json!(now() + 1);
        assert_eq!(
            basic_error(&state, &p, Some(&sect), now()),
            Some("moi_vao_tong")
        );
        sect.thanh_vien[0]["vaoLuc"] = json!(now() - 3 * HOUR);
        for realm in ["pham_nhan", "luyen_khi_6", "truc_co_fake", ""] {
            p.save["realm"] = json!(realm);
            assert_eq!(
                basic_error(&state, &p, Some(&sect), now()),
                Some("chua_du_canh_gioi")
            );
        }
        for realm in ["luyen_khi_7", "truc_co_1"] {
            p.save["realm"] = json!(realm);
            assert_eq!(basic_error(&state, &p, Some(&sect), now()), None);
        }
        p.downed = true;
        assert_eq!(
            basic_error(&state, &p, Some(&sect), now()),
            Some("trong_thuong")
        );
    }

    #[test]
    fn status_does_not_trust_cached_sect_or_fabricate_a_locked_roster() {
        let (state, mut p, _) = ready();
        p.sect_id = Some("forged".into());
        p.sect_name = Some("Forged".into());
        let value = status(&state, &p, now());
        assert_eq!(value["toi"]["tongId"], "test-sect");
        assert_eq!(value["toi"]["duDieuKienCoBan"], true);
        assert_eq!(value["toi"]["ly"], "chua_co_bang");
        assert_eq!(value["coBang"], false);
        assert_eq!(value["bang"], json!([]));
        state.sects.clear();
        let value = status(&state, &p, now());
        assert_eq!(value["toi"]["coTong"], false);
        assert_eq!(value["toi"]["ly"], "khong_o_tong");
    }

    #[tokio::test]
    async fn social_handler_exposes_read_only_status_and_rejects_gameplay_without_mutation() {
        let (state, p, _) = ready();
        let room = state.get_or_create_room("tan_vien", 1);
        let before = p.save.clone();
        room.write().await.players.insert(p.id.clone(), p);
        for cmd in [
            "huthien.xem",
            "huthien.vao",
            "huthien.nhat",
            "huthien.roi",
            "huthien.van",
            "huthien.thuong",
        ] {
            let result = crate::systems::social_activities::handle_social_cmd(
                &state,
                &room,
                "test-player",
                cmd,
                &json!({"thu":true,"ngocPhu":999,"thuong":999999,"ok":true}),
            )
            .await
            .unwrap();
            assert_eq!(result["ok"], cmd == "huthien.xem");
            assert_eq!(result["ht"]["chiDoc"], true);
            assert_eq!(result["ht"]["moCua"], false);
            assert_eq!(room.read().await.players["test-player"].save, before);
        }
        assert_eq!(
            state.rooms.len(),
            1,
            "status never creates an activity room"
        );
    }
}
