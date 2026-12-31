use jysnexus_core::manifest::{
    build_cli_args, fingerprint_manifest, parse_manifest, validate_argv,
};
use jysnexus_core::model::{ArgKind, ArgSpec, ArgValue, CliInterface};
use std::collections::BTreeMap;

fn valid_manifest() -> serde_json::Value {
    serde_json::json!({
        "schemaVersion": 1,
        "id": "exemplo-teste",
        "name": "Exemplo",
        "description": "Descrição",
        "version": "1.0.0",
        "category": "exemplos",
        "users": ["human"],
        "requirements": [],
        "commands": {"windows": {"run": ["python", "main.py"], "cwd": "."}},
        "permissions": [],
        "interfaces": {"cli": {"args": []}}
    })
}

#[test]
fn parse_valida_e_fingerprint() {
    let bytes = serde_json::to_vec(&valid_manifest()).unwrap();
    let manifest = parse_manifest(&bytes, "exemplo-teste").unwrap();
    assert_eq!(manifest.id, "exemplo-teste");
    assert_eq!(fingerprint_manifest(&manifest).unwrap().len(), 64);
}

#[test]
fn json_invalido_e_erro_cruzado() {
    let issues = parse_manifest(br"{}", "exemplo-teste").unwrap_err();
    assert!(issues.iter().all(|issue| !issue.code.is_empty()));

    let mut invalid = valid_manifest();
    invalid["commands"] = serde_json::json!({"linux": {"mcp": ["python"]}});
    let issues =
        parse_manifest(&serde_json::to_vec(&invalid).unwrap(), "exemplo-teste").unwrap_err();
    assert!(issues.iter().any(|issue| issue.code == "missing_command"));
}

#[test]
fn build_args_cobre_flags_posicionais_default_e_erros() {
    let cli = CliInterface {
        args: vec![
            ArgSpec {
                name: "texto".into(),
                flag: Some("--texto".into()),
                kind: ArgKind::String,
                required: true,
                default: None,
                description: None,
            },
            ArgSpec {
                name: "nome".into(),
                flag: None,
                kind: ArgKind::String,
                required: false,
                default: Some(ArgValue::String("mundo".into())),
                description: None,
            },
            ArgSpec {
                name: "maiusculas".into(),
                flag: Some("--maiusculas".into()),
                kind: ArgKind::Boolean,
                required: false,
                default: Some(ArgValue::Bool(true)),
                description: None,
            },
        ],
    };
    let mut values = BTreeMap::new();
    values.insert("texto".into(), ArgValue::String("ola mundo".into()));
    assert_eq!(
        build_cli_args(&cli, &values).unwrap(),
        vec!["--texto", "ola mundo", "mundo", "--maiusculas"]
    );
    values.remove("texto");
    assert_eq!(
        build_cli_args(&cli, &values).unwrap_err().code(),
        "invalid_args"
    );
}

#[test]
fn validate_argv_rejeita_tamanho_e_nul() {
    assert!(validate_argv(&[]).is_err());
    assert!(validate_argv(&["ok".into(), "valor".into()]).is_ok());
    assert!(validate_argv(&["bad\0".into()]).is_err());
}

fn parse_issues(
    mut mutate: impl FnMut(&mut serde_json::Value),
    folder: &str,
) -> Vec<jysnexus_core::model::ToolIssue> {
    let mut value = valid_manifest();
    mutate(&mut value);
    parse_manifest(&serde_json::to_vec(&value).unwrap(), folder).unwrap_err()
}

#[test]
fn aceita_bom_e_retorna_multiplos_erros() {
    let mut bytes = vec![0xef, 0xbb, 0xbf];
    bytes.extend_from_slice(br#"{"schemaVersion":1,"id":"exemplo-teste","name":"Exemplo","description":"Descricao","version":"1.0.0","category":"exemplos","users":["human"],"requirements":[],"commands":{},"permissions":[],"interfaces":{"bad":{}}}"#);
    let issues = parse_manifest(&bytes, "exemplo-teste").unwrap_err();
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));

    let mut invalid = valid_manifest();
    invalid["name"] = serde_json::json!(5);
    invalid["category"] = serde_json::json!("Categoria_Invalida");
    let issues =
        parse_manifest(&serde_json::to_vec(&invalid).unwrap(), "exemplo-teste").unwrap_err();
    assert!(issues.len() >= 2);
}

#[test]
fn cobre_erros_de_limite_tamanho_utf8_syntax_e_schema() {
    let huge = vec![b' '; jysnexus_core::manifest::MAX_MANIFEST_BYTES + 1];
    assert!(parse_manifest(&huge, "exemplo-teste")
        .unwrap_err()
        .iter()
        .any(|issue| issue.code == "manifest_too_large"));
    assert!(parse_manifest(&[0xff], "exemplo-teste")
        .unwrap_err()
        .iter()
        .any(|issue| issue.code == "invalid_json"));
    assert!(parse_manifest(br"{", "exemplo-teste")
        .unwrap_err()
        .iter()
        .any(|issue| issue.code == "invalid_json"));

    let issues = parse_issues(
        |value| {
            value.as_object_mut().unwrap().remove("name");
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));

    let issues = parse_issues(
        |value| {
            value["unknown"] = serde_json::json!(true);
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));

    let issues = parse_issues(
        |value| {
            value["permissions"] = serde_json::json!(["network", "network"]);
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));

    let issues = parse_issues(
        |value| {
            value["version"] = serde_json::json!("1.2");
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));

    let issues = parse_issues(
        |value| {
            value["category"] = serde_json::json!("Categoria");
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));

    let issues = parse_issues(
        |value| {
            value["users"] = serde_json::json!([]);
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));

    let issues = parse_issues(
        |value| {
            value["users"] = serde_json::json!(["human", "human"]);
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "schema_error"));
}

#[test]
fn cobre_schema_version_mismatch_e_id_mismatch() {
    let issues = parse_issues(
        |value| value["schemaVersion"] = serde_json::json!(2),
        "exemplo-teste",
    );
    assert!(issues
        .iter()
        .any(|issue| issue.code == "unsupported_schema_version"));

    let issues = parse_issues(|_| {}, "pasta-diferente");
    assert!(issues.iter().any(|issue| issue.code == "id_mismatch"));
}

#[test]
fn cobre_caminhos_invalidos_e_interfaces_comandos() {
    for entry in ["../x", "/x", "x\\y", "C:/x", "./x", "a/./b"] {
        let issues = parse_issues(
            |value| {
                value["interfaces"] = serde_json::json!({"app": {"entry": entry}});
            },
            "exemplo-teste",
        );
        assert!(
            issues.iter().any(|issue| issue.code == "invalid_path"),
            "{entry}"
        );
    }

    let issues = parse_issues(
        |value| {
            value["interfaces"] = serde_json::json!({"skill": {"entry": "../SKILL.md"}});
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "invalid_path"));

    let issues = parse_issues(
        |value| {
            value["commands"] = serde_json::json!({"windows": {"run": ["python"], "cwd": "../x"}});
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "invalid_path"));

    let issues = parse_issues(
        |value| {
            value["interfaces"] = serde_json::json!({"cli": {"args": []}});
            value["commands"] = serde_json::json!({"windows": {"mcp": ["python"]}});
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "missing_command"));

    let issues = parse_issues(
        |value| {
            value["interfaces"] = serde_json::json!({"mcp": {"transport": "stdio"}});
            value["commands"] = serde_json::json!({});
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "missing_command"));
}

#[test]
fn cobre_invalid_cli_arg_e_metadados_de_argumento() {
    let duplicate_args = serde_json::json!({"cli":{"args":[
        {"name":"dup","flag":"--x","kind":"string"},
        {"name":"dup","flag":"--x","kind":"string"}
    ]}});
    let issues = parse_issues(
        |value| {
            value["interfaces"] = duplicate_args.clone();
            value["commands"] = serde_json::json!({"windows":{"run":["python"]}});
        },
        "exemplo-teste",
    );
    assert!(issues.iter().any(|issue| issue.code == "invalid_cli_arg"));

    let invalid_args = serde_json::json!({"cli":{"args":[
        {"name":"bad name","kind":"string"},
        {"name":"ok","flag":"bad!","required":true,"default":"x"},
        {"name":"bool","kind":"boolean","flag":"-b","default":"sim"},
        {"name":"pos","kind":"boolean"}
    ]}});
    let issues = parse_issues(
        |value| {
            value["interfaces"] = invalid_args.clone();
            value["commands"] = serde_json::json!({"windows":{"run":["python"]}});
        },
        "exemplo-teste",
    );
    assert_eq!(
        issues
            .iter()
            .filter(|issue| issue.code == "invalid_cli_arg")
            .count()
            >= 2,
        true
    );
}

#[test]
fn build_args_cobre_vazio_defaults_tipos_posicional_e_nul() {
    let cli = CliInterface {
        args: vec![
            ArgSpec {
                name: "vazio".into(),
                flag: Some("--vazio".into()),
                kind: ArgKind::String,
                required: false,
                default: None,
                description: None,
            },
            ArgSpec {
                name: "pos".into(),
                flag: None,
                kind: ArgKind::String,
                required: false,
                default: Some(ArgValue::String("a;b $x".into())),
                description: None,
            },
        ],
    };
    let mut values = BTreeMap::new();
    values.insert("vazio".into(), ArgValue::String(String::new()));
    assert_eq!(build_cli_args(&cli, &values).unwrap(), vec!["a;b $x"]);

    let bool_pos = CliInterface {
        args: vec![ArgSpec {
            name: "pos".into(),
            flag: None,
            kind: ArgKind::Boolean,
            required: false,
            default: None,
            description: None,
        }],
    };
    assert_eq!(
        build_cli_args(&bool_pos, &BTreeMap::new())
            .unwrap_err()
            .code(),
        "invalid_args"
    );

    let string_arg = CliInterface {
        args: vec![ArgSpec {
            name: "x".into(),
            flag: Some("--x".into()),
            kind: ArgKind::String,
            required: false,
            default: None,
            description: None,
        }],
    };
    let mut wrong = BTreeMap::new();
    wrong.insert("x".into(), ArgValue::Bool(true));
    assert_eq!(
        build_cli_args(&string_arg, &wrong).unwrap_err().code(),
        "invalid_args"
    );

    let bool_arg = CliInterface {
        args: vec![ArgSpec {
            name: "x".into(),
            flag: Some("--x".into()),
            kind: ArgKind::Boolean,
            required: false,
            default: None,
            description: None,
        }],
    };
    wrong.clear();
    wrong.insert("x".into(), ArgValue::String("true".into()));
    assert_eq!(
        build_cli_args(&bool_arg, &wrong).unwrap_err().code(),
        "invalid_args"
    );

    wrong.clear();
    wrong.insert("x".into(), ArgValue::String("bad\0value".into()));
    assert_eq!(
        build_cli_args(&string_arg, &wrong).unwrap_err().code(),
        "invalid_args"
    );
}

#[test]
fn fingerprint_e_estavel_por_ordem_e_muda_por_campo() {
    let first = parse_manifest(
        &serde_json::to_vec(&valid_manifest()).unwrap(),
        "exemplo-teste",
    )
    .unwrap();
    let reordered = r#"{"interfaces":{"cli":{"args":[]}},"permissions":[],"commands":{"windows":{"cwd":".","run":["python","main.py"]}},"requirements":[],"users":["human"],"category":"exemplos","version":"1.0.0","description":"Descrição","name":"Exemplo","id":"exemplo-teste","schemaVersion":1}"#.as_bytes();
    let second = parse_manifest(reordered, "exemplo-teste").unwrap();
    assert_eq!(
        fingerprint_manifest(&first).unwrap(),
        fingerprint_manifest(&second).unwrap()
    );

    let mut changed = valid_manifest();
    changed["description"] = serde_json::json!("Outra descrição");
    let changed = parse_manifest(&serde_json::to_vec(&changed).unwrap(), "exemplo-teste").unwrap();
    assert_ne!(
        fingerprint_manifest(&first).unwrap(),
        fingerprint_manifest(&changed).unwrap()
    );
}
