//! Parse e validação leve da ficha `jys.json` v2 e leitura tolerante de v1 legado.
//! Contrato: `docs/jys-json.md` e `docs/jys.schema.json`.

use crate::error::{CoreError, Result};
use crate::model::{
    McpAction, OpenAction, RunAction, SkillAction, TargetOs, ToolActions, ToolCard, ToolIssue,
    ToolStatus, ToolType, UserType,
};
use crate::paths::is_valid_tool_id;
use serde_json::{Map, Value};

/// Limite do arquivo `jys.json` em bytes (256 KiB).
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;
/// Limite de notas livres em Markdown (64 KiB).
pub const MAX_NOTES_BYTES: usize = 64 * 1024;

/// Resultado do parse de uma ficha, incluindo avisos não impeditivos (ex.: `legacy_schema_v1`).
#[derive(Debug, Clone)]
pub struct ParsedCard {
    pub card: ToolCard,
    pub warnings: Vec<ToolIssue>,
}

/// Faz parse e validação leve de uma ficha `jys.json` (v2 ou legado v1 convertido em memória).
///
/// Nunca entra em pânico; erros são devolvidos como lista de `ToolIssue`.
pub fn parse_card(
    bytes: &[u8],
    source_path: Option<&str>,
) -> std::result::Result<ParsedCard, Vec<ToolIssue>> {
    let path_opt = source_path.map(str::to_string);
    let mut issues = Vec::new();

    if bytes.len() > MAX_MANIFEST_BYTES {
        issues.push(ToolIssue::error(
            "manifest_too_large",
            format!("ficha excede o limite de {} bytes", MAX_MANIFEST_BYTES),
            None,
            path_opt,
            Some("$".into()),
        ));
        return Err(issues);
    }

    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            issues.push(ToolIssue::error(
                "invalid_json",
                "ficha não está em UTF-8 válido",
                None,
                path_opt,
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
                None,
                path_opt,
                Some("$".into()),
            ));
            return Err(issues);
        }
    };

    let Some(root) = value.as_object() else {
        issues.push(ToolIssue::error(
            "schema_error",
            "a ficha deve ser um objeto JSON",
            None,
            path_opt,
            Some("$".into()),
        ));
        return Err(issues);
    };

    // Compatibilidade tolerante com schemaVersion: 1 legado.
    if root.get("schemaVersion").and_then(Value::as_u64) == Some(1) {
        return convert_legacy_v1(root, source_path);
    }

    let tool_id = root.get("id").and_then(Value::as_str).map(str::to_string);
    validate_card_value(root, tool_id.as_deref(), &path_opt, &mut issues);

    if !issues.is_empty() {
        return Err(issues);
    }

    match serde_json::from_value::<ToolCard>(value) {
        Ok(mut card) => {
            if card.schema_version.is_none() {
                card.schema_version = Some(2);
            }
            if card.category.as_deref().is_some_and(|c| !c.trim().is_empty()) {
                let merged = crate::model::merge_legacy_category_into_tags(
                    card.tags.as_deref(),
                    card.category.as_deref(),
                );
                card.tags = Some(merged);
            }
            Ok(ParsedCard {
                card,
                warnings: Vec::new(),
            })
        }
        Err(err) => {
            issues.push(ToolIssue::error(
                "schema_error",
                format!("ficha não corresponde ao esquema v2: {err}"),
                tool_id,
                path_opt,
                Some("$".into()),
            ));
            Err(issues)
        }
    }
}

/// Valida um `ToolCard` já desserializado (ex.: recebido da UI em `add_tool` / `update_tool_card`).
pub fn validate_card(card: &ToolCard, source_path: Option<&str>) -> Vec<ToolIssue> {
    let path_opt = source_path.map(str::to_string);
    let mut issues = Vec::new();
    match serde_json::to_value(card) {
        Ok(Value::Object(map)) => {
            validate_card_value(&map, Some(&card.id), &path_opt, &mut issues);
        }
        _ => {
            issues.push(ToolIssue::error(
                "schema_error",
                "ficha inválida",
                Some(card.id.clone()),
                path_opt,
                Some("$".into()),
            ));
        }
    }
    issues
}

/// Validação estrutural de um `argv` de comando (sem resolver o executável).
pub fn validate_argv(argv: &[String]) -> Result<()> {
    if argv.is_empty() || argv.len() > 64 {
        return Err(CoreError::InvalidArgs(
            "argv deve conter entre 1 e 64 tokens".into(),
        ));
    }
    for (index, token) in argv.iter().enumerate() {
        if token.is_empty() || token.chars().count() > 1024 || token.contains('\0') {
            return Err(CoreError::InvalidArgs(format!(
                "token de argv inválido na posição {index}"
            )));
        }
    }
    Ok(())
}

fn schema_error(
    issues: &mut Vec<ToolIssue>,
    tool_id: Option<&str>,
    path: &Option<String>,
    json_path: &str,
    message: impl Into<String>,
) {
    issues.push(ToolIssue::error(
        "schema_error",
        message,
        tool_id.map(str::to_string),
        path.clone(),
        Some(json_path.into()),
    ));
}

fn validate_card_value(
    root: &Map<String, Value>,
    tool_id: Option<&str>,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    // Campos desconhecidos são permitidos intencionalmente.
    if let Some(version) = root.get("schemaVersion") {
        if !version.is_u64() {
            schema_error(
                issues,
                tool_id,
                path,
                "$.schemaVersion",
                "schemaVersion deve ser um inteiro positivo",
            );
        }
    }

    // Obrigatório: id
    match root.get("id") {
        Some(Value::String(id)) => {
            if !is_valid_tool_id(id) {
                schema_error(
                    issues,
                    tool_id,
                    path,
                    "$.id",
                    "id deve usar kebab-case (a-z, 0-9, hífen) e ter 2–64 caracteres",
                );
            }
        }
        Some(_) => schema_error(issues, tool_id, path, "$.id", "id deve ser uma string"),
        None => schema_error(
            issues,
            tool_id,
            path,
            "$.id",
            "campo obrigatório ausente: id",
        ),
    }

    // Obrigatório: name
    match root.get("name") {
        Some(Value::String(name)) => {
            let trimmed = name.trim();
            let count = trimmed.chars().count();
            if count == 0 || name.chars().count() > 100 {
                schema_error(
                    issues,
                    tool_id,
                    path,
                    "$.name",
                    "name deve ter entre 1 e 100 caracteres",
                );
            }
        }
        Some(_) => schema_error(issues, tool_id, path, "$.name", "name deve ser uma string"),
        None => schema_error(
            issues,
            tool_id,
            path,
            "$.name",
            "campo obrigatório ausente: name",
        ),
    }

    // Obrigatório: type
    match root.get("type") {
        Some(Value::String(t)) => {
            if !matches!(t.as_str(), "app" | "cli" | "mcp" | "skill" | "other") {
                schema_error(
                    issues,
                    tool_id,
                    path,
                    "$.type",
                    "type deve ser app, cli, mcp, skill ou other",
                );
            }
        }
        Some(_) => schema_error(issues, tool_id, path, "$.type", "type deve ser uma string"),
        None => schema_error(
            issues,
            tool_id,
            path,
            "$.type",
            "campo obrigatório ausente: type",
        ),
    }

    // Opcionais: strings livres
    validate_opt_string(root, "description", 500, tool_id, path, issues);
    validate_opt_string(root, "version", 64, tool_id, path, issues);
    validate_opt_string(root, "category", 64, tool_id, path, issues);
    validate_opt_string(root, "link", 512, tool_id, path, issues);

    if let Some(notes) = root.get("notes") {
        match notes.as_str() {
            Some(text) if text.len() <= MAX_NOTES_BYTES => {}
            Some(_) => schema_error(
                issues,
                tool_id,
                path,
                "$.notes",
                format!("notes excede o limite de {} bytes", MAX_NOTES_BYTES),
            ),
            None => schema_error(
                issues,
                tool_id,
                path,
                "$.notes",
                "notes deve ser uma string",
            ),
        }
    }

    if let Some(status) = root.get("status") {
        match status.as_str() {
            Some("idea" | "development" | "ready" | "archived") => {}
            _ => schema_error(
                issues,
                tool_id,
                path,
                "$.status",
                "status deve ser idea, development, ready ou archived",
            ),
        }
    }

    if let Some(tags) = root.get("tags") {
        match tags.as_array() {
            Some(items) => {
                if items.len() > 32 {
                    schema_error(
                        issues,
                        tool_id,
                        path,
                        "$.tags",
                        "tags pode ter no máximo 32 itens",
                    );
                }
                for (i, item) in items.iter().enumerate() {
                    match item.as_str() {
                        Some(s) if (1..=32).contains(&s.chars().count()) => {}
                        _ => schema_error(
                            issues,
                            tool_id,
                            path,
                            &format!("$.tags[{i}]"),
                            "cada tag deve ser uma string de 1–32 caracteres",
                        ),
                    }
                }
            }
            None => schema_error(issues, tool_id, path, "$.tags", "tags deve ser um array"),
        }
    }

    if let Some(users) = root.get("users") {
        match users.as_array() {
            Some(items) => {
                let mut seen = std::collections::BTreeSet::new();
                for (i, item) in items.iter().enumerate() {
                    match item.as_str() {
                        Some(u @ ("human" | "agent")) => {
                            if !seen.insert(u) {
                                schema_error(
                                    issues,
                                    tool_id,
                                    path,
                                    &format!("$.users[{i}]"),
                                    "users não pode conter itens repetidos",
                                );
                            }
                        }
                        _ => schema_error(
                            issues,
                            tool_id,
                            path,
                            &format!("$.users[{i}]"),
                            "usuário inválido; use human ou agent",
                        ),
                    }
                }
            }
            None => schema_error(issues, tool_id, path, "$.users", "users deve ser um array"),
        }
    }

    if let Some(actions) = root.get("actions") {
        validate_actions(actions, tool_id, path, issues);
    }
}

fn validate_opt_string(
    root: &Map<String, Value>,
    key: &str,
    max_chars: usize,
    tool_id: Option<&str>,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    if let Some(val) = root.get(key) {
        match val.as_str() {
            Some(s) if s.chars().count() <= max_chars => {}
            Some(_) => schema_error(
                issues,
                tool_id,
                path,
                &format!("$.{key}"),
                format!("{key} deve ter no máximo {max_chars} caracteres"),
            ),
            None => schema_error(
                issues,
                tool_id,
                path,
                &format!("$.{key}"),
                format!("{key} deve ser uma string"),
            ),
        }
    }
}

fn validate_actions(
    value: &Value,
    tool_id: Option<&str>,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    let Some(actions) = value.as_object() else {
        schema_error(
            issues,
            tool_id,
            path,
            "$.actions",
            "actions deve ser um objeto",
        );
        return;
    };

    if let Some(open) = actions.get("open") {
        match open.as_object() {
            Some(obj) => {
                let has_path = non_empty_str(obj.get("path"));
                let has_cmd = obj.get("command").is_some();
                if has_cmd {
                    validate_argv_field(
                        obj.get("command").unwrap(),
                        "$.actions.open.command",
                        tool_id,
                        path,
                        issues,
                    );
                }
                if !has_path && !has_cmd {
                    schema_error(
                        issues,
                        tool_id,
                        path,
                        "$.actions.open",
                        "actions.open exige path ou command não vazio",
                    );
                }
                validate_opt_string_field(obj, "label", 80, "$.actions.open.label", tool_id, path, issues);
                validate_opt_string_field(obj, "cwd", 512, "$.actions.open.cwd", tool_id, path, issues);
            }
            None => schema_error(
                issues,
                tool_id,
                path,
                "$.actions.open",
                "actions.open deve ser um objeto",
            ),
        }
    }

    if let Some(run) = actions.get("run") {
        match run.as_object() {
            Some(obj) => {
                match obj.get("command") {
                    Some(cmd) => validate_argv_field(
                        cmd,
                        "$.actions.run.command",
                        tool_id,
                        path,
                        issues,
                    ),
                    None => schema_error(
                        issues,
                        tool_id,
                        path,
                        "$.actions.run.command",
                        "actions.run exige command não vazio",
                    ),
                }
                validate_opt_string_field(obj, "label", 80, "$.actions.run.label", tool_id, path, issues);
                validate_opt_string_field(obj, "cwd", 512, "$.actions.run.cwd", tool_id, path, issues);
            }
            None => schema_error(
                issues,
                tool_id,
                path,
                "$.actions.run",
                "actions.run deve ser um objeto",
            ),
        }
    }

    if let Some(install) = actions.get("install") {
        match install.as_object() {
            Some(obj) => {
                let has_instructions = non_empty_str(obj.get("instructions"));
                let has_cmd = obj.get("command").is_some();
                if has_cmd {
                    validate_argv_field(
                        obj.get("command").unwrap(),
                        "$.actions.install.command",
                        tool_id,
                        path,
                        issues,
                    );
                }
                if !has_instructions && !has_cmd {
                    schema_error(
                        issues,
                        tool_id,
                        path,
                        "$.actions.install",
                        "actions.install exige instructions ou command não vazio",
                    );
                }
                validate_opt_string_field(
                    obj,
                    "label",
                    80,
                    "$.actions.install.label",
                    tool_id,
                    path,
                    issues,
                );
                validate_opt_string_field(obj, "cwd", 512, "$.actions.install.cwd", tool_id, path, issues);
            }
            None => schema_error(
                issues,
                tool_id,
                path,
                "$.actions.install",
                "actions.install deve ser um objeto",
            ),
        }
    }

    if let Some(mcp) = actions.get("mcp") {
        match mcp.as_object() {
            Some(obj) => {
                let has_instructions = non_empty_str(obj.get("instructions"));
                let has_config = match obj.get("config") {
                    Some(Value::Object(_)) => true,
                    Some(_) => {
                        schema_error(
                            issues,
                            tool_id,
                            path,
                            "$.actions.mcp.config",
                            "actions.mcp.config deve ser um objeto JSON",
                        );
                        false
                    }
                    None => false,
                };
                if !has_config && !has_instructions {
                    schema_error(
                        issues,
                        tool_id,
                        path,
                        "$.actions.mcp",
                        "actions.mcp exige config (objeto JSON) ou instructions",
                    );
                }
                validate_opt_string_field(
                    obj,
                    "serverName",
                    80,
                    "$.actions.mcp.serverName",
                    tool_id,
                    path,
                    issues,
                );
            }
            None => schema_error(
                issues,
                tool_id,
                path,
                "$.actions.mcp",
                "actions.mcp deve ser um objeto",
            ),
        }
    }

    if let Some(skill) = actions.get("skill") {
        match skill.as_object() {
            Some(obj) => {
                validate_opt_string_field(
                    obj,
                    "entry",
                    160,
                    "$.actions.skill.entry",
                    tool_id,
                    path,
                    issues,
                );
                if let Some(instr) = obj.get("instructions") {
                    if !instr.is_string() {
                        schema_error(
                            issues,
                            tool_id,
                            path,
                            "$.actions.skill.instructions",
                            "actions.skill.instructions deve ser uma string",
                        );
                    }
                }
            }
            None => schema_error(
                issues,
                tool_id,
                path,
                "$.actions.skill",
                "actions.skill deve ser um objeto",
            ),
        }
    }
}

fn non_empty_str(val: Option<&Value>) -> bool {
    val.and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
}

fn validate_opt_string_field(
    obj: &Map<String, Value>,
    key: &str,
    max_chars: usize,
    json_path: &str,
    tool_id: Option<&str>,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    if let Some(val) = obj.get(key) {
        match val.as_str() {
            Some(s) if s.chars().count() <= max_chars => {}
            Some(_) => schema_error(
                issues,
                tool_id,
                path,
                json_path,
                format!("{key} deve ter no máximo {max_chars} caracteres"),
            ),
            None => schema_error(
                issues,
                tool_id,
                path,
                json_path,
                format!("{key} deve ser uma string"),
            ),
        }
    }
}

fn validate_argv_field(
    value: &Value,
    json_path: &str,
    tool_id: Option<&str>,
    path: &Option<String>,
    issues: &mut Vec<ToolIssue>,
) {
    let Some(items) = value.as_array() else {
        schema_error(issues, tool_id, path, json_path, "command deve ser um array");
        return;
    };
    if items.is_empty() || items.len() > 64 {
        schema_error(
            issues,
            tool_id,
            path,
            json_path,
            "command deve ter entre 1 e 64 itens",
        );
        return;
    }
    for (i, token) in items.iter().enumerate() {
        match token.as_str() {
            Some(s) if !s.is_empty() && s.chars().count() <= 1024 && !s.contains('\0') => {}
            _ => schema_error(
                issues,
                tool_id,
                path,
                &format!("{json_path}[{i}]"),
                "cada token de command deve ser uma string não vazia sem NUL (até 1024 caracteres)",
            ),
        }
    }
}

/// Converte um manifesto legado `schemaVersion: 1` em `ToolCard` v2 em memória.
fn convert_legacy_v1(
    root: &Map<String, Value>,
    source_path: Option<&str>,
) -> std::result::Result<ParsedCard, Vec<ToolIssue>> {
    let path_opt = source_path.map(str::to_string);
    let id = match root.get("id").and_then(Value::as_str) {
        Some(id) if is_valid_tool_id(id) => id.to_string(),
        _ => {
            return Err(vec![ToolIssue::error(
                "schema_error",
                "ficha v1 sem id válido",
                None,
                path_opt,
                Some("$.id".into()),
            )]);
        }
    };
    let name = match root.get("name").and_then(Value::as_str) {
        Some(name) if !name.trim().is_empty() => name.trim().to_string(),
        _ => {
            return Err(vec![ToolIssue::error(
                "schema_error",
                "ficha v1 sem name válido",
                Some(id),
                path_opt,
                Some("$.name".into()),
            )]);
        }
    };

    let interfaces = root.get("interfaces").and_then(Value::as_object);
    let tool_type = if let Some(ifaces) = interfaces {
        if ifaces.contains_key("app") {
            ToolType::App
        } else if ifaces.contains_key("cli") {
            ToolType::Cli
        } else if ifaces.contains_key("mcp") {
            ToolType::Mcp
        } else if ifaces.contains_key("skill") {
            ToolType::Skill
        } else {
            ToolType::Other
        }
    } else {
        ToolType::Other
    };

    let os_commands = select_legacy_os_commands(root.get("commands"));
    let mut actions = ToolActions::default();

    if let Some(app) = interfaces
        .and_then(|i| i.get("app"))
        .and_then(Value::as_object)
    {
        if let Some(entry) = app.get("entry").and_then(Value::as_str) {
            actions.open = Some(OpenAction {
                label: app.get("title").and_then(Value::as_str).map(str::to_string),
                path: Some(entry.to_string()),
                command: None,
                cwd: None,
            });
        }
    }

    if let Some((cmd_obj, cwd)) = &os_commands {
        if let Some(run_argv) = extract_string_vec(cmd_obj.get("run")) {
            if !run_argv.is_empty() {
                actions.run = Some(RunAction {
                    label: None,
                    command: run_argv,
                    cwd: cwd.clone(),
                });
            }
        }
    }

    if interfaces.is_some_and(|i| i.contains_key("mcp")) {
        let mcp_argv = os_commands
            .as_ref()
            .and_then(|(cmd_obj, _)| {
                extract_string_vec(cmd_obj.get("mcp"))
                    .or_else(|| extract_string_vec(cmd_obj.get("run")))
            })
            .filter(|v| !v.is_empty());

        let config = mcp_argv.map(|argv| {
            let mut obj = Map::new();
            obj.insert("command".into(), Value::String(argv[0].clone()));
            if argv.len() > 1 {
                obj.insert(
                    "args".into(),
                    Value::Array(argv[1..].iter().cloned().map(Value::String).collect()),
                );
            }
            Value::Object(obj)
        });

        actions.mcp = Some(McpAction {
            server_name: Some(id.clone()),
            instructions: None,
            config,
        });
    }

    if let Some(skill) = interfaces
        .and_then(|i| i.get("skill"))
        .and_then(Value::as_object)
    {
        actions.skill = Some(SkillAction {
            entry: skill
                .get("entry")
                .and_then(Value::as_str)
                .map(str::to_string),
            instructions: None,
        });
    }

    let has_any_action = actions.open.is_some()
        || actions.run.is_some()
        || actions.install.is_some()
        || actions.mcp.is_some()
        || actions.skill.is_some();

    let users = root
        .get("users")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| match v.as_str() {
                    Some("human") => Some(UserType::Human),
                    Some("agent") => Some(UserType::Agent),
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .filter(|v| !v.is_empty());

    let notes = root
        .get("requirements")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|v| !v.is_empty())
        .map(|reqs| format!("Requisitos: {}", reqs.join(", ")));

    let legacy_category = root
        .get("category")
        .and_then(Value::as_str)
        .map(str::to_string);
    let merged_tags = crate::model::merge_legacy_category_into_tags(None, legacy_category.as_deref());

    let card = ToolCard {
        schema_version: Some(2),
        id: id.clone(),
        name,
        tool_type,
        description: root
            .get("description")
            .and_then(Value::as_str)
            .map(str::to_string),
        version: root
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string),
        status: Some(ToolStatus::Development),
        category: legacy_category,
        tags: (!merged_tags.is_empty()).then_some(merged_tags),
        users,
        link: None,
        notes,
        actions: has_any_action.then_some(actions),
    };

    let warning = ToolIssue::warning(
        "legacy_schema_v1",
        "ficha usa schemaVersion 1 (legado); lida automaticamente em modo de compatibilidade",
        Some(id),
        path_opt,
        Some("$.schemaVersion".into()),
    );

    Ok(ParsedCard {
        card,
        warnings: vec![warning],
    })
}

fn select_legacy_os_commands(commands: Option<&Value>) -> Option<(Map<String, Value>, Option<String>)> {
    let map = commands?.as_object()?;
    let preferred = TargetOs::current().map(TargetOs::key);
    let candidate = preferred
        .and_then(|key| map.get(key))
        .or_else(|| map.get("windows"))
        .or_else(|| map.get("linux"))
        .and_then(Value::as_object)?;
    let cwd = candidate
        .get("cwd")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some((candidate.clone(), cwd))
}

fn extract_string_vec(value: Option<&Value>) -> Option<Vec<String>> {
    value?.as_array().map(|arr| {
        arr.iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aceita_ficha_v2_minima() {
        let raw = br#"{ "id": "minha-ideia", "name": "Minha Ideia", "type": "other" }"#;
        let parsed = parse_card(raw, Some("jys.json")).unwrap();
        assert_eq!(parsed.card.id, "minha-ideia");
        assert_eq!(parsed.card.name, "Minha Ideia");
        assert_eq!(parsed.card.tool_type, ToolType::Other);
        assert_eq!(parsed.card.schema_version, Some(2));
        assert!(parsed.warnings.is_empty());
    }

    #[test]
    fn aceita_ficha_v2_completa_com_campos_desconhecidos() {
        let raw = br#"{
            "schemaVersion": 2,
            "id": "meu-cli",
            "name": "Meu CLI",
            "type": "cli",
            "description": "Ferramenta completa",
            "version": "beta-2026",
            "status": "ready",
            "category": "Dev Tools",
            "tags": ["python", "cli"],
            "users": ["human", "agent"],
            "link": "https://example.com/meu-cli",
            "notes": "Notas em **markdown**.",
            "campoExtraQualquer": { "ok": true },
            "actions": {
                "open": { "label": "Abrir pasta", "path": "." },
                "run": { "label": "Rodar", "command": ["python", "main.py"], "cwd": "." },
                "install": { "instructions": "pip install -r req.txt" },
                "mcp": { "serverName": "meu-cli", "config": { "command": "python", "args": ["srv.py"] } },
                "skill": { "entry": "SKILL.md", "instructions": "Copie para o agente" }
            }
        }"#;
        let parsed = parse_card(raw, None).unwrap();
        assert_eq!(parsed.card.version.as_deref(), Some("beta-2026"));
        assert_eq!(parsed.card.category.as_deref(), Some("Dev Tools"));
        assert_eq!(parsed.card.status, Some(ToolStatus::Ready));
        assert!(parsed.card.actions.unwrap().run.is_some());
        assert!(parsed.warnings.is_empty());
    }

    #[test]
    fn rejeita_campos_obrigatorios_ausentes_e_acoes_vazias() {
        let raw = r#"{
            "id": "Inválido",
            "name": "",
            "type": "desconhecido",
            "actions": {
                "open": {},
                "run": { "command": [] },
                "install": {},
                "mcp": { "config": "nao-objeto" }
            }
        }"#
        .as_bytes();
        let issues = parse_card(raw, Some("jys.json")).unwrap_err();
        let paths: Vec<_> = issues
            .iter()
            .filter_map(|i| i.json_path.as_deref())
            .collect();
        assert!(paths.contains(&"$.id"));
        assert!(paths.contains(&"$.name"));
        assert!(paths.contains(&"$.type"));
        assert!(paths.contains(&"$.actions.open"));
        assert!(paths.contains(&"$.actions.run.command"));
        assert!(paths.contains(&"$.actions.install"));
        assert!(paths.contains(&"$.actions.mcp.config"));
    }

    #[test]
    fn converte_ficha_v1_legada_com_warning() {
        let raw = br#"{
            "schemaVersion": 1,
            "id": "legado-cli",
            "name": "Legado CLI",
            "description": "Ferramenta antiga",
            "version": "0.1.0",
            "category": "exemplos",
            "users": ["human", "agent"],
            "requirements": ["Python 3.11+"],
            "commands": {
                "windows": { "run": ["python", "main.py"], "cwd": "." },
                "linux": { "run": ["python3", "main.py"], "cwd": "." }
            },
            "permissions": [],
            "interfaces": { "cli": { "args": [] } }
        }"#;
        let parsed = parse_card(raw, Some("tools/legado-cli/jys.json")).unwrap();
        assert_eq!(parsed.card.id, "legado-cli");
        assert_eq!(parsed.card.tool_type, ToolType::Cli);
        assert_eq!(parsed.card.schema_version, Some(2));
        assert!(parsed.card.actions.as_ref().unwrap().run.is_some());
        assert!(parsed
            .warnings
            .iter()
            .any(|w| w.code == "legacy_schema_v1"));
    }

    #[test]
    fn rejeita_json_invalido_e_arquivo_grande() {
        let err = parse_card(b"{nope", None).unwrap_err();
        assert_eq!(err[0].code, "invalid_json");

        let big = vec![b' '; MAX_MANIFEST_BYTES + 1];
        let err = parse_card(&big, None).unwrap_err();
        assert_eq!(err[0].code, "manifest_too_large");
    }

    #[test]
    fn aceita_utf8_com_bom() {
        let raw = "\u{feff}{\"id\":\"com-bom\",\"name\":\"Com BOM\",\"type\":\"app\"}";
        let parsed = parse_card(raw.as_bytes(), None).unwrap();
        assert_eq!(parsed.card.id, "com-bom");
    }

    #[test]
    fn mescla_category_legado_em_tags_sem_duplicar_case_insensitive() {
        let raw = br#"{
            "schemaVersion": 2,
            "id": "legado-cat",
            "name": "Legado Cat",
            "type": "cli",
            "category": "Dev Tools",
            "tags": ["python", "cli"]
        }"#;
        let parsed = parse_card(raw, None).unwrap();
        assert_eq!(
            parsed.card.tags,
            Some(vec!["python".into(), "cli".into(), "Dev Tools".into()])
        );
        assert_eq!(parsed.card.category.as_deref(), Some("Dev Tools"));

        let tool = crate::model::Tool::from_card(
            parsed.card,
            std::path::PathBuf::from("."),
            crate::model::ToolSource::Workspace,
            true,
            Vec::new(),
        );
        assert_eq!(tool.tags, vec!["python", "cli", "Dev Tools"]);

        // Duplicata case-insensitive não é adicionada.
        let dup_raw = br#"{
            "schemaVersion": 2,
            "id": "dup-cat",
            "name": "Dup Cat",
            "type": "cli",
            "category": "Python",
            "tags": ["python", "cli"]
        }"#;
        let dup_parsed = parse_card(dup_raw, None).unwrap();
        assert_eq!(
            dup_parsed.card.tags,
            Some(vec!["python".into(), "cli".into()])
        );

        // Category apenas com espaços é ignorado.
        let ws_raw = br#"{
            "schemaVersion": 2,
            "id": "ws-cat",
            "name": "WS Cat",
            "type": "cli",
            "category": "   ",
            "tags": ["cli"]
        }"#;
        let ws_parsed = parse_card(ws_raw, None).unwrap();
        assert_eq!(ws_parsed.card.tags, Some(vec!["cli".into()]));
    }
}
