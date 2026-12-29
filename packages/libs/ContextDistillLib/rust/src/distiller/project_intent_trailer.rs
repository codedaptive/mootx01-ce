//! `project_intent_trailer`: the source-anchored, type-context-safe trailer projection.

use serde_json::{json, Map, Value};
use crate::python_text::{is_python_whitespace, py_casefold};
use super::check_entity_context::check_entity_context;
use super::check_locative_context::check_locative_context;
use super::fullmatch::{date_re_fullmatch, quantity_value_re_fullmatch};
use super::trailer_grammar::{match_trailer_grammar, split_trailer_fields};
use super::source_occurrences::source_occurrences;

/// Labels that are opaque taxonomy terms — always rejected.
/// Mirrors Python: `{"kind", "fdc"}`.
const OPAQUE_LABELS: &[&str] = &["kind", "fdc"];

/// Labels with source-anchoring rules.
/// Mirrors Python: `{"entity", "place", "country", "date", "quantity"}`.
const SUPPORTED_LABELS: &[&str] = &["entity", "place", "country", "date", "quantity"];

/// Project only source-anchored, type-context-safe trailer fields.
///
/// Returns `(projected_trailer, projection_dict)` where:
///   - `projected_trailer` is the rebuilt `(*[ field: value, ... ]*)` string
///     (empty if no field was accepted).
///   - `projection_dict` is `{"accepted": [...], "rejected": [...]}`.
///
/// The `excluded_source_spans` key is NOT added here — the caller
/// (`ContextDistiller::distill`) adds it after calling this function, mirroring
/// Python's `projection["excluded_source_spans"] = excluded_projection_spans`.
///
/// Mirrors Python `project_intent_trailer(source, trailer)`.
pub fn project_intent_trailer(
    source_chars: &[char],
    trailer: &str,
) -> (String, Map<String, Value>) {
    let mut accepted: Vec<Value> = Vec::new();
    let mut rejected: Vec<Value> = Vec::new();

    // Mirrors Python: if not trailer: return "", {"accepted": [], "rejected": []}
    if trailer.is_empty() {
        let mut d = Map::new();
        d.insert("accepted".into(), json!([]));
        d.insert("rejected".into(), json!([]));
        return (String::new(), d);
    }

    // Mirror Python: match = re.fullmatch(r"\(\*\[\s*(.*?)\s*\]\*\)", trailer, re.DOTALL)
    let trailer_chars: Vec<char> = trailer.chars().collect();
    let inner_range = match match_trailer_grammar(&trailer_chars) {
        None => {
            rejected.push(json!({"raw": trailer, "reason": "invalid-trailer-grammar"}));
            let mut d = Map::new();
            d.insert("accepted".into(), Value::Array(accepted));
            d.insert("rejected".into(), Value::Array(rejected));
            return (String::new(), d);
        }
        Some(r) => r,
    };

    // Inner text: trailer_chars[inner_range], then .strip() (mirrors re.DOTALL inner).
    // Python: match.group(1) is the captured group between (*[ and ]*), with the
    // leading and trailing \s stripped by the `\s*(.*?)\s*` pattern.
    // We take the raw inner and trim manually.
    let inner_raw: String = trailer_chars[inner_range].iter().collect();
    let inner_str = inner_raw.trim_matches(is_python_whitespace).to_string();

    // Mirror Python: raw_fields = re.split(r",\s*(?=[A-Za-z][A-Za-z0-9_-]*\s*:)", inner)
    let raw_fields = split_trailer_fields(&inner_str);

    for raw in &raw_fields {
        // Mirror Python: field = raw.strip(); if not field: continue
        let field = raw.trim_matches(is_python_whitespace).to_string();
        if field.is_empty() { continue; }

        // Mirror Python: if ":" not in field: rejected; continue
        let colon_pos = match field.find(':') {
            None => {
                rejected.push(json!({"raw": field, "reason": "invalid-field"}));
                continue;
            }
            Some(p) => p,
        };

        // Mirror Python: label, value = (part.strip() for part in field.split(":", 1))
        //   label = label.casefold()
        let label_raw = field[..colon_pos].trim_matches(is_python_whitespace).to_string();
        let value = field[colon_pos + 1..].trim_matches(is_python_whitespace).to_string();
        let label: String = py_casefold(&label_raw.chars().collect::<Vec<_>>()).iter().collect();

        let occurrences = source_occurrences(source_chars, &value);

        // Determine rejection reason.
        let reason: Option<&str> = if OPAQUE_LABELS.contains(&label.as_str()) {
            // Mirror Python: if label in {"kind", "fdc"}: reason = "opaque-taxonomy"
            Some("opaque-taxonomy")
        } else if !SUPPORTED_LABELS.contains(&label.as_str()) {
            // Mirror Python: elif label not in {...}: reason = "unsupported-field-type"
            Some("unsupported-field-type")
        } else if occurrences.is_empty() {
            // Mirror Python: elif not occurrences: reason = "not-source-anchored"
            Some("not-source-anchored")
        } else if label == "entity" {
            // Mirror Python: entity context checks.
            check_entity_context(source_chars, &value, &occurrences)
        } else if label == "place" || label == "country" {
            // Mirror Python: place/country context checks.
            check_locative_context(source_chars, &value, &label)
        } else if label == "date" {
            // Mirror Python: elif label == "date" and not DATE_RE.fullmatch(value):
            if !date_re_fullmatch(&value) { Some("unsafe-date-context") } else { None }
        } else if label == "quantity" {
            // Mirror Python: elif label == "quantity" and not QUANTITY_VALUE_RE.fullmatch(value):
            if !quantity_value_re_fullmatch(&value) { Some("unsafe-quantity-context") } else { None }
        } else {
            None
        };

        // Mirror Python: item = {"field": label, "value": value, "raw": field}
        //   if reason: item["reason"] = reason; rejected.append(item)
        //   else: accepted.append(item)
        if let Some(r) = reason {
            rejected.push(json!({"field": label, "value": value, "raw": field, "reason": r}));
        } else {
            accepted.push(json!({"field": label, "value": value, "raw": field}));
        }
    }

    // Mirror Python: if accepted: projected = "(*[ field: value, ... ]*)"
    let projected = if !accepted.is_empty() {
        let body = accepted.iter().map(|item| {
            let f = item["field"].as_str().unwrap_or("");
            let v = item["value"].as_str().unwrap_or("");
            format!("{}: {}", f, v)
        }).collect::<Vec<_>>().join(", ");
        format!("(*[ {} ]*)", body)
    } else {
        String::new()
    };

    let mut d = Map::new();
    d.insert("accepted".into(), Value::Array(accepted));
    d.insert("rejected".into(), Value::Array(rejected));
    (projected, d)
}
