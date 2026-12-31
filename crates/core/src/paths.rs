//! Utilidades de caminho e identificadores compartilhadas pelo core.

use crate::error::{CoreError, Result};
use std::path::{Component, Path, PathBuf};

/// Valida um id de ferramenta/categoria: kebab-case, 2–48 caracteres.
pub fn is_valid_tool_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() < 2 || bytes.len() > 48 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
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
    // Rejeita, por segurança, qualquer componente que não seja normal (defesa extra).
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_ids_kebab_case() {
        assert!(is_valid_tool_id("exemplo-cli"));
        assert!(is_valid_tool_id("ab"));
        assert!(!is_valid_tool_id("a"));
        assert!(!is_valid_tool_id("Exemplo"));
        assert!(!is_valid_tool_id("a--b"));
        assert!(!is_valid_tool_id("-ab"));
        assert!(!is_valid_tool_id("ab-"));
        assert!(!is_valid_tool_id("a_b"));
        assert!(!is_valid_tool_id(&"a".repeat(49)));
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
}
