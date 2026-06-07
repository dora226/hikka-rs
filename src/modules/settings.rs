//! Settings module - configure the userbot

use std::sync::Arc;
use crate::core::database::Database;
use crate::core::dispatcher::Dispatcher;
use super::HikkaModule;

pub struct SettingsModule {
    db: Arc<Database>,
}

impl SettingsModule {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }
}

#[async_trait::async_trait]
impl HikkaModule for SettingsModule {
    fn name(&self) -> &'static str {
        "HerokuSettings"
    }

    async fn register(&self, dispatcher: &Dispatcher) {
        dispatcher.register_command("settings", "HerokuSettings", "Show current settings", "owner").await;
        dispatcher.register_command("setprefix", "HerokuSettings", "<p> Set command prefix", "owner").await;
        dispatcher.register_command("setlang", "HerokuSettings", "<lang> Set language", "owner").await;
        dispatcher.register_command("enablemod", "HerokuSettings", "<name> Enable a module", "owner").await;
        dispatcher.register_command("disablemod", "HerokuSettings", "<name> Disable a module", "owner").await;
        dispatcher.register_command("togglecmd", "HerokuSettings", "<cmd> Toggle command on/off", "owner").await;
        dispatcher.register_command("togglemod", "HerokuSettings", "<name> Toggle entire module", "owner").await;
    }
}
