//! Resolução de paths do workspace e dos dados locais (T5).

use std::path::{Path, PathBuf};

/// Paths resolvidos usados pela casca e pelo `Core`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub workspace_dir: PathBuf,
    pub tools_dir: PathBuf,
    pub data_dir: PathBuf,
}

fn has_tools_dir(dir: &Path) -> bool {
    dir.join("tools").is_dir()
}

/// Ordem de precedência para o workspace (arquitetura §3):
/// 1. `JYSNEXUS_HOME` (não vazia, com trim);
/// 2. preferência `workspace_root` (se contiver `tools/`);
/// 3. raiz do repositório em desenvolvimento (se contiver `tools/`);
/// 4. diretório atual (se contiver `tools/`);
/// 5. `data_dir/workspace`.
pub fn resolve_workspace(
    explicit_env: Option<&str>,
    pref: Option<&Path>,
    is_debug: bool,
    repo_root: Option<&Path>,
    cwd: Option<&Path>,
    data_dir: &Path,
) -> PathBuf {
    if let Some(raw) = explicit_env {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Some(pref) = pref {
        if has_tools_dir(pref) {
            return pref.to_path_buf();
        }
    }
    if is_debug {
        if let Some(root) = repo_root {
            if has_tools_dir(root) {
                return root.to_path_buf();
            }
        }
    }
    if let Some(cwd) = cwd {
        if has_tools_dir(cwd) {
            return cwd.to_path_buf();
        }
    }
    data_dir.join("workspace")
}

/// Lê a preferência `workspace_root` do SQLite sem falhar se o banco não existir/estiver inválido.
pub fn read_workspace_pref(data_dir: &Path) -> Option<PathBuf> {
    let db = data_dir.join("jysnexus.db");
    if !db.exists() {
        return None;
    }
    let store = jysnexus_core::state::Store::open(&db).ok()?;
    let prefs = store.get_preferences().ok()?;
    prefs
        .get("workspace_root")
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Resolve `workspace_dir`/`tools_dir` a partir do ambiente atual.
pub fn resolve_app_paths(data_dir: &Path, is_debug: bool, repo_root: Option<&Path>) -> AppPaths {
    let env_value = std::env::var("JYSNEXUS_HOME").ok();
    let pref = read_workspace_pref(data_dir);
    let cwd = std::env::current_dir().ok();
    let workspace_dir = resolve_workspace(
        env_value.as_deref(),
        pref.as_deref(),
        is_debug,
        repo_root,
        cwd.as_deref(),
        data_dir,
    );
    let tools_dir = workspace_dir.join("tools");
    AppPaths {
        workspace_dir,
        tools_dir,
        data_dir: data_dir.to_path_buf(),
    }
}

fn has_official_catalog(dir: &Path) -> bool {
    dir.join("catalog.json").is_file()
}

/// Ordem de precedência para o Catálogo Oficial do autor (§2.1):
/// 1. `JYSNEXUS_OFFICIAL_TOOLS_DIR` (se não vazia, com trim);
/// 2. `<resource_dir>/official-tools` (se contiver `catalog.json`);
/// 3. `<repo_root>/tools` em debug (se contiver `catalog.json`);
/// 4. `<workspace_dir>/tools` fallback (se contiver `catalog.json`).
pub fn resolve_official_tools_dir_with(
    explicit_env: Option<&str>,
    resource_dir: Option<&Path>,
    is_debug: bool,
    repo_root: Option<&Path>,
    workspace_dir: &Path,
) -> Option<PathBuf> {
    if let Some(raw) = explicit_env {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    if let Some(res_dir) = resource_dir {
        let candidate = res_dir.join("official-tools");
        if has_official_catalog(&candidate) {
            return Some(candidate);
        }
    }
    if is_debug {
        if let Some(root) = repo_root {
            let candidate = root.join("tools");
            if has_official_catalog(&candidate) {
                return Some(candidate);
            }
        }
    }
    let fallback = workspace_dir.join("tools");
    if has_official_catalog(&fallback) {
        return Some(fallback);
    }
    None
}

/// Resolve `official_tools_dir` a partir do ambiente atual e de `resource_dir`/`workspace_dir`.
pub fn resolve_official_tools_dir(
    resource_dir: Option<&Path>,
    workspace_dir: &Path,
) -> Option<PathBuf> {
    let env_value = std::env::var("JYSNEXUS_OFFICIAL_TOOLS_DIR").ok();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
    resolve_official_tools_dir_with(
        env_value.as_deref(),
        resource_dir,
        cfg!(debug_assertions),
        repo_root,
        workspace_dir,
    )
}
