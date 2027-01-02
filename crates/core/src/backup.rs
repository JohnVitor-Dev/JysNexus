//! Exportação, inspeção e importação de backup único (`JysNexusBackup` v1).

use crate::catalog::{
    load_catalog, paths_equal, save_catalog, validate_and_normalize_entry, CatalogFile,
    CATALOG_SCHEMA_VERSION, MAX_WATCHED_FOLDERS,
};
use crate::error::{CoreError, Result};
use crate::model::{BackupImportMode, BackupImportResult, BackupSummary};
use crate::organization::{
    load_organization, parse_shortcut_argv, save_organization, OrganizationFile, PREF_EDITOR_ARGV,
    PREF_TERMINAL_ARGV,
};
use crate::paths::{atomic_write_file, strip_utf8_bom};
use crate::state::{now_timestamp, Store};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::Path;

/// Limite máximo do arquivo de backup em bytes (16 MiB).
pub const MAX_BACKUP_BYTES: u64 = 16 * 1024 * 1024;
pub const BACKUP_SCHEMA_VERSION: u32 = 1;
pub const PREF_SIDEBAR_COLLAPSED: &str = "sidebar.collapsed";

const BACKUP_PREF_KEYS: [&str; 3] = [
    PREF_EDITOR_ARGV,
    PREF_TERMINAL_ARGV,
    PREF_SIDEBAR_COLLAPSED,
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JysNexusBackup {
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exported_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    pub catalog: CatalogFile,
    pub organization: OrganizationFile,
    #[serde(default)]
    pub preferences: BTreeMap<String, String>,
}

fn validate_backup(backup: &mut JysNexusBackup) -> Result<()> {
    if backup.schema_version != BACKUP_SCHEMA_VERSION {
        return Err(CoreError::InvalidConfig(format!(
            "schemaVersion de backup não suportado: {} (esperado {})",
            backup.schema_version, BACKUP_SCHEMA_VERSION
        )));
    }
    if backup.catalog.schema_version != CATALOG_SCHEMA_VERSION {
        return Err(CoreError::InvalidConfig(format!(
            "schemaVersion do catálogo no backup inválido: {}",
            backup.catalog.schema_version
        )));
    }

    backup.catalog.watched_folders =
        crate::catalog::dedup_paths(std::mem::take(&mut backup.catalog.watched_folders));
    if backup.catalog.watched_folders.len() > MAX_WATCHED_FOLDERS {
        return Err(CoreError::InvalidArgs(format!(
            "backup excede o limite de {} pastas vigiadas",
            MAX_WATCHED_FOLDERS
        )));
    }

    let mut seen_ids = BTreeSet::new();
    for entry in &mut backup.catalog.entries {
        validate_and_normalize_entry(entry)?;
        if !seen_ids.insert(entry.id.clone()) {
            return Err(CoreError::AlreadyExists(format!(
                "id duplicado no backup: {}",
                entry.id
            )));
        }
    }
    backup.catalog.entries.sort_by(|a, b| a.id.cmp(&b.id));

    backup.organization.validate()?;

    for key in [PREF_EDITOR_ARGV, PREF_TERMINAL_ARGV] {
        if let Some(raw) = backup.preferences.get(key) {
            if !raw.trim().is_empty() {
                parse_shortcut_argv(raw)?;
            }
        }
    }

    Ok(())
}

fn read_and_validate_backup(src_path: &Path) -> Result<JysNexusBackup> {
    let meta = std::fs::metadata(src_path)?;
    if !meta.is_file() {
        return Err(CoreError::InvalidConfig(format!(
            "backup não é um arquivo: {}",
            src_path.display()
        )));
    }
    if meta.len() > MAX_BACKUP_BYTES {
        return Err(CoreError::InvalidArgs(format!(
            "arquivo de backup excede o limite de {} bytes",
            MAX_BACKUP_BYTES
        )));
    }

    let file = std::fs::File::open(src_path)?;
    let mut bytes = Vec::new();
    file.take(MAX_BACKUP_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BACKUP_BYTES {
        return Err(CoreError::InvalidArgs(format!(
            "arquivo de backup excede o limite de {} bytes",
            MAX_BACKUP_BYTES
        )));
    }

    let text = std::str::from_utf8(&bytes)
        .map_err(|_| CoreError::InvalidConfig("backup não está em UTF-8 válido".into()))?;
    let text = strip_utf8_bom(text);
    let mut backup: JysNexusBackup = serde_json::from_str(text)?;
    validate_backup(&mut backup)?;
    Ok(backup)
}

fn summarize_backup(backup: &JysNexusBackup, current_catalog: &CatalogFile) -> BackupSummary {
    let existing_ids: BTreeSet<&str> = current_catalog
        .entries
        .iter()
        .map(|e| e.id.as_str())
        .collect();
    let conflicting_tool_ids = backup
        .catalog
        .entries
        .iter()
        .filter(|e| existing_ids.contains(e.id.as_str()))
        .map(|e| e.id.clone())
        .collect();

    let missing_entries = backup
        .catalog
        .entries
        .iter()
        .filter(|e| !e.path.is_dir())
        .count();
    let missing_watched = backup
        .catalog
        .watched_folders
        .iter()
        .filter(|p| !p.is_dir())
        .count();

    BackupSummary {
        exported_at: backup.exported_at.clone(),
        app_version: backup.app_version.clone(),
        catalog_entries: backup.catalog.entries.len(),
        watched_folders: backup.catalog.watched_folders.len(),
        collections: backup.organization.collections.len(),
        organized_tools: backup.organization.tools.len(),
        missing_paths_on_host: missing_entries + missing_watched,
        conflicting_tool_ids,
    }
}

/// Exporta catálogo, organização e preferências selecionadas para `dest_path` atomicamente.
pub fn export_backup(
    data_dir: &Path,
    workspace_dir: &Path,
    store: &Store,
    dest_path: &Path,
) -> Result<BackupSummary> {
    let catalog = load_catalog(data_dir)?;
    let organization = load_organization(workspace_dir)?;
    let all_prefs = store.get_preferences()?;
    let mut preferences = BTreeMap::new();
    for key in BACKUP_PREF_KEYS {
        if let Some(value) = all_prefs.get(key) {
            preferences.insert(key.to_string(), value.clone());
        }
    }

    let backup = JysNexusBackup {
        schema_version: BACKUP_SCHEMA_VERSION,
        exported_at: Some(now_timestamp()),
        app_version: Some(env!("CARGO_PKG_VERSION").to_string()),
        catalog: catalog.clone(),
        organization,
        preferences,
    };

    let mut payload = serde_json::to_vec_pretty(&backup)?;
    payload.push(b'\n');
    atomic_write_file(dest_path, &payload, None)?;

    Ok(summarize_backup(&backup, &catalog))
}

/// Valida integralmente um arquivo de backup em memória e devolve o resumo sem escrever nada.
pub fn inspect_backup(src_path: &Path, data_dir: &Path) -> Result<BackupSummary> {
    let backup = read_and_validate_backup(src_path)?;
    let current_catalog = load_catalog(data_dir)?;
    Ok(summarize_backup(&backup, &current_catalog))
}

/// Importa um arquivo de backup após validação integral em memória.
pub fn import_backup(
    src_path: &Path,
    mode: BackupImportMode,
    data_dir: &Path,
    workspace_dir: &Path,
    store: &Store,
) -> Result<BackupImportResult> {
    let backup = read_and_validate_backup(src_path)?;

    match mode {
        BackupImportMode::Replace => {
            let prev_catalog = load_catalog(data_dir)?;
            let mut warnings = Vec::new();
            for entry in &backup.catalog.entries {
                if !entry.path.is_dir() {
                    warnings.push(format!(
                        "pasta ausente para ferramenta {}: {}",
                        entry.id,
                        entry.path.display()
                    ));
                }
            }
            for folder in &backup.catalog.watched_folders {
                if !folder.is_dir() {
                    warnings.push(format!(
                        "pasta vigiada ausente neste computador: {}",
                        folder.display()
                    ));
                }
            }

            save_catalog(data_dir, &backup.catalog)?;
            if let Err(err) = save_organization(workspace_dir, &backup.organization) {
                let _ = save_catalog(data_dir, &prev_catalog);
                return Err(err);
            }

            for key in BACKUP_PREF_KEYS {
                match backup.preferences.get(key) {
                    Some(value) => store.set_preference(key, value)?,
                    None => store.delete_preference(key)?,
                }
            }

            Ok(BackupImportResult {
                added_tools: backup.catalog.entries.len(),
                skipped_tools: 0,
                added_watched_folders: backup.catalog.watched_folders.len(),
                merged_collections: backup.organization.collections.len(),
                warnings,
            })
        }
        BackupImportMode::Merge => {
            let mut current_catalog = load_catalog(data_dir)?;
            let mut current_org = load_organization(workspace_dir)?;
            let mut warnings = Vec::new();

            // 1. Prepara merge de watchedFolders validando o limite de 16 antes de escrever.
            let mut new_watched = Vec::new();
            for folder in &backup.catalog.watched_folders {
                if !current_catalog
                    .watched_folders
                    .iter()
                    .any(|existing| paths_equal(existing, folder))
                {
                    new_watched.push(folder.clone());
                }
            }
            if current_catalog.watched_folders.len() + new_watched.len() > MAX_WATCHED_FOLDERS {
                return Err(CoreError::InvalidArgs(format!(
                    "importação excede o limite de {} pastas vigiadas",
                    MAX_WATCHED_FOLDERS
                )));
            }
            let added_watched_folders = new_watched.len();
            for folder in &new_watched {
                if !folder.is_dir() {
                    warnings.push(format!(
                        "pasta vigiada ausente neste computador: {}",
                        folder.display()
                    ));
                }
            }
            current_catalog.watched_folders.extend(new_watched);

            // 2. Merge de entradas do catálogo (preserva existentes).
            let existing_ids: BTreeSet<String> = current_catalog
                .entries
                .iter()
                .map(|e| e.id.clone())
                .collect();
            let mut added_tools = 0usize;
            let mut skipped_tools = 0usize;
            for entry in &backup.catalog.entries {
                if existing_ids.contains(&entry.id) {
                    skipped_tools += 1;
                } else {
                    if !entry.path.is_dir() {
                        warnings.push(format!(
                            "pasta ausente para ferramenta {}: {}",
                            entry.id,
                            entry.path.display()
                        ));
                    }
                    current_catalog.entries.push(entry.clone());
                    added_tools += 1;
                }
            }
            current_catalog.entries.sort_by(|a, b| a.id.cmp(&b.id));

            // 3. Merge de coleções e organização (preserva existentes).
            let existing_col_ids: BTreeSet<String> = current_org
                .collections
                .iter()
                .map(|c| c.id.clone())
                .collect();
            let mut merged_collections = 0usize;
            for col in &backup.organization.collections {
                if !existing_col_ids.contains(&col.id) {
                    current_org.collections.push(col.clone());
                    merged_collections += 1;
                }
            }
            let valid_col_ids: BTreeSet<String> = current_org
                .collections
                .iter()
                .map(|c| c.id.clone())
                .collect();
            for (tool_id, tool_org) in &backup.organization.tools {
                if !current_org.tools.contains_key(tool_id) {
                    let mut cloned = tool_org.clone();
                    cloned.collections.retain(|cid| valid_col_ids.contains(cid));
                    current_org.tools.insert(tool_id.clone(), cloned);
                }
            }
            current_org.validate()?;

            // 4. Persistência atômica após todas as validações.
            let prev_catalog = load_catalog(data_dir)?;
            save_catalog(data_dir, &current_catalog)?;
            if let Err(err) = save_organization(workspace_dir, &current_org) {
                let _ = save_catalog(data_dir, &prev_catalog);
                return Err(err);
            }

            // 5. Merge de preferências (apenas se ainda não definidas).
            for key in BACKUP_PREF_KEYS {
                if let Some(value) = backup.preferences.get(key) {
                    if value.trim().is_empty() {
                        continue;
                    }
                    let existing = store.get_preference(key)?;
                    if existing.as_deref().is_none_or(|v| v.trim().is_empty()) {
                        store.set_preference(key, value)?;
                    }
                }
            }

            Ok(BackupImportResult {
                added_tools,
                skipped_tools,
                added_watched_folders,
                merged_collections,
                warnings,
            })
        }
    }
}
