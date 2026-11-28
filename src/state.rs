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
use uuid::Uuid;

#[path = "account_transactions.rs"]
mod account_transactions;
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
            game_data: serde_json::from_str(include_str!("../data/game_data.json")).unwrap(),
            world_data: serde_json::from_str(include_str!("../data/world_data.json")).unwrap(),
            accounts: DashMap::new(),
            username_index: DashMap::new(),
            token_index: DashMap::new(),
            rooms: DashMap::new(),
            online_users: DashMap::new(),
            active_sessions: DashMap::new(),
            admin: std::sync::Mutex::new(Default::default()),
            admin_warps: DashMap::new(),
            sects: DashMap::new(),
            market: DashMap::new(),
            market_lock: tokio::sync::Mutex::new(()),
            parties: tokio::sync::Mutex::new(Default::default()),
            tournament: tokio::sync::Mutex::new(Default::default()),
            ladder: tokio::sync::Mutex::new(Default::default()),
            territory: tokio::sync::Mutex::new(Default::default()),
            loot_counter: AtomicU64::new(1),
            db_pool: None,
            postgres_storage: None,
            account_save_lock: std::sync::Mutex::new(()),
            account_persist_tx: None,
            sect_persist_tx: None,
            account_persist_ack: None,
            sect_persist_ack: None,
            shutdown_tx: watch::channel(false).0,
        })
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub fn persisted_save(&self) -> Value {
        let mut save = self.save.clone();
        save["_serverRuntime"] = json!({
            "hp": self.hp, "mp": self.mp, "sp": self.sp, "bp": self.bp,
            "downed": self.downed, "downedUntil": self.downed_until_ms,
            "revivesUsed": self.revives_used, "skillReadyAt": self.skill_ready_at,
            "lastCombat": self.last_combat_ms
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
            "x": self.x.round() as i32,
            "y": self.y.round() as i32
        })
    }
}

pub struct MapRoom {
    pub map_id: String,
    pub khu: u32,
    pub snap_sq: u64,
    pub players: HashMap<String, OnlinePlayer>,
    pub enemies: HashMap<String, EnemyInstance>,
    pub loot: HashMap<String, GroundLoot>,
    pub formations: HashMap<String, Value>,
    /// Room-owned transient projectiles, damage ticks and crowd control.
    pub combat_effects: HashMap<String, Value>,
    /// Activity-owned carts, deadlines, and damage ledgers for this map instance.
    pub social_runtime: HashMap<String, Value>,
    pub formation_rev: u64,
    pub formation_action_at: HashMap<String, i64>,
    pub formation_requests: HashMap<(String, String), (Option<String>, i64)>,
    pub duel_invites: HashMap<(String, String), i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub admin: std::sync::Mutex<crate::admin::AdminStore>,
    /// Server-authored transfers consumed by the owning socket's transport tick.
    pub admin_warps: DashMap<String, Value>,
    pub sects: DashMap<String, SectRecord>, // sect_id -> SectRecord
    pub market: DashMap<String, MarketListing>, // listing_id -> MarketListing
    pub market_lock: tokio::sync::Mutex<()>,
    pub parties: tokio::sync::Mutex<crate::systems::multiplayer::PartyRegistry>,
    pub tournament: tokio::sync::Mutex<crate::systems::tournament::TournamentRegistry>,
    pub ladder: tokio::sync::Mutex<crate::systems::social_competitions::LadderRegistry>,
    pub territory: tokio::sync::Mutex<crate::systems::social_competitions::TerritoryRegistry>,
    pub loot_counter: AtomicU64,
    pub db_pool: Option<sqlx::PgPool>,
    pub(crate) postgres_storage: Option<crate::postgres_storage::PostgresStorage>,
    account_save_lock: std::sync::Mutex<()>,
    account_persist_tx: Option<watch::Sender<(u64, Vec<AccountRecord>)>>,
    sect_persist_tx: Option<watch::Sender<(u64, Vec<SectRecord>)>>,
    account_persist_ack: Option<watch::Receiver<u64>>,
    sect_persist_ack: Option<watch::Receiver<u64>>,
    shutdown_tx: watch::Sender<bool>,
}

struct AtomicJsonWriteError {
    error: std::io::Error,
    published: bool,
}

#[cfg(test)]
thread_local! {
    // Each entry counts directory sync calls until an injected I/O failure.
    // Thread-local faults cannot affect concurrently running persistence tests.
    static JSON_DIRECTORY_SYNC_FAILURES: std::cell::RefCell<Vec<usize>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

fn sync_json_directory(directory: &std::path::Path) -> std::io::Result<()> {
    #[cfg(test)]
    if JSON_DIRECTORY_SYNC_FAILURES.with(|pending| {
        let mut pending = pending.borrow_mut();
        let fail = pending.contains(&1);
        pending.retain_mut(|remaining| {
            *remaining = remaining.saturating_sub(1);
            *remaining != 0
        });
        fail
    }) {
        return Err(std::io::Error::other("injected directory sync failure"));
    }
    #[cfg(unix)]
    std::fs::File::open(directory)?.sync_all()?;
    Ok(())
}

fn atomic_write_json_outcome(
    path: &std::path::Path,
    raw: &str,
) -> Result<(), AtomicJsonWriteError> {
    use std::io::Write;

    let temporary = path.with_extension(format!("json.{}.tmp", Uuid::new_v4()));
    let mut published = false;
    let result = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temporary)?;
        file.write_all(raw.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&temporary, path)?;
        published = true;
        if let Some(parent) = path.parent() {
            sync_json_directory(parent)?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result.map_err(|error| AtomicJsonWriteError { error, published })
}

pub(crate) fn atomic_write_json(path: &std::path::Path, raw: &str) -> std::io::Result<()> {
    atomic_write_json_outcome(path, raw).map_err(|failure| failure.error)
}

impl AppState {
    pub fn new(base_dir: PathBuf, db_pool: Option<sqlx::PgPool>) -> anyhow::Result<Arc<Self>> {
        let web_dir = base_dir.join("web");
        let data_dir = base_dir.join("data");
        std::fs::create_dir_all(&data_dir)?;

        let cfg = ServerConfig::load_or_create(&data_dir.join("server_config.json"))?;

        let game_data: Value = serde_json::from_str(
            &std::fs::read_to_string(data_dir.join("game_data.json"))
                .context("Cannot read game_data.json")?,
        )
        .context("Invalid game_data.json; refusing to start with empty rules")?;
        let world_data: Value = serde_json::from_str(
            &std::fs::read_to_string(data_dir.join("world_data.json"))
                .context("Cannot read world_data.json")?,
        )
        .context("Invalid world_data.json; refusing to start with empty maps")?;
        anyhow::ensure!(
            game_data.get("ITEMS").and_then(Value::as_object).is_some(),
            "game_data.json must contain ITEMS"
        );
        anyhow::ensure!(
            world_data
                .get("MapData")
                .and_then(Value::as_object)
                .is_some(),
            "world_data.json must contain MapData"
        );

        // A committed market transaction may span two snapshots. Recover it
        // before either collection is loaded into live memory.
        market_persistence::recover(&data_dir)?;

        let accounts = DashMap::new();
        let username_index = DashMap::new();
        let token_index = DashMap::new();

        let accounts_path = data_dir.join("accounts.json");
        if accounts_path.exists() {
            let raw =
                std::fs::read_to_string(&accounts_path).context("Cannot read accounts.json")?;
            let list = serde_json::from_str::<Vec<AccountRecord>>(&raw)
                .context("Invalid accounts.json; refusing to overwrite existing accounts")?;
            for acc in list {
                username_index.insert(acc.username.to_lowercase(), acc.user_id.clone());
                token_index.insert(acc.token.clone(), acc.user_id.clone());
                accounts.insert(acc.user_id.clone(), acc);
            }
        }

        let sects = DashMap::new();
        let sects_path = data_dir.join("sects.json");
        if sects_path.exists() {
            let raw = std::fs::read_to_string(&sects_path).context("Cannot read sects.json")?;
            let list = serde_json::from_str::<Vec<SectRecord>>(&raw)
                .context("Invalid sects.json; refusing to overwrite sects")?;
            for s in list {
                sects.insert(s.id.clone(), s);
            }
        }

        let market = DashMap::new();
        let market_path = data_dir.join("market.json");
        if market_path.exists() {
            let raw = std::fs::read_to_string(&market_path).context("Cannot read market.json")?;
            let list = serde_json::from_str::<Vec<MarketListing>>(&raw)
                .context("Invalid market.json; refusing to overwrite market")?;
            for m in list {
                market.insert(m.id.clone(), m);
            }
        }

        let postgres_storage = db_pool
            .as_ref()
            .map(crate::postgres_storage::PostgresStorage::start)
            .transpose()?;
        // Production SQL commits include every collection; asynchronous mirror
        // workers must not overwrite them with older independent snapshots.
        let legacy_pool: Option<sqlx::PgPool> = None;
        let account_worker = legacy_pool.clone().map(|pool| {
            let (tx, mut rx) = watch::channel((0_u64, Vec::<AccountRecord>::new()));
            let (ack_tx, ack_rx) = watch::channel(0_u64);
            tokio::spawn(async move {
                while rx.changed().await.is_ok() {
                    loop {
                        // A watch channel retains only the newest pending snapshot.
                        let (revision, snapshot) = rx.borrow_and_update().clone();
                        let mut failed = false;
                        for acc in snapshot {
                            if let Err(err) = crate::database::upsert_account_to_postgres(&pool, &acc).await {
                                failed = true;
                                tracing::error!(%err, user_id = %acc.user_id, "Cannot persist account to PostgreSQL; will retry");
                            }
                        }
                        if !failed {
                            ack_tx.send_replace(revision);
                            break;
                        }
                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                        if rx.has_changed().is_err() { return; }
                    }
                }
            });
            (tx, ack_rx)
        });
        let sect_worker = legacy_pool.map(|pool| {
            let (tx, mut rx) = watch::channel((0_u64, Vec::<SectRecord>::new()));
            let (ack_tx, ack_rx) = watch::channel(0_u64);
            tokio::spawn(async move {
                while rx.changed().await.is_ok() {
                    loop {
                        let (revision, snapshot) = rx.borrow_and_update().clone();
                        let mut failed = false;
                        for sect in snapshot {
                            if let Err(err) = crate::database::upsert_sect_to_postgres(&pool, &sect).await {
                                failed = true; tracing::error!(%err, sect_id = %sect.id, "Cannot persist sect to PostgreSQL; will retry");
                            }
                        }
                        if !failed {
                            ack_tx.send_replace(revision);
                            break;
                        }
                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                        if rx.has_changed().is_err() { return; }
                    }
                }
            });
            (tx, ack_rx)
        });
        let (account_persist_tx, account_persist_ack) = account_worker
            .map(|(tx, ack)| (Some(tx), Some(ack)))
            .unwrap_or((None, None));
        let (sect_persist_tx, sect_persist_ack) = sect_worker
            .map(|(tx, ack)| (Some(tx), Some(ack)))
            .unwrap_or((None, None));
        let tournament = crate::systems::tournament::TournamentRegistry::load(&data_dir)?;
        let ladder = crate::systems::social_competitions::LadderRegistry::load(&data_dir)?;
        let territory = crate::systems::social_competitions::TerritoryRegistry::load(&data_dir)?;
        let admin = crate::admin::AdminStore::load(&data_dir)?;
        Ok(Arc::new(Self {
            base_dir,
            web_dir,
            data_dir,
            config: RwLock::new(cfg),
            game_data,
            world_data,
            accounts,
            username_index,
            token_index,
            rooms: DashMap::new(),
            online_users: DashMap::new(),
            active_sessions: DashMap::new(),
            admin: std::sync::Mutex::new(admin),
            admin_warps: DashMap::new(),
            sects,
            market,
            market_lock: tokio::sync::Mutex::new(()),
            parties: tokio::sync::Mutex::new(Default::default()),
            tournament: tokio::sync::Mutex::new(tournament),
            ladder: tokio::sync::Mutex::new(ladder),
            territory: tokio::sync::Mutex::new(territory),
            loot_counter: AtomicU64::new(1),
            db_pool,
            postgres_storage,
            account_save_lock: std::sync::Mutex::new(()),
            account_persist_tx,
            sect_persist_tx,
            account_persist_ack,
            sect_persist_ack,
            shutdown_tx: watch::channel(false).0,
        }))
    }

    pub(crate) fn transaction_storage_ready(&self) -> bool {
        self.db_pool.is_none() || self.postgres_storage.is_some()
    }

    /// account_save_lock is held by the caller, including escrow writers.
    fn commit_database_snapshot(
        &self,
        accounts: Vec<AccountRecord>,
        market: Option<Vec<MarketListing>>,
        sects: Option<Vec<SectRecord>>,
    ) -> Result<(), AtomicJsonWriteError> {
        let Some(storage) = &self.postgres_storage else {
            return Err(AtomicJsonWriteError {
                published: false,
                error: std::io::Error::other("PostgreSQL transaction worker is unavailable"),
            });
        };
        storage
            .commit(crate::postgres_storage::Snapshot {
                accounts,
                market: market
                    .unwrap_or_else(|| self.market.iter().map(|e| e.value().clone()).collect()),
                sects: sects
                    .unwrap_or_else(|| self.sects.iter().map(|e| e.value().clone()).collect()),
            })
            .map_err(|failure| AtomicJsonWriteError {
                published: failure.published,
                error: std::io::Error::other(failure.error),
            })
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
        market_persistence::recover(&self.data_dir)?;
        let list: Vec<AccountRecord> = self.accounts.iter().map(|r| r.value().clone()).collect();
        if self.postgres_storage.is_some() {
            return self
                .commit_database_snapshot(list, None, None)
                .map_err(|e| anyhow::anyhow!(e.error));
        }
        let local_result = serde_json::to_string_pretty(&list)
            .context("Cannot serialize accounts")
            .and_then(|raw| {
                atomic_write_json(&self.data_dir.join("accounts.json"), &raw)
                    .context("Cannot write accounts.json")
            });
        if let Some(tx) = &self.account_persist_tx {
            if tx.is_closed() {
                tracing::error!("Account persistence worker stopped");
            }
            tx.send_modify(|pending| {
                *pending = (pending.0.saturating_add(1), list);
            });
        }
        local_result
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
        market_persistence::recover(&self.data_dir)?;
        let list: Vec<SectRecord> = self.sects.iter().map(|r| r.value().clone()).collect();
        if self.postgres_storage.is_some() {
            let accounts = self.accounts.iter().map(|r| r.value().clone()).collect();
            return self
                .commit_database_snapshot(accounts, None, Some(list))
                .map_err(|e| anyhow::anyhow!(e.error));
        }
        let local_result = serde_json::to_string_pretty(&list)
            .context("Cannot serialize sects")
            .and_then(|raw| {
                atomic_write_json(&self.data_dir.join("sects.json"), &raw)
                    .context("Cannot write sects.json")
            });
        if let Some(tx) = &self.sect_persist_tx {
            if tx.is_closed() {
                tracing::error!("Sect persistence worker stopped");
            }
            tx.send_modify(|pending| {
                *pending = (pending.0.saturating_add(1), list);
            });
        }
        local_result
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
        for room in rooms {
            let room = room.read().await;
            for player in room.players.values() {
                if let Some(mut acc) = self.accounts.get_mut(&player.user_id) {
                    acc.save = player.persisted_save();
                    acc.appearance = player.appearance.clone();
                    acc.map_id = player.map_id.clone();
                    acc.khu = player.khu;
                    acc.x = player.x;
                    acc.y = player.y;
                    acc.dir = player.dir;
                }
            }
        }
        // Attempt both stores so an accounts-file error does not skip the sect snapshot.
        let accounts = self.try_save_accounts();
        let sects = self.try_save_sects();
        accounts?;
        sects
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
        if let Err(err) = market_persistence::recover(&self.data_dir) {
            tracing::error!(%err, "Cannot recover pending market transaction; refusing a newer market snapshot");
            return;
        }
        let list: Vec<MarketListing> = self.market.iter().map(|r| r.value().clone()).collect();
        if self.postgres_storage.is_some() {
            let accounts = self.accounts.iter().map(|r| r.value().clone()).collect();
            if let Err(error) = self.commit_database_snapshot(accounts, Some(list), None) {
                tracing::error!(%error.error,"Cannot commit market to PostgreSQL");
            }
            return;
        }
        if let Ok(raw) = serde_json::to_string_pretty(&list) {
            if let Err(err) = atomic_write_json(&self.data_dir.join("market.json"), &raw) {
                tracing::error!(%err, "Cannot atomically save market");
            }
        }
    }

    pub fn find_map_def(&self, map_id: &str) -> Option<Value> {
        let md = self.world_data.get("MapData")?.as_object()?;
        if let Some(v) = md.get(map_id) {
            return Some(map_rules::daily_map(v.clone(), Self::now_ms()));
        }
        let upper = map_id.to_uppercase();
        if let Some(v) = md.get(&upper) {
            return Some(map_rules::daily_map(v.clone(), Self::now_ms()));
        }
        for (_k, v) in md {
            if v.get("id").and_then(|id| id.as_str()) == Some(map_id) {
                return Some(map_rules::daily_map(v.clone(), Self::now_ms()));
            }
        }
        None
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
                    // Dữ liệu gốc (world_data.json ENEMY_DEFS) dùng contactDmg / aggro / wanderRadius...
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

                    enemies.insert(
                        eid.clone(),
                        EnemyInstance {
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
                        },
                    );
                }
            }
        }

        let room = Arc::new(RwLock::new(MapRoom {
            map_id: map_id.to_string(),
            khu,
            snap_sq: 0,
            players: HashMap::new(),
            enemies,
            loot: HashMap::new(),
            formations: HashMap::new(),
            combat_effects: HashMap::new(),
            social_runtime: HashMap::new(),
            formation_rev: 0,
            formation_action_at: HashMap::new(),
            formation_requests: HashMap::new(),
            duel_invites: HashMap::new(),
        }));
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
        self.username_index.insert(clean_name, user_id.clone());
        self.token_index.insert(token, user_id.clone());
        self.accounts.insert(user_id, acc.clone());
        self.save_accounts();
        acc
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;

    #[tokio::test]
    async fn checkpoint_preserves_live_progress_location_and_current_credentials_on_restart() {
        let state = test_support::state();
        let acc = state.create_or_get_guest("checkpoint", &ServerConfig::default());
        let mut player = test_support::player(&state);
        player.id = acc.user_id.clone();
        player.user_id = acc.user_id.clone();
        player.save["exp"] = json!(1234);
        player.save["bag"]["tu_khi_dan"] = json!(7);
        player.x = 400.0;
        player.y = 600.0;
        player.dir = 2;
        player.hp = 11.0;
        player.mp = 0.0;
        player
            .skill_ready_at
            .insert("loi_chuong".into(), AppState::now_ms() + 5000);
        let room = state.get_or_create_room(&player.map_id, player.khu);
        room.write().await.players.insert(player.id.clone(), player);
        state.accounts.get_mut(&acc.user_id).unwrap().token = "rotated-during-play".into();

        state.checkpoint().await.unwrap();
        std::fs::write(
            state.data_dir.join("game_data.json"),
            include_str!("../data/game_data.json"),
        )
        .unwrap();
        std::fs::write(
            state.data_dir.join("world_data.json"),
            include_str!("../data/world_data.json"),
        )
        .unwrap();
        let restarted = AppState::new(state.base_dir.clone(), None).unwrap();
        let saved = restarted.accounts.get(&acc.user_id).unwrap();
        assert_eq!(saved.save["exp"], 1234);
        assert_eq!(saved.save["bag"]["tu_khi_dan"], 7);
        assert_eq!(saved.save["_serverRuntime"]["hp"], 11.0);
        assert_eq!(saved.save["_serverRuntime"]["mp"], 0.0);
        assert!(
            saved.save["_serverRuntime"]["skillReadyAt"]["loi_chuong"]
                .as_i64()
                .unwrap()
                > AppState::now_ms()
        );
        assert_eq!((saved.x, saved.y, saved.dir), (400.0, 600.0, 2));
        assert_eq!(saved.token, "rotated-during-play");
        assert_eq!(saved.password_hash, acc.password_hash);
    }

    #[tokio::test]
    async fn checkpoint_reports_local_write_failures_and_still_saves_other_stores() {
        let state = test_support::state();
        std::fs::create_dir(state.data_dir.join("accounts.json")).unwrap();
        let error = state.checkpoint().await.unwrap_err();
        assert!(error.to_string().contains("accounts.json"));
        assert!(state.data_dir.join("sects.json").is_file());
    }

    #[tokio::test]
    async fn final_flush_reports_a_stopped_worker_instead_of_claiming_success() {
        let mut state = test_support::state();
        let (tx, _pending) = watch::channel((2_u64, Vec::<AccountRecord>::new()));
        let (ack_tx, ack_rx) = watch::channel(1_u64);
        let mutable = Arc::get_mut(&mut state).unwrap();
        mutable.account_persist_tx = Some(tx);
        mutable.account_persist_ack = Some(ack_rx);
        drop(ack_tx);
        let error =
            tokio::time::timeout(std::time::Duration::from_secs(1), state.flush_persistence())
                .await
                .unwrap()
                .unwrap_err();
        assert!(error.to_string().contains("worker stopped"));
    }

    #[tokio::test]
    async fn final_flush_waits_for_latest_snapshot_acknowledgement() {
        let mut state = test_support::state();
        let (tx, _pending) = watch::channel((2_u64, Vec::<AccountRecord>::new()));
        let (ack_tx, ack_rx) = watch::channel(1_u64);
        let mutable = Arc::get_mut(&mut state).unwrap();
        mutable.account_persist_tx = Some(tx);
        mutable.account_persist_ack = Some(ack_rx);
        assert!(tokio::time::timeout(
            std::time::Duration::from_millis(10),
            state.flush_persistence()
        )
        .await
        .is_err());
        ack_tx.send_replace(2);
        tokio::time::timeout(std::time::Duration::from_secs(1), state.flush_persistence())
            .await
            .unwrap()
            .unwrap();
    }

    #[test]
    fn atomic_save_replaces_complete_json_and_restricts_permissions() {
        let state = test_support::state();
        let path = state.data_dir.join("snapshot.json");
        atomic_write_json(&path, "[1]").unwrap();
        atomic_write_json(&path, "[2,3]").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[2,3]");
        assert_eq!(std::fs::read_dir(&state.data_dir).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }

    #[test]
    fn corrupt_account_file_prevents_startup_instead_of_erasing_data() {
        let state = test_support::state();
        std::fs::write(
            state.data_dir.join("game_data.json"),
            include_str!("../data/game_data.json"),
        )
        .unwrap();
        std::fs::write(
            state.data_dir.join("world_data.json"),
            include_str!("../data/world_data.json"),
        )
        .unwrap();
        let path = state.data_dir.join("accounts.json");
        std::fs::write(&path, "broken-existing-data").unwrap();
        let result = AppState::new(state.base_dir.clone(), None);
        assert!(result
            .err()
            .unwrap()
            .to_string()
            .contains("Invalid accounts.json"));
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            "broken-existing-data"
        );
    }
}
