//! Authoritative Côn Bằng event, matching the public `op:vancan` UI contract.
//!
//! Public constants: khu 1, 12:30/19:30 UTC+7, 30s warning, six-minute round,
//! 5s broken-line reconnect, 1.5s rhythm warning, 500ms charge + 700ms flight.
//! Public rewards identify the tier-specific bait, Ngư Lân and three unbound
//! treasure types; their quantities, tier thresholds and simulation equations
//! are private. The bounded `game_data.LocalRules.vanCanCon` defaults below are
//! LOCAL policy, not a claim to the production server's undisclosed numbers.
//!
//! Commands ONLY change the caller's inventory CombatDraft. The canonical
//! lake-1 tick writes an encounter/result document before publishing packets.
//! Immutable per-account entitlements are claimed with the same save receipt
//! as the actual inventory grant, so full bags, SQL failures and restarts cannot
//! duplicate or discard a reward. A document acknowledgement failure exposes
//! no packets; a later tick reconciles its durable member cursor. Native damage
//! uses a per-account hit receipt, independently retryable after document save.
use super::{lake_error, packet, seed_rules, LAKE};
use crate::state::{AppState, MapRoom, OnlinePlayer};
use crate::systems::combat::{
    add_bag_item, bag_item_count, damage_player_with_passives, push_player_state, CombatDraft,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const DOCUMENT: &str = "van_can_con";
const DAY: i64 = 86_400_000;
const OFFSET: i64 = 25_200_000;
const DURATION: i64 = 360_000;
const WARNING: i64 = 30_000;
const RECONNECT: i64 = 5_000;
const TELEGRAPH: i64 = 1_500;
const CHARGE: i64 = 500;
const FLIGHT: i64 = 700;
const TICK_MS: i64 = 500;
const HISTORY_MS: i64 = 7 * DAY;
const MAX_UNCLAIMED_ROUNDS: usize = 32;
const PHASES: [u8; 5] = [0, 1, 0, 2, 3];
const TREASURES: [&str; 3] = ["vc_vay_con_bang", "vc_rau_con_bang", "yeu_dan_cap_5"];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    required_work_ms: f64,
    phase_ms: i64,
    tension_per_sec: f64,
    thrash_tension_per_sec: f64,
    dive_tension_per_sec: f64,
    release_per_sec: f64,
    attack_ms: i64,
    attack_damage_fraction: f64,
    attack_radius: f64,
    attack_targets: usize,
    tier_work_ms: [f64; 3],
    tier_scales: [u32; 3],
    tier_bait: [u32; 3],
    failure_scales: u32,
    treasure_counts: [u32; 3],
}

fn number(config: &Value, key: &str, default: f64, min: f64, max: f64) -> f64 {
    config[key]
        .as_f64()
        .filter(|n| n.is_finite())
        .unwrap_or(default)
        .clamp(min, max)
}
fn array_number(config: &Value, key: &str, i: usize, default: f64, min: f64, max: f64) -> f64 {
    config[key][i]
        .as_f64()
        .filter(|n| n.is_finite())
        .unwrap_or(default)
        .clamp(min, max)
}
impl Rules {
    fn read(state: &AppState) -> Self {
        let c = &state.game_data["LocalRules"]["vanCanCon"];
        let mut tiers = [5_000., 30_000., 90_000.];
        for (i, value) in tiers.iter_mut().enumerate() {
            *value = array_number(c, "tierWorkMs", i, *value, 1_000., 720_000.);
        }
        tiers.sort_by(f64::total_cmp);
        Self {
            required_work_ms: number(c, "requiredWorkMs", 600_000., 30_000., 36_000_000.),
            phase_ms: number(c, "phaseMs", 8_000., 3_000., 30_000.) as i64,
            tension_per_sec: number(c, "tensionPerSec", 8., 1., 40.),
            thrash_tension_per_sec: number(c, "thrashTensionPerSec", 26., 5., 80.),
            dive_tension_per_sec: number(c, "diveTensionPerSec", 10., 1., 50.),
            release_per_sec: number(c, "releasePerSec", 20., 1., 80.),
            attack_ms: number(c, "attackMs", 20_000., 5_000., 120_000.) as i64,
            attack_damage_fraction: number(c, "attackDamageFraction", 0.12, 0., 0.5),
            attack_radius: number(c, "attackRadius", 32., 8., 96.),
            attack_targets: number(c, "attackTargets", 3., 1., 12.) as usize,
            tier_work_ms: tiers,
            tier_scales: [0, 1, 2]
                .map(|i| array_number(c, "tierScales", i, [3., 7., 12.][i], 0., 100.) as u32),
            tier_bait: [0, 1, 2]
                .map(|i| array_number(c, "tierBait", i, [1., 2., 3.][i], 0., 20.) as u32),
            failure_scales: number(c, "failureScales", 1., 0., 10.) as u32,
            treasure_counts: [0, 1, 2]
                .map(|i| array_number(c, "treasureCounts", i, 1., 0., 10.) as u32),
        }
    }
    fn of(round: &Value, state: &AppState) -> Self {
        serde_json::from_value(round["rules"].clone()).unwrap_or_else(|_| Self::read(state))
    }
    fn tier(&self, work: f64) -> usize {
        self.tier_work_ms.iter().filter(|n| work >= **n).count()
    }
}

fn day(now: i64) -> i64 {
    (now + OFFSET).div_euclid(DAY) * DAY - OFFSET
}
fn starts(now: i64) -> [i64; 2] {
    let d = day(now);
    [d + 45_000_000, d + 70_200_000]
}
fn current(now: i64) -> Option<i64> {
    starts(now)
        .into_iter()
        .find(|start| now >= *start - WARNING && now < *start + DURATION)
}
fn round_id(start: i64) -> String {
    format!("con-{start}")
}
fn book(state: &AppState) -> Value {
    state
        .runtime_document(DOCUMENT)
        .filter(|book| book["rounds"].is_object())
        .unwrap_or_else(|| json!({"version":1,"rounds":{}}))
}

fn expired_round(id: &str, now: i64) -> bool {
    id.strip_prefix("con-")
        .and_then(|start| start.parse::<i64>().ok())
        .is_some_and(|start| start.saturating_add(DURATION) < now.saturating_sub(HISTORY_MS))
}

/// Retire only history whose delivery has already crossed the account save
/// boundary. Offline/full-bag awards stay in the ledger without an expiry.
fn prune_history(state: &AppState, b: &mut Value, now: i64) -> bool {
    let Some(rounds) = b["rounds"].as_object_mut() else {
        return false;
    };
    let before = rounds.len();
    rounds.retain(|id, round| {
        if round["kq"].is_null() || !expired_round(id, now) {
            return true;
        }
        let paid = |uid: &str| {
            state
                .accounts
                .get(uid)
                .is_none_or(|account| !account.save["flags"]["svVcConPaid"][id].is_null())
        };
        let all_paid = round["awards"]
            .as_object()
            .is_some_and(|awards| awards.keys().all(|uid| paid(uid)))
            && round["members"]
                .as_object()
                .is_some_and(|members| members.keys().all(|uid| paid(uid)));
        !all_paid
    });
    rounds.len() != before
}

fn prune_player_history(p: &mut OnlinePlayer, b: &Value, now: i64) -> bool {
    let current = p.save["svVcCon"]["id"].as_str().map(str::to_owned);
    let mut changed = false;
    for key in ["svVcConPaid", "svVcConHits"] {
        if let Some(receipts) = p
            .save
            .get_mut("flags")
            .and_then(Value::as_object_mut)
            .and_then(|flags| flags.get_mut(key))
            .and_then(Value::as_object_mut)
        {
            let before = receipts.len();
            receipts.retain(|id, _| {
                // The current paid marker prevents import_members from
                // reconstructing a retired round from its personal cursor.
                current.as_deref() == Some(id)
                    || b["rounds"][id].is_object()
                    || !expired_round(id, now)
            });
            changed |= receipts.len() != before;
        }
    }
    changed
}

fn unclaimed_rounds(b: &Value, p: &OnlinePlayer) -> usize {
    b["rounds"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(id, round)| {
            p.save["flags"]["svVcConPaid"][id.as_str()].is_null()
                && (round["members"][p.user_id.as_str()].is_object()
                    || round["awards"][p.user_id.as_str()].is_object())
        })
        .count()
}

/// World startup runs this after loading accounts/documents. Recreate the
/// single writer even when every participant is offline or on another map.
pub(super) fn ensure_canonical_room(state: &std::sync::Arc<AppState>, now: i64) {
    if state.rooms.contains_key("van_can:1") {
        return;
    }
    let b = book(state);
    let pending_document = b["rounds"]
        .as_object()
        .into_iter()
        .flatten()
        .any(|(_, round)| round["kq"].is_null());
    let pending_cursor = !pending_document
        && state.accounts.iter().any(|account| {
            let saved = &account.save["svVcCon"];
            let (Some(id), Some(start)) = (saved["id"].as_str(), saved["start"].as_i64()) else {
                return false;
            };
            start <= now
                && round_id(start) == id
                && starts(start).contains(&start)
                && account.save["flags"]["svVcConPaid"][id].is_null()
                && !b["rounds"][id].is_object()
        });
    if pending_document || pending_cursor {
        state.get_or_create_room(LAKE, 1);
    }
}

fn center(state: &AppState) -> Option<(f64, f64)> {
    let map = state.find_map_def(LAKE)?;
    let mut water = Vec::new();
    for (y, row) in map["ground"].as_array()?.iter().enumerate() {
        for (x, tile) in row.as_str()?.chars().enumerate() {
            if map["legend"][tile.to_string()]["ground"] == "water" {
                water.push(((x as f64 + 0.5) * 32., (y as f64 + 0.5) * 32.));
            }
        }
    }
    let average = (
        water.iter().map(|p| p.0).sum::<f64>() / water.len().max(1) as f64,
        water.iter().map(|p| p.1).sum::<f64>() / water.len().max(1) as f64,
    );
    water.into_iter().min_by(|a, b| {
        (a.0 - average.0)
            .hypot(a.1 - average.1)
            .total_cmp(&(b.0 - average.0).hypot(b.1 - average.1))
    })
}
fn new_round(state: &AppState, start: i64) -> Option<Value> {
    let (x, y) = center(state)?;
    let rules = Rules::read(state);
    Some(
        json!({"id":round_id(start),"start":start,"end":start+DURATION,
        "x":x,"y":y,"rules":rules,"salt":uuid::Uuid::new_v4().to_string(),
        "members":{},"awards":{},"kq":null,"work":0.,"seq":0,"attackAt":start+rules.attack_ms,
        "attacks":[],"updated":start-WARNING}),
    )
}
fn rhythm(start: i64, now: i64, rules: &Rules) -> (u8, u8) {
    let elapsed = (now - start).max(0);
    let index = elapsed.div_euclid(rules.phase_ms) as usize;
    let phase = PHASES[index % PHASES.len()];
    let next = if rules.phase_ms - elapsed.rem_euclid(rules.phase_ms) <= TELEGRAPH {
        PHASES[(index + 1) % PHASES.len()]
    } else {
        0
    };
    (phase, next)
}
fn work(state: &Value) -> f64 {
    state["work"]
        .as_f64()
        .filter(|n| n.is_finite())
        .unwrap_or(0.)
        .clamp(0., 2. * DURATION as f64)
}
pub(super) fn active(p: &OnlinePlayer) -> bool {
    p.save["svVcCon"]["attached"] == true
}
fn cursor(s: &Value) -> (u64, i64) {
    (
        s["revision"].as_u64().unwrap_or(0),
        s["at"].as_i64().unwrap_or(0),
    )
}
fn command_cursor(p: &mut OnlinePlayer) {
    p.save["svVcCon"]["revision"] = json!(p.save["svVcCon"]["revision"]
        .as_u64()
        .unwrap_or(0)
        .saturating_add(1));
}
pub(super) fn cancel(p: &mut OnlinePlayer) {
    if p.save["svVcCon"].is_object() {
        p.save["svVcCon"]["attached"] = json!(false);
        p.save["svVcCon"]["held"] = json!(false);
        command_cursor(p);
    }
}
/// Prefer the personal marker, then inspect only immutable award references.
/// A later paid marker must not hide an older debt after an account-save failure.
/// The read projection avoids cloning the encounter ledger on every room tick.
pub(super) fn due(state: &AppState, p: &OnlinePlayer) -> bool {
    if p.save["svVcCon"]["id"]
        .as_str()
        .is_some_and(|id| p.save["flags"]["svVcConPaid"][id].is_null())
    {
        return true;
    }
    state.inspect_runtime_document(DOCUMENT, |document| {
        document
            .and_then(|b| b["rounds"].as_object())
            .is_some_and(|rounds| {
                rounds.iter().any(|(id, round)| {
                    !round["kq"].is_null()
                        && round["awards"][p.user_id.as_str()].is_object()
                        && p.save["flags"]["svVcConPaid"][id].is_null()
                })
            })
    })
}
fn eligible(state: &AppState, p: &OnlinePlayer, now: i64) -> bool {
    lake_error(state, p).is_none()
        && p.duel_target_id.is_none()
        && !crate::systems::combat::actions_blocked(p, now)
        && !crate::systems::social_competitions::has_convoy(p)
        && !crate::systems::social_competitions::ladder_active(p)
        && !crate::systems::tournament::active(p)
}
fn reconcile(p: &mut OnlinePlayer, round: &Value) {
    let saved = &round["members"][p.user_id.as_str()]["state"];
    if saved.is_object() && p.save["svVcCon"]["id"] == round["id"] {
        let contribution = work(saved).max(work(&p.save["svVcCon"]));
        if cursor(saved) > cursor(&p.save["svVcCon"]) {
            p.save["svVcCon"] = saved.clone();
        }
        // A newer cancel/hold command wins control state, but never rolls back
        // work already committed to the encounter before an account failure.
        p.save["svVcCon"]["work"] = json!(contribution);
    }
}

/// Productive elapsed time is integrated from server time, never a command's
/// claimed damage/hold duration. A >2s observation gap disarms held state, so
/// disconnect/reconnect and dormant room time cannot earn offline work.
fn advance(state: &AppState, p: &mut OnlinePlayer, rules: &Rules, now: i64) -> bool {
    if !active(p) {
        return false;
    }
    let s = &p.save["svVcCon"];
    let start = s["start"].as_i64().unwrap_or(now);
    let end = start.saturating_add(DURATION);
    let last = s["at"].as_i64().unwrap_or(now);
    if now <= last {
        return false;
    }
    let anchor = (
        s["x"].as_f64().unwrap_or(f64::INFINITY),
        s["y"].as_f64().unwrap_or(f64::INFINITY),
    );
    if !eligible(state, p, now) || (p.x - anchor.0).hypot(p.y - anchor.1) > 48. {
        cancel(p);
        p.save["svVcCon"]["at"] = json!(now);
        return false;
    }
    let s = &mut p.save["svVcCon"];
    if now.saturating_sub(last) > 2_000 {
        s["held"] = json!(false);
        s["at"] = json!(now);
        return false;
    }
    let mut cursor = last.max(start);
    let until = now.min(end);
    let mut tension = s["tension"].as_f64().unwrap_or(20.).clamp(0., 100.);
    let mut credit = work(s);
    let held = s["held"] == true;
    let mut q: [u32; 3] = serde_json::from_value(s["q"].clone()).unwrap_or([0, 0, 0]);
    let mut broke = false;
    while cursor < until {
        let boundary = start + ((cursor - start) / rules.phase_ms + 1) * rules.phase_ms;
        let next = until.min(boundary).min(cursor + 100);
        let seconds = (next - cursor) as f64 / 1000.;
        let (mut phase, _) = rhythm(start, cursor, rules);
        if held && phase == 1 && q[0] > 0 {
            q[0] -= 1;
            s["calmUntil"] = json!(boundary);
        }
        if s["calmUntil"].as_i64().unwrap_or(0) > cursor {
            phase = 0;
        }
        let rate = if held {
            match phase {
                1 => rules.thrash_tension_per_sec,
                2 => rules.dive_tension_per_sec,
                3 => 0.,
                _ => rules.tension_per_sec,
            }
        } else {
            -rules.release_per_sec
        };
        tension = (tension + seconds * rate).clamp(0., 100.);
        if held && tension >= 85. && q[1] > 0 {
            q[1] -= 1;
            tension = (tension - 40.).max(0.);
        }
        if tension >= 100. {
            s["attached"] = json!(false);
            s["held"] = json!(false);
            s["readyAt"] = json!(next + RECONNECT);
            broke = true;
            break;
        }
        if held {
            credit += (next - cursor) as f64
                * match phase {
                    1 => 0.,
                    2 => 0.4,
                    3 => 2.,
                    _ => 1.,
                };
        }
        cursor = next;
    }
    s["at"] = json!(now);
    s["work"] = json!(credit.min(2. * DURATION as f64));
    s["tension"] = json!(tension);
    s["q"] = json!(q);
    broke
}

fn con_packet(state: &AppState, p: &OnlinePlayer, round: &Value, now: i64) -> Value {
    let rules = Rules::of(round, state);
    let id = round["id"].as_str().unwrap_or("");
    let personal = &p.save["svVcCon"];
    let mine = personal["id"] == id;
    let contribution = work(&round["members"][p.user_id.as_str()]["state"]).max(if mine {
        work(personal)
    } else {
        0.
    });
    let (n, b) = rhythm(round["start"].as_i64().unwrap_or(now), now, &rules);
    let attached = round["members"].as_object().map_or(0, |members| {
        members
            .values()
            .filter(|m| m["state"]["attached"] == true)
            .count()
    });
    json!({"act":"con","x":round["x"],"y":round["y"],
        "K":if round["kq"]=="len" {0.} else {100.*(1.-round["work"].as_f64().unwrap_or(0.)/rules.required_work_ms).clamp(0.,1.)},
        "n":n,"b":b,"so":attached,"gan":u8::from(mine && active(p) && round["kq"].is_null()),
        "c":if mine {personal["tension"].as_f64().unwrap_or(0.)} else {0.},
        "q":if mine {personal["q"].clone()} else {json!([0,0,0])},
        "noi":if mine {(personal["readyAt"].as_i64().unwrap_or(0)-now).max(0)} else {0},
        "bac":rules.tier(contribution),"th":(contribution/100.).floor(),"kq":round["kq"].as_str().unwrap_or("")})
}

fn show_round(state: &AppState, p: &mut OnlinePlayer, round: &Value, now: i64) {
    p.save["svVcConViewed"] = round["id"].clone();
    packet(p, con_packet(state, p, round, now));
}

/// Close the UI for observers and deferred claimants as well. This empty
/// result announces only the encounter outcome; actual inventory delivery
/// still sends the item list atomically with the saved reward receipt.
fn finish_notice(p: &mut OnlinePlayer, b: &Value) {
    let Some(id) = p.save["svVcConViewed"].as_str().map(str::to_owned) else {
        return;
    };
    let round = &b["rounds"][id.as_str()];
    if !round.is_object() || round["kq"].is_null() || p.save["svVcConClosedSeen"] == id {
        return;
    }
    let tier = round["awards"][p.user_id.as_str()]["bac"]
        .as_u64()
        .unwrap_or(0);
    packet(
        p,
        json!({"act":"conKet","x":round["x"],"y":round["y"],"kq":round["kq"],"bac":tier,"bv":null,"qua":[]}),
    );
    p.save["svVcConClosedSeen"] = json!(id);
}

pub(super) fn status(state: &AppState, _p: &OnlinePlayer, now: i64) -> Option<Value> {
    let d = day(now);
    let list = starts(now);
    let start = current(now);
    let b = book(state);
    let round = start.map(|start| b["rounds"][round_id(start)].clone());
    let point = round
        .as_ref()
        .filter(|r| r.is_object())
        .and_then(|r| Some((r["x"].as_f64()?, r["y"].as_f64()?)))
        .or_else(|| center(state));
    let (x, y) = point?;
    let phase = match start {
        Some(s) if now < s => "bao",
        Some(_) if round.as_ref().is_none_or(|r| r["kq"].is_null()) => "con",
        _ => "cau",
    };
    Some(json!({"hoLuon":true,"pha":phase,"con":{"x":x,"y":y},
        "ky":{"mo":d,"vaoToi":d+DAY,"het":d+DAY,"dsCon":list,"con":start.unwrap_or(list[0]),"conBao":start.unwrap_or(list[0])-WARNING,"conHet":start.unwrap_or(list[0])+DURATION}}))
}

pub(super) fn handle(
    state: &AppState,
    p: &mut OnlinePlayer,
    cmd: &str,
    args: &Value,
    now: i64,
) -> Option<Value> {
    if cmd != "vc.con" && !(cmd == "vc.giu" && active(p)) {
        return None;
    }
    let fail = |why: &str| Some(json!({"ok":false,"why":why}));
    if !eligible(state, p, now) {
        return fail("Hãy hạ xuống mép nước khu 1 Hồ Tây, đủ Luyện Khí tầng 7 để kéo Côn.");
    }
    let Some(start) = current(now).filter(|start| now >= *start) else {
        return fail("Côn Bằng chưa trồi hoặc đã lặn.");
    };
    let id = round_id(start);
    let b = book(state);
    prune_player_history(p, &b, now);
    let saved = b["rounds"][id.as_str()].clone();
    if saved.is_object() && !saved["kq"].is_null() {
        return fail("Côn Bằng đã kết thúc lượt này.");
    }
    let round = if saved.is_object() {
        saved
    } else {
        new_round(state, start)?
    };
    let rules = Rules::of(&round, state);
    reconcile(p, &round);
    if cmd == "vc.con" {
        if p.save["svVanCan"].is_object() {
            return fail("Hãy thu cần đang câu trước khi gắn dây vào Côn.");
        }
        if p.save["svVcCon"]["id"] != id {
            if unclaimed_rounds(&b, p) >= MAX_UNCLAIMED_ROUNDS {
                return fail("Hãy nhận các phần thưởng Côn đang chờ trước khi tham gia lượt mới.");
            }
            // A full bag may defer an older entitlement. Keep its only personal
            // delivery marker rather than losing the debt when a new round joins.
            let ledger_debt = b["rounds"]
                .as_object()
                .into_iter()
                .flatten()
                .any(|(old_id, old)| {
                    p.save["flags"]["svVcConPaid"][old_id].is_null()
                        && (work(&old["members"][p.user_id.as_str()]["state"]) > 0.
                            || old["awards"][p.user_id.as_str()]["items"]
                                .as_array()
                                .is_some_and(|items| !items.is_empty()))
                });
            if ledger_debt || (due(state, p) && work(&p.save["svVcCon"]) > 0.) {
                return fail("Hãy dọn hành trang để nhận quà lượt Côn trước.");
            }
            let rod = if bag_item_count(&p.save, "vc_can_long_cot") > 0 {
                2
            } else if bag_item_count(&p.save, "vc_can_ngoc") > 0 {
                1
            } else {
                0
            };
            p.save["svVcCon"] = json!({"id":id,"start":start,"joinedAt":now,"at":now,"revision":0,"work":0.,"attached":false,"held":false,"readyAt":0,"tension":20.,"q":[u32::from(rod==2),u32::from(rod>=1),0]});
        }
        if advance(state, p, &rules, now) {
            packet(p, json!({"act":"conDut","noi":RECONNECT}));
        }
        if active(p) {
            // Retrying join cannot reset tension, spell counts, hold state,
            // position or accrued contribution.
            show_round(state, p, &round, now);
            return Some(json!({"ok":true,"x":round["x"],"y":round["y"]}));
        }
        if p.save["svVcCon"]["readyAt"].as_i64().unwrap_or(0) > now {
            return fail("Dây vừa đứt; chờ nối lại.");
        }
        p.save["svVcCon"]["attached"] = json!(true);
        p.save["svVcCon"]["held"] = json!(false);
        let elapsed = now.saturating_sub(p.save["svVcCon"]["at"].as_i64().unwrap_or(now));
        let tension = (p.save["svVcCon"]["tension"].as_f64().unwrap_or(20.)
            - elapsed as f64 / 1000. * rules.release_per_sec)
            .clamp(0., 100.);
        p.save["svVcCon"]["at"] = json!(now);
        p.save["svVcCon"]["x"] = json!(p.x);
        p.save["svVcCon"]["y"] = json!(p.y);
        p.save["svVcCon"]["tension"] = json!(tension);
        command_cursor(p);
        p.meditating = false;
        p.state = "idle".into();
        show_round(state, p, &round, now);
        push_player_state(p, "vc.con", None);
        return Some(json!({"ok":true,"x":round["x"],"y":round["y"]}));
    }
    let Some(held) = args["g"].as_u64().filter(|g| *g <= 1) else {
        return fail("Nhịp kéo không hợp lệ.");
    };
    if advance(state, p, &rules, now) {
        packet(p, json!({"act":"conDut","noi":RECONNECT}));
    }
    if active(p) {
        p.save["svVcCon"]["held"] = json!(held == 1);
        command_cursor(p);
    }
    show_round(state, p, &round, now);
    Some(json!({"ok":true}))
}

fn add_reward(award: &mut Value, id: &str, qty: u32, bound: bool) {
    if qty == 0 {
        return;
    }
    let items = award["items"].as_array_mut().unwrap();
    if let Some(item) = items
        .iter_mut()
        .find(|item| item["id"] == id && item["bound"] == bound)
    {
        item["qty"] = json!(item["qty"].as_u64().unwrap_or(0) + u64::from(qty));
    } else {
        items.push(json!({"id":id,"qty":qty,"bound":bound}));
    }
}
fn draw(round: &Value, serial: u64, total: f64) -> f64 {
    let mut hash = Sha256::new();
    hash.update(round["salt"].as_str().unwrap_or("legacy-con").as_bytes());
    hash.update(serial.to_le_bytes());
    let bytes = hash.finalize();
    let n = u64::from_le_bytes(bytes[..8].try_into().unwrap()) >> 11;
    (n as f64 / ((1u64 << 53) as f64)) * total
}
fn settle(state: &AppState, round: &mut Value, now: i64) {
    if !round["kq"].is_null() {
        return;
    }
    let rules = Rules::of(round, state);
    let won = round["work"].as_f64().unwrap_or(0.) >= rules.required_work_ms;
    round["kq"] = json!(if won { "len" } else { "lan" });
    round["closedAt"] = json!(now);
    let mut members: Vec<_> = round["members"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(uid, m)| (uid.clone(), m.clone()))
        .collect();
    members.sort_by(|a, b| a.0.cmp(&b.0));
    for (uid, m) in &members {
        let tier = rules.tier(work(&m["state"]));
        let mut award = json!({"bac":tier,"items":[],"bv":null});
        if won && tier > 0 {
            add_reward(&mut award, "ngu_lan", rules.tier_scales[tier - 1], true);
            add_reward(
                &mut award,
                if tier == 1 {
                    "vc_moi_ngoc_ha"
                } else {
                    "vc_moi_linh_nhi"
                },
                rules.tier_bait[tier - 1],
                true,
            );
        } else if !won && work(&m["state"]) > 0. {
            add_reward(&mut award, "ngu_lan", rules.failure_scales, true);
        }
        round["awards"][uid] = award;
    }
    if won {
        let eligible: Vec<_> = members
            .iter()
            .filter(|(_, m)| rules.tier(work(&m["state"])) > 0)
            .collect();
        let total = eligible.iter().map(|(_, m)| work(&m["state"])).sum::<f64>();
        let mut serial = 0;
        let mut winners = Vec::<String>::new();
        if total > 0. {
            for (i, item) in TREASURES.iter().enumerate() {
                for _ in 0..rules.treasure_counts[i] {
                    let mut roll = draw(round, serial, total);
                    serial += 1;
                    let mut winner = eligible.last().unwrap().0.as_str();
                    for (uid, m) in &eligible {
                        roll -= work(&m["state"]);
                        if roll < 0. {
                            winner = uid;
                            break;
                        }
                    }
                    let uid = winner.to_owned();
                    add_reward(&mut round["awards"][uid.as_str()], item, 1, false);
                    winners.push(uid);
                }
            }
        }
        if !winners.is_empty() {
            let mut unique = winners.clone();
            unique.sort();
            unique.dedup();
            let label = unique
                .iter()
                .filter_map(|uid| round["members"][uid]["name"].as_str())
                .collect::<Vec<_>>()
                .join(", ");
            for (uid, _) in &members {
                let count = winners.iter().filter(|winner| *winner == uid).count();
                round["awards"][uid]["bv"] =
                    json!({"la":count>0,"n":count,"ten":label,"so":unique.len()});
            }
        }
    }
    round["attacks"] = json!([]);
}

pub(super) fn claim(state: &AppState, p: &mut OnlinePlayer, now: i64) -> bool {
    if !due(state, p) {
        return false;
    }
    let b = book(state);
    let mut claimed = false;
    for (id, round) in b["rounds"].as_object().into_iter().flatten() {
        if round["kq"].is_null() || !p.save["flags"]["svVcConPaid"][id].is_null() {
            continue;
        }
        let award = &round["awards"][p.user_id.as_str()];
        if !award.is_object() {
            continue;
        }
        if p.save["svVcCon"]["id"] == *id && active(p) {
            cancel(p);
            claimed = true;
        }
        let Some(items) = award["items"].as_array() else {
            continue;
        };
        let grants: Vec<_> = items
            .iter()
            .filter_map(|item| {
                Some((
                    item["id"].as_str()?,
                    u32::try_from(item["qty"].as_u64()?).ok()?,
                ))
            })
            .collect();
        if grants.len() != items.len() || !seed_rules::can_add(state, &p.save, &grants) {
            continue;
        }
        let mut text = Vec::new();
        for (item, qty) in &grants {
            add_bag_item(&mut p.save, item, *qty);
            let bound = items
                .iter()
                .find(|row| row["id"] == *item)
                .is_some_and(|row| row["bound"] == true);
            if bound {
                if !p.save["bound"].is_object() {
                    p.save["bound"] = json!({});
                }
                p.save["bound"][*item] = json!(p.save["bound"][*item]
                    .as_u64()
                    .unwrap_or(0)
                    .saturating_add(u64::from(*qty))
                    .min(u64::from(bag_item_count(&p.save, item))));
            }
            let name = state.game_data["ITEMS"][*item]["name"]
                .as_str()
                .unwrap_or(item);
            text.push(format!("+{qty} {name}"));
        }
        if !p.save["flags"].is_object() {
            p.save["flags"] = json!({});
        }
        if !p.save["flags"]["svVcConPaid"].is_object() {
            p.save["flags"]["svVcConPaid"] = json!({});
        }
        p.save["flags"]["svVcConPaid"][id] = json!({"at":now,"kq":round["kq"],"bac":award["bac"]});
        p.save["svVcConClosedSeen"] = json!(id);
        packet(
            p,
            json!({"act":"conKet","x":round["x"],"y":round["y"],"kq":round["kq"],"bac":award["bac"],"bv":award["bv"],"qua":text}),
        );
        claimed = true;
    }
    if claimed {
        push_player_state(p, "vc.con.reward", None);
    }
    claimed
}

/// A join/hold command may commit immediately before its socket leaves. Import
/// those durable cursors as well as room occupants, without touching another
/// room's online player or crediting time while the participant is absent.
fn import_members(state: &AppState, room: &MapRoom, b: &mut Value, now: i64) {
    let present: std::collections::HashSet<_> =
        room.players.values().map(|p| p.user_id.as_str()).collect();
    for account in state.accounts.iter() {
        let saved = &account.save["svVcCon"];
        let (Some(id), Some(start)) = (saved["id"].as_str(), saved["start"].as_i64()) else {
            continue;
        };
        if !account.save["flags"]["svVcConPaid"][id].is_null()
            || start > now
            || round_id(start) != id
            || !starts(start).contains(&start)
        {
            continue;
        }
        if !b["rounds"][id].is_object() {
            let Some(round) = new_round(state, start) else {
                continue;
            };
            b["rounds"][id] = round;
        }
        let round = &mut b["rounds"][id];
        if !round["kq"].is_null() {
            continue;
        }
        let uid = account.user_id.as_str();
        let here = present.contains(uid);
        let mut candidate = saved.clone();
        if !here {
            candidate["attached"] = json!(false);
            candidate["held"] = json!(false);
            candidate["at"] = json!(candidate["at"]
                .as_i64()
                .unwrap_or(start)
                .max(now.min(start + DURATION)));
        }
        let prior_cursor = cursor(&round["members"][uid]["state"]);
        candidate["work"] = json!(work(&candidate).max(work(&round["members"][uid]["state"])));
        if cursor(&candidate) >= prior_cursor {
            let name = account.appearance["name"]
                .as_str()
                .unwrap_or(&account.username);
            round["members"][uid] = json!({"name":name,"state":candidate,"present":here});
        } else if !here {
            // Preserve the document's newer work even if its account save was
            // rolled back, but detach the global line immediately on departure.
            round["members"][uid]["state"]["attached"] = json!(false);
            round["members"][uid]["state"]["held"] = json!(false);
            round["members"][uid]["state"]["at"] =
                json!(prior_cursor.1.max(now.min(start + DURATION)));
            round["members"][uid]["present"] = json!(false);
        }
    }
}

fn hit_receipt(p: &OnlinePlayer, id: &str) -> u64 {
    p.save["flags"]["svVcConHits"][id].as_u64().unwrap_or(0)
}
fn attacks(state: &AppState, room: &mut MapRoom, round: &Value, now: i64) {
    let rules = Rules::of(round, state);
    let id = round["id"].as_str().unwrap_or("");
    for attack in round["attacks"].as_array().into_iter().flatten() {
        let seq = attack["seq"].as_u64().unwrap_or(0);
        let hit = attack["hitAt"].as_i64().unwrap_or(i64::MAX);
        for p in room.players.values_mut() {
            if p.save["svVcConWarned"]["id"] != id
                || p.save["svVcConWarned"]["seq"].as_u64().unwrap_or(0) < seq
            {
                if now < hit {
                    let remaining = (hit - now).max(2);
                    packet(
                        p,
                        json!({"act":"conDon","x":round["x"],"y":round["y"],"n":seq,
                        "tu":(remaining-FLIGHT).max(1),"bay":remaining.min(FLIGHT).max(1),
                        "muc":attack["targets"].as_array().into_iter().flatten().map(|t|json!({"id":t["id"],"x":t["x"],"y":t["y"]})).collect::<Vec<_>>()}),
                    );
                }
                p.save["svVcConWarned"] = json!({"id":id,"seq":seq});
            }
        }
        if now < hit {
            continue;
        }
        for target in attack["targets"].as_array().into_iter().flatten() {
            let Some(actor) = target["id"].as_str() else {
                continue;
            };
            let Some(p) = room.players.get_mut(actor) else {
                continue;
            };
            if p.user_id != target["uid"].as_str().unwrap_or("") || hit_receipt(p, id) >= seq {
                continue;
            }
            if !p.save["flags"].is_object() {
                p.save["flags"] = json!({});
            }
            if !p.save["flags"]["svVcConHits"].is_object() {
                p.save["flags"]["svVcConHits"] = json!({});
            }
            p.save["flags"]["svVcConHits"][id] = json!(seq);
            let distance = (p.x - target["x"].as_f64().unwrap_or(f64::INFINITY))
                .hypot(p.y - target["y"].as_f64().unwrap_or(f64::INFINITY));
            let damage = if now - hit <= 2_000 && distance <= rules.attack_radius {
                p.hp_max.max(0.) * rules.attack_damage_fraction
            } else {
                0.
            };
            damage_player_with_passives(state, room, "vc-con-bang", actor, damage, now, false);
            if let Some(p) = room.players.get_mut(actor) {
                if p.downed || p.hp <= 0. {
                    cancel(p);
                }
            }
        }
    }
}

pub(super) fn tick(state: &AppState, room: &mut MapRoom, now: i64) {
    if room.map_id != LAKE
        || room.khu != 1
        || room
            .social_runtime
            .contains_key(crate::systems::combat::COMBAT_STAGED)
    {
        return;
    }
    if !crate::systems::combat::flush_pending_combat(state, room) {
        return;
    }
    if room
        .social_runtime
        .get("__van_can_con_tick")
        .and_then(Value::as_i64)
        .is_some_and(|last| now >= last && now - last < TICK_MS)
    {
        return;
    }
    let mut b = book(state);
    let before = b.clone();
    prune_history(state, &mut b, now);
    if let Some(start) = current(now) {
        let id = round_id(start);
        if !b["rounds"][id.as_str()].is_object() {
            let Some(round) = new_round(state, start) else {
                return;
            };
            b["rounds"][id] = round;
        }
    }
    import_members(state, room, &mut b, now);
    let mut draft = CombatDraft::new(room);
    let ids: Vec<_> = b["rounds"].as_object().unwrap().keys().cloned().collect();
    for id in ids {
        let round = &mut b["rounds"][id.as_str()];
        if !round["kq"].is_null() {
            continue;
        }
        let start = round["start"].as_i64().unwrap_or(i64::MAX);
        let end = round["end"].as_i64().unwrap_or(i64::MIN);
        if now < start {
            continue;
        }
        let rules = Rules::of(round, state);
        for p in draft.room.players.values_mut() {
            if p.save["svVcCon"]["id"] != id || !state.accounts.contains_key(&p.user_id) {
                continue;
            }
            reconcile(p, round);
            if advance(state, p, &rules, now.min(end)) {
                packet(p, json!({"act":"conDut","noi":RECONNECT}));
            }
            let prior = &round["members"][p.user_id.as_str()]["state"];
            if cursor(&p.save["svVcCon"]) >= cursor(prior) {
                round["members"][p.user_id.as_str()] =
                    json!({"name":p.name,"actor":p.id,"state":p.save["svVcCon"],"present":true});
            }
        }
        round["work"] = json!(round["members"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(_, m)| work(&m["state"]))
            .sum::<f64>());
        if now >= end || round["work"].as_f64().unwrap_or(0.) >= rules.required_work_ms {
            settle(state, round, now);
        } else {
            let seq = round["seq"].as_u64().unwrap_or(0);
            // Keep a due hit until every intended account has acknowledged it
            // in its own durable save; absence/disconnect causes no damage.
            let old = round["attacks"].as_array().cloned().unwrap_or_default();
            round["attacks"] = json!(old
                .into_iter()
                .filter(|a| now < a["hitAt"].as_i64().unwrap_or(0) + 2_000
                    || a["targets"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|target| draft
                            .room
                            .players
                            .get(target["id"].as_str().unwrap_or(""))
                            .is_some_and(|p| hit_receipt(p, &id) < a["seq"].as_u64().unwrap_or(0))))
                .collect::<Vec<_>>());
            if now
                >= round["attackAt"]
                    .as_i64()
                    .unwrap_or(start + rules.attack_ms)
                && now + CHARGE + FLIGHT < end
            {
                let mut targets: Vec<_> = draft
                    .room
                    .players
                    .values()
                    .filter(|p| !p.downed && p.hp > 0. && p.x.is_finite() && p.y.is_finite())
                    .map(|p| json!({"id":p.id,"uid":p.user_id,"x":p.x,"y":p.y}))
                    .collect();
                targets.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
                if !targets.is_empty() {
                    let offset = (seq as usize) % targets.len();
                    targets.rotate_left(offset);
                    targets.truncate(rules.attack_targets);
                    round["attacks"].as_array_mut().unwrap().push(
                        json!({"seq":seq+1,"at":now,"hitAt":now+CHARGE+FLIGHT,"targets":targets}),
                    );
                    round["seq"] = json!(seq + 1);
                }
                round["attackAt"] = json!(now + rules.attack_ms);
            }
        }
        round["updated"] = json!(now);
    }
    if b != before && state.save_runtime_document(DOCUMENT, &b).is_err() {
        return;
    }
    for round in b["rounds"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(_, r)| r)
    {
        if round["kq"].is_null()
            && now >= round["start"].as_i64().unwrap_or(i64::MAX)
            && now < round["end"].as_i64().unwrap_or(0)
        {
            attacks(state, &mut draft.room, round, now);
        }
    }
    for p in draft.room.players.values_mut() {
        prune_player_history(p, &b, now);
        claim(state, p, now);
        finish_notice(p, &b);
        if let Some(start) = current(now) {
            let round = &b["rounds"][round_id(start)];
            if now < start {
                if p.save["svVcConAnnouncement"].as_i64() != Some(start) {
                    packet(p, json!({"act":"conBao","x":round["x"],"y":round["y"]}));
                    p.save["svVcConAnnouncement"] = json!(start);
                }
            } else if round["kq"].is_null() {
                show_round(state, p, round, now);
            }
        }
    }
    if draft.publish(state, room, "vc.con.tick") {
        room.social_runtime
            .insert("__van_can_con_tick".into(), json!(now));
    }
}

#[cfg(test)]
#[path = "fishing_con_tests.rs"]
mod tests;
