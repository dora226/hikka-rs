use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use super::database::Database;
use super::dispatcher::Dispatcher;
use super::plugin::PluginManager;
use super::security::Security;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDesc {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub commands: Vec<String>,
    pub path: String,
}

pub struct ModuleLoader {
    db: Arc<Database>,
    dispatcher: Arc<Dispatcher>,
    security: Security,
    plugin_manager: Option<PluginManager>,
    native_modules: HashMap<String, ModuleDesc>,
    modules_path: PathBuf,
}

impl ModuleLoader {
    pub fn new(db: Arc<Database>, dispatcher: Arc<Dispatcher>) -> Self {
        let modules_path = PathBuf::from("loaded_modules");
        let security = Security::new((*db).clone());
        
        Self {
            db,
            dispatcher,
            security,
            plugin_manager: None,
            native_modules: HashMap::new(),
            modules_path,
        }
    }

    pub async fn init(&mut self) -> Result<()> {
        std::fs::create_dir_all(&self.modules_path)?;

        match PluginManager::new(
            self.db.clone(),
            self.dispatcher.clone(),
            self.modules_path.join("plugins"),
        ) {
            Ok(mut pm) => {
                pm.load_all().await.ok();
                self.plugin_manager = Some(pm);
                info!("Plugin system initialized");
            }
            Err(e) => warn!("Failed to init plugin system: {}", e),
        }

        info!("Module loader initialized");
        Ok(())
    }

    pub async fn install_from_url(&mut self, url: &str) -> Result<ModuleDesc> {
        info!("Downloading module from: {}", url);

        let response = reqwest::get(url).await
            .context("Failed to download module")?;
        let bytes = response.bytes().await
            .context("Failed to read module data")?;

        let filename = url.split('/').last().unwrap_or("module.wasm");
        let dest = self.modules_path.join(filename);

        tokio::fs::write(&dest, &bytes).await
            .context("Failed to write module file")?;

        let desc = ModuleDesc {
            name: filename.trim_end_matches(".wasm").trim_end_matches(".py").to_string(),
            version: "1.0.0".into(),
            author: "unknown".into(),
            description: format!("Module from {}", url),
            commands: vec![],
            path: dest.to_string_lossy().to_string(),
        };

        self.native_modules.insert(desc.name.clone(), desc.clone());
        info!("Module '{}' installed from {}", desc.name, url);

        Ok(desc)
    }

    pub async fn load_core_modules(&mut self) -> Result<()> {
        let core_modules = [
            ("help", "Help system", "unrestricted"),
            ("config", "Configuration manager", "owner"),
            ("info", "User info", "unrestricted"),
            ("backup", "Backup & restore", "owner"),
            ("terminal", "Terminal access", "owner"),
            ("eval", "Code evaluation", "owner"),
            ("securitymod", "Security settings", "owner"),
            ("settings", "Bot settings", "owner"),
            ("test", "Testing utilities", "unrestricted"),
            ("update", "Update system", "owner"),
        ];

        for (name, doc, sec) in &core_modules {
            self.dispatcher
                .register_command(name, "core", doc, sec)
                .await;
        }

        info!("Loaded {} core modules", core_modules.len());
        Ok(())
    }

    pub fn get_module(&self, name: &str) -> Option<&ModuleDesc> {
        self.native_modules.get(name)
    }

    pub fn list_modules(&self) -> Vec<ModuleDesc> {
        let mut modules: Vec<ModuleDesc> = self.native_modules.values().cloned().collect();

        if let Some(ref pm) = self.plugin_manager {
            for plugin in pm.list_plugins() {
                modules.push(ModuleDesc {
                    name: plugin.name.clone(),
                    version: plugin.version.clone(),
                    author: plugin.author.clone(),
                    description: plugin.description.clone(),
                    commands: vec![],
                    path: plugin.path.to_string_lossy().to_string(),
                });
            }
        }

        modules
    }

    pub fn unload_module(&mut self, name: &str) -> Result<()> {
        if let Some(ref mut pm) = self.plugin_manager {
            if pm.unload(name).is_ok() {
                return Ok(());
            }
        }

        self.native_modules.remove(name)
            .ok_or_else(|| anyhow::anyhow!("Module '{}' not found", name))?;

        Ok(())
    }

    pub fn security(&self) -> &Security {
        &self.security
    }

    pub fn security_mut(&mut self) -> &mut Security {
        &mut self.security
    }

    pub fn clear_modules(&mut self) {
        self.native_modules.clear();
        info!("All external modules cleared");
    }
}
