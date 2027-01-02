//! Catálogo Oficial do autor (`tools/catalog.json`) e instalação local sem exigir `jys.json` na pasta instalada.

use crate::catalog::{add_entry, load_catalog, update_entry_card, CatalogEntry, CatalogEntrySource};
use crate::error::{CoreError, Result};
use crate::manifest::validate_card;
use crate::model::{
    InstallOfficialToolInput, IssueSeverity, OfficialCatalogItem, OfficialCatalogView,
    OfficialCategory, Tool, ToolCard, ToolSource,
};
use crate::paths::{is_valid_relative_path, is_valid_tool_id, safe_join_within, strip_utf8_bom};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const OFFICIAL_CATALOG_SCHEMA_VERSION: u32 = 1;
pub const OFFICIAL_CATALOG_FILE: &str = "catalog.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialCatalogEntry {
    pub relative_path: String,
    pub category: String,
    #[serde(default)]
    pub featured: bool,
    pub card: ToolCard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialCatalogFile {
    pub schema_version: u32,
    #[serde(default)]
    pub categories: Vec<OfficialCategory>,
    #[serde(default)]
    pub tools: Vec<OfficialCatalogEntry>,
}

fn validate_official_entry(
    official_root: &Path,
    entry: &OfficialCatalogEntry,
    seen_ids: &mut BTreeSet<String>,
) -> Result<PathBuf> {
    if !is_valid_tool_id(&entry.card.id) {
        return Err(CoreError::InvalidManifest(format!(
            "id inválido no catálogo oficial: {:?}",
            entry.card.id
        )));
    }
    if !seen_ids.insert(entry.card.id.clone()) {
        return Err(CoreError::InvalidManifest(format!(
            "id duplicado no catálogo oficial: {}",
            entry.card.id
        )));
    }
    let card_errors: Vec<_> = validate_card(&entry.card, None)
        .into_iter()
        .filter(|i| i.severity == IssueSeverity::Error)
        .collect();
    if !card_errors.is_empty() {
        return Err(CoreError::InvalidManifest(format!(
            "ficha inválida no catálogo oficial ({}): {}",
            entry.card.id,
            card_errors
                .into_iter()
                .map(|i| i.message)
                .collect::<Vec<_>>()
                .join("; ")
        )));
    }
    if !is_valid_relative_path(&entry.relative_path, false) {
        return Err(CoreError::InvalidArgs(format!(
            "relativePath inválido no catálogo oficial ({}): {:?}",
            entry.card.id, entry.relative_path
        )));
    }
    let src_dir = safe_join_within(official_root, &entry.relative_path, false)?;
    if !src_dir.is_dir() {
        return Err(CoreError::CwdInvalid(format!(
            "pasta da ferramenta oficial não encontrada: {}",
            src_dir.display()
        )));
    }
    Ok(src_dir)
}

fn load_validated_catalog(official_root: &Path) -> Result<(OfficialCatalogFile, Vec<PathBuf>)> {
    let catalog_path = official_root.join(OFFICIAL_CATALOG_FILE);
    let bytes = fs::read(&catalog_path)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| {
        CoreError::InvalidConfig("tools/catalog.json não está em UTF-8 válido".into())
    })?;
    let text = strip_utf8_bom(text);
    let mut parsed: OfficialCatalogFile = serde_json::from_str(text)?;
    if parsed.schema_version != OFFICIAL_CATALOG_SCHEMA_VERSION {
        return Err(CoreError::InvalidConfig(format!(
            "schemaVersion não suportado em tools/catalog.json: {} (esperado {})",
            parsed.schema_version, OFFICIAL_CATALOG_SCHEMA_VERSION
        )));
    }

    let mut seen_ids = BTreeSet::new();
    let mut resolved_dirs = Vec::with_capacity(parsed.tools.len());
    for entry in &mut parsed.tools {
        entry.card.normalize_legacy_category();
        let src_dir = validate_official_entry(official_root, entry, &mut seen_ids)?;
        resolved_dirs.push(src_dir);
    }
    Ok((parsed, resolved_dirs))
}

/// Lista as categorias e ferramentas do Catálogo Oficial, cruzando com o catálogo instalado.
/// Nunca entra em pânico nem falha fatalmente se `official_tools_dir` estiver ausente.
pub fn list_official_catalog(
    official_tools_dir: Option<&Path>,
    installed_tools: &[Tool],
) -> OfficialCatalogView {
    let Some(root) = official_tools_dir else {
        return OfficialCatalogView {
            available: false,
            root_dir: None,
            categories: Vec::new(),
            items: Vec::new(),
            error: None,
        };
    };

    let root_str = root.to_string_lossy().into_owned();
    let catalog_path = root.join(OFFICIAL_CATALOG_FILE);
    if !catalog_path.is_file() {
        return OfficialCatalogView {
            available: false,
            root_dir: Some(root_str),
            categories: Vec::new(),
            items: Vec::new(),
            error: None,
        };
    }

    let (catalog, _) = match load_validated_catalog(root) {
        Ok(res) => res,
        Err(err) => {
            return OfficialCatalogView {
                available: false,
                root_dir: Some(root_str),
                categories: Vec::new(),
                items: Vec::new(),
                error: Some(err.to_string()),
            };
        }
    };

    let installed_by_id: BTreeMap<&str, &Tool> = installed_tools
        .iter()
        .map(|tool| (tool.id.as_str(), tool))
        .collect();

    let items = catalog
        .tools
        .into_iter()
        .map(|entry| {
            let existing = installed_by_id.get(entry.card.id.as_str()).copied();
            let installed_version = existing
                .map(|t| t.version.trim().to_string())
                .filter(|v| !v.is_empty());
            let official_version = entry
                .card
                .version
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty());
            let update_available = match (existing, official_version) {
                (Some(tool), Some(off_ver)) if tool.source == ToolSource::External => {
                    installed_version.as_deref() != Some(off_ver)
                }
                _ => false,
            };
            OfficialCatalogItem {
                relative_path: entry.relative_path,
                category: entry.category,
                featured: entry.featured,
                installed: existing.is_some(),
                installed_dir: existing.map(|t| t.dir.to_string_lossy().into_owned()),
                installed_version,
                update_available,
                card: entry.card,
            }
        })
        .collect();

    OfficialCatalogView {
        available: true,
        root_dir: Some(root_str),
        categories: catalog.categories,
        items,
        error: None,
    }
}

/// Instala uma ferramenta oficial localmente:
/// 1. Verifica duplicata no catálogo atual e em `<data_dir>/catalog.json` antes de copiar.
/// 2. Valida o destino e recusa sobrescrever se já existir (`IntegrationConflict`).
/// 3. Copia os arquivos ignorando `.git`, `__pycache__`, `*.pyc` e `*.pyo`.
/// 4. Registra em `<data_dir>/catalog.json` como `External` sem gravar `jys.json` na pasta instalada,
///    fazendo rollback do diretório copiado se o registro falhar.
pub fn install_official_tool(
    official_tools_dir: Option<&Path>,
    data_dir: &Path,
    existing_tools: &[Tool],
    input: InstallOfficialToolInput,
) -> Result<CatalogEntry> {
    let root = official_tools_dir.ok_or_else(|| {
        CoreError::InvalidConfig("catálogo oficial não configurado neste ambiente".into())
    })?;
    if !root.join(OFFICIAL_CATALOG_FILE).is_file() {
        return Err(CoreError::InvalidConfig(format!(
            "catálogo oficial não encontrado em {}",
            root.display()
        )));
    }

    let (catalog, resolved_dirs) = load_validated_catalog(root)?;
    let (entry, src_dir) = catalog
        .tools
        .into_iter()
        .zip(resolved_dirs)
        .find(|(item, _)| item.card.id == input.tool_id)
        .ok_or_else(|| CoreError::ToolNotFound(input.tool_id.clone()))?;

    // Verifica duplicata antes de copiar qualquer arquivo.
    if existing_tools.iter().any(|t| t.id == entry.card.id) {
        return Err(CoreError::AlreadyExists(entry.card.id));
    }
    let current_catalog = load_catalog(data_dir)?;
    if current_catalog.entries.iter().any(|e| e.id == entry.card.id) {
        return Err(CoreError::AlreadyExists(entry.card.id));
    }

    let dest = match input.target_parent_dir {
        Some(parent) => {
            if parent.as_os_str().is_empty() {
                return Err(CoreError::InvalidArgs("pasta de destino vazia".into()));
            }
            if parent.exists() && !parent.is_dir() {
                return Err(CoreError::CwdInvalid(format!(
                    "destino não é um diretório: {}",
                    parent.display()
                )));
            }
            parent.join(&entry.card.id)
        }
        None => {
            let cat = entry.category.trim();
            if !is_valid_tool_id(cat) {
                return Err(CoreError::InvalidConfig(format!(
                    "categoria inválida no catálogo oficial: {:?}",
                    entry.category
                )));
            }
            data_dir
                .join("installed-tools")
                .join(cat)
                .join(&entry.card.id)
        }
    };

    if dest.exists() || fs::symlink_metadata(&dest).is_ok() {
        return Err(CoreError::IntegrationConflict(format!(
            "o destino {} já existe; nada foi sobrescrito",
            dest.display()
        )));
    }

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }

    if let Err(err) = copy_official_dir(&src_dir, &dest) {
        let _ = fs::remove_dir_all(&dest);
        return Err(err);
    }

    let dest_canon = dunce::canonicalize(&dest).unwrap_or_else(|_| dest.clone());
    let catalog_entry = CatalogEntry {
        id: entry.card.id.clone(),
        path: dest_canon,
        source: CatalogEntrySource::External,
        card: Some(entry.card),
    };

    if let Err(err) = add_entry(data_dir, catalog_entry.clone()) {
        let _ = fs::remove_dir_all(&dest);
        return Err(err);
    }

    Ok(catalog_entry)
}

/// Atualiza localmente uma ferramenta oficial já instalada (`External` em `catalog.json`),
/// substituindo os arquivos via pasta temporária + backup com rollback em caso de erro,
/// e atualizando a ficha em `catalog.json` sem criar `jys.json` na pasta instalada.
pub fn update_official_tool(
    official_tools_dir: Option<&Path>,
    data_dir: &Path,
    tool_id: &str,
) -> Result<CatalogEntry> {
    let root = official_tools_dir.ok_or_else(|| {
        CoreError::InvalidConfig("catálogo oficial não configurado neste ambiente".into())
    })?;
    if !root.join(OFFICIAL_CATALOG_FILE).is_file() {
        return Err(CoreError::InvalidConfig(format!(
            "catálogo oficial não encontrado em {}",
            root.display()
        )));
    }

    let (catalog, resolved_dirs) = load_validated_catalog(root)?;
    let (entry, src_dir) = catalog
        .tools
        .into_iter()
        .zip(resolved_dirs)
        .find(|(item, _)| item.card.id == tool_id)
        .ok_or_else(|| CoreError::ToolNotFound(tool_id.to_string()))?;

    let current_catalog = load_catalog(data_dir)?;
    let existing = current_catalog
        .entries
        .iter()
        .find(|e| e.id == tool_id)
        .ok_or_else(|| CoreError::ToolNotFound(tool_id.to_string()))?;

    if existing.source != CatalogEntrySource::External {
        return Err(CoreError::InvalidArgs(format!(
            "a ferramenta {} não foi instalada como cópia externa pelo Catálogo Oficial",
            tool_id
        )));
    }

    let dest = existing.path.clone();
    let parent = dest.parent().ok_or_else(|| {
        CoreError::CwdInvalid(format!(
            "caminho de destino inválido: {}",
            dest.display()
        ))
    })?;
    fs::create_dir_all(parent)?;

    let suffix = uuid::Uuid::new_v4().simple();
    let staging = parent.join(format!(".jys-update-staging-{tool_id}-{suffix}"));
    let backup = parent.join(format!(".jys-update-backup-{tool_id}-{suffix}"));

    if let Err(err) = copy_official_dir(&src_dir, &staging) {
        let _ = fs::remove_dir_all(&staging);
        return Err(err);
    }

    let had_dest = dest.exists() || fs::symlink_metadata(&dest).is_ok();
    if had_dest {
        if let Err(err) = fs::rename(&dest, &backup) {
            let _ = fs::remove_dir_all(&staging);
            return Err(CoreError::Io(err));
        }
    }

    if let Err(err) = fs::rename(&staging, &dest) {
        if had_dest {
            let _ = fs::rename(&backup, &dest);
        }
        let _ = fs::remove_dir_all(&staging);
        return Err(CoreError::Io(err));
    }

    match update_entry_card(data_dir, tool_id, entry.card) {
        Ok(updated) => {
            if had_dest {
                let _ = fs::remove_dir_all(&backup);
            }
            Ok(updated)
        }
        Err(err) => {
            let _ = fs::remove_dir_all(&dest);
            if had_dest {
                let _ = fs::rename(&backup, &dest);
            }
            Err(err)
        }
    }
}

fn should_skip_copy(name: &std::ffi::OsStr) -> bool {
    let s = name.to_string_lossy();
    s == ".git"
        || s == "__pycache__"
        || s.ends_with(".pyc")
        || s.ends_with(".pyo")
}

fn copy_official_dir(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for item in fs::read_dir(src)? {
        let item = item?;
        let name = item.file_name();
        if should_skip_copy(&name) {
            continue;
        }
        let src_path = item.path();
        let dst_path = dst.join(&name);
        let ft = item.file_type()?;
        if ft.is_dir() {
            copy_official_dir(&src_path, &dst_path)?;
        } else if ft.is_file() {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}
