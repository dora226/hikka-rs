use std::sync::Arc;
use anyhow::{Context, Result};
use serde_json::Value;
use tracing::{info, error};

use super::config::Config;
use super::database::Database;
use super::dispatcher::Dispatcher;
use super::loader::ModuleLoader;

/// Bot client using raw Telegram Bot API
pub struct HikkaClient {
    pub api_url: Option<String>,
    pub config: Config,
    pub db: Arc<Database>,
    pub loader: Arc<tokio::sync::RwLock<ModuleLoader>>,
    pub dispatcher: Arc<Dispatcher>,
    pub connected: bool,
}

impl HikkaClient {
    pub fn new(config: Config, db: Arc<Database>) -> Self {
        let dispatcher = Arc::new(Dispatcher::new(db.clone()));
        let loader = Arc::new(tokio::sync::RwLock::new(
            ModuleLoader::new(db.clone(), dispatcher.clone())
        ));

        Self {
            api_url: None,
            config,
            db,
            loader,
            dispatcher,
            connected: false,
        }
    }

    pub async fn start(&mut self) -> Result<()> {
        let token = self.config.bot_token.as_ref()
            .context("No bot token provided")?;

        let api_url = format!("https://api.telegram.org/bot{}", token);
        
        // Verify token
        let resp = reqwest::get(&format!("{}/getMe", api_url))
            .await
            .context("Failed to connect to Telegram API")?;
        
        let data: Value = resp.json().await
            .context("Invalid response from Telegram")?;
        
        if !data["ok"].as_bool().unwrap_or(false) {
            anyhow::bail!("Invalid bot token: {:?}", data["description"]);
        }

        let username = data["result"]["username"].as_str().unwrap_or("unknown");
        info!("Bot @{} started successfully", username);

        self.api_url = Some(api_url);
        self.connected = true;

        Ok(())
    }

    pub async fn listen(&self) -> Result<()> {
        let api_url = self.api_url.as_ref()
            .context("Bot not started")?;

        info!("Starting long polling...");

        let client = reqwest::Client::new();
        let mut offset = 0i64;

        loop {
            let params = serde_json::json!({
                "offset": offset,
                "timeout": 30,
                "allowed_updates": ["message", "callback_query", "inline_query"]
            });

            match client
                .post(&format!("{}/getUpdates", api_url))
                .json(&params)
                .send()
                .await
            {
                Ok(resp) => {
                    if let Ok(data) = resp.json::<Value>().await {
                        if let Some(updates) = data["result"].as_array() {
                            for update in updates {
                                if let Some(update_id) = update["update_id"].as_i64() {
                                    offset = update_id + 1;
                                }

                                // Handle messages
                                if let Some(msg) = update.get("message") {
                                    let text = msg["text"].as_str().unwrap_or("").to_string();
                                    let user_id = msg["from"]["id"].as_i64().unwrap_or(0);
                                    let chat_id = msg["chat"]["id"].as_i64().unwrap_or(0);
                                    
                                    self.dispatcher.dispatch_message(&text, user_id, chat_id).await;
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Update error: {}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                }
            }
        }
    }

    /// Send a message via Bot API
    pub async fn send_message(&self, chat_id: i64, text: &str) -> Result<()> {
        let api_url = self.api_url.as_ref().context("Bot not started")?;
        let client = reqwest::Client::new();
        
        let params = serde_json::json!({
            "chat_id": chat_id,
            "text": text,
            "parse_mode": "HTML"
        });

        let resp = client
            .post(&format!("{}/sendMessage", api_url))
            .json(&params)
            .send()
            .await?;

        if !resp.status().is_success() {
            let err: Value = resp.json().await.unwrap_or_default();
            error!("Failed to send message: {:?}", err);
        }

        Ok(())
    }

    /// Send a document (file) via Bot API
    pub async fn send_document(&self, chat_id: i64, data: Vec<u8>, filename: &str) -> Result<()> {
        let api_url = self.api_url.as_ref().context("Bot not started")?;
        let client = reqwest::Client::new();
        
        let form = reqwest::multipart::Form::new()
            .part("document", reqwest::multipart::Part::bytes(data)
                .file_name(filename.to_string()))
            .text("chat_id", chat_id.to_string());

        let resp = client
            .post(&format!("{}/sendDocument", api_url))
            .multipart(form)
            .send()
            .await?;

        if !resp.status().is_success() {
            let err: Value = resp.json().await.unwrap_or_default();
            error!("Failed to send document: {:?}", err);
        }

        Ok(())
    }

    pub async fn stop(&mut self) -> Result<()> {
        self.api_url = None;
        self.connected = false;
        info!("Bot stopped");
        Ok(())
    }
}
