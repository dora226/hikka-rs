use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use anyhow::Result;

/// Main configuration for the Hikka userbot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// API ID from my.telegram.org
    pub api_id: i32,
    /// API hash from my.telegram.org
    pub api_hash: String,
    /// Phone number (optional, used for sign-in)
    pub phone: Option<String>,
    /// Bot token for inline bot
    pub bot_token: Option<String>,
    /// Data directory for sessions, configs, modules
    pub data_dir: PathBuf,
    /// Port for web interface
    pub web_port: u16,
    /// Web interface enabled
    pub web_enabled: bool,
    /// Log level
    pub log_level: String,
    /// Inline bot enabled
    pub inline_enabled: bool,
    /// Auto backup interval in hours (0 = disabled)
    pub auto_backup_interval: u32,
    /// Maximum modules to load
    pub max_modules: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_id: 0,
            api_hash: String::new(),
            phone: None,
            bot_token: None,
            data_dir: PathBuf::from("."),
            web_port: 8080,
            web_enabled: true,
            log_level: "info".into(),
            inline_enabled: true,
            auto_backup_interval: 24,
            max_modules: 100,
        }
    }
}

impl Config {
    /// Load config from file
    pub fn load(path: &std::path::Path) -> Result<Self> {
        if path.exists() {
            let data = std::fs::read_to_string(path)?;
            Ok(serde_json::from_str(&data)?)
        } else {
            let cfg = Config::default();
            cfg.save(path)?;
            Ok(cfg)
        }
    }

    /// Save config to file
    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    /// Validate critical config values
    pub fn validate(&self) -> Result<()> {
        if self.api_id == 0 {
            anyhow::bail!("api_id is not set. Get it from https://my.telegram.org");
        }
        if self.api_hash.is_empty() {
            anyhow::bail!("api_hash is not set. Get it from https://my.telegram.org");
        }
        Ok(())
    }
}
