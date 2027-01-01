//! Parser e editor cirúrgico JSON/JSONC usado nas integrações MCP.
//! Preserva comentários, indentação e propriedades não gerenciadas pelo JysNexus.

use crate::error::{CoreError, Result};
use jsonc_parser::ast::{Object as AstObject, ObjectProp, Value as AstValue};
use jsonc_parser::common::Ranged;
use jsonc_parser::{parse_to_ast, ParseOptions};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

fn strict_parse_options() -> ParseOptions {
    ParseOptions {
        allow_comments: true,
        allow_loose_object_property_names: false,
        allow_trailing_commas: true,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_non_finite_numbers: false,
        allow_extended_string_escapes: false,
    }
}

pub(crate) fn parse_root<'a>(text: &'a str) -> Result<AstValue<'a>> {
    let result = parse_to_ast(text, &Default::default(), &strict_parse_options())
        .map_err(|err| CoreError::InvalidConfig(format!("configuração JSONC inválida: {err}")))?;
    let value = result
        .value
        .ok_or_else(|| CoreError::InvalidConfig("configuração JSONC vazia".into()))?;
    if value.as_object().is_none() {
        return Err(CoreError::InvalidConfig(
            "a raiz da configuração deve ser um objeto JSON".into(),
        ));
    }
    Ok(value)
}

pub(crate) fn ast_get<'a>(root: &'a AstValue<'a>, segments: &[String]) -> Option<&'a AstValue<'a>> {
    let mut current = root;
    for segment in segments {
        let object = current.as_object()?;
        let prop = object
            .properties
            .iter()
            .find(|prop| prop.name.as_str() == segment.as_str())?;
        current = &prop.value;
    }
    Some(current)
}

pub(crate) fn ast_to_json(value: &AstValue<'_>) -> Result<Value> {
    match value {
        AstValue::StringLit(lit) => Ok(Value::String(lit.value.as_ref().to_string())),
        AstValue::NumberLit(lit) => serde_json::from_str::<Value>(lit.value).map_err(|_| {
            CoreError::InvalidConfig(format!("número inválido na configuração: {}", lit.value))
        }),
        AstValue::BooleanLit(lit) => Ok(Value::Bool(lit.value)),
        AstValue::NullKeyword(_) => Ok(Value::Null),
        AstValue::Array(array) => {
            let mut items = Vec::with_capacity(array.elements.len());
            for item in &array.elements {
                items.push(ast_to_json(item)?);
            }
            Ok(Value::Array(items))
        }
        AstValue::Object(object) => {
            let mut map = Map::new();
            for prop in &object.properties {
                map.insert(prop.name.as_str().to_string(), ast_to_json(&prop.value)?);
            }
            Ok(Value::Object(map))
        }
    }
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn sort_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut sorted = Map::new();
            for key in keys {
                sorted.insert(key.clone(), sort_json(&map[key]));
            }
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.iter().map(sort_json).collect()),
        other => other.clone(),
    }
}

fn canonical_json(value: &Value) -> String {
    serde_json::to_string(&sort_json(value)).unwrap_or_default()
}

pub(crate) fn json_equal(a: &Value, b: &Value) -> bool {
    canonical_json(a) == canonical_json(b)
}

pub(crate) fn fingerprint_json(value: &Value) -> String {
    sha256_hex(canonical_json(value).as_bytes())
}

// --- edição cirúrgica sobre o texto ---

fn detect_newline(text: &str) -> &'static str {
    if text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn detect_indent_unit(text: &str) -> String {
    for line in text.lines() {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if trimmed.starts_with('"') {
            let indent = &line[..line.len() - trimmed.len()];
            if !indent.is_empty() {
                return indent.to_string();
            }
        }
    }
    "  ".to_string()
}

fn line_start_at(text: &str, pos: usize) -> usize {
    text[..pos].rfind('\n').map(|idx| idx + 1).unwrap_or(0)
}

fn line_indent_at(text: &str, pos: usize) -> String {
    let start = line_start_at(text, pos);
    let rest = &text[start..];
    rest[..rest.len() - rest.trim_start_matches([' ', '\t']).len()].to_string()
}

fn render_json(
    value: &Value,
    base_indent: &str,
    indent_unit: &str,
    newline: &str,
) -> Result<String> {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
            serde_json::to_string(value).map_err(CoreError::from)
        }
        Value::Object(map) => {
            if map.is_empty() {
                return Ok("{}".to_string());
            }
            let inner_indent = format!("{base_indent}{indent_unit}");
            let mut out = String::from("{");
            out.push_str(newline);
            for (index, (key, child)) in map.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                    out.push_str(newline);
                }
                out.push_str(&inner_indent);
                out.push_str(&serde_json::to_string(key).map_err(CoreError::from)?);
                out.push_str(": ");
                out.push_str(&render_json(child, &inner_indent, indent_unit, newline)?);
            }
            out.push_str(newline);
            out.push_str(base_indent);
            out.push('}');
            Ok(out)
        }
        Value::Array(items) => {
            if items.is_empty() {
                return Ok("[]".to_string());
            }
            let all_primitive = items.iter().all(|item| {
                matches!(
                    item,
                    Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)
                )
            });
            if all_primitive {
                let mut parts = Vec::with_capacity(items.len());
                for item in items {
                    parts.push(serde_json::to_string(item).map_err(CoreError::from)?);
                }
                let inline = format!("[{}]", parts.join(", "));
                if inline.chars().count() <= 80 {
                    return Ok(inline);
                }
            }
            let inner_indent = format!("{base_indent}{indent_unit}");
            let mut out = String::from("[");
            out.push_str(newline);
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                    out.push_str(newline);
                }
                out.push_str(&inner_indent);
                out.push_str(&render_json(item, &inner_indent, indent_unit, newline)?);
            }
            out.push_str(newline);
            out.push_str(base_indent);
            out.push(']');
            Ok(out)
        }
    }
}

fn apply_edits(text: &str, mut edits: Vec<(usize, usize, String)>) -> String {
    edits.sort_by_key(|(start, end, _)| (*start, *end));
    let mut out = String::with_capacity(text.len() + 128);
    let mut cursor = 0usize;
    for (start, end, replacement) in edits {
        if start < cursor {
            continue;
        }
        out.push_str(&text[cursor..start]);
        out.push_str(&replacement);
        cursor = end;
    }
    out.push_str(&text[cursor..]);
    out
}

fn is_horizontal_ws(text: &str) -> bool {
    text.chars().all(|c| c == ' ' || c == '\t' || c == '\r')
}

fn find_next_comma(text: &str, start: usize, end: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = start;
    while i < end {
        if bytes[i] == b',' {
            return Some(i);
        }
        if bytes[i] == b'/' && i + 1 < end {
            if bytes[i + 1] == b'/' {
                i += 2;
                while i < end && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < end && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(end);
                continue;
            }
        }
        i += 1;
    }
    None
}

fn object_indent(obj_text: &str, obj: &AstObject<'_>, indent_hint: &str) -> String {
    if obj.range.start == 0 {
        indent_hint.to_string()
    } else {
        line_indent_at(obj_text, obj.range.start)
    }
}

fn prop_indent_in(
    obj_text: &str,
    obj: &AstObject<'_>,
    prop: &ObjectProp<'_>,
    indent_hint: &str,
    indent_unit: &str,
) -> String {
    let prop_start = prop.range().start;
    let line_start = line_start_at(obj_text, prop_start);
    if line_start > obj.range.start
        && obj_text[line_start..prop_start]
            .chars()
            .all(|c| c == ' ' || c == '\t')
    {
        obj_text[line_start..prop_start].to_string()
    } else {
        format!("{indent_hint}{indent_unit}")
    }
}

pub(crate) fn jsonc_set(text: &str, segments: &[String], value: &Value) -> Result<String> {
    let root = parse_root(text)?;
    let range = root.range();
    let root_indent = line_indent_at(text, range.start);
    let indent_unit = detect_indent_unit(text);
    let newline = detect_newline(text);
    let edited = set_object_text(
        &text[range.start..range.end],
        segments,
        value,
        &root_indent,
        &indent_unit,
        newline,
    )?;
    let result = format!("{}{}{}", &text[..range.start], edited, &text[range.end..]);
    let reparsed = parse_root(&result)?;
    let got = ast_get(&reparsed, segments)
        .ok_or_else(|| CoreError::Internal("falha ao inserir entrada no config".into()))?;
    let got_json = ast_to_json(got)?;
    if !json_equal(&got_json, value) {
        return Err(CoreError::Internal(
            "verificação da edição JSONC falhou".into(),
        ));
    }
    Ok(result)
}

fn set_object_text(
    obj_text: &str,
    segments: &[String],
    value: &Value,
    indent_hint: &str,
    indent_unit: &str,
    newline: &str,
) -> Result<String> {
    let parsed = parse_root(obj_text)?;
    let obj = parsed
        .as_object()
        .ok_or_else(|| CoreError::InvalidConfig("objeto JSONC esperado".into()))?;
    let key = segments
        .first()
        .ok_or_else(|| CoreError::Internal("caminho JSONC vazio".into()))?;

    if let Some(prop) = obj
        .properties
        .iter()
        .find(|prop| prop.name.as_str() == key.as_str())
    {
        let prop_indent = prop_indent_in(obj_text, obj, prop, indent_hint, indent_unit);
        if segments.len() == 1 {
            let value_range = prop.value.range();
            let prop_line = line_start_at(obj_text, prop.range().start);
            let value_line = line_start_at(obj_text, value_range.start);
            let base_indent = if value_line > prop_line {
                line_indent_at(obj_text, value_range.start)
            } else {
                prop_indent
            };
            let rendered = render_json(value, &base_indent, indent_unit, newline)?;
            return Ok(format!(
                "{}{}{}",
                &obj_text[..value_range.start],
                rendered,
                &obj_text[value_range.end..]
            ));
        }
        let child = match &prop.value {
            AstValue::Object(child) => child,
            _ => {
                return Err(CoreError::InvalidConfig(format!(
                    "configuração inválida: a chave {key:?} deveria conter um objeto"
                )));
            }
        };
        let child_range = child.range;
        let value_line = line_start_at(obj_text, child_range.start);
        let prop_line = line_start_at(obj_text, prop.range().start);
        let child_hint = if value_line > prop_line {
            line_indent_at(obj_text, child_range.start)
        } else {
            prop_indent
        };
        let edited_child = set_object_text(
            &obj_text[child_range.start..child_range.end],
            &segments[1..],
            value,
            &child_hint,
            indent_unit,
            newline,
        )?;
        return Ok(format!(
            "{}{}{}",
            &obj_text[..child_range.start],
            edited_child,
            &obj_text[child_range.end..]
        ));
    }

    let mut nested = value.clone();
    for segment in segments.iter().skip(1).rev() {
        let mut map = Map::new();
        map.insert(segment.clone(), nested);
        nested = Value::Object(map);
    }
    let obj_indent = object_indent(obj_text, obj, indent_hint);
    insert_property(
        obj_text,
        obj,
        key,
        &nested,
        &obj_indent,
        indent_unit,
        newline,
    )
}

#[allow(clippy::too_many_arguments)]
fn insert_property(
    obj_text: &str,
    obj: &AstObject<'_>,
    key: &str,
    value: &Value,
    obj_indent: &str,
    indent_unit: &str,
    newline: &str,
) -> Result<String> {
    let prop_indent = if let Some(first) = obj.properties.first() {
        prop_indent_in(obj_text, obj, first, obj_indent, indent_unit)
    } else {
        format!("{obj_indent}{indent_unit}")
    };
    let rendered_value = render_json(value, &prop_indent, indent_unit, newline)?;
    let key_literal = serde_json::to_string(key).map_err(CoreError::from)?;
    let entry = format!("{prop_indent}{key_literal}: {rendered_value}");

    let close = obj.range.end - 1;
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    if let Some(last) = obj.properties.last() {
        let after_last = last.range().end;
        if find_next_comma(obj_text, after_last, close).is_none() {
            edits.push((after_last, after_last, ",".to_string()));
        }
    }

    let mut inserted_on_close_line = false;
    if let Some(rel_newline) = obj_text[..close].rfind('\n') {
        let line_start = rel_newline + 1;
        if line_start > obj.range.start + 1
            && obj_text[line_start..close]
                .chars()
                .all(|c| c == ' ' || c == '\t')
        {
            edits.push((line_start, line_start, format!("{entry}{newline}")));
            inserted_on_close_line = true;
        }
    }
    if !inserted_on_close_line {
        edits.push((
            close,
            close,
            format!("{newline}{entry}{newline}{obj_indent}"),
        ));
    }
    Ok(apply_edits(obj_text, edits))
}

pub(crate) fn jsonc_remove(text: &str, segments: &[String]) -> Result<(String, bool)> {
    let root = parse_root(text)?;
    let range = root.range();
    let indent_unit = detect_indent_unit(text);
    let newline = detect_newline(text);
    let (edited, removed) = remove_object_text(
        &text[range.start..range.end],
        segments,
        &indent_unit,
        newline,
    )?;
    if !removed {
        return Ok((text.to_string(), false));
    }
    let result = format!("{}{}{}", &text[..range.start], edited, &text[range.end..]);
    parse_root(&result)?;
    Ok((result, true))
}

fn remove_object_text(
    obj_text: &str,
    segments: &[String],
    indent_unit: &str,
    newline: &str,
) -> Result<(String, bool)> {
    let parsed = parse_root(obj_text)?;
    let obj = parsed
        .as_object()
        .ok_or_else(|| CoreError::InvalidConfig("objeto JSONC esperado".into()))?;
    let Some(key) = segments.first() else {
        return Err(CoreError::Internal("caminho JSONC vazio".into()));
    };
    let Some(index) = obj
        .properties
        .iter()
        .position(|prop| prop.name.as_str() == key.as_str())
    else {
        return Ok((obj_text.to_string(), false));
    };
    let prop = &obj.properties[index];

    if segments.len() > 1 {
        let Some(child) = prop.value.as_object() else {
            return Ok((obj_text.to_string(), false));
        };
        let child_range = child.range;
        let (edited_child, removed) = remove_object_text(
            &obj_text[child_range.start..child_range.end],
            &segments[1..],
            indent_unit,
            newline,
        )?;
        if !removed {
            return Ok((obj_text.to_string(), false));
        }
        let result = format!(
            "{}{}{}",
            &obj_text[..child_range.start],
            edited_child,
            &obj_text[child_range.end..]
        );
        return Ok((result, true));
    }

    let _ = (indent_unit, newline);
    let close = obj.range.end - 1;
    let prop_range = prop.range();
    let next_bound = obj
        .properties
        .get(index + 1)
        .map(|next| next.range().start)
        .unwrap_or(close);
    let comma_after = find_next_comma(obj_text, prop.value.range().end, next_bound);
    let mut edits: Vec<(usize, usize, String)> = Vec::new();

    let line_start = line_start_at(obj_text, prop_range.start);
    let line_prefix = &obj_text[line_start..prop_range.start];
    let (line_end_excl, line_full_end) = match obj_text[prop_range.end..].find('\n') {
        Some(offset) => {
            let end_excl = prop_range.end + offset;
            (end_excl, end_excl + 1)
        }
        None => (obj_text.len(), obj_text.len()),
    };

    if let Some(comma_pos) = comma_after {
        let between = &obj_text[prop_range.end..comma_pos];
        let tail = &obj_text[comma_pos + 1..line_end_excl];
        if is_horizontal_ws(line_prefix) && is_horizontal_ws(between) && is_horizontal_ws(tail) {
            edits.push((line_start, line_full_end, String::new()));
        } else {
            edits.push((prop_range.start, prop_range.end, String::new()));
            edits.push((comma_pos, comma_pos + 1, String::new()));
        }
    } else {
        if index > 0 {
            let prev = &obj.properties[index - 1];
            if let Some(comma_pos) =
                find_next_comma(obj_text, prev.value.range().end, prop_range.start)
            {
                edits.push((comma_pos, comma_pos + 1, String::new()));
            }
        }
        let tail = &obj_text[prop_range.end..line_end_excl];
        if line_start > obj.range.start && is_horizontal_ws(line_prefix) && is_horizontal_ws(tail) {
            edits.push((line_start, line_full_end, String::new()));
        } else {
            edits.push((prop_range.start, prop_range.end, String::new()));
        }
    }

    Ok((apply_edits(obj_text, edits), true))
}
