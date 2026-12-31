//! Organização versionável do catálogo. Contrato: `docs/arquitetura.md` §7.
//!
//! Curadoria (status, coleções, tags, favoritos, página, relações e órfãos) fica em
//! `<workspace>/.jysnexus/organization.json`, sem tocar na pasta da ferramenta.
//! Quando não sobrescritos na organização, `status`, `tags` e `notes` da ficha atuam como padrão.

use crate::error::{CoreError, Result};
pub use crate::model::ToolStatus;
use crate::model::{ResolvedCommand, Tool};
use crate::paths::{self, is_valid_tool_id};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_TEXT_CHARS: usize = 64 * 1024;
pub const MAX_TAGS: usize = 32;
pub const MAX_TAG_CHARS: usize = 32;
pub const MAX_PENDING: usize = 500;
pub const MAX_COLLECTION_NAME: usize = 80;
pub const MAX_COLLECTION_DESCRIPTION: usize = 500;
pub const PREF_EDITOR_ARGV: &str = "shortcut.editor.argv";
pub const PREF_TERMINAL_ARGV: &str = "shortcut.terminal.argv";
const ORGANIZATION_DIR: &str = ".jysnexus";
const ORGANIZATION_FILE: &str = "organization.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Collection {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CollectionInput {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PendingItem {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolOrganization {
    #[serde(default)]
    pub status: ToolStatus,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub purpose: String,
    #[serde(default)]
    pub how_to: String,
    #[serde(default)]
    pub examples: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub pending: Vec<PendingItem>,
    #[serde(default)]
    pub uses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OrganizationFile {
    pub schema_version: u32,
    #[serde(default)]
    pub collections: Vec<Collection>,
    #[serde(default)]
    pub tools: BTreeMap<String, ToolOrganization>,
}

impl Default for OrganizationFile {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            collections: Vec::new(),
            tools: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolOrgPatch {
    #[serde(default)]
    pub status: Option<ToolStatus>,
    #[serde(default)]
    pub favorite: Option<bool>,
    #[serde(default)]
    pub collections: Option<Vec<String>>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolPageInput {
    #[serde(default)]
    pub purpose: String,
    #[serde(default)]
    pub how_to: String,
    #[serde(default)]
    pub examples: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub pending: Vec<PendingItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolOrganizationView {
    pub tool_id: String,
    pub status: ToolStatus,
    pub favorite: bool,
    pub collections: Vec<String>,
    pub tags: Vec<String>,
    pub purpose: String,
    pub how_to: String,
    pub examples: String,
    pub notes: String,
    pub pending: Vec<PendingItem>,
    pub uses: Vec<String>,
    #[serde(default)]
    pub used_by: Vec<String>,
}

impl ToolOrganizationView {
    fn from_entry(tool_id: &str, entry: &ToolOrganization, used_by: &[String]) -> Self {
        Self {
            tool_id: tool_id.to_string(),
            status: entry.status,
            favorite: entry.favorite,
            collections: entry.collections.clone(),
            tags: entry.tags.clone(),
            purpose: entry.purpose.clone(),
            how_to: entry.how_to.clone(),
            examples: entry.examples.clone(),
            notes: entry.notes.clone(),
            pending: entry.pending.clone(),
            uses: entry.uses.clone(),
            used_by: used_by.to_vec(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrganizationView {
    pub collections: Vec<Collection>,
    pub tools: BTreeMap<String, ToolOrganizationView>,
    pub orphans: Vec<ToolOrganizationView>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchOrigin {
    Metadata,
    Tag,
    Page,
    Docs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub tool_id: String,
    pub score: u32,
    pub origin: SearchOrigin,
    pub field: String,
    #[serde(default)]
    pub snippet: Option<String>,
}

/// Caminho do arquivo de organização do workspace.
pub fn organization_file(workspace_dir: &Path) -> PathBuf {
    workspace_dir.join(ORGANIZATION_DIR).join(ORGANIZATION_FILE)
}

fn organization_dir(workspace_dir: &Path) -> PathBuf {
    workspace_dir.join(ORGANIZATION_DIR)
}

fn invalid(message: impl Into<String>) -> CoreError {
    CoreError::InvalidConfig(message.into())
}

fn check_text_len(name: &str, value: &str) -> Result<()> {
    if value.chars().count() > MAX_TEXT_CHARS {
        return Err(CoreError::InvalidArgs(format!(
            "{name} excede {MAX_TEXT_CHARS} caracteres"
        )));
    }
    Ok(())
}

fn validate_color(color: &str) -> bool {
    let bytes = color.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

fn validate_collection_fields(name: &str, description: &str, color: Option<&str>) -> Result<()> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_COLLECTION_NAME {
        return Err(CoreError::InvalidArgs(format!(
            "nome de coleção deve ter de 1 a {MAX_COLLECTION_NAME} caracteres"
        )));
    }
    if description.chars().count() > MAX_COLLECTION_DESCRIPTION {
        return Err(CoreError::InvalidArgs(format!(
            "descrição de coleção excede {MAX_COLLECTION_DESCRIPTION} caracteres"
        )));
    }
    if let Some(color) = color {
        if !validate_color(color) {
            return Err(CoreError::InvalidArgs(format!(
                "cor de coleção inválida: {color:?} (use #rrggbb)"
            )));
        }
    }
    Ok(())
}

/// Normaliza tags: trim, sem vazios, únicas sem diferenciar maiúsculas/minúsculas.
pub fn normalize_tags(tags: &[String]) -> Result<Vec<String>> {
    if tags.len() > MAX_TAGS * 2 {
        return Err(CoreError::InvalidArgs(format!(
            "limite de {MAX_TAGS} tags por ferramenta"
        )));
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for raw in tags {
        let tag = raw.trim();
        if tag.is_empty() {
            continue;
        }
        if tag.chars().count() > MAX_TAG_CHARS {
            return Err(CoreError::InvalidArgs(format!(
                "tag excede {MAX_TAG_CHARS} caracteres: {tag:?}"
            )));
        }
        let key = tag.to_lowercase();
        if seen.insert(key) {
            out.push(tag.to_string());
        }
    }
    if out.len() > MAX_TAGS {
        return Err(CoreError::InvalidArgs(format!(
            "limite de {MAX_TAGS} tags por ferramenta"
        )));
    }
    Ok(out)
}

fn normalize_collection_refs(ids: &[String], file: &OrganizationFile) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in ids {
        let id = raw.trim();
        if !is_valid_tool_id(id) {
            return Err(CoreError::InvalidArgs(format!(
                "id de coleção inválido: {raw:?}"
            )));
        }
        if !file.collections.iter().any(|c| c.id == id) {
            return Err(CoreError::InvalidArgs(format!("coleção inexistente: {id}")));
        }
        if seen.insert(id.to_string()) {
            out.push(id.to_string());
        }
    }
    Ok(out)
}

fn normalize_relations(tool_id: &str, uses: &[String]) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in uses {
        let target = raw.trim();
        if !is_valid_tool_id(target) {
            return Err(CoreError::InvalidArgs(format!(
                "id de ferramenta inválido na relação: {raw:?}"
            )));
        }
        if target == tool_id {
            return Err(CoreError::InvalidArgs(
                "uma ferramenta não pode usar a si mesma".into(),
            ));
        }
        if seen.insert(target.to_string()) {
            out.push(target.to_string());
        }
    }
    Ok(out)
}

fn normalize_pending(items: &[PendingItem]) -> Result<Vec<PendingItem>> {
    if items.len() > MAX_PENDING {
        return Err(CoreError::InvalidArgs(format!(
            "limite de {MAX_PENDING} pendências por ferramenta"
        )));
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let text = item.text.trim();
        if text.is_empty() {
            return Err(CoreError::InvalidArgs("pendência com texto vazio".into()));
        }
        if text.chars().count() > 2000 {
            return Err(CoreError::InvalidArgs(
                "texto de pendência excede 2000 caracteres".into(),
            ));
        }
        let mut id = item.id.trim().to_string();
        if id.is_empty() || !seen.insert(id.clone()) {
            loop {
                let candidate = Uuid::new_v4().to_string();
                if seen.insert(candidate.clone()) {
                    id = candidate;
                    break;
                }
            }
        }
        out.push(PendingItem {
            id,
            text: text.to_string(),
            done: item.done,
        });
    }
    Ok(out)
}

impl OrganizationFile {
    /// Valida o arquivo lido (estrito: campos desconhecidos já são rejeitados pelo serde).
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(invalid(format!(
                "schemaVersion não suportado em organization.json: {} (esperado {SCHEMA_VERSION})",
                self.schema_version
            )));
        }
        let mut collection_ids = BTreeSet::new();
        for collection in &self.collections {
            if !is_valid_tool_id(&collection.id) {
                return Err(invalid(format!(
                    "id de coleção inválido em organization.json: {:?}",
                    collection.id
                )));
            }
            if !collection_ids.insert(collection.id.clone()) {
                return Err(invalid(format!(
                    "coleção duplicada em organization.json: {}",
                    collection.id
                )));
            }
            validate_collection_fields(
                &collection.name,
                &collection.description,
                collection.color.as_deref(),
            )
            .map_err(|err| invalid(err.to_string()))?;
        }
        for (tool_id, entry) in &self.tools {
            if !is_valid_tool_id(tool_id) {
                return Err(invalid(format!(
                    "id de ferramenta inválido em organization.json: {tool_id:?}"
                )));
            }
            for tag in &entry.tags {
                if tag.trim().is_empty() || tag.chars().count() > MAX_TAG_CHARS {
                    return Err(invalid(format!(
                        "tag inválida em organization.json ({tool_id}): {tag:?}"
                    )));
                }
            }
            if entry.tags.len() > MAX_TAGS {
                return Err(invalid(format!(
                    "tags demais em organization.json ({tool_id})"
                )));
            }
            for (name, value) in [
                ("purpose", &entry.purpose),
                ("howTo", &entry.how_to),
                ("examples", &entry.examples),
                ("notes", &entry.notes),
            ] {
                if value.chars().count() > MAX_TEXT_CHARS {
                    return Err(invalid(format!(
                        "campo {name} de {tool_id} excede {MAX_TEXT_CHARS} caracteres"
                    )));
                }
            }
            if entry.pending.len() > MAX_PENDING {
                return Err(invalid(format!(
                    "pendências demais em organization.json ({tool_id})"
                )));
            }
            let mut pending_ids = BTreeSet::new();
            for item in &entry.pending {
                if item.id.trim().is_empty()
                    || !pending_ids.insert(item.id.clone())
                    || item.text.trim().is_empty()
                {
                    return Err(invalid(format!(
                        "pendência inválida em organization.json ({tool_id})"
                    )));
                }
            }
            let mut seen_uses = BTreeSet::new();
            for target in &entry.uses {
                if !is_valid_tool_id(target)
                    || target == tool_id
                    || !seen_uses.insert(target.clone())
                {
                    return Err(invalid(format!(
                        "relação inválida em organization.json ({tool_id} -> {target})"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Lê `organization.json`; ausente devolve organização vazia.
pub fn load_organization(workspace_dir: &Path) -> Result<OrganizationFile> {
    let path = organization_file(workspace_dir);
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(OrganizationFile::default());
        }
        Err(err) => return Err(err.into()),
    };
    if !metadata.is_file() {
        return Err(invalid(format!("{} não é um arquivo", path.display())));
    }
    if metadata.len() > MAX_FILE_BYTES {
        return Err(invalid(format!(
            "organization.json excede {} bytes",
            MAX_FILE_BYTES
        )));
    }
    let bytes = std::fs::read(&path)?;
    let file: OrganizationFile = serde_json::from_slice(&bytes).map_err(|err| {
        invalid(format!(
            "organization.json inválido: {err} (o arquivo não foi alterado)"
        ))
    })?;
    file.validate().map_err(|err| match err {
        CoreError::InvalidConfig(_) => err,
        other => invalid(other.to_string()),
    })?;
    Ok(file)
}

/// Grava `organization.json` de forma atômica e estável.
pub fn save_organization(workspace_dir: &Path, file: &OrganizationFile) -> Result<()> {
    file.validate()?;
    let dir = organization_dir(workspace_dir);
    std::fs::create_dir_all(&dir)?;
    let mut json = serde_json::to_string_pretty(file)?;
    json.push('\n');
    let target = dir.join(ORGANIZATION_FILE);
    let temp = dir.join(format!(".{ORGANIZATION_FILE}.{}.tmp", Uuid::new_v4()));
    std::fs::write(&temp, json.as_bytes())?;
    if let Err(err) = std::fs::rename(&temp, &target) {
        let _ = std::fs::remove_file(&temp);
        return Err(err.into());
    }
    Ok(())
}

fn mutate<F>(workspace_dir: &Path, f: F) -> Result<OrganizationFile>
where
    F: FnOnce(&mut OrganizationFile) -> Result<()>,
{
    let mut file = load_organization(workspace_dir)?;
    f(&mut file)?;
    file.validate()?;
    save_organization(workspace_dir, &file)?;
    Ok(file)
}

// ---------------------------------------------------------------------------
// Mutações
// ---------------------------------------------------------------------------

pub fn update_tool_meta(
    workspace_dir: &Path,
    tool_id: &str,
    patch: &ToolOrgPatch,
) -> Result<OrganizationFile> {
    if !is_valid_tool_id(tool_id) {
        return Err(CoreError::InvalidArgs(format!(
            "id de ferramenta inválido: {tool_id:?}"
        )));
    }
    mutate(workspace_dir, |file| {
        let collections = match &patch.collections {
            Some(ids) => Some(normalize_collection_refs(ids, file)?),
            None => None,
        };
        let tags = match &patch.tags {
            Some(tags) => Some(normalize_tags(tags)?),
            None => None,
        };
        let entry = file.tools.entry(tool_id.to_string()).or_default();
        if let Some(status) = patch.status {
            entry.status = status;
        }
        if let Some(favorite) = patch.favorite {
            entry.favorite = favorite;
        }
        if let Some(collections) = collections {
            entry.collections = collections;
        }
        if let Some(tags) = tags {
            entry.tags = tags;
        }
        Ok(())
    })
}

pub fn update_tool_page(
    workspace_dir: &Path,
    tool_id: &str,
    page: &ToolPageInput,
) -> Result<OrganizationFile> {
    if !is_valid_tool_id(tool_id) {
        return Err(CoreError::InvalidArgs(format!(
            "id de ferramenta inválido: {tool_id:?}"
        )));
    }
    check_text_len("purpose", &page.purpose)?;
    check_text_len("howTo", &page.how_to)?;
    check_text_len("examples", &page.examples)?;
    check_text_len("notes", &page.notes)?;
    let pending = normalize_pending(&page.pending)?;
    mutate(workspace_dir, |file| {
        let entry = file.tools.entry(tool_id.to_string()).or_default();
        entry.purpose = page.purpose.clone();
        entry.how_to = page.how_to.clone();
        entry.examples = page.examples.clone();
        entry.notes = page.notes.clone();
        entry.pending = pending;
        Ok(())
    })
}

pub fn set_tool_relations(
    workspace_dir: &Path,
    tool_id: &str,
    uses: &[String],
) -> Result<OrganizationFile> {
    if !is_valid_tool_id(tool_id) {
        return Err(CoreError::InvalidArgs(format!(
            "id de ferramenta inválido: {tool_id:?}"
        )));
    }
    let normalized = normalize_relations(tool_id, uses)?;
    mutate(workspace_dir, |file| {
        let entry = file.tools.entry(tool_id.to_string()).or_default();
        entry.uses = normalized;
        Ok(())
    })
}

pub fn create_collection(
    workspace_dir: &Path,
    input: &CollectionInput,
) -> Result<OrganizationFile> {
    let id = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| CoreError::InvalidArgs("id da coleção é obrigatório".into()))?;
    if !is_valid_tool_id(id) {
        return Err(CoreError::InvalidArgs(format!(
            "id de coleção inválido: {id:?} (use kebab-case, 2 a 64 caracteres)"
        )));
    }
    let name = input.name.trim().to_string();
    let description = input
        .description
        .clone()
        .unwrap_or_default()
        .trim()
        .to_string();
    let color = input
        .color
        .clone()
        .filter(|value| !value.trim().is_empty())
        .map(|value| value.trim().to_lowercase());
    validate_collection_fields(&name, &description, color.as_deref())?;
    mutate(workspace_dir, |file| {
        if file.collections.iter().any(|item| item.id == id) {
            return Err(CoreError::AlreadyExists(format!("coleção {id}")));
        }
        file.collections.push(Collection {
            id: id.to_string(),
            name,
            description,
            color,
        });
        Ok(())
    })
}

pub fn update_collection(
    workspace_dir: &Path,
    collection_id: &str,
    input: &CollectionInput,
) -> Result<OrganizationFile> {
    if let Some(id) = input.id.as_deref().map(str::trim) {
        if !id.is_empty() && id != collection_id {
            return Err(CoreError::InvalidArgs(
                "id da coleção não pode ser alterado".into(),
            ));
        }
    }
    let name = input.name.trim().to_string();
    let description = input
        .description
        .clone()
        .unwrap_or_default()
        .trim()
        .to_string();
    let color = input
        .color
        .clone()
        .filter(|value| !value.trim().is_empty())
        .map(|value| value.trim().to_lowercase());
    validate_collection_fields(&name, &description, color.as_deref())?;
    mutate(workspace_dir, |file| {
        let collection = file
            .collections
            .iter_mut()
            .find(|item| item.id == collection_id)
            .ok_or_else(|| {
                CoreError::InvalidArgs(format!("coleção não encontrada: {collection_id}"))
            })?;
        collection.name = name;
        collection.description = description;
        collection.color = color;
        Ok(())
    })
}

pub fn delete_collection(workspace_dir: &Path, collection_id: &str) -> Result<OrganizationFile> {
    mutate(workspace_dir, |file| {
        let before = file.collections.len();
        file.collections.retain(|item| item.id != collection_id);
        if file.collections.len() == before {
            return Err(CoreError::InvalidArgs(format!(
                "coleção não encontrada: {collection_id}"
            )));
        }
        for entry in file.tools.values_mut() {
            entry.collections.retain(|id| id != collection_id);
        }
        Ok(())
    })
}

pub fn relink_orphan(workspace_dir: &Path, old_id: &str, new_id: &str) -> Result<OrganizationFile> {
    let new_id = new_id.trim();
    if !is_valid_tool_id(new_id) {
        return Err(CoreError::InvalidArgs(format!(
            "id de destino inválido: {new_id:?}"
        )));
    }
    if old_id == new_id {
        return Err(CoreError::InvalidArgs(
            "o destino do religamento é o próprio órfão".into(),
        ));
    }
    mutate(workspace_dir, |file| {
        if !file.tools.contains_key(old_id) {
            return Err(CoreError::ToolNotFound(old_id.to_string()));
        }
        if file.tools.contains_key(new_id) {
            return Err(CoreError::OrganizationConflict(format!(
                "a ferramenta {new_id} já possui dados de organização; nenhum dado foi alterado"
            )));
        }
        let entry = file
            .tools
            .remove(old_id)
            .ok_or_else(|| CoreError::ToolNotFound(old_id.to_string()))?;
        file.tools.insert(new_id.to_string(), entry);
        for (source, item) in file.tools.iter_mut() {
            let mut seen = BTreeSet::new();
            let mut rewritten = Vec::with_capacity(item.uses.len());
            for target in &item.uses {
                let mapped = if target == old_id {
                    new_id
                } else {
                    target.as_str()
                };
                if mapped != source && seen.insert(mapped.to_string()) {
                    rewritten.push(mapped.to_string());
                }
            }
            if rewritten != item.uses {
                item.uses = rewritten;
            }
        }
        Ok(())
    })
}

pub fn delete_orphan(workspace_dir: &Path, orphan_id: &str) -> Result<OrganizationFile> {
    mutate(workspace_dir, |file| {
        if file.tools.remove(orphan_id).is_none() {
            return Err(CoreError::ToolNotFound(orphan_id.to_string()));
        }
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// Visão, conciliação ficha × organização e órfãos
// ---------------------------------------------------------------------------

fn compute_used_by(file: &OrganizationFile) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (source, entry) in &file.tools {
        for target in &entry.uses {
            if target != source {
                map.entry(target.clone()).or_default().push(source.clone());
            }
        }
    }
    for sources in map.values_mut() {
        sources.sort();
        sources.dedup();
    }
    map
}

fn merged_entry(file: &OrganizationFile, tool: &Tool) -> ToolOrganization {
    let tool_tags =
        crate::model::merge_legacy_category_into_tags(Some(&tool.tags), Some(&tool.category));
    match file.tools.get(&tool.id) {
        Some(existing) => {
            let mut entry = existing.clone();
            if entry.tags.is_empty() && !tool_tags.is_empty() {
                entry.tags = tool_tags;
            }
            if entry.notes.is_empty() && !tool.notes.is_empty() {
                entry.notes = tool.notes.clone();
            }
            entry
        }
        None => ToolOrganization {
            status: tool.status,
            tags: tool_tags,
            notes: tool.notes.clone(),
            ..ToolOrganization::default()
        },
    }
}

fn build_view(
    file: OrganizationFile,
    tools_list: &[Tool],
    error: Option<String>,
) -> OrganizationView {
    let used_by = compute_used_by(&file);
    let empty: Vec<String> = Vec::new();
    let valid_ids: BTreeSet<String> = tools_list.iter().map(|t| t.id.clone()).collect();
    let mut tools = BTreeMap::new();
    for tool in tools_list {
        let entry = merged_entry(&file, tool);
        let sources = used_by.get(&tool.id).unwrap_or(&empty);
        tools.insert(
            tool.id.clone(),
            ToolOrganizationView::from_entry(&tool.id, &entry, sources),
        );
    }
    let mut orphans = Vec::new();
    for (tool_id, entry) in &file.tools {
        if !valid_ids.contains(tool_id) {
            let sources = used_by.get(tool_id).unwrap_or(&empty);
            orphans.push(ToolOrganizationView::from_entry(tool_id, entry, sources));
        }
    }
    OrganizationView {
        collections: file.collections,
        tools,
        orphans,
        error,
    }
}

/// Monta a visão da organização conciliando com `status`, `tags` e `notes` das fichas.
/// Erros de leitura viram `OrganizationView::error` sem impedir o catálogo.
pub fn organization_view(workspace_dir: &Path, tools: &[Tool]) -> OrganizationView {
    match load_organization(workspace_dir) {
        Ok(file) => build_view(file, tools, None),
        Err(err) => build_view(OrganizationFile::default(), tools, Some(err.to_string())),
    }
}

// ---------------------------------------------------------------------------
// Busca ampliada (Ctrl+K)
// ---------------------------------------------------------------------------

/// Dobra acentos comuns do português e minúsculas para busca diacrítica-insensível.
fn fold_char(ch: char) -> char {
    let lower = ch.to_lowercase().next().unwrap_or(ch);
    match lower {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        other => other,
    }
}

pub fn normalize_search_text(input: &str) -> String {
    input.chars().map(fold_char).collect()
}

fn make_snippet(text: &str, needle: &str) -> Option<String> {
    if needle.is_empty() {
        return None;
    }
    let mut normalized = String::new();
    let mut byte_map: Vec<usize> = Vec::new();
    for (byte_idx, ch) in text.char_indices() {
        let folded = fold_char(ch);
        let mut buf = [0u8; 4];
        let encoded = folded.encode_utf8(&mut buf);
        for _ in 0..encoded.len() {
            byte_map.push(byte_idx);
        }
        normalized.push_str(encoded);
    }
    let pos = normalized.find(needle)?;
    let end_norm = (pos + needle.len()).min(normalized.len());
    let match_start = byte_map.get(pos).copied().unwrap_or(0);
    let match_end = byte_map.get(end_norm).copied().unwrap_or(text.len());
    let mut start = match_start.saturating_sub(40);
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (match_end + 60).min(text.len());
    while end < text.len() && !text.is_char_boundary(end) {
        end += 1;
    }
    let cleaned = text[start..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!(
        "{}{}{}",
        if start > 0 { "…" } else { "" },
        cleaned,
        if end < text.len() { "…" } else { "" }
    ))
}

struct HitBuilder {
    tool_id: String,
    best: Option<SearchHit>,
}

impl HitBuilder {
    fn new(tool_id: &str) -> Self {
        Self {
            tool_id: tool_id.to_string(),
            best: None,
        }
    }

    fn consider(&mut self, score: u32, origin: SearchOrigin, field: &str, snippet: Option<String>) {
        let replace = match &self.best {
            None => true,
            Some(current) => score > current.score,
        };
        if replace {
            self.best = Some(SearchHit {
                tool_id: self.tool_id.clone(),
                score,
                origin,
                field: field.to_string(),
                snippet,
            });
        }
    }
}

/// Busca em metadados (`id`, `name`, `type`, `description`, `category`, `link`, `notes`),
/// tags, página de organização, pendências e documentação (`README.md`/`SKILL.md`).
pub fn search_catalog(
    workspace_dir: &Path,
    tools: &[Tool],
    query: &str,
    include_archived: bool,
) -> Vec<SearchHit> {
    let needle = normalize_search_text(query.trim());
    if needle.is_empty() {
        return Vec::new();
    }
    let org = load_organization(workspace_dir).unwrap_or_default();
    let mut hits: Vec<SearchHit> = Vec::new();
    for tool in tools {
        let entry = merged_entry(&org, tool);
        if !include_archived && entry.status == ToolStatus::Archived {
            continue;
        }
        let mut builder = HitBuilder::new(&tool.id);

        let id_norm = normalize_search_text(&tool.id);
        let name_norm = normalize_search_text(&tool.name);
        let type_norm = normalize_search_text(&format!(
            "{} {}",
            tool.tool_type.id(),
            tool.tool_type.label()
        ));
        let desc_norm = normalize_search_text(&tool.description);
        let category_norm = normalize_search_text(&tool.category);
        let link_str = tool.link.as_deref().unwrap_or("");
        let link_norm = normalize_search_text(link_str);
        let notes_norm = normalize_search_text(&tool.notes);

        let mut meta_score = 0u32;
        let mut meta_field = "metadados";
        for (field, value, weight) in [
            ("id", id_norm.as_str(), 40u32),
            ("nome", name_norm.as_str(), 35),
            ("tipo", type_norm.as_str(), 20),
            ("descrição", desc_norm.as_str(), 12),
            ("categoria", category_norm.as_str(), 12),
            ("link", link_norm.as_str(), 10),
            ("notas", notes_norm.as_str(), 10),
        ] {
            if value.is_empty() {
                continue;
            }
            if value == needle {
                meta_score = meta_score.max(100 * weight / 40 + 50);
                meta_field = field;
            } else if value.starts_with(&needle) {
                meta_score = meta_score.max(60 * weight / 40 + 20);
                meta_field = field;
            } else if value.contains(&needle) {
                meta_score = meta_score.max(weight);
                meta_field = field;
            }
        }
        if meta_score > 0 {
            let snippet = match meta_field {
                "descrição" => Some(tool.description.clone()),
                "id" => Some(tool.id.clone()),
                "nome" => Some(tool.name.clone()),
                "tipo" => Some(tool.tool_type.label().to_string()),
                "link" => Some(link_str.to_string()),
                "notas" => make_snippet(&tool.notes, &needle),
                _ => None,
            };
            builder.consider(meta_score, SearchOrigin::Metadata, meta_field, snippet);
        }

        for tag in &entry.tags {
            let normalized = normalize_search_text(tag);
            if normalized.contains(&needle) {
                let score = if normalized == needle { 90 } else { 55 };
                builder.consider(score, SearchOrigin::Tag, &format!("tag: {tag}"), None);
            }
        }

        let page_fields: [(&str, &str); 4] = [
            ("Para que serve", &entry.purpose),
            ("Como usar", &entry.how_to),
            ("Exemplos", &entry.examples),
            ("Anotações", &entry.notes),
        ];
        for (label, value) in page_fields {
            if normalize_search_text(value).contains(&needle) {
                builder.consider(25, SearchOrigin::Page, label, make_snippet(value, &needle));
            }
        }
        for item in &entry.pending {
            if normalize_search_text(&item.text).contains(&needle) {
                builder.consider(
                    28,
                    SearchOrigin::Page,
                    "Pendências",
                    Some(item.text.clone()),
                );
                break;
            }
        }

        if let Ok(doc) = crate::discovery::read_doc(tool) {
            if normalize_search_text(&doc.content).contains(&needle) {
                builder.consider(
                    10,
                    SearchOrigin::Docs,
                    "Documentação",
                    make_snippet(&doc.content, &needle),
                );
            }
        }

        if let Some(hit) = builder.best {
            hits.push(hit);
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.tool_id.cmp(&b.tool_id))
    });
    hits
}

// ---------------------------------------------------------------------------
// Atalhos externos (editor/terminal): template de argv, sem shell
// ---------------------------------------------------------------------------

/// Interpreta a preferência `shortcut.*.argv` (JSON array de strings não vazias).
pub fn parse_shortcut_argv(raw: &str) -> Result<Vec<String>> {
    let tokens: Vec<String> = serde_json::from_str(raw)
        .map_err(|err| CoreError::InvalidConfig(format!("lista de argumentos inválida: {err}")))?;
    if tokens.is_empty() {
        return Err(CoreError::InvalidConfig("lista de argumentos vazia".into()));
    }
    if tokens
        .iter()
        .any(|token| token.is_empty() || token.contains('\0'))
    {
        return Err(CoreError::InvalidConfig(
            "argumento vazio ou com caractere NUL".into(),
        ));
    }
    Ok(tokens)
}

/// Substitui `{path}` pela pasta da ferramenta; se ausente, acrescenta a pasta ao final.
pub fn build_shortcut_argv(template: &[String], tool_dir: &Path) -> Vec<String> {
    let path = tool_dir.to_string_lossy().to_string();
    let mut had_placeholder = false;
    let mut out: Vec<String> = template
        .iter()
        .map(|token| {
            if token.contains("{path}") {
                had_placeholder = true;
                token.replace("{path}", &path)
            } else {
                token.clone()
            }
        })
        .collect();
    if !had_placeholder {
        out.push(path);
    }
    out
}

/// Monta o comando resolvido para um atalho externo usando `tool_dir` (qualquer pasta).
pub fn resolve_shortcut_command(tool_dir: &Path, template: &[String]) -> Result<ResolvedCommand> {
    let argv = build_shortcut_argv(template, tool_dir);
    paths::resolve_command(tool_dir, &argv, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ToolCard, ToolSource, ToolType};

    #[test]
    fn search_catalog_encontra_tag_migrada_de_category_legado() {
        let workspace = tempfile::tempdir().unwrap();
        let tool_dir = tempfile::tempdir().unwrap();
        let card = ToolCard {
            schema_version: Some(2),
            id: "legado-busca".into(),
            name: "Legado Busca".into(),
            tool_type: ToolType::Cli,
            description: None,
            version: None,
            status: Some(ToolStatus::Ready),
            category: Some("automacao".into()),
            tags: Some(vec!["python".into()]),
            users: None,
            link: None,
            notes: None,
            actions: None,
        };
        let tool = Tool::from_card(
            card,
            tool_dir.path().to_path_buf(),
            ToolSource::Workspace,
            true,
            Vec::new(),
        );

        let view = organization_view(workspace.path(), &[tool.clone()]);
        assert_eq!(
            view.tools.get("legado-busca").unwrap().tags,
            vec!["python", "automacao"]
        );

        let hits = search_catalog(workspace.path(), &[tool], "automacao", true);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].tool_id, "legado-busca");
        assert_eq!(hits[0].origin, SearchOrigin::Tag);
        assert_eq!(hits[0].field, "tag: automacao");
    }
}
