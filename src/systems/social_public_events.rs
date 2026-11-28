//! Local public event discovery, seasonal rewards and configured surveys.
use crate::state::{AppState, MapRoom, OnlinePlayer};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

const BOOK: &str = "svSurveys";
const MAX_SUBMISSIONS: usize = 64;
const MAX_ANSWERS_BYTES: usize = 32_768;

#[path = "social_tan_nien.rs"]
mod tan_nien;

pub(super) fn mark_presence(state: &AppState, player: &mut OnlinePlayer, now: i64) -> bool {
    tan_nien::mark_presence(state, player, now)
}

/// The dispatcher acquires the shared ledger lock before the room lock. Effects
/// go to observers after durable acknowledgement; the caller draws its own FX.
pub(super) fn handle_room(
    state: &AppState,
    room: &mut MapRoom,
    id: &str,
    command: &str,
    payload: &Value,
    now: i64,
) -> Option<Value> {
    if !matches!(command, "tanNien.xem" | "tanNien.phong") {
        return None;
    }
    let player = room.players.get_mut(id)?;
    let (reply, launched) = tan_nien::handle(state, player, command, payload, now);
    if launched {
        let fx = json!({"op":"fx","k":"phao_hoa","id":id,"x":player.x,"y":player.y,"m":reply["m"]});
        for player in room.players.values().filter(|p| p.id != id) {
            crate::systems::combat::send_to_player(player, &fx);
        }
    }
    Some(reply)
}

fn cumulative_board(state: &AppState, player: &OnlinePlayer, black_market: bool) -> Value {
    let score = |save: &Value| {
        if black_market {
            save["hacThi"]["duaTop"].as_u64().unwrap_or(0)
        } else {
            save["flags"]["vanTieuTuNhanLt"].as_u64().unwrap_or(0)
        }
    };
    let mut rows: Vec<_> = state
        .accounts
        .iter()
        .filter_map(|account| {
            let amount = score(&account.save);
            (account.has_char && amount > 0).then(|| {
                (
                    account.user_id.clone(),
                    account.appearance["name"]
                        .as_str()
                        .unwrap_or(&account.username)
                        .to_owned(),
                    amount,
                )
            })
        })
        .collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    let position = rows
        .iter()
        .position(|row| row.0 == player.id)
        .map(|n| n + 1);
    rows.truncate(if black_market { 30 } else { 20 });
    json!({"local":true,"scope":"lifetime","trangThai":"mo","batDau":0,"ketThuc":0,
        "ten":if black_market {"Bảng Hắc Thị"} else {"Bảng Vận Tiêu"},
        "moc":"Tích lũy trên máy chủ",
        "luat":if black_market {"Điểm Hắc Thị từ hàng bán và cống cho Quỷ Nha. Xếp theo tổng điểm, bằng điểm xếp theo mã nhân vật. Phần thưởng bán hàng được nhận ngay tại quầy."}
            else {"Cộng Linh Thạch giao xe tự nhận thành công; xe cướp không tính. Xếp theo tổng tiền, bằng điểm xếp theo mã nhân vật. Phần thưởng nhận ngay khi giao xe."},
        "qua":[],"daChot":false,"hang":position,"so":score(&player.save),
        "ds":rows.iter().map(|(id,name,amount)|json!({"ten":name,"so":amount,"la":id==&player.id})).collect::<Vec<_>>()})
}

fn discovery(state: &AppState, player: &OnlinePlayer, now: i64) -> Value {
    json!({"ok":true,"local":true,"hacThi":cumulative_board(state,player,true),
        "vanTieu":cumulative_board(state,player,false),"tanNien":tan_nien::preview(state,player,now)})
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Surveys {
    #[serde(default)]
    forms: Vec<Form>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Form {
    id: String,
    tieu_de: String,
    #[serde(default)]
    mo_ta: String,
    #[serde(default)]
    bat_dau: i64,
    #[serde(default)]
    den: i64,
    cau: Vec<Question>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Question {
    id: String,
    hoi: String,
    loai: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    chon: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    toi_da: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    khac: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    khac_toi_da: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tu: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    den: Option<i64>,
}

fn text_valid(text: &str, maximum: usize) -> bool {
    text.encode_utf16().count() <= maximum
        && !text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
}

fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        && !matches!(
            id,
            "__proto__"
                | "prototype"
                | "constructor"
                | "toString"
                | "valueOf"
                | "hasOwnProperty"
                | "isPrototypeOf"
                | "propertyIsEnumerable"
                | "toLocaleString"
                | "__defineGetter__"
                | "__defineSetter__"
                | "__lookupGetter__"
                | "__lookupSetter__"
        )
}

fn configured(state: &AppState) -> Option<Surveys> {
    let rules: Surveys = serde_json::from_value(
        state
            .runtime_document("surveys")
            .unwrap_or_else(|| json!({"forms":[]})),
    )
    .ok()?;
    if rules.forms.len() > 16 {
        return None;
    }
    let mut ids = BTreeSet::new();
    for form in &rules.forms {
        if !safe_id(&form.id)
            || !ids.insert(&form.id)
            || form.tieu_de.trim().is_empty()
            || !text_valid(&form.tieu_de, 120)
            || !text_valid(&form.mo_ta, 2_000)
            || form.bat_dau < 0
            || form.den < 0
            || (form.den != 0 && form.den <= form.bat_dau)
            || form.cau.is_empty()
            || form.cau.len() > 40
            || serde_json::to_vec(form).ok()?.len() > 32_768
        {
            return None;
        }
        let mut questions = BTreeSet::new();
        for question in &form.cau {
            if !safe_id(&question.id)
                || !questions.insert(&question.id)
                || question.hoi.trim().is_empty()
                || !text_valid(&question.hoi, 500)
            {
                return None;
            }
            let choices = !question.chon.is_empty()
                && question.chon.len() <= 32
                && question
                    .chon
                    .iter()
                    .all(|value| !value.trim().is_empty() && text_valid(value, 200));
            let valid = match question.loai.as_str() {
                "mot" => {
                    choices
                        && question.toi_da.is_none()
                        && question.tu.is_none()
                        && question.den.is_none()
                        && question
                            .khac
                            .is_none_or(|index| index < question.chon.len())
                        && question.khac_toi_da.is_none_or(|maximum| {
                            question.khac.is_some() && (1..=2_000).contains(&maximum)
                        })
                }
                "nhieu" => {
                    choices
                        && question.khac.is_none()
                        && question.khac_toi_da.is_none()
                        && question.tu.is_none()
                        && question.den.is_none()
                        && question
                            .toi_da
                            .is_none_or(|maximum| (1..=question.chon.len()).contains(&maximum))
                }
                "diem" => {
                    question.chon.is_empty()
                        && question.toi_da.is_none()
                        && question.khac.is_none()
                        && question.khac_toi_da.is_none()
                        && question.tu.zip(question.den).is_some_and(|(from, to)| {
                            (-1_000..=1_000).contains(&from)
                                && (from..=1_000).contains(&to)
                                && to - from <= 100
                        })
                }
                "chu" => {
                    question.chon.is_empty()
                        && question.khac.is_none()
                        && question.khac_toi_da.is_none()
                        && question.tu.is_none()
                        && question.den.is_none()
                        && question
                            .toi_da
                            .is_none_or(|maximum| (1..=2_000).contains(&maximum))
                }
                _ => false,
            };
            if !valid {
                return None;
            }
        }
    }
    Some(rules)
}

fn invalid(question: &str, why: &str) -> Value {
    json!({"ok":false,"code":"invalid","cau":question,"why":why})
}

fn answers(form: &Form, payload: &Value) -> Result<Map<String, Value>, Value> {
    let raw = payload["tl"]
        .as_str()
        .filter(|value| value.len() <= MAX_ANSWERS_BYTES)
        .ok_or_else(|| {
            invalid(
                "",
                "Bài khảo sát phải là văn bản JSON trong giới hạn cho phép.",
            )
        })?;
    let parsed: Value =
        serde_json::from_str(raw).map_err(|_| invalid("", "Bài khảo sát không hợp lệ."))?;
    let input = parsed
        .as_object()
        .ok_or_else(|| invalid("", "Bài khảo sát phải gồm các câu trả lời."))?;
    for key in input.keys() {
        if !form.cau.iter().any(|question| {
            key == &question.id
                || (question.loai == "mot"
                    && question.khac.is_some()
                    && key == &format!("{}.khac", question.id))
        }) {
            return Err(invalid("", "Bài khảo sát có câu trả lời ngoài phiếu."));
        }
    }
    let mut output = Map::new();
    for question in &form.cau {
        let value = input.get(&question.id).unwrap_or(&Value::Null);
        let error = || invalid(&question.id, "Câu trả lời chưa đủ hoặc không hợp lệ.");
        match question.loai.as_str() {
            "mot" => {
                let index = value
                    .as_u64()
                    .filter(|n| *n < question.chon.len() as u64)
                    .ok_or_else(error)?;
                output.insert(question.id.clone(), json!(index));
                let other = format!("{}.khac", question.id);
                if let Some(text) = input.get(&other) {
                    if question.khac != Some(index as usize) {
                        return Err(error());
                    }
                    let text = text.as_str().ok_or_else(error)?.trim();
                    if !text_valid(text, question.khac_toi_da.unwrap_or(60)) {
                        return Err(error());
                    }
                    if !text.is_empty() {
                        output.insert(other, json!(text));
                    }
                }
            }
            "nhieu" => {
                let selected = value
                    .as_array()
                    .filter(|values| {
                        !values.is_empty()
                            && values.len() <= question.toi_da.unwrap_or(question.chon.len())
                    })
                    .ok_or_else(error)?;
                let mut unique = BTreeSet::new();
                for value in selected {
                    let index = value
                        .as_u64()
                        .filter(|n| *n < question.chon.len() as u64)
                        .ok_or_else(error)?;
                    if !unique.insert(index) {
                        return Err(error());
                    }
                }
                output.insert(question.id.clone(), json!(unique));
            }
            "diem" => {
                let number = value
                    .as_i64()
                    .filter(|n| *n >= question.tu.unwrap() && *n <= question.den.unwrap())
                    .ok_or_else(error)?;
                output.insert(question.id.clone(), json!(number));
            }
            "chu" => {
                if value.is_null() && !input.contains_key(&question.id) {
                    continue;
                }
                let text = value.as_str().ok_or_else(error)?.trim();
                if !text_valid(text, question.toi_da.unwrap_or(200)) {
                    return Err(error());
                }
                if !text.is_empty() {
                    output.insert(question.id.clone(), json!(text));
                }
            }
            _ => return Err(error()),
        }
    }
    Ok(output)
}

fn submit(state: &AppState, player: &mut OnlinePlayer, payload: &Value, now: i64) -> Value {
    if player.id != player.user_id
        || player.tx.is_closed()
        || !state.accounts.contains_key(&player.user_id)
        || !state.active_sessions.contains_key(&player.user_id)
        || crate::admin::is_banned(state, &player.user_id)
    {
        return json!({"ok":false,"code":"auth","why":"Vui lòng đăng nhập để gửi khảo sát."});
    }
    super::commit_gameplay(state, player, "khaosat.gui", payload, |player| {
        let Some(id) = payload["id"].as_str().filter(|id| safe_id(id)) else {
            return invalid("", "Mã phiếu khảo sát không hợp lệ.");
        };
        if let Some(previous) = player.save[BOOK].get(id) {
            return json!({"ok":false,"daLam":true,"id":id,"tt":previous["tt"],"why":"Đạo hữu đã gửi phiếu này rồi."});
        }
        let Some(rules) = configured(state) else {
            return json!({"ok":false,"code":"configuration","why":"Phiếu khảo sát chưa được cấu hình hợp lệ."});
        };
        let Some(form) = rules.forms.iter().find(|form| form.id == id) else {
            return json!({"ok":false,"code":"not_open","why":"Không có phiếu khảo sát này trên máy chủ."});
        };
        if now < form.bat_dau || (form.den != 0 && now >= form.den) {
            return json!({"ok":false,"code":"not_open","why":"Phiếu khảo sát chưa mở hoặc đã đóng."});
        }
        let normalized = match answers(form, payload) {
            Ok(answers) => answers,
            Err(error) => return error,
        };
        if !player.save[BOOK].is_null() && !player.save[BOOK].is_object() {
            return invalid("", "Sổ khảo sát không hợp lệ.");
        }
        if player.save[BOOK]
            .as_object()
            .is_some_and(|book| book.len() >= MAX_SUBMISSIONS)
        {
            return json!({"ok":false,"code":"limit","why":"Sổ khảo sát đã đầy. Vui lòng liên hệ ban quản trị."});
        }
        if !player.save[BOOK].is_object() {
            player.save[BOOK] = json!({});
        }
        // Retain the exact question/choice snapshot so the existing admin
        // character-data view can read answers after a questionnaire changes.
        player.save[BOOK][id] = json!({"at":now,"tt":"cho","tl":normalized,"phieu":form});
        json!({"ok":true,"id":id,"daLam":true,"tt":"cho"})
    })
}

pub(super) fn survey_packets(state: &AppState, player: &OnlinePlayer, now: i64) -> Vec<Value> {
    let Some(rules) = configured(state) else {
        return Vec::new();
    };
    rules
        .forms
        .into_iter()
        .filter_map(|form| {
            let previous = player.save[BOOK].get(&form.id);
            if previous.is_none() && (now < form.bat_dau || (form.den != 0 && now >= form.den)) {
                return None;
            }
            let status = previous
                .and_then(|saved| saved["tt"].as_str())
                .filter(|status| matches!(*status, "cho" | "duyet" | "bo"))
                .unwrap_or("cho");
            Some(
                json!({"op":"sect","act":"khaosat","id":form.id,"tieuDe":form.tieu_de,
            "moTa":form.mo_ta,"den":form.den,"cau":form.cau,"daLam":previous.is_some(),
            "tt":if previous.is_some() {status} else {""}}),
            )
        })
        .collect()
}

pub(super) fn handle(
    state: &AppState,
    player: &mut OnlinePlayer,
    command: &str,
    payload: &Value,
    now: i64,
) -> Value {
    match command {
        "sukien.xem" => discovery(state, player, now),
        "tanNien.xem" | "tanNien.phong" => tan_nien::handle(state, player, command, payload, now).0,
        "khaosat.gui" => submit(state, player, payload, now),
        _ => json!({"ok":false,"why":"Lệnh sự kiện không hợp lệ."}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use std::sync::Arc;
    use tokio::sync::mpsc;

    const NOW: i64 = 1_795_838_400_000;

    fn fixture() -> (Arc<AppState>, OnlinePlayer, mpsc::UnboundedReceiver<String>) {
        let state = test_support::state();
        let mut player = test_support::player(&state);
        let (tx, rx) = mpsc::unbounded_channel();
        player.tx = tx;
        super::super::transactions::enroll(&state, &player);
        state
            .active_sessions
            .insert(player.user_id.clone(), "survey-session".into());
        state.save_runtime_document("surveys", &json!({"forms":[{
            "id":"test-form","tieuDe":"Phiếu thử","batDau":NOW-1,"den":NOW+1000,
            "cau":[{"id":"single","hoi":"Chọn một","loai":"mot","chon":["Có","Khác"],"khac":1,"khacToiDa":4},
                {"id":"multi","hoi":"Chọn nhiều","loai":"nhieu","chon":["A","B","C"],"toiDa":2},
                {"id":"rating","hoi":"Chấm điểm","loai":"diem","tu":1,"den":5},
                {"id":"text","hoi":"Góp ý","loai":"chu","toiDa":4}]
        }]})).unwrap();
        (state, player, rx)
    }

    fn payload(rid: u64, answers: Value) -> Value {
        json!({"rid":rid,"id":"test-form","tl":answers.to_string()})
    }

    fn valid() -> Value {
        json!({"single":1,"single.khac":" 😀 ","multi":[2,0],"rating":5,"text":" 😀😀 "})
    }

    #[test]
    fn public_events_surveys_validate_types_choices_other_text_and_utf16_limits() {
        let (state, mut player, _rx) = fixture();
        let before = player.save.clone();
        for answer in [
            json!({}),
            json!({"single":2,"multi":[0],"rating":1}),
            json!({"single":true,"multi":[0],"rating":1}),
            json!({"single":0,"single.khac":"x","multi":[0],"rating":1}),
            json!({"single":1,"single.khac":"😀😀😀","multi":[0],"rating":1}),
            json!({"single":0,"multi":[],"rating":1}),
            json!({"single":0,"multi":[0,0],"rating":1}),
            json!({"single":0,"multi":[0,1,2],"rating":1}),
            json!({"single":0,"multi":[3],"rating":1}),
            json!({"single":0,"multi":[0],"rating":1.5}),
            json!({"single":0,"multi":[0],"rating":6}),
            json!({"single":0,"multi":[0],"rating":1,"text":"😀😀😀"}),
            json!({"single":0,"multi":[0],"rating":1,"text":"x\u{0000}"}),
            json!({"single":0,"multi":[0],"rating":1,"__proto__":{}}),
        ] {
            assert_eq!(
                submit(&state, &mut player, &payload(1, answer.clone()), NOW)["ok"],
                false,
                "{answer}"
            );
            assert_eq!(player.save, before);
        }
        for tl in [
            json!({}),
            json!("[1]"),
            json!("{"),
            json!(" ".repeat(MAX_ANSWERS_BYTES + 1)),
        ] {
            assert_eq!(
                submit(
                    &state,
                    &mut player,
                    &json!({"rid":1,"id":"test-form","tl":tl}),
                    NOW
                )["code"],
                "invalid"
            );
        }
        assert_eq!(
            submit(&state, &mut player, &payload(1, valid()), NOW)["ok"],
            true
        );
        assert_eq!(
            player.save[BOOK]["test-form"]["tl"],
            json!({"single":1,"single.khac":"😀","multi":[0,2],"rating":5,"text":"😀😀"})
        );
        assert_eq!(player.save["bag"], before["bag"]);
        assert_eq!(player.save["stones"], before["stones"]);
    }

    #[test]
    fn public_events_surveys_require_auth_configured_forms_and_open_times() {
        let (state, mut player, _rx) = fixture();
        state.active_sessions.remove(&player.user_id);
        assert_eq!(
            submit(&state, &mut player, &payload(1, valid()), NOW)["code"],
            "auth"
        );
        state
            .active_sessions
            .insert(player.user_id.clone(), "survey-session".into());
        assert_eq!(
            submit(&state, &mut player, &payload(1, valid()), NOW - 2)["code"],
            "not_open"
        );
        assert_eq!(
            submit(&state, &mut player, &payload(1, valid()), NOW + 1000)["code"],
            "not_open"
        );
        assert_eq!(
            submit(
                &state,
                &mut player,
                &json!({"rid":1,"id":"other","tl":"{}"}),
                NOW
            )["code"],
            "not_open"
        );
        assert_eq!(
            submit(
                &state,
                &mut player,
                &json!({"rid":1,"id":"__proto__","tl":"{}"}),
                NOW
            )["code"],
            "invalid"
        );
        state
            .save_runtime_document("surveys", &json!({"forms":[]}))
            .unwrap();
        assert!(survey_packets(&state, &player, NOW).is_empty());
        assert_eq!(
            submit(&state, &mut player, &payload(1, valid()), NOW)["code"],
            "not_open"
        );
    }

    #[test]
    fn public_events_surveys_reject_malformed_configuration_without_publishing_forms() {
        let (state, mut player, _rx) = fixture();
        let good = state.runtime_document("surveys").unwrap();
        let mut bad = Vec::new();
        for id in ["__proto__", "constructor", "a.khac"] {
            let mut document = good.clone();
            document["forms"][0]["cau"][0]["id"] = json!(id);
            bad.push(document);
        }
        let mut duplicate = good.clone();
        duplicate["forms"][0]["cau"][1]["id"] = json!("single");
        bad.push(duplicate);
        let mut reward = good.clone();
        reward["forms"][0]["rewards"] = json!([{"id":"linh_thach","n":9999}]);
        bad.push(reward);
        let mut scale = good.clone();
        scale["forms"][0]["cau"][2]["den"] = json!(1001);
        bad.push(scale);
        let mut choice = good.clone();
        choice["forms"][0]["cau"][0]["khac"] = json!(8);
        bad.push(choice);
        for document in bad {
            state.save_runtime_document("surveys", &document).unwrap();
            assert!(survey_packets(&state, &player, NOW).is_empty());
            assert_eq!(
                submit(&state, &mut player, &payload(1, valid()), NOW)["code"],
                "configuration"
            );
        }
    }

    #[test]
    fn public_events_surveys_persist_before_ack_rollback_retry_and_survive_restart() {
        let (state, mut player, _rx) = fixture();
        let before = player.save.clone();
        let mut intent = payload(1, valid());
        intent["reward"] = json!({"stones":99999});
        intent["reporterId"] = json!("spoof");
        test_support::fail_writes(&state, true);
        let failed = submit(&state, &mut player, &intent, NOW);
        assert_eq!(failed["ok"], false);
        assert_eq!(failed["applied"], false);
        assert_eq!(player.save, before);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save.get(BOOK),
            None
        );
        test_support::fail_writes(&state, false);
        let accepted = submit(&state, &mut player, &intent, NOW);
        assert_eq!(accepted["ok"], true);
        assert_eq!(player.save["bag"], before["bag"]);
        assert_eq!(player.save["stones"], before["stones"]);
        assert_eq!(
            test_support::saved_accounts(&state)[0].save[BOOK],
            player.save[BOOK]
        );
        assert_eq!(
            player.save[BOOK]["test-form"]["phieu"]["cau"][0]["chon"][1],
            "Khác"
        );
        let restarted = test_support::restart(&state);
        player.save = restarted
            .accounts
            .get(&player.user_id)
            .unwrap()
            .save
            .clone();
        restarted
            .active_sessions
            .insert(player.user_id.clone(), "survey-session".into());
        restarted
            .save_runtime_document("surveys", &json!({"forms":[]}))
            .unwrap();
        assert_eq!(
            submit(&restarted, &mut player, &intent, NOW + 2000),
            accepted
        );
        let duplicate = submit(&restarted, &mut player, &payload(2, valid()), NOW + 2000);
        assert_eq!(duplicate["ok"], false);
        assert_eq!(duplicate["daLam"], true);
        assert_eq!(duplicate["tt"], "cho");
        restarted
            .active_sessions
            .insert(player.user_id.clone(), "reconnected".into());
        assert_eq!(
            submit(&restarted, &mut player, &payload(1, valid()), NOW + 2000)["daLam"],
            true
        );
    }

    #[test]
    fn public_events_surveys_push_public_contract_and_enforce_submission_bound() {
        let (state, mut player, _rx) = fixture();
        assert!(survey_packets(&state, &player, NOW - 2).is_empty());
        assert!(survey_packets(&state, &player, NOW + 1000).is_empty());
        let packets = survey_packets(&state, &player, NOW);
        assert_eq!(packets.len(), 1);
        assert_eq!(packets[0]["op"], "sect");
        assert_eq!(packets[0]["act"], "khaosat");
        assert_eq!(packets[0]["daLam"], false);
        assert!(packets[0].get("tl").is_none());
        player.save[BOOK] = json!({});
        for n in 0..MAX_SUBMISSIONS {
            player.save[BOOK][format!("previous-{n}")] = json!({"tt":"cho"});
        }
        assert_eq!(
            submit(&state, &mut player, &payload(1, valid()), NOW)["code"],
            "limit"
        );
        player.save[BOOK] = json!({});
        assert_eq!(
            submit(&state, &mut player, &payload(1, valid()), NOW)["ok"],
            true
        );
        let packet = &survey_packets(&state, &player, NOW + 2000)[0];
        assert_eq!(packet["daLam"], true);
        assert_eq!(packet["tt"], "cho");
        assert!(packet.get("tl").is_none());
    }

    #[test]
    fn public_events_discovery_uses_actual_scores_and_reports_future_season_without_grants() {
        let (state, mut player, _rx) = fixture();
        let before = player.save.clone();
        let board = handle(&state, &mut player, "sukien.xem", &json!({}), NOW);
        assert_eq!(board["hacThi"]["ds"], json!([]));
        assert_eq!(board["vanTieu"]["ds"], json!([]));
        assert_eq!(board["hacThi"]["scope"], "lifetime");
        let new_year = handle(&state, &mut player, "tanNien.xem", &json!({"rid":1}), NOW);
        assert_eq!(new_year["ok"], true);
        assert_eq!(new_year["bd"], 1_798_693_200_000_i64);
        assert_eq!(new_year["gt"], 1_798_736_400_000_i64);
        assert_eq!(new_year["kt"], 1_798_822_800_000_i64);
        assert_eq!(player.save, before);
        player.save["hacThi"] = json!({"duaTop":42});
        player.save["flags"]["vanTieuTuNhanLt"] = json!(500);
        super::super::transactions::enroll(&state, &player);
        state.accounts.get_mut(&player.id).unwrap().has_char = true;
        let board = discovery(&state, &player, NOW);
        assert_eq!(board["hacThi"]["ds"][0]["so"], 42);
        assert_eq!(board["hacThi"]["ds"][0]["la"], true);
        assert_eq!(board["vanTieu"]["so"], 500);
    }
}
