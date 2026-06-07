//! Info module - system and user information

use crate::core::dispatcher::Dispatcher;
use super::HikkaModule;

pub struct InfoModule;

impl InfoModule {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl HikkaModule for InfoModule {
    fn name(&self) -> &'static str {
        "HerokuInfo"
    }

    async fn register(&self, dispatcher: &Dispatcher) {
        dispatcher.register_command("info", "HerokuInfo", "Show bot and system info", "unrestricted").await;
        dispatcher.register_command("sysinfo", "HerokuInfo", "Detailed system information", "owner").await;
        dispatcher.register_command("id", "HerokuInfo", "Show current user/chat ID", "unrestricted").await;
        dispatcher.register_command("ping", "HerokuInfo", "Check bot responsiveness", "unrestricted").await;
        dispatcher.register_command("version", "HerokuInfo", "Show bot version", "unrestricted").await;
        dispatcher.register_command("uptime", "HerokuInfo", "Show bot uptime", "unrestricted").await;
    }
}
