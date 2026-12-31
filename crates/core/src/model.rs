//! Tipos do domínio compartilhados pelo core, pela casca Tauri e (via serialização) pela UI.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
pub enum InterfaceKind {
    App,
    Cli,
    Mcp,
    Skill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Opencode,
    Copilot,
}

impl Agent {
    pub const ALL: [Agent; 2] = [Agent::Opencode, Agent::Copilot];

    pub fn id(self) -> &'static str {
        match self {
            Agent::Opencode => "opencode",
            Agent::Copilot => "copilot",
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
    /// SO atual, ou `None` em plataformas não suportadas nativamente na v1.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Permission {
    #[serde(rename = "filesystem:read")]
    FilesystemRead,
    #[serde(rename = "filesystem:write")]
    FilesystemWrite,
    #[serde(rename = "network")]
    Network,
    #[serde(rename = "process:spawn")]
    ProcessSpawn,
    #[serde(rename = "environment:read")]
    EnvironmentRead,
    #[serde(rename = "clipboard")]
    Clipboard,
}

impl Permission {
    pub const ALL: [Permission; 6] = [
        Permission::FilesystemRead,
        Permission::FilesystemWrite,
        Permission::Network,
        Permission::ProcessSpawn,
        Permission::EnvironmentRead,
        Permission::Clipboard,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Permission::FilesystemRead => "filesystem:read",
            Permission::FilesystemWrite => "filesystem:write",
            Permission::Network => "network",
            Permission::ProcessSpawn => "process:spawn",
            Permission::EnvironmentRead => "environment:read",
            Permission::Clipboard => "clipboard",
        }
    }
}

// ---------------------------------------------------------------------------
// Manifesto
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub category: String,
    pub users: Vec<UserType>,
    #[serde(default)]
    pub requirements: Vec<String>,
    #[serde(default)]
    pub commands: Commands,
    #[serde(default)]
    pub permissions: Vec<Permission>,
    pub interfaces: Interfaces,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub struct Commands {
    #[serde(default)]
    pub windows: Option<OsCommands>,
    #[serde(default)]
    pub linux: Option<OsCommands>,
}

impl Commands {
    pub fn for_os(&self, os: TargetOs) -> Option<&OsCommands> {
        match os {
            TargetOs::Windows => self.windows.as_ref(),
            TargetOs::Linux => self.linux.as_ref(),
        }
    }

    /// `true` se existe `run` em pelo menos um SO.
    pub fn has_run(&self) -> bool {
        [self.windows.as_ref(), self.linux.as_ref()]
            .into_iter()
            .flatten()
            .any(|c| c.run.as_ref().is_some_and(|v| !v.is_empty()))
    }

    /// `true` se existe comando MCP efetivo (`mcp` ou `run`) em pelo menos um SO.
    pub fn has_effective_mcp(&self) -> bool {
        [self.windows.as_ref(), self.linux.as_ref()]
            .into_iter()
            .flatten()
            .any(|c| c.mcp_or_run().is_some())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub struct OsCommands {
    #[serde(default)]
    pub run: Option<Vec<String>>,
    #[serde(default)]
    pub mcp: Option<Vec<String>>,
    #[serde(default)]
    pub cwd: Option<String>,
}

impl OsCommands {
    pub fn run_command(&self) -> Option<&[String]> {
        self.run.as_deref()
    }

    pub fn mcp_or_run(&self) -> Option<&[String]> {
        self.mcp.as_deref().or(self.run.as_deref())
    }

    pub fn cwd_or_dot(&self) -> &str {
        self.cwd.as_deref().unwrap_or(".")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub struct Interfaces {
    #[serde(default)]
    pub app: Option<AppInterface>,
    #[serde(default)]
    pub cli: Option<CliInterface>,
    #[serde(default)]
    pub mcp: Option<McpInterface>,
    #[serde(default)]
    pub skill: Option<SkillInterface>,
}

impl Interfaces {
    /// Interfaces presentes, na ordem canônica App, CLI, MCP, Skill.
    pub fn kinds(&self) -> Vec<InterfaceKind> {
        let mut out = Vec::new();
        if self.app.is_some() {
            out.push(InterfaceKind::App);
        }
        if self.cli.is_some() {
            out.push(InterfaceKind::Cli);
        }
        if self.mcp.is_some() {
            out.push(InterfaceKind::Mcp);
        }
        if self.skill.is_some() {
            out.push(InterfaceKind::Skill);
        }
        out
    }

    pub fn has(&self, kind: InterfaceKind) -> bool {
        match kind {
            InterfaceKind::App => self.app.is_some(),
            InterfaceKind::Cli => self.cli.is_some(),
            InterfaceKind::Mcp => self.mcp.is_some(),
            InterfaceKind::Skill => self.skill.is_some(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppInterface {
    pub entry: String,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CliInterface {
    #[serde(default)]
    pub args: Vec<ArgSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArgSpec {
    pub name: String,
    #[serde(default)]
    pub flag: Option<String>,
    #[serde(default)]
    pub kind: ArgKind,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<ArgValue>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArgKind {
    #[default]
    String,
    Boolean,
}

/// Valor de argumento CLI: string para `kind=string`, booleano para `kind=boolean`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgValue {
    String(String),
    Bool(bool),
}

impl ArgValue {
    pub fn as_string(&self) -> Option<&str> {
        match self {
            ArgValue::String(s) => Some(s),
            ArgValue::Bool(_) => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ArgValue::Bool(b) => Some(*b),
            ArgValue::String(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct McpInterface {
    pub transport: McpTransport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum McpTransport {
    Stdio,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkillInterface {
    pub entry: String,
}

// ---------------------------------------------------------------------------
// Catálogo / problemas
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
    /// Caminho relativo ao workspace (ex.: `tools/foo/jys.json` ou `tools/foo`).
    #[serde(default)]
    pub path: Option<String>,
    /// Caminho JSON do campo problemático (ex.: `$.interfaces.cli.args[0].flag`).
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

/// Ferramenta válida descoberta em `tools/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub category: String,
    pub users: Vec<UserType>,
    pub requirements: Vec<String>,
    pub commands: Commands,
    pub permissions: Vec<Permission>,
    pub interfaces: Interfaces,
    /// Manifesto completo validado (inclui `schemaVersion`).
    pub manifest: Manifest,
    /// Pasta absoluta da ferramenta.
    pub dir: PathBuf,
    /// SHA-256 do manifesto canônico; base da aprovação de primeira execução.
    pub fingerprint: String,
    /// Avisos não impeditivos desta ferramenta.
    #[serde(default)]
    pub warnings: Vec<ToolIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSnapshot {
    pub tools: Vec<Tool>,
    /// Todos os problemas (erros de ferramentas inválidas + warnings de válidas).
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
    Generated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDoc {
    pub tool_id: String,
    pub source: DocSource,
    pub content: String,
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunRequest {
    pub tool_id: String,
    #[serde(default)]
    pub args: BTreeMap<String, ArgValue>,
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
    pub tool_version: String,
    pub command: ResolvedCommand,
    pub status: RunStatus,
    pub exit_code: Option<i32>,
    pub started_at: String,
    pub ended_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalRequest {
    pub tool_id: String,
    pub tool_name: String,
    pub tool_version: String,
    pub fingerprint: String,
    pub command: ResolvedCommand,
    pub permissions: Vec<Permission>,
    pub interfaces: Vec<InterfaceKind>,
}

/// Resultado de `start_run`: ou a execução começou, ou o humano precisa confirmar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum StartRunOutcome {
    Started { run: RunRecord },
    ApprovalRequired { approval: ApprovalRequest },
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
    /// `true` se a ferramenta oferece a interface e pode ser ativada para este agente/SO.
    pub interface_available: bool,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub target_path: Option<String>,
    #[serde(default)]
    pub entry_key: Option<String>,
    #[serde(default)]
    pub command: Option<ResolvedCommand>,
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
// Scaffold
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScaffoldTemplate {
    CliPython,
    McpPython,
    Skill,
    AppHtml,
}

impl ScaffoldTemplate {
    pub const ALL: [ScaffoldTemplate; 4] = [
        ScaffoldTemplate::CliPython,
        ScaffoldTemplate::McpPython,
        ScaffoldTemplate::Skill,
        ScaffoldTemplate::AppHtml,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ScaffoldTemplate::CliPython => "cli-python",
            ScaffoldTemplate::McpPython => "mcp-python",
            ScaffoldTemplate::Skill => "skill",
            ScaffoldTemplate::AppHtml => "app-html",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScaffoldSpec {
    pub template: ScaffoldTemplate,
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub users: Vec<UserType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaffoldResult {
    pub tool_id: String,
    pub dir: PathBuf,
    /// Caminhos relativos à pasta da ferramenta.
    pub files: Vec<String>,
}

// ---------------------------------------------------------------------------
// Configuração e eventos
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct CoreConfig {
    /// Raiz do workspace: contém `tools/` e recebe os artefatos de integração.
    pub workspace_dir: PathBuf,
    /// Normalmente `workspace_dir/tools`.
    pub tools_dir: PathBuf,
    /// Diretório de dados do app (SQLite).
    pub data_dir: PathBuf,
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

/// Entrada de ferramenta recente (somente os recentes ficam no SQLite; §15.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentTool {
    pub tool_id: String,
    pub opened_at: String,
}
