use std::collections::HashMap;
use std::path::{Path, PathBuf};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use tracing::info;
use std::sync::Arc;

use super::database::Database;
use super::dispatcher::Dispatcher;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginModule {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub path: PathBuf,
    pub enabled: bool,
}

pub struct PluginManager {
    plugins: HashMap<String, PluginModule>,
    _db: Arc<Database>,
    _dispatcher: Arc<Dispatcher>,
    plugin_dir: PathBuf,
}

impl PluginManager {
    pub fn new(
        db: Arc<Database>,
        dispatcher: Arc<Dispatcher>,
        plugin_dir: PathBuf,
    ) -> Result<Self> {
        std::fs::create_dir_all(&plugin_dir)?;
        info!("Plugin manager initialized (dir: {:?})", plugin_dir);
        Ok(Self { plugins: HashMap::new(), _db: db, _dispatcher: dispatcher, plugin_dir })
    }

    pub async fn load_all(&mut self) -> Result<()> {
        let mut loaded = 0;
        if !self.plugin_dir.exists() {
            return Ok(());
        }
        for entry in std::fs::read_dir(&self.plugin_dir)? {
            let entry = entry?;
            let fpath = entry.path();
            
            let is_valid = fpath.extension()
                .and_then(|e| e.to_str())
                .map(|e| e == "wasm" || e == "py")
                .unwrap_or(false);
            
            if !is_valid {
                continue;
            }

            let name = match fpath.file_stem().and_then(|s| s.to_str()) {
                Some(name) => name.to_string(),
                None => continue,
            };

            let plugin = PluginModule {
                name: name.clone(),
                version: "1.0.0".into(),
                description: String::new(),
                author: String::new(),
                path: fpath,
                enabled: true,
            };

            self.plugins.insert(name, plugin);
            loaded += 1;
        }
        info!("Loaded {} plugins", loaded);
        Ok(())
    }

    pub fn unload(&mut self, name: &str) -> Result<()> {
        if self.plugins.remove(name).is_some() {
            info!("Unloaded plugin: {}", name);
            Ok(())
        } else {
            Err(anyhow::anyhow!("Plugin '{}' not found", name))
        }
    }

    pub fn list_plugins(&self) -> Vec<&PluginModule> {
        self.plugins.values().collect()
    }

    pub fn get_plugin(&self, name: &str) -> Option<&PluginModule> {
        self.plugins.get(name)
    }
}
