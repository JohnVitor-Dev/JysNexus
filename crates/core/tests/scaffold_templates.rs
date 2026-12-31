mod scaffold_support;

use jysnexus_core::discovery::scan_tools;
use jysnexus_core::execution::resolve_tool_command;
use jysnexus_core::model::{
    ArgKind, ArgValue, IssueSeverity, McpTransport, Permission, ScaffoldTemplate, TargetOs,
    UserType,
};
use jysnexus_core::scaffold::scaffold_tool;
use scaffold_support::*;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn tools_dir_in(temp: &tempfile::TempDir) -> std::path::PathBuf {
    let dir = temp.path().join("tools");
    fs::create_dir_all(&dir).unwrap();
    dunce::canonicalize(&dir).unwrap()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn todos_os_templates_geram_ferramentas_validas() {
    let temp = tempfile::tempdir().unwrap();
    let tools = tools_dir_in(&temp);

    let cases = [
        (
            valid_cli("cli-teste"),
            vec!["jys.json", "README.md", "main.py"],
        ),
        (
            valid_mcp("mcp-teste"),
            vec!["jys.json", "README.md", "server.py"],
        ),
        (
            valid_skill("skill-teste"),
            vec!["jys.json", "README.md", "SKILL.md"],
        ),
        (
            valid_app("app-teste"),
            vec!["jys.json", "README.md", "ui/index.html"],
        ),
    ];

    for (spec, expected_files) in &cases {
        let result = scaffold_tool(&tools, spec).unwrap();
        assert_eq!(result.tool_id, spec.id);
        assert_eq!(
            result.dir,
            dunce::canonicalize(tools.join(&spec.id)).unwrap()
        );
        assert_eq!(result.files, *expected_files);
        for relative in &result.files {
            let path = result.dir.join(relative);
            assert!(path.is_file(), "arquivo ausente: {}", path.display());
            assert!(!fs::read(&path).unwrap().is_empty());
        }
        assert_no_temp_entries(&tools);
    }

    let snapshot = scan_tools(&tools);
    let errors: Vec<_> = snapshot
        .issues
        .iter()
        .filter(|issue| issue.severity == IssueSeverity::Error)
        .collect();
    assert!(errors.is_empty(), "erros na varredura: {errors:?}");
    assert_eq!(snapshot.tools.len(), 4);

    let find = |id: &str| snapshot.tools.iter().find(|tool| tool.id == id).unwrap();

    // --- cli-python
    let cli = find("cli-teste");
    assert_eq!(cli.name, "CLI de teste");
    assert_eq!(cli.description, "Descrição da CLI de teste");
    assert_eq!(cli.version, "0.1.0");
    assert_eq!(cli.category, "testes");
    assert_eq!(cli.users, vec![UserType::Human, UserType::Agent]);
    let cli_interface = cli.interfaces.cli.as_ref().unwrap();
    assert_eq!(cli_interface.args.len(), 3);
    let nome = cli_interface
        .args
        .iter()
        .find(|arg| arg.name == "nome")
        .unwrap();
    assert_eq!(nome.flag.as_deref(), Some("--nome"));
    assert_eq!(nome.kind, ArgKind::String);
    assert!(!nome.required);
    assert_eq!(nome.default, Some(ArgValue::String("mundo".into())));
    let maiusculas = cli_interface
        .args
        .iter()
        .find(|arg| arg.name == "maiusculas")
        .unwrap();
    assert_eq!(maiusculas.flag.as_deref(), Some("--maiusculas"));
    assert_eq!(maiusculas.kind, ArgKind::Boolean);
    assert_eq!(maiusculas.default, Some(ArgValue::Bool(false)));
    let vezes = cli_interface
        .args
        .iter()
        .find(|arg| arg.name == "vezes")
        .unwrap();
    assert_eq!(vezes.flag.as_deref(), Some("--vezes"));
    assert_eq!(vezes.kind, ArgKind::String);
    assert_eq!(vezes.default, None);
    assert_eq!(
        cli.commands
            .for_os(TargetOs::Windows)
            .unwrap()
            .run_command(),
        Some(&["python".to_string(), "main.py".to_string()][..])
    );
    assert_eq!(
        cli.commands.for_os(TargetOs::Linux).unwrap().run_command(),
        Some(&["python3".to_string(), "main.py".to_string()][..])
    );
    let cli_readme = read(&cli.dir.join("README.md"));
    assert!(cli_readme.contains("# CLI de teste"));
    assert!(cli_readme.contains("Descrição da CLI de teste"));
    assert!(cli.dir.join("main.py").is_file());

    // --- mcp-python
    let mcp = find("mcp-teste");
    assert_eq!(mcp.users, vec![UserType::Agent]);
    assert_eq!(
        mcp.interfaces.mcp.as_ref().unwrap().transport,
        McpTransport::Stdio
    );
    assert_eq!(
        mcp.commands.for_os(TargetOs::Windows).unwrap().mcp_or_run(),
        Some(&["python".to_string(), "server.py".to_string()][..])
    );
    assert_eq!(
        mcp.commands.for_os(TargetOs::Linux).unwrap().mcp_or_run(),
        Some(&["python3".to_string(), "server.py".to_string()][..])
    );
    let server_py = read(&mcp.dir.join("server.py"));
    assert!(server_py.contains("\"initialize\""));
    assert!(server_py.contains("\"tools/call\""));

    // --- skill
    let skill = find("skill-teste");
    assert_eq!(skill.users, vec![UserType::Agent]);
    assert_eq!(skill.interfaces.skill.as_ref().unwrap().entry, "SKILL.md");
    assert_eq!(skill.permissions, vec![Permission::FilesystemRead]);
    assert!(!skill.commands.has_run());
    let skill_md = read(&skill.dir.join("SKILL.md"));
    assert!(skill_md.starts_with("---\nname: skill-teste\n"));
    assert!(skill_md.contains("description: \"Descrição da skill de teste\"\n---\n"));
    assert!(skill_md.contains("# Skill de teste"));
    assert!(!skill_md.contains("{{"));

    // --- app-html
    let app = find("app-teste");
    assert_eq!(app.users, vec![UserType::Human]);
    let app_interface = app.interfaces.app.as_ref().unwrap();
    assert_eq!(app_interface.entry, "ui/index.html");
    assert_eq!(app_interface.title.as_deref(), Some("App de teste"));
    let html = read(&app.dir.join("ui/index.html"));
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("--accent: #8b5cf6"));
    assert!(html.contains("<script>"));
    assert!(html.contains("addEventListener"));
    assert!(html.contains("<title>App de teste</title>"));
    assert!(!html.contains("http://"));
    assert!(!html.contains("https://"));
    assert!(!html.contains("{{"));
}

fn assert_no_temp_entries(tools: &Path) {
    for entry in fs::read_dir(tools).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            !name.starts_with(".tmp-") && !name.contains(".tmp-"),
            "temporário deixado pelo scaffold: {name}"
        );
    }
}

#[test]
fn cli_gerado_executa_com_argumentos_e_descricao_escapada() {
    let temp = tempfile::tempdir().unwrap();
    let tools = tools_dir_in(&temp);
    let mut spec = valid_cli("cli-runtime");
    spec.description = "Saudação com \"aspas\" e \\ barra".into();
    let result = scaffold_tool(&tools, &spec).unwrap();

    let snapshot = scan_tools(&tools);
    let tool = snapshot
        .tools
        .iter()
        .find(|tool| tool.id == "cli-runtime")
        .unwrap()
        .clone();
    let command = resolve_tool_command(&tool, false).unwrap();
    assert!(tool.dir.starts_with(&tools));
    let _ = result;

    let output = Command::new(&command.program)
        .args(&command.args)
        .args(["--nome", "Ana", "--maiusculas", "--vezes", "2"])
        .current_dir(&command.cwd)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.matches("OLÁ, ANA!").count(), 2, "stdout: {stdout}");
    assert_eq!(stdout.lines().count(), 2);

    let default_output = Command::new(&command.program)
        .args(&command.args)
        .current_dir(&command.cwd)
        .output()
        .unwrap();
    assert!(default_output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&default_output.stdout).trim(),
        "Olá, mundo!"
    );

    let invalid = Command::new(&command.program)
        .args(&command.args)
        .args(["--vezes", "0"])
        .current_dir(&command.cwd)
        .output()
        .unwrap();
    assert!(!invalid.status.success());
}

#[test]
fn mcp_gerado_responde_handshake_e_chamadas_por_stdio() {
    let temp = tempfile::tempdir().unwrap();
    let tools = tools_dir_in(&temp);
    let result = scaffold_tool(&tools, &valid_mcp("mcp-runtime")).unwrap();
    assert_eq!(result.tool_id, "mcp-runtime");
    let snapshot = scan_tools(&tools);
    let tool = snapshot
        .tools
        .iter()
        .find(|tool| tool.id == "mcp-runtime")
        .unwrap()
        .clone();
    let command = resolve_tool_command(&tool, true).unwrap();

    let mut child = Command::new(&command.program)
        .args(&command.args)
        .current_dir(&command.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let requests = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"teste","version":"0.1.0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"echo","arguments":{"texto":"oi","prefixo":"> "}}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"soma","arguments":{"a":2,"b":3.5}}}"#,
    ];
    {
        let mut stdin = child.stdin.take().unwrap();
        for request in requests {
            stdin.write_all(request.as_bytes()).unwrap();
            stdin.write_all(b"\n").unwrap();
        }
        stdin.flush().unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).unwrap();
    let mut by_id: BTreeMap<i64, Value> = BTreeMap::new();
    for line in stdout.lines() {
        let value: Value = serde_json::from_str(line).unwrap();
        assert_eq!(value["jsonrpc"], "2.0");
        let id = value["id"].as_i64().unwrap();
        by_id.insert(id, value);
    }
    assert_eq!(by_id.len(), 5, "stdout: {stdout}");

    let init = &by_id[&1]["result"];
    assert_eq!(init["protocolVersion"], "2024-11-05");
    assert_eq!(init["serverInfo"]["name"], "mcp-runtime");
    assert_eq!(init["serverInfo"]["version"], "0.1.0");
    assert!(init["capabilities"]["tools"].is_object());

    assert_eq!(by_id[&2]["result"], serde_json::json!({}));

    let tools_list = by_id[&3]["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools_list
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["echo", "soma"]);

    assert_eq!(
        by_id[&4]["result"]["content"][0]["text"],
        Value::String("> oi".into())
    );
    assert_eq!(by_id[&4]["result"]["isError"], false);
    assert_eq!(
        by_id[&5]["result"]["content"][0]["text"],
        Value::String("5.5".into())
    );
    assert_eq!(by_id[&5]["result"]["isError"], false);
}

#[test]
fn placeholders_sao_escapados_por_contexto_e_resolvidos_em_uma_passagem() {
    let temp = tempfile::tempdir().unwrap();
    let tools = tools_dir_in(&temp);

    // app-html: HTML escapado no título/descrição; nenhum HTML arbitrário do usuário.
    let name = "App <b>&\"x\"</b>";
    let description = "Desc <script>alert(1)</script> & \"aspas\"";
    let app_spec = spec(
        ScaffoldTemplate::AppHtml,
        "app-esc",
        name,
        description,
        "testes",
        &[UserType::Human],
    );
    let app = scaffold_tool(&tools, &app_spec).unwrap();
    let html = read(&app.dir.join("ui/index.html"));
    assert!(html.contains("&lt;b&gt;&amp;&quot;x&quot;&lt;/b&gt;"));
    assert!(html.contains("Desc &lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;aspas&quot;"));
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(!html.contains("{{"));
    let manifest: Value = serde_json::from_str(&read(&app.dir.join("jys.json"))).unwrap();
    assert_eq!(manifest["name"], name);
    assert_eq!(manifest["description"], description);

    // cli-python: token dentro do nome não é reprocessado; aspas/barra inválidas não quebram o Python.
    let cli_spec = spec(
        ScaffoldTemplate::CliPython,
        "cli-injecao",
        "Nome {{DESCRIPTION_PY}}",
        "Descrição alvo",
        "testes",
        &[UserType::Human],
    );
    let cli = scaffold_tool(&tools, &cli_spec).unwrap();
    let readme = read(&cli.dir.join("README.md"));
    assert!(readme.contains("# Nome {{DESCRIPTION_PY}}"));
    assert!(readme.contains("Descrição alvo"));
    let main_py = read(&cli.dir.join("main.py"));
    assert!(main_py.contains("description=\"Descrição alvo\""));
    assert!(!main_py.contains("{{"));

    // skill: descrição com aspas vira string JSON válida no frontmatter.
    let skill_spec = spec(
        ScaffoldTemplate::Skill,
        "skill-aspas",
        "Skill \"aspas\"",
        "Descrição com \"aspas\"",
        "testes",
        &[UserType::Agent],
    );
    let skill = scaffold_tool(&tools, &skill_spec).unwrap();
    let skill_md = read(&skill.dir.join("SKILL.md"));
    assert!(skill_md.starts_with("---\nname: skill-aspas\n"));
    assert!(skill_md.contains("description: \"Descrição com \\\"aspas\\\"\"\n---\n"));
    assert!(!skill_md.contains("{{"));
}

#[test]
fn app_html_trunca_titulo_do_manifesto_em_sessenta_caracteres() {
    let temp = tempfile::tempdir().unwrap();
    let tools = tools_dir_in(&temp);
    let long_name = format!("Aplicativo {}", "muito longo ".repeat(5));
    assert!(long_name.chars().count() > 60);
    let app_spec = spec(
        ScaffoldTemplate::AppHtml,
        "app-titulo",
        &long_name,
        "Descrição",
        "testes",
        &[UserType::Human],
    );
    assert!(long_name.chars().count() <= 80);
    let app = scaffold_tool(&tools, &app_spec).unwrap();
    let manifest: Value = serde_json::from_str(&read(&app.dir.join("jys.json"))).unwrap();
    let title = manifest["interfaces"]["app"]["title"].as_str().unwrap();
    let expected: String = long_name.chars().take(60).collect();
    assert_eq!(title, expected);
    assert_eq!(title.chars().count(), 60);
    let html = read(&app.dir.join("ui/index.html"));
    assert!(html.contains(&format!("<title>{long_name}</title>")));
}
