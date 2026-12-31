//! Criação de ferramentas a partir de templates embutidos (T3). Contrato: `docs/arquitetura.md` §9.

use crate::error::{CoreError, Result};
use crate::manifest::{fingerprint_manifest, parse_manifest};
use crate::model::{ScaffoldResult, ScaffoldSpec, ScaffoldTemplate, UserType};
use crate::paths;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// Cria `tools_dir/<spec.id>` a partir do template, sem sobrescrever pasta existente.
///
/// Valida o id, renderiza os arquivos, valida o manifesto gerado, cria em diretório temporário
/// dentro de `tools_dir` e renomeia ao final; em erro, remove o temporário.
pub fn scaffold_tool(tools_dir: &Path, spec: &ScaffoldSpec) -> Result<ScaffoldResult> {
    validate_spec(spec)?;

    let target = tools_dir.join(&spec.id);
    if target.exists() || target.symlink_metadata().is_ok() {
        return Err(CoreError::AlreadyExists(spec.id.clone()));
    }

    // Renderiza e valida o manifesto em memória antes de tocar no disco.
    let files = render_files(spec)?;

    fs::create_dir_all(tools_dir)?;
    let tmp_name = format!(".tmp-{}-{}", spec.id, uuid::Uuid::new_v4().simple());
    let tmp_dir = tools_dir.join(tmp_name);
    fs::create_dir(&tmp_dir)?;

    let written = (|| -> Result<()> {
        for (relative, content) in &files {
            let dest = tmp_dir.join(relative);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&dest, content.as_bytes())?;
        }
        match fs::rename(&tmp_dir, &target) {
            Ok(()) => Ok(()),
            Err(err) => {
                if target.exists() || target.symlink_metadata().is_ok() {
                    Err(CoreError::AlreadyExists(spec.id.clone()))
                } else {
                    Err(CoreError::Io(err))
                }
            }
        }
    })();

    if let Err(err) = written {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(err);
    }

    let dir = dunce::canonicalize(&target).unwrap_or(target);
    Ok(ScaffoldResult {
        tool_id: spec.id.clone(),
        dir,
        files: files.into_iter().map(|(relative, _)| relative).collect(),
    })
}

fn validate_spec(spec: &ScaffoldSpec) -> Result<()> {
    if !paths::is_valid_tool_id(&spec.id) {
        return Err(CoreError::InvalidArgs(format!(
            "id inválido {:?}: use kebab-case com 2–48 caracteres",
            spec.id
        )));
    }

    validate_text_field("name", &spec.name, 80)?;
    validate_text_field("description", &spec.description, 280)?;

    if !paths::is_valid_tool_id(&spec.category) {
        return Err(CoreError::InvalidArgs(format!(
            "category inválida {:?}: use kebab-case com 2–48 caracteres",
            spec.category
        )));
    }

    if spec.users.is_empty() || spec.users.len() > 2 {
        return Err(CoreError::InvalidArgs(
            "users deve conter 1 ou 2 itens".into(),
        ));
    }
    for (index, user) in spec.users.iter().enumerate() {
        if spec.users[..index].contains(user) {
            return Err(CoreError::InvalidArgs(
                "users não pode conter itens repetidos".into(),
            ));
        }
    }

    // Coerência entre o template e os usuários declarados.
    match spec.template {
        ScaffoldTemplate::McpPython | ScaffoldTemplate::Skill => {
            if !spec.users.contains(&UserType::Agent) {
                return Err(CoreError::InvalidArgs(format!(
                    "o template {} exige o usuário \"agent\"",
                    spec.template.id()
                )));
            }
        }
        ScaffoldTemplate::AppHtml => {
            if !spec.users.contains(&UserType::Human) {
                return Err(CoreError::InvalidArgs(
                    "o template app-html exige o usuário \"human\"".into(),
                ));
            }
        }
        ScaffoldTemplate::CliPython => {}
    }

    Ok(())
}

fn validate_text_field(field: &str, value: &str, max_chars: usize) -> Result<()> {
    let count = value.chars().count();
    if value.trim().is_empty() {
        return Err(CoreError::InvalidArgs(format!(
            "{field} não pode ser vazio"
        )));
    }
    if count > max_chars {
        return Err(CoreError::InvalidArgs(format!(
            "{field} deve ter no máximo {max_chars} caracteres"
        )));
    }
    if value.chars().any(|c| c.is_control()) {
        return Err(CoreError::InvalidArgs(format!(
            "{field} não pode conter caracteres de controle"
        )));
    }
    Ok(())
}

fn render_files(spec: &ScaffoldSpec) -> Result<Vec<(String, String)>> {
    let manifest = build_manifest(spec)?;
    let manifest_text = format!("{}\n", serde_json::to_string_pretty(&manifest)?);

    let id_json = quoted(&spec.id)?;
    let description_json = quoted(&spec.description)?;
    let replacements: Vec<(&str, String)> = vec![
        ("{{ID}}", spec.id.clone()),
        ("{{NAME}}", spec.name.clone()),
        ("{{DESCRIPTION}}", spec.description.clone()),
        ("{{CATEGORY}}", spec.category.clone()),
        ("{{ID_PY}}", id_json),
        ("{{DESCRIPTION_PY}}", description_json.clone()),
        ("{{DESCRIPTION_YAML}}", description_json),
        ("{{NAME_HTML}}", html_escape(&spec.name)),
        ("{{DESCRIPTION_HTML}}", html_escape(&spec.description)),
    ];

    let render = |template: &str| -> String { render_template(template, &replacements) };

    let files = match spec.template {
        ScaffoldTemplate::CliPython => vec![
            ("jys.json".to_string(), manifest_text),
            (
                "README.md".to_string(),
                render(include_str!("templates/cli-python/README.md.tmpl")),
            ),
            (
                "main.py".to_string(),
                render(include_str!("templates/cli-python/main.py.tmpl")),
            ),
        ],
        ScaffoldTemplate::McpPython => vec![
            ("jys.json".to_string(), manifest_text),
            (
                "README.md".to_string(),
                render(include_str!("templates/mcp-python/README.md.tmpl")),
            ),
            (
                "server.py".to_string(),
                render(include_str!("templates/mcp-python/server.py.tmpl")),
            ),
        ],
        ScaffoldTemplate::Skill => vec![
            ("jys.json".to_string(), manifest_text),
            (
                "README.md".to_string(),
                render(include_str!("templates/skill/README.md.tmpl")),
            ),
            (
                "SKILL.md".to_string(),
                render(include_str!("templates/skill/SKILL.md.tmpl")),
            ),
        ],
        ScaffoldTemplate::AppHtml => vec![
            ("jys.json".to_string(), manifest_text),
            (
                "README.md".to_string(),
                render(include_str!("templates/app-html/README.md.tmpl")),
            ),
            (
                "ui/index.html".to_string(),
                render(include_str!("templates/app-html/ui/index.html.tmpl")),
            ),
        ],
    };

    Ok(files)
}

/// Substitui placeholders em uma única passagem (valores inseridos nunca são reprocessados).
fn render_template(template: &str, replacements: &[(&str, String)]) -> String {
    // Normaliza CRLF (checkout Windows) para que os arquivos gerados sejam sempre LF.
    let normalized = template.replace("\r\n", "\n");
    let template = normalized.as_str();
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        if let Some(end) = after.find("}}") {
            let token = &after[..end + 2];
            if let Some((_, value)) = replacements.iter().find(|(key, _)| *key == token) {
                out.push_str(value);
                rest = &after[end + 2..];
                continue;
            }
        }
        out.push_str("{{");
        rest = &after[2..];
    }
    out.push_str(rest);
    out
}

fn build_manifest(spec: &ScaffoldSpec) -> Result<Value> {
    let users: Vec<&str> = spec
        .users
        .iter()
        .map(|user| match user {
            UserType::Human => "human",
            UserType::Agent => "agent",
        })
        .collect();

    let (requirements, commands, permissions, interfaces) = match spec.template {
        ScaffoldTemplate::CliPython => (
            json!(["Python 3.11+"]),
            json!({
                "windows": { "run": ["python", "main.py"], "cwd": "." },
                "linux": { "run": ["python3", "main.py"], "cwd": "." }
            }),
            json!([]),
            json!({
                "cli": {
                    "args": [
                        {
                            "name": "nome",
                            "flag": "--nome",
                            "kind": "string",
                            "required": false,
                            "default": "mundo",
                            "description": "Nome a cumprimentar."
                        },
                        {
                            "name": "maiusculas",
                            "flag": "--maiusculas",
                            "kind": "boolean",
                            "required": false,
                            "default": false,
                            "description": "Exibe a saudação em maiúsculas."
                        },
                        {
                            "name": "vezes",
                            "flag": "--vezes",
                            "kind": "string",
                            "required": false,
                            "description": "Quantas vezes repetir a saudação (padrão: 1)."
                        }
                    ]
                }
            }),
        ),
        ScaffoldTemplate::McpPython => (
            json!(["Python 3.11+"]),
            json!({
                "windows": { "mcp": ["python", "server.py"], "cwd": "." },
                "linux": { "mcp": ["python3", "server.py"], "cwd": "." }
            }),
            json!([]),
            json!({ "mcp": { "transport": "stdio" } }),
        ),
        ScaffoldTemplate::Skill => (
            json!([]),
            json!({}),
            json!(["filesystem:read"]),
            json!({ "skill": { "entry": "SKILL.md" } }),
        ),
        ScaffoldTemplate::AppHtml => {
            let title: String = spec.name.chars().take(60).collect();
            (
                json!([]),
                json!({}),
                json!([]),
                json!({ "app": { "entry": "ui/index.html", "title": title } }),
            )
        }
    };

    let manifest = json!({
        "schemaVersion": 1,
        "id": spec.id,
        "name": spec.name,
        "description": spec.description,
        "version": "0.1.0",
        "category": spec.category,
        "users": users,
        "requirements": requirements,
        "commands": commands,
        "permissions": permissions,
        "interfaces": interfaces
    });

    let bytes = serde_json::to_vec(&manifest)?;
    match parse_manifest(&bytes, &spec.id) {
        Ok(parsed) => {
            fingerprint_manifest(&parsed)?;
            Ok(manifest)
        }
        Err(issues) => {
            let details = issues
                .iter()
                .map(|issue| format!("{} ({})", issue.message, issue.code))
                .collect::<Vec<_>>()
                .join("; ");
            Err(CoreError::InvalidTemplate(format!(
                "manifesto gerado inválido: {details}"
            )))
        }
    }
}

fn quoted(value: &str) -> Result<String> {
    serde_json::to_string(value).map_err(CoreError::from)
}

fn html_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}
