use std::collections::HashMap;
use std::io::{Read, Write, Cursor};
use std::path::{Path, PathBuf};
use anyhow::{Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};
use zip::{ZipWriter, ZipArchive};
use zip::write::FileOptions;

use super::database::Database;

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupMeta {
    pub timestamp: String,
    pub version: String,
    pub db_size: usize,
    pub modules_count: usize,
    pub modules_list: Vec<String>,
}

impl Default for BackupMeta {
    fn default() -> Self {
        Self {
            timestamp: "unknown".into(),
            version: "unknown".into(),
            db_size: 0,
            modules_count: 0,
            modules_list: vec![],
        }
    }
}

pub struct BackupManager {
    db: Database,
    backup_dir: PathBuf,
    modules_dir: PathBuf,
}

impl BackupManager {
    pub fn new(db: Database, backup_dir: PathBuf, modules_dir: PathBuf) -> Self {
        std::fs::create_dir_all(&backup_dir).ok();
        info!("Backup manager initialized (dir: {:?})", backup_dir);
        Self { db, backup_dir, modules_dir }
    }

    pub fn create_backup(&self) -> Result<(Vec<u8>, String)> {
        let timestamp = Local::now().format("%d-%m-%Y-%H-%M").to_string();
        let filename = format!("hikka-{}.backup", timestamp);
        info!("Creating backup: {}", filename);

        let mut all_data = Vec::new();
        
        // Stage 1: Build the archive
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut all_data));
            let options = FileOptions::<()>::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .unix_permissions(0o644);

            // Export database
            let db_export = self.db.export_all()?;
            let db_json = serde_json::to_string_pretty(&db_export)?;
            zip.start_file("db.json", options)?;
            zip.write_all(db_json.as_bytes())?;

            // Pack modules into inner zip
            let mut modules_count = 0;
            let mut modules_list = Vec::new();
            
            if self.modules_dir.exists() {
                let mut mods_data = Vec::new();
                {
                    let mut mods_zip = ZipWriter::new(Cursor::new(&mut mods_data));
                    if let Ok(entries) = std::fs::read_dir(&self.modules_dir) {
                        for entry in entries.flatten() {
                            let fpath = entry.path();
                            if fpath.extension().map_or(false, |e| e == "wasm" || e == "py") {
                                if let Some(name) = fpath.file_name().and_then(|s| s.to_str()) {
                                    if let Ok(data) = std::fs::read(&fpath) {
                                        let _ = mods_zip.start_file(name, options);
                                        let _ = mods_zip.write_all(&data);
                                        modules_list.push(name.to_string());
                                        modules_count += 1;
                                    }
                                }
                            }
                        }
                    }
                    mods_zip.finish()?;
                }

                zip.start_file("mods.zip", options)?;
                zip.write_all(&mods_data)?;
            }

            // Pip backup
            let pip = self.create_pip_backup();
            zip.start_file("pip-backup.txt", options)?;
            zip.write_all(pip.as_bytes())?;

            // Metadata
            let meta = BackupMeta {
                timestamp: timestamp.clone(),
                version: "3.0.0".into(),
                db_size: db_json.len(),
                modules_count,
                modules_list,
            };
            zip.start_file("meta.json", options)?;
            zip.write_all(serde_json::to_string_pretty(&meta)?.as_bytes())?;

            zip.finish()?;
        }

        // Save locally
        let local_path = self.backup_dir.join(&filename);
        std::fs::write(&local_path, &all_data)?;
        info!("Backup saved: {:?} ({} bytes)", local_path, all_data.len());

        Ok((all_data, filename))
    }

    pub fn restore_from_backup(&self, data: &[u8]) -> Result<BackupMeta> {
        info!("Restoring from backup ({} bytes)", data.len());
        let mut archive = ZipArchive::new(Cursor::new(data))
            .context("Failed to open backup archive")?;

        if let Ok(mut db_file) = archive.by_name("db.json") {
            let mut json = String::new();
            db_file.read_to_string(&mut json)?;
            let db_export: HashMap<String, HashMap<String, String>> =
                serde_json::from_str(&json)?;
            self.db.import_all(db_export)?;
            info!("Database restored");
        }

        if let Ok(mut mods_file) = archive.by_name("mods.zip") {
            let mut mods_data = Vec::new();
            mods_file.read_to_end(&mut mods_data)?;
            if let Ok(mut mods_archive) = ZipArchive::new(Cursor::new(mods_data)) {
                std::fs::create_dir_all(&self.modules_dir)?;
                for i in 0..mods_archive.len() {
                    if let Ok(mut entry) = mods_archive.by_index(i) {
                        let name = entry.name().to_string();
                        let mut fdata = Vec::new();
                        let _ = entry.read_to_end(&mut fdata);
                        let _ = std::fs::write(self.modules_dir.join(&name), &fdata);
                    }
                }
            }
        }

        let meta = if let Ok(mut f) = archive.by_name("meta.json") {
            let mut j = String::new();
            f.read_to_string(&mut j)?;
            serde_json::from_str(&j).unwrap_or_default()
        } else {
            BackupMeta::default()
        };

        info!("Backup restored successfully");
        Ok(meta)
    }

    pub fn list_backups(&self) -> Result<Vec<(String, u64)>> {
        let mut backups = Vec::new();
        if !self.backup_dir.exists() { return Ok(backups); }
        if let Ok(entries) = std::fs::read_dir(&self.backup_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map_or(false, |e| e == "backup" || e == "zip") {
                    if let Ok(meta) = entry.metadata() {
                        if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                            backups.push((name.to_string(), meta.len()));
                        }
                    }
                }
            }
        }
        backups.sort_by(|a, b| b.0.cmp(&a.0));
        Ok(backups)
    }

    fn create_pip_backup(&self) -> String {
        let output = std::process::Command::new("pip3")
            .args(["freeze"]).output();
        match output {
            Ok(o) if o.status.success() => {
                String::from_utf8(o.stdout).unwrap_or_else(|_| "# utf8 error".to_string())
            }
            _ => "# pip not available".to_string()
        }
    }
}
