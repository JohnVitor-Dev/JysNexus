//! Varredura de `tools/` e leitura de documentação (T1). Contrato: `docs/arquitetura.md` §4.

use crate::error::{CoreError, Result};
use crate::model::{ToolDoc, ToolSnapshot};
use std::path::Path;

/// Limite da documentação Markdown lida por ferramenta (README/SKILL).
pub const MAX_DOC_BYTES: usize = 512 * 1024;

/// Varre os filhos diretos de `tools_dir` e devolve ferramentas válidas + todos os problemas.
///
/// Nunca entra em pânico por causa de manifestos inválidos ou erros de leitura.
pub fn scan_tools(_tools_dir: &Path) -> ToolSnapshot {
    unimplemented!("T1: scan_tools")
}

/// Hash estável do snapshot para o watcher suprimir eventos redundantes.
pub fn snapshot_fingerprint(_snapshot: &ToolSnapshot) -> String {
    unimplemented!("T1: snapshot_fingerprint")
}

/// Lê a documentação de uma ferramenta: `README.md`, senão `SKILL.md`, senão um resumo gerado.
pub fn load_tool_doc(_tools_dir: &Path, _tool_id: &str) -> Result<ToolDoc> {
    Err(CoreError::Internal("discovery::load_tool_doc não implementado (T1)".into()))
}
