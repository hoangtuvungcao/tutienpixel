//! Public pool/pity/refund sequence with published local weights and late-tier threshold.
use super::*;
use rand::Rng;

fn owned(p: &OnlinePlayer, id: &str) -> bool {
    bag_item_count(&p.save, id) > 0
        || p.save["equipment"]
            .as_object()
            .is_some_and(|slots| slots.values().any(|v| v.as_str() == Some(id)))
}

fn choose<'a>(rows: &[&'a Value], rules: &Value, weighted: bool) -> Option<&'a Value> {
    let weight = |row: &Value| {
        if weighted {
            let tier = row["bac"].as_str().unwrap_or("");
            let same = rows.iter().filter(|r| r["bac"] == tier).count().max(1);
            rules["TY_LE_BAC"][tier].as_f64().unwrap_or(0.0).max(0.0) / same as f64
        } else {
            1.0
        }
    };
    let total: f64 = rows.iter().map(|row| weight(row)).sum();
    if !total.is_finite() || total <= 0.0 {
        return None;
    }
    let mut draw = rand::thread_rng().gen_range(0.0..total);
    for row in rows {
        draw -= weight(row);
        if draw < 0.0 {
            return Some(row);
        }
    }
    rows.last().copied()
}

pub(super) fn roll(state: &AppState, p: &mut OnlinePlayer) -> Value {
    let rules = &state.game_data["ThanBinh"];
    if p.downed
        || !realm_at_least(
            p.save["realm"].as_str().unwrap_or(""),
            rules["CANH_GIOI"].as_str().unwrap_or("truc_co_1"),
        )
    {
        return json!({"ok":false,"why":"Cần Trúc Cơ Sơ Kỳ và không trọng thương."});
    }
    let price = rules["GIA"].as_i64().unwrap_or(10000).max(1);
    if stones_of(&p.save) < price {
        return json!({"ok":false,"why":"Không đủ Linh Thạch."});
    }
    let pool: Vec<&Value> = rules["BANG"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| {
            r["an"] == true
                || r["id"]
                    .as_str()
                    .is_some_and(|id| state.game_data["ITEMS"][id]["slot"] == "vu_khi")
        })
        .collect();
    let rare: Vec<_> = pool.iter().copied().filter(|r| r["bac"] == "hau").collect();
    let normal: Vec<_> = pool.iter().copied().filter(|r| r["bac"] != "hau").collect();
    let flag = rules["CO"].as_str().unwrap_or("than_binh");
    let ledger = &p.save["flags"][flag];
    let count = ledger["n"].as_u64().unwrap_or(0);
    let pity = ledger["bd"].as_u64().unwrap_or(0);
    let late = ledger["hk"].as_u64().unwrap_or(0).saturating_add(1);
    let first = rules["HAU_KY"]["TU"].as_u64().unwrap_or(100).max(1);
    let last = rules["HAU_KY"]["DEN"].as_u64().unwrap_or(150).max(first);
    let high = !rare.is_empty()
        && late >= first
        && (late >= last || rand::thread_rng().gen_range(0..=last - late) == 0);
    let guaranteed = !high && pity >= rules["BAO_DAM"].as_u64().unwrap_or(50).saturating_sub(1);
    let candidates = if high {
        rare.clone()
    } else if guaranteed {
        normal
            .iter()
            .copied()
            .filter(|r| r["bac"] == "trung")
            .collect()
    } else {
        normal.clone()
    };
    let missing: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|r| !owned(p, r["id"].as_str().unwrap_or("")))
        .collect();
    let candidates = if (high || guaranteed) && !missing.is_empty() {
        &missing
    } else {
        &candidates
    };
    let Some(row) = choose(candidates, rules, !high) else {
        return json!({"ok":false,"why":"Bảng Thần Binh không hợp lệ."});
    };
    let mut id = row["id"].as_str().unwrap_or("").to_string();
    if row["an"] == true {
        let choices: Vec<&str> = rules["BI_AN"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|id| state.game_data["ITEMS"][*id]["slot"] == "vu_khi")
            .collect();
        let missing: Vec<&str> = choices.iter().copied().filter(|id| !owned(p, id)).collect();
        let choices = if missing.is_empty() {
            &choices
        } else {
            &missing
        };
        if choices.is_empty() {
            return json!({"ok":false,"why":"Bàn Bí Ẩn chưa có vật phẩm."});
        }
        id = choices[rand::thread_rng().gen_range(0..choices.len())].into();
    }
    let duplicate = !high && owned(p, &id);
    if !duplicate && !crate::systems::social_activities::can_add_item(state, &p.save, &id, 1) {
        return json!({"ok":false,"why":"Túi đã đầy."});
    }
    let refund = if duplicate {
        rules[if row["an"] == true { "HOAN_AN" } else { "HOAN" }]
            .as_i64()
            .unwrap_or(3000)
            .max(0)
            .min(price)
    } else {
        0
    };
    add_stones(&mut p.save, -price + refund);
    if !duplicate {
        add_bag_item(&mut p.save, &id, 1);
        if !high {
            if !p.save["bound"].is_object() {
                p.save["bound"] = json!({});
            }
            let n = p.save["bound"][&id].as_u64().unwrap_or(0);
            p.save["bound"][&id] = json!(n + 1);
        }
    }
    if !p.save["flags"].is_object() {
        p.save["flags"] = json!({});
    }
    let pity = if ["trung", "hau"].contains(&row["bac"].as_str().unwrap_or("")) {
        0
    } else {
        pity.saturating_add(1)
    };
    p.save["flags"][flag] =
        json!({"n":count.saturating_add(1),"bd":pity,"hk":if high {0} else {late}});
    json!({"ok":true,"id":id,"o":row["id"],"an":row["an"]==true,"bac":row["bac"],"dup":duplicate,
        "refund":refund,"baoDam":guaranteed,"khoa":!high,"bd":pity,"n":count.saturating_add(1),
        "spent":price,"stones":stones_of(&p.save),"be":pool.iter().map(|r|r["id"].clone()).collect::<Vec<_>>()})
}
