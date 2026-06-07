//! Security module - manage access control and blacklist

use std::sync::Arc;
use crate::core::database::Database;
use crate::core::dispatcher::Dispatcher;
use super::HikkaModule;

pub struct SecurityModule {
    db: Arc<Database>,
}

impl SecurityModule {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }
}

#[async_trait::async_trait]
impl HikkaModule for SecurityModule {
    fn name(&self) -> &'static str {
        "HerokuSecurity"
    }

    async fn register(&self, dispatcher: &Dispatcher) {
        dispatcher.register_command("security", "HerokuSecurity", "Show security settings", "owner").await;
        dispatcher.register_command("addowner", "HerokuSecurity", "<id> Add owner", "owner").await;
        dispatcher.register_command("rmowner", "HerokuSecurity", "<id> Remove owner", "owner").await;
        dispatcher.register_command("owners", "HerokuSecurity", "List owners", "owner").await;
        dispatcher.register_command("blacklist", "HerokuSecurity", "<id> Blacklist user", "owner").await;
        dispatcher.register_command("unblacklist", "HerokuSecurity", "<id> Unblacklist user", "owner").await;
        dispatcher.register_command("blprotect", "HerokuSecurity", "Toggle blacklist protection", "owner").await;
        dispatcher.register_command("tsec", "HerokuSecurity", "<cmd> <level> Set command security level", "owner").await;
        dispatcher.register_command("ingroup", "HerokuSecurity", "<id> Add to group whitelist", "owner").await;
        dispatcher.register_command("outgroup", "HerokuSecurity", "<id> Remove from group whitelist", "owner").await;
    }
}
