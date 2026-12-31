//! Protocolo `jys-app://`: montagem de URL e servimento seguro de arquivos da ferramenta (T5).
//!
//! A lógica é pura e testável sem Tauri; o adaptador em `lib.rs` só converte a requisição HTTP.

use jysnexus_core::error::CoreError;
use jysnexus_core::model::Permission;
use jysnexus_core::paths::{is_valid_relative_path, is_valid_tool_id, safe_join_within};
use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use std::path::Path;

const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

pub const CSP_NO_NETWORK: &str = "default-src 'self' jys-app: http://jys-app.localhost data: blob: 'unsafe-inline'; connect-src 'none'";
pub const CSP_NETWORK: &str = "default-src 'self' jys-app: http://jys-app.localhost data: blob: 'unsafe-inline'; connect-src *";
const PERMISSIONS_POLICY: &str = "camera=(), microphone=(), geolocation=()";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Linux,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        }
    }
}

/// Conjunto de caracteres permitidos sem escape em segmentos de caminho (unreserved RFC 3986).
const PATH_SEGMENT: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'/')
    .add(b'\\')
    .add(b':')
    .add(b'[')
    .add(b']')
    .add(b'^')
    .add(b'|');

fn encode_path(path: &str) -> String {
    path.split('/')
        .map(|segment| utf8_percent_encode(segment, PATH_SEGMENT).to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// Monta o URL da tela `app` para o SO informado.
pub fn app_url(platform: Platform, tool_id: &str, entry: &str) -> Result<String, CoreError> {
    if !is_valid_tool_id(tool_id) {
        return Err(CoreError::InvalidArgs(format!(
            "id de ferramenta inválido: {tool_id:?}"
        )));
    }
    if !is_valid_relative_path(entry, false) {
        return Err(CoreError::InvalidArgs(format!(
            "entrada de tela inválida: {entry:?}"
        )));
    }
    let encoded = encode_path(entry);
    let url = match platform {
        Platform::Windows => format!("http://jys-app.localhost/{tool_id}/{encoded}"),
        Platform::Linux => format!("jys-app://localhost/{tool_id}/{encoded}"),
    };
    Ok(url)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_value(bytes[i + 1])?;
            let lo = hex_value(bytes[i + 2])?;
            out.push(hi * 16 + lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Extrai `(tool_id, caminho relativo)` do host e do path bruto da requisição.
///
/// Aceita `http://jys-app.localhost/<id>/<path>` (Windows), `jys-app://localhost/<id>/<path>`
/// (Linux) e o fallback `jys-app://<id>/<path>`.
pub fn extract_tool_and_path(
    _platform: Platform,
    host: Option<&str>,
    raw_path: &str,
) -> Option<(String, String)> {
    let stripped = raw_path.strip_prefix('/').unwrap_or(raw_path);
    // No Windows o WebView2 usa `http://jys-app.localhost/...`, mas o wry reverte a URI para
    // `jys-app://localhost/...` antes de chamar o handler; aceitamos os dois hosts nas duas
    // plataformas (e o fallback `jys-app://<id>/<path>`).
    let is_scheme_host = matches!(host, Some("localhost") | Some("jys-app.localhost"));
    let (id_raw, rest_raw) = if is_scheme_host {
        let (id, rest) = stripped.split_once('/')?;
        (id, rest)
    } else if let Some(h) = host {
        if is_valid_tool_id(h) {
            (h, stripped)
        } else {
            return None;
        }
    } else {
        return None;
    };

    let id = percent_decode(id_raw)?;
    if !is_valid_tool_id(&id) {
        return None;
    }
    let decoded = percent_decode(rest_raw)?;
    if decoded.is_empty()
        || decoded.starts_with('/')
        || decoded.contains('\\')
        || decoded.contains(':')
        || decoded.contains('\0')
    {
        return None;
    }
    if decoded
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return None;
    }
    Some((id, decoded))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseParts {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

fn short_response(status: u16, body: &str, extra_headers: &[(&str, &str)]) -> ResponseParts {
    let mut headers = vec![
        (
            "content-type".to_string(),
            "text/plain; charset=utf-8".to_string(),
        ),
        ("x-content-type-options".to_string(), "nosniff".to_string()),
        ("cache-control".to_string(), "no-store".to_string()),
    ];
    for (name, value) in extra_headers {
        headers.push(((*name).to_string(), (*value).to_string()));
    }
    ResponseParts {
        status,
        headers,
        body: body.as_bytes().to_vec(),
    }
}

fn content_type_for(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff" | "woff2" => "font/woff2",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn csp_for(permissions: &[Permission]) -> &'static str {
    if permissions.contains(&Permission::Network) {
        CSP_NETWORK
    } else {
        CSP_NO_NETWORK
    }
}

/// Serve uma requisição do protocolo `jys-app` a partir de `tools_dir`.
///
/// `permissions_for` devolve as permissões da ferramenta (`None` = ferramenta inexistente ou
/// inválida → 404). Nunca faz panic e nunca serve arquivos fora de `tools/<id>/`.
pub fn serve_app_request(
    tools_dir: &Path,
    permissions_for: &dyn Fn(&str) -> Option<Vec<Permission>>,
    platform: Platform,
    method: &str,
    host: Option<&str>,
    raw_path: &str,
) -> ResponseParts {
    let method_upper = method.to_ascii_uppercase();
    let is_head = method_upper == "HEAD";
    if method_upper != "GET" && !is_head {
        return short_response(405, "Method Not Allowed", &[("allow", "GET, HEAD")]);
    }

    let Some((tool_id, relative)) = extract_tool_and_path(platform, host, raw_path) else {
        return short_response(404, "Not Found", &[]);
    };

    let Ok(tools_canon) = std::fs::canonicalize(tools_dir) else {
        return short_response(404, "Not Found", &[]);
    };
    let candidate_dir = tools_canon.join(&tool_id);
    let Ok(tool_canon) = std::fs::canonicalize(&candidate_dir) else {
        return short_response(404, "Not Found", &[]);
    };
    if !tool_canon.starts_with(&tools_canon) || !tool_canon.is_dir() {
        return short_response(404, "Not Found", &[]);
    }

    let Some(permissions) = permissions_for(&tool_id) else {
        return short_response(404, "Not Found", &[]);
    };

    let Ok(file) = safe_join_within(&tool_canon, &relative, false) else {
        return short_response(404, "Not Found", &[]);
    };
    let Ok(metadata) = std::fs::metadata(&file) else {
        return short_response(404, "Not Found", &[]);
    };
    if !metadata.is_file() {
        return short_response(404, "Not Found", &[]);
    }
    if metadata.len() > MAX_FILE_BYTES {
        return short_response(413, "Payload Too Large", &[]);
    }
    let Ok(contents) = std::fs::read(&file) else {
        return short_response(404, "Not Found", &[]);
    };

    let headers = vec![
        (
            "content-type".to_string(),
            content_type_for(&file).to_string(),
        ),
        ("x-content-type-options".to_string(), "nosniff".to_string()),
        ("cache-control".to_string(), "no-store".to_string()),
        (
            "content-security-policy".to_string(),
            csp_for(&permissions).to_string(),
        ),
        (
            "permissions-policy".to_string(),
            PERMISSIONS_POLICY.to_string(),
        ),
        ("content-length".to_string(), contents.len().to_string()),
    ];
    if is_head {
        return ResponseParts {
            status: 200,
            headers,
            body: Vec::new(),
        };
    }
    ResponseParts {
        status: 200,
        headers,
        body: contents,
    }
}

/// Lê permissões direto do `jys.json` (fallback quando o snapshot ainda não tem a ferramenta).
pub fn read_permissions_from_disk(tools_dir: &Path, tool_id: &str) -> Option<Vec<Permission>> {
    if !is_valid_tool_id(tool_id) {
        return None;
    }
    let path = tools_dir.join(tool_id).join("jys.json");
    let bytes = std::fs::read(path).ok()?;
    jysnexus_core::manifest::parse_manifest(&bytes, tool_id)
        .ok()
        .map(|manifest| manifest.permissions)
}
