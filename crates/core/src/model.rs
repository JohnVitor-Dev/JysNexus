//! Tipos do domínio compartilhados pelo core, pela casca Tauri e (via serialização) pela UI.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// Enums básicos
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UserType {
    Human,
    Agent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolType {
    App,
    Cli,
    Mcp,
    Skill,
    Other,
}

impl ToolType {
    pub const ALL: [ToolType; 5] = [
        ToolType::App,
        ToolType::Cli,
        ToolType::Mcp,
        ToolType::Skill,
        ToolType::Other,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ToolType::App => "app",
            ToolType::Cli => "cli",
            ToolType::Mcp => "mcp",
            ToolType::Skill => "skill",
            ToolType::Other => "other",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ToolType::App => "App",
            ToolType::Cli => "CLI",
            ToolType::Mcp => "MCP",
            ToolType::Skill => "Skill",
            ToolType::Other => "Outro",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolStatus {
    Idea,
    #[default]
    Development,
    Ready,
    Archived,
}

impl ToolStatus {
    pub const ALL: [ToolStatus; 4] = [
        ToolStatus::Idea,
        ToolStatus::Development,
        ToolStatus::Ready,
        ToolStatus::Archived,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ToolStatus::Idea => "Ideia",
            ToolStatus::Development => "Em desenvolvimento",
            ToolStatus::Ready => "Pronta",
            ToolStatus::Archived => "Arquivada",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolSource {
    Workspace,
    Watched,
    Internal,
    External,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionKind {
    Open,
    Run,
    Install,
}

impl ActionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ActionKind::Open => "open",
            ActionKind::Run => "run",
            ActionKind::Install => "install",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "open" => Some(ActionKind::Open),
            "run" => Some(ActionKind::Run),
            "install" => Some(ActionKind::Install),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Opencode,
    Copilot,
    Cursor,
    Claude,
    Agents,
}

impl Agent {
    pub const ALL: [Agent; 5] = [
        Agent::Opencode,
        Agent::Copilot,
        Agent::Cursor,
        Agent::Claude,
        Agent::Agents,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Agent::Opencode => "opencode",
            Agent::Copilot => "copilot",
            Agent::Cursor => "cursor",
            Agent::Claude => "claude",
            Agent::Agents => "agents",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IntegrationKind {
    Mcp,
    Skill,
}

impl IntegrationKind {
    pub const ALL: [IntegrationKind; 2] = [IntegrationKind::Mcp, IntegrationKind::Skill];

    pub fn id(self) -> &'static str {
        match self {
            IntegrationKind::Mcp => "mcp",
            IntegrationKind::Skill => "skill",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetOs {
    Windows,
    Linux,
}

impl TargetOs {
    /// SO atual, ou `None` em plataformas não suportadas nativamente.
    pub fn current() -> Option<Self> {
        #[cfg(target_os = "windows")]
        {
            Some(TargetOs::Windows)
        }
        #[cfg(target_os = "linux")]
        {
            Some(TargetOs::Linux)
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            None
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            TargetOs::Windows => "windows",
            TargetOs::Linux => "linux",
        }
    }
}

// ---------------------------------------------------------------------------
// Ficha informativa (jys.json v2)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAction {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunAction {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub command: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallAction {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpAction {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillAction {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolActions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<OpenAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<RunAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install: Option<InstallAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp: Option<McpAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<SkillAction>,
}

/// Ficha informativa (`jys.json` v2 ou ficha externa salva em `catalog.json`).
///
/// Apenas `id`, `name` e `type` são obrigatórios; campos desconhecidos são permitidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCard {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub tool_type: ToolType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<ToolStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users: Option<Vec<UserType>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actions: Option<ToolActions>,
}

impl ToolCard {
    /// Remove o campo legado `category` após mesclar seu valor (se não vazio) em `tags`,
    /// evitando duplicatas sem diferenciar maiúsculas/minúsculas.
    /// Retorna `true` se o campo `category` estava presente e foi removido.
    pub fn normalize_legacy_category(&mut self) -> bool {
        let Some(cat) = self.category.take() else {
            return false;
        };
        let merged = merge_legacy_category_into_tags(self.tags.as_deref(), Some(&cat));
        if !merged.is_empty() || self.tags.is_some() {
            self.tags = Some(merged);
        }
        true
    }
}

/// Mescla um valor legado de `category` na lista de `tags`, preservando tags existentes
/// (ordem e capitalização originais) e evitando duplicatas sem diferenciar maiúsculas/minúsculas.
pub fn merge_legacy_category_into_tags(tags: Option<&[String]>, category: Option<&str>) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    if let Some(existing) = tags {
        for raw in existing {
            let tag = raw.trim();
            if tag.is_empty() {
                continue;
            }
            if seen.insert(tag.to_lowercase()) {
                out.push(tag.to_string());
            }
        }
    }
    if let Some(raw_cat) = category {
        let cat = raw_cat.trim();
        if !cat.is_empty() && seen.insert(cat.to_lowercase()) {
            out.push(cat.to_string());
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Catálogo / problemas / inspeção
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IssueSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolIssue {
    pub severity: IssueSeverity,
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub tool_id: Option<String>,
    /// Caminho da ferramenta ou arquivo relacionado.
    #[serde(default)]
    pub path: Option<String>,
    /// Caminho JSON do campo problemático (ex.: `$.actions.run.command`).
    #[serde(default)]
    pub json_path: Option<String>,
}

impl ToolIssue {
    pub fn error(
        code: impl Into<String>,
        message: impl Into<String>,
        tool_id: Option<String>,
        path: Option<String>,
        json_path: Option<String>,
    ) -> Self {
        Self {
            severity: IssueSeverity::Error,
            code: code.into(),
            message: message.into(),
            tool_id,
            path,
            json_path,
        }
    }

    pub fn warning(
        code: impl Into<String>,
        message: impl Into<String>,
        tool_id: Option<String>,
        path: Option<String>,
        json_path: Option<String>,
    ) -> Self {
        Self {
            severity: IssueSeverity::Warning,
            code: code.into(),
            message: message.into(),
            tool_id,
            path,
            json_path,
        }
    }
}

/// Ferramenta catalogada (descoberta em `tools/` ou registrada em `catalog.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub tool_type: ToolType,
    pub description: String,
    pub version: String,
    pub status: ToolStatus,
    pub category: String,
    pub tags: Vec<String>,
    pub users: Vec<UserType>,
    pub link: Option<String>,
    pub notes: String,
    pub actions: ToolActions,
    /// Ficha completa (v2 normalizada).
    pub card: ToolCard,
    /// Pasta absoluta da ferramenta.
    pub dir: PathBuf,
    pub source: ToolSource,
    pub path_exists: bool,
    /// Avisos não impeditivos desta ferramenta.
    #[serde(default)]
    pub warnings: Vec<ToolIssue>,
}

impl Tool {
    /// Constrói um `Tool` normalizando os campos opcionais da ficha `ToolCard`.
    pub fn from_card(
        card: ToolCard,
        dir: PathBuf,
        source: ToolSource,
        path_exists: bool,
        warnings: Vec<ToolIssue>,
    ) -> Self {
        let tags = merge_legacy_category_into_tags(card.tags.as_deref(), card.category.as_deref());
        Self {
            id: card.id.clone(),
            name: card.name.clone(),
            tool_type: card.tool_type,
            description: card.description.clone().unwrap_or_default(),
            version: card.version.clone().unwrap_or_default(),
            status: card.status.unwrap_or_default(),
            category: card.category.clone().unwrap_or_default(),
            tags,
            users: card.users.clone().unwrap_or_default(),
            link: card.link.clone(),
            notes: card.notes.clone().unwrap_or_default(),
            actions: card.actions.clone().unwrap_or_default(),
            card,
            dir,
            source,
            path_exists,
            warnings,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSnapshot {
    pub tools: Vec<Tool>,
    /// Todos os problemas (erros de fichas inválidas + avisos de ferramentas catalogadas).
    pub issues: Vec<ToolIssue>,
    pub scanned_at: String,
    pub tools_dir: PathBuf,
}

impl ToolSnapshot {
    pub fn empty(tools_dir: PathBuf) -> Self {
        Self {
            tools: Vec::new(),
            issues: Vec::new(),
            scanned_at: String::new(),
            tools_dir,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocSource {
    Readme,
    Skill,
    Notes,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDoc {
    pub tool_id: String,
    pub source: DocSource,
    pub content: String,
}

/// Resultado da inspeção somente-leitura de uma pasta antes de adicionar ao catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderInspection {
    pub path: PathBuf,
    pub folder_name: String,
    pub exists: bool,
    pub has_manifest: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_error: Option<String>,
    pub has_readme: bool,
    pub has_skill_md: bool,
    pub suggested_card: ToolCard,
}

fn default_true() -> bool {
    true
}

/// Dados enviados pela UI para adicionar uma ferramenta ao catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddToolInput {
    pub path: PathBuf,
    pub card: ToolCard,
    #[serde(default = "default_true")]
    pub use_internal_manifest: bool,
}

// ---------------------------------------------------------------------------
// Execução
// ---------------------------------------------------------------------------

/// Comando pronto para spawn: `program` é absoluto e `cwd` é absoluto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedCommand {
    pub program: String,
    /// Argumentos após `argv[0]`.
    pub args: Vec<String>,
    pub cwd: String,
}

impl ResolvedCommand {
    /// `[program, args...]`.
    pub fn argv(&self) -> Vec<String> {
        let mut out = Vec::with_capacity(self.args.len() + 1);
        out.push(self.program.clone());
        out.extend(self.args.iter().cloned());
        out
    }

    /// Representação textual apenas para exibição/histórico (não é executada por shell).
    pub fn display(&self) -> String {
        let mut parts = Vec::with_capacity(self.args.len() + 1);
        for token in &self.args {
            if token.is_empty() || token.chars().any(|c| c.is_whitespace() || c == '"') {
                parts.push(format!("\"{}\"", token.replace('"', "\\\"")));
            } else {
                parts.push(token.clone());
            }
        }
        format!("{} {}", self.program, parts.join(" "))
            .trim_end()
            .to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunActionRequest {
    pub tool_id: String,
    pub action: ActionKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args_override: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunStatus {
    Running,
    Exited,
    Failed,
    Stopped,
    Interrupted,
}

impl RunStatus {
    pub fn is_terminal(self) -> bool {
        !matches!(self, RunStatus::Running)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            RunStatus::Running => "running",
            RunStatus::Exited => "exited",
            RunStatus::Failed => "failed",
            RunStatus::Stopped => "stopped",
            RunStatus::Interrupted => "interrupted",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "running" => Some(RunStatus::Running),
            "exited" => Some(RunStatus::Exited),
            "failed" => Some(RunStatus::Failed),
            "stopped" => Some(RunStatus::Stopped),
            "interrupted" => Some(RunStatus::Interrupted),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRecord {
    pub id: String,
    pub tool_id: String,
    pub action: ActionKind,
    pub command: ResolvedCommand,
    pub status: RunStatus,
    pub exit_code: Option<i32>,
    pub started_at: String,
    pub ended_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogStream {
    Stdout,
    Stderr,
    System,
}

impl LogStream {
    pub fn as_str(self) -> &'static str {
        match self {
            LogStream::Stdout => "stdout",
            LogStream::Stderr => "stderr",
            LogStream::System => "system",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "stdout" => Some(LogStream::Stdout),
            "stderr" => Some(LogStream::Stderr),
            "system" => Some(LogStream::System),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunLogEntry {
    pub run_id: String,
    pub seq: u64,
    pub stream: LogStream,
    pub text: String,
    pub ts: String,
}

// ---------------------------------------------------------------------------
// Integrações
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivationState {
    Active,
    Inactive,
    Modified,
    Conflict,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivationStatus {
    pub agent: Agent,
    pub kind: IntegrationKind,
    pub state: ActivationState,
    /// `true` se a ferramenta oferece a ação/tipo correspondente para este agente.
    pub available: bool,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub target_path: Option<String>,
    #[serde(default)]
    pub entry_key: Option<String>,
    #[serde(default)]
    pub snippet: Option<String>,
}

/// Registro do ledger de integrações (o que o JysNexus instalou).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationRecord {
    pub agent: Agent,
    pub kind: IntegrationKind,
    pub tool_id: String,
    pub target_path: String,
    pub entry_key: String,
    pub installed_fingerprint: String,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// Configuração e eventos
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct CoreConfig {
    /// Raiz do workspace: contém `.jysnexus/` e recebe os artefatos de integração.
    pub workspace_dir: PathBuf,
    /// Normalmente `workspace_dir/tools` (auto-descoberta opcional).
    pub tools_dir: PathBuf,
    /// Diretório de dados do app (`jysnexus.db` e `catalog.json`).
    pub data_dir: PathBuf,
    /// Diretório do Catálogo Oficial do autor (`tools/catalog.json` + pastas por categoria).
    pub official_tools_dir: Option<PathBuf>,
}

// ---------------------------------------------------------------------------
// Catálogo Oficial, Integrações globais, Lote e Backup (v0.2.0)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialCategory {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialCatalogItem {
    pub relative_path: String,
    pub category: String,
    #[serde(default)]
    pub featured: bool,
    pub card: ToolCard,
    pub installed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_version: Option<String>,
    #[serde(default)]
    pub update_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationWorkspaceView {
    pub current: PathBuf,
    pub default_workspace: PathBuf,
    pub is_custom: bool,
    pub exists: bool,
    pub recent: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveOrphanIntegrationInput {
    pub tool_id: String,
    pub agent: Agent,
    pub kind: IntegrationKind,
    pub target_path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialCatalogView {
    pub available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_dir: Option<String>,
    pub categories: Vec<OfficialCategory>,
    pub items: Vec<OfficialCatalogItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOfficialToolInput {
    pub tool_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_parent_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolActivationSummary {
    pub tool_id: String,
    pub tool_name: String,
    #[serde(rename = "type")]
    pub tool_type: ToolType,
    pub in_catalog: bool,
    pub activations: Vec<ActivationStatus>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchInspection {
    pub root_path: PathBuf,
    pub exists: bool,
    pub candidates: Vec<FolderInspection>,
    pub skipped_existing: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackupImportMode {
    Merge,
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
    pub exported_at: Option<String>,
    pub app_version: Option<String>,
    pub catalog_entries: usize,
    pub watched_folders: usize,
    pub collections: usize,
    pub organized_tools: usize,
    pub missing_paths_on_host: usize,
    pub conflicting_tool_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupImportResult {
    pub added_tools: usize,
    pub skipped_tools: usize,
    pub added_watched_folders: usize,
    pub merged_collections: usize,
    pub warnings: Vec<String>,
}

/// Eventos emitidos pelo core; a casca Tauri (ou um servidor futuro) decide como entregá-los.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CoreEvent {
    ToolsChanged {
        snapshot: ToolSnapshot,
    },
    RunLog {
        entry: RunLogEntry,
    },
    RunStatus {
        run: RunRecord,
    },
    OrganizationChanged {
        organization: crate::organization::OrganizationView,
    },
}

/// Entrada de ferramenta recente (armazenada no SQLite).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentTool {
    pub tool_id: String,
    pub opened_at: String,
}
