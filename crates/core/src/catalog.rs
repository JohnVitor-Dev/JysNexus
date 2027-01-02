//! Registro persistente de ferramentas externas e fichas salvas fora da pasta da ferramenta.
//! Armazenado em `<data_dir>/catalog.json` (fora do git), com escrita atômica.

use crate::error::{CoreError, Result};
use crate::manifest::validate_card;
use crate::model::{IssueSeverity, ToolCard};
use crate::paths::{atomic_write_file, is_valid_tool_id, strip_utf8_bom};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const CATALOG_SCHEMA_VERSION: u32 = 1;
pub const CATALOG_FILE_NAME: &str = "catalog.json";
pub const MAX_WATCHED_FOLDERS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CatalogEntrySource {
    Internal,
    External,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    pub id: String,
    pub path: PathBuf,
    pub source: CatalogEntrySource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<ToolCard>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogFile {
    pub schema_version: u32,
    #[serde(default)]
    pub entries: Vec<CatalogEntry>,
    #[serde(default)]
    pub watched_folders: Vec<PathBuf>,
}

impl Default for CatalogFile {
    fn default() -> Self {
        Self {
            schema_version: CATALOG_SCHEMA_VERSION,
            entries: Vec::new(),
            watched_folders: Vec::new(),
        }
    }
}

/// Caminho do arquivo de registro do catálogo em `data_dir`.
pub fn catalog_path(data_dir: &Path) -> PathBuf {
    data_dir.join(CATALOG_FILE_NAME)
}

/// Carrega `<data_dir>/catalog.json`. Se não existir, retorna catálogo vazio.
pub fn load_catalog(data_dir: &Path) -> Result<CatalogFile> {
    let path = catalog_path(data_dir);
    if !path.is_file() {
        return Ok(CatalogFile::default());
    }
    let bytes = std::fs::read(&path)?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| CoreError::InvalidConfig("catalog.json não está em UTF-8 válido".into()))?;
    let text = strip_utf8_bom(text);
    let mut catalog: CatalogFile = serde_json::from_str(text)?;
    catalog.schema_version = CATALOG_SCHEMA_VERSION;
    for entry in &mut catalog.entries {
        if let Some(card) = entry.card.as_mut() {
            card.normalize_legacy_category();
        }
    }
    catalog.watched_folders = dedup_paths(catalog.watched_folders);
    Ok(catalog)
}

/// Persiste `<data_dir>/catalog.json` atomicamente (arquivo temporário no mesmo diretório + rename).
/// Fichas externas com `category` legado são normalizadas (valor mesclado em `tags`, `category: None`).
pub fn save_catalog(data_dir: &Path, catalog: &CatalogFile) -> Result<()> {
    let path = catalog_path(data_dir);

    let mut normalized = catalog.clone();
    for entry in &mut normalized.entries {
        if let Some(card) = entry.card.as_mut() {
            card.normalize_legacy_category();
        }
    }
    normalized.watched_folders = dedup_paths(normalized.watched_folders);

    let mut payload = serde_json::to_vec_pretty(&normalized)?;
    payload.push(b'\n');
    atomic_write_file(&path, &payload, None)
}

pub(crate) fn path_key(path: &Path) -> String {
    let normalized = normalize_for_key(path);
    let raw = normalized.to_string_lossy();
    #[cfg(windows)]
    {
        raw.to_lowercase()
    }
    #[cfg(not(windows))]
    {
        raw.into_owned()
    }
}

pub(crate) fn paths_equal(a: &Path, b: &Path) -> bool {
    path_key(a) == path_key(b)
}

fn normalize_for_key(path: &Path) -> PathBuf {
    if let Ok(canon) = dunce::canonicalize(path) {
        return canon;
    }
    // Remove barras finais redundantes mantendo prefixos como `C:\` ou `/`.
    path.components().collect()
}

pub(crate) fn dedup_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in paths {
        if raw.as_os_str().is_empty() {
            continue;
        }
        let normalized = normalize_for_key(&raw);
        let key = path_key(&normalized);
        if seen.insert(key) {
            out.push(normalized);
        }
    }
    out
}

/// Busca uma entrada pelo `id`.
pub fn find_entry<'a>(catalog: &'a CatalogFile, id: &str) -> Option<&'a CatalogEntry> {
    catalog.entries.iter().find(|entry| entry.id == id)
}

pub(crate) fn validate_and_normalize_entry(entry: &mut CatalogEntry) -> Result<()> {
    if !is_valid_tool_id(&entry.id) {
        return Err(CoreError::InvalidManifest(format!(
            "id inválido: {:?}",
            entry.id
        )));
    }
    if entry.source == CatalogEntrySource::External && entry.card.is_none() {
        return Err(CoreError::InvalidManifest(
            "entrada externa exige uma ficha (card)".into(),
        ));
    }
    if let Some(card) = &mut entry.card {
        if card.id != entry.id {
            return Err(CoreError::InvalidManifest(format!(
                "id da ficha ({:?}) difere do id da entrada ({:?})",
                card.id, entry.id
            )));
        }
        let errors: Vec<_> = validate_card(card, None)
            .into_iter()
            .filter(|i| i.severity == IssueSeverity::Error)
            .collect();
        if !errors.is_empty() {
            return Err(CoreError::InvalidManifest(
                errors
                    .into_iter()
                    .map(|i| i.message)
                    .collect::<Vec<_>>()
                    .join("; "),
            ));
        }
        card.normalize_legacy_category();
    }
    Ok(())
}

/// Adiciona uma nova entrada ao catálogo, validando `id` e unicidade.
/// Nunca escreve arquivos dentro da pasta da ferramenta.
pub fn add_entry(data_dir: &Path, mut entry: CatalogEntry) -> Result<CatalogFile> {
    validate_and_normalize_entry(&mut entry)?;

    let mut catalog = load_catalog(data_dir)?;
    if catalog.entries.iter().any(|e| e.id == entry.id) {
        return Err(CoreError::AlreadyExists(entry.id));
    }
    catalog.entries.push(entry);
    catalog.entries.sort_by(|a, b| a.id.cmp(&b.id));
    save_catalog(data_dir, &catalog)?;
    Ok(catalog)
}

/// Adiciona múltiplas entradas ao catálogo atomicamente, validando todas antes de gravar.
pub fn add_entries_batch(data_dir: &Path, mut entries: Vec<CatalogEntry>) -> Result<CatalogFile> {
    if entries.is_empty() {
        return load_catalog(data_dir);
    }
    let mut batch_ids = BTreeSet::new();
    for entry in &mut entries {
        validate_and_normalize_entry(entry)?;
        if !batch_ids.insert(entry.id.clone()) {
            return Err(CoreError::AlreadyExists(entry.id.clone()));
        }
    }

    let mut catalog = load_catalog(data_dir)?;
    for entry in &entries {
        if catalog.entries.iter().any(|e| e.id == entry.id) {
            return Err(CoreError::AlreadyExists(entry.id.clone()));
        }
    }
    catalog.entries.extend(entries);
    catalog.entries.sort_by(|a, b| a.id.cmp(&b.id));
    save_catalog(data_dir, &catalog)?;
    Ok(catalog)
}

/// Atualiza o caminho da pasta de uma entrada existente em `catalog.json`.
pub fn relocate_entry(data_dir: &Path, id: &str, new_path: &Path) -> Result<CatalogEntry> {
    if !new_path.is_dir() {
        return Err(CoreError::CwdInvalid(format!(
            "pasta não encontrada: {}",
            new_path.display()
        )));
    }
    let resolved = dunce::canonicalize(new_path).map_err(|err| {
        CoreError::CwdInvalid(format!(
            "pasta inacessível ({}): {err}",
            new_path.display()
        ))
    })?;
    let mut catalog = load_catalog(data_dir)?;
    let entry = catalog
        .entries
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| CoreError::ToolNotFound(id.to_string()))?;
    entry.path = resolved;
    let updated = entry.clone();
    save_catalog(data_dir, &catalog)?;
    Ok(updated)
}

/// Lista as pastas vigiadas configuradas em `catalog.json`.
pub fn list_watched_folders(data_dir: &Path) -> Result<Vec<PathBuf>> {
    Ok(load_catalog(data_dir)?.watched_folders)
}

/// Adiciona uma pasta vigiada após validar existência e limite máximo (`MAX_WATCHED_FOLDERS`).
pub fn add_watched_folder(data_dir: &Path, path: &Path) -> Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Err(CoreError::CwdInvalid(format!(
            "pasta vigiada não encontrada: {}",
            path.display()
        )));
    }
    let resolved = dunce::canonicalize(path).map_err(|err| {
        CoreError::CwdInvalid(format!(
            "pasta vigiada inacessível ({}): {err}",
            path.display()
        ))
    })?;
    let mut catalog = load_catalog(data_dir)?;
    if catalog
        .watched_folders
        .iter()
        .any(|existing| paths_equal(existing, &resolved))
    {
        return Ok(catalog.watched_folders);
    }
    if catalog.watched_folders.len() >= MAX_WATCHED_FOLDERS {
        return Err(CoreError::InvalidArgs(format!(
            "limite máximo de {MAX_WATCHED_FOLDERS} pastas vigiadas atingido"
        )));
    }
    catalog.watched_folders.push(resolved);
    save_catalog(data_dir, &catalog)?;
    Ok(catalog.watched_folders)
}

/// Remove uma pasta vigiada de `catalog.json`.
pub fn remove_watched_folder(data_dir: &Path, path: &Path) -> Result<Vec<PathBuf>> {
    let mut catalog = load_catalog(data_dir)?;
    let before = catalog.watched_folders.len();
    catalog
        .watched_folders
        .retain(|existing| !paths_equal(existing, path));
    if catalog.watched_folders.len() != before {
        save_catalog(data_dir, &catalog)?;
    }
    Ok(catalog.watched_folders)
}

/// Atualiza a ficha externa (`card`) de uma entrada existente no catálogo.
/// Se a entrada era `Internal`, mantém a pasta intacta e passa a usar a ficha salva fora dela.
pub fn update_entry_card(data_dir: &Path, id: &str, mut card: ToolCard) -> Result<CatalogEntry> {
    if card.id != id {
        return Err(CoreError::InvalidManifest(format!(
            "não é permitido alterar o id da ferramenta ({id:?} != {:?})",
            card.id
        )));
    }
    let errors: Vec<_> = validate_card(&card, None)
        .into_iter()
        .filter(|i| i.severity == IssueSeverity::Error)
        .collect();
    if !errors.is_empty() {
        return Err(CoreError::InvalidManifest(
            errors
                .into_iter()
                .map(|i| i.message)
                .collect::<Vec<_>>()
                .join("; "),
        ));
    }
    card.normalize_legacy_category();

    let mut catalog = load_catalog(data_dir)?;
    let entry = catalog
        .entries
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| CoreError::ToolNotFound(id.to_string()))?;

    entry.card = Some(card);
    entry.source = CatalogEntrySource::External;
    let updated = entry.clone();
    save_catalog(data_dir, &catalog)?;
    Ok(updated)
}

/// Remove uma entrada do catálogo pelo `id`. Nunca apaga arquivos da pasta da ferramenta.
/// Retorna `true` se uma entrada foi removida.
pub fn remove_entry(data_dir: &Path, id: &str) -> Result<bool> {
    let mut catalog = load_catalog(data_dir)?;
    let before = catalog.entries.len();
    catalog.entries.retain(|e| e.id != id);
    if catalog.entries.len() == before {
        return Ok(false);
    }
    save_catalog(data_dir, &catalog)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ToolType;

    fn sample_card(id: &str, name: &str) -> ToolCard {
        ToolCard {
            schema_version: Some(2),
            id: id.into(),
            name: name.into(),
            tool_type: ToolType::Cli,
            description: Some("Descrição de teste".into()),
            version: None,
            status: None,
            category: None,
            tags: None,
            users: None,
            link: None,
            notes: None,
            actions: None,
        }
    }

    #[test]
    fn carrega_vazio_quando_arquivo_nao_existe() {
        let data_dir = tempfile::tempdir().unwrap();
        let catalog = load_catalog(data_dir.path()).unwrap();
        assert_eq!(catalog.schema_version, CATALOG_SCHEMA_VERSION);
        assert!(catalog.entries.is_empty());
    }

    #[test]
    fn add_update_remove_sem_tocar_na_pasta_da_ferramenta() {
        let data_dir = tempfile::tempdir().unwrap();
        let tool_dir = tempfile::tempdir().unwrap();
        std::fs::write(tool_dir.path().join("README.md"), b"# Tool").unwrap();

        let entry = CatalogEntry {
            id: "minha-tool".into(),
            path: tool_dir.path().to_path_buf(),
            source: CatalogEntrySource::External,
            card: Some(sample_card("minha-tool", "Minha Tool")),
        };
        let cat = add_entry(data_dir.path(), entry.clone()).unwrap();
        assert_eq!(cat.entries.len(), 1);
        assert!(find_entry(&cat, "minha-tool").is_some());

        // Não criou jys.json na pasta da ferramenta.
        assert!(!tool_dir.path().join("jys.json").exists());

        // Duplicata rejeitada.
        let dup_err = add_entry(data_dir.path(), entry).unwrap_err();
        assert_eq!(dup_err.code(), "already_exists");

        // Atualização de ficha externa.
        let mut updated_card = sample_card("minha-tool", "Minha Tool v2");
        updated_card.version = Some("2.0".into());
        let updated = update_entry_card(data_dir.path(), "minha-tool", updated_card).unwrap();
        assert_eq!(updated.card.unwrap().name, "Minha Tool v2");

        // Remoção não apaga pasta da ferramenta.
        assert!(remove_entry(data_dir.path(), "minha-tool").unwrap());
        assert!(!remove_entry(data_dir.path(), "minha-tool").unwrap());
        assert!(tool_dir.path().join("README.md").exists());
    }

    #[test]
    fn migra_category_legado_ao_carregar_e_salvar_catalog_json() {
        let data_dir = tempfile::tempdir().unwrap();
        let raw = r#"{
            "schemaVersion": 1,
            "entries": [
                {
                    "id": "ext-legado",
                    "path": "C:/tools/ext-legado",
                    "source": "external",
                    "card": {
                        "schemaVersion": 2,
                        "id": "ext-legado",
                        "name": "Ext Legado",
                        "type": "cli",
                        "category": "Produtividade",
                        "tags": ["cli", "produtividade"]
                    }
                },
                {
                    "id": "ext-novo-cat",
                    "path": "C:/tools/ext-novo-cat",
                    "source": "external",
                    "card": {
                        "schemaVersion": 2,
                        "id": "ext-novo-cat",
                        "name": "Ext Novo Cat",
                        "type": "app",
                        "category": "Utilidades",
                        "tags": ["desktop"]
                    }
                }
            ]
        }"#;
        std::fs::write(catalog_path(data_dir.path()), raw).unwrap();

        let loaded = load_catalog(data_dir.path()).unwrap();
        let e1 = find_entry(&loaded, "ext-legado").unwrap().card.as_ref().unwrap();
        assert_eq!(e1.category, None);
        assert_eq!(e1.tags, Some(vec!["cli".into(), "produtividade".into()]));

        let e2 = find_entry(&loaded, "ext-novo-cat").unwrap().card.as_ref().unwrap();
        assert_eq!(e2.category, None);
        assert_eq!(e2.tags, Some(vec!["desktop".into(), "Utilidades".into()]));

        save_catalog(data_dir.path(), &loaded).unwrap();
        let saved_text = std::fs::read_to_string(catalog_path(data_dir.path())).unwrap();
        assert!(!saved_text.contains("\"category\""));
        assert!(saved_text.contains("\"Utilidades\""));
    }
}
