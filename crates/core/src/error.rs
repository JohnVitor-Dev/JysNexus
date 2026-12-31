//! Erros estáveis do core. `CoreError::code()` é o contrato usado pela UI e pelos testes.

use serde::ser::{Serialize, SerializeStruct, Serializer};

/// Erro do núcleo do JysNexus. A serialização para a UI é `{ "code": "...", "message": "..." }`.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("erro de I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("erro de banco de dados: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),

    #[error("ferramenta não encontrada: {0}")]
    ToolNotFound(String),

    #[error("manifesto inválido: {0}")]
    InvalidManifest(String),

    #[error("não há comando disponível para este sistema operacional ou interface: {0}")]
    UnsupportedOs(String),

    #[error("comando indisponível: {0}")]
    CommandUnavailable(String),

    #[error("já existe uma execução ativa para a ferramenta: {0}")]
    AlreadyRunning(String),

    #[error("limite de execuções ativas atingido ({0})")]
    TooManyRuns(usize),

    #[error("execução não encontrada: {0}")]
    RunNotFound(String),

    #[error("diretório de trabalho inválido: {0}")]
    CwdInvalid(String),

    #[error("programa não encontrado: {0}")]
    ProgramNotFound(String),

    #[error("programa não executável: {0}")]
    ProgramNotExecutable(String),

    #[error("programa escapa da pasta da ferramenta: {0}")]
    ProgramEscapesTool(String),

    #[error("argumento inválido: {0}")]
    InvalidArgs(String),

    #[error("ativação não permitida: {0}")]
    ActivationNotAllowed(String),

    #[error("conflito de integração: {0}")]
    IntegrationConflict(String),

    #[error("conflito de organização: {0}")]
    OrganizationConflict(String),

    #[error("configuração inválida: {0}")]
    InvalidConfig(String),

    #[error("já existe uma pasta com este id: {0}")]
    AlreadyExists(String),

    #[error("template inválido: {0}")]
    InvalidTemplate(String),

    #[error("erro de estado: {0}")]
    State(String),

    #[error("erro interno: {0}")]
    Internal(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

impl CoreError {
    /// Código estável, em snake_case, para programação e testes.
    pub fn code(&self) -> &'static str {
        match self {
            CoreError::Io(_) => "io",
            CoreError::Database(_) => "database",
            CoreError::Json(_) => "json",
            CoreError::ToolNotFound(_) => "tool_not_found",
            CoreError::InvalidManifest(_) => "invalid_manifest",
            CoreError::UnsupportedOs(_) => "unsupported_os",
            CoreError::CommandUnavailable(_) => "command_unavailable",
            CoreError::AlreadyRunning(_) => "already_running",
            CoreError::TooManyRuns(_) => "too_many_runs",
            CoreError::RunNotFound(_) => "run_not_found",
            CoreError::CwdInvalid(_) => "cwd_invalid",
            CoreError::ProgramNotFound(_) => "program_not_found",
            CoreError::ProgramNotExecutable(_) => "program_not_executable",
            CoreError::ProgramEscapesTool(_) => "program_escapes_tool",
            CoreError::InvalidArgs(_) => "invalid_args",
            CoreError::ActivationNotAllowed(_) => "activation_not_allowed",
            CoreError::IntegrationConflict(_) => "integration_conflict",
            CoreError::OrganizationConflict(_) => "organization_conflict",
            CoreError::InvalidConfig(_) => "invalid_config",
            CoreError::AlreadyExists(_) => "already_exists",
            CoreError::InvalidTemplate(_) => "invalid_template",
            CoreError::State(_) => "state",
            CoreError::Internal(_) => "internal",
        }
    }
}

impl Serialize for CoreError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("CoreError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}
