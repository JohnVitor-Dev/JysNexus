#![allow(dead_code)]

use jysnexus_core::discovery::scan_tools;
use jysnexus_core::model::{IssueSeverity, Tool};
use jysnexus_core::state::Store;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Fixture {
    pub _tmp: tempfile::TempDir,
    pub workspace: PathBuf,
    pub tools_dir: PathBuf,
    pub store: Store,
}

impl Fixture {
    pub fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let workspace = tmp.path().join("ws");
        let tools_dir = workspace.join("tools");
        fs::create_dir_all(&tools_dir).unwrap();
        let data_dir = tmp.path().join("data");
        fs::create_dir_all(&data_dir).unwrap();
        let store = Store::open(&data_dir.join("jysnexus.db")).unwrap();
        let workspace = dunce::canonicalize(&workspace).unwrap();
        let tools_dir = dunce::canonicalize(&tools_dir).unwrap();
        Self {
            _tmp: tmp,
            workspace,
            tools_dir,
            store,
        }
    }

    pub fn tool_dir(&self, id: &str) -> PathBuf {
        self.tools_dir.join(id)
    }

    pub fn write_tool(&self, id: &str, manifest: &Value, files: &[(&str, &str)]) -> Tool {
        let dir = self.tool_dir(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("jys.json"),
            serde_json::to_vec_pretty(manifest).unwrap(),
        )
        .unwrap();
        for (relative, content) in files {
            let path = dir.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, content.as_bytes()).unwrap();
        }
        self.tool(id)
    }

    pub fn tool(&self, id: &str) -> Tool {
        let snapshot = scan_tools(&self.tools_dir);
        for issue in &snapshot.issues {
            if issue.tool_id.as_deref() == Some(id) && issue.severity == IssueSeverity::Error {
                panic!(
                    "manifesto de teste inválido ({}): {}",
                    issue.code, issue.message
                );
            }
        }
        snapshot
            .tools
            .into_iter()
            .find(|tool| tool.id == id)
            .unwrap_or_else(|| panic!("ferramenta {id} não encontrada na varredura"))
    }

    pub fn rescan(&self, id: &str) -> Tool {
        self.tool(id)
    }
}

pub fn base_manifest(id: &str) -> Value {
    json!({
        "schemaVersion": 1,
        "id": id,
        "name": "Ferramenta de teste",
        "description": "Ferramenta usada nos testes de integração.",
        "version": "0.1.0",
        "category": "testes",
        "users": ["agent"],
        "requirements": [],
        "commands": {},
        "permissions": [],
        "interfaces": {}
    })
}

pub fn os_key() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
}

pub fn other_os_key() -> &'static str {
    if cfg!(windows) {
        "linux"
    } else {
        "windows"
    }
}

pub fn commands_for_os(os: &str, commands: Value) -> Value {
    let mut map = Map::new();
    map.insert(os.to_string(), commands);
    Value::Object(map)
}

pub fn mcp_manifest(id: &str, argv: &[&str]) -> Value {
    let mut manifest = base_manifest(id);
    manifest["commands"] = commands_for_os(os_key(), json!({ "mcp": argv, "cwd": "." }));
    manifest["interfaces"] = json!({ "mcp": { "transport": "stdio" } });
    manifest
}

pub fn skill_manifest(id: &str) -> Value {
    let mut manifest = base_manifest(id);
    manifest["interfaces"] = json!({ "skill": { "entry": "SKILL.md" } });
    manifest
}

/// Cria um executável de teste relativo à pasta da ferramenta (`rel` sem sufixo no Windows).
pub fn write_program(tool: &Tool, rel: &str) {
    let dir = dunce::canonicalize(&tool.dir).unwrap();
    #[cfg(windows)]
    let path = dir.join(format!("{rel}.exe"));
    #[cfg(unix)]
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    #[cfg(windows)]
    fs::write(&path, b"MZ").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::write(&path, b"#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

pub fn write_config(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content.as_bytes()).unwrap();
}

pub fn read_text(path: &Path) -> String {
    let bytes = fs::read(path).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    text.strip_prefix('\u{feff}').unwrap_or(&text).to_string()
}

pub fn read_jsonc(path: &Path) -> Value {
    let text = read_text(path);
    let parsed = jsonc_parser::parse_to_value(&text, &Default::default())
        .unwrap_or_else(|err| panic!("JSONC inválido em {}: {err}", path.display()))
        .unwrap_or_else(|| panic!("JSONC vazio em {}", path.display()));
    json_to_serde(parsed)
}

pub fn read_json(path: &Path) -> Value {
    serde_json::from_str(&read_text(path)).unwrap()
}

fn json_to_serde(value: jsonc_parser::JsonValue<'_>) -> Value {
    use jsonc_parser::JsonValue as J;
    match value {
        J::String(text) => Value::String(text.into_owned()),
        J::Number(number) => serde_json::from_str(number).unwrap(),
        J::Boolean(flag) => Value::Bool(flag),
        J::Null => Value::Null,
        J::Array(items) => Value::Array(items.into_iter().map(json_to_serde).collect()),
        J::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, val)| (key.into_owned(), json_to_serde(val)))
                .collect(),
        ),
    }
}

pub fn assert_no_temp_leftovers(dir: &Path) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
        Err(err) => panic!("falha ao listar {}: {err}", dir.display()),
    };
    for entry in entries {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            !name.contains(".tmp-"),
            "arquivo temporário deixado em {}: {name}",
            dir.display()
        );
    }
}

fn sort_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut sorted = Map::new();
            for key in keys {
                sorted.insert(key.clone(), sort_json(&map[key]));
            }
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.iter().map(sort_json).collect()),
        other => other.clone(),
    }
}

pub fn canonical_json(value: &Value) -> String {
    serde_json::to_string(&sort_json(value)).unwrap()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn fingerprint_json(value: &Value) -> String {
    sha256_hex(canonical_json(value).as_bytes())
}

pub fn fingerprint_path(path: &Path) -> String {
    let canonical = dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    sha256_hex(canonical.to_string_lossy().as_bytes())
}

pub fn create_link(target: &Path, link: &Path) {
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    #[cfg(windows)]
    junction::create(target, link).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
}

pub fn remove_link(path: &Path) {
    #[cfg(windows)]
    {
        if junction::exists(path).unwrap_or(false) {
            junction::delete(path).unwrap();
            let _ = fs::remove_dir(path);
            return;
        }
        let meta = fs::symlink_metadata(path).unwrap();
        if meta.file_type().is_symlink() {
            let _ = fs::remove_dir(path).or_else(|_| fs::remove_file(path));
            return;
        }
        if meta.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    }
    #[cfg(unix)]
    {
        let meta = fs::symlink_metadata(path).unwrap();
        if meta.file_type().is_symlink() {
            fs::remove_file(path).unwrap();
        } else if meta.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    }
}

pub fn link_target(path: &Path) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if junction::exists(path).unwrap_or(false) {
            return junction::get_target(path).ok();
        }
    }
    let meta = fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() {
        fs::read_link(path).ok()
    } else {
        None
    }
}

pub fn assert_points_to(link: &Path, target: &Path) {
    let resolved =
        link_target(link).unwrap_or_else(|| panic!("{} não é um link/junction", link.display()));
    let resolved = if resolved.is_absolute() {
        resolved
    } else {
        link.parent().unwrap_or(Path::new(".")).join(resolved)
    };
    let resolved = dunce::canonicalize(&resolved).unwrap();
    let expected = dunce::canonicalize(target).unwrap();
    assert_eq!(
        resolved,
        expected,
        "destino inesperado de {}",
        link.display()
    );
}
