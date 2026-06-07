pub mod help;
pub mod backup;
pub mod security;
pub mod settings;
pub mod terminal;
pub mod info;
pub mod eval;

use std::sync::Arc;
use anyhow::Result;
use tokio::sync::RwLock;
use tracing::info;

use crate::core::database::Database;
use crate::core::dispatcher::Dispatcher;
use crate::core::loader::ModuleLoader;
use crate::core::backup::BackupManager;
use crate::core::config::Config;

pub async fn register_builtins(
    config: &Config,
    db: Arc<Database>,
    dispatcher: Arc<Dispatcher>,
    _loader: Arc<RwLock<ModuleLoader>>,
) -> Result<()> {
    let backup_dir = config.data_dir.join("backups");
    let modules_dir = config.data_dir.join("loaded_modules");
    let backup_mgr = Arc::new(BackupManager::new(
        (*db).clone(),
        backup_dir,
        modules_dir,
    ));

    let module_count;
    {
        let modules: Vec<Box<dyn HikkaModule>> = vec![
            Box::new(help::HelpModule::new(dispatcher.clone())),
            Box::new(backup::BackupModule::new(backup_mgr.clone())),
            Box::new(security::SecurityModule::new(db.clone())),
            Box::new(settings::SettingsModule::new(db.clone())),
            Box::new(terminal::TerminalModule::new()),
            Box::new(info::InfoModule::new()),
            Box::new(eval::EvalModule::new()),
        ];

        module_count = modules.len();

        for module in modules {
            module.register(dispatcher.as_ref()).await;
        }
    }

    info!("Registered {} built-in modules", module_count);
    Ok(())
}

#[async_trait::async_trait]
pub trait HikkaModule: Send + Sync {
    fn name(&self) -> &'static str;
    async fn register(&self, dispatcher: &Dispatcher);
}
