//! Backup module - manage backups and restore

use std::sync::Arc;
use crate::core::backup::BackupManager;
use crate::core::dispatcher::Dispatcher;
use super::HikkaModule;

pub struct BackupModule {
    backup_mgr: Arc<BackupManager>,
}

impl BackupModule {
    pub fn new(backup_mgr: Arc<BackupManager>) -> Self {
        Self { backup_mgr }
    }
}

#[async_trait::async_trait]
impl HikkaModule for BackupModule {
    fn name(&self) -> &'static str {
        "HerokuBackup"
    }

    async fn register(&self, dispatcher: &Dispatcher) {
        dispatcher.register_command("backup", "HerokuBackup", "Create a full backup", "owner").await;
        dispatcher.register_command("restore", "HerokuBackup", "Restore from backup (reply to backup file)", "owner").await;
        dispatcher.register_command("localbackups", "HerokuBackup", "List local backup files", "owner").await;
        dispatcher.register_command("restorelocal", "HerokuBackup", "<n> Restore from local backup by number", "owner").await;
        dispatcher.register_command("backupdb", "HerokuBackup", "Backup database only", "owner").await;
        dispatcher.register_command("restoredb", "HerokuBackup", "Restore database from backup", "owner").await;
        dispatcher.register_command("backupmods", "HerokuBackup", "Backup modules only", "owner").await;
        dispatcher.register_command("restoremd", "HerokuBackup", "Restore modules from backup", "owner").await;
        dispatcher.register_command("backupall", "HerokuBackup", "Full backup (db + mods + pip)", "owner").await;
        dispatcher.register_command("restoreall", "HerokuBackup", "Full restore from backup file", "owner").await;
    }
}
