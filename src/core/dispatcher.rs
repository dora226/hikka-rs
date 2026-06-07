use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{info, warn, error};

use super::database::Database;

/// Metadata for a registered command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandMeta {
    pub name: String,
    pub module: String,
    pub doc: String,
    pub security: String,
}

/// Event types that can be handled
#[derive(Debug, Clone)]
pub enum HikkaEvent {
    Message {
        text: String,
        user_id: i64,
        chat_id: i64,
        message_id: i64,
        is_private: bool,
        is_group: bool,
    },
    Callback {
        data: String,
        user_id: i64,
        chat_id: i64,
        message_id: i64,
    },
    Inline {
        query: String,
        user_id: i64,
    },
    Raw(String),
}

/// Event dispatcher - routes commands and events to handlers
pub struct Dispatcher {
    commands: RwLock<HashMap<String, CommandMeta>>,
    callbacks: RwLock<HashMap<String, String>>,
    db: Arc<Database>,
}

impl Dispatcher {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            commands: RwLock::new(HashMap::new()),
            callbacks: RwLock::new(HashMap::new()),
            db,
        }
    }

    /// Register a command handler
    pub async fn register_command(
        &self,
        name: &str,
        module: &str,
        doc: &str,
        security: &str,
    ) {
        let mut commands = self.commands.write().await;
        commands.insert(
            name.to_string(),
            CommandMeta {
                name: name.to_string(),
                module: module.to_string(),
                doc: doc.to_string(),
                security: security.to_string(),
            },
        );
        info!("Registered command '{}.{}' (security: {})", module, name, security);
    }

    /// Register a callback handler
    pub async fn register_callback(&self, name: &str, module: &str) {
        let mut callbacks = self.callbacks.write().await;
        callbacks.insert(name.to_string(), module.to_string());
    }

    /// Unregister all commands from a module
    pub async fn unregister_module(&self, module: &str) {
        let mut commands = self.commands.write().await;
        commands.retain(|_, meta| meta.module != module);
        
        let mut callbacks = self.callbacks.write().await;
        callbacks.retain(|_, m| m != module);
        
        info!("Unregistered all commands from module '{}'", module);
    }

    /// Dispatch a message text (called from client)
    pub async fn dispatch_message(&self, text: &str, user_id: i64, chat_id: i64) {
        if text.starts_with('.') || text.starts_with('/') {
            let (cmd_name, _args) = self.parse_command(text);
            if let Some(meta) = self.commands.read().await.get(&cmd_name) {
                info!("Command '{}' from user {} in chat {}", cmd_name, user_id, chat_id);
            }
        }
    }

    /// Parse command text into (command, args)
    fn parse_command(&self, text: &str) -> (String, String) {
        let trimmed = text.trim_start_matches('.')
                           .trim_start_matches('/')
                           .trim();
        
        if let Some((cmd, rest)) = trimmed.split_once(&[' ', '\n', '\t'][..]) {
            (cmd.to_string(), rest.trim().to_string())
        } else {
            (trimmed.to_string(), String::new())
        }
    }

    /// Get all registered commands
    pub async fn list_commands(&self) -> Vec<CommandMeta> {
        self.commands
            .read()
            .await
            .values()
            .cloned()
            .collect()
    }
}
