use crate::config::ServerConfig;
use anyhow::Context;
use chrono::Utc;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, watch, RwLock};
#[cfg(test)]
use uuid::Uuid;

#[path = "account_transactions.rs"]
mod account_transactions;
#[path = "state_enemy_variants.rs"]
pub(crate) mod enemy_variants;
#[path = "state_map_rules.rs"]
mod map_rules;
#[path = "market_persistence.rs"]
mod market_persistence;
pub(crate) use account_transactions::AccountCommitError;
pub(crate) use map_rules::vn_day;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealmStats {
    pub id: String,
    pub name: String,
    pub hp_max: f64,
    pub mp_max: f64,
    pub sp_max: f64,
    pub bp_max: f64,
    pub exp_max: f64,
    pub base_atk: f64,
    pub skill_power: f64,
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    pub fn state() -> Arc<AppState> {
        let dir = std::env::temp_dir().join(format!("pixel-audit-{}", Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("data")).unwrap();
        Arc::new(AppState {
            base_dir: dir.clone(),
            web_dir: dir.join("web"),
            data_dir: dir.join("data"),
            config: RwLock::new(ServerConfig::default()),
            game_data: serde_json::from_str(
                crate::database::seed_document_text("game_data").unwrap(),
            )
            .unwrap(),
            world_data: serde_json::from_str(
                crate::database::seed_document_text("world_data").unwrap(),
            )
            .unwrap(),
            accounts: DashMap::new(),
            username_index: DashMap::new(),
            token_index: DashMap::new(),
            rooms: DashMap::new(),
            online_users: DashMap::new(),
            active_sessions: DashMap::new(),
            connection_metadata: DashMap::new(),
            admin: std::sync::Mutex::new(Default::default()),
            admin_warps: DashMap::new(),
            sects: DashMap::new(),
            market: DashMap::new(),
            market_lock: tokio::sync::Mutex::new(()),
            activity_spectator_lock: std::sync::Mutex::new(()),
            parties: tokio::sync::Mutex::new(Default::default()),
            tournament: tokio::sync::Mutex::new(Default::default()),
            ladder: tokio::sync::Mutex::new(Default::default()),
            territory: tokio::sync::Mutex::new(Default::default()),
            tam_ma: tokio::sync::Mutex::new(Default::default()),
            loot_counter: AtomicU64::new(1),
            db_pool: None,
            postgres_storage: None,
            runtime_documents: std::sync::RwLock::new(
                ["game_data", "world_data", "chien_bang_bots_public"]
                    .into_iter()
                    .map(|key| {
                        (
                            key.to_owned(),
                            serde_json::from_str(crate::database::seed_document_text(key).unwrap())
                                .unwrap(),
                        )
                    })
                    .collect(),
            ),
            account_save_lock: crate::persistence_gate::PersistenceGate::new(),
            account_persist_tx: None,
            sect_persist_tx: None,
            account_persist_ack: None,
            sect_persist_ack: None,
            shutdown_tx: watch::channel(false).0,
        })
    }

    pub fn fail_writes(state: &AppState, fail: bool) {
        // Fail the transactional account/market/sect snapshot independently of
        // document writes, as a rejected SQL statement would in PostgreSQL.
        state
            .runtime_documents
            .write()
            .unwrap()
            .insert("__test_fail_writes".into(), json!(fail));
    }

    pub fn fail_document(state: &AppState, key: &str, fail: bool) {
        state
            .runtime_documents
            .write()
            .unwrap()
            .insert(format!("__test_fail_document_{key}"), json!(fail));
    }

    pub fn saved_accounts(state: &AppState) -> Vec<AccountRecord> {
        serde_json::from_value(
            state
                .runtime_document("__test_accounts")
                .unwrap_or_else(|| json!([])),
        )
        .unwrap()
    }
    pub fn saved_market(state: &AppState) -> Vec<MarketListing> {
        serde_json::from_value(
            state
                .runtime_document("__test_market")
                .unwrap_or_else(|| json!([])),
        )
        .unwrap()
    }
    pub fn saved_sects(state: &AppState) -> Vec<SectRecord> {
        serde_json::from_value(
            state
                .runtime_document("__test_sects")
                .unwrap_or_else(|| json!([])),
        )
        .unwrap()
    }

    pub fn restart(state: &AppState) -> Arc<AppState> {
        let documents = state.runtime_documents.read().unwrap().clone();
        let restarted =
            AppState::new_with_runtime_documents(state.base_dir.clone(), None, documents).unwrap();
        for account in saved_accounts(state) {
            restarted
                .username_index
                .insert(account.username.to_lowercase(), account.user_id.clone());
            restarted
                .token_index
                .insert(account.token.clone(), account.user_id.clone());
            restarted.accounts.insert(account.user_id.clone(), account);
        }
        for listing in saved_market(state) {
            restarted.market.insert(listing.id.clone(), listing);
        }
        for sect in saved_sects(state) {
            restarted.sects.insert(sect.id.clone(), sect);
        }
        restarted
    }

    pub fn player(_state: &Arc<AppState>) -> OnlinePlayer {
        let (tx, _) = mpsc::unbounded_channel();
        let cfg = ServerConfig::default();
        OnlinePlayer {
            id: "test-player".into(),
            user_id: "test-player".into(),
            name: "TestPlayer".into(),
            map_id: "tan_vien".into(),
            khu: 1,
            map_epoch: 1,
            x: 272.0,
            y: 848.0,
            dir: 0,
            state: "idle".into(),
            pose: None,
            fly: 0,
            hp: 100.0,
            hp_max: 100.0,
            mp: 100.0,
            mp_max: 100.0,
            sp: 100.0,
            sp_max: 100.0,
            bp: 40.0,
            bp_max: 40.0,
            atk: 2.0,
            skill_power: 2.0,
            downed: false,
            downed_until_ms: 0,
            revives_used: 0,
            invuln_until_ms: 0,
            skill_ready_at: HashMap::new(),
            meditating: false,
            do_sat: false,
            do_sat_until_ms: 0,
            co_chien: String::new(),
            sect_id: None,
            sect_name: None,
            danh_hieu: None,
            party_id: None,
            duel_target_id: None,
            appearance: json!({"name":"TestPlayer","gender":"male"}),
            save: AccountRecord::default_save(&cfg, "nam_luyen_khi_thanh_van"),
            state_q: 1,
            last_combat_ms: 0,
            tx,
        }
    }
}

pub fn all_realm_stats() -> Vec<RealmStats> {
    vec![
        RealmStats {
            id: "pham_nhan".into(),
            name: "Phàm Nhân".into(),
            hp_max: 100.0,
            mp_max: 0.0,
            sp_max: 20.0,
            bp_max: 40.0,
            exp_max: 0.0,
            base_atk: 2.0,
            skill_power: 2.0,
        },
        RealmStats {
            id: "luyen_khi_1".into(),
            name: "Luyện Khí Tầng 1".into(),
            hp_max: 140.0,
            mp_max: 80.0,
            sp_max: 30.0,
            bp_max: 60.0,
            exp_max: 100.0,
            base_atk: 5.0,
            skill_power: 10.0,
        },
        RealmStats {
            id: "luyen_khi_2".into(),
            name: "Luyện Khí Tầng 2".into(),
            hp_max: 180.0,
            mp_max: 100.0,
            sp_max: 35.0,
            bp_max: 80.0,
            exp_max: 220.0,
            base_atk: 7.0,
            skill_power: 13.0,
        },
        RealmStats {
            id: "luyen_khi_3".into(),
            name: "Luyện Khí Tầng 3".into(),
            hp_max: 230.0,
            mp_max: 125.0,
            sp_max: 40.0,
            bp_max: 105.0,
            exp_max: 400.0,
            base_atk: 9.0,
            skill_power: 16.0,
        },
        RealmStats {
            id: "luyen_khi_4".into(),
            name: "Luyện Khí Tầng 4".into(),
            hp_max: 300.0,
            mp_max: 155.0,
            sp_max: 48.0,
            bp_max: 140.0,
            exp_max: 680.0,
            base_atk: 12.0,
            skill_power: 21.0,
        },
        RealmStats {
            id: "luyen_khi_5".into(),
            name: "Luyện Khí Tầng 5".into(),
            hp_max: 380.0,
            mp_max: 190.0,
            sp_max: 56.0,
            bp_max: 180.0,
            exp_max: 1050.0,
            base_atk: 15.0,
            skill_power: 26.0,
        },
        RealmStats {
            id: "luyen_khi_6".into(),
            name: "Luyện Khí Tầng 6".into(),
            hp_max: 470.0,
            mp_max: 230.0,
            sp_max: 65.0,
            bp_max: 225.0,
            exp_max: 1550.0,
            base_atk: 19.0,
            skill_power: 32.0,
        },
        RealmStats {
            id: "luyen_khi_7".into(),
            name: "Luyện Khí Tầng 7".into(),
            hp_max: 580.0,
            mp_max: 280.0,
            sp_max: 75.0,
            bp_max: 280.0,
            exp_max: 2200.0,
            base_atk: 24.0,
            skill_power: 40.0,
        },
        RealmStats {
            id: "luyen_khi_8".into(),
            name: "Luyện Khí Tầng 8".into(),
            hp_max: 700.0,
            mp_max: 335.0,
            sp_max: 86.0,
            bp_max: 345.0,
            exp_max: 3100.0,
            base_atk: 30.0,
            skill_power: 48.0,
        },
        RealmStats {
            id: "luyen_khi_9".into(),
            name: "Luyện Khí Tầng 9".into(),
            hp_max: 840.0,
            mp_max: 400.0,
            sp_max: 98.0,
            bp_max: 420.0,
            exp_max: 4300.0,
            base_atk: 37.0,
            skill_power: 58.0,
        },
        RealmStats {
            id: "luyen_khi_10".into(),
            name: "Luyện Khí Tầng 10".into(),
            hp_max: 1020.0,
            mp_max: 480.0,
            sp_max: 112.0,
            bp_max: 520.0,
            exp_max: 6000.0,
            base_atk: 46.0,
            skill_power: 70.0,
        },
        RealmStats {
            id: "luyen_khi_11".into(),
            name: "Luyện Khí Tầng 11".into(),
            hp_max: 1220.0,
            mp_max: 570.0,
            sp_max: 128.0,
            bp_max: 630.0,
            exp_max: 8200.0,
            base_atk: 56.0,
            skill_power: 84.0,
        },
        RealmStats {
            id: "luyen_khi_12".into(),
            name: "Luyện Khí Tầng 12".into(),
            hp_max: 1450.0,
            mp_max: 670.0,
            sp_max: 145.0,
            bp_max: 760.0,
            exp_max: 11200.0,
            base_atk: 68.0,
            skill_power: 100.0,
        },
        RealmStats {
            id: "luyen_khi_13".into(),
            name: "Luyện Khí Tầng 13".into(),
            hp_max: 1750.0,
            mp_max: 800.0,
            sp_max: 165.0,
            bp_max: 920.0,
            exp_max: 15000.0,
            base_atk: 82.0,
            skill_power: 120.0,
        },
        RealmStats {
            id: "truc_co_1".into(),
            name: "Trúc Cơ Sơ Kỳ".into(),
            hp_max: 2600.0,
            mp_max: 1200.0,
            sp_max: 240.0,
            bp_max: 1400.0,
            exp_max: 30000.0,
            base_atk: 125.0,
            skill_power: 185.0,
        },
        RealmStats {
            id: "truc_co_2".into(),
            name: "Trúc Cơ Trung Kỳ".into(),
            hp_max: 3800.0,
            mp_max: 1750.0,
            sp_max: 320.0,
            bp_max: 2100.0,
            exp_max: 65000.0,
            base_atk: 180.0,
            skill_power: 265.0,
        },
        RealmStats {
            id: "truc_co_3".into(),
            name: "Trúc Cơ Hậu Kỳ".into(),
            hp_max: 5400.0,
            mp_max: 2500.0,
            sp_max: 420.0,
            bp_max: 3100.0,
            exp_max: 140000.0,
            base_atk: 255.0,
            skill_power: 375.0,
        },
        RealmStats {
            id: "gia_dan".into(),
            name: "Giả Đan".into(),
            hp_max: 7500.0,
            mp_max: 3500.0,
            sp_max: 560.0,
            bp_max: 4500.0,
            exp_max: 300000.0,
            base_atk: 350.0,
            skill_power: 520.0,
        },
        RealmStats {
            id: "ket_dan_1".into(),
            name: "Kết Đan Sơ Kỳ".into(),
            hp_max: 10800.0,
            mp_max: 5000.0,
            sp_max: 750.0,
            bp_max: 6500.0,
            exp_max: 650000.0,
            base_atk: 500.0,
            skill_power: 750.0,
        },
    ]
}

pub fn get_realm_stats(realm_id: &str) -> RealmStats {
    all_realm_stats()
        .into_iter()
        .find(|r| r.id == realm_id)
        .unwrap_or_else(|| all_realm_stats().into_iter().next().unwrap())
}

pub fn next_realm_id(realm_id: &str) -> Option<String> {
    let list = all_realm_stats();
    for i in 0..list.len() {
        if list[i].id == realm_id && i + 1 < list.len() {
            return Some(list[i + 1].id.clone());
        }
    }
    None
}

pub fn build_cs_packet(realm_id: &str, linh_can: Option<&str>) -> Value {
    let rs = get_realm_stats(realm_id);
    let mut em = serde_json::Map::new();
    for r in all_realm_stats() {
        em.insert(r.id, json!(r.exp_max));
    }
    let lcn = linh_can.map(|he| {
        json!({
            "he": he,
            "t": 1,
            "cs": {
                "uyLuc": 0.05,
                "hpMax": 0.05
            }
        })
    });
    json!({
        "op": "cs",
        "v": 1,
        "r": rs.id,
        "cg": {
            "hpMax": rs.hp_max,
            "mpMax": rs.mp_max,
            "spMax": rs.sp_max,
            "bpMax": rs.bp_max,
            "expMax": rs.exp_max
        },
        "atk": rs.base_atk,
        "td": {
            "MP_PER_SEC": 6,
            "HP_PER_SEC": 4,
            "SP_PER_SEC": 3,
            "BP_PER_SEC": 18,
            "EXP_PER_SEC": 2
        },
        "tn": {
            "SP_PER_SEC": 0.75,
            "BP_REGEN_DELAY": 3
        },
        "sp": rs.skill_power,
        "lc": 5.45,
        "em": em,
        "lcn": lcn
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountRecord {
    pub user_id: String,
    pub username: String,
    pub email: String,
    pub linked_email: Option<String>,
    pub linked_email_verified: bool,
    pub recovery_code: Option<String>,
    pub password_hash: String,
    pub token: String,
    pub guest: bool,
    pub has_char: bool,
    pub appearance: Value,
    pub save: Value,
    pub map_id: String,
    pub khu: u32,
    pub x: f64,
    pub y: f64,
    pub dir: i32,
}

impl AccountRecord {
    pub fn default_save(cfg: &ServerConfig, outfit: &str) -> Value {
        let mut bag_map = serde_json::Map::new();
        for (k, v) in &cfg.starter.items {
            bag_map.insert(k.clone(), json!(v));
        }
        json!({
            "questVersion": 12,
            "stage": 0,
            "flags": {
                "so_v8": true,
                "so_v9": true,
                "so_v10": true,
                "so_v11": true,
                "so_v12": true,
                "mo_khoa_huyet_kiem": true,
                "mo_khoa_ngoc_luu_huyet_liem": true,
                "ao_tan_thu_va_1411": true,
                "ao_tan_thu_da_trao": true,
                "vong_cung": ["loi_chuong", null, null, null]
            },
            "kills": 0,
            "patrolKills": 0,
            "seedQuest": { "active": false, "task": null, "collected": {}, "round": 0, "daily": {} },
            "duocCong": 0,
            "dcTanThu": 0,
            "stones": cfg.starter.stones,
            "satNghiep": 0,
            "satNghiepDu": 0,
            "coDen": false,
            "hacThi": {
                "tayNai": {},
                "tayNaiKhoa": {},
                "danh": 0,
                "phieuNgay": { "ngay": 0, "n": 0 },
                "cuopNgay": { "ngay": 0, "n": 0 },
                "congNgay": { "ngay": 0, "mon": {} },
                "giamDen": 0,
                "phatTu": 0,
                "soChuyen": 0,
                "ho": {},
                "le": 0
            },
            "keThu": [],
            "linhCan": null,
            "bag": bag_map,
            "bagSlots": 90,
            "equipment": {
                "vu_khi": null,
                "phap_bao": null,
                "phi_hanh": null,
                "mu": null,
                "ao": outfit,
                "giap": null,
                "giay": null,
                "phap_boi": null,
                "nhan": null,
                "hu_anh": null
            },
            "bound": {},
            "learnedSkills": ["loi_chuong"],
            "activeSkills": ["loi_chuong", null, null, null],
            "equippedPassives": [],
            "realm": cfg.starter.realm,
            "exp": cfg.starter.exp,
            "lenCanhLuc": 0,
            "harvested": {},
            "farm": {},
            "food": {}
        })
    }

    pub fn to_supabase_user(&self) -> Value {
        json!({
            "id": self.user_id,
            "aud": "authenticated",
            "role": "authenticated",
            "email": self.email,
            "user_metadata": {
                "username": self.username,
                "guest": self.guest
            },
            "app_metadata": {
                "provider": "email",
                "lien_ket_email": self.linked_email.clone().unwrap_or_default()
            }
        })
    }
}

#[derive(Debug, Clone)]
pub struct OnlinePlayer {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub map_id: String,
    pub khu: u32,
    pub map_epoch: u32,
    pub x: f64,
    pub y: f64,
    pub dir: i32,
    pub state: String,
    pub pose: Option<String>,
    pub fly: i32,
    pub hp: f64,
    pub hp_max: f64,
    pub mp: f64,
    pub mp_max: f64,
    pub sp: f64,
    pub sp_max: f64,
    pub bp: f64,
    pub bp_max: f64,
    pub atk: f64,
    pub skill_power: f64,
    pub downed: bool,
    pub downed_until_ms: i64,
    /// Số lần đã "Hồi sinh tại chỗ" trên bản đồ hiện tại (tối đa DOWNED_MAX_REVIVES).
    pub revives_used: u32,
    /// Bất tử ngắn sau khi hồi sinh (CONFIG.DOWNED.REVIVE_INVULN = 3s).
    pub invuln_until_ms: i64,
    /// Thời điểm (ms) dùng được lại từng kỹ năng — Skills_DEFS[id].cooldown.
    pub skill_ready_at: std::collections::HashMap<String, i64>,
    pub meditating: bool,
    pub do_sat: bool,
    pub do_sat_until_ms: i64,
    pub co_chien: String,
    pub sect_id: Option<String>,
    pub sect_name: Option<String>,
    pub danh_hieu: Option<String>,
    pub party_id: Option<String>,
    pub duel_target_id: Option<String>,
    pub appearance: Value,
    pub save: Value,
    pub state_q: u64,
    pub last_combat_ms: i64,
    pub tx: mpsc::UnboundedSender<String>,
}

impl OnlinePlayer {
    /// Compare the state produced by `persisted_save` without cloning both saves
    /// and rebuilding their runtime objects on every simulation tick. The
    /// embedded runtime entry is overwritten by `persisted_save`, so it is not
    /// part of the underlying progress comparison.
    pub(crate) fn same_persisted_save(&self, other: &Self) -> bool {
        let same_progress = if self.save == other.save {
            true
        } else if let (Some(left), Some(right)) = (self.save.as_object(), other.save.as_object()) {
            left.len() - usize::from(left.contains_key("_serverRuntime"))
                == right.len() - usize::from(right.contains_key("_serverRuntime"))
                && left
                    .iter()
                    .all(|(key, value)| key == "_serverRuntime" || right.get(key) == Some(value))
        } else {
            false
        };
        same_progress && self.same_persisted_runtime(other)
    }

    /// Runtime vitals, death state and cooldowns must remain in the durable
    /// boundary even when a tick only changes passive observation metadata.
    pub(crate) fn same_persisted_runtime(&self, other: &Self) -> bool {
        self.hp == other.hp
            && self.mp == other.mp
            && self.sp == other.sp
            && self.bp == other.bp
            && self.downed == other.downed
            && self.downed_until_ms == other.downed_until_ms
            && self.revives_used == other.revives_used
            && self.skill_ready_at == other.skill_ready_at
            && self.last_combat_ms == other.last_combat_ms
            && self.invuln_until_ms == other.invuln_until_ms
            && self.do_sat == other.do_sat
            && self.do_sat_until_ms == other.do_sat_until_ms
            && self.co_chien == other.co_chien
    }

    pub fn persisted_save(&self) -> Value {
        let mut save = self.save.clone();
        save["_serverRuntime"] = json!({
            "hp": self.hp, "mp": self.mp, "sp": self.sp, "bp": self.bp,
            "downed": self.downed, "downedUntil": self.downed_until_ms,
            "revivesUsed": self.revives_used, "skillReadyAt": self.skill_ready_at,
            "lastCombat": self.last_combat_ms, "invulnUntil":self.invuln_until_ms,
            "doSat":self.do_sat, "doSatUntil":self.do_sat_until_ms, "coChien":self.co_chien
        });
        save
    }

    pub fn recompute_vitals(&mut self, items_db: &Value) {
        let realm_id = self
            .save
            .get("realm")
            .and_then(|v| v.as_str())
            .unwrap_or("pham_nhan")
            .to_string();
        let rs = get_realm_stats(&realm_id);
        let mut hp_bonus = 0.0;
        let mut mp_bonus = 0.0;
        let mut sp_bonus = 0.0;
        let mut bp_bonus = 0.0;
        let mut atk_bonus = 0.0;

        if let Some(eq) = self.save.get("equipment").and_then(|v| v.as_object()) {
            for (_slot, item_val) in eq {
                if let Some(item_id) = item_val.as_str() {
                    if let Some(idef) = items_db.get(item_id) {
                        hp_bonus += idef.get("hpBonus").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        mp_bonus += idef.get("mpBonus").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        sp_bonus += idef.get("spBonus").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        bp_bonus += idef.get("bpBonus").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        atk_bonus += idef.get("atkBonus").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    }
                }
            }
        }

        self.hp_max = (rs.hp_max + hp_bonus).max(1.0);
        self.mp_max = (rs.mp_max + mp_bonus).max(0.0);
        self.sp_max = (rs.sp_max + sp_bonus).max(1.0);
        self.bp_max = (rs.bp_max + bp_bonus).max(0.0);
        self.atk = (rs.base_atk + atk_bonus).max(1.0);
        self.skill_power = rs.skill_power;

        if self.hp > self.hp_max || self.hp <= 0.0 && !self.downed {
            self.hp = self.hp_max;
        }
        if self.mp > self.mp_max {
            self.mp = self.mp_max;
        }
        if self.sp > self.sp_max {
            self.sp = self.sp_max;
        }
        if self.bp > self.bp_max {
            self.bp = self.bp_max;
        }
    }

    pub fn to_snap_json(&self) -> Value {
        let realm_id = self
            .save
            .get("realm")
            .and_then(|v| v.as_str())
            .unwrap_or("pham_nhan");
        json!({
            "id": self.id,
            "name": self.name,
            "x": self.x.round() as i32,
            "y": self.y.round() as i32,
            "dir": self.dir,
            "st": self.state,
            "ps": self.pose,
            "fly": self.fly,
            "hp": self.hp.round() as i32,
            "hpMax": self.hp_max.round() as i32,
            "mp": self.mp.round() as i32,
            "mpMax": self.mp_max.round() as i32,
            "bp": self.bp.round() as i32,
            "bpMax": self.bp_max.round() as i32,
            "realmId": realm_id,
            "cfg": self.appearance,
            "doSat": self.do_sat,
            "coChien": self.co_chien,
            "sect": self.sect_name,
            "danhHieu": self.danh_hieu
        })
    }
}

#[derive(Debug, Clone)]
pub struct EnemyInstance {
    pub id: String,
    pub enemy_type: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub spawn_x: f64,
    pub spawn_y: f64,
    pub dir: i32,
    pub state: String,
    pub hp: f64,
    pub hp_max: f64,
    pub atk: f64,
    pub exp: i64,
    pub range: f64,
    pub speed: f64,
    pub aggressive: bool,
    pub is_boss: bool,
    /// Only catalog map spawns can produce ordinary variant quest progress/loot.
    pub natural_spawn: bool,
    pub mutant: bool,
    pub variant_base: Option<(f64, f64, i64)>,
    pub dead: bool,
    pub respawn_at_ms: i64,
    pub aggro_target: Option<String>,
    pub last_attack_ms: i64,
    pub burn_t: f64,
    pub burn_dps: f64,
    pub poison_t: f64,
    pub poison_dps: f64,
    pub slow_t: f64,
    pub stun_t: f64,
    /// Tầm phát hiện người chơi (ENEMY_DEFS.aggro, px). 0 = quái thụ động, chỉ đánh trả khi bị đánh.
    pub aggro_range: f64,
    /// Bán kính đi lang thang quanh điểm sinh (ENEMY_DEFS.wanderRadius, px).
    pub wander_radius: f64,
    /// Thời gian đứng nghỉ giữa 2 lần đi lang thang (ENEMY_DEFS.wanderPause, giây).
    pub wander_pause: f64,
    /// Khoảng cách tối đa rời điểm sinh khi đuổi (ENEMY_DEFS.leashRange, px).
    pub leash_range: f64,
    /// Hồi chiêu đòn chạm (ENEMY_DEFS.hitCooldown, ms).
    pub hit_cooldown_ms: i64,
    /// Thời gian hồi sinh (ENEMY_DEFS.respawnSec, giây; 0 = mặc định).
    pub respawn_sec: i64,
    pub wander_x: f64,
    pub wander_y: f64,
    pub next_wander_ms: i64,
}

impl EnemyInstance {
    pub fn to_snap_json(&self) -> Value {
        json!({
            "id": self.id,
            "t": self.enemy_type,
            "x": self.x.round() as i32,
            "y": self.y.round() as i32,
            "dir": self.dir,
            "st": if self.dead { "dead" } else { &self.state },
            "d": self.dead,
            "hp": self.hp.max(0.0).round() as i32,
            "hm": self.hp_max.round() as i32,
            "mu": self.mutant,
            "bn": self.burn_t.round() as i32,
            "bd": self.burn_dps.round() as i32,
            "pn": self.poison_t.round() as i32,
            "pd": self.poison_dps.round() as i32,
            "sl": self.slow_t.round() as i32,
            "zn": self.stun_t.round() as i32
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroundLoot {
    pub id: String,
    pub item_id: String,
    pub qty: u32,
    pub x: f64,
    pub y: f64,
    pub owner_id: Option<String>,
    pub expires_at_ms: i64,
}

impl GroundLoot {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "itemId": self.item_id,
            "item": self.item_id,
            "qty": self.qty,
            "n": self.qty,
            "owner": self.owner_id,
            "tm": if self.item_id == "tui_mu_tru_vat" { 1 } else { 0 },
            "x": self.x.round() as i32,
            "y": self.y.round() as i32
        })
    }
}

#[derive(Clone)]
pub struct MapRoom {
    pub map_id: String,
    pub khu: u32,
    pub snap_sq: u64,
    pub(crate) snapshot_cache: crate::snapshot_delta::SnapshotCache,
    pub players: HashMap<String, OnlinePlayer>,
    /// Slots held between destination admission and durable room insertion.
    /// Kept outside the async room lock so cancelled travel releases its slot.
    pub(crate) admission_reservations: Arc<std::sync::Mutex<HashMap<String, usize>>>,
    pub enemies: HashMap<String, EnemyInstance>,
    pub loot: HashMap<String, GroundLoot>,
    pub formations: HashMap<String, Value>,
    /// Room-owned transient projectiles, damage ticks and crowd control.
    pub combat_effects: HashMap<String, Value>,
    /// Activity-owned carts, deadlines, and damage ledgers for this map instance.
    pub social_runtime: HashMap<String, Value>,
    pub formation_disconnects: HashMap<String, OnlinePlayer>,
    pub formation_rev: u64,
    pub formation_action_at: HashMap<String, i64>,
    pub formation_requests: HashMap<(String, String), (Option<String>, i64)>,
    pub duel_invites: HashMap<(String, String), i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SectRecord {
    pub id: String,
    pub ten: String,
    pub phe: String,
    pub chu_id: String,
    pub chu_ten: String,
    pub cap: u32,
    pub quy: i64,
    pub thong_bao: String,
    pub co: Value,
    pub thanh_vien: Vec<Value>,
    pub don_xin: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarketListing {
    pub id: String,
    pub seller_id: String,
    pub seller_name: String,
    pub item_id: String,
    pub qty: u32,
    pub price: i64,
    pub created_at: i64,
    #[serde(default)]
    pub sold: bool,
    #[serde(default)]
    pub claimed: bool,
    /// Server-authored auction escrow shares the existing atomic market journal.
    /// Ordinary listings omit this field, including all pre-auction save files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auction: Option<Value>,
}

#[derive(Clone)]
pub(crate) struct ConnectionMetadata {
    pub session_id: String,
    pub peer_ip: std::net::IpAddr,
    pub protocol: u32,
}

pub struct AppState {
    pub base_dir: PathBuf,
    pub web_dir: PathBuf,
    pub data_dir: PathBuf,
    pub config: RwLock<ServerConfig>,
    pub game_data: Value,
    pub world_data: Value,
    pub accounts: DashMap<String, AccountRecord>, // user_id -> AccountRecord
    pub username_index: DashMap<String, String>,  // lowercase username -> user_id
    pub token_index: DashMap<String, String>,     // token -> user_id
    pub rooms: DashMap<String, Arc<RwLock<MapRoom>>>, // "{map_id}:{khu}" -> MapRoom
    pub online_users: DashMap<String, (String, u32)>, // player_id -> (map_id, khu)
    /// One authenticated socket may mutate an account at a time, including before character creation.
    pub active_sessions: DashMap<String, String>,
    /// Transport metadata is never restored from character saves or client commands.
    pub(crate) connection_metadata: DashMap<String, ConnectionMetadata>,
    pub admin: std::sync::Mutex<crate::admin::AdminStore>,
    /// Server-authored transfers consumed by the owning socket's transport tick.
    pub admin_warps: DashMap<String, Value>,
    pub sects: DashMap<String, SectRecord>, // sect_id -> SectRecord
    pub market: DashMap<String, MarketListing>, // listing_id -> MarketListing
    pub market_lock: tokio::sync::Mutex<()>,
    pub(crate) activity_spectator_lock: std::sync::Mutex<()>,
    pub parties: tokio::sync::Mutex<crate::systems::multiplayer::PartyRegistry>,
    pub tournament: tokio::sync::Mutex<crate::systems::tournament::TournamentRegistry>,
    pub ladder: tokio::sync::Mutex<crate::systems::social_competitions::LadderRegistry>,
    pub territory: tokio::sync::Mutex<crate::systems::social_competitions::TerritoryRegistry>,
    pub tam_ma: tokio::sync::Mutex<crate::systems::social_activities::TamMaRegistry>,
    pub loot_counter: AtomicU64,
    pub db_pool: Option<sqlx::PgPool>,
    pub(crate) postgres_storage: Option<crate::postgres_storage::PostgresStorage>,
    runtime_documents: std::sync::RwLock<HashMap<String, Value>>,
    account_save_lock: crate::persistence_gate::PersistenceGate,
    account_persist_tx: Option<watch::Sender<(u64, Vec<AccountRecord>)>>,
    sect_persist_tx: Option<watch::Sender<(u64, Vec<SectRecord>)>>,
    account_persist_ack: Option<watch::Receiver<u64>>,
    sect_persist_ack: Option<watch::Receiver<u64>>,
    shutdown_tx: watch::Sender<bool>,
}

struct DatabaseWriteError {
    error: std::io::Error,
    published: bool,
}

impl AppState {
    /// PostgreSQL is the only runtime storage backend. Catalogs and configuration
    /// are hydrated from its SQL documents before the server starts accepting traffic.
    pub fn new_with_runtime_documents(
        base_dir: PathBuf,
        db_pool: Option<sqlx::PgPool>,
        runtime_documents: HashMap<String, Value>,
    ) -> anyhow::Result<Arc<Self>> {
        let postgres_storage = db_pool
            .as_ref()
            .map(crate::postgres_storage::PostgresStorage::start)
            .transpose()?;
        Self::new_with_runtime_documents_and_storage(
            base_dir,
            db_pool,
            runtime_documents,
            postgres_storage,
        )
    }

    pub(crate) fn new_with_runtime_documents_and_storage(
        base_dir: PathBuf,
        db_pool: Option<sqlx::PgPool>,
        mut runtime_documents: HashMap<String, Value>,
        postgres_storage: Option<crate::postgres_storage::PostgresStorage>,
    ) -> anyhow::Result<Arc<Self>> {
        anyhow::ensure!(db_pool.is_some() || cfg!(test), "PostgreSQL is required");
        anyhow::ensure!(
            postgres_storage
                .as_ref()
                .is_some_and(|storage| !storage.authority_lost())
                || (cfg!(test) && db_pool.is_none()),
            "PostgreSQL writer authority must be acquired before loading runtime state"
        );
        let web_dir = base_dir.join("web");
        let data_dir = base_dir.join("data");
        let cfg: ServerConfig = runtime_documents
            .get("server_config")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .context("Invalid SQL server_config")?
            .unwrap_or_default();
        cfg.validate()?;
        let game_data = runtime_documents
            .get("game_data")
            .cloned()
            .context("SQL game_data catalog is missing")?;
        let world_data = runtime_documents
            .get("world_data")
            .cloned()
            .context("SQL world_data catalog is missing")?;
        anyhow::ensure!(
            game_data.get("ITEMS").and_then(Value::as_object).is_some(),
            "SQL game_data must contain ITEMS"
        );
        anyhow::ensure!(
            world_data
                .get("MapData")
                .and_then(Value::as_object)
                .is_some(),
            "SQL world_data must contain MapData"
        );
        let tournament = runtime_documents
            .get("tournaments")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .context("Invalid SQL tournaments")?
            .unwrap_or_default();
        let ladder = runtime_documents
            .get("ladder")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .context("Invalid SQL ladder")?
            .unwrap_or_default();
        let territory = runtime_documents
            .get("territory")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .context("Invalid SQL territory")?
            .unwrap_or_default();
        let admin = runtime_documents
            .get("admin_state")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .context("Invalid SQL admin_state")?
            .unwrap_or_default();
        for (key, value) in [
            ("server_config", serde_json::to_value(&cfg)?),
            ("admin_state", serde_json::to_value(&admin)?),
            ("tournaments", serde_json::to_value(&tournament)?),
            ("ladder", serde_json::to_value(&ladder)?),
            ("territory", serde_json::to_value(&territory)?),
            ("giftcodes", json!({})),
        ] {
            runtime_documents.entry(key.to_owned()).or_insert(value);
        }
        Ok(Arc::new(Self {
            base_dir,
            web_dir,
            data_dir,
            config: RwLock::new(cfg),
            game_data,
            world_data,
            accounts: DashMap::new(),
            username_index: DashMap::new(),
            token_index: DashMap::new(),
            rooms: DashMap::new(),
            online_users: DashMap::new(),
            active_sessions: DashMap::new(),
            connection_metadata: DashMap::new(),
            admin: std::sync::Mutex::new(admin),
            admin_warps: DashMap::new(),
            sects: DashMap::new(),
            market: DashMap::new(),
            market_lock: tokio::sync::Mutex::new(()),
            activity_spectator_lock: std::sync::Mutex::new(()),
            parties: tokio::sync::Mutex::new(Default::default()),
            tournament: tokio::sync::Mutex::new(tournament),
            ladder: tokio::sync::Mutex::new(ladder),
            territory: tokio::sync::Mutex::new(territory),
            tam_ma: tokio::sync::Mutex::new(Default::default()),
            loot_counter: AtomicU64::new(1),
            db_pool,
            postgres_storage,
            runtime_documents: std::sync::RwLock::new(runtime_documents),
            account_save_lock: crate::persistence_gate::PersistenceGate::new(),
            account_persist_tx: None,
            sect_persist_tx: None,
            account_persist_ack: None,
            sect_persist_ack: None,
            shutdown_tx: watch::channel(false).0,
        }))
    }

    pub(crate) fn transaction_storage_ready(&self) -> bool {
        self.postgres_storage
            .as_ref()
            .is_some_and(|storage| !storage.authority_lost())
            || (cfg!(test) && self.db_pool.is_none())
    }

    /// Persist an independent SQL document through the transaction-owning writer.
    pub fn save_runtime_document(&self, key: &str, value: &Value) -> anyhow::Result<()> {
        anyhow::ensure!(
            !key.is_empty()
                && key != "."
                && key != ".."
                && key
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')),
            "Invalid runtime document key"
        );
        // Acknowledgements can wake request threads in a different order from
        // the SQL worker. Serialize cache publication with the durable write.
        let mut documents = self
            .runtime_documents
            .write()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(storage) = &self.postgres_storage {
            if let Err(failure) = storage.put_document(key, value) {
                if failure.published {
                    documents.insert(key.to_owned(), value.clone());
                }
                anyhow::bail!(failure.error);
            }
        } else {
            anyhow::ensure!(
                cfg!(test) && self.db_pool.is_none(),
                "PostgreSQL document writer is unavailable"
            );
            #[cfg(test)]
            anyhow::ensure!(
                documents.get(&format!("__test_fail_document_{key}")) != Some(&json!(true)),
                "Injected SQL document write failure"
            );
        }
        documents.insert(key.to_owned(), value.clone());
        Ok(())
    }

    /// Freeze account-derived facts before a staged player reward uses them.
    /// Preparation shares the exclusive account barrier with deletion, so the
    /// first snapshot cannot lose a participant between ranking and SQL save.
    /// This document must contain no reward-delivery receipt: delivery remains
    /// in the caller's normal player transaction and may safely roll back.
    pub(crate) fn prepare_account_independent_document(
        &self,
        key: &str,
        prepare: impl FnOnce(Option<Value>) -> anyhow::Result<Value>,
    ) -> anyhow::Result<Value> {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        market_persistence::recover_for_state(self)?;
        let before = self.runtime_document(key);
        let document = prepare(before.clone())?;
        if before.as_ref() != Some(&document) {
            self.save_runtime_document(key, &document)?;
        }
        Ok(document)
    }

    /// Returns a cloned in-memory copy of an already loaded runtime document.
    pub fn runtime_document(&self, key: &str) -> Option<Value> {
        self.runtime_documents
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .get(key)
            .cloned()
    }

    /// Inspect a small projection without cloning an entire shared ledger.
    /// The callback must only read the supplied value: it must not re-enter
    /// AppState, acquire the account barrier, or write a runtime document.
    pub(crate) fn inspect_runtime_document<R>(
        &self,
        key: &str,
        inspect: impl FnOnce(Option<&Value>) -> R,
    ) -> R {
        let documents = self
            .runtime_documents
            .read()
            .unwrap_or_else(|error| error.into_inner());
        inspect(documents.get(key))
    }

    /// Write only existing accounts. The caller holds the shared persistence
    /// barrier and the corresponding account stripes through cache publication.
    /// This path must not acquire runtime_documents: unrelated online accounts
    /// can then reach the SQL worker together for a bounded group commit.
    fn commit_accounts_patch(
        &self,
        accounts: Vec<AccountRecord>,
    ) -> Result<(), DatabaseWriteError> {
        if let Some(storage) = &self.postgres_storage {
            return storage
                .commit_accounts(accounts)
                .map_err(|failure| DatabaseWriteError {
                    published: failure.published,
                    error: std::io::Error::other(failure.error),
                });
        }
        #[cfg(test)]
        if self.db_pool.is_none() {
            let mut cached = self
                .runtime_documents
                .write()
                .unwrap_or_else(|error| error.into_inner());
            if cached.get("__test_fail_writes") == Some(&json!(true)) {
                return Err(DatabaseWriteError {
                    published: false,
                    error: std::io::Error::other("Injected SQL account patch failure"),
                });
            }
            let mut saved: Vec<AccountRecord> = cached
                .get("__test_accounts")
                .and_then(|value| serde_json::from_value(value.clone()).ok())
                .unwrap_or_else(|| {
                    self.accounts
                        .iter()
                        .map(|row| row.value().clone())
                        .collect()
                });
            for account in accounts {
                if let Some(before) = saved.iter_mut().find(|row| row.user_id == account.user_id) {
                    *before = account;
                } else {
                    // Some tests enroll accounts directly rather than through
                    // the credential transaction helper. Production SQL does
                    // not allow a patch to create an account.
                    saved.push(account);
                }
            }
            cached.insert(
                "__test_accounts".into(),
                serde_json::to_value(saved).unwrap(),
            );
            cached.entry("__test_market".into()).or_insert_with(|| {
                serde_json::to_value(
                    self.market
                        .iter()
                        .map(|row| row.value().clone())
                        .collect::<Vec<_>>(),
                )
                .unwrap()
            });
            cached.entry("__test_sects".into()).or_insert_with(|| {
                serde_json::to_value(
                    self.sects
                        .iter()
                        .map(|row| row.value().clone())
                        .collect::<Vec<_>>(),
                )
                .unwrap()
            });
            return Ok(());
        }
        Err(DatabaseWriteError {
            published: false,
            error: std::io::Error::other("PostgreSQL transaction worker is unavailable"),
        })
    }

    /// The exclusive account_save_lock is held by full-snapshot/escrow writers.
    fn commit_database_snapshot(
        &self,
        accounts: Vec<AccountRecord>,
        market: Option<Vec<MarketListing>>,
        sects: Option<Vec<SectRecord>>,
    ) -> Result<(), DatabaseWriteError> {
        self.commit_database_snapshot_documents(accounts, market, sects, Vec::new())
    }

    fn commit_database_snapshot_documents(
        &self,
        accounts: Vec<AccountRecord>,
        market: Option<Vec<MarketListing>>,
        sects: Option<Vec<SectRecord>>,
        documents: Vec<(String, Value)>,
    ) -> Result<(), DatabaseWriteError> {
        if documents.iter().any(|(key, _)| {
            key.is_empty()
                || key == "."
                || key == ".."
                || !key
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
        }) {
            return Err(DatabaseWriteError {
                published: false,
                error: std::io::Error::other("Invalid runtime document key"),
            });
        }
        let mut cached = self
            .runtime_documents
            .write()
            .unwrap_or_else(|error| error.into_inner());
        let Some(storage) = &self.postgres_storage else {
            #[cfg(test)]
            if self.db_pool.is_none()
                && cached.get("__test_fail_writes") != Some(&json!(true))
                && !documents.iter().any(|(key, _)| {
                    cached.get(&format!("__test_fail_document_{key}")) == Some(&json!(true))
                })
            {
                cached.insert(
                    "__test_accounts".into(),
                    serde_json::to_value(&accounts).unwrap(),
                );
                let market = market.unwrap_or_else(|| {
                    self.market
                        .iter()
                        .map(|entry| entry.value().clone())
                        .collect()
                });
                let sects = sects.unwrap_or_else(|| {
                    self.sects
                        .iter()
                        .map(|entry| entry.value().clone())
                        .collect()
                });
                cached.insert(
                    "__test_market".into(),
                    serde_json::to_value(market).unwrap(),
                );
                cached.insert("__test_sects".into(), serde_json::to_value(sects).unwrap());
                for (key, value) in documents {
                    cached.insert(key, value);
                }
                return Ok(());
            }
            return Err(DatabaseWriteError {
                published: false,
                error: std::io::Error::other("PostgreSQL transaction worker is unavailable"),
            });
        };
        let write = storage
            .commit(crate::postgres_storage::Snapshot {
                accounts,
                market: market
                    .unwrap_or_else(|| self.market.iter().map(|e| e.value().clone()).collect()),
                sects: sects
                    .unwrap_or_else(|| self.sects.iter().map(|e| e.value().clone()).collect()),
                documents: documents.clone(),
            })
            .map_err(|failure| DatabaseWriteError {
                published: failure.published,
                error: std::io::Error::other(failure.error),
            });
        if !write.as_ref().is_err_and(|failure| !failure.published) {
            for (key, value) in documents {
                cached.insert(key, value);
            }
        }
        write
    }

    pub fn save_accounts(&self) {
        if let Err(err) = self.try_save_accounts() {
            tracing::error!(%err, "Cannot atomically save accounts");
        }
    }

    pub(crate) fn try_save_accounts(&self) -> anyhow::Result<()> {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        market_persistence::recover_for_state(self)?;
        let list: Vec<AccountRecord> = self.accounts.iter().map(|r| r.value().clone()).collect();
        self.commit_database_snapshot(list, None, None)
            .map_err(|e| anyhow::anyhow!(e.error))
    }

    pub fn save_sects(&self) {
        if let Err(err) = self.try_save_sects() {
            tracing::error!(%err, "Cannot atomically save sects");
        }
    }

    pub(crate) fn try_save_sects(&self) -> anyhow::Result<()> {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        market_persistence::recover_for_state(self)?;
        let list: Vec<SectRecord> = self.sects.iter().map(|r| r.value().clone()).collect();
        let accounts = self.accounts.iter().map(|r| r.value().clone()).collect();
        self.commit_database_snapshot(accounts, None, Some(list))
            .map_err(|e| anyhow::anyhow!(e.error))
    }

    pub fn begin_shutdown(&self) {
        self.shutdown_tx.send_replace(true);
    }

    pub fn shutdown_receiver(&self) -> watch::Receiver<bool> {
        self.shutdown_tx.subscribe()
    }

    pub async fn wait_for_sessions(&self) {
        while !self.active_sessions.is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }

    /// Include authoritative live progress (including tick-only changes) in durable snapshots.
    pub async fn checkpoint(&self) -> anyhow::Result<()> {
        let rooms: Vec<_> = self.rooms.iter().map(|r| r.value().clone()).collect();
        let mut failure = None;
        for room in rooms {
            let room = room.read().await;
            // Hold the room until commit so gameplay cannot overtake this
            // checkpoint and then be replaced by an older player copy.
            let mut players: Vec<_> = room
                .players
                .values()
                .chain(room.formation_disconnects.values())
                .filter(|player| self.accounts.contains_key(&player.user_id))
                .cloned()
                .collect();
            if !players.is_empty() {
                if let Err(error) =
                    self.transact_players_state(&mut players, |_| (json!({"ok":true}), true))
                {
                    failure = Some(anyhow::anyhow!(error));
                }
            }
        }
        // Also checkpoint offline accounts and sects through the same SQL boundary.
        let remaining = self.try_save_accounts();
        if let Some(error) = failure {
            return Err(error);
        }
        remaining
    }

    /// Wait until the latest queued snapshots have been durably acknowledged by PostgreSQL.
    /// Call after the final save; the shutdown caller controls the maximum wait time.
    pub async fn flush_persistence(&self) -> anyhow::Result<()> {
        let account_revision = self.account_persist_tx.as_ref().map(|tx| tx.borrow().0);
        let sect_revision = self.sect_persist_tx.as_ref().map(|tx| tx.borrow().0);
        let wait = |ack: Option<watch::Receiver<u64>>, revision: Option<u64>| async move {
            if let (Some(mut ack), Some(revision)) = (ack, revision) {
                loop {
                    if *ack.borrow_and_update() >= revision {
                        break;
                    }
                    ack.changed()
                        .await
                        .context("PostgreSQL persistence worker stopped before final save")?;
                }
            }
            Ok::<(), anyhow::Error>(())
        };
        tokio::try_join!(
            wait(self.account_persist_ack.clone(), account_revision),
            wait(self.sect_persist_ack.clone(), sect_revision),
        )?;
        Ok(())
    }

    pub fn save_market(&self) {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Err(err) = market_persistence::recover_for_state(self) {
            tracing::error!(%err, "Cannot recover pending market transaction; refusing a newer market snapshot");
            return;
        }
        let list: Vec<MarketListing> = self.market.iter().map(|r| r.value().clone()).collect();
        let accounts = self.accounts.iter().map(|r| r.value().clone()).collect();
        if let Err(error) = self.commit_database_snapshot(accounts, Some(list), None) {
            tracing::error!(%error.error, "Cannot commit market to PostgreSQL");
        }
    }

    pub fn vetnut_connection(&self, player_id: &str) -> Option<(String, u32)> {
        let metadata = self.connection_metadata.get(player_id)?;
        let session = self.active_sessions.get(player_id)?;
        (session.value() == &metadata.session_id)
            .then(|| (metadata.peer_ip.to_string(), metadata.protocol))
    }

    fn base_map_def(&self, map_id: &str) -> Option<&Value> {
        let md = self.world_data.get("MapData")?.as_object()?;
        if let Some(v) = md.get(map_id) {
            return Some(v);
        }
        let upper = map_id.to_uppercase();
        if let Some(v) = md.get(&upper) {
            return Some(v);
        }
        md.values()
            .find(|v| v.get("id").and_then(Value::as_str) == Some(map_id))
    }

    /// Movement only needs immutable geometry. Avoid cloning/materializing a
    /// complete daily map and spawn catalog for every movement intent.
    pub fn map_pixel_bounds(&self, map_id: &str) -> Option<(f64, f64)> {
        let dynamic_map;
        let map = if let Some(map) = self.base_map_def(map_id) {
            map
        } else {
            dynamic_map = crate::systems::social_activities::map_definition(map_id)?;
            &dynamic_map
        };
        Some({
            (
                map.get("width").and_then(Value::as_f64).unwrap_or(40.0) * 32.0,
                map.get("height").and_then(Value::as_f64).unwrap_or(30.0) * 32.0,
            )
        })
    }

    pub fn find_map_def(&self, map_id: &str) -> Option<Value> {
        self.base_map_def(map_id)
            .map(|map| map_rules::daily_map(map.clone(), Self::now_ms()))
            .or_else(|| crate::systems::social_activities::map_definition(map_id))
    }

    pub fn get_or_create_room(&self, map_id: &str, khu: u32) -> Arc<RwLock<MapRoom>> {
        let key = format!("{}:{}", map_id, khu);
        if let Some(r) = self.rooms.get(&key) {
            return r.value().clone();
        }

        let mut enemies = HashMap::new();
        let enemy_defs = self.world_data.get("ENEMY_DEFS");
        if let Some(map_def) = self.find_map_def(map_id) {
            if let Some(spawns) = map_def.get("enemies").and_then(|v| v.as_array()) {
                for sp in spawns {
                    let eid = sp
                        .get("id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let etype = sp
                        .get("type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if eid.is_empty() || etype.is_empty() {
                        continue;
                    }
                    let tx = sp.get("tx").and_then(|v| v.as_f64()).unwrap_or(10.0);
                    let ty = sp.get("ty").and_then(|v| v.as_f64()).unwrap_or(10.0);
                    let px = tx * 32.0 + 16.0;
                    let py = ty * 32.0 + 16.0;

                    let edef = enemy_defs.and_then(|d| d.get(&etype));
                    let name = edef
                        .and_then(|d| d.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or(&etype)
                        .to_string();
                    let hp_max = edef
                        .and_then(|d| d.get("hp"))
                        .and_then(|v| v.as_f64())
                        .filter(|v| *v > 0.0)
                        .unwrap_or(60.0);
                    let num = |key: &str| edef.and_then(|d| d.get(key)).and_then(|v| v.as_f64());
                    // Catalog world_data ENEMY_DEFS dùng contactDmg / aggro / wanderRadius...
                    let atk = num("contactDmg")
                        .or_else(|| num("damage"))
                        .unwrap_or(6.0)
                        .max(0.0);
                    let exp = edef
                        .and_then(|d| d.get("exp"))
                        .and_then(|v| v.as_i64())
                        .filter(|v| *v > 0)
                        .unwrap_or(15);
                    let range = num("attackRange")
                        .or_else(|| num("hitRadius"))
                        .unwrap_or(32.0);
                    let speed = num("speed").unwrap_or(48.0).max(0.0);
                    let aggro_range = num("aggro").unwrap_or(0.0).max(0.0);
                    let aggressive = aggro_range > 0.0
                        || edef
                            .and_then(|d| d.get("aggressive"))
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                    let aggro_range = if aggro_range > 0.0 {
                        aggro_range
                    } else if aggressive {
                        110.0
                    } else {
                        0.0
                    };
                    let wander_radius = num("wanderRadius").unwrap_or(0.0).max(0.0);
                    let wander_pause = num("wanderPause").unwrap_or(1.5).max(0.2);
                    let leash_range = num("leashRange").filter(|v| *v > 0.0).unwrap_or(300.0);
                    let hit_cooldown_ms =
                        (num("hitCooldown").unwrap_or(1.4).max(0.3) * 1000.0) as i64;
                    let respawn_sec = num("respawnSec").unwrap_or(0.0).max(0.0) as i64;
                    let is_boss = edef
                        .and_then(|d| d.get("isBoss"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);

                    let mut enemy = EnemyInstance {
                        id: eid,
                        enemy_type: etype,
                        name,
                        x: px,
                        y: py,
                        spawn_x: px,
                        spawn_y: py,
                        dir: 0,
                        state: "idle".to_string(),
                        hp: hp_max,
                        hp_max,
                        atk,
                        exp,
                        range,
                        speed,
                        aggressive,
                        is_boss,
                        natural_spawn: true,
                        mutant: false,
                        variant_base: None,
                        dead: false,
                        respawn_at_ms: 0,
                        aggro_target: None,
                        last_attack_ms: 0,
                        burn_t: 0.0,
                        burn_dps: 0.0,
                        poison_t: 0.0,
                        poison_dps: 0.0,
                        slow_t: 0.0,
                        stun_t: 0.0,
                        aggro_range,
                        wander_radius,
                        wander_pause,
                        leash_range,
                        hit_cooldown_ms,
                        respawn_sec,
                        wander_x: px,
                        wander_y: py,
                        next_wander_ms: 0,
                    };
                    enemy.reroll_variant(&self.game_data, &self.world_data, rand::random());
                    enemies.insert(enemy.id.clone(), enemy);
                }
            }
        }

        let mut room = MapRoom {
            map_id: map_id.to_string(),
            khu,
            snap_sq: 0,
            snapshot_cache: Default::default(),
            players: HashMap::new(),
            admission_reservations: Default::default(),
            enemies,
            loot: HashMap::new(),
            formations: HashMap::new(),
            combat_effects: HashMap::new(),
            social_runtime: HashMap::new(),
            formation_disconnects: HashMap::new(),
            formation_rev: 0,
            formation_action_at: HashMap::new(),
            formation_requests: HashMap::new(),
            duel_invites: HashMap::new(),
        };
        crate::systems::formation::restore_room(self, &mut room, Self::now_ms());
        let room = Arc::new(RwLock::new(room));
        // A concurrent first join must not replace another room containing players.
        self.rooms.entry(key).or_insert(room).clone()
    }

    pub fn next_loot_id(&self) -> String {
        let id = self.loot_counter.fetch_add(1, Ordering::Relaxed);
        format!("loot_{}", id)
    }

    pub fn now_ms() -> i64 {
        Utc::now().timestamp_millis()
    }

    #[cfg(test)]
    pub fn create_or_get_guest(&self, guest_name: &str, cfg: &ServerConfig) -> AccountRecord {
        // A display name is never a credential. Always allocate a fresh guest identity.
        let hint: String = guest_name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(12)
            .collect();
        let clean_name = format!(
            "{}_{}",
            if hint.is_empty() { "guest" } else { &hint },
            Uuid::new_v4().simple()
        );
        let user_id = Uuid::new_v4().to_string();
        let token = format!("tok_{}", Uuid::new_v4().simple());
        let acc = AccountRecord {
            user_id: user_id.clone(),
            username: clean_name.clone(),
            email: format!("{}@players.phamnhan.game", clean_name),
            linked_email: None,
            linked_email_verified: false,
            recovery_code: None,
            password_hash: "guest".to_string(),
            token: token.clone(),
            guest: true,
            has_char: false,
            appearance: json!({}),
            save: AccountRecord::default_save(cfg, "nam_luyen_khi_thanh_van"),
            map_id: cfg.starter.map_id.clone(),
            khu: 1,
            x: (cfg.starter.spawn_tx as f64) * 32.0 + 16.0,
            y: (cfg.starter.spawn_ty as f64) * 32.0 + 16.0,
            dir: 0,
        };
        self.insert_account_durable(acc.clone())
            .expect("test guest must be durably enrolled");
        acc
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;

    #[test]
    fn rift_connection_metadata_requires_current_authenticated_socket() {
        let state = test_support::state();
        let id = "transport-identity";
        assert_eq!(state.vetnut_connection(id), None);
        state.connection_metadata.insert(
            id.into(),
            ConnectionMetadata {
                session_id: "socket-a".into(),
                peer_ip: "2001:db8::17".parse().unwrap(),
                protocol: 28,
            },
        );
        assert_eq!(state.vetnut_connection(id), None);
        state.active_sessions.insert(id.into(), "socket-a".into());
        assert_eq!(
            state.vetnut_connection(id),
            Some(("2001:db8::17".into(), 28))
        );
        state.active_sessions.insert(id.into(), "socket-b".into());
        assert_eq!(state.vetnut_connection(id), None);
        state.connection_metadata.insert(
            id.into(),
            ConnectionMetadata {
                session_id: "socket-b".into(),
                peer_ip: "192.0.2.24".parse().unwrap(),
                protocol: 18,
            },
        );
        // Delayed cleanup from socket A must not erase its successor.
        state
            .connection_metadata
            .remove_if(id, |_, metadata| metadata.session_id == "socket-a");
        assert_eq!(state.vetnut_connection(id), Some(("192.0.2.24".into(), 18)));
        state.active_sessions.remove(id);
        assert_eq!(state.vetnut_connection(id), None);
    }

    #[test]
    fn persisted_save_comparison_matches_serialized_runtime_and_progress() {
        let state = test_support::state();
        let original = test_support::player(&state);
        let mutations: &[fn(&mut OnlinePlayer)] = &[
            |p| p.save["stones"] = json!(123456),
            |p| p.save["flags"]["comparison_probe"] = json!(true),
            |p| p.hp += 1.0,
            |p| p.mp += 1.0,
            |p| p.sp += 1.0,
            |p| p.bp += 1.0,
            |p| p.downed = !p.downed,
            |p| p.downed_until_ms += 1,
            |p| p.revives_used += 1,
            |p| {
                p.skill_ready_at.insert("probe".into(), 123);
            },
            |p| p.last_combat_ms += 1,
            |p| p.invuln_until_ms += 1,
            |p| p.do_sat = !p.do_sat,
            |p| p.do_sat_until_ms += 1,
            |p| p.co_chien = "comparison_probe".into(),
            // The transport-only fields do not belong to persisted_save.
            |p| p.state_q += 1,
            |p| p.map_epoch += 1,
            // Existing embedded runtime is always replaced on persistence.
            |p| p.save["_serverRuntime"] = json!({"hp": -999}),
        ];
        assert!(original.same_persisted_save(&original.clone()));
        for mutate in mutations {
            let mut changed = original.clone();
            mutate(&mut changed);
            assert_eq!(
                original.same_persisted_save(&changed),
                original.persisted_save() == changed.persisted_save()
            );
            assert_eq!(
                changed.same_persisted_save(&original),
                changed.persisted_save() == original.persisted_save()
            );
        }
    }

    #[test]
    fn movement_bounds_match_materialized_maps_and_catalog_aliases() {
        let state = test_support::state();
        let catalog = state.world_data["MapData"].as_object().unwrap();
        let mut checked = 0;
        for (key, value) in catalog {
            let Some(id) = value["id"].as_str() else {
                continue;
            };
            for alias in [key.as_str(), id] {
                let map = state.find_map_def(alias).unwrap();
                assert_eq!(
                    state.map_pixel_bounds(alias),
                    Some((
                        map["width"].as_f64().unwrap_or(40.0) * 32.0,
                        map["height"].as_f64().unwrap_or(30.0) * 32.0,
                    )),
                    "geometry differs for {alias}"
                );
                checked += 1;
            }
        }
        assert!(checked >= 78);
        assert_eq!(state.map_pixel_bounds("__unknown_map__"), None);
    }

    #[test]
    fn runtime_documents_are_kept_in_memory_after_a_confirmed_sql_write() {
        let state = test_support::state();
        let value = json!({"revision": 3});
        state
            .save_runtime_document("feature_flags", &value)
            .unwrap();
        assert_eq!(state.runtime_document("feature_flags"), Some(value.clone()));
        assert!(state.save_runtime_document("../escape", &value).is_err());
        assert_eq!(std::fs::read_dir(&state.data_dir).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn invalid_sql_catalogs_fail_before_initializing_state() {
        let source = test_support::state();
        assert!(AppState::new_with_runtime_documents(
            source.base_dir.clone(),
            None,
            HashMap::new()
        )
        .is_err());
        let documents = ["game_data", "world_data"]
            .into_iter()
            .map(|key| (key.to_owned(), source.runtime_document(key).unwrap()))
            .collect();
        let loaded =
            AppState::new_with_runtime_documents(source.base_dir.clone(), None, documents).unwrap();
        assert!(loaded.runtime_document("server_config").is_some());
        assert!(loaded.runtime_document("tournaments").is_some());
    }
}
