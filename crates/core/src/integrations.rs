//! Integrações com agentes (T3): MCP e skills para OpenCode e GitHub Copilot.
//! Contrato: `docs/arquitetura.md` §8.

use crate::error::{CoreError, Result};
use crate::model::{ActivationStatus, Agent, IntegrationKind, Tool};
use crate::state::Store;
use std::path::Path;

/// Lista o estado das 4 combinações agente × recurso para a ferramenta.
pub fn list_activations(
    _store: &Store,
    _workspace_dir: &Path,
    _tool: &Tool,
) -> Result<Vec<ActivationStatus>> {
    Err(CoreError::Internal("integrations::list_activations não implementado (T3)".into()))
}

/// Ativa/atualiza ou desativa uma integração seguindo o merge seguro com ledger.
///
/// Requer `agent` em `tool.users`, interface correspondente e (para MCP) comando resolvido
/// para o SO atual. Nunca sobrescreve configuração alheia ou modificada.
pub fn set_activation(
    _store: &Store,
    _workspace_dir: &Path,
    _tool: &Tool,
    _agent: Agent,
    _kind: IntegrationKind,
    _enabled: bool,
) -> Result<ActivationStatus> {
    Err(CoreError::Internal("integrations::set_activation não implementado (T3)".into()))
}
