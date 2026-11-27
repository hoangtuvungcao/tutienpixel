//! Individual Linh Sủng lifecycle. Missing growth rates use the documented local rules.
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{bag_item_count, broadcast_room, remove_bag_item};
use rand::Rng;
use serde_json::{json, Value};
use std::sync::Arc;

const SAVE: &str = "svLinhSung";

fn rules(state: &AppState) -> &Value {
    &state.world_data["LinhSung"]
}
fn definition<'a>(state: &'a AppState, id: &str) -> Option<&'a Value> {
    rules(state)["DEFS"]
        .as_array()?
        .iter()
        .find(|d| d["id"] == id)
}
fn normalize(p: &mut OnlinePlayer) {
    if !p.save[SAVE].is_object() {
        p.save[SAVE] = json!({"ds":[],"ap":[],"ra":"","che":"cong","o":6});
    }
    for key in ["ds", "ap"] {
        if !p.save[SAVE][key].is_array() {
            p.save[SAVE][key] = json!([]);
        }
    }
}
fn individual(state: &AppState, kind: &str) -> Option<Value> {
    let def = definition(state, kind)?;
    let mut rng = rand::thread_rng();
    let roots = ["kim", "moc", "thuy", "hoa", "tho"];
    let cap = def["cap"].as_u64().unwrap_or(1).clamp(1, 3);
    Some(
        json!({"id":format!("ls_{}",uuid::Uuid::new_v4().simple()),"k":kind,"ten":def["ten"],
        "cap":1,"ht":cap,"exp":0,"hoa":0,"hp":100,"ph":rng.gen_range(0..4),"tt":rng.gen_range(0..5),
        "bd":if rng.gen_bool(0.05) {1} else {0},"tk":rng.gen_range(0..5),"gt":if rng.gen_bool(0.5){"d"}else{"c"},
        "the":"au","lc":roots[rng.gen_range(0..roots.len())],"sao":[rng.gen_range(1..=5),rng.gen_range(1..=5),rng.gen_range(1..=5)],
        "kn":[["cu_luc",0]],"khoa":false,"gucDen":0}),
    )
}

pub(super) fn packet(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let mut ds = p.save[SAVE]["ds"].as_array().cloned().unwrap_or_default();
    for e in &mut ds {
        let ht = e["ht"].as_u64().unwrap_or(1);
        e["ep"] = json!(e["exp"].as_u64().unwrap_or(0) % 100);
        e["hp"] = json!(e["hoa"].as_u64().unwrap_or(0).min(100));
        e["du"] = json!(e["hoa"].as_u64().unwrap_or(0) >= 100);
        e["da"] = json!(if ht <= 1 { 10 } else { 30 });
        e["tran"] = json!(e["cap"].as_u64().unwrap_or(1) >= 30 * ht);
        e["guc"] = json!((e["gucDen"].as_i64().unwrap_or(0) - now).max(0) / 1000);
        if let Some(d) = definition(state, e["k"].as_str().unwrap_or("")) {
            e["ten"] = d["ten"].clone();
        }
    }
    let ap: Vec<_> = p.save[SAVE]["ap"].as_array().into_iter().flatten().map(|egg|
        json!({"id":egg["id"],"con":(egg["den"].as_i64().unwrap_or(now)-now).max(0)/1000})).collect();
    json!({"v2":true,"ra":p.save[SAVE]["ra"].as_str().unwrap_or(""),"ds":ds,"ap":ap,
        "o":p.save[SAVE]["o"].as_u64().unwrap_or(6),"che":p.save[SAVE]["che"].as_str().unwrap_or("cong"),
        "hpRa":p.save[SAVE]["hpRa"].as_f64().unwrap_or(100.0),"hoi":(p.save[SAVE]["hoiDen"].as_i64().unwrap_or(0)-now).max(0)/1000,"sv":{},"cam":null})
}

fn mutate(state: &AppState, p: &mut OnlinePlayer, cmd: &str, payload: &Value, now: i64) -> Value {
    normalize(p);
    let id = payload["id"].as_str().unwrap_or("");
    let slots = p.save[SAVE]["o"].as_u64().unwrap_or(6).clamp(6, 12) as usize;
    let mut fresh = None;
    match cmd {
        "linhsung.cheDo" => {
            let mode = payload["che"].as_str().unwrap_or("");
            if !["cong", "ho", "theo"].contains(&mode) {
                return super::public_rules::fail("Chế độ không hợp lệ.");
            }
            p.save[SAVE]["che"] = json!(mode);
        }
        "linhsung.ap" => {
            if p.save[SAVE]["ap"].as_array().unwrap().len() >= 2 {
                return super::public_rules::fail("Ổ ấp đã đầy.");
            }
            if !remove_bag_item(
                &mut p.save,
                rules(state)["NOAN"].as_str().unwrap_or("linh_noan"),
                1,
            ) {
                return super::public_rules::fail("Cần một Linh Noãn.");
            }
            let egg =
                json!({"id":format!("egg_{}",uuid::Uuid::new_v4().simple()),"den":now+30*60_000});
            p.save[SAVE]["ap"].as_array_mut().unwrap().push(egg);
        }
        "linhsung.no" | "linhsung.khai" => {
            if p.save[SAVE]["ds"].as_array().unwrap().len() >= slots {
                return super::public_rules::fail("Linh Thú Đại đã đầy.");
            }
            let kind = if cmd == "linhsung.no" {
                let eggs = p.save[SAVE]["ap"].as_array().unwrap();
                let Some(index) = eggs
                    .iter()
                    .position(|e| e["id"] == id && e["den"].as_i64().unwrap_or(i64::MAX) <= now)
                else {
                    return super::public_rules::fail("Linh Noãn chưa nở.");
                };
                let pool: Vec<_> = rules(state)["CAP_MOT"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                if pool.is_empty() {
                    return super::public_rules::fail("Không có giống Linh Sủng.");
                }
                let kind = pool[rand::thread_rng().gen_range(0..pool.len())].to_string();
                p.save[SAVE]["ap"].as_array_mut().unwrap().remove(index);
                kind
            } else {
                if definition(state, id).is_none() || !remove_bag_item(&mut p.save, id, 1) {
                    return super::public_rules::fail("Không sở hữu Linh Sủng phong ấn này.");
                }
                id.to_string()
            };
            let Some(e) = individual(state, &kind) else {
                return super::public_rules::fail("Giống Linh Sủng không hợp lệ.");
            };
            fresh = e["id"].as_str().map(str::to_owned);
            p.save[SAVE]["ds"].as_array_mut().unwrap().push(e);
        }
        "linhsung.thu" => {
            p.save[SAVE]["ra"] = json!("");
        }
        "linhsung.moO" => {
            if slots >= 12 || p.save["stones"].as_i64().unwrap_or(0) < 5000 {
                return super::public_rules::fail("Cần 5.000 Linh Thạch; tối đa 12 ô.");
            }
            crate::systems::combat::add_stones(&mut p.save, -5000);
            p.save[SAVE]["o"] = json!(slots + 1);
        }
        _ => {
            // Legacy sealed pets can be called directly; convert them once.
            if cmd == "linhsung.goi"
                && definition(state, id).is_some()
                && bag_item_count(&p.save, id) > 0
            {
                if p.save[SAVE]["ds"].as_array().unwrap().len() >= slots {
                    return super::public_rules::fail("Linh Thú Đại đã đầy.");
                }
                let Some(e) = individual(state, id) else {
                    return super::public_rules::fail("Không có giống này.");
                };
                remove_bag_item(&mut p.save, id, 1);
                fresh = e["id"].as_str().map(str::to_owned);
                p.save[SAVE]["ds"].as_array_mut().unwrap().push(e);
            }
            let id = fresh.as_deref().unwrap_or(id);
            let Some(index) = p.save[SAVE]["ds"]
                .as_array()
                .unwrap()
                .iter()
                .position(|e| e["id"] == id)
            else {
                return super::public_rules::fail("Không tìm thấy cá thể này.");
            };
            let mut e = p.save[SAVE]["ds"][index].clone();
            let ht = e["ht"].as_u64().unwrap_or(1).clamp(1, 3);
            match cmd {
                "linhsung.goi" => {
                    let requirement = rules(state)["CANH_GIOI"][ht.to_string()]
                        .as_str()
                        .unwrap_or("truc_co_3");
                    let map = state.find_map_def(&p.map_id).unwrap_or(Value::Null);
                    if p.downed
                        || e["gucDen"].as_i64().unwrap_or(0) > now
                        || !crate::systems::inventory::realm_at_least(
                            p.save["realm"].as_str().unwrap_or(""),
                            requirement,
                        )
                        || map["scope"] == "match"
                        || [
                            "tan_vien",
                            "thanh_truc_lam",
                            "hac_thi",
                            "tmc_cho",
                            "dai_hoi_cho",
                        ]
                        .contains(&p.map_id.as_str())
                    {
                        return super::public_rules::fail(
                            "Cảnh giới hoặc nơi này chưa cho xuất chiến.",
                        );
                    }
                    p.save[SAVE]["ra"] = json!(id);
                    p.save[SAVE]["hpRa"] = json!(100);
                }
                "linhsung.an" => {
                    if e["cap"].as_u64().unwrap_or(1) >= 30 * ht
                        && e["hoa"].as_u64().unwrap_or(0) >= 100
                    {
                        return super::public_rules::fail("Đã đầy EXP và hoá hình.");
                    }
                    if !remove_bag_item(&mut p.save, "linh_sung_dan", 1) {
                        return super::public_rules::fail("Cần Linh Sủng Đan.");
                    }
                    let exp = e["exp"].as_u64().unwrap_or(0).saturating_add(25);
                    e["exp"] = json!(exp);
                    e["cap"] = json!((1 + exp / 100).min(ht * 30));
                    e["hoa"] = json!((e["hoa"].as_u64().unwrap_or(0) + 10).min(100));
                }
                "linhsung.tienHoa" => {
                    let def =
                        definition(state, e["k"].as_str().unwrap_or("")).unwrap_or(&Value::Null);
                    let Some(next) = def["sau"].as_str() else {
                        return super::public_rules::fail("Đã là hình thái cuối.");
                    };
                    if e["hoa"].as_u64().unwrap_or(0) < 100
                        || !remove_bag_item(
                            &mut p.save,
                            "hoa_hinh_thach",
                            if ht == 1 { 10 } else { 30 },
                        )
                    {
                        return super::public_rules::fail("Cần đầy hoá hình và đủ Hoá Hình Thạch.");
                    }
                    e["k"] = json!(next);
                    e["ht"] = json!(ht + 1);
                    e["hoa"] = json!(0);
                    p.save[SAVE]["ra"] = json!("");
                }
                "linhsung.hoi" => {
                    if p.save[SAVE]["hoiDen"].as_i64().unwrap_or(0) > now
                        || !remove_bag_item(&mut p.save, "linh_sung_dan", 1)
                    {
                        return super::public_rules::fail(
                            "Chưa hồi được hoặc thiếu Linh Sủng Đan.",
                        );
                    }
                    e["gucDen"] = json!(0);
                    p.save[SAVE]["hpRa"] = json!(100);
                    p.save[SAVE]["hoiDen"] = json!(now + 60_000);
                }
                "linhsung.khoa" => e["khoa"] = json!(payload["bat"].as_bool().unwrap_or(true)),
                "linhsung.tha" => {
                    if e["khoa"] == true || p.save[SAVE]["ra"] == id {
                        return super::public_rules::fail("Mở khoá và thu về trước khi thả.");
                    }
                    p.save[SAVE]["ds"].as_array_mut().unwrap().remove(index);
                    return json!({"ok":true,"ls":packet(state,p,now)});
                }
                _ => return super::public_rules::fail("Không có thao tác Linh Sủng này."),
            }
            p.save[SAVE]["ds"][index] = e;
        }
    }
    json!({"ok":true,"ls":packet(state,p,now),"moi":fresh})
}

pub(super) fn handle(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if !cmd.starts_with("linhsung.") {
        return None;
    }
    if cmd == "linhsung.xem" {
        return Some(json!({"ok":true,"ls":packet(state,p,now)}));
    }
    Some(super::commit_gameplay(state, p, cmd, payload, |p| {
        mutate(state, p, cmd, payload, now)
    }))
}

pub(super) async fn tick(state: &Arc<AppState>, room: &mut MapRoom, now: i64) {
    let ids: Vec<_> = room.players.keys().cloned().collect();
    let mut attacks = Vec::new();
    let mut display = Vec::new();
    for id in ids {
        let p = &room.players[&id];
        let pet_id = p.save[SAVE]["ra"].as_str().unwrap_or("");
        let Some(pet) = p.save[SAVE]["ds"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|e| e["id"] == pet_id)
        else {
            continue;
        };
        let Some(def) = definition(state, pet["k"].as_str().unwrap_or("")) else {
            continue;
        };
        if p.downed
            || pet["gucDen"].as_i64().unwrap_or(0) > now
            || state
                .find_map_def(&p.map_id)
                .is_some_and(|m| m["scope"] == "match")
        {
            continue;
        }
        display.push(json!([id, def["ky"]]));
        if p.save[SAVE]["che"] == "theo" || now < p.skill_ready_at.get("_pet").copied().unwrap_or(0)
        {
            continue;
        }
        let target = room
            .enemies
            .values()
            .filter(|e| {
                !e.dead && e.atk > 0.0 && e.speed > 0.0 && (e.x - p.x).hypot(e.y - p.y) <= 220.0
            })
            .filter(|e| {
                e.aggro_target.as_deref() == Some(id.as_str())
                    || (p.save[SAVE]["che"] != "ho" && now - p.last_combat_ms < 10_000)
            })
            .min_by(|a, b| {
                (a.x - p.x)
                    .hypot(a.y - p.y)
                    .total_cmp(&(b.x - p.x).hypot(b.y - p.y))
            });
        if let Some(target) = target {
            let skill = rules(state)["CHIEU"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|s| {
                    s["dong"] == def["dong"]
                        && s["cap"].as_u64().unwrap_or(1) <= def["cap"].as_u64().unwrap_or(1)
                });
            let power = (p.atk * 0.3 + pet["cap"].as_f64().unwrap_or(1.0) * 2.0)
                * (1.0 + pet["ph"].as_f64().unwrap_or(0.0) * 0.1);
            attacks.push((
                id.clone(),
                target.id.clone(),
                power,
                skill.map(|s| s["so"].clone()).unwrap_or(json!(0)),
                target.x,
                target.y,
            ));
        }
    }
    if now % 1000 < 100 {
        broadcast_room(room, &json!({"op":"linhsung","act":"ds","l":display}));
    }
    for (id, target, power, skill, tx, ty) in attacks {
        if let Some(p) = room.players.get_mut(&id) {
            p.skill_ready_at.insert("_pet".into(), now + 2500);
        }
        let p = &room.players[&id];
        broadcast_room(
            room,
            &json!({"op":"linhsung","act":"cast","o":id,"s":skill,"x":p.x,"y":p.y,"tx":tx,"ty":ty,"d":p.dir,"a":(ty-p.y).atan2(tx-p.x)}),
        );
        crate::systems::combat::apply_damage_to_enemy(state, room, &id, &target, power, None).await;
    }
}

pub(super) fn on_hurt(p: &mut OnlinePlayer, amount: f64, now: i64) {
    let id = p.save[SAVE]["ra"].as_str().unwrap_or("").to_string();
    if id.is_empty() {
        return;
    }
    let hp = p.save[SAVE]["hpRa"].as_f64().unwrap_or(100.0) - amount / p.hp_max.max(1.0) * 30.0;
    p.save[SAVE]["hpRa"] = json!(hp.max(0.0));
    if hp <= 0.0 {
        if let Some(pet) = p.save[SAVE]["ds"]
            .as_array_mut()
            .and_then(|ds| ds.iter_mut().find(|e| e["id"] == id))
        {
            pet["gucDen"] = json!(now + 300_000);
        }
        p.save[SAVE]["ra"] = json!("");
    }
}
