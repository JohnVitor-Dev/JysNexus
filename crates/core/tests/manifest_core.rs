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
