//! Parse e validação do `jys.json` (T1). Contrato: `docs/jys-json.md` e `docs/jys.schema.json`.

use crate::error::{CoreError, Result};
use crate::model::{ArgKind, ArgValue, CliInterface, Manifest, ToolIssue};
use crate::paths::is_valid_relative_path;
use crate::paths::is_valid_tool_id;
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Limite do arquivo `jys.json` em bytes.
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;

/// Parse + validação completa do manifesto.
///
/// Retorna todos os erros encontrados (nunca apenas o primeiro). Warnings de runtime
/// (arquivos ausentes, SO atual) são responsabilidade de `discovery`.
pub fn parse_manifest(
    bytes: &[u8],
    folder_name: &str,
) -> std::result::Result<Manifest, Vec<ToolIssue>> {
    let tool_id = folder_name.to_string();
    let path = Some(format!("tools/{folder_name}/jys.json"));
    let mut issues: Vec<ToolIssue> = Vec::new();

    if bytes.len() > MAX_MANIFEST_BYTES {
        issues.push(ToolIssue::error(
            "manifest_too_large",
            format!("manifesto excede o limite de {} bytes", MAX_MANIFEST_BYTES),
            Some(tool_id),
            path,
            Some("$".into()),
        ));
        return Err(issues);
    }

    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            issues.push(ToolIssue::error(
                "invalid_json",
                "manifesto não está em UTF-8 válido",
                Some(tool_id),
                path,
                Some("$".into()),
            ));
            return Err(issues);
        }
    };
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(err) => {
            issues.push(ToolIssue::error(
                "invalid_json",
                format!("JSON inválido: {err}"),
                Some(tool_id),
                path,
                Some("$".into()),
            ));
            return Err(issues);
        }
    };

    validate_manifest_value(&value, folder_name, &path, &mut issues);

    match serde_json::from_value::<Manifest>(value) {
        Ok(manifest) => {
            if issues.is_empty() {
                Ok(manifest)
            } else {
                Err(issues)
            }
        }
        Err(err) => {
            if !issues.iter().any(|issue| issue.code == "schema_error") {
                issues.push(ToolIssue::error(
                    "schema_error",
                    format!("manifesto não corresponde ao schema v1: {err}"),
                    Some(tool_id),
                    path,
                    Some("$".into()),
                ));
            }
            Err(issues)
        }
    }
}

/// JSON canônico usado para o fingerprint (serialização determinística do manifesto validado).
pub fn canonical_manifest_json(manifest: &Manifest) -> Result<String> {
    let mut value = serde_json::to_value(manifest).map_err(|err| CoreError::Json(err))?;
    sort_json_keys(&mut value);
    serde_json::to_string(&value).map_err(CoreError::from)
}

/// SHA-256 em hex minúsculo do JSON canônico do manifesto.
pub fn fingerprint_manifest(manifest: &Manifest) -> Result<String> {
    let canonical = canonical_manifest_json(manifest)?;
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    Ok(hex::encode(hasher.finalize()))
}

/// Monta os argumentos adicionais da interface CLI a partir dos valores do formulário.
///
/// Regras em `docs/jys-json.md` (flags, posicionais, defaults, obrigatórios, booleanos).
pub fn build_cli_args(
    cli: &CliInterface,
    values: &BTreeMap<String, ArgValue>,
) -> Result<Vec<String>> {
    let mut args = Vec::new();
    for spec in &cli.args {
        let provided = values.get(&spec.name);
        let value = provided.or(spec.default.as_ref());

        match spec.kind {
            ArgKind::String => {
                let text = match value {
                    Some(ArgValue::String(text)) => text.clone(),
                    Some(ArgValue::Bool(_)) => {
                        return Err(CoreError::InvalidArgs(format!(
                            "argumento {:?} espera uma string",
                            spec.name
                        )));
                    }
                    None => String::new(),
                };
                if spec.required && text.is_empty() {
                    return Err(CoreError::InvalidArgs(format!(
                        "argumento obrigatório ausente ou vazio: {}",
                        spec.name
                    )));
                }
                if text.is_empty() {
                    continue;
                }
                if text.contains('\0') {
                    return Err(CoreError::InvalidArgs(format!(
                        "argumento contém NUL: {}",
                        spec.name
                    )));
                }
                if let Some(flag) = &spec.flag {
                    args.push(flag.clone());
                    args.push(text);
                } else {
                    args.push(text);
                }
            }
            ArgKind::Boolean => {
                if spec.flag.is_none() {
                    return Err(CoreError::InvalidArgs(format!(
                        "argumento booleano posicional inválido: {}",
                        spec.name
                    )));
                }
                let enabled = match value {
                    Some(ArgValue::Bool(enabled)) => *enabled,
                    Some(ArgValue::String(_)) => {
                        return Err(CoreError::InvalidArgs(format!(
                            "argumento {:?} espera um booleano",
                            spec.name
                        )));
                    }
                    None => false,
                };
                if enabled {
                    args.push(spec.flag.clone().expect("flag checked"));
                }
            }
        }
    }
    validate_cli_tokens(&args)?;
    Ok(args)
}

/// Validação estrutural/comportamental de um `argv` de comando (sem resolver o executável).
pub fn validate_argv(argv: &[String]) -> std::result::Result<(), CoreError> {
    if argv.is_empty() || argv.len() > 64 {
        return Err(CoreError::InvalidArgs(
            "argv deve conter entre 1 e 64 tokens".into(),
        ));
    }
    for (index, token) in argv.iter().enumerate() {
        if token.is_empty() || token.chars().count() > 1024 {
            return Err(CoreError::InvalidArgs(format!(
                "token de argv inválido na posição {index}"
            )));
        }
        if index == 0 && (token.is_empty() || token.contains('\0')) {
            return Err(CoreError::InvalidArgs(
                "argv[0] não pode ser vazio nem conter NUL".into(),
            ));
        }
        if token.contains('\0') {
            return Err(CoreError::InvalidArgs(format!(
                "token de argv contém NUL na posição {index}"
            )));
        }
    }
    Ok(())
}

fn sort_json_keys(value: &mut Value) {
    match value {
        Value::Object(map) => {
            let old = std::mem::take(map);
            let mut entries: Vec<_> = old.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut sorted = serde_json::Map::new();
            for (key, mut child) in entries {
                sort_json_keys(&mut child);
                sorted.insert(key, child);
            }
            *map = sorted;
        }
        Value::Array(items) => {
            for item in items {
                sort_json_keys(item);
            }
        }
        _ => {}
    }
}

fn validate_cli_tokens(tokens: &[String]) -> Result<()> {
    for (index, token) in tokens.iter().enumerate() {
        if token.is_empty() || token.chars().count() > 1024 || token.contains('\0') {
            return Err(CoreError::InvalidArgs(format!(
                "valor CLI inválido na posição {index}"
            )));
        }
    }
    Ok(())
}

fn schema_issue(
    issues: &mut Vec<ToolIssue>,
    tool_id: &str,
    path: &Option<String>,
    json_path: &str,
    message: &str,
) {
    issues.push(ToolIssue::error(
        "schema_error",
        message,
        Some(tool_id.into()),
        path.clone(),
        Some(json_path.into()),
    ));
}

fn validate_manifest_value(
    root: &Value,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    let Some(root) = root.as_object() else {
        schema_issue(
            issues,
            folder_name,
            path,
            "$",
            "o manifesto deve ser um objeto",
        );
        return;
    };

    let allowed = [
        "schemaVersion",
        "id",
        "name",
        "description",
        "version",
        "category",
        "users",
        "requirements",
        "commands",
        "permissions",
        "interfaces",
    ];
    for key in root.keys() {
        if !allowed.contains(&key.as_str()) {
            issues.push(ToolIssue::error(
                "schema_error",
                format!("campo desconhecido: {key}"),
                Some(folder_name.into()),
                path.clone(),
                Some(format!("$.{key}")),
            ));
        }
    }

    for key in allowed {
        if !root.contains_key(key) {
            schema_issue(
                issues,
                folder_name,
                path,
                &format!("$.{key}"),
                &format!("campo obrigatório ausente: {key}"),
            );
        }
    }

    if let Some(value) = root.get("schemaVersion") {
        match value.as_u64() {
            Some(1) => {}
            Some(_) => issues.push(ToolIssue::error(
                "unsupported_schema_version",
                "schemaVersion deve ser 1",
                Some(folder_name.into()),
                path.clone(),
                Some("$.schemaVersion".into()),
            )),
            None => schema_issue(
                issues,
                folder_name,
                path,
                "$.schemaVersion",
                "schemaVersion deve ser um inteiro",
            ),
        }
    }

    if let Some(Value::String(id)) = root.get("id") {
        if !is_valid_tool_id(id) {
            schema_issue(
                issues,
                folder_name,
                path,
                "$.id",
                "id deve usar kebab-case e ter 2–48 caracteres",
            );
        }
        if id != folder_name {
            issues.push(ToolIssue::error(
                "id_mismatch",
                format!("id {id:?} difere da pasta {folder_name:?}"),
                Some(folder_name.into()),
                path.clone(),
                Some("$.id".into()),
            ));
        }
    } else if root.contains_key("id") {
        schema_issue(issues, folder_name, path, "$.id", "id deve ser uma string");
    }

    validate_bounded_string(root, "name", 1, 80, folder_name, path, issues);
    validate_bounded_string(root, "description", 1, 280, folder_name, path, issues);
    validate_bounded_string(root, "category", 2, 48, folder_name, path, issues);
    if let Some(Value::String(category)) = root.get("category") {
        if !is_valid_tool_id(category) {
            schema_issue(
                issues,
                folder_name,
                path,
                "$.category",
                "category deve usar kebab-case e ter 2–48 caracteres",
            );
        }
    }

    if let Some(Value::String(version)) = root.get("version") {
        let semver = Regex::new(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$")
            .expect("regex estático válido");
        if !semver.is_match(version) {
            schema_issue(
                issues,
                folder_name,
                path,
                "$.version",
                "version deve usar SemVer 2.0.0",
            );
        }
    } else if root.contains_key("version") {
        schema_issue(
            issues,
            folder_name,
            path,
            "$.version",
            "version deve ser uma string",
        );
    }

    validate_users(root, folder_name, path, issues);
    validate_requirements(root, folder_name, path, issues);
    validate_permissions(root, folder_name, path, issues);
    validate_commands(root, folder_name, path, issues);
    validate_interfaces(root, folder_name, path, issues);
}

fn validate_bounded_string(
    root: &serde_json::Map<String, Value>,
    key: &str,
    min: usize,
    max: usize,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    match root.get(key) {
        Some(Value::String(value))
            if value.chars().count() >= min && value.chars().count() <= max => {}
        Some(Value::String(_)) => schema_issue(
            issues,
            folder_name,
            path,
            &format!("$.{key}"),
            &format!("{key} deve ter entre {min} e {max} caracteres"),
        ),
        Some(_) => schema_issue(
            issues,
            folder_name,
            path,
            &format!("$.{key}"),
            &format!("{key} deve ser uma string"),
        ),
        None => {}
    }
}

fn validate_users(
    root: &serde_json::Map<String, Value>,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    match root.get("users") {
        Some(Value::Array(users)) => {
            if !(1..=2).contains(&users.len()) {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    "$.users",
                    "users deve ter 1 ou 2 itens",
                );
            }
            let mut seen = std::collections::BTreeSet::new();
            for (index, user) in users.iter().enumerate() {
                let json_path = format!("$.users[{index}]");
                match user.as_str() {
                    Some("human") | Some("agent") => {
                        if !seen.insert(user.as_str().unwrap_or_default().to_string()) {
                            schema_issue(
                                issues,
                                folder_name,
                                path,
                                &json_path,
                                "users não pode conter itens repetidos",
                            );
                        }
                    }
                    Some(_) => schema_issue(
                        issues,
                        folder_name,
                        path,
                        &json_path,
                        "usuário inválido; use human ou agent",
                    ),
                    None => schema_issue(
                        issues,
                        folder_name,
                        path,
                        &json_path,
                        "usuário deve ser uma string",
                    ),
                }
            }
        }
        Some(_) => schema_issue(
            issues,
            folder_name,
            path,
            "$.users",
            "users deve ser um array",
        ),
        None => {}
    }
}

fn validate_requirements(
    root: &serde_json::Map<String, Value>,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    match root.get("requirements") {
        Some(Value::Array(values)) => {
            if values.len() > 20 {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    "$.requirements",
                    "requirements pode ter até 20 itens",
                );
            }
            let mut seen = std::collections::BTreeSet::new();
            for (index, value) in values.iter().enumerate() {
                let json_path = format!("$.requirements[{index}]");
                match value.as_str() {
                    Some(text) if (1..=120).contains(&text.chars().count()) => {
                        if !seen.insert(text) {
                            schema_issue(
                                issues,
                                folder_name,
                                path,
                                &json_path,
                                "requirements não pode conter itens repetidos",
                            );
                        }
                    }
                    Some(_) => schema_issue(
                        issues,
                        folder_name,
                        path,
                        &json_path,
                        "requirement deve ter 1–120 caracteres",
                    ),
                    None => schema_issue(
                        issues,
                        folder_name,
                        path,
                        &json_path,
                        "requirement deve ser uma string",
                    ),
                }
            }
        }
        Some(_) => schema_issue(
            issues,
            folder_name,
            path,
            "$.requirements",
            "requirements deve ser um array",
        ),
        None => {}
    }
}

fn validate_permissions(
    root: &serde_json::Map<String, Value>,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    match root.get("permissions") {
        Some(Value::Array(values)) => {
            if values.len() > 12 {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    "$.permissions",
                    "permissions pode ter até 12 itens",
                );
            }
            let allowed = [
                "filesystem:read",
                "filesystem:write",
                "network",
                "process:spawn",
                "environment:read",
                "clipboard",
            ];
            let mut seen = std::collections::BTreeSet::new();
            for (index, value) in values.iter().enumerate() {
                let json_path = format!("$.permissions[{index}]");
                match value.as_str() {
                    Some(permission) if allowed.contains(&permission) => {
                        if !seen.insert(permission) {
                            schema_issue(
                                issues,
                                folder_name,
                                path,
                                &json_path,
                                "permissions não pode conter itens repetidos",
                            );
                        }
                    }
                    Some(_) => {
                        schema_issue(issues, folder_name, path, &json_path, "permissão inválida")
                    }
                    None => schema_issue(
                        issues,
                        folder_name,
                        path,
                        &json_path,
                        "permissão deve ser uma string",
                    ),
                }
            }
        }
        Some(_) => schema_issue(
            issues,
            folder_name,
            path,
            "$.permissions",
            "permissions deve ser um array",
        ),
        None => {}
    }
}

fn validate_argv_value(
    value: &Value,
    json_path: &str,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) -> bool {
    let Some(argv) = value.as_array() else {
        schema_issue(
            issues,
            folder_name,
            path,
            json_path,
            "argv deve ser um array",
        );
        return false;
    };
    if argv.is_empty() || argv.len() > 64 {
        schema_issue(
            issues,
            folder_name,
            path,
            json_path,
            "argv deve ter entre 1 e 64 itens",
        );
        return false;
    }
    let mut valid = true;
    for (index, token) in argv.iter().enumerate() {
        match token.as_str() {
            Some(text)
                if !text.is_empty() && text.chars().count() <= 1024 && !text.contains('\0') => {}
            Some(_) => {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    &format!("{json_path}[{index}]"),
                    "token deve ter 1–1024 caracteres e não conter NUL",
                );
                valid = false;
            }
            None => {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    &format!("{json_path}[{index}]"),
                    "token argv deve ser uma string",
                );
                valid = false;
            }
        }
    }
    valid
}

fn validate_commands(
    root: &serde_json::Map<String, Value>,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    let Some(commands) = root.get("commands") else {
        return;
    };
    let Some(commands) = commands.as_object() else {
        schema_issue(
            issues,
            folder_name,
            path,
            "$.commands",
            "commands deve ser um objeto",
        );
        return;
    };
    for key in commands.keys() {
        if key != "windows" && key != "linux" {
            issues.push(ToolIssue::error(
                "schema_error",
                format!("campo desconhecido em commands: {key}"),
                Some(folder_name.into()),
                path.clone(),
                Some(format!("$.commands.{key}")),
            ));
        }
    }

    for os in ["windows", "linux"] {
        if let Some(value) = commands.get(os) {
            let Some(os_commands) = value.as_object() else {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    &format!("$.commands.{os}"),
                    "comandos do SO devem ser um objeto",
                );
                continue;
            };
            for key in os_commands.keys() {
                if !["run", "mcp", "cwd"].contains(&key.as_str()) {
                    issues.push(ToolIssue::error(
                        "schema_error",
                        format!("campo desconhecido em commands.{os}: {key}"),
                        Some(folder_name.into()),
                        path.clone(),
                        Some(format!("$.commands.{os}.{key}")),
                    ));
                }
            }
            if os_commands.get("run").is_none() && os_commands.get("mcp").is_none() {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    &format!("$.commands.{os}"),
                    "comandos do SO exigem run ou mcp",
                );
            }
            if let Some(run) = os_commands.get("run") {
                validate_argv_value(
                    run,
                    &format!("$.commands.{os}.run"),
                    folder_name,
                    path,
                    issues,
                );
            }
            if let Some(mcp) = os_commands.get("mcp") {
                validate_argv_value(
                    mcp,
                    &format!("$.commands.{os}.mcp"),
                    folder_name,
                    path,
                    issues,
                );
            }
            if let Some(cwd) = os_commands.get("cwd") {
                match cwd.as_str() {
                    Some(cwd) if is_valid_relative_path(cwd, true) => {}
                    Some(_) | None => issues.push(ToolIssue::error(
                        "invalid_path",
                        "cwd deve ser um caminho relativo válido dentro da pasta",
                        Some(folder_name.into()),
                        path.clone(),
                        Some(format!("$.commands.{os}.cwd")),
                    )),
                }
            }
        }
    }
}

fn validate_interfaces(
    root: &serde_json::Map<String, Value>,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    let Some(interfaces) = root.get("interfaces") else {
        return;
    };
    let Some(interfaces) = interfaces.as_object() else {
        schema_issue(
            issues,
            folder_name,
            path,
            "$.interfaces",
            "interfaces deve ser um objeto",
        );
        return;
    };
    if interfaces.is_empty() {
        schema_issue(
            issues,
            folder_name,
            path,
            "$.interfaces",
            "interfaces deve conter pelo menos uma chave",
        );
    }
    for key in interfaces.keys() {
        if !["app", "cli", "mcp", "skill"].contains(&key.as_str()) {
            issues.push(ToolIssue::error(
                "schema_error",
                format!("campo desconhecido em interfaces: {key}"),
                Some(folder_name.into()),
                path.clone(),
                Some(format!("$.interfaces.{key}")),
            ));
        }
    }

    let mut cli_run = false;
    let mut mcp_effective = false;
    if let Some(commands) = root.get("commands").and_then(Value::as_object) {
        for os in ["windows", "linux"] {
            if let Some(os_commands) = commands.get(os).and_then(Value::as_object) {
                if os_commands
                    .get("run")
                    .and_then(Value::as_array)
                    .is_some_and(|v| !v.is_empty())
                {
                    cli_run = true;
                }
                let mcp = os_commands
                    .get("mcp")
                    .and_then(Value::as_array)
                    .is_some_and(|v| !v.is_empty());
                let run = os_commands
                    .get("run")
                    .and_then(Value::as_array)
                    .is_some_and(|v| !v.is_empty());
                if mcp || run {
                    mcp_effective = true;
                }
            }
        }
    }

    if interfaces.contains_key("cli") && !cli_run {
        issues.push(ToolIssue::error(
            "missing_command",
            "interface cli exige run em windows ou linux",
            Some(folder_name.into()),
            path.clone(),
            Some("$.interfaces.cli".into()),
        ));
    }
    if interfaces.contains_key("mcp") && !mcp_effective {
        issues.push(ToolIssue::error(
            "missing_command",
            "interface mcp exige mcp ou run em windows ou linux",
            Some(folder_name.into()),
            path.clone(),
            Some("$.interfaces.mcp".into()),
        ));
    }

    if let Some(app) = interfaces.get("app") {
        if let Some(app) = app.as_object() {
            for key in app.keys() {
                if !["entry", "title"].contains(&key.as_str()) {
                    issues.push(ToolIssue::error(
                        "schema_error",
                        format!("campo desconhecido em app: {key}"),
                        Some(folder_name.into()),
                        path.clone(),
                        Some(format!("$.interfaces.app.{key}")),
                    ));
                }
            }
            match app.get("entry") {
                Some(Value::String(entry)) if is_valid_relative_path(entry, false) => {}
                Some(_) | None => issues.push(ToolIssue::error(
                    "invalid_path",
                    "app.entry deve ser um caminho relativo válido",
                    Some(folder_name.into()),
                    path.clone(),
                    Some("$.interfaces.app.entry".into()),
                )),
            }
            if let Some(title) = app.get("title") {
                match title.as_str() {
                    Some(title) if (1..=60).contains(&title.chars().count()) => {}
                    Some(_) => schema_issue(
                        issues,
                        folder_name,
                        path,
                        "$.interfaces.app.title",
                        "title deve ter 1–60 caracteres",
                    ),
                    None => schema_issue(
                        issues,
                        folder_name,
                        path,
                        "$.interfaces.app.title",
                        "title deve ser uma string",
                    ),
                }
            }
        } else {
            schema_issue(
                issues,
                folder_name,
                path,
                "$.interfaces.app",
                "app deve ser um objeto",
            );
        }
    }

    if let Some(skill) = interfaces.get("skill") {
        if let Some(skill) = skill.as_object() {
            for key in skill.keys() {
                if key != "entry" {
                    issues.push(ToolIssue::error(
                        "schema_error",
                        format!("campo desconhecido em skill: {key}"),
                        Some(folder_name.into()),
                        path.clone(),
                        Some(format!("$.interfaces.skill.{key}")),
                    ));
                }
            }
            match skill.get("entry") {
                Some(Value::String(entry)) if is_valid_relative_path(entry, false) => {}
                Some(_) | None => issues.push(ToolIssue::error(
                    "invalid_path",
                    "skill.entry deve ser um caminho relativo válido",
                    Some(folder_name.into()),
                    path.clone(),
                    Some("$.interfaces.skill.entry".into()),
                )),
            }
        } else {
            schema_issue(
                issues,
                folder_name,
                path,
                "$.interfaces.skill",
                "skill deve ser um objeto",
            );
        }
    }

    if let Some(cli) = interfaces.get("cli") {
        validate_cli_interface(cli, folder_name, path, issues);
    }
    if let Some(mcp) = interfaces.get("mcp") {
        match mcp.as_object() {
            Some(mcp) => {
                for key in mcp.keys() {
                    if key != "transport" {
                        issues.push(ToolIssue::error(
                            "schema_error",
                            format!("campo desconhecido em mcp: {key}"),
                            Some(folder_name.into()),
                            path.clone(),
                            Some(format!("$.interfaces.mcp.{key}")),
                        ));
                    }
                }
                if mcp.get("transport").and_then(Value::as_str) != Some("stdio") {
                    schema_issue(
                        issues,
                        folder_name,
                        path,
                        "$.interfaces.mcp.transport",
                        "transport deve ser stdio",
                    );
                }
            }
            None => schema_issue(
                issues,
                folder_name,
                path,
                "$.interfaces.mcp",
                "mcp deve ser um objeto",
            ),
        }
    }
}

fn validate_cli_interface(
    cli: &Value,
    folder_name: &str,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    let Some(cli) = cli.as_object() else {
        schema_issue(
            issues,
            folder_name,
            path,
            "$.interfaces.cli",
            "cli deve ser um objeto",
        );
        return;
    };
    for key in cli.keys() {
        if key != "args" {
            issues.push(ToolIssue::error(
                "schema_error",
                format!("campo desconhecido em cli: {key}"),
                Some(folder_name.into()),
                path.clone(),
                Some(format!("$.interfaces.cli.{key}")),
            ));
        }
    }
    let Some(args) = cli.get("args").and_then(Value::as_array) else {
        schema_issue(
            issues,
            folder_name,
            path,
            "$.interfaces.cli.args",
            "args deve ser um array",
        );
        return;
    };
    if args.len() > 20 {
        schema_issue(
            issues,
            folder_name,
            path,
            "$.interfaces.cli.args",
            "args pode ter até 20 itens",
        );
    }

    let mut names = std::collections::BTreeSet::new();
    let mut flags = std::collections::BTreeSet::new();
    for (index, arg) in args.iter().enumerate() {
        let base = format!("$.interfaces.cli.args[{index}]");
        let Some(arg) = arg.as_object() else {
            schema_issue(
                issues,
                folder_name,
                path,
                &base,
                "argumento deve ser um objeto",
            );
            continue;
        };
        for key in arg.keys() {
            if !["name", "flag", "kind", "required", "default", "description"]
                .contains(&key.as_str())
            {
                issues.push(ToolIssue::error(
                    "schema_error",
                    format!("campo desconhecido em argumento CLI: {key}"),
                    Some(folder_name.into()),
                    path.clone(),
                    Some(format!("{base}.{key}")),
                ));
            }
        }

        let name = arg.get("name").and_then(Value::as_str);
        match name {
            Some(name)
                if (1..=32).contains(&name.chars().count())
                    && Regex::new(r"^[A-Za-z_][A-Za-z0-9_-]*$")
                        .expect("regex estático válido")
                        .is_match(name) =>
            {
                if !names.insert(name) {
                    issues.push(ToolIssue::error(
                        "invalid_cli_arg",
                        "nome de argumento CLI duplicado",
                        Some(folder_name.into()),
                        path.clone(),
                        Some(format!("{base}.name")),
                    ));
                }
            }
            Some(_) => schema_issue(
                issues,
                folder_name,
                path,
                &format!("{base}.name"),
                "name inválido",
            ),
            None => schema_issue(
                issues,
                folder_name,
                path,
                &format!("{base}.name"),
                "name é obrigatório",
            ),
        }

        let kind = arg.get("kind").and_then(Value::as_str).unwrap_or("string");
        if !["string", "boolean"].contains(&kind) {
            schema_issue(
                issues,
                folder_name,
                path,
                &format!("{base}.kind"),
                "kind deve ser string ou boolean",
            );
        }
        let flag = arg.get("flag").and_then(Value::as_str);
        if let Some(flag) = flag {
            if !Regex::new(r"^--?[A-Za-z][A-Za-z0-9-]*$")
                .expect("regex estático válido")
                .is_match(flag)
            {
                schema_issue(
                    issues,
                    folder_name,
                    path,
                    &format!("{base}.flag"),
                    "flag inválida",
                );
            } else if !flags.insert(flag) {
                issues.push(ToolIssue::error(
                    "invalid_cli_arg",
                    "flag de argumento CLI duplicada",
                    Some(folder_name.into()),
                    path.clone(),
                    Some(format!("{base}.flag")),
                ));
            }
        }

        let required = arg
            .get("required")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if arg.contains_key("required") && arg.get("required").and_then(Value::as_bool).is_none() {
            schema_issue(
                issues,
                folder_name,
                path,
                &format!("{base}.required"),
                "required deve ser booleano",
            );
        }
        let default = arg.get("default");
        if required && default.is_some() {
            issues.push(ToolIssue::error(
                "invalid_cli_arg",
                "required=true não pode ser usado com default",
                Some(folder_name.into()),
                path.clone(),
                Some(format!("{base}.default")),
            ));
        }
        if let Some(default) = default {
            match kind {
                "string" if !default.is_string() => issues.push(ToolIssue::error(
                    "invalid_cli_arg",
                    "default incompatível com kind=string",
                    Some(folder_name.into()),
                    path.clone(),
                    Some(format!("{base}.default")),
                )),
                "boolean" if !default.is_boolean() => issues.push(ToolIssue::error(
                    "invalid_cli_arg",
                    "default incompatível com kind=boolean",
                    Some(folder_name.into()),
                    path.clone(),
                    Some(format!("{base}.default")),
                )),
                _ => {}
            }
        }
        if flag.is_none() && kind == "boolean" {
            issues.push(ToolIssue::error(
                "invalid_cli_arg",
                "argumento booleano posicional é inválido",
                Some(folder_name.into()),
                path.clone(),
                Some(format!("{base}.kind")),
            ));
        }
        if let Some(description) = arg.get("description") {
            match description.as_str() {
                Some(text) if (1..=160).contains(&text.chars().count()) => {}
                Some(_) => schema_issue(
                    issues,
                    folder_name,
                    path,
                    &format!("{base}.description"),
                    "description deve ter 1–160 caracteres",
                ),
                None => schema_issue(
                    issues,
                    folder_name,
                    path,
                    &format!("{base}.description"),
                    "description deve ser uma string",
                ),
            }
        }
    }
}
