mod scaffold_support;

use jysnexus_core::model::{ScaffoldSpec, ScaffoldTemplate, UserType};
use jysnexus_core::scaffold::scaffold_tool;
use scaffold_support::*;
use std::fs;
use std::path::Path;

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
fn rejeita_id_nome_descricao_categoria_e_usuarios_invalidos() {
    let temp = tempfile::tempdir().unwrap();
    let tools = temp.path().join("tools");
    fs::create_dir_all(&tools).unwrap();

    let invalid_ids = [
        String::new(),
        "a".into(),
        "1abc".into(),
        "-abc".into(),
        "abc-".into(),
        "a--b".into(),
        "Maiusculo".into(),
        "com_under".into(),
        "com.ponto".into(),
        "com espaco".into(),
        "a".repeat(49),
    ];
    for id in invalid_ids {
        let mut spec = valid_cli("ok");
        spec.id = id.clone();
        let err = scaffold_tool(&tools, &spec).unwrap_err();
        assert_eq!(
            err.code(),
            "invalid_args",
            "id aceito indevidamente: {id:?}"
        );
    }

    let invalid_names = [
        String::new(),
        "   ".into(),
        "a".repeat(81),
        "nome\nquebrado".into(),
        "nome\tcom-tab".into(),
    ];
    for name in invalid_names {
        let mut spec = valid_cli("ok");
        spec.name = name;
        let err = scaffold_tool(&tools, &spec).unwrap_err();
        assert_eq!(err.code(), "invalid_args");
    }

    let invalid_descriptions = [
        String::new(),
        "   ".into(),
        "a".repeat(281),
        "linha1\nlinha2".into(),
        "nul\0aqui".into(),
    ];
    for description in invalid_descriptions {
        let mut spec = valid_cli("ok");
        spec.description = description;
        let err = scaffold_tool(&tools, &spec).unwrap_err();
        assert_eq!(err.code(), "invalid_args");
    }

    let invalid_categories = [
        String::new(),
        "a".into(),
        "Exemplos".into(),
        "categoria invalida".into(),
        "a--b".into(),
        "x".repeat(49),
    ];
    for category in invalid_categories {
        let mut spec = valid_cli("ok");
        spec.category = category;
        let err = scaffold_tool(&tools, &spec).unwrap_err();
        assert_eq!(err.code(), "invalid_args");
    }

    let invalid_users: Vec<Vec<UserType>> = vec![
        vec![],
        vec![UserType::Human, UserType::Agent, UserType::Human],
        vec![UserType::Human, UserType::Human],
        vec![UserType::Agent, UserType::Agent],
    ];
    for users in invalid_users {
        let mut spec = valid_cli("ok");
        spec.users = users;
        let err = scaffold_tool(&tools, &spec).unwrap_err();
        assert_eq!(err.code(), "invalid_args");
    }

    assert_eq!(fs::read_dir(&tools).unwrap().count(), 0);
    assert_no_temp_entries(&tools);
}

#[test]
fn rejeita_incoerencia_entre_template_e_usuarios() {
    let temp = tempfile::tempdir().unwrap();
    let tools = temp.path().join("tools");
    fs::create_dir_all(&tools).unwrap();

    let cases = [
        spec(
            ScaffoldTemplate::McpPython,
            "mcp-humano",
            "MCP",
            "Descrição",
            "testes",
            &[UserType::Human],
        ),
        spec(
            ScaffoldTemplate::Skill,
            "skill-humano",
            "Skill",
            "Descrição",
            "testes",
            &[UserType::Human],
        ),
        spec(
            ScaffoldTemplate::AppHtml,
            "app-agente",
            "App",
            "Descrição",
            "testes",
            &[UserType::Agent],
        ),
    ];
    for spec in &cases {
        let err = scaffold_tool(&tools, spec).unwrap_err();
        assert_eq!(err.code(), "invalid_args", "template {:?}", spec.template);
    }
    assert_eq!(fs::read_dir(&tools).unwrap().count(), 0);
    assert_no_temp_entries(&tools);
}

#[test]
fn aceita_combinacoes_coerentes_de_usuarios_por_template() {
    let temp = tempfile::tempdir().unwrap();
    let tools = temp.path().join("tools");
    fs::create_dir_all(&tools).unwrap();

    let mut valid: Vec<ScaffoldSpec> = Vec::new();
    for (template, id, users) in [
        (
            ScaffoldTemplate::McpPython,
            "mcp-agent",
            vec![UserType::Agent],
        ),
        (
            ScaffoldTemplate::McpPython,
            "mcp-mix",
            vec![UserType::Human, UserType::Agent],
        ),
        (
            ScaffoldTemplate::Skill,
            "skill-agent",
            vec![UserType::Agent],
        ),
        (
            ScaffoldTemplate::Skill,
            "skill-mix",
            vec![UserType::Agent, UserType::Human],
        ),
        (
            ScaffoldTemplate::AppHtml,
            "app-human",
            vec![UserType::Human],
        ),
        (
            ScaffoldTemplate::AppHtml,
            "app-mix",
            vec![UserType::Human, UserType::Agent],
        ),
        (
            ScaffoldTemplate::CliPython,
            "cli-human",
            vec![UserType::Human],
        ),
        (
            ScaffoldTemplate::CliPython,
            "cli-agent",
            vec![UserType::Agent],
        ),
        (
            ScaffoldTemplate::CliPython,
            "cli-mix",
            vec![UserType::Human, UserType::Agent],
        ),
    ] {
        valid.push(spec(
            template,
            id,
            "Ferramenta válida",
            "Descrição válida",
            "testes",
            &users,
        ));
    }

    for spec in &valid {
        let result = scaffold_tool(&tools, spec).unwrap();
        assert_eq!(result.tool_id, spec.id);
        assert!(result.dir.join("jys.json").is_file());
    }
    assert_eq!(fs::read_dir(&tools).unwrap().count(), valid.len());
    assert_no_temp_entries(&tools);
}

#[test]
fn nao_sobrescreve_pasta_ou_arquivo_existente_e_nao_deixa_temporarios() {
    let temp = tempfile::tempdir().unwrap();
    let tools = temp.path().join("tools");
    fs::create_dir_all(&tools).unwrap();

    let existing_dir = tools.join("ja-existe");
    fs::create_dir_all(&existing_dir).unwrap();
    fs::write(existing_dir.join("jys.json"), "original").unwrap();
    fs::write(existing_dir.join("sentinel.txt"), "não tocar").unwrap();

    let err = scaffold_tool(&tools, &valid_cli("ja-existe")).unwrap_err();
    assert_eq!(err.code(), "already_exists");
    assert_eq!(
        fs::read_to_string(existing_dir.join("jys.json")).unwrap(),
        "original"
    );
    assert_eq!(
        fs::read_to_string(existing_dir.join("sentinel.txt")).unwrap(),
        "não tocar"
    );
    assert_eq!(fs::read_dir(&tools).unwrap().count(), 1);
    assert_no_temp_entries(&tools);

    let existing_file = tools.join("arquivo-existe");
    fs::write(&existing_file, "conteúdo").unwrap();
    let err = scaffold_tool(&tools, &valid_skill("arquivo-existe")).unwrap_err();
    assert_eq!(err.code(), "already_exists");
    assert_eq!(fs::read_to_string(&existing_file).unwrap(), "conteúdo");
    assert_eq!(fs::read_dir(&tools).unwrap().count(), 2);
    assert_no_temp_entries(&tools);
}

#[test]
fn spec_invalida_nao_cria_tools_dir_e_falha_de_io_e_limpa() {
    let temp = tempfile::tempdir().unwrap();
    let tools = temp.path().join("nao-criado");
    let mut spec = valid_cli("ok");
    spec.id = "ID-INVALIDO".into();
    let err = scaffold_tool(&tools, &spec).unwrap_err();
    assert_eq!(err.code(), "invalid_args");
    assert!(!tools.exists());

    let blocker = temp.path().join("bloqueio");
    fs::write(&blocker, "arquivo no lugar do diretório").unwrap();
    let err = scaffold_tool(&blocker, &valid_cli("ferramenta")).unwrap_err();
    assert_eq!(err.code(), "io");
    assert_eq!(
        fs::read_to_string(&blocker).unwrap(),
        "arquivo no lugar do diretório"
    );
}

#[test]
fn scaffold_bem_sucedido_nao_deixa_diretorios_temporarios() {
    let temp = tempfile::tempdir().unwrap();
    let tools = temp.path().join("tools");
    fs::create_dir_all(&tools).unwrap();

    for (index, spec) in [
        valid_cli("cli-limpa"),
        valid_mcp("mcp-limpa"),
        valid_skill("skill-limpa"),
        valid_app("app-limpa"),
    ]
    .iter()
    .enumerate()
    {
        scaffold_tool(&tools, spec).unwrap();
        assert_eq!(fs::read_dir(&tools).unwrap().count(), index + 1);
        assert_no_temp_entries(&tools);
    }
}
