//! Parse e validação do `jys.json` (T1). Contrato: `docs/jys-json.md` e `docs/jys.schema.json`.

use crate::error::{CoreError, Result};
use crate::model::{ArgValue, CliInterface, Manifest, ToolIssue};
use std::collections::BTreeMap;

/// Limite do arquivo `jys.json` em bytes.
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;

/// Parse + validação completa do manifesto.
///
/// Retorna todos os erros encontrados (nunca apenas o primeiro). Warnings de runtime
/// (arquivos ausentes, SO atual) são responsabilidade de `discovery`.
pub fn parse_manifest(_bytes: &[u8], _folder_name: &str) -> std::result::Result<Manifest, Vec<ToolIssue>> {
    unimplemented!("T1: parse_manifest")
}

/// JSON canônico usado para o fingerprint (serialização determinística do manifesto validado).
pub fn canonical_manifest_json(_manifest: &Manifest) -> Result<String> {
    unimplemented!("T1: canonical_manifest_json")
}

/// SHA-256 em hex minúsculo do JSON canônico do manifesto.
pub fn fingerprint_manifest(_manifest: &Manifest) -> Result<String> {
    unimplemented!("T1: fingerprint_manifest")
}

/// Monta os argumentos adicionais da interface CLI a partir dos valores do formulário.
///
/// Regras em `docs/jys-json.md` (flags, posicionais, defaults, obrigatórios, booleanos).
pub fn build_cli_args(_cli: &CliInterface, _values: &BTreeMap<String, ArgValue>) -> Result<Vec<String>> {
    unimplemented!("T1: build_cli_args")
}

/// Validação estrutural/comportamental de um `argv` de comando (sem resolver o executável).
pub fn validate_argv(_argv: &[String]) -> std::result::Result<(), CoreError> {
    unimplemented!("T1: validate_argv")
}
