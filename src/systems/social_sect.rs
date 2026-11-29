use crate::state::{get_realm_stats, AppState, MapRoom, OnlinePlayer, SectRecord};
use crate::systems::combat::{
    add_bag_item, add_stones, bag_item_count, push_player_state, remove_bag_item, send_to_player,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

fn fail(why: &str) -> Value {
    json!({"ok":false,"why":why})
}
fn rules(state: &AppState) -> &Value {
    &state.world_data["Sect"]
}
fn member_id(m: &Value) -> &str {
    m.get("id").and_then(Value::as_str).unwrap_or("")
}
fn member_sect(state: &AppState, id: &str) -> Option<String> {
    state
        .sects
        .iter()
        .find(|s| s.chu_id == id || s.thanh_vien.iter().any(|m| member_id(m) == id))
        .map(|s| s.id.clone())
}
fn role<'a>(s: &'a SectRecord, id: &str) -> &'a str {
    if s.chu_id == id {
        return "tong_chu";
    }
    match s
        .thanh_vien
        .iter()
        .find(|m| member_id(m) == id)
        .and_then(|m| m.get("chuc"))
        .and_then(Value::as_str)
    {
        Some("truong_lao" | "Trưởng Lão" | "Hộ Pháp") => "truong_lao",
        Some(_) => "truyen_nhan",
        None => "",
    }
}
fn rank(s: &SectRecord, id: &str) -> u8 {
    match role(s, id) {
        "tong_chu" => 3,
        "truong_lao" => 2,
        "truyen_nhan" => 1,
        _ => 0,
    }
}
fn meta(s: &mut SectRecord) -> &mut Value {
    if !s.co.is_object() {
        s.co = json!({});
    }
    &mut s.co
}
fn capacity(state: &AppState, s: &SectRecord) -> usize {
    rules(state)["CAP"][s.cap.clamp(1, 3) as usize]["tranThanhVien"]
        .as_u64()
        .unwrap_or(15) as usize
}
fn stamp(state: &AppState, s: &SectRecord) -> String {
    s.co.get("bieuTuong")
        .and_then(Value::as_str)
        .map(String::from)
        .unwrap_or_else(|| {
            rules(state)["BIEU_TUONG"][0]
                .as_str()
                .unwrap_or("thai_cuc")
                .into()
        })
}
fn phe_list(state: &AppState) -> Vec<Value> {
    ["chinh_dao", "ma_dao"]
        .iter()
        .map(|id| {
            let mut v = rules(state)["PHE"][id].clone();
            v["buff"] = json!([]);
            v
        })
        .collect()
}
fn add_history(s: &mut SectRecord, event: Value) {
    let mut history =
        s.co.get("lichSu")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
    history.push(event);
    if history.len() > 100 {
        history.drain(..history.len() - 100);
    }
    meta(s)["lichSu"] = json!(history);
}
fn clean(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn forbidden(state: &AppState, text: &str) -> bool {
    let text = super::market::searchable(text);
    rules(state)["TU_CAM"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).any(|w| text.contains(w)))
        .unwrap_or(false)
}
fn valid_realm(save: &Value) -> bool {
    crate::systems::inventory::realm_at_least(
        save.get("realm")
            .and_then(Value::as_str)
            .unwrap_or("pham_nhan"),
        "luyen_khi_7",
    )
}

fn history_stones(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let mut text = String::new();
    if amount < 0 {
        text.push('-');
    }
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            text.push('.');
        }
        text.push(digit);
    }
    text
}

fn history_text(state: &AppState, s: &SectRecord, event: &Value) -> String {
    let who = event["ai"].as_str().unwrap_or("Ai đó");
    let target = event["dich"].as_str().unwrap_or("");
    let result = match event["kq"].as_str().unwrap_or("") {
        "thang" => "thắng",
        "thua" => "thua",
        _ => "hoà",
    };
    let opponent = if target.is_empty() {
        "đối thủ"
    } else {
        target
    };
    let stones = event["so"].as_i64().unwrap_or(0);
    let treasury = if stones > 0 {
        format!(", quỹ +{} Linh Thạch.", history_stones(stones))
    } else {
        ".".into()
    };
    match event["viec"].as_str().unwrap_or("") {
        "lap" => format!("{who} lập tông môn."),
        "vao" => format!("{target} gia nhập tông môn."),
        "roi" => format!("{target} rời tông môn."),
        "duoi" => format!("{who} trục xuất {target}."),
        "phong" => format!("{who} phong {target} làm Trưởng Lão."),
        "giang" => format!("{who} bãi nhiệm Trưởng Lão của {target}."),
        "nhuong" => format!("{who} nhượng ngôi Tông Chủ cho {target}."),
        "sua" => format!("{who} sửa lại tôn chỉ tông môn."),
        "duyet" => format!("{who} duyệt đơn của {target}."),
        "tu_choi" => format!("{who} từ chối đơn của {target}."),
        "dong_gop" => format!(
            "{target} nộp {} Linh Thạch vào quỹ.",
            event["so"].as_i64().unwrap_or(0)
        ),
        "nang_cap" => format!(
            "Tông môn thăng lên {}.",
            rules(state)["CAP"]
                [event["so"].as_u64().unwrap_or(u64::from(s.cap)).clamp(1, 3) as usize]["ten"]
                .as_str()
                .unwrap_or("cấp mới")
        ),
        "nhiem_vu" => format!(
            "{target} hoàn thành nhiệm vụ {} (+{} Cống Hiến).",
            event["ten"].as_str().unwrap_or("tông môn"),
            event["so"].as_i64().unwrap_or(0)
        ),
        "tmc" => format!(
            "Tông Môn Chiến: {result} {opponent} (+{} điểm){treasury}",
            event["diem"].as_i64().unwrap_or(0)
        ),
        "phong_dia" => match event["kq"].as_str().unwrap_or("") {
            "ghi" => format!(
                "Phong Địa: {} ghi danh Khu {}.",
                event["ai"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("trưởng lão"),
                event["khu"].as_i64().unwrap_or(0)
            ),
            "huy" => format!(
                "Phong Địa: rút Khu {}, hoàn cọc.",
                event["khu"].as_i64().unwrap_or(0)
            ),
            "thang" => format!(
                "Phong Địa: giành được Khu {}.",
                event["khu"].as_i64().unwrap_or(0)
            ),
            _ => format!(
                "Phong Địa: thua Khu {}, hoàn {} Linh Thạch.",
                event["khu"].as_i64().unwrap_or(0),
                history_stones(stones)
            ),
        },
        "tran_mach" => match event["kq"].as_str().unwrap_or("") {
            "mat" => format!(
                "Trụ Trấn Mạch: mất trụ vào tay {}.",
                if target.is_empty() {
                    "tông khác"
                } else {
                    target
                }
            ),
            "het_han" => "Trụ Trấn Mạch: giữ đủ 48 giờ, trụ về vô chủ.".into(),
            _ if target.is_empty() => "Trụ Trấn Mạch: chiếm trụ.".into(),
            _ => format!("Trụ Trấn Mạch: chiếm trụ từ {target}."),
        },
        "linh_thu" => format!(
            "Tranh Đoạt Linh Thụ: {result} {opponent} {} – {}{treasury}",
            event["diem"].as_i64().unwrap_or(0),
            event["diemDich"].as_i64().unwrap_or(0)
        ),
        "lam_lang" => format!(
            "Bí Cảnh Lãm Làng: {}{}.",
            if event["kq"] == "thang" {
                "giữ trọn Linh Mạch"
            } else {
                "thất thủ"
            },
            if stones > 0 {
                format!(" ({stones} đồng môn)")
            } else {
                String::new()
            }
        ),
        _ => "Một việc của tông môn.".into(),
    }
}

pub(super) fn packet(state: &AppState, s: &SectRecord, id: &str) -> Value {
    let level = &rules(state)["CAP"][s.cap.clamp(1, 3) as usize];
    let members:Vec<Value>=s.thanh_vien.iter().map(|m| {
        let id=member_id(m); let account=state.accounts.get(id);
        let name=m.get("ten").or_else(||m.get("name")).and_then(Value::as_str).unwrap_or(id);
        let realm=account.as_ref().and_then(|a|a.save.get("realm")).and_then(Value::as_str).or_else(||m.get("realm").and_then(Value::as_str)).unwrap_or("pham_nhan");
        json!({"id":id,"ten":name,"name":name,"chuc":role(s,id),"congHien":m.get("congHien").and_then(Value::as_i64).unwrap_or(0),
            "canhGioi":realm,"canhGioiTen":get_realm_stats(realm).name,"online":state.online_users.contains_key(id),"onlineCuoi":m.get("onlineCuoi")})
    }).collect();
    let experience = s.co.get("kinhNghiem").and_then(Value::as_i64).unwrap_or(0);
    let contribution = s.co.get("congHien").and_then(Value::as_i64).unwrap_or(0);
    let next = s.cap + 1;
    let req = &rules(state)["NANG_CAP"][next.to_string()];
    let owner_realm = state
        .accounts
        .get(&s.chu_id)
        .and_then(|a| {
            a.save
                .get("realm")
                .and_then(Value::as_str)
                .map(String::from)
        })
        .unwrap_or_else(|| "pham_nhan".into());
    let realm_req = req
        .get("canhGioi")
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter().filter_map(Value::as_str).find(|r| {
                state.game_data["REALMS"]
                    .as_array()
                    .map(|a| a.iter().any(|v| v["id"] == *r))
                    .unwrap_or(false)
            })
        })
        .unwrap_or("truc_co_1");
    let lines = vec![
        json!({"ma":"canh_gioi","ten":"Cảnh giới Tông Chủ","canText":get_realm_stats(realm_req).name,"coText":get_realm_stats(&owner_realm).name,"du":crate::systems::inventory::realm_at_least(&owner_realm,realm_req)}),
        json!({"ma":"thanh_vien","ten":"Số thành viên","can":req["thanhVien"],"co":members.len(),"du":members.len()>=req["thanhVien"].as_u64().unwrap_or(u64::MAX) as usize}),
        json!({"ma":"kinh_nghiem","ten":"Kinh nghiệm tông môn","can":req["kinhNghiem"],"co":experience,"du":experience>=req["kinhNghiem"].as_i64().unwrap_or(i64::MAX)}),
        json!({"ma":"cong_hien","ten":"Cống hiến tông môn","can":req["congHien"],"co":contribution,"du":contribution>=req["congHien"].as_i64().unwrap_or(i64::MAX)}),
        json!({"ma":"linh_thach","ten":"Linh Thạch trong quỹ","can":req["linhThach"],"co":s.quy,"du":s.quy>=req["linhThach"].as_i64().unwrap_or(i64::MAX)}),
    ];
    let eligible = next <= 3 && lines.iter().all(|v| v["du"] == true);
    let next_level = rules(state)["CAP"]
        .get(next as usize)
        .cloned()
        .unwrap_or(Value::Null);
    let applications: Vec<Value> = s
        .don_xin
        .iter()
        .filter(|d| {
            d.get("luc").and_then(Value::as_i64).unwrap_or(0) + 86_400_000 > AppState::now_ms()
        })
        .cloned()
        .collect();
    json!({"id":s.id,"ten":s.ten,"phe":s.phe,"pheTen":rules(state)["PHE"][&s.phe]["ten"],"chuId":s.chu_id,"chuTen":s.chu_ten,
        "cap":s.cap,"capTen":level["ten"],"bieuTuong":stamp(state,s),"slogan":s.co.get("slogan").and_then(Value::as_str).unwrap_or(&s.thong_bao),
        "taoLuc":s.co.get("taoLuc").and_then(Value::as_i64).unwrap_or(0),"thanhVien":members,"tranThanhVien":capacity(state,s),"tranTruongLao":level["tranTruongLao"],
        "chucCuaToi":role(s,id),"quy":{"linhThach":s.quy,"kinhNghiem":experience,"congHien":contribution,"lenh":0},
        "moTaBuff":[],"nangCap":{"het":s.cap>=3,"du":eligible,"capMoi":next,"yeuCau":req,"dong":lines,"cap":next_level},
        "don":if rank(s,id)>=2 {applications}else{vec![]},"lichSu":s.co.get("lichSu").and_then(Value::as_array).map(|a|a.iter().filter(|v|v.is_object()).map(|event|{let mut v=event.clone();v["text"]=json!(history_text(state,s,event));v}).collect::<Vec<_>>()).unwrap_or_default(),
        "thongBao":s.thong_bao})
}

fn task_book(p: &OnlinePlayer, sid: Option<&str>, now: i64) -> Value {
    task_book_from_save(&p.save, sid, now)
}

fn task_book_from_save(save: &Value, sid: Option<&str>, now: i64) -> Value {
    let mut book = save
        .get("flags")
        .and_then(|f| f.get("sect_nv"))
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let day =
        chrono::DateTime::<chrono::Utc>::from_timestamp_millis(now.saturating_add(25_200_000))
            .map(|t| t.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
    if book["ngay"] != day {
        book["ngay"] = json!(day);
        book["xong"] = json!({});
    }
    if !book["xong"].is_object() {
        book["xong"] = json!({});
    }
    if book
        .get("dang")
        .and_then(|d| d.get("sectId"))
        .and_then(Value::as_str)
        != sid
    {
        book["dang"] = Value::Null;
    }
    book
}

fn task_progress(p: &OnlinePlayer, rule: &Value, active: &Value) -> u64 {
    let needed = rule["can"].as_u64().unwrap_or(0);
    match rule["loai"].as_str().unwrap_or("") {
        "nop" => rule["vat"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(|id| u64::from(bag_item_count(&p.save, id)))
                    .sum::<u64>()
            })
            .unwrap_or(0),
        "giet" => p.save["totalKills"]
            .as_u64()
            .unwrap_or(0)
            .saturating_sub(active["baseKills"].as_u64().unwrap_or(0)),
        "chat_cay" | "huyet_sac" => active["co"].as_u64().unwrap_or(0),
        _ => 0,
    }
    .min(needed)
}

fn task_packet(state: &AppState, p: &OnlinePlayer, sid: Option<&str>, book: &Value) -> Value {
    let active = book.get("dang").filter(|v| v.is_object());
    let active_id = active.and_then(|v| v["id"].as_str());
    let mut list = Vec::new();
    let mut current = Value::Null;
    if let Some(order) = rules(state)["NV_THU_TU"].as_array() {
        for id in order.iter().filter_map(Value::as_str) {
            let Some(rule) = rules(state)["NHIEM_VU"].get(id).filter(|v| v.is_object()) else {
                continue;
            };
            let reward = rule["thuong"].as_i64().unwrap_or(0);
            let mut item = rule.clone();
            item["congHien"] =
                json!(reward * rules(state)["DONG_GOP"]["CONG_HIEN"].as_i64().unwrap_or(1));
            item["kinhNghiem"] = json!(
                reward
                    * rules(state)["DONG_GOP"]["KINH_NGHIEM"]
                        .as_i64()
                        .unwrap_or(2)
            );
            item["daLam"] = json!(book["xong"].get(id).and_then(Value::as_bool) == Some(true));
            item["dangLam"] = json!(active_id == Some(id));
            if active_id == Some(id) {
                let count = task_progress(p, rule, active.unwrap());
                current = item.clone();
                current["co"] = json!(count);
                current["du"] = json!(count >= rule["can"].as_u64().unwrap_or(u64::MAX));
            }
            list.push(item);
        }
    }
    json!({"coTong":sid.is_some(),"ngay":book["ngay"],"toiDa":rules(state)["NV_MOI_NGAY"],"soXong":book["xong"].as_object().map(|o|o.values().filter(|v|v.as_bool()==Some(true)).count()).unwrap_or(0),"dang":current,"ds":list})
}

pub(super) fn task_state(state: &AppState, p: &OnlinePlayer) -> Value {
    let sid = member_sect(state, &p.id);
    let book = task_book(p, sid.as_deref(), AppState::now_ms());
    task_packet(state, p, sid.as_deref(), &book)
}

impl AppState {
    /// Only the verified room-entry hook in multiplayer may advance this task.
    /// The caller holds market_lock and the destination room write lock; party
    /// membership and the living room roster have already been checked there.
    pub(crate) fn record_sect_huyet_progress(
        &self,
        player: &mut OnlinePlayer,
        party: &str,
        members: &[String],
        now: i64,
    ) -> anyhow::Result<bool> {
        let Some(sid) = member_sect(self, &player.id) else {
            return Ok(false);
        };
        let mut book = task_book(player, Some(&sid), now);
        let Some(rule) = book["dang"]["id"]
            .as_str()
            .and_then(|id| rules(self)["NHIEM_VU"].get(id))
            .filter(|rule| rule["loai"] == "huyet_sac")
        else {
            return Ok(false);
        };
        let Some(needed) = rule["can"].as_u64().filter(|n| *n > 0) else {
            return Ok(false);
        };
        if task_progress(player, rule, &book["dang"]) >= needed {
            return Ok(false);
        }
        book["dang"]["co"] = json!(needed);
        book["dang"]["huyetSac"] = json!({
            "mapId":player.map_id,"khu":player.khu,"partyId":party,
            "members":members,"enteredAt":now
        });
        let result = self.transact_sect_task(player, |player| {
            if !player.save["flags"].is_object() {
                player.save["flags"] = json!({});
            }
            player.save["flags"]["sect_nv"] = book.clone();
            (
                json!({"ok":true,"nv":task_packet(self,player,Some(&sid),&book)}),
                true,
            )
        })?;
        send_to_player(player, &json!({"op":"sect","act":"nv","nv":result["nv"]}));
        push_player_state(player, "sect.nv.huyetSac", None);
        Ok(true)
    }
}

fn near_task_npc(state: &AppState, p: &OnlinePlayer) -> bool {
    let map = rules(state)["NPC_MAP"]
        .as_str()
        .unwrap_or("bat_quai_thach_phan");
    if p.map_id != map || !p.x.is_finite() || !p.y.is_finite() {
        return false;
    }
    let Some(props) = state.world_data["MapData"][map.to_uppercase()]["props"].as_array() else {
        return false;
    };
    let Some(npc) = props.iter().find(|v| v["id"] == rules(state)["NPC"]) else {
        return false;
    };
    let tile = state.game_data["CONFIG"]["TILE"].as_f64().unwrap_or(32.0);
    let x = (npc["tx"].as_f64().unwrap_or(-1000.0) + 0.5) * tile;
    let y = (npc["ty"].as_f64().unwrap_or(-1000.0) + 1.0) * tile;
    (p.x - x).hypot(p.y - y) <= npc["r"].as_f64().unwrap_or(48.0)
}

// SceneWorld's public chopping animation starts with one immediate swing and
// needs three swings, 0.34s apart. Only a real tree in the server's current map
// can advance this task; a client-provided count, prop or coordinate is ignored.
const SECT_CHOP_INTERVAL_MS: i64 = 680;

fn near_sect_tree(state: &AppState, p: &OnlinePlayer) -> bool {
    !p.downed
        && p.hp.is_finite()
        && p.hp > 0.0
        && p.x.is_finite()
        && p.y.is_finite()
        && state.find_map_def(&p.map_id).is_some_and(|map| {
            let tile = state.game_data["CONFIG"]["TILE"].as_f64().unwrap_or(32.0);
            map["props"].as_array().is_some_and(|props| {
                props.iter().any(|prop| {
                    if prop["id"] != "co_thu_linh_moc" || prop["chopTask"] != "duoc_moc" {
                        return false;
                    }
                    let Some(tx) = prop["tx"].as_f64() else {
                        return false;
                    };
                    let Some(ty) = prop["ty"].as_f64() else {
                        return false;
                    };
                    let x = (tx + 0.5) * tile;
                    let y = (ty + 0.5) * tile;
                    (p.x - x).hypot(p.y - y) <= prop["r"].as_f64().unwrap_or(40.0) + 16.0
                })
            })
        })
}

fn execute_task(
    state: &AppState,
    p: &mut OnlinePlayer,
    sid: Option<&str>,
    cmd: &str,
    payload: &Value,
    now: i64,
) -> Value {
    let mut book = task_book(p, sid, now);
    let failed = |why: &str, p: &OnlinePlayer, book: &Value| json!({"ok":false,"why":why,"nv":task_packet(state,p,sid,book)});
    if cmd == "sect.nv.xem" {
        return json!({"ok":true,"nv":task_packet(state,p,sid,&book)});
    }
    let Some(sid) = sid else {
        return failed("Chưa gia nhập tông môn.", p, &book);
    };
    if cmd == "sect.nv.chatCay" {
        let active = &book["dang"];
        let Some(rule) = active["id"]
            .as_str()
            .and_then(|id| rules(state)["NHIEM_VU"].get(id))
            .filter(|rule| rule["loai"] == "chat_cay")
        else {
            return failed("Chưa nhận nhiệm vụ Đốn Củi Linh Mộc.", p, &book);
        };
        if !near_sect_tree(state, p) {
            return failed(
                "Tới cạnh Cổ Thụ Linh Mộc ở Thảo Dược Cốc để đốn củi.",
                p,
                &book,
            );
        }
        let count = task_progress(p, rule, active);
        if count >= rule["can"].as_u64().unwrap_or(0) {
            return failed("Đã đủ củi, về nộp Tông Môn Quản Sự.", p, &book);
        }
        let previous = active["chatCayLuc"]
            .as_i64()
            .or_else(|| active["nhanLuc"].as_i64())
            .unwrap_or(now);
        if now.saturating_sub(previous) < SECT_CHOP_INTERVAL_MS {
            return failed("Chờ đốn xong một lượt rồi thử lại.", p, &book);
        }
        book["dang"]["co"] = json!(count + 1);
        book["dang"]["chatCayLuc"] = json!(now);
        if !p.save["flags"].is_object() {
            p.save["flags"] = json!({});
        }
        p.save["flags"]["sect_nv"] = book.clone();
        return json!({"ok":true,"nv":task_packet(state,p,Some(sid),&book)});
    }
    if !near_task_npc(state, p) {
        return failed("Tới gặp Tông Môn Quản Sự ở Thành Thăng Long.", p, &book);
    }
    match cmd {
        "sect.nv.nhan" => {
            let id = payload.get("id").and_then(Value::as_str).unwrap_or("");
            let Some(rule) = rules(state)["NHIEM_VU"].get(id) else {
                return failed("Không có nhiệm vụ ấy.", p, &book);
            };
            if !matches!(
                rule["loai"].as_str(),
                Some("nop" | "giet" | "chat_cay" | "huyet_sac")
            ) {
                return failed("Nhiệm vụ này chưa có sự kiện máy chủ xác nhận.", p, &book);
            }
            if book["dang"].is_object() {
                return failed(
                    "Đang làm dở một nhiệm vụ tông môn — nộp hoặc bỏ trước đã.",
                    p,
                    &book,
                );
            }
            let done = book["xong"]
                .as_object()
                .unwrap()
                .values()
                .filter(|v| v.as_bool() == Some(true))
                .count();
            if done >= rules(state)["NV_MOI_NGAY"].as_u64().unwrap_or(3) as usize {
                return failed(
                    "Hôm nay đã làm đủ nhiệm vụ tông môn, mai quay lại.",
                    p,
                    &book,
                );
            }
            if book["xong"].get(id).and_then(Value::as_bool) == Some(true) {
                return failed("Nhiệm vụ này hôm nay đã làm rồi.", p, &book);
            }
            book["dang"] = json!({"id":id,"sectId":sid,"baseKills":p.save["totalKills"].as_u64().unwrap_or(0),"nhanLuc":now});
        }
        "sect.nv.bo" => {
            if !book["dang"].is_object() {
                return failed("Chưa nhận nhiệm vụ tông môn nào.", p, &book);
            }
            book["dang"] = Value::Null;
        }
        "sect.nv.nop" => {
            let request = payload
                .get("requestId")
                .and_then(Value::as_str)
                .unwrap_or("");
            if request.len() > 128 {
                return failed("Mã yêu cầu quá dài.", p, &book);
            }
            if !request.is_empty() {
                if let Some(receipt) = book.get("requests").and_then(|r| r.get(request)) {
                    let mut result = receipt.clone();
                    result["nv"] = task_packet(state, p, Some(sid), &book);
                    return result;
                }
            }
            let Some(active) = book["dang"].as_object() else {
                return failed("Chưa nhận nhiệm vụ tông môn nào.", p, &book);
            };
            let id = active
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let Some(rule) = rules(state)["NHIEM_VU"].get(&id) else {
                return failed("Không có nhiệm vụ ấy.", p, &book);
            };
            if !matches!(
                rule["loai"].as_str(),
                Some("nop" | "giet" | "chat_cay" | "huyet_sac")
            ) {
                return failed("Nhiệm vụ này chưa có sự kiện máy chủ xác nhận.", p, &book);
            }
            if task_progress(p, rule, &book["dang"]) < rule["can"].as_u64().unwrap_or(u64::MAX) {
                return failed("Chưa đủ để nộp.", p, &book);
            }
            let Some(task) = task_packet(state, p, Some(sid), &book).get("dang").cloned() else {
                return failed("Không có nhiệm vụ ấy.", p, &book);
            };
            let contribution = task["congHien"].as_i64().unwrap_or(0);
            let experience = task["kinhNghiem"].as_i64().unwrap_or(0);
            let medals = rule["chienHuan"].as_u64().unwrap_or(0);
            if u64::from(bag_item_count(&p.save, "chien_huan")).saturating_add(medals)
                > u64::from(u32::MAX)
            {
                return failed("Túi không chứa thêm được Chiến Huân.", p, &book);
            }
            let mut s = state.sects.get_mut(sid).unwrap();
            let Some(total_contribution) =
                s.co.get("congHien")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    .checked_add(contribution)
            else {
                return failed("Cống hiến tông môn vượt giới hạn.", p, &book);
            };
            let Some(total_experience) =
                s.co.get("kinhNghiem")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    .checked_add(experience)
            else {
                return failed("Kinh nghiệm tông môn vượt giới hạn.", p, &book);
            };
            let Some(member) = s.thanh_vien.iter_mut().find(|m| member_id(m) == p.id) else {
                return failed("Không phải thành viên tông môn.", p, &book);
            };
            let Some(personal) = member
                .get("congHien")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .checked_add(contribution)
            else {
                return failed("Cống hiến cá nhân vượt giới hạn.", p, &book);
            };
            // All balances and required materials are validated before anything
            // is consumed. Counts come from the authoritative inventory.
            if rule["loai"] == "nop" {
                let mut needed = rule["can"].as_u64().unwrap_or(0) as u32;
                if let Some(items) = rule["vat"].as_array() {
                    for item in items.iter().filter_map(Value::as_str) {
                        let count = bag_item_count(&p.save, item).min(needed);
                        if count > 0 {
                            remove_bag_item(&mut p.save, item, count);
                            needed -= count;
                        }
                        if needed == 0 {
                            break;
                        }
                    }
                }
            }
            member["congHien"] = json!(personal);
            meta(&mut s)["congHien"] = json!(total_contribution);
            meta(&mut s)["kinhNghiem"] = json!(total_experience);
            if medals > 0 {
                add_bag_item(&mut p.save, "chien_huan", medals as u32);
            }
            add_history(
                &mut s,
                json!({"viec":"nhiem_vu","dich":p.name,"ten":rule["ten"],"so":contribution,"luc":now}),
            );
            drop(s);
            book["xong"][&id] = json!(true);
            book["dang"] = Value::Null;
            let receipt = json!({"ok":true,"congHien":contribution,"kinhNghiem":experience,"chienHuan":medals,"toast":"Đã hoàn thành nhiệm vụ tông môn."});
            if !request.is_empty() {
                if !book["requests"].is_object() {
                    book["requests"] = json!({});
                }
                let cache = book["requests"].as_object_mut().unwrap();
                if cache.len() >= 128 {
                    if let Some(key) = cache.keys().next().cloned() {
                        cache.remove(&key);
                    }
                }
                cache.insert(request.into(), receipt.clone());
            }
            if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
                p.save["flags"] = json!({});
            }
            p.save["flags"]["sect_nv"] = book.clone();
            let mut result = receipt;
            result["nv"] = task_packet(state, p, Some(sid), &book);
            return result;
        }
        _ => return failed("Lệnh nhiệm vụ tông môn không hợp lệ.", p, &book),
    }
    if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
        p.save["flags"] = json!({});
    }
    p.save["flags"]["sect_nv"] = book.clone();
    json!({"ok":true,"nv":task_packet(state,p,Some(sid),&book)})
}

fn application(state: &AppState, id: &str) -> Option<Value> {
    state.sects.iter().find_map(|s| {
        s.don_xin
            .iter()
            .find(|d| {
                d.get("userId").and_then(Value::as_str) == Some(id)
                    && d["luc"].as_i64().unwrap_or(0) + 86_400_000 > AppState::now_ms()
            })
            .map(|d| json!({"id":d["id"],"sectId":s.id,"tongTen":s.ten}))
    })
}

fn ban_until(p: &OnlinePlayer, now: i64) -> Option<i64> {
    p.save["flags"]["sect_ban_until"]
        .as_i64()
        .filter(|until| *until > now)
}

fn outside(state: &AppState, p: &OnlinePlayer) -> Value {
    let token = rules(state)["YEU_CAU_LENH"].as_bool().unwrap_or(true);
    let cost = if token {
        0
    } else {
        rules(state)["LAP"]["linhThach"].as_i64().unwrap_or(10000)
    };
    let needed = if token { 1 } else { 0 };
    let realm = p
        .save
        .get("realm")
        .and_then(Value::as_str)
        .unwrap_or("pham_nhan");
    let lines = vec![
        json!({"ma":"canh_gioi","ten":"Cảnh giới","canText":"Luyện Khí Tầng 7","coText":get_realm_stats(realm).name,"du":valid_realm(&p.save)}),
        json!({"ma":"lenh","ten":"Tông Môn Lệnh","can":needed,"co":bag_item_count(&p.save,"tong_mon_lenh"),"du":bag_item_count(&p.save,"tong_mon_lenh")>=needed}),
        json!({"ma":"linh_thach","ten":"Linh Thạch","can":cost,"co":p.save["stones"],"du":p.save["stones"].as_i64().unwrap_or(0)>=cost}),
    ];
    let banned = ban_until(p, AppState::now_ms());
    json!({"ok":true,"tong":null,"chat":[],"phe":phe_list(state),"donCuaToi":application(state,&p.id),"camDen":banned,
        "lap":{"dong":lines,"du":lines.iter().all(|v|v["du"]==true),"gia":{"linhThach":cost,"lenh":needed},"dauDaDung":state.sects.iter().map(|s|stamp(state,s.value())).collect::<Vec<_>>()}})
}

fn invite_packet(s: &SectRecord, invite: &Value) -> Value {
    json!({"op":"sect","act":"invite","moiId":invite["id"],"tuTen":invite["tuTen"],"tongTen":s.ten,"phe":s.phe,"hetHan":invite["hetHan"]})
}

pub(super) fn pending_invites(state: &AppState, id: &str) -> Vec<Value> {
    let now = AppState::now_ms();
    state
        .sects
        .iter()
        .flat_map(|s| {
            s.co.get("moi")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter(|m| m["userId"] == id && m["hetHan"].as_i64().unwrap_or(0) > now)
                        .map(|m| invite_packet(s.value(), m))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
        .collect()
}

fn execute(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    payload: &Value,
    invite_target: Option<&Value>,
    saves: &mut HashMap<String, Value>,
) -> Value {
    let now = AppState::now_ms();
    let sid = member_sect(state, &p.id);
    p.sect_id = sid.clone();
    p.sect_name = sid
        .as_ref()
        .and_then(|id| state.sects.get(id).map(|s| s.ten.clone()));
    if cmd.starts_with("sect.nv.") {
        return execute_task(state, p, sid.as_deref(), cmd, payload, now);
    }
    match cmd {
        "sect.xem" => {
            if let Some(sid) = sid {
                let s = state.sects.get(&sid).unwrap();
                json!({"ok":true,"tong":packet(state,s.value(),&p.id),"chat":s.co.get("chat").filter(|v|v.is_array()).cloned().unwrap_or_else(||json!([]))})
            } else {
                outside(state, p)
            }
        }
        "sect.danhSach" => {
            let query =
                super::market::searchable(payload.get("tim").and_then(Value::as_str).unwrap_or(""));
            let phe = payload.get("phe").and_then(Value::as_str).unwrap_or("");
            let mut list:Vec<Value>=state.sects.iter().filter(|s|query.is_empty()||super::market::searchable(&s.ten).contains(&query)).filter(|s|phe.is_empty()||s.phe==phe)
                .filter(|s|payload.get("conCho").and_then(Value::as_bool)!=Some(true)||s.thanh_vien.len()<capacity(state,s.value())).map(|s|json!({"id":s.id,"ten":s.ten,"phe":s.phe,"pheTen":rules(state)["PHE"][&s.phe]["ten"],"cap":s.cap,
                    "capTen":rules(state)["CAP"][s.cap.clamp(1,3) as usize]["ten"],"bieuTuong":stamp(state,s.value()),"so":s.thanh_vien.len(),"tran":capacity(state,s.value()),"slogan":s.co.get("slogan").and_then(Value::as_str).unwrap_or(""),"daGuiDon":s.don_xin.iter().any(|d|d["userId"]==p.id && d["luc"].as_i64().unwrap_or(0)+86_400_000>now)})).collect();
            list.sort_by(|a, b| a["ten"].as_str().cmp(&b["ten"].as_str()));
            json!({"ok":true,"ds":list,"phe":phe_list(state),"donCuaToi":application(state,&p.id),"camDen":ban_until(p,now)})
        }
        "sect.muaLenh" => {
            let price = rules(state)["GIA_LENH"].as_i64().unwrap_or(10000);
            if p.save["stones"].as_i64().unwrap_or(0) < price {
                return fail("Không đủ Linh Thạch.");
            }
            if bag_item_count(&p.save, "tong_mon_lenh") >= 9999 {
                return fail("Túi không chứa thêm được.");
            }
            add_stones(&mut p.save, -price);
            add_bag_item(&mut p.save, "tong_mon_lenh", 1);
            json!({"ok":true,"cost":price,"stones":p.save["stones"]})
        }
        "sect.lap" => {
            if sid.is_some() {
                return fail("Đã thuộc một tông môn.");
            }
            if !valid_realm(&p.save) {
                return fail("Cần đạt Luyện Khí Tầng 7.");
            }
            let name = clean(payload.get("ten").and_then(Value::as_str).unwrap_or(""));
            if !(2..=20).contains(&name.chars().count())
                || !name.chars().all(|c| c.is_alphanumeric() || c == ' ')
                || forbidden(state, &name)
            {
                return fail("Tên tông môn không hợp lệ.");
            }
            if state
                .sects
                .iter()
                .any(|s| super::market::searchable(&s.ten) == super::market::searchable(&name))
            {
                return fail("Tên tông môn đã có chủ.");
            }
            let phe = payload.get("phe").and_then(Value::as_str).unwrap_or("");
            if rules(state)["PHE"].get(phe).is_none() {
                return fail("Phải chọn Chính Đạo hoặc Ma Đạo.");
            }
            let emblem = payload
                .get("bieuTuong")
                .and_then(Value::as_str)
                .unwrap_or("thai_cuc");
            if !rules(state)["BIEU_TUONG"]
                .as_array()
                .map(|a| a.iter().any(|v| v == emblem))
                .unwrap_or(false)
            {
                return fail("Biểu tượng không hợp lệ.");
            }
            if state
                .sects
                .iter()
                .any(|s| stamp(state, s.value()) == emblem)
            {
                return fail("Biểu tượng đã có chủ.");
            }
            let slogan = clean(payload.get("slogan").and_then(Value::as_str).unwrap_or(""));
            if slogan.chars().count() > 100 || forbidden(state, &slogan) {
                return fail("Tôn chỉ không hợp lệ.");
            }
            let token = rules(state)["YEU_CAU_LENH"].as_bool().unwrap_or(true);
            let cost = if token {
                0
            } else {
                rules(state)["LAP"]["linhThach"].as_i64().unwrap_or(10000)
            };
            if token && bag_item_count(&p.save, "tong_mon_lenh") == 0 {
                return fail("Cần Tông Môn Lệnh.");
            }
            if p.save["stones"].as_i64().unwrap_or(0) < cost {
                return fail("Không đủ Linh Thạch.");
            }
            let mut s = SectRecord {
                id: format!("sect_{}", Uuid::new_v4().simple()),
                ten: name,
                phe: phe.into(),
                chu_id: p.id.clone(),
                chu_ten: p.name.clone(),
                cap: 1,
                quy: 0,
                thong_bao: slogan.clone(),
                co: json!({"slogan":slogan,"bieuTuong":emblem,"taoLuc":now,"kinhNghiem":0,"congHien":0}),
                thanh_vien: vec![
                    json!({"id":p.id,"ten":p.name,"chuc":"tong_chu","congHien":0,"realm":p.save["realm"],"vaoLuc":now}),
                ],
                don_xin: vec![],
            };
            add_history(&mut s, json!({"viec":"lap","ai":p.name,"luc":now}));
            if token {
                remove_bag_item(&mut p.save, "tong_mon_lenh", 1);
            } else {
                add_stones(&mut p.save, -cost);
            }
            p.sect_id = Some(s.id.clone());
            p.sect_name = Some(s.ten.clone());
            let result = packet(state, &s, &p.id);
            state.sects.insert(s.id.clone(), s);
            for mut other in state.sects.iter_mut() {
                other.don_xin.retain(|d| d["userId"] != p.id);
            }
            json!({"ok":true,"tong":result,"toast":"Đã lập tông môn."})
        }
        "sect.xinVao" => {
            if sid.is_some() {
                return fail("Đã thuộc một tông môn.");
            }
            if !valid_realm(&p.save) {
                return fail("Cần đạt Luyện Khí Tầng 7.");
            }
            if p.save
                .get("flags")
                .and_then(|f| f.get("sect_ban_until"))
                .and_then(Value::as_i64)
                .unwrap_or(0)
                > now
            {
                return fail("Vừa bị trục xuất, cần chờ trước khi xin lại.");
            }
            let Some(target) = payload.get("sectId").and_then(Value::as_str) else {
                return fail("Thiếu tông môn.");
            };
            let Some(s) = state.sects.get(target) else {
                return fail("Tông môn không còn tồn tại.");
            };
            if s.thanh_vien.len() >= capacity(state, &s) {
                return fail("Tông môn đã đủ người.");
            }
            if s.don_xin
                .iter()
                .any(|d| d["userId"] == p.id && d["luc"].as_i64().unwrap_or(0) + 86_400_000 > now)
            {
                return fail("Đã gửi đơn cho tông môn này.");
            }
            if s.don_xin
                .iter()
                .filter(|d| d["luc"].as_i64().unwrap_or(0) + 86_400_000 > now)
                .count()
                >= 50
            {
                return fail("Tông môn có quá nhiều đơn chờ duyệt.");
            }
            drop(s);
            for mut s in state.sects.iter_mut() {
                s.don_xin.retain(|d| d["userId"] != p.id);
            }
            let mut s = state.sects.get_mut(target).unwrap();
            s.don_xin.push(json!({"id":format!("don_{}",Uuid::new_v4().simple()),"userId":p.id,"ten":p.name,"canhGioiTen":get_realm_stats(p.save["realm"].as_str().unwrap_or("pham_nhan")).name,"luc":now}));
            json!({"ok":true,"toast":"Đã gửi đơn xin gia nhập."})
        }
        "sect.huyDon" => {
            for mut s in state.sects.iter_mut() {
                s.don_xin.retain(|d| d["userId"] != p.id);
            }
            json!({"ok":true})
        }
        "sect.traLoiMoi" => {
            let id = payload.get("moiId").and_then(Value::as_str).unwrap_or("");
            let found = state.sects.iter().find_map(|s| {
                s.co.get("moi").and_then(Value::as_array).and_then(|a| {
                    a.iter()
                        .find(|m| m["id"] == id && m["userId"] == p.id)
                        .map(|m| (s.id.clone(), m.clone()))
                })
            });
            let Some((sect_id, invite)) = found else {
                return fail("Lời mời đã hết hạn.");
            };
            if invite["hetHan"].as_i64().unwrap_or(0) <= now {
                return fail("Lời mời đã hết hạn.");
            }
            let accept = payload.get("dong").and_then(Value::as_bool) == Some(true);
            if accept {
                if sid.is_some() {
                    return fail("Đã thuộc một tông môn.");
                }
                if !valid_realm(&p.save) {
                    return fail("Cần đạt Luyện Khí Tầng 7.");
                }
                if p.save
                    .get("flags")
                    .and_then(|f| f.get("sect_ban_until"))
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    > now
                {
                    return fail("Vừa bị trục xuất, cần chờ trước khi gia nhập.");
                }
                let mut s = state.sects.get_mut(&sect_id).unwrap();
                if s.thanh_vien.len() >= capacity(state, &s) {
                    return fail("Tông môn đã đủ người.");
                }
                s.thanh_vien.push(json!({"id":p.id,"ten":p.name,"chuc":"truyen_nhan","congHien":0,"realm":p.save["realm"],"vaoLuc":now}));
                add_history(
                    &mut s,
                    json!({"viec":"vao","dich":p.name,"ai":invite["tuTen"],"luc":now}),
                );
                p.sect_id = Some(sect_id.clone());
                p.sect_name = Some(s.ten.clone());
                drop(s);
                for mut s in state.sects.iter_mut() {
                    s.don_xin.retain(|d| d["userId"] != p.id);
                    if let Some(invites) = meta(&mut s).get_mut("moi").and_then(Value::as_array_mut)
                    {
                        invites.retain(|m| m["userId"] != p.id);
                    }
                }
                let s = state.sects.get(&sect_id).unwrap();
                json!({"ok":true,"tong":packet(state,s.value(),&p.id),"toast":"Đã gia nhập tông môn."})
            } else {
                let mut s = state.sects.get_mut(&sect_id).unwrap();
                if let Some(invites) = meta(&mut s).get_mut("moi").and_then(Value::as_array_mut) {
                    invites.retain(|m| m["id"] != id);
                }
                json!({"ok":true,"toast":"Đã từ chối lời mời."})
            }
        }
        _ => {
            let Some(sid) = sid else {
                return fail("Chưa gia nhập tông môn.");
            };
            let mut s = state.sects.get_mut(&sid).unwrap();
            let my_rank = rank(&s, &p.id);
            match cmd {
                "sect.moi" => {
                    if my_rank < 2 {
                        return fail("Chỉ Trưởng Lão trở lên được mời.");
                    }
                    let id = payload
                        .get("targetId")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    if id == p.id {
                        return fail("Không thao tác lên chính mình.");
                    }
                    let Some(target) = invite_target.filter(|v| v["id"] == id) else {
                        return fail("Không tìm thấy người ấy đang trực tuyến.");
                    };
                    if s.thanh_vien.len() >= capacity(state, &s) {
                        return fail("Tông môn đã đủ người.");
                    }
                    if !valid_realm(&target["save"]) {
                        return fail("Người chơi chưa đạt Luyện Khí Tầng 7.");
                    }
                    if target["save"]
                        .get("flags")
                        .and_then(|f| f.get("sect_ban_until"))
                        .and_then(Value::as_i64)
                        .unwrap_or(0)
                        > now
                    {
                        return fail("Người chơi vừa bị trục xuất, chưa gia nhập được.");
                    }
                    drop(s);
                    if member_sect(state, id).is_some() {
                        return fail("Người chơi đã thuộc tông môn khác.");
                    }
                    s = state.sects.get_mut(&sid).unwrap();
                    let mut invites =
                        s.co.get("moi")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                    invites.retain(|m| m["hetHan"].as_i64().unwrap_or(0) > now);
                    let cooldown = rules(state)["MOI"]["HOI_MS"].as_i64().unwrap_or(60_000);
                    let mut recent =
                        s.co.get("moiHoi")
                            .and_then(Value::as_object)
                            .cloned()
                            .unwrap_or_default();
                    recent.retain(|_, time| {
                        time.as_i64().unwrap_or(0).saturating_add(cooldown) > now
                    });
                    if recent.contains_key(id)
                        || invites.iter().any(|m| {
                            m["userId"] == id
                                && m["luc"].as_i64().unwrap_or(0).saturating_add(cooldown) > now
                        })
                    {
                        return fail("Vừa mời người ấy rồi, xin chờ một lát.");
                    }
                    invites.retain(|m| m["userId"] != id);
                    if invites.len()
                        >= rules(state)["MOI"]["TOI_DA_MOI_TONG"]
                            .as_u64()
                            .unwrap_or(30) as usize
                    {
                        return fail("Tông môn đang có quá nhiều lời mời.");
                    }
                    let invite = json!({"id":format!("moi_{}",Uuid::new_v4().simple()),"userId":id,"tuId":p.id,"tuTen":p.name,"luc":now,"hetHan":now.saturating_add(rules(state)["MOI"]["HAN_MS"].as_i64().unwrap_or(86_400_000))});
                    let event = invite_packet(&s, &invite);
                    invites.push(invite);
                    meta(&mut s)["moi"] = json!(invites);
                    recent.insert(id.into(), json!(now));
                    meta(&mut s)["moiHoi"] = json!(recent);
                    json!({"ok":true,"toast":"Đã gửi lời mời.","inviteLine":event,"inviteTarget":id})
                }
                "sect.dongGop" => {
                    let input = payload
                        .get("linhThach")
                        .or_else(|| payload.get("lt"))
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    let amount = input.clamp(0, 1_000_000) / 100 * 100;
                    if amount < 100 {
                        return fail("Cần đóng góp ít nhất 100 Linh Thạch, tròn trăm.");
                    }
                    if p.save["stones"].as_i64().unwrap_or(0) < amount {
                        return fail("Không đủ Linh Thạch.");
                    }
                    let Some(total) = s.quy.checked_add(amount) else {
                        return fail("Tông khố đã đầy.");
                    };
                    let credit = amount / 100;
                    let old_exp = s.co.get("kinhNghiem").and_then(Value::as_i64).unwrap_or(0);
                    let old_cong = s.co.get("congHien").and_then(Value::as_i64).unwrap_or(0);
                    let Some(exp) = old_exp.checked_add(credit * 2) else {
                        return fail("Điểm tông môn vượt giới hạn.");
                    };
                    let Some(cong) = old_cong.checked_add(credit) else {
                        return fail("Điểm tông môn vượt giới hạn.");
                    };
                    let Some(member) = s.thanh_vien.iter_mut().find(|m| member_id(m) == p.id)
                    else {
                        return fail("Không phải thành viên tông môn.");
                    };
                    let Some(member_credit) = member
                        .get("congHien")
                        .and_then(Value::as_i64)
                        .unwrap_or(0)
                        .checked_add(credit)
                    else {
                        return fail("Điểm cống hiến vượt giới hạn.");
                    };
                    member["congHien"] = json!(member_credit);
                    add_stones(&mut p.save, -amount);
                    s.quy = total;
                    meta(&mut s)["kinhNghiem"] = json!(exp);
                    meta(&mut s)["congHien"] = json!(cong);
                    add_history(
                        &mut s,
                        json!({"viec":"dong_gop","dich":p.name,"so":amount,"luc":now}),
                    );
                    json!({"ok":true,"linhThach":amount,"congHien":credit,"kinhNghiem":credit*2})
                }
                "sect.sua" => {
                    if my_rank < 3 {
                        return fail("Chỉ Tông Chủ được sửa tôn chỉ.");
                    }
                    let slogan = clean(payload.get("slogan").and_then(Value::as_str).unwrap_or(""));
                    if slogan.chars().count() > 100 || forbidden(state, &slogan) {
                        return fail("Tôn chỉ không hợp lệ.");
                    }
                    meta(&mut s)["slogan"] = json!(slogan);
                    s.thong_bao = slogan;
                    add_history(&mut s, json!({"viec":"sua","ai":p.name,"luc":now}));
                    json!({"ok":true})
                }
                "sect.duyet" | "sect.duyetHet" => {
                    if my_rank < 2 {
                        return fail("Chỉ Trưởng Lão trở lên được duyệt đơn.");
                    }
                    if cmd == "sect.duyetHet" {
                        s.don_xin.clear();
                        return json!({"ok":true});
                    }
                    let id = payload.get("donId").and_then(Value::as_str).unwrap_or("");
                    let Some(index) = s.don_xin.iter().position(|d| d["id"] == id) else {
                        return fail("Không tìm thấy đơn xin.");
                    };
                    let d = s.don_xin[index].clone();
                    let user = d["userId"].as_str().unwrap_or("");
                    let accept = payload.get("nhan").and_then(Value::as_bool) == Some(true);
                    if accept {
                        if d["luc"].as_i64().unwrap_or(0) + 86_400_000 <= now {
                            return fail("Đơn xin đã hết hạn.");
                        }
                        if s.thanh_vien.len() >= capacity(state, &s) {
                            return fail("Tông môn đã đủ người.");
                        }
                        if !state.online_users.contains_key(user) {
                            return fail("Người xin đang ngoại tuyến.");
                        }
                        // Drop the shard guard before scanning all sect rosters.
                        drop(s);
                        if member_sect(state, user).is_some() {
                            return fail("Người chơi đã thuộc tông môn khác.");
                        }
                        s = state.sects.get_mut(&sid).unwrap();
                        s.thanh_vien.push(
                            json!({"id":user,"ten":d["ten"],"chuc":"truyen_nhan","congHien":0,"vaoLuc":now}),
                        );
                    }
                    s.don_xin.retain(|entry| entry["id"] != id);
                    add_history(
                        &mut s,
                        json!({"viec":if accept{"duyet"}else{"tu_choi"},"ai":p.name,"dich":d["ten"],"luc":now}),
                    );
                    json!({"ok":true})
                }
                "sect.phong" | "sect.giang" | "sect.nhuong" | "sect.duoi" => {
                    let id = payload
                        .get("targetId")
                        .or_else(|| payload.get("id"))
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    if id == p.id {
                        return fail("Không thao tác lên chính mình.");
                    }
                    let target_rank = rank(&s, id);
                    if target_rank == 0 {
                        return fail("Không tìm thấy thành viên.");
                    }
                    if cmd == "sect.duoi" {
                        if my_rank < 2 || target_rank >= my_rank {
                            return fail("Không có quyền trục xuất thành viên này.");
                        }
                        s.thanh_vien.retain(|m| member_id(m) != id);
                        if let Some(save) = saves.get_mut(id) {
                            if !save.get("flags").map(Value::is_object).unwrap_or(false) {
                                save["flags"] = json!({});
                            }
                            save["flags"]["sect_ban_until"] = json!(now + 21_600_000);
                            if save["flags"]["sect_nv"].is_object() {
                                save["flags"]["sect_nv"]["dang"] = Value::Null;
                            }
                        }
                    } else {
                        if my_rank < 3 {
                            return fail("Chỉ Tông Chủ được bổ nhiệm.");
                        }
                        if cmd == "sect.phong"
                            && s.thanh_vien
                                .iter()
                                .filter(|m| role(&s, member_id(m)) == "truong_lao")
                                .count()
                                >= rules(state)["CAP"][s.cap.clamp(1, 3) as usize]["tranTruongLao"]
                                    .as_u64()
                                    .unwrap_or(2) as usize
                        {
                            return fail("Đã đủ số Trưởng Lão.");
                        }
                        if cmd == "sect.nhuong" {
                            let target_name = s
                                .thanh_vien
                                .iter()
                                .find(|m| member_id(m) == id)
                                .and_then(|m| m.get("ten").or_else(|| m.get("name")))
                                .and_then(Value::as_str)
                                .unwrap_or(id)
                                .to_string();
                            for m in &mut s.thanh_vien {
                                if member_id(m) == p.id {
                                    m["chuc"] = json!("truyen_nhan");
                                }
                                if member_id(m) == id {
                                    m["chuc"] = json!("tong_chu");
                                }
                            }
                            s.chu_id = id.into();
                            s.chu_ten = target_name;
                        } else if let Some(m) = s.thanh_vien.iter_mut().find(|m| member_id(m) == id)
                        {
                            m["chuc"] = json!(if cmd == "sect.phong" {
                                "truong_lao"
                            } else {
                                "truyen_nhan"
                            });
                        }
                    }
                    add_history(
                        &mut s,
                        json!({"viec":cmd.trim_start_matches("sect."),"ai":p.name,"dich":id,"luc":now}),
                    );
                    json!({"ok":true})
                }
                "sect.roi" => {
                    if my_rank == 3 {
                        return fail("Tông Chủ phải nhường chức hoặc giải tán trước.");
                    }
                    s.thanh_vien.retain(|m| member_id(m) != p.id);
                    add_history(&mut s, json!({"viec":"roi","dich":p.name,"luc":now}));
                    p.sect_id = None;
                    p.sect_name = None;
                    json!({"ok":true})
                }
                "sect.giaiTan" => {
                    if my_rank < 3 {
                        return fail("Chỉ Tông Chủ được giải tán.");
                    }
                    if payload.get("xacNhan").and_then(Value::as_bool) != Some(true) {
                        return fail("Cần xác nhận giải tán.");
                    }
                    drop(s);
                    state.sects.remove(&sid);
                    p.sect_id = None;
                    p.sect_name = None;
                    json!({"ok":true})
                }
                "sect.nangCap" => {
                    if my_rank < 3 {
                        return fail("Chỉ Tông Chủ được nâng cấp.");
                    }
                    let view = packet(state, &s, &p.id);
                    if view["nangCap"]["du"] != true {
                        return fail("Chưa đủ điều kiện nâng cấp.");
                    }
                    let req = &rules(state)["NANG_CAP"][(s.cap + 1).to_string()];
                    s.quy -= req["linhThach"].as_i64().unwrap_or(0);
                    s.cap += 1;
                    let cap = s.cap;
                    add_history(
                        &mut s,
                        json!({"viec":"nang_cap","ai":p.name,"so":cap,"luc":now}),
                    );
                    json!({"ok":true,"cap":cap})
                }
                "sect.chat" => {
                    let text = payload
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .chars()
                        .map(|c| if c.is_control() { ' ' } else { c })
                        .take(200)
                        .collect::<String>()
                        .trim()
                        .to_string();
                    if text.is_empty() {
                        return fail("Chưa nhập lời nào.");
                    }
                    let previous = p
                        .save
                        .get("flags")
                        .and_then(|f| f.get("sect_chat_at"))
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    if previous + 1500 > now {
                        return fail("Nói chậm lại một chút.");
                    }
                    if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
                        p.save["flags"] = json!({});
                    }
                    p.save["flags"]["sect_chat_at"] = json!(now);
                    let message = json!({"op":"sect","act":"chat","id":p.id,"authorId":p.id,"name":p.name,"ten":p.name,"text":text,"luc":now});
                    let mut chat =
                        s.co.get("chat")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                    chat.push(message.clone());
                    if chat.len() > 60 {
                        chat.drain(..chat.len() - 60);
                    }
                    meta(&mut s)["chat"] = json!(chat);
                    json!({"ok":true,"chatLine":message})
                }
                _ => fail("Chức năng tông môn này chưa có bộ luật máy chủ tương ứng."),
            }
        }
    }
}

fn sect_memberships(state: &AppState) -> HashMap<String, String> {
    let mut memberships = HashMap::new();
    for sect in &state.sects {
        memberships.insert(sect.chu_id.clone(), sect.id.clone());
        for member in &sect.thanh_vien {
            memberships.insert(member_id(member).to_owned(), sect.id.clone());
        }
    }
    memberships
}

fn cancel_membership_task(save: &mut Value, sid: Option<&str>, now: i64) {
    let mut book = task_book_from_save(save, sid, now);
    // Leaving and then rejoining the same sect cannot revive an old mission.
    book["dang"] = Value::Null;
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    save["flags"]["sect_nv"] = book;
}

const RECEIPTS: &str = "sect_receipts";

fn sect_intent(cmd: &str, payload: &Value) -> Value {
    let mut args = payload.clone();
    if let Some(args) = args.as_object_mut() {
        for key in ["op", "cmd", "rid", "session", "sessionId"] {
            args.remove(key);
        }
    }
    json!({"cmd":cmd,"args":args})
}

fn cached_request(p: &OnlinePlayer, session: &str, rid: u64, intent: &Value) -> Option<Value> {
    let book = &p.save["flags"][RECEIPTS];
    if book["session"] != session {
        return None;
    }
    if let Some(receipt) = book["receipts"].get(rid.to_string()) {
        return Some(if receipt["intent"] == *intent {
            receipt["result"].clone()
        } else {
            fail("Mã yêu cầu đã dùng cho thao tác khác.")
        });
    }
    if book["lastRid"].as_u64().unwrap_or(0) >= rid {
        return Some(fail("Yêu cầu đã cũ; hãy mở lại bảng tông môn."));
    }
    None
}

fn remember_request(p: &mut OnlinePlayer, session: &str, rid: u64, intent: &Value, result: &Value) {
    if !p.save["flags"].is_object() {
        p.save["flags"] = json!({});
    }
    if p.save["flags"][RECEIPTS]["session"] != session {
        p.save["flags"][RECEIPTS] = json!({"session":session,"lastRid":0,"receipts":{}});
    }
    let book = &mut p.save["flags"][RECEIPTS];
    book["lastRid"] = json!(rid);
    book["receipts"][rid.to_string()] = json!({"intent":intent,"result":result});
    let receipts = book["receipts"].as_object_mut().unwrap();
    while receipts.len() > 64 {
        let Some(first) = receipts
            .keys()
            .min_by_key(|key| key.parse::<u64>().unwrap_or(0))
            .cloned()
        else {
            break;
        };
        receipts.remove(&first);
    }
}

pub(super) async fn handle(
    state: &Arc<AppState>,
    room: &Arc<tokio::sync::RwLock<MapRoom>>,
    id: &str,
    cmd: &str,
    payload: &Value,
) -> Option<Value> {
    let _guard = state.market_lock.lock().await;
    let invite_room = if cmd == "sect.moi" {
        payload
            .get("targetId")
            .and_then(Value::as_str)
            .and_then(|id| {
                state
                    .online_users
                    .get(id)
                    .map(|loc| format!("{}:{}", loc.0, loc.1))
            })
            .and_then(|key| state.rooms.get(&key).map(|room| room.value().clone()))
    } else {
        None
    };
    let invite_target = if let Some(target_room) = invite_room {
        let locked = target_room.read().await;
        payload
            .get("targetId")
            .and_then(Value::as_str)
            .and_then(|id| locked.players.get(id))
            .map(|p| json!({"id":p.id,"name":p.name,"save":p.save}))
    } else {
        None
    };
    let mut room_guard = room.write().await;
    let p = room_guard.players.get_mut(id)?;
    let mutating = !matches!(cmd, "sect.xem" | "sect.danhSach" | "sect.nv.xem");
    let previous_memberships = sect_memberships(state);
    let transport = if mutating {
        if let Some(session) = state.active_sessions.get(&p.user_id) {
            let Some(rid) = payload["rid"]
                .as_u64()
                .filter(|rid| *rid > 0 && *rid <= 9_007_199_254_740_991)
            else {
                return Some(fail("Mã yêu cầu tông môn không hợp lệ."));
            };
            Some((format!("{:x}", Sha256::digest(session.as_bytes())), rid))
        } else {
            None
        }
    } else {
        None
    };
    let intent = sect_intent(cmd, payload);
    let mut replayed = false;
    let mut committed_result = Value::Null;
    let mut result = if mutating {
        match state.transact_sect_accounts(p, |p, saves| {
            if let Some((session, rid)) = &transport {
                if let Some(mut result) = cached_request(p, session, *rid, &intent) {
                    replayed = true;
                    if result["nv"].is_object() {
                        result["nv"] = task_state(state, p);
                    }
                    return (result, false);
                }
            }
            let result = execute(state, p, cmd, payload, invite_target.as_ref(), saves);
            if result["ok"] != true {
                return (result, false);
            }
            let memberships = sect_memberships(state);
            let now = AppState::now_ms();
            for user in previous_memberships.keys().chain(memberships.keys()) {
                if previous_memberships.get(user) == memberships.get(user) {
                    continue;
                }
                let sid = memberships.get(user).map(String::as_str);
                if user == &p.user_id {
                    cancel_membership_task(&mut p.save, sid, now);
                } else if let Some(save) = saves.get_mut(user) {
                    cancel_membership_task(save, sid, now);
                }
            }
            if let Some((session, rid)) = &transport {
                remember_request(p, session, *rid, &intent, &result);
            }
            committed_result = result.clone();
            (result, true)
        }) {
            Ok(result) => result,
            Err(error) => {
                tracing::error!(%error, player_id = id, cmd, published = error.published, "Cannot commit sect operation");
                json!({"ok":false,"applied":error.published,"pending":error.published,
                    "why":if error.published {"Thao tác đã ghi nhận; đang đồng bộ lưu trữ. Hãy mở lại bảng tông môn."} else {"Chưa ghi nhận được thao tác tông môn. Hãy thử lại."},
                    "nv":task_state(state,p)})
            }
        }
    } else {
        execute(
            state,
            p,
            cmd,
            payload,
            invite_target.as_ref(),
            &mut HashMap::new(),
        )
    };
    let publish = mutating && (result["ok"] == true || result["applied"] == true);
    if publish {
        if cmd.starts_with("sect.nv.") && result["nv"].is_object() {
            send_to_player(p, &json!({"op":"sect","act":"nv","nv":result["nv"]}));
        }
        push_player_state(p, cmd, None);
    }
    drop(room_guard);
    if publish && !replayed {
        // Source-room locks are released before visiting other rooms. Updating
        // every online roster field also clears stale membership after kicks.
        let rooms: Vec<_> = state.rooms.iter().map(|r| r.value().clone()).collect();
        let chat = committed_result.get("chatLine");
        let sender_sect = member_sect(state, id);
        for room in rooms {
            let mut room = room.write().await;
            for p in room.players.values_mut() {
                let sid = member_sect(state, &p.id);
                let changed = p.sect_id != sid || previous_memberships.get(&p.id) != sid.as_ref();
                p.sect_id = sid.clone();
                p.sect_name = sid
                    .as_ref()
                    .and_then(|id| state.sects.get(id).map(|s| s.ten.clone()));
                if changed {
                    let book = state
                        .accounts
                        .get(&p.user_id)
                        .and_then(|account| account.save["flags"]["sect_nv"].as_object().cloned())
                        .map(Value::Object)
                        .unwrap_or_else(|| task_book(p, sid.as_deref(), AppState::now_ms()));
                    if !p.save["flags"].is_object() {
                        p.save["flags"] = json!({});
                    }
                    p.save["flags"]["sect_nv"] = book.clone();
                    send_to_player(
                        p,
                        &json!({"op":"sect","act":"nv","nv":task_packet(state,p,sid.as_deref(),&book)}),
                    );
                }
                if let Some(account) = state.accounts.get(&p.user_id) {
                    if let Some(until) = account
                        .save
                        .get("flags")
                        .and_then(|f| f.get("sect_ban_until"))
                        .and_then(Value::as_i64)
                    {
                        if !p.save.get("flags").map(Value::is_object).unwrap_or(false) {
                            p.save["flags"] = json!({});
                        }
                        p.save["flags"]["sect_ban_until"] = json!(until);
                    }
                }
                let view = sid.as_ref().and_then(|sid| {
                    state
                        .sects
                        .get(sid)
                        .map(|s| packet(state, s.value(), &p.id))
                });
                if changed || sid == sender_sect || p.id == id {
                    send_to_player(p, &json!({"op":"sect","act":"state","tong":view}));
                }
                if sid.is_some() && sid == sender_sect {
                    if let Some(chat) = chat {
                        send_to_player(p, chat);
                    }
                }
                if committed_result.get("inviteTarget").and_then(Value::as_str) == Some(&p.id) {
                    if let Some(invite) = committed_result.get("inviteLine") {
                        send_to_player(p, invite);
                    }
                }
            }
        }
    }
    // The chat event has already been delivered through the sect channel.
    if let Some(o) = result.as_object_mut() {
        o.remove("chatLine");
        o.remove("inviteLine");
        o.remove("inviteTarget");
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::ServerConfig, state::test_support};

    async fn player(
        state: &Arc<AppState>,
        name: &str,
        map: &str,
    ) -> (
        Arc<tokio::sync::RwLock<MapRoom>>,
        String,
        tokio::sync::mpsc::UnboundedReceiver<String>,
    ) {
        let account = state.create_or_get_guest(name, &ServerConfig::default());
        let mut p = test_support::player(state);
        p.id = account.user_id.clone();
        p.user_id = account.user_id.clone();
        p.name = name.into();
        p.map_id = map.into();
        p.save["realm"] = json!("luyen_khi_7");
        p.save["bag"] = json!({"tong_mon_lenh":1});
        p.save["stones"] = json!(1000);
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        p.tx = tx;
        let id = p.id.clone();
        let room = state.get_or_create_room(map, 1);
        state.online_users.insert(id.clone(), (map.into(), 1));
        room.write().await.players.insert(id.clone(), p);
        (room, id, rx)
    }

    #[tokio::test]
    async fn expelled_player_search_preserves_the_join_ban_and_clears_it_on_expiry() {
        let (state, leader_room, leader, sid) = mission_player().await;
        let (student_room, student, _rx) = player(&state, "Expelled", "tan_vien").await;
        let applied = handle(
            &state,
            &student_room,
            &student,
            "sect.xinVao",
            &json!({"sectId":sid}),
        )
        .await
        .unwrap();
        assert_eq!(applied["ok"], true);
        let application = state.sects.get(&sid).unwrap().don_xin[0]["id"].clone();
        for (command, payload) in [
            ("sect.duyet", json!({"donId":application,"nhan":true})),
            ("sect.duoi", json!({"targetId":student})),
        ] {
            assert_eq!(
                handle(&state, &leader_room, &leader, command, &payload)
                    .await
                    .unwrap()["ok"],
                true
            );
        }
        let saved = state.accounts.get(&student).unwrap().save.clone();
        let until = saved["flags"]["sect_ban_until"].as_i64().unwrap();
        assert!(until > AppState::now_ms());
        for command in ["sect.xem", "sect.danhSach"] {
            let view = handle(&state, &student_room, &student, command, &json!({}))
                .await
                .unwrap();
            assert_eq!(view["ok"], true);
            assert_eq!(
                view["camDen"], until,
                "{command} must keep the join countdown"
            );
            if command == "sect.danhSach" {
                assert_eq!(view["ds"][0]["id"], sid);
            }
        }
        assert_eq!(
            handle(
                &state,
                &student_room,
                &student,
                "sect.xinVao",
                &json!({"sectId":sid})
            )
            .await
            .unwrap()["ok"],
            false,
            "the countdown must reflect the enforced admission rule"
        );
        assert_eq!(state.accounts.get(&student).unwrap().save, saved);
        {
            let mut room = student_room.write().await;
            let player = room.players.get_mut(&student).unwrap();
            assert_eq!(ban_until(player, until - 1), Some(until));
            assert_eq!(ban_until(player, until), None);
            player.save["flags"]["sect_ban_until"] = json!(AppState::now_ms() - 1);
        }
        for command in ["sect.xem", "sect.danhSach"] {
            let view = handle(&state, &student_room, &student, command, &json!({}))
                .await
                .unwrap();
            assert!(
                view["camDen"].is_null(),
                "expired bans must leave the search usable"
            );
        }
        assert_eq!(state.accounts.get(&student).unwrap().save, saved);
    }

    #[tokio::test]
    async fn activity_history_packets_describe_results_without_changing_saved_events() {
        let (state, room, leader, sid) = mission_player().await;
        let cases = [
            (
                json!({"viec":"tmc","kq":"thang","dich":"Thanh Son","diem":3,"so":10_000}),
                "Tông Môn Chiến: thắng Thanh Son (+3 điểm), quỹ +10.000 Linh Thạch.",
            ),
            (
                json!({"viec":"tmc","kq":"thua","dich":"Thanh Son","diem":0}),
                "Tông Môn Chiến: thua Thanh Son (+0 điểm).",
            ),
            (
                json!({"viec":"tmc","kq":"hoa","diem":1,"so":5_000}),
                "Tông Môn Chiến: hoà đối thủ (+1 điểm), quỹ +5.000 Linh Thạch.",
            ),
            (
                json!({"viec":"phong_dia","kq":"ghi","ai":"Minh","khu":4}),
                "Phong Địa: Minh ghi danh Khu 4.",
            ),
            (
                json!({"viec":"phong_dia","kq":"ghi","khu":4}),
                "Phong Địa: trưởng lão ghi danh Khu 4.",
            ),
            (
                json!({"viec":"phong_dia","kq":"huy","khu":4}),
                "Phong Địa: rút Khu 4, hoàn cọc.",
            ),
            (
                json!({"viec":"phong_dia","kq":"thang","khu":4}),
                "Phong Địa: giành được Khu 4.",
            ),
            (
                json!({"viec":"phong_dia","kq":"thua","khu":4,"so":125_000}),
                "Phong Địa: thua Khu 4, hoàn 125.000 Linh Thạch.",
            ),
            (
                json!({"viec":"tran_mach","kq":"mat","dich":"Thanh Son"}),
                "Trụ Trấn Mạch: mất trụ vào tay Thanh Son.",
            ),
            (
                json!({"viec":"tran_mach","kq":"mat"}),
                "Trụ Trấn Mạch: mất trụ vào tay tông khác.",
            ),
            (
                json!({"viec":"tran_mach","kq":"het_han"}),
                "Trụ Trấn Mạch: giữ đủ 48 giờ, trụ về vô chủ.",
            ),
            (
                json!({"viec":"tran_mach","kq":"chiem","dich":"Thanh Son"}),
                "Trụ Trấn Mạch: chiếm trụ từ Thanh Son.",
            ),
            (
                json!({"viec":"tran_mach","kq":"chiem"}),
                "Trụ Trấn Mạch: chiếm trụ.",
            ),
            (
                json!({"viec":"linh_thu","kq":"thang","dich":"Thanh Son","diem":600,"diemDich":420,"so":50_000}),
                "Tranh Đoạt Linh Thụ: thắng Thanh Son 600 – 420, quỹ +50.000 Linh Thạch.",
            ),
            (
                json!({"viec":"linh_thu","kq":"thua","diem":420,"diemDich":600}),
                "Tranh Đoạt Linh Thụ: thua đối thủ 420 – 600.",
            ),
            (
                json!({"viec":"linh_thu","kq":"hoa","diem":420,"diemDich":420}),
                "Tranh Đoạt Linh Thụ: hoà đối thủ 420 – 420.",
            ),
            (
                json!({"viec":"lam_lang","kq":"thang","so":3}),
                "Bí Cảnh Lãm Làng: giữ trọn Linh Mạch (3 đồng môn).",
            ),
            (
                json!({"viec":"lam_lang","kq":"thua"}),
                "Bí Cảnh Lãm Làng: thất thủ.",
            ),
            (json!({"viec":"future_event"}), "Một việc của tông môn."),
        ];
        let events: Vec<_> = cases.iter().map(|(event, _)| event.clone()).collect();
        state.sects.get_mut(&sid).unwrap().co["lichSu"] = json!(events);

        let view = handle(&state, &room, &leader, "sect.xem", &json!({}))
            .await
            .unwrap();

        let rows = view["tong"]["lichSu"].as_array().unwrap();
        assert_eq!(rows.len(), cases.len());
        for (row, (event, expected)) in rows.iter().zip(cases) {
            assert_eq!(row["text"], expected, "{event}");
            let mut original = row.clone();
            original.as_object_mut().unwrap().remove("text");
            assert_eq!(
                original, event,
                "history projection must preserve event metadata"
            );
        }
        assert_eq!(state.sects.get(&sid).unwrap().co["lichSu"], json!(events));
    }

    #[tokio::test]
    async fn public_sect_creation_and_donation_rules_match_the_displayed_state() {
        let state = test_support::state();
        let (room, id, _rx) = player(&state, "Leader", "thanh_truc_lam").await;
        let outside = handle(&state, &room, &id, "sect.xem", &json!({}))
            .await
            .unwrap();
        assert_eq!(outside["lap"]["du"], true);
        assert_eq!(outside["lap"]["gia"], json!({"linhThach":0,"lenh":1}));
        let created = handle(
            &state,
            &room,
            &id,
            "sect.lap",
            &json!({"ten":"Thanh Van","phe":"chinh_dao","bieuTuong":"kiem","slogan":"Dong tam"}),
        )
        .await
        .unwrap();
        assert_eq!(created["ok"], true);
        let sid = created["tong"]["id"].as_str().unwrap();
        let locked = room.read().await;
        let p = &locked.players[&id];
        assert_eq!(p.save["stones"], 1000);
        assert_eq!(bag_item_count(&p.save, "tong_mon_lenh"), 0);
        drop(locked);
        assert_eq!(created["tong"]["chucCuaToi"], "tong_chu");
        assert_eq!(created["tong"]["thanhVien"].as_array().unwrap().len(), 1);
        assert_eq!(created["tong"]["quy"]["linhThach"], 0);
        assert!(created["tong"]["nangCap"]["dong"].is_array());
        assert_eq!(
            handle(&state, &room, &id, "sect.dongGop", &json!({"linhThach":99}))
                .await
                .unwrap()["ok"],
            false
        );
        let given = handle(
            &state,
            &room,
            &id,
            "sect.dongGop",
            &json!({"linhThach":250}),
        )
        .await
        .unwrap();
        assert_eq!(given["linhThach"], 200);
        assert_eq!(given["congHien"], 2);
        assert_eq!(given["kinhNghiem"], 4);
        assert_eq!(room.read().await.players[&id].save["stones"], 800);
        let record = state.sects.get(sid).unwrap();
        assert_eq!(record.quy, 200);
        assert_eq!(record.co["kinhNghiem"], 4);
    }

    #[tokio::test]
    async fn membership_approval_roles_and_chat_reach_players_in_other_rooms() {
        let state = test_support::state();
        let (leader_room, leader, _rx) = player(&state, "Owner", "thanh_truc_lam").await;
        let (student_room, student, mut student_rx) = player(&state, "Student", "tan_vien").await;
        let created = handle(
            &state,
            &leader_room,
            &leader,
            "sect.lap",
            &json!({"ten":"Thanh Son","phe":"chinh_dao","bieuTuong":"son"}),
        )
        .await
        .unwrap();
        let sid = created["tong"]["id"].as_str().unwrap();
        assert_eq!(
            handle(
                &state,
                &student_room,
                &student,
                "sect.xinVao",
                &json!({"sectId":sid})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let application = state.sects.get(sid).unwrap().don_xin[0]["id"].clone();
        assert_eq!(
            handle(
                &state,
                &leader_room,
                &leader,
                "sect.duyet",
                &json!({"donId":application,"nhan":true})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            student_room.read().await.players[&student]
                .sect_id
                .as_deref(),
            Some(sid)
        );
        assert_eq!(
            handle(
                &state,
                &student_room,
                &student,
                "sect.sua",
                &json!({"slogan":"No"})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &leader_room,
                &leader,
                "sect.phong",
                &json!({"targetId":student})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let view = handle(&state, &student_room, &student, "sect.xem", &json!({}))
            .await
            .unwrap();
        assert_eq!(view["tong"]["chucCuaToi"], "truong_lao");
        assert_eq!(
            handle(
                &state,
                &leader_room,
                &leader,
                "sect.chat",
                &json!({"text":"Dong mon"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let mut received = false;
        while let Ok(raw) = student_rx.try_recv() {
            let packet: Value = serde_json::from_str(&raw).unwrap();
            if packet["op"] == "sect" && packet["act"] == "chat" && packet["text"] == "Dong mon" {
                received = true;
            }
        }
        assert!(received);
        assert_eq!(
            handle(
                &state,
                &leader_room,
                &leader,
                "sect.chat",
                &json!({"text":"too fast"})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &leader_room,
                &leader,
                "sect.nhuong",
                &json!({"targetId":student})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(state.sects.get(sid).unwrap().chu_id, student);
        assert_eq!(
            handle(
                &state,
                &leader_room,
                &leader,
                "sect.giaiTan",
                &json!({"xacNhan":true})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &student_room,
                &student,
                "sect.giaiTan",
                &json!({"xacNhan":true})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert!(state.sects.is_empty());
        assert!(leader_room.read().await.players[&leader].sect_id.is_none());
    }

    #[tokio::test]
    async fn failed_joins_and_duplicate_name_emblem_leave_tokens_untouched() {
        let state = test_support::state();
        let (a, first, _) = player(&state, "One", "thanh_truc_lam").await;
        let (b, second, _) = player(&state, "Two", "tan_vien").await;
        let created = handle(
            &state,
            &a,
            &first,
            "sect.lap",
            &json!({"ten":"Thanh Van","phe":"chinh_dao","bieuTuong":"kiem"}),
        )
        .await
        .unwrap();
        let sid = created["tong"]["id"].as_str().unwrap();
        for request in [
            json!({"ten":"Thanh Van","phe":"ma_dao","bieuTuong":"son"}),
            json!({"ten":"Thanh Son","phe":"chinh_dao","bieuTuong":"kiem"}),
            json!({"ten":"admin","phe":"chinh_dao","bieuTuong":"son"}),
        ] {
            assert_eq!(
                handle(&state, &b, &second, "sect.lap", &request)
                    .await
                    .unwrap()["ok"],
                false
            );
            assert_eq!(
                bag_item_count(&b.read().await.players[&second].save, "tong_mon_lenh"),
                1
            );
        }
        assert_eq!(
            handle(&state, &b, &second, "sect.xinVao", &json!({"sectId":sid}))
                .await
                .unwrap()["ok"],
            true
        );
        assert_eq!(
            handle(&state, &b, &second, "sect.xinVao", &json!({"sectId":sid}))
                .await
                .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(&state, &b, &second, "sect.huyDon", &json!({}))
                .await
                .unwrap()["ok"],
            true
        );
        assert!(state.sects.get(sid).unwrap().don_xin.is_empty());
    }

    #[tokio::test]
    async fn invitations_require_authority_and_only_the_recipient_can_answer() {
        let state = test_support::state();
        let (a, leader, _) = player(&state, "Leader", "thanh_truc_lam").await;
        let (b, student, mut rx) = player(&state, "Student", "tan_vien").await;
        let (c, stranger, _) = player(&state, "Stranger", "duoc_vien").await;
        let created = handle(
            &state,
            &a,
            &leader,
            "sect.lap",
            &json!({"ten":"Thanh Van","phe":"chinh_dao","bieuTuong":"kiem"}),
        )
        .await
        .unwrap();
        let sid = created["tong"]["id"].as_str().unwrap();
        assert_eq!(
            handle(
                &state,
                &b,
                &student,
                "sect.moi",
                &json!({"targetId":stranger})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(&state, &a, &leader, "sect.moi", &json!({"targetId":leader}))
                .await
                .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &a,
                &leader,
                "sect.moi",
                &json!({"targetId":student})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let pending = pending_invites(&state, &student);
        assert_eq!(pending.len(), 1);
        let invite = pending[0]["moiId"].clone();
        assert_eq!(pending[0]["tuTen"], "Leader");
        assert_eq!(pending[0]["tongTen"], "Thanh Van");
        assert!(pending[0]["hetHan"].as_i64().unwrap() > AppState::now_ms());
        let mut delivered = false;
        while let Ok(raw) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&raw).unwrap();
            if packet["op"] == "sect" && packet["act"] == "invite" && packet["moiId"] == invite {
                delivered = true;
            }
        }
        assert!(delivered);
        assert_eq!(
            handle(
                &state,
                &a,
                &leader,
                "sect.moi",
                &json!({"targetId":student})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &c,
                &stranger,
                "sect.traLoiMoi",
                &json!({"moiId":invite,"dong":true})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &b,
                &student,
                "sect.traLoiMoi",
                &json!({"moiId":invite,"dong":true})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            b.read().await.players[&student].sect_id.as_deref(),
            Some(sid)
        );
        assert_eq!(state.sects.get(sid).unwrap().thanh_vien.len(), 2);
        assert!(pending_invites(&state, &student).is_empty());
        assert_eq!(
            handle(
                &state,
                &b,
                &student,
                "sect.traLoiMoi",
                &json!({"moiId":invite,"dong":true})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(state.sects.get(sid).unwrap().thanh_vien.len(), 2);
        assert_eq!(
            handle(
                &state,
                &b,
                &student,
                "sect.moi",
                &json!({"targetId":stranger})
            )
            .await
            .unwrap()["ok"],
            false
        );
    }

    #[tokio::test]
    async fn declining_invites_keeps_the_cooldown_and_expired_invites_do_not_join() {
        let state = test_support::state();
        let (a, leader, _) = player(&state, "Leader", "thanh_truc_lam").await;
        let (b, student, _) = player(&state, "Student", "tan_vien").await;
        let created = handle(
            &state,
            &a,
            &leader,
            "sect.lap",
            &json!({"ten":"Thanh Van","phe":"chinh_dao","bieuTuong":"kiem"}),
        )
        .await
        .unwrap();
        let sid = created["tong"]["id"].as_str().unwrap();
        assert_eq!(
            handle(
                &state,
                &a,
                &leader,
                "sect.moi",
                &json!({"targetId":student})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let id = pending_invites(&state, &student)[0]["moiId"].clone();
        assert_eq!(
            handle(
                &state,
                &b,
                &student,
                "sect.traLoiMoi",
                &json!({"moiId":id,"dong":false})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            handle(
                &state,
                &a,
                &leader,
                "sect.moi",
                &json!({"targetId":student})
            )
            .await
            .unwrap()["ok"],
            false
        );
        state.sects.get_mut(sid).unwrap().co["moiHoi"][&student] = json!(0);
        assert_eq!(
            handle(
                &state,
                &a,
                &leader,
                "sect.moi",
                &json!({"targetId":student})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let id = pending_invites(&state, &student)[0]["moiId"].clone();
        state.sects.get_mut(sid).unwrap().co["moi"][0]["hetHan"] = json!(AppState::now_ms() - 1);
        assert_eq!(
            handle(
                &state,
                &b,
                &student,
                "sect.traLoiMoi",
                &json!({"moiId":id,"dong":true})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert!(pending_invites(&state, &student).is_empty());
        assert!(b.read().await.players[&student].sect_id.is_none());
    }

    async fn mission_player() -> (
        Arc<AppState>,
        Arc<tokio::sync::RwLock<MapRoom>>,
        String,
        String,
    ) {
        let state = test_support::state();
        let (room, id, _) = player(&state, "Leader", "bat_quai_thach_phan").await;
        let created = handle(
            &state,
            &room,
            &id,
            "sect.lap",
            &json!({"ten":"Thanh Van","phe":"chinh_dao","bieuTuong":"kiem"}),
        )
        .await
        .unwrap();
        assert_eq!(created["ok"], true);
        let sid = created["tong"]["id"].as_str().unwrap().to_string();
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut(&id).unwrap();
            p.x = 432.0;
            p.y = 608.0;
        }
        (state, room, id, sid)
    }

    #[tokio::test]
    async fn mission_materials_rewards_and_request_receipts_are_authoritative() {
        let (state, room, id, sid) = mission_player().await;
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut(&id).unwrap();
            p.save["bag"] = json!({"yeu_cot":70,"doc_dang_doc_dich":29,"nam_linh_chi":10,"phong_linh_thao":20,"linh_ngu":10});
        }
        let accepted = handle(&state, &room, &id, "sect.nv.nhan", &json!({"id":"yeu_cot"}))
            .await
            .unwrap();
        assert_eq!(accepted["ok"], true);
        assert_eq!(accepted["nv"]["dang"]["co"], 99);
        let failed = handle(
            &state,
            &room,
            &id,
            "sect.nv.nop",
            &json!({"requestId":"one","co":100}),
        )
        .await
        .unwrap();
        assert_eq!(failed["ok"], false);
        assert_eq!(
            bag_item_count(&room.read().await.players[&id].save, "yeu_cot"),
            70
        );
        room.write().await.players.get_mut(&id).unwrap().save["bag"]["doc_dang_doc_dich"] =
            json!(30);
        let completed = handle(
            &state,
            &room,
            &id,
            "sect.nv.nop",
            &json!({"requestId":"one"}),
        )
        .await
        .unwrap();
        assert_eq!(completed["ok"], true);
        assert_eq!(completed["congHien"], 25);
        assert_eq!(completed["kinhNghiem"], 50);
        assert_eq!(completed["chienHuan"], 1);
        assert_eq!(completed["nv"]["soXong"], 1);
        assert_eq!(
            bag_item_count(&room.read().await.players[&id].save, "yeu_cot"),
            0
        );
        assert_eq!(
            bag_item_count(&room.read().await.players[&id].save, "doc_dang_doc_dich"),
            0
        );
        assert_eq!(
            handle(&state, &room, &id, "sect.nv.nhan", &json!({"id":"yeu_cot"}))
                .await
                .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nhan",
                &json!({"id":"linh_chi"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        let retry = handle(
            &state,
            &room,
            &id,
            "sect.nv.nop",
            &json!({"requestId":"one"}),
        )
        .await
        .unwrap();
        assert_eq!(retry["ok"], true);
        assert_eq!(retry["nv"]["dang"]["id"], "linh_chi");
        assert_eq!(
            bag_item_count(&room.read().await.players[&id].save, "nam_linh_chi"),
            10
        );
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nop",
                &json!({"requestId":"two"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nhan",
                &json!({"id":"phong_linh"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nop",
                &json!({"requestId":"three"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nhan",
                &json!({"id":"ca_linh_thu"})
            )
            .await
            .unwrap()["ok"],
            false
        );
        let locked = room.read().await;
        let p = &locked.players[&id];
        assert_eq!(p.save["stones"], 1000);
        assert_eq!(bag_item_count(&p.save, "chien_huan"), 3);
        assert_eq!(
            p.save["flags"]["sect_nv"]["xong"]
                .as_object()
                .unwrap()
                .len(),
            3
        );
        let record = state.sects.get(&sid).unwrap();
        assert_eq!(record.quy, 0);
        assert_eq!(record.co["congHien"], 60);
        assert_eq!(record.co["kinhNghiem"], 120);
        assert_eq!(record.thanh_vien[0]["congHien"], 60);
        let view = packet(&state, &record, &id);
        assert!(view["lichSu"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v["text"].as_str().map(|s| !s.is_empty()).unwrap_or(false)));
    }

    #[tokio::test]
    async fn kill_mission_uses_new_server_kills_and_day_rollover_preserves_active_work() {
        let (state, room, id, sid) = mission_player().await;
        room.write().await.players.get_mut(&id).unwrap().save["totalKills"] = json!(10_000);
        assert_eq!(
            handle(&state, &room, &id, "sect.nv.chatCay", &json!({"co":5}))
                .await
                .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nhan",
                &json!({"id":"to_doi_huyet_sac"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            handle(&state, &room, &id, "sect.nv.bo", &json!({}))
                .await
                .unwrap()["ok"],
            true
        );
        let accepted = handle(
            &state,
            &room,
            &id,
            "sect.nv.nhan",
            &json!({"id":"tru_yeu","co":3000}),
        )
        .await
        .unwrap();
        assert_eq!(accepted["nv"]["dang"]["co"], 0);
        room.write().await.players.get_mut(&id).unwrap().save["totalKills"] = json!(12_999);
        assert_eq!(
            handle(&state, &room, &id, "sect.nv.nop", &json!({"co":3000}))
                .await
                .unwrap()["ok"],
            false
        );
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut(&id).unwrap();
            p.save["totalKills"] = json!(13_000);
            p.save["flags"]["sect_nv"]["xong"]["linh_chi"] = json!(true);
            let next = task_book(p, Some(&sid), AppState::now_ms() + 86_400_000);
            assert!(next["xong"].as_object().unwrap().is_empty());
            assert_eq!(next["dang"]["id"], "tru_yeu");
            assert_eq!(
                task_progress(p, &rules(&state)["NHIEM_VU"]["tru_yeu"], &next["dang"]),
                3000
            );
            p.x = 0.0;
        }
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nop",
                &json!({"requestId":"kill"})
            )
            .await
            .unwrap()["ok"],
            false
        );
        room.write().await.players.get_mut(&id).unwrap().x = 432.0;
        let completed = handle(
            &state,
            &room,
            &id,
            "sect.nv.nop",
            &json!({"requestId":"kill"}),
        )
        .await
        .unwrap();
        assert_eq!(completed["ok"], true);
        assert_eq!(completed["congHien"], 40);
        assert_eq!(completed["kinhNghiem"], 80);
        assert_eq!(
            bag_item_count(&room.read().await.players[&id].save, "chien_huan"),
            2
        );
    }

    #[tokio::test]
    async fn chopping_mission_checks_real_tree_persists_progress_and_rewards_once() {
        let (state, room, id, sid) = mission_player().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        room.write().await.players.get_mut(&id).unwrap().tx = tx;
        let accepted = handle(
            &state,
            &room,
            &id,
            "sect.nv.nhan",
            &json!({"id":"chat_cay","co":5}),
        )
        .await
        .unwrap();
        assert_eq!(accepted["ok"], true);
        assert_eq!(accepted["nv"]["dang"]["co"], 0);
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.chatCay",
                &json!({"map":"duoc_vien","co":5})
            )
            .await
            .unwrap()["ok"],
            false
        );

        let forest = state.get_or_create_room("duoc_vien", 1);
        let mut p = room.write().await.players.remove(&id).unwrap();
        p.map_id = "duoc_vien".into();
        p.x = 34.5 * 32.0;
        p.y = 25.5 * 32.0;
        p.save["flags"]["sect_nv"]["dang"]["nhanLuc"] =
            json!(AppState::now_ms() - SECT_CHOP_INTERVAL_MS);
        forest.write().await.players.insert(id.clone(), p);
        state
            .online_users
            .insert(id.clone(), ("duoc_vien".into(), 1));
        for count in 1..=5 {
            if count > 1 {
                forest.write().await.players.get_mut(&id).unwrap().save["flags"]["sect_nv"]
                    ["dang"]["chatCayLuc"] = json!(AppState::now_ms() - SECT_CHOP_INTERVAL_MS);
            }
            let result = handle(
                &state,
                &forest,
                &id,
                "sect.nv.chatCay",
                &json!({"co":9999,"n":9999}),
            )
            .await
            .unwrap();
            assert_eq!(result["ok"], true);
            assert_eq!(result["nv"]["dang"]["co"], count);
            let mut live_progress = false;
            while let Ok(message) = rx.try_recv() {
                let packet: Value = serde_json::from_str(&message).unwrap();
                live_progress |= packet["op"] == "sect"
                    && packet["act"] == "nv"
                    && packet["nv"]["dang"]["co"] == count;
            }
            assert!(live_progress, "the public tracker needs its sect/nv event");
            assert_eq!(
                state.accounts.get(&id).unwrap().save["flags"]["sect_nv"]["dang"]["co"],
                count
            );
            let before = forest.read().await.players[&id].save.clone();
            let cooldown_result = {
                let mut room = forest.write().await;
                let player = room.players.get_mut(&id).unwrap();
                let previous = player.save["flags"]["sect_nv"]["dang"]["chatCayLuc"]
                    .as_i64()
                    .unwrap();
                // Persistence latency must not advance this cooldown assertion.
                execute_task(
                    &state,
                    player,
                    Some(&sid),
                    "sect.nv.chatCay",
                    &json!({}),
                    previous + SECT_CHOP_INTERVAL_MS - 1,
                )
            };
            assert_eq!(cooldown_result["ok"], false);
            assert_eq!(forest.read().await.players[&id].save, before);
        }
        assert_eq!(
            bag_item_count(&forest.read().await.players[&id].save, "chien_huan"),
            0
        );
        assert_eq!(
            handle(&state, &forest, &id, "sect.nv.nop", &json!({}))
                .await
                .unwrap()["ok"],
            false
        );

        let mut p = forest.write().await.players.remove(&id).unwrap();
        p.map_id = "bat_quai_thach_phan".into();
        p.x = 432.0;
        p.y = 608.0;
        room.write().await.players.insert(id.clone(), p);
        state
            .online_users
            .insert(id.clone(), ("bat_quai_thach_phan".into(), 1));
        let completed = handle(
            &state,
            &room,
            &id,
            "sect.nv.nop",
            &json!({"requestId":"wood-done"}),
        )
        .await
        .unwrap();
        assert_eq!(completed["ok"], true);
        assert_eq!(completed["congHien"], 15);
        assert_eq!(completed["kinhNghiem"], 30);
        assert_eq!(completed["chienHuan"], 1);
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nop",
                &json!({"requestId":"wood-done"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            bag_item_count(&room.read().await.players[&id].save, "chien_huan"),
            1
        );
        assert_eq!(state.sects.get(&sid).unwrap().co["congHien"], 15);
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nhan",
                &json!({"id":"chat_cay"})
            )
            .await
            .unwrap()["ok"],
            false
        );
    }

    #[tokio::test]
    async fn chopping_mission_rejects_dead_remote_invalid_and_too_fast_actions() {
        let (state, room, id, sid) = mission_player().await;
        let now = AppState::now_ms();
        let mut locked = room.write().await;
        let p = locked.players.get_mut(&id).unwrap();
        assert_eq!(
            execute_task(
                &state,
                p,
                Some(&sid),
                "sect.nv.nhan",
                &json!({"id":"chat_cay"}),
                now
            )["ok"],
            true
        );
        p.map_id = "duoc_vien".into();
        p.x = 34.5 * 32.0;
        p.y = 25.5 * 32.0;
        let initial = p.save.clone();
        assert_eq!(
            execute_task(
                &state,
                p,
                Some(&sid),
                "sect.nv.chatCay",
                &json!({}),
                now + 679
            )["ok"],
            false
        );
        for case in 0..5 {
            p.x = 34.5 * 32.0;
            p.hp = 10.0;
            p.downed = false;
            p.map_id = "duoc_vien".into();
            match case {
                0 => p.x = 0.0,
                1 => p.x = f64::NAN,
                2 => p.hp = 0.0,
                3 => p.downed = true,
                _ => p.map_id = "tan_vien".into(),
            }
            assert_eq!(
                execute_task(
                    &state,
                    p,
                    Some(&sid),
                    "sect.nv.chatCay",
                    &json!({"co":5}),
                    now + 680
                )["ok"],
                false
            );
            assert_eq!(p.save, initial);
        }
        p.map_id = "duoc_vien".into();
        assert_eq!(
            execute_task(
                &state,
                p,
                Some(&sid),
                "sect.nv.chatCay",
                &json!({}),
                now + 680
            )["nv"]["dang"]["co"],
            1
        );
        assert_eq!(
            execute_task(
                &state,
                p,
                Some("another-sect"),
                "sect.nv.chatCay",
                &json!({}),
                now + 1360
            )["ok"],
            false
        );
        let next = task_book(p, Some(&sid), now + 86_400_000);
        assert_eq!(next["dang"]["co"], 1);
    }

    #[tokio::test]
    async fn task_payout_sql_commit_restarts_and_replays_once() {
        for _domain in ["accounts", "sects"] {
            let (state, room, id, sid) = mission_player().await;
            room.write().await.players.get_mut(&id).unwrap().save["bag"] =
                json!({"nam_linh_chi":10});
            assert_eq!(
                handle(
                    &state,
                    &room,
                    &id,
                    "sect.nv.nhan",
                    &json!({"id":"linh_chi"})
                )
                .await
                .unwrap()["ok"],
                true
            );
            state.accounts.get_mut(&id).unwrap().token = "rotated-before-task".into();
            let result = handle(
                &state,
                &room,
                &id,
                "sect.nv.nop",
                &json!({"requestId":"durable-task"}),
            )
            .await
            .unwrap();
            assert_eq!(
                result["ok"], true,
                "SQL commits the account and sect reward together"
            );
            assert_eq!(state.sects.get(&sid).unwrap().co["congHien"], 15);
            assert_eq!(
                bag_item_count(&room.read().await.players[&id].save, "chien_huan"),
                1
            );
            // No autosave or successful replay before restart: recovery alone
            // must materialize the task book, inventory and sect reward.
            let restarted = crate::state::test_support::restart(&state);
            let mut p = room.read().await.players[&id].clone();
            {
                let saved = restarted.accounts.get(&id).unwrap();
                assert_eq!(saved.token, "rotated-before-task");
                assert_eq!(saved.save["flags"]["sect_nv"]["xong"]["linh_chi"], true);
                assert_eq!(
                    saved.save["flags"]["sect_nv"]["requests"]["durable-task"]["ok"],
                    true
                );
                assert_eq!(bag_item_count(&saved.save, "nam_linh_chi"), 0);
                assert_eq!(bag_item_count(&saved.save, "chien_huan"), 1);
                p.save = saved.save.clone();
            }
            let new_room = restarted.get_or_create_room(&p.map_id, p.khu);
            restarted
                .online_users
                .insert(id.clone(), (p.map_id.clone(), p.khu));
            new_room.write().await.players.insert(id.clone(), p);
            assert_eq!(
                handle(
                    &restarted,
                    &new_room,
                    &id,
                    "sect.nv.nop",
                    &json!({"requestId":"durable-task"})
                )
                .await
                .unwrap()["ok"],
                true
            );
            assert_eq!(
                handle(&restarted, &new_room, &id, "sect.nv.nop", &json!({}))
                    .await
                    .unwrap()["ok"],
                false
            );
            assert_eq!(
                bag_item_count(&new_room.read().await.players[&id].save, "chien_huan"),
                1
            );
            let sect = restarted.sects.get(&sid).unwrap();
            assert_eq!(sect.co["congHien"], 15);
            assert_eq!(sect.co["kinhNghiem"], 30);
            assert_eq!(sect.thanh_vien[0]["congHien"], 15);
            assert_eq!(
                sect.co["lichSu"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|v| v["viec"] == "nhiem_vu")
                    .count(),
                1
            );
        }
    }

    #[tokio::test]
    async fn task_payout_recovery_failure_never_sends_success_or_consumes_materials() {
        let (state, room, id, sid) = mission_player().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        {
            let mut room = room.write().await;
            let p = room.players.get_mut(&id).unwrap();
            p.tx = tx;
            p.save["bag"] = json!({"nam_linh_chi":10});
        }
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nhan",
                &json!({"id":"linh_chi"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        while rx.try_recv().is_ok() {}
        let before = room.read().await.players[&id].save.clone();
        crate::state::test_support::fail_writes(&state, true);
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nop",
                &json!({"requestId":"not-committed"})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(room.read().await.players[&id].save, before);
        assert_eq!(
            state
                .sects
                .get(&sid)
                .unwrap()
                .co
                .get("congHien")
                .and_then(Value::as_i64)
                .unwrap_or(0),
            0
        );
        assert!(
            rx.try_recv().is_err(),
            "failed persistence must not emit success/state packets"
        );
        crate::state::test_support::fail_writes(&state, false);
        assert_eq!(
            handle(
                &state,
                &room,
                &id,
                "sect.nv.nop",
                &json!({"requestId":"not-committed"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        assert_eq!(
            bag_item_count(&room.read().await.players[&id].save, "chien_huan"),
            1
        );
    }

    #[tokio::test]
    async fn sect_mutations_roll_back_sql_failure_before_sending_events() {
        let state = test_support::state();
        let (room, leader, mut rx) = player(&state, "Leader", "bat_quai_thach_phan").await;
        let (student_room, student, mut student_rx) = player(&state, "Student", "tan_vien").await;
        let creation = json!({"ten":"Thanh Van","phe":"chinh_dao","bieuTuong":"kiem"});
        test_support::fail_writes(&state, true);
        assert_eq!(
            handle(&state, &room, &leader, "sect.lap", &creation)
                .await
                .unwrap()["ok"],
            false
        );
        assert!(state.sects.is_empty());
        assert_eq!(
            bag_item_count(&room.read().await.players[&leader].save, "tong_mon_lenh"),
            1
        );
        assert!(rx.try_recv().is_err());
        test_support::fail_writes(&state, false);
        let created = handle(&state, &room, &leader, "sect.lap", &creation)
            .await
            .unwrap();
        assert_eq!(created["ok"], true);
        let sid = created["tong"]["id"].as_str().unwrap().to_owned();
        {
            let mut locked = room.write().await;
            let p = locked.players.get_mut(&leader).unwrap();
            p.x = 432.0;
            p.y = 608.0;
            p.save["stones"] = json!(20_000);
        }
        while rx.try_recv().is_ok() {}
        while student_rx.try_recv().is_ok() {}
        test_support::fail_writes(&state, true);
        for (cmd, payload) in [
            ("sect.muaLenh", json!({})),
            ("sect.dongGop", json!({"linhThach":200})),
            ("sect.sua", json!({"slogan":"Dong tam"})),
            ("sect.moi", json!({"targetId":student})),
            ("sect.chat", json!({"text":"Dong mon"})),
            ("sect.nv.nhan", json!({"id":"linh_chi"})),
            ("sect.giaiTan", json!({"xacNhan":true})),
        ] {
            let before = room.read().await.players[&leader].save.clone();
            let before_sect = serde_json::to_value(state.sects.get(&sid).unwrap().value()).unwrap();
            let before_account = state.accounts.get(&leader).unwrap().save.clone();
            assert_eq!(
                handle(&state, &room, &leader, cmd, &payload).await.unwrap()["ok"],
                false,
                "{cmd}"
            );
            assert_eq!(room.read().await.players[&leader].save, before, "{cmd}");
            assert_eq!(
                serde_json::to_value(state.sects.get(&sid).unwrap().value()).unwrap(),
                before_sect,
                "{cmd}"
            );
            assert_eq!(
                state.accounts.get(&leader).unwrap().save,
                before_account,
                "{cmd}"
            );
            assert!(
                rx.try_recv().is_err(),
                "{cmd} emitted a state packet before commit"
            );
            assert!(
                student_rx.try_recv().is_err(),
                "{cmd} emitted an invite before commit"
            );
        }
        assert_eq!(
            handle(
                &state,
                &student_room,
                &student,
                "sect.xinVao",
                &json!({"sectId":sid})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert!(state.sects.get(&sid).unwrap().don_xin.is_empty());
        assert!(student_rx.try_recv().is_err());
        test_support::fail_writes(&state, false);
        assert_eq!(
            handle(
                &state,
                &room,
                &leader,
                "sect.nv.nhan",
                &json!({"id":"linh_chi"})
            )
            .await
            .unwrap()["ok"],
            true
        );
        while rx.try_recv().is_ok() {}
        let before = room.read().await.players[&leader].save.clone();
        test_support::fail_writes(&state, true);
        assert_eq!(
            handle(&state, &room, &leader, "sect.nv.bo", &json!({}))
                .await
                .unwrap()["ok"],
            false
        );
        assert_eq!(room.read().await.players[&leader].save, before);
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn donation_and_notifications_replay_once_after_sql_commit_and_restart() {
        let (state, room, leader, sid) = mission_player().await;
        let (_, student, mut student_rx) = player(&state, "Student", "tan_vien").await;
        state
            .active_sessions
            .insert(leader.clone(), "sect-session".into());
        let donation = json!({"rid":1,"linhThach":200});
        for _ in 0..2 {
            assert_eq!(
                handle(&state, &room, &leader, "sect.dongGop", &donation)
                    .await
                    .unwrap()["ok"],
                true
            );
        }
        assert_eq!(room.read().await.players[&leader].save["stones"], 800);
        assert_eq!(state.sects.get(&sid).unwrap().quy, 200);
        assert_eq!(
            handle(
                &state,
                &room,
                &leader,
                "sect.dongGop",
                &json!({"rid":1,"linhThach":300})
            )
            .await
            .unwrap()["ok"],
            false
        );
        for _ in 0..2 {
            assert_eq!(
                handle(
                    &state,
                    &room,
                    &leader,
                    "sect.moi",
                    &json!({"rid":2,"targetId":student})
                )
                .await
                .unwrap()["ok"],
                true
            );
        }
        let mut invitations = 0;
        while let Ok(packet) = student_rx.try_recv() {
            let packet: Value = serde_json::from_str(&packet).unwrap();
            invitations += usize::from(packet["op"] == "sect" && packet["act"] == "invite");
        }
        assert_eq!(invitations, 1);
        assert_eq!(pending_invites(&state, &student).len(), 1);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        room.write().await.players.get_mut(&leader).unwrap().tx = tx;
        for _ in 0..2 {
            assert_eq!(
                handle(
                    &state,
                    &room,
                    &leader,
                    "sect.chat",
                    &json!({"rid":3,"text":"Dong mon"})
                )
                .await
                .unwrap()["ok"],
                true
            );
        }
        let mut chat_lines = 0;
        while let Ok(packet) = rx.try_recv() {
            let packet: Value = serde_json::from_str(&packet).unwrap();
            chat_lines += usize::from(packet["op"] == "sect" && packet["act"] == "chat");
        }
        assert_eq!(chat_lines, 1);
        let restarted = test_support::restart(&state);
        assert_eq!(restarted.accounts.get(&leader).unwrap().save["stones"], 800);
        assert_eq!(restarted.sects.get(&sid).unwrap().quy, 200);
        assert_eq!(
            restarted.sects.get(&sid).unwrap().co["chat"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(pending_invites(&restarted, &student).len(), 1);
        let mut p = room.read().await.players[&leader].clone();
        p.save = restarted.accounts.get(&leader).unwrap().save.clone();
        let new_room = restarted.get_or_create_room(&p.map_id, p.khu);
        restarted
            .online_users
            .insert(leader.clone(), (p.map_id.clone(), p.khu));
        restarted
            .active_sessions
            .insert(leader.clone(), "sect-session".into());
        new_room.write().await.players.insert(leader.clone(), p);
        assert_eq!(
            handle(&restarted, &new_room, &leader, "sect.dongGop", &donation)
                .await
                .unwrap()["ok"],
            true
        );
        assert_eq!(new_room.read().await.players[&leader].save["stones"], 800);
        assert_eq!(restarted.sects.get(&sid).unwrap().quy, 200);
        assert_eq!(
            handle(
                &restarted,
                &new_room,
                &leader,
                "sect.dongGop",
                &json!({"rid":0,"linhThach":200})
            )
            .await
            .unwrap()["ok"],
            false
        );
        assert_eq!(
            handle(
                &restarted,
                &new_room,
                &leader,
                "sect.dongGop",
                &json!({"linhThach":200})
            )
            .await
            .unwrap()["ok"],
            false
        );
    }

    #[tokio::test]
    async fn membership_changes_clear_live_tracker_and_persist_cancelled_tasks_even_offline() {
        for mode in [
            "leave",
            "kick",
            "offline-kick",
            "dissolve",
            "offline-dissolve",
        ] {
            let (state, room, leader, sid) = mission_player().await;
            let (student_room, student, mut rx) =
                player(&state, "Student", "bat_quai_thach_phan").await;
            state
                .sects
                .get_mut(&sid)
                .unwrap()
                .thanh_vien
                .push(json!({"id":student,"ten":"Student","chuc":"truyen_nhan","congHien":0}));
            {
                let mut room = student_room.write().await;
                let p = room.players.get_mut(&student).unwrap();
                p.sect_id = Some(sid.clone());
                p.x = 432.0;
                p.y = 608.0;
            }
            assert_eq!(
                handle(
                    &state,
                    &student_room,
                    &student,
                    "sect.nv.nhan",
                    &json!({"id":"chat_cay"})
                )
                .await
                .unwrap()["ok"],
                true
            );
            while rx.try_recv().is_ok() {}
            let previous_sect = state.sects.get(&sid).unwrap().value().clone();
            if mode.starts_with("offline-") {
                student_room.write().await.players.remove(&student);
                state.online_users.remove(&student);
            }
            let (action_room, actor, command, payload) = if mode == "leave" {
                (&student_room, &student, "sect.roi", json!({}))
            } else if mode.ends_with("dissolve") {
                (&room, &leader, "sect.giaiTan", json!({"xacNhan":true}))
            } else {
                (&room, &leader, "sect.duoi", json!({"targetId":student}))
            };
            let before_account = state.accounts.get(&student).unwrap().save.clone();
            test_support::fail_writes(&state, true);
            assert_eq!(
                handle(&state, action_room, actor, command, &payload)
                    .await
                    .unwrap()["ok"],
                false,
                "{mode}"
            );
            assert_eq!(
                state.accounts.get(&student).unwrap().save,
                before_account,
                "{mode}"
            );
            assert_eq!(
                serde_json::to_value(state.sects.get(&sid).unwrap().value()).unwrap(),
                serde_json::to_value(&previous_sect).unwrap(),
                "{mode}"
            );
            assert!(
                rx.try_recv().is_err(),
                "failed {mode} must not clear the live task"
            );
            test_support::fail_writes(&state, false);
            let result = handle(&state, action_room, actor, command, &payload)
                .await
                .unwrap();
            assert_eq!(result["ok"], true, "{mode}");
            assert!(
                state.accounts.get(&student).unwrap().save["flags"]["sect_nv"]["dang"].is_null(),
                "{mode}"
            );
            let restarted = test_support::restart(&state);
            assert!(
                restarted.accounts.get(&student).unwrap().save["flags"]["sect_nv"]["dang"]
                    .is_null(),
                "{mode} must survive restart"
            );
            if mode.ends_with("kick") {
                assert!(
                    restarted.accounts.get(&student).unwrap().save["flags"]["sect_ban_until"]
                        .as_i64()
                        .unwrap()
                        > AppState::now_ms()
                );
            }
            if mode.ends_with("dissolve") {
                assert!(restarted.sects.is_empty());
            }
            if !mode.starts_with("offline-") {
                let mut cleared = false;
                while let Ok(packet) = rx.try_recv() {
                    let packet: Value = serde_json::from_str(&packet).unwrap();
                    cleared |= packet["op"] == "sect"
                        && packet["act"] == "nv"
                        && packet["nv"]["coTong"] == false
                        && packet["nv"]["dang"].is_null();
                }
                assert!(
                    cleared,
                    "membership transition must clear the public HUD: {mode}"
                );
                assert!(
                    student_room.read().await.players[&student].save["flags"]["sect_nv"]["dang"]
                        .is_null()
                );
            }
            // Joining the same sect later must not resurrect the cancelled task.
            if !state.sects.contains_key(&sid) {
                state.sects.insert(sid.clone(), previous_sect);
            }
            state
                .sects
                .get_mut(&sid)
                .unwrap()
                .thanh_vien
                .push(json!({"id":student,"chuc":"truyen_nhan"}));
            let mut p = test_support::player(&state);
            p.id = student.clone();
            p.user_id = student.clone();
            p.save = state.accounts.get(&student).unwrap().save.clone();
            assert!(task_state(&state, &p)["dang"].is_null(), "{mode}");
        }
    }
}
