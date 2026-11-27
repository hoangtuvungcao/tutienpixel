use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerSettings {
    pub port: u16,
    pub tick_hz: u64,
    pub max_players_per_khu: usize,
    pub default_khu_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateSettings {
    pub exp_kill_multiplier: f64,
    pub exp_meditate_multiplier: f64,
    pub stones_drop_multiplier: f64,
    pub item_drop_chance_multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StarterSettings {
    pub stones: i64,
    pub realm: String,
    pub exp: i64,
    pub map_id: String,
    pub spawn_tx: i32,
    pub spawn_ty: i32,
    pub items: HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub server: ServerSettings,
    pub rates: RateSettings,
    pub starter: StarterSettings,
}

impl Default for ServerConfig {
    fn default() -> Self {
        let mut items = HashMap::new();
        items.insert("tay_ue_thao".to_string(), 3);
        items.insert("linh_tuyen_thuy".to_string(), 1);
        Self {
            server: ServerSettings {
                port: 3001,
                tick_hz: 10,
                max_players_per_khu: 20,
                default_khu_count: 5,
            },
            rates: RateSettings {
                exp_kill_multiplier: 1.0,
                exp_meditate_multiplier: 1.0,
                stones_drop_multiplier: 1.0,
                item_drop_chance_multiplier: 1.0,
            },
            starter: StarterSettings {
                stones: 500,
                realm: "pham_nhan".to_string(),
                exp: 0,
                map_id: "tan_vien".to_string(),
                spawn_tx: 8,
                spawn_ty: 26,
                items,
            },
        }
    }
}

impl ServerConfig {
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (1..=100).contains(&self.server.tick_hz)
                && (1..=10000).contains(&self.server.max_players_per_khu)
                && (1..=100).contains(&self.server.default_khu_count)
                && self.starter.stones >= 0
                && self.starter.exp >= 0
                && self.starter.items.values().all(|qty| *qty <= 1_000_000)
                && [
                    self.rates.exp_kill_multiplier,
                    self.rates.exp_meditate_multiplier,
                    self.rates.stones_drop_multiplier,
                    self.rates.item_drop_chance_multiplier
                ]
                .iter()
                .all(|rate| rate.is_finite() && (0.0..=1000.0).contains(rate)),
            "Invalid server configuration"
        );
        Ok(())
    }

    pub fn load_or_create(path: &Path) -> anyhow::Result<Self> {
        let cfg: Self = if path.exists() {
            serde_json::from_str(&std::fs::read_to_string(path)?)?
        } else {
            Self::default()
        };
        cfg.validate()?;
        if !path.exists() {
            cfg.save(path)?;
        }
        Ok(cfg)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        use std::io::Write;
        self.validate()?;
        let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4().simple()));
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(&serde_json::to_vec_pretty(self)?)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(temporary, path)?;
        Ok(())
    }
}
