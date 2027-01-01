//! Utilidades de caminho, identificadores e resolução de `argv[0]` compartilhadas pelo core.

use crate::error::{CoreError, Result};
use crate::model::ResolvedCommand;
use std::path::{Component, Path, PathBuf};

/// Remove eventual BOM UTF-8 do início de um texto.
pub fn strip_utf8_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// Grava `bytes` em `path` de forma atômica (arquivo temporário exclusivo no mesmo diretório,
/// `flush` + `sync_all` e `rename`), preservando opcionalmente `unix_mode`.
pub fn atomic_write_file(path: &Path, bytes: &[u8], unix_mode: Option<u32>) -> Result<()> {
    use std::io::Write;

    let parent = path.parent().ok_or_else(|| {
        CoreError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("caminho sem diretório: {}", path.display()),
        ))
    })?;
    std::fs::create_dir_all(parent)?;
    let file_name = path.file_name().ok_or_else(|| {
        CoreError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("caminho sem nome de arquivo: {}", path.display()),
        ))
    })?;
    let tmp_path = parent.join(format!(
        ".{}.tmp-{}",
        file_name.to_string_lossy(),
        uuid::Uuid::new_v4().simple()
    ));

    let result: std::io::Result<()> = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            if let Some(mode) = unix_mode {
                options.mode(mode);
            }
        }
        let mut file = options.open(&tmp_path)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        #[cfg(unix)]
        if let Some(mode) = unix_mode {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(mode))?;
        }
        let _ = unix_mode;
        std::fs::rename(&tmp_path, path)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = std::fs::remove_file(&tmp_path);
    }
    result.map_err(CoreError::Io)
}

/// Valida um id de ferramenta: kebab-case (`^[a-z0-9]+(?:-[a-z0-9]+)*$`), 2–64 caracteres.
pub fn is_valid_tool_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() < 2 || bytes.len() > 64 {
        return false;
    }
    if !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit()) {
        return false;
    }
    let mut previous_hyphen = false;
    for &b in &bytes[1..] {
        if b == b'-' {
            if previous_hyphen {
                return false;
            }
            previous_hyphen = true;
        } else if b.is_ascii_lowercase() || b.is_ascii_digit() {
            previous_hyphen = false;
        } else {
            return false;
        }
    }
    !previous_hyphen
}

/// Converte um nome de pasta arbitrário em um `id` kebab-case válido (2–64 caracteres).
pub fn to_kebab_case(input: &str) -> String {
    let mut out = String::new();
    let mut last_was_hyphen = true;

    for ch in input.chars() {
        let lower = ch.to_ascii_lowercase();
        let mapped = match lower {
            'a'..='z' | '0'..='9' => Some(lower),
            'á' | 'à' | 'â' | 'ã' | 'ä' => Some('a'),
            'é' | 'è' | 'ê' | 'ë' => Some('e'),
            'í' | 'ì' | 'î' | 'ï' => Some('i'),
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => Some('o'),
            'ú' | 'ù' | 'û' | 'ü' => Some('u'),
            'ç' => Some('c'),
            'ñ' => Some('n'),
            _ => None,
        };
        if let Some(c) = mapped {
            out.push(c);
            last_was_hyphen = false;
        } else if !last_was_hyphen {
            out.push('-');
            last_was_hyphen = true;
        }
    }

    while out.ends_with('-') {
        out.pop();
    }
    if out.len() > 64 {
        out.truncate(64);
        while out.ends_with('-') {
            out.pop();
        }
    }
    if out.len() < 2 {
        return "minha-ferramenta".to_string();
    }
    out
}

/// Valida um caminho relativo do manifesto (estilo POSIX). `allow_dot` permite exatamente `"."`.
pub fn is_valid_relative_path(path: &str, allow_dot: bool) -> bool {
    if path.is_empty() || path.len() > 160 {
        return false;
    }
    if allow_dot && path == "." {
        return true;
    }
    if path.starts_with('/') || path.contains('\\') || path.contains(':') || path.contains('\0') {
        return false;
    }
    !path
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
}

/// Resolve `relative` dentro de `base`, exigindo que o alvo exista e permaneça dentro de `base`.
///
/// `allow_dot` permite `"."` (retorna a própria base canonicalizada). Caminhos absolutos,
/// com `\`, `:`, segmentos vazios, `.` ou `..` são rejeitados.
pub fn safe_join_within(base: &Path, relative: &str, allow_dot: bool) -> Result<PathBuf> {
    if !is_valid_relative_path(relative, allow_dot) {
        return Err(CoreError::InvalidArgs(format!(
            "caminho relativo inválido: {relative:?}"
        )));
    }
    let base_canon = dunce::canonicalize(base)?;
    let candidate = if relative == "." {
        base_canon.clone()
    } else {
        let mut p = base_canon.clone();
        for segment in relative.split('/') {
            p.push(segment);
        }
        p
    };
    let candidate_canon = dunce::canonicalize(&candidate)?;
    if !candidate_canon.starts_with(&base_canon) {
        return Err(CoreError::InvalidArgs(format!(
            "caminho escapa da pasta da ferramenta: {relative:?}"
        )));
    }
    if candidate_canon
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(CoreError::InvalidArgs(format!(
            "caminho inválido: {relative:?}"
        )));
    }
    Ok(candidate_canon)
}

/// Resolve o `cwd` de uma ação (padrão: `tool_dir`). Aceita caminho relativo ou absoluto existente.
pub fn resolve_cwd(tool_dir: &Path, cwd: Option<&str>) -> Result<PathBuf> {
    let base_canon = dunce::canonicalize(tool_dir)
        .map_err(|err| CoreError::CwdInvalid(format!("pasta da ferramenta inacessível: {err}")))?;

    let candidate = match cwd.map(str::trim) {
        None | Some("") | Some(".") => base_canon,
        Some(raw) => {
            let p = Path::new(raw);
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                base_canon.join(p)
            }
        }
    };

    let resolved = dunce::canonicalize(&candidate).map_err(|err| {
        CoreError::CwdInvalid(format!(
            "cwd {:?} inacessível: {err}",
            cwd.unwrap_or(".")
        ))
    })?;

    if !resolved.is_dir() {
        return Err(CoreError::CwdInvalid(format!(
            "cwd {:?} não é um diretório",
            cwd.unwrap_or(".")
        )));
    }
    Ok(resolved)
}

/// Resolve `raw_argv` e `cwd` em um `ResolvedCommand` pronto para spawn direto (sem shell).
///
/// Regras para `argv[0]`:
/// - nome simples: buscado no `PATH` herdado (Windows `.exe`/`.com`; Linux bit `x`);
/// - caminho relativo: resolvido a partir do `cwd`, sem confinamento rígido à pasta da ferramenta;
/// - caminho absoluto: usado como está, verificando executabilidade.
pub fn resolve_command(
    tool_dir: &Path,
    raw_argv: &[String],
    cwd: Option<&str>,
) -> Result<ResolvedCommand> {
    if raw_argv.is_empty() {
        return Err(CoreError::InvalidArgs("argv vazio".into()));
    }
    if raw_argv.iter().any(|token| token.contains('\0')) {
        return Err(CoreError::InvalidArgs(
            "argumento contém caractere NUL".into(),
        ));
    }
    let program = raw_argv[0].as_str();
    if program.is_empty() {
        return Err(CoreError::InvalidArgs("programa vazio".into()));
    }

    let cwd_abs = resolve_cwd(tool_dir, cwd)?;
    let resolved_program = resolve_argv_program(&cwd_abs, program)?;

    Ok(ResolvedCommand {
        program: resolved_program.to_string_lossy().into_owned(),
        args: raw_argv[1..].to_vec(),
        cwd: cwd_abs.to_string_lossy().into_owned(),
    })
}

/// Resolve apenas `argv[0]` a partir do `cwd` já resolvido.
pub fn resolve_argv_program(cwd: &Path, program: &str) -> Result<PathBuf> {
    if program.is_empty() || program.contains('\0') {
        return Err(CoreError::InvalidArgs("programa inválido".into()));
    }
    if Path::new(program).is_absolute() {
        resolve_absolute(program)
    } else if is_simple_name(program) {
        resolve_simple_name(program)
    } else {
        resolve_relative(cwd, program)
    }
}

fn is_simple_name(program: &str) -> bool {
    if program == "." || program == ".." {
        return false;
    }
    !program.contains('/') && !program.contains('\\')
}

fn absolutize(path: PathBuf) -> PathBuf {
    if let Ok(canon) = dunce::canonicalize(&path) {
        return canon;
    }
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or(path)
    }
}

#[cfg(windows)]
fn native_pathexts() -> Vec<String> {
    let mut exts: Vec<String> = Vec::new();
    if let Some(raw) = std::env::var_os("PATHEXT") {
        if let Some(raw) = raw.to_str() {
            for part in raw.split(';') {
                let ext = part.trim().to_ascii_lowercase();
                if (ext == ".exe" || ext == ".com") && !exts.contains(&ext) {
                    exts.push(ext);
                }
            }
        }
    }
    if exts.is_empty() {
        exts.push(".exe".into());
        exts.push(".com".into());
    }
    exts
}

#[cfg(windows)]
fn path_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            if !dir.as_os_str().is_empty() {
                dirs.push(dir);
            }
        }
    }
    dirs
}

#[cfg(windows)]
fn resolve_simple_name(name: &str) -> Result<PathBuf> {
    let exts = native_pathexts();
    let lower = name.to_ascii_lowercase();
    let candidates: Vec<String> = if lower.ends_with(".exe") || lower.ends_with(".com") {
        vec![name.to_string()]
    } else {
        exts.iter().map(|ext| format!("{name}{ext}")).collect()
    };
    let dirs = path_search_dirs();
    for dir in &dirs {
        for cand_name in &candidates {
            let cand = dir.join(cand_name);
            if std::fs::metadata(&cand)
                .map(|meta| meta.is_file())
                .unwrap_or(false)
            {
                return Ok(absolutize(cand));
            }
        }
    }

    let mut disallowed = vec![name.to_string()];
    if !lower.contains('.') {
        disallowed.push(format!("{name}.bat"));
        disallowed.push(format!("{name}.cmd"));
        disallowed.push(format!("{name}.ps1"));
    }
    for dir in &dirs {
        for cand_name in &disallowed {
            if std::fs::metadata(dir.join(cand_name))
                .map(|meta| meta.is_file())
                .unwrap_or(false)
            {
                return Err(CoreError::ProgramNotExecutable(name.to_string()));
            }
        }
    }
    Err(CoreError::ProgramNotFound(name.to_string()))
}

#[cfg(windows)]
fn resolve_absolute(program: &str) -> Result<PathBuf> {
    let path = Path::new(program);
    let lower = program.to_ascii_lowercase();
    if lower.ends_with(".exe") || lower.ends_with(".com") {
        return require_file(path, program);
    }
    for ext in native_pathexts() {
        let mut os = path.as_os_str().to_os_string();
        os.push(&ext);
        let cand = PathBuf::from(os);
        if std::fs::metadata(&cand)
            .map(|meta| meta.is_file())
            .unwrap_or(false)
        {
            return Ok(absolutize(cand));
        }
    }
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_file() => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Ok(_) => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
    }
}

#[cfg(windows)]
fn resolve_relative(cwd: &Path, program: &str) -> Result<PathBuf> {
    let joined = cwd.join(program);
    let lower = program.to_ascii_lowercase();
    if lower.ends_with(".exe") || lower.ends_with(".com") {
        return require_file(&joined, program);
    }
    for ext in native_pathexts() {
        let mut os = joined.as_os_str().to_os_string();
        os.push(&ext);
        let cand = PathBuf::from(os);
        if std::fs::metadata(&cand)
            .map(|meta| meta.is_file())
            .unwrap_or(false)
        {
            return Ok(absolutize(cand));
        }
    }
    match std::fs::metadata(&joined) {
        Ok(meta) if meta.is_file() => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Ok(_) => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
    }
}

#[cfg(windows)]
fn require_file(path: &Path, program: &str) -> Result<PathBuf> {
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_file() => Ok(absolutize(path.to_path_buf())),
        Ok(_) => Err(CoreError::ProgramNotExecutable(program.to_string())),
        Err(_) => Err(CoreError::ProgramNotFound(program.to_string())),
    }
}

#[cfg(unix)]
fn is_executable_file(path: &Path) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_file() => Ok(meta.permissions().mode() & 0o111 != 0),
        Ok(_) => Ok(false),
        Err(_) => Err(CoreError::ProgramNotFound(
            path.to_string_lossy().into_owned(),
        )),
    }
}

#[cfg(unix)]
fn resolve_simple_name(name: &str) -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            if dir.as_os_str().is_empty() {
                continue;
            }
            let cand = dir.join(name);
            if let Ok(meta) = std::fs::metadata(&cand) {
                if meta.is_file() {
                    use std::os::unix::fs::PermissionsExt;
                    if meta.permissions().mode() & 0o111 != 0 {
                        return Ok(absolutize(cand));
                    } else {
                        return Err(CoreError::ProgramNotExecutable(name.to_string()));
                    }
                }
            }
        }
    }
    Err(CoreError::ProgramNotFound(name.to_string()))
}

#[cfg(unix)]
fn resolve_absolute(program: &str) -> Result<PathBuf> {
    let path = Path::new(program);
    if is_executable_file(path)? {
        Ok(absolutize(path.to_path_buf()))
    } else {
        Err(CoreError::ProgramNotExecutable(program.to_string()))
    }
}

#[cfg(unix)]
fn resolve_relative(cwd: &Path, program: &str) -> Result<PathBuf> {
    let joined = cwd.join(program);
    if is_executable_file(&joined)? {
        Ok(absolutize(joined))
    } else {
        Err(CoreError::ProgramNotExecutable(program.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_ids_kebab_case() {
        assert!(is_valid_tool_id("exemplo-cli"));
        assert!(is_valid_tool_id("ab"));
        assert!(is_valid_tool_id("2fa-helper"));
        assert!(is_valid_tool_id(&"a".repeat(64)));
        assert!(!is_valid_tool_id("a"));
        assert!(!is_valid_tool_id("Exemplo"));
        assert!(!is_valid_tool_id("a--b"));
        assert!(!is_valid_tool_id("-ab"));
        assert!(!is_valid_tool_id("ab-"));
        assert!(!is_valid_tool_id("a_b"));
        assert!(!is_valid_tool_id(&"a".repeat(65)));
    }

    #[test]
    fn converte_nome_pasta_para_kebab_case() {
        assert_eq!(to_kebab_case("Meu Projeto Legal!"), "meu-projeto-legal");
        assert_eq!(to_kebab_case("exemplo_cli_v2"), "exemplo-cli-v2");
        assert_eq!(to_kebab_case("Ação & Revisão"), "acao-revisao");
        assert_eq!(to_kebab_case("x"), "minha-ferramenta");
        assert_eq!(to_kebab_case("!!!"), "minha-ferramenta");
    }

    #[test]
    fn valida_caminhos_relativos() {
        assert!(is_valid_relative_path("ui/index.html", false));
        assert!(is_valid_relative_path("SKILL.md", false));
        assert!(!is_valid_relative_path(".", false));
        assert!(is_valid_relative_path(".", true));
        assert!(!is_valid_relative_path("./app", true));
        assert!(!is_valid_relative_path("../app", true));
        assert!(!is_valid_relative_path("a/../b", true));
        assert!(!is_valid_relative_path("/abs", false));
        assert!(!is_valid_relative_path("C:/x", false));
        assert!(!is_valid_relative_path("a\\b", false));
        assert!(!is_valid_relative_path("a//b", false));
    }

    #[test]
    fn safe_join_confina_dentro_da_base() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("bin")).unwrap();
        std::fs::write(dir.path().join("bin/app"), b"x").unwrap();

        let found = safe_join_within(dir.path(), "bin/app", false).unwrap();
        assert!(found.ends_with("app"));
        let base = safe_join_within(dir.path(), ".", true).unwrap();
        assert_eq!(base, dunce::canonicalize(dir.path()).unwrap());

        let err = safe_join_within(dir.path(), "../fora", false).unwrap_err();
        assert_eq!(err.code(), "invalid_args");
    }

    #[test]
    fn resolve_argv_permite_executavel_relativo_fora_da_pasta_da_ferramenta() {
        let root = tempfile::tempdir().unwrap();
        let tool_dir = root.path().join("tool");
        let bin_dir = root.path().join("bin");
        std::fs::create_dir_all(&tool_dir).unwrap();
        std::fs::create_dir_all(&bin_dir).unwrap();

        #[cfg(windows)]
        let (rel, exe_name) = ("../bin/helper.exe", "helper.exe");
        #[cfg(unix)]
        let (rel, exe_name) = ("../bin/helper", "helper");

        let exe_path = bin_dir.join(exe_name);
        std::fs::write(&exe_path, b"fake-bin").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&exe_path).unwrap().permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&exe_path, perms).unwrap();
        }

        let resolved = resolve_argv_program(&tool_dir, rel).unwrap();
        assert_eq!(resolved, dunce::canonicalize(&exe_path).unwrap());
    }
}
