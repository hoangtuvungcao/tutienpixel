use crate::state::{get_realm_stats, AppState, OnlinePlayer, SectRecord};
use serde_json::{json, Value};

fn number(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or(0).max(0)
}

fn member<'a>(sects: &'a [SectRecord], id: &str) -> Option<&'a SectRecord> {
    sects
        .iter()
        .find(|s| s.chu_id == id || s.thanh_vien.iter().any(|m| m["id"] == id))
}

fn emblem<'a>(state: &'a AppState, s: &'a SectRecord) -> &'a str {
    s.co.get("bieuTuong")
        .and_then(Value::as_str)
        .unwrap_or_else(|| {
            state.world_data["Sect"]["BIEU_TUONG"][0]
                .as_str()
                .unwrap_or("kiem")
        })
}

pub(super) fn membership(state: &AppState, s: &SectRecord, id: &str) -> Value {
    let role = if s.chu_id == id {
        "tong_chu"
    } else {
        match s
            .thanh_vien
            .iter()
            .find(|m| m["id"] == id)
            .and_then(|m| m["chuc"].as_str())
        {
            Some("truong_lao" | "Trưởng Lão" | "Hộ Pháp") => "truong_lao",
            _ => "truyen_nhan",
        }
    };
    json!({"id":s.id,"ten":s.ten,"phe":s.phe,"pheTen":state.world_data["Sect"]["PHE"][&s.phe]["ten"],"bieuTuong":emblem(state,s),"chuc":state.world_data["Sect"]["PHE"][&s.phe]["chuc"][role]})
}

fn reputation(state: &AppState, s: &SectRecord, own: bool) -> Value {
    let rules = &state.world_data["Sect"]["UY_DANH"];
    let kn = number(&s.co, "kinhNghiem");
    let tmc = json!({"diem":number(&s.co["tmc"],"diem"),"nhanh":number(&s.co["tmc"],"nhanh"),"thang":number(&s.co["tmc"],"thang"),"hoa":number(&s.co["tmc"],"hoa"),"thua":number(&s.co["tmc"],"thua"),"voDich":number(&s.co["tmc"],"voDich")});
    let hasat = number(&s.co["sySach"], "haSat");
    let linhthu = json!({"thang":number(&s.co["linhThu"],"thang"),"hoa":number(&s.co["linhThu"],"hoa"),"thua":number(&s.co["linhThu"],"thua")});
    let phongdia = json!({"thuong":number(&s.co["phongDia"],"thuong"),"trung":number(&s.co["phongDia"],"trung"),"ha":number(&s.co["phongDia"],"ha")});
    let count = |stats: &Value, weights: &Value, keys: &[&str]| {
        keys.iter().fold(0_i64, |sum, key| {
            sum.saturating_add(number(stats, key).saturating_mul(number(weights, key)))
        })
    };
    let points = [
        kn / rules["KN_MOI_DIEM"].as_i64().unwrap_or(100).max(1),
        number(&tmc, "diem")
            .saturating_mul(number(rules, "TMC_MOI_DIEM"))
            .saturating_add(number(&tmc, "nhanh")),
        hasat.saturating_mul(number(rules, "HA_SAT")),
        count(&linhthu, &rules["LINH_THU"], &["thang", "hoa", "thua"]),
        count(&phongdia, &rules["PHONG_DIA"], &["thuong", "trung", "ha"]),
    ];
    json!({"id":s.id,"ten":s.ten,"chu":s.chu_ten,"so":s.thanh_vien.len(),"cap":s.cap,"capTen":state.world_data["Sect"]["CAP"][s.cap.clamp(1,3) as usize]["ten"],
        "phe":s.phe,"pheTen":state.world_data["Sect"]["PHE"][&s.phe]["ten"],"bieuTuong":emblem(state,s),"la":own,"uyDanh":points.iter().fold(0_i64,|sum,n|sum.saturating_add(*n)),
        "ct":{"kn":kn,"tmc":tmc,"haSat":hasat,"linhThu":linhthu,"phongDia":phongdia,"diem":points}})
}

pub(super) fn handle(state: &AppState, p: &OnlinePlayer, cmd: &str, payload: &Value) -> Value {
    let sects: Vec<SectRecord> = state.sects.iter().map(|s| s.value().clone()).collect();
    let mut players:Vec<Value>=state.accounts.iter().filter(|a|a.has_char).map(|a| {
        let (save,appearance)=if a.user_id==p.user_id {(&p.save,&p.appearance)}else{(&a.save,&a.appearance)};
        let name=appearance.get("name").and_then(Value::as_str).unwrap_or(&a.username);
        let realm=save.get("realm").and_then(Value::as_str).unwrap_or("pham_nhan");
        let realm_order=state.game_data["REALMS"].as_array().and_then(|a|a.iter().position(|r|r["id"]==realm)).unwrap_or(0);
        let exp=save.get("exp").and_then(Value::as_f64).filter(|v|v.is_finite()&&*v>=0.0).unwrap_or(0.0);
        json!({"id":a.user_id,"ten":name,"name":name,"realm":realm,"canhGioi":get_realm_stats(realm).name,"exp":exp,
            "tong":member(&sects,&a.user_id).map(|s|membership(state,s,&a.user_id)),"online":state.online_users.contains_key(&a.user_id),"la":a.user_id==p.user_id,"realmOrder":realm_order})
    }).collect();
    // Cultivation progress is ordered by realm, then progress within that
    // realm. Quest kill counters are unrelated to a cultivator's standing.
    players.sort_by(|a, b| {
        b["realmOrder"]
            .as_u64()
            .cmp(&a["realmOrder"].as_u64())
            .then_with(|| {
                b["exp"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .total_cmp(&a["exp"].as_f64().unwrap_or(0.0))
            })
            .then_with(|| a["ten"].as_str().cmp(&b["ten"].as_str()))
            .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
    });
    for (index, row) in players.iter_mut().enumerate() {
        row["hang"] = json!(index + 1);
        row.as_object_mut().unwrap().remove("realmOrder");
    }
    if cmd == "xephang.tusi" {
        let query = payload.get("ten").and_then(Value::as_str).unwrap_or("");
        return match players
            .iter()
            .find(|row| row["ten"].as_str() == Some(query))
        {
            Some(row) => {
                let mut row = row.clone();
                row["ok"] = json!(true);
                row
            }
            None => json!({"ok":false,"why":"Không tìm thấy tu sĩ ấy."}),
        };
    }
    let own_sect = member(&sects, &p.id).map(|s| s.id.as_str());
    let mut guilds: Vec<Value> = sects
        .iter()
        .map(|s| reputation(state, s, own_sect == Some(&s.id)))
        .collect();
    guilds.sort_by(|a, b| {
        number(b, "uyDanh")
            .cmp(&number(a, "uyDanh"))
            .then_with(|| a["ten"].as_str().cmp(&b["ten"].as_str()))
            .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
    });
    let player_rank = players.iter().position(|v| v["la"] == true).map(|i| i + 1);
    let sect_rank = guilds.iter().position(|v| v["la"] == true).map(|i| i + 1);
    if cmd == "vinhdanh.xem" {
        let leaders = [
            ("dh_luyen_khi", None),
            ("dh_truc_co", None),
            ("phong_van", players.first()),
            ("tong_mon", guilds.first()),
            ("chien_bang", None),
        ];
        return json!({"ok":true,"muc":leaders.iter().map(|(id,leader)|json!({"id":id,"nguoi":leader.and_then(|v|v["ten"].as_str()),"la":leader.map(|v|v["la"]==true).unwrap_or(false),"cu":[]})).collect::<Vec<_>>(),"capNhat":AppState::now_ms()});
    }
    json!({"ok":true,"tuSi":players,"tongMon":guilds,"hangTuSi":player_rank,"hangTong":sect_rank,"uyDanhTong":sect_rank.map(|i|guilds[i-1]["uyDanh"].clone()),"capNhat":AppState::now_ms(),"danhHieu":{}})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::ServerConfig, state::test_support};

    #[test]
    fn ranks_expose_public_ui_fields_and_sort_real_progress_without_a_synthetic_score() {
        let state = test_support::state();
        let mut p = test_support::player(&state);
        for (name, realm, exp, kills) in [
            ("Lower", "luyen_khi_10", 1_000_000, 1_000_000),
            ("Higher", "truc_co_1", 0, 0),
        ] {
            let account = state.create_or_get_guest(name, &ServerConfig::default());
            let mut account = state.accounts.get_mut(&account.user_id).unwrap();
            account.has_char = true;
            account.appearance["name"] = json!(name);
            account.save["realm"] = json!(realm);
            account.save["exp"] = json!(exp);
            account.save["kills"] = json!(kills);
            if name == "Higher" {
                p.id = account.user_id.clone();
                p.user_id = account.user_id.clone();
                p.save = account.save.clone();
                p.appearance = account.appearance.clone();
            }
        }
        let before = p.save.clone();
        let result = handle(&state, &p, "xephang.xem", &json!({}));
        assert_eq!(result["tuSi"][0]["ten"], "Higher");
        assert_eq!(result["hangTuSi"], 1);
        assert!(result["tongMon"].is_array());
        assert_eq!(
            result["tuSi"][0]["canhGioi"],
            get_realm_stats("truc_co_1").name
        );
        assert_eq!(p.save, before);
        assert_eq!(
            handle(&state, &p, "xephang.tusi", &json!({"ten":"Lower"}))["hang"],
            2
        );
        assert_eq!(
            handle(&state, &p, "xephang.tusi", &json!({"ten":"Unknown"}))["ok"],
            false
        );
        let honor = handle(&state, &p, "vinhdanh.xem", &json!({}));
        assert_eq!(honor["muc"][2]["nguoi"], "Higher");
        assert!(honor["muc"][0]["nguoi"].is_null());
    }
}
