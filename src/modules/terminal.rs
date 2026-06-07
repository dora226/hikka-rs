//! Terminal module - execute shell commands

use crate::core::dispatcher::Dispatcher;
use super::HikkaModule;

pub struct TerminalModule;

impl TerminalModule {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl HikkaModule for TerminalModule {
    fn name(&self) -> &'static str {
        "Terminal"
    }

    async fn register(&self, dispatcher: &Dispatcher) {
        dispatcher.register_command("terminal", "Terminal", "<cmd> Execute shell command", "owner").await;
        dispatcher.register_command("sh", "Terminal", "<cmd> Execute shell command (alias)", "owner").await;
        dispatcher.register_command("bash", "Terminal", "<cmd> Execute bash command", "owner").await;
        dispatcher.register_command("python", "Terminal", "<code> Execute Python code", "owner").await;
    }
}
