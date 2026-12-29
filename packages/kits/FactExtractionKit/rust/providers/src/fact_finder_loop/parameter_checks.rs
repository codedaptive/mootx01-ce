//! The checks `FactFinderLoopParameters::from_json` applies to each blank.
use fact_extraction_kit::FactExtractionError;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// The blanks, each with its ruling, in the order the unfilled refusal lists them.
const BLANKS: [(&str, &str); 13] = [
    ("reference_commit", "S-107 (1)"),
    ("window_tokens", "S-105, S-106"),
    ("step_words", "Q-625-SETTING"),
    ("peak_mode", "Q-625-SETTING"),
    ("peak_height", "Q-625-SETTING"),
    ("peak_prominence", "Q-625-SETTING"),
    ("peak_z", "Q-625-SETTING"),
    ("shrink_sides", "Q-625-SETTING"),
    ("trim_words", "Q-625-SETTING"),
    ("drop_rule", "Q-625-SETTING"),
    ("drop", "Q-625-SETTING"),
    ("payload_budget", "S-77 (3), S-101"),
    ("max_targets", "S-109 (1)"),
];

pub(super) fn parameter_refusal(reason: &str) -> FactExtractionError {
    FactExtractionError::InvalidRequest(format!("invalid finder loop parameters: {reason}"))
}

/// Refuses unknown names (code-point order) and unfilled blanks (blank order), in one text when both apply.
pub(super) fn check_names(values: &Map<String, Value>) -> Result<(), FactExtractionError> {
    let unknown: BTreeSet<&str> =
        values.keys().map(String::as_str).filter(|name| !BLANKS.iter().any(|(blank, _)| blank == name)).collect();
    let unfilled: Vec<String> = BLANKS
        .iter()
        .filter(|(name, _)| values.get(*name).unwrap_or(&Value::Null).is_null())
        .map(|(name, ruling)| format!("{name} ({ruling})"))
        .collect();
    let mut problems = Vec::new();
    if !unknown.is_empty() {
        problems.push(format!("unknown blanks: {}", unknown.into_iter().collect::<Vec<_>>().join(", ")));
    }
    if !unfilled.is_empty() {
        problems.push(format!("unfilled blanks: {}", unfilled.join(", ")));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(parameter_refusal(&problems.join("; ")))
    }
}

/// An integer literal in 1..=i64::MAX, the range Swift's `JSONIntegerLiteral.int64` reads: serde_json reads a
/// fraction or an exponent as a float, which `as_i64` refuses.
pub(super) fn count(values: &Map<String, Value>, name: &str) -> Result<usize, FactExtractionError> {
    values
        .get(name)
        .and_then(Value::as_i64)
        .filter(|value| *value >= 1)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| parameter_refusal(&format!("{name} must be an int at least 1")))
}

pub(super) fn number(values: &Map<String, Value>, name: &str) -> Result<f64, FactExtractionError> {
    values.get(name).and_then(Value::as_f64).ok_or_else(|| parameter_refusal(&format!("{name} must be a number")))
}

pub(super) fn mode<T: Copy>(values: &Map<String, Value>, name: &str, allowed: &[(&str, T)]) -> Result<T, FactExtractionError> {
    let value = values.get(name).and_then(Value::as_str);
    allowed.iter().find(|(text, _)| Some(*text) == value).map(|(_, mode)| *mode).ok_or_else(|| {
        let names: Vec<&str> = allowed.iter().map(|(text, _)| *text).collect();
        parameter_refusal(&format!("{name} must be one of {}", names.join(", ")))
    })
}

/// Python's `str.isspace` set, which the reference's commit check strips.
pub(super) fn is_python_space(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | '\u{1c}'..='\u{20}' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}
