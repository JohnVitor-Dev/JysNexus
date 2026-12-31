//! Testes da ponte Tauri sem runtime/janela: paths, URL/protocolo `jys-app` e contrato JSON.

use jysnexus_app_lib::paths::{resolve_workspace, AppPaths};
use jysnexus_app_lib::protocol::{
    app_url, extract_tool_and_path, read_permissions_from_disk, serve_app_request, Platform,
    ResponseParts, CSP_NETWORK, CSP_NO_NETWORK,
};
use jysnexus_core::model::Permission;
use std::path::Path;
use tempfile::TempDir;

fn manifest_json(id: &str, permissions: &str) -> String {
    format!(
        r#"{{
  "schemaVersion": 1,
  "id": "{id}",
  "name": "Exemplo App",
  "description": "Ferramenta de teste",
  "version": "0.1.0",
  "category": "exemplos",
  "users": ["human"],
  "requirements": [],
  "commands": {{}},
  "permissions": {permissions},
  "interfaces": {{ "app": {{ "entry": "ui/index.html" }} }}
}}"#
    )
}

fn setup_tool() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let tool = dir.path().join("exemplo-app");
    std::fs::create_dir_all(tool.join("ui")).unwrap();
    std::fs::write(tool.join("jys.json"), manifest_json("exemplo-app", "[]")).unwrap();
    std::fs::write(
        tool.join("ui/index.html"),
        "<!doctype html><title>Oi</title><p>ok</p>",
    )
    .unwrap();
    std::fs::write(tool.join("ui/app.js"), "console.log('ok')").unwrap();
    std::fs::write(tool.join("ui/style.css"), "body{}").unwrap();
    std::fs::write(tool.join("ui/data.json"), "{\"a\":1}").unwrap();
    dir
}

fn header<'a>(parts: &'a ResponseParts, name: &str) -> Option<&'a str> {
    parts
        .headers
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn get(
    tools_dir: &Path,
    perms: &dyn Fn(&str) -> Option<Vec<Permission>>,
    platform: Platform,
    host: &str,
    path: &str,
) -> ResponseParts {
    serve_app_request(tools_dir, perms, platform, "GET", Some(host), path)
}

#[test]
fn resolve_workspace_segue_a_precedencia() {
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("data");
    let env_dir = temp.path().join("env");
    let pref_dir = temp.path().join("pref");
    let repo_dir = temp.path().join("repo");
    let cwd_dir = temp.path().join("cwd");
    for dir in [&pref_dir, &repo_dir, &cwd_dir] {
        std::fs::create_dir_all(dir.join("tools")).unwrap();
    }

    assert_eq!(
        resolve_workspace(
            Some("  /caminho/env  "),
            Some(&pref_dir),
            true,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        std::path::PathBuf::from("/caminho/env")
    );

    // env vazia/espacos é ignorada; preferência com tools/ vence.
    assert_eq!(
        resolve_workspace(
            Some("   "),
            Some(&pref_dir),
            true,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        pref_dir
    );

    // preferência sem tools/ é ignorada → debug usa raiz do repositório.
    let pref_without_tools = temp.path().join("pref-sem-tools");
    std::fs::create_dir_all(&pref_without_tools).unwrap();
    assert_eq!(
        resolve_workspace(
            None,
            Some(&pref_without_tools),
            true,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        repo_dir
    );

    // fora de debug, cai para cwd com tools/.
    assert_eq!(
        resolve_workspace(
            None,
            Some(&pref_without_tools),
            false,
            Some(&repo_dir),
            Some(&cwd_dir),
            &data_dir
        ),
        cwd_dir
    );

    // último recurso: data_dir/workspace.
    let cwd_without_tools = temp.path().join("cwd-sem-tools");
    std::fs::create_dir_all(&cwd_without_tools).unwrap();
    assert_eq!(
        resolve_workspace(
            None,
            Some(&pref_without_tools),
            false,
            Some(&repo_dir),
            Some(&cwd_without_tools),
            &data_dir
        ),
        data_dir.join("workspace")
    );
    assert_eq!(
        resolve_workspace(None, None, false, None, None, &data_dir),
        data_dir.join("workspace")
    );
}

#[test]
fn monta_url_da_tela_por_plataforma_e_codifica_segmentos() {
    assert_eq!(
        app_url(Platform::Windows, "exemplo-app", "ui/index.html").unwrap(),
        "http://jys-app.localhost/exemplo-app/ui/index.html"
    );
    assert_eq!(
        app_url(Platform::Linux, "exemplo-app", "ui/index.html").unwrap(),
        "jys-app://localhost/exemplo-app/ui/index.html"
    );
    assert_eq!(
        app_url(Platform::Windows, "exemplo-app", "ui/meu arquivo.html").unwrap(),
        "http://jys-app.localhost/exemplo-app/ui/meu%20arquivo.html"
    );
    assert!(app_url(Platform::Windows, "Exemplo", "ui/index.html").is_err());
    assert!(app_url(Platform::Windows, "../x", "ui/index.html").is_err());
    assert!(app_url(Platform::Windows, "exemplo-app", "../fora.html").is_err());
    assert!(app_url(Platform::Windows, "exemplo-app", "/abs.html").is_err());
}

#[test]
fn extrai_id_e_caminho_nos_formatos_suportados() {
    assert_eq!(
        extract_tool_and_path(
            Platform::Windows,
            Some("jys-app.localhost"),
            "/exemplo-app/ui/index.html"
        ),
        Some(("exemplo-app".into(), "ui/index.html".into()))
    );
    assert_eq!(
        extract_tool_and_path(
            Platform::Linux,
            Some("localhost"),
            "/exemplo-app/ui/index.html"
        ),
        Some(("exemplo-app".into(), "ui/index.html".into()))
    );
    assert_eq!(
        extract_tool_and_path(Platform::Linux, Some("exemplo-app"), "/ui/index.html"),
        Some(("exemplo-app".into(), "ui/index.html".into()))
    );
    // O wry no Windows reverte `http://jys-app.localhost/...` para `jys-app://localhost/...`.
    assert_eq!(
        extract_tool_and_path(
            Platform::Windows,
            Some("localhost"),
            "/exemplo-app/ui/index.html"
        ),
        Some(("exemplo-app".into(), "ui/index.html".into()))
    );
    assert_eq!(
        extract_tool_and_path(
            Platform::Windows,
            Some("evil.example"),
            "/exemplo-app/ui/index.html"
        ),
        None
    );
    assert_eq!(
        extract_tool_and_path(Platform::Linux, Some("localhost"), "/Bad_Id/ui/index.html"),
        None
    );
}

#[test]
fn serve_html_com_csp_sem_rede_e_cabecalhos_de_seguranca() {
    let dir = setup_tool();
    let perms = |id: &str| (id == "exemplo-app").then(|| Vec::<Permission>::new());
    let parts = get(
        dir.path(),
        &perms,
        Platform::Windows,
        "jys-app.localhost",
        "/exemplo-app/ui/index.html",
    );
    assert_eq!(parts.status, 200);
    assert_eq!(
        header(&parts, "content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(header(&parts, "x-content-type-options"), Some("nosniff"));
    assert_eq!(header(&parts, "cache-control"), Some("no-store"));
    assert_eq!(
        header(&parts, "content-security-policy"),
        Some(CSP_NO_NETWORK)
    );
    assert_eq!(
        String::from_utf8(parts.body).unwrap(),
        "<!doctype html><title>Oi</title><p>ok</p>"
    );

    // Requisição como o wry a entrega no Windows (URI revertida para jys-app://localhost/...).
    let reverted = get(
        dir.path(),
        &perms,
        Platform::Windows,
        "localhost",
        "/exemplo-app/ui/index.html",
    );
    assert_eq!(reverted.status, 200);
    assert_eq!(
        header(&reverted, "content-type"),
        Some("text/html; charset=utf-8")
    );

    let head = serve_app_request(
        dir.path(),
        &perms,
        Platform::Windows,
        "HEAD",
        Some("jys-app.localhost"),
        "/exemplo-app/ui/index.html",
    );
    assert_eq!(head.status, 200);
    assert!(head.body.is_empty());

    let css = get(
        dir.path(),
        &perms,
        Platform::Linux,
        "localhost",
        "/exemplo-app/ui/style.css",
    );
    assert_eq!(
        header(&css, "content-type"),
        Some("text/css; charset=utf-8")
    );
    let js = get(
        dir.path(),
        &perms,
        Platform::Linux,
        "localhost",
        "/exemplo-app/ui/app.js",
    );
    assert_eq!(
        header(&js, "content-type"),
        Some("text/javascript; charset=utf-8")
    );
    let json = get(
        dir.path(),
        &perms,
        Platform::Linux,
        "localhost",
        "/exemplo-app/ui/data.json",
    );
    assert_eq!(header(&json, "content-type"), Some("application/json"));

    let post = serve_app_request(
        dir.path(),
        &perms,
        Platform::Windows,
        "POST",
        Some("jys-app.localhost"),
        "/exemplo-app/ui/index.html",
    );
    assert_eq!(post.status, 405);
}

#[test]
fn ferramenta_com_network_recebe_connect_src_estrela() {
    let dir = setup_tool();
    let perms = |id: &str| {
        (id == "exemplo-app").then(|| vec![Permission::Network, Permission::FilesystemRead])
    };
    let parts = get(
        dir.path(),
        &perms,
        Platform::Windows,
        "jys-app.localhost",
        "/exemplo-app/ui/index.html",
    );
    assert_eq!(parts.status, 200);
    assert_eq!(header(&parts, "content-security-policy"), Some(CSP_NETWORK));

    // Sem snapshot, o fallback lê o jys.json (sem network).
    assert_eq!(
        read_permissions_from_disk(dir.path(), "exemplo-app"),
        Some(Vec::new())
    );
}

#[test]
fn rejeita_traversal_ids_invalidos_diretorios_e_ausentes() {
    let dir = setup_tool();
    let perms = |id: &str| (id == "exemplo-app").then(|| Vec::<Permission>::new());
    let bad_paths = [
        "/exemplo-app/../jys.json",
        "/exemplo-app/%2e%2e/jys.json",
        "/exemplo-app/ui/%2e%2e/%2e%2e/jys.json",
        "/exemplo-app/ui%5cindex.html",
        "/exemplo-app/ui\\index.html",
        "/exemplo-app/C:/index.html",
        "/exemplo-app/ui%00/index.html",
        "/exemplo-app/ui",
        "/exemplo-app/ui/",
        "/exemplo-app/nao-existe.html",
        "/exemplo-app/ui/%2e%2e/index.html",
        "/Bad_Id/ui/index.html",
        "/nao-existe/ui/index.html",
        "/exemplo-app/",
        "/exemplo-app/ui/%zz.html",
    ];
    for path in bad_paths {
        let parts = get(
            dir.path(),
            &perms,
            Platform::Windows,
            "jys-app.localhost",
            path,
        );
        assert!(
            parts.status == 404 || parts.status == 405,
            "caminho {path} deveria ser rejeitado, veio {}",
            parts.status
        );
        assert!(!String::from_utf8_lossy(&parts.body).contains("schemaVersion"));
    }

    let wrong_host = get(
        dir.path(),
        &perms,
        Platform::Windows,
        "outro.localhost",
        "/exemplo-app/ui/index.html",
    );
    assert_eq!(wrong_host.status, 404);

    let unknown_perms = |_id: &str| None;
    let unknown = get(
        dir.path(),
        &unknown_perms,
        Platform::Windows,
        "jys-app.localhost",
        "/exemplo-app/ui/index.html",
    );
    assert_eq!(unknown.status, 404);
}

#[test]
fn nao_escapa_por_link_para_fora_da_ferramenta() {
    let tools = setup_tool();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.txt"), "segredo").unwrap();
    let link = tools.path().join("exemplo-app").join("escape");

    #[cfg(windows)]
    let created = junction::create(outside.path(), &link).is_ok();
    #[cfg(unix)]
    let created = std::os::unix::fs::symlink(outside.path(), &link).is_ok();
    #[cfg(not(any(windows, unix)))]
    let created = false;

    if !created {
        eprintln!("link não pôde ser criado neste ambiente; teste de escape ignorado");
        return;
    }

    let perms = |id: &str| (id == "exemplo-app").then(|| Vec::<Permission>::new());
    let parts = get(
        tools.path(),
        &perms,
        Platform::Windows,
        "jys-app.localhost",
        "/exemplo-app/escape/secret.txt",
    );
    assert_eq!(parts.status, 404);
    assert!(!String::from_utf8_lossy(&parts.body).contains("segredo"));
}

#[test]
fn contrato_json_usa_camel_case_do_api_ts() {
    let request: jysnexus_core::model::RunRequest = serde_json::from_value(serde_json::json!({
        "toolId": "exemplo-cli",
        "args": { "nome": "Ana", "maiusculas": true }
    }))
    .unwrap();
    assert_eq!(request.tool_id, "exemplo-cli");
    assert_eq!(request.args.len(), 2);

    let started = jysnexus_core::model::StartRunOutcome::ApprovalRequired {
        approval: jysnexus_core::model::ApprovalRequest {
            tool_id: "exemplo-cli".into(),
            tool_name: "Exemplo CLI".into(),
            tool_version: "0.1.0".into(),
            fingerprint: "abc".into(),
            command: jysnexus_core::model::ResolvedCommand {
                program: "/abs/python".into(),
                args: vec!["main.py".into()],
                cwd: "/abs/tool".into(),
            },
            permissions: vec![],
            interfaces: vec![],
        },
    };
    let value = serde_json::to_value(&started).unwrap();
    assert_eq!(value["status"], "approvalRequired");
    assert_eq!(value["approval"]["toolId"], "exemplo-cli");
    assert_eq!(value["approval"]["command"]["program"], "/abs/python");

    let agent: jysnexus_core::model::Agent =
        serde_json::from_value(serde_json::json!("opencode")).unwrap();
    assert_eq!(agent, jysnexus_core::model::Agent::Opencode);
    let kind: jysnexus_core::model::IntegrationKind =
        serde_json::from_value(serde_json::json!("skill")).unwrap();
    assert_eq!(kind, jysnexus_core::model::IntegrationKind::Skill);
}

#[test]
fn contrato_json_da_organizacao_usa_camel_case() {
    let page: jysnexus_core::organization::ToolPageInput =
        serde_json::from_value(serde_json::json!({
            "purpose": "Serve para testar",
            "howTo": "Use assim",
            "examples": "exemplo",
            "notes": "anotação",
            "pending": [{ "id": "p1", "text": "Revisar", "done": false }]
        }))
        .unwrap();
    assert_eq!(page.how_to, "Use assim");
    assert_eq!(page.pending[0].text, "Revisar");

    let patch: jysnexus_core::organization::ToolOrgPatch =
        serde_json::from_value(serde_json::json!({
            "status": "ready",
            "favorite": true,
            "collections": ["estudos"],
            "tags": ["python"]
        }))
        .unwrap();
    assert_eq!(
        patch.status,
        Some(jysnexus_core::organization::ToolStatus::Ready)
    );

    let view = jysnexus_core::organization::OrganizationView {
        collections: vec![],
        tools: Default::default(),
        orphans: vec![],
        error: None,
    };
    let value = serde_json::to_value(&view).unwrap();
    assert!(value.get("collections").is_some());
    assert!(value.get("orphans").is_some());
    assert!(value.get("error").is_some());

    let input: jysnexus_core::organization::CollectionInput = serde_json::from_value(
        serde_json::json!({ "id": "estudos", "name": "Estudos", "color": "#8b5cf6" }),
    )
    .unwrap();
    assert_eq!(input.name, "Estudos");
}

#[test]
fn valida_entrada_da_tela_contra_a_pasta_da_ferramenta() {
    let tools = setup_tool();
    let paths = AppPaths {
        workspace_dir: tools.path().to_path_buf(),
        tools_dir: tools.path().to_path_buf(),
        data_dir: tools.path().join("data"),
    };
    let url = jysnexus_app_lib::commands::validate_app_entry(
        &paths,
        "exemplo-app",
        "ui/index.html",
        Platform::Windows,
    )
    .unwrap();
    assert_eq!(url, "http://jys-app.localhost/exemplo-app/ui/index.html");
    assert!(jysnexus_app_lib::commands::validate_app_entry(
        &paths,
        "exemplo-app",
        "../fora.html",
        Platform::Windows
    )
    .is_err());
    assert!(jysnexus_app_lib::commands::validate_app_entry(
        &paths,
        "exemplo-app",
        "ui/app.js",
        Platform::Windows
    )
    .is_ok());
    assert!(jysnexus_app_lib::commands::validate_app_entry(
        &paths,
        "exemplo-app",
        "ui/nao-existe.html",
        Platform::Windows
    )
    .is_err());
    assert!(jysnexus_app_lib::commands::validate_app_entry(
        &paths,
        "nao-existe",
        "ui/index.html",
        Platform::Windows
    )
    .is_err());
}
