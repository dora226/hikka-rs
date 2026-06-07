//! Help module - shows available commands and module info

use std::sync::Arc;
use crate::core::dispatcher::Dispatcher;
use super::HikkaModule;

pub struct HelpModule {
    dispatcher: Arc<Dispatcher>,
}

impl HelpModule {
    pub fn new(dispatcher: Arc<Dispatcher>) -> Self {
        Self { dispatcher }
    }
}

#[async_trait::async_trait]
impl HikkaModule for HelpModule {
    fn name(&self) -> &'static str {
        "Help"
    }

    async fn register(&self, dispatcher: &Dispatcher) {
        dispatcher.register_command("help", "Help", "Show this help message", "unrestricted").await;
        dispatcher.register_command("commands", "Help", "List all commands", "unrestricted").await;
        dispatcher.register_command("support", "Help", "Get support information", "unrestricted").await;
    }
}
