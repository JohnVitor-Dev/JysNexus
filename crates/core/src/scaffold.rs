//! Criação de ferramentas a partir de templates embutidos (T3). Contrato: `docs/arquitetura.md` §9.

use crate::error::{CoreError, Result};
use crate::model::{ScaffoldResult, ScaffoldSpec};
use std::path::Path;

/// Cria `tools_dir/<spec.id>` a partir do template, sem sobrescrever pasta existente.
///
/// Valida o id, renderiza os arquivos, valida o manifesto gerado, cria em diretório temporário
/// dentro de `tools_dir` e renomeia ao final; em erro, remove o temporário.
pub fn scaffold_tool(_tools_dir: &Path, _spec: &ScaffoldSpec) -> Result<ScaffoldResult> {
    Err(CoreError::Internal("scaffold::scaffold_tool não implementado (T3)".into()))
}
