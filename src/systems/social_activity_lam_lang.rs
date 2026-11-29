//! Public Lãm Làng oaths and a projection of the existing local trial.
//! The trial keeps its published local sequential stages; this adapter does
//! not advertise the public server's invitation, guild buff or boss scheduler.
use super::{current, SAVE};
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{send_to_player, CombatDraft};
use serde_json::{json, Value};

const LOCAL_RULES: &str = "Thử luyện cục bộ: mở cả ngày cho 3–15 đồng môn đủ điều kiện cùng khu; mỗi người một lượt/ngày, 15 phút, ba mạng. Cứu ba lồng, phá hai trụ, rồi hạ Tà Soái theo ba chặng. Liệt Kiếm tăng 15% sát thương; Hồi Xuân hồi 3% máu mỗi 3 giây; Hộ Mệnh giảm một nửa Tông Mệnh mất khi gục. Mỗi lần gục mất 5 Tông Mệnh; hết Tông Mệnh cả đội thua. Cứu lồng +4, xong tuyến lồng +20, phá trụ +5 Tông Mệnh (tối đa 100). Rời sớm không nhận quà. Thử luyện này không phát buff tông hoặc Cống Hiến.";

fn rules(state: &AppState) -> &Value {
    &state.world_data["LamLang"]
}

pub(super) fn oath<'a>(state: &'a AppState, session: &'a Value) -> &'a str {
    session["oath"]
        .as_str()
        .filter(|id| matches!(*id, "kiem" | "xuan" | "menh"))
        .unwrap_or_else(|| rules(state)["THE_MAC_DINH"].as_str().unwrap_or("kiem"))
}

fn live_here(p: &OnlinePlayer, now: i64) -> bool {
    let session = &p.save[SAVE];
    session["kind"] == "lamlang"
        && session["active"] == true
        && session["done"] != true
        && now < session["end"].as_i64().unwrap_or(0)
        && session["map"] == p.map_id
        && session["khu"].as_u64() == Some(p.khu as u64)
}

pub(super) fn choose_oath(
    state: &AppState,
    p: &mut OnlinePlayer,
    payload: &Value,
    now: i64,
) -> Value {
    let id = payload["id"].as_str().unwrap_or("");
    if !matches!(id, "kiem" | "xuan" | "menh") {
        return super::fail("Không có Thệ Nguyện ấy.");
    }
    if !live_here(p, now)
        || p.downed
        || !p.hp.is_finite()
        || p.hp <= 0.0
        || p.save[SAVE]["stage"].as_u64().unwrap_or(3) >= 3
    {
        return super::fail("Thệ đã chốt hoặc đạo hữu chưa ở trong lượt đang chạy.");
    }
    // Re-selecting a vow cannot shorten its durable pulse timer.
    if oath(state, &p.save[SAVE]) != id {
        p.save[SAVE]["oath"] = json!(id);
        p.save[SAVE]["lamLangHealAt"] = json!(now + 3000);
    }
    json!({"ok":true,"activity":current(state,p,now)})
}

pub(super) fn outgoing_damage(state: &AppState, p: &OnlinePlayer, damage: f64) -> f64 {
    if p.save[SAVE]["kind"] == "lamlang" && oath(state, &p.save[SAVE]) == "kiem" {
        let bonus = rules(state)["THE"]["kiem"]["satThuong"]
            .as_f64()
            .filter(|n| n.is_finite())
            .unwrap_or(0.15)
            .clamp(0.0, 1.0);
        (damage * (1.0 + bonus)).min(f64::MAX)
    } else {
        damage
    }
}

fn change_fate(session: &mut Value, amount: f64) {
    let old = session["menh"].as_f64().unwrap_or(100.0);
    session["menh"] = json!((old + amount).clamp(0.0, 100.0));
}

pub(super) fn rescued(state: &AppState, session: &mut Value, id: &str) {
    if session["kind"] != "lamlang" || !id.starts_with("ll_lao_") {
        return;
    }
    if !session["lamLangRescued"].is_object() {
        session["lamLangRescued"] = json!({});
    }
    if session["lamLangRescued"][id] == true {
        return;
    }
    session["lamLangRescued"][id] = json!(true);
    change_fate(
        session,
        rules(state)["MENH"]["CUU_PHAM_DAN"].as_f64().unwrap_or(4.0),
    );
}

pub(super) fn completed_stage(state: &AppState, session: &mut Value, stage: u64) {
    if session["kind"] == "lamlang" && stage == 1 {
        change_fate(
            session,
            rules(state)["MENH"]["XONG_CONG_DONG"]
                .as_f64()
                .unwrap_or(20.0),
        );
    }
}

pub(super) fn enemy_defeated(state: &AppState, session: &mut Value, id: &str, kind: &str) {
    if session["kind"] != "lamlang" || session["stage"] != 2 || kind != "tm_tru" {
        return;
    }
    if !session["lamLangPillars"].is_object() {
        session["lamLangPillars"] = json!({});
    }
    if session["lamLangPillars"][id] == true {
        return;
    }
    session["lamLangPillars"][id] = json!(true);
    change_fate(
        session,
        rules(state)["MENH"]["PHA_TRU"].as_f64().unwrap_or(5.0),
    );
}

/// Death receipts, shared fate, pulse timers and HP publish in one combat
/// transaction. Failed storage exposes neither healing nor a new fate value.
pub(super) fn tick(state: &AppState, room: &mut MapRoom, session: &Value, now: i64) -> bool {
    if session["kind"] != "lamlang"
        || session["done"] == true
        || now >= session["end"].as_i64().unwrap_or(0)
    {
        return true;
    }
    let mut session = session.clone();
    let previous = session["revision"].as_u64().unwrap_or(0);
    let mut draft = CombatDraft::new(room);
    let mut changed = false;
    for p in draft.room.players.values_mut() {
        if p.save[SAVE]["id"] != session["id"] || !live_here(p, now) {
            continue;
        }
        if p.downed && session["lamLangDowns"][&p.id].as_i64() != Some(p.downed_until_ms) {
            if !session["lamLangDowns"].is_object() {
                session["lamLangDowns"] = json!({});
            }
            session["lamLangDowns"][&p.id] = json!(p.downed_until_ms);
            let multiplier = if oath(state, &p.save[SAVE]) == "menh" {
                rules(state)["THE"]["menh"]["gucNhan"]
                    .as_f64()
                    .unwrap_or(0.5)
                    .clamp(0.0, 1.0)
            } else {
                1.0
            };
            change_fate(
                &mut session,
                rules(state)["MENH"]["GUC"].as_f64().unwrap_or(-5.0) * multiplier,
            );
            changed = true;
        }
        if p.downed
            || !p.hp.is_finite()
            || p.hp <= 0.0
            || p.hp >= p.hp_max
            || oath(state, &p.save[SAVE]) != "xuan"
        {
            continue;
        }
        let ready = p.save[SAVE]["lamLangHealAt"]
            .as_i64()
            .unwrap_or_else(|| session["start"].as_i64().unwrap_or(now) + 3000);
        if now < ready {
            continue;
        }
        let amount = rules(state)["THE"]["xuan"]["hoiMau"]
            .as_f64()
            .unwrap_or(0.03)
            .clamp(0.0, 1.0);
        p.hp = (p.hp + p.hp_max * amount).min(p.hp_max);
        // A restart or delayed room tick grants one pulse, never catch-up HP.
        p.save[SAVE]["lamLangHealAt"] = json!(now + 3000);
        send_to_player(
            p,
            &json!({"op":"you","hp":p.hp,"mp":p.mp,"sp":p.sp,"bp":p.bp}),
        );
        changed = true;
    }
    if !changed {
        return true;
    }
    if session["menh"].as_f64().unwrap_or(0.0) <= 0.0 {
        session["done"] = json!(true);
        session["won"] = json!(false);
    }
    session["revision"] = json!(previous.saturating_add(1));
    draft.room.social_runtime.insert(
        "__combat_activity_revision_guard".into(),
        json!({"id":session["id"],"revision":previous}),
    );
    if !super::commit_shared(state, &mut draft.room, &session) {
        return false;
    }
    draft.publish(state, room, "lamlang.oaths")
}

pub(super) fn preview(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let has_sect = super::sect_id(state, p).is_some();
    let session = &p.save[SAVE];
    let own = session["kind"] == "lamlang"
        && session["active"] == true
        && now < session["end"].as_i64().unwrap_or(0);
    let used = super::usage(p, "lamlang", now) > 0;
    json!({"local":true,"serverNow":now,"rules":LOCAL_RULES,
        "coTong":has_sect,"duQuyen":has_sect,
        "duCanhGioi":crate::systems::inventory::realm_at_least(p.save["realm"].as_str().unwrap_or(""),"luyen_khi_7"),
        "daMoHomNay":used,"daDuHomNay":used,"buffDen":0,
        "run":if own {json!({"id":session["id"],"laThanhVien":true,"conNhan":false,
            "soNguoi":session["members"].as_array().map(Vec::len).unwrap_or(1)})} else {Value::Null}})
}

pub(super) fn packet(state: &AppState, p: &OnlinePlayer, now: i64) -> Value {
    let session = &p.save[SAVE];
    let stage = session["stage"].as_u64().unwrap_or(1);
    let ended = session["done"] == true || session["rewarded"] == true;
    let cages: Vec<_> = rules(state)["LAO"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let id = row["id"].as_str().unwrap_or("");
            json!({"id":id,"tt":if session["lamLangRescued"][id]==true||stage>1{"cuu"}else{"giam"}})
        })
        .collect();
    let pillars: Vec<_> = (0..2)
        .map(|index| {
            let broken = stage > 2
                || (stage == 2
                    && session["mobs"]
                        .as_array()
                        .and_then(|rows| rows.get(index))
                        .is_some_and(|m| m["dead"] == true));
            json!({"id":format!("ll_tru_{}",index+1),"vo":broken})
        })
        .collect();
    let boss = if stage == 3 {
        session["mobs"]
            .as_array()
            .and_then(|mobs| mobs.first())
            .map(|mob| json!({"hp":mob["hp"],"hpMax":mob["max"],"dead":mob["dead"]}))
            .unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    json!({"op":"lamlang","k":"state","local":true,"serverNow":now,
        "trongBiCanh":session["active"]==true&&session["map"]==p.map_id&&session["khu"].as_u64()==Some(p.khu as u64),
        "runId":session["id"],"gd":if ended{"xong"}else if stage>=3{"quyet_chien"}else{"song_tuyen"},
        "ketQua":if session["won"]==true{"thang"}else{"thua"},"menh":session["menh"],
        "moLuc":session["start"],"bossLuc":session["end"],"hetLuc":session["end"],"dongLuc":session["end"],
        "lao":cages,"tru":pillars,"tuyen1":stage>1,"tuyen2":stage>2,"boss":boss,
        "the":oath(state,session),"giap":0,"khang":0,"bongTan":0})
}

#[cfg(test)]
#[path = "social_activity_lam_lang_tests.rs"]
mod tests;
