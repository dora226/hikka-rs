use std::collections::HashMap;
use std::path::Path;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sled::Db;
use tracing::info;

/// Universal database wrapper using sled
#[derive(Clone)]
pub struct Database {
    db: Db,
}

impl Database {
    /// Open or create a database at the given path
    pub fn open(path: &Path) -> Result<Self> {
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
        let db = sled::open(path)
            .with_context(|| format!("Failed to open database at {:?}", path))?;
        info!("Database opened at {:?}", path);
        Ok(Self { db })
    }

    /// Get a string value by key from a collection
    pub fn get(&self, collection: &str, key: &str) -> Result<Option<String>> {
        let full_key = format!("{}:{}", collection, key);
        match self.db.get(full_key.as_bytes())? {
            Some(value) => Ok(Some(
                String::from_utf8(value.to_vec())
                    .context("Invalid UTF-8 in database")?,
            )),
            None => Ok(None),
        }
    }

    /// Set a string value by key in a collection
    pub fn set(&self, collection: &str, key: &str, value: &str) -> Result<()> {
        let full_key = format!("{}:{}", collection, key);
        self.db.insert(full_key.as_bytes(), value.as_bytes())?;
        self.db.flush()?;
        Ok(())
    }

    /// Delete a key from a collection
    pub fn delete(&self, collection: &str, key: &str) -> Result<()> {
        let full_key = format!("{}:{}", collection, key);
        self.db.remove(full_key.as_bytes())?;
        self.db.flush()?;
        Ok(())
    }

    /// Check if a key exists
    pub fn exists(&self, collection: &str, key: &str) -> Result<bool> {
        let full_key = format!("{}:{}", collection, key);
        Ok(self.db.contains_key(full_key.as_bytes())?)
    }

    /// Get all keys in a collection with their values
    pub fn get_collection(&self, collection: &str) -> Result<HashMap<String, String>> {
        let prefix = format!("{}:", collection);
        let mut result = HashMap::new();
        for item in self.db.scan_prefix(prefix.as_bytes()) {
            let (key, value) = item?;
            let key_str = String::from_utf8(key.to_vec())
                .context("Invalid UTF-8 in database key")?;
            let value_str = String::from_utf8(value.to_vec())
                .context("Invalid UTF-8 in database value")?;
            if let Some(stripped) = key_str.strip_prefix(&prefix) {
                result.insert(stripped.to_string(), value_str);
            }
        }
        Ok(result)
    }

    /// Import backup data into the database
    pub fn import_collection(&self, collection: &str, data: HashMap<String, String>) -> Result<()> {
        let count = data.len();
        let prefix = format!("{}:", collection);
        for (key, value) in data {
            let full_key = format!("{}{}", prefix, key);
            self.db.insert(full_key.as_bytes(), value.as_bytes())?;
        }
        self.db.flush()?;
        info!("Imported {} keys into collection '{}'", count, collection);
        Ok(())
    }

    /// Get all collection names
    pub fn list_collections(&self) -> Result<Vec<String>> {
        let mut collections = Vec::new();
        for item in self.db.iter() {
            let (key, _) = item?;
            let key_str = String::from_utf8(key.to_vec())
                .context("Invalid UTF-8")?;
            if let Some(col) = key_str.split(':').next() {
                if !collections.contains(&col.to_string()) {
                    collections.push(col.to_string());
                }
            }
        }
        Ok(collections)
    }

    /// Clear entire database
    pub fn clear(&self) -> Result<()> {
        self.db.clear()?;
        self.db.flush()?;
        info!("Database cleared");
        Ok(())
    }

    /// Export entire database as JSON (for backups)
    pub fn export_all(&self) -> Result<HashMap<String, HashMap<String, String>>> {
        let mut export = HashMap::new();
        for collection in self.list_collections()? {
            let data = self.get_collection(&collection)?;
            export.insert(collection, data);
        }
        Ok(export)
    }

    /// Import entire database from JSON backup
    pub fn import_all(&self, data: HashMap<String, HashMap<String, String>>) -> Result<()> {
        self.clear()?;
        for (collection, items) in data {
            self.import_collection(&collection, items)?;
        }
        Ok(())
    }

    /// Get typed value (JSON deserialized)
    pub fn get_typed<T: for<'de> Deserialize<'de>>(
        &self,
        collection: &str,
        key: &str,
    ) -> Result<Option<T>> {
        match self.get(collection, key)? {
            Some(value) => Ok(Some(serde_json::from_str(&value)?)),
            None => Ok(None),
        }
    }

    /// Set typed value (JSON serialized)
    pub fn set_typed<T: Serialize>(
        &self,
        collection: &str,
        key: &str,
        value: &T,
    ) -> Result<()> {
        let json = serde_json::to_string(value)?;
        self.set(collection, key, &json)
    }
}
