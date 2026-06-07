//! Eval module - evaluate code expressions

use crate::core::dispatcher::Dispatcher;
use super::HikkaModule;

pub struct EvalModule;

impl EvalModule {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl HikkaModule for EvalModule {
    fn name(&self) -> &'static str {
        "Evaluator"
    }

    async fn register(&self, dispatcher: &Dispatcher) {
        dispatcher.register_command("eval", "Evaluator", "<code> Execute Python expression", "owner").await;
        dispatcher.register_command("exec", "Evaluator", "<code> Execute Python code", "owner").await;
        dispatcher.register_command("sh", "Evaluator", "<cmd> Run shell command in eval context", "owner").await;
    }
}
