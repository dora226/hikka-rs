use anyhow::{Context, Result};
use tracing::info;
use reqwest::Client;
use serde_json::Value;

use super::config::Config;

pub struct InlineManager {
    api_url: Option<String>,
    enabled: bool,
}

impl InlineManager {
    pub fn new(config: &Config) -> Self {
        let api_url = config.bot_token.as_ref()
            .map(|t| format!("https://api.telegram.org/bot{}", t));
        Self { api_url, enabled: config.inline_enabled && config.bot_token.is_some() }
    }

    pub async fn start(&self) -> Result<()> {
        if !self.enabled {
            info!("Inline bot is disabled");
            return Ok(());
        }
        
        let url = self.api_url.as_ref().context("Not configured")?;
        let resp = reqwest::get(&format!("{}/getMe", url)).await?;
        let data: Value = resp.json().await?;
        let username = data["result"]["username"].as_str().unwrap_or("unknown");
        
        info!("Inline bot @{} is running", username);
        Ok(())
    }

    pub async fn send_message(&self, chat_id: i64, text: &str) -> Result<()> {
        let url = self.api_url.as_ref().context("Not configured")?;
        let client = Client::new();
        let params = serde_json::json!({
            "chat_id": chat_id,
            "text": text,
            "parse_mode": "HTML"
        });
        client.post(&format!("{}/sendMessage", url))
            .json(&params).send().await?;
        Ok(())
    }
}
