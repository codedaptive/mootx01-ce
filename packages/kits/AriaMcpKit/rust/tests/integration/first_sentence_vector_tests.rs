// codechi:test zit
//! First-sentence vectors from Tests/Conformance/first_sentence_fixtures.json, run through the truncator and both row renderers.

use aria_mcp::result_composer::{self, CandidateRowData};

use crate::composer_fixture_support::{decode_candidate_row, fixture_path};

fn first_sentence_cases() -> Vec<serde_json::Value> {
    let path = fixture_path().with_file_name("first_sentence_fixtures.json");
    let data = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read fixture at {}: {}", path.display(), e));
    let root: serde_json::Value = serde_json::from_str(&data)
        .expect("first_sentence_fixtures.json must be valid JSON");
    let cases = root["cases"].as_array().expect("fixture must have a cases array").clone();
    assert!(!cases.is_empty(), "first-sentence fixture must have cases");
    cases
}

fn first_sentence_row(input: &str) -> CandidateRowData {
    decode_candidate_row(&serde_json::json!({
        "id": "VECTOR-ID",
        "subject": "VECTOR-SUBJECT",
        "bestSpan": input,
        "eventTime": ""
    }))
}

#[test]
fn first_sentence_vectors_truncator() {
    let mut failures = Vec::new();
    for case in first_sentence_cases() {
        let name = case["name"].as_str().expect("case name must be a string");
        let input = case["input"].as_str().expect("case input must be a string");
        let expected = case["expected"].as_str().expect("case expected must be a string");
        let actual = result_composer::truncate_first_sentence(input);
        if actual.as_bytes() != expected.as_bytes() {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
        // Idempotent: the renderers apply the truncator again to its own output.
        let again = result_composer::truncate_first_sentence(expected);
        if again.as_bytes() != expected.as_bytes() {
            failures.push(format!("{name}: not idempotent, {expected:?} gave {again:?}"));
        }
    }
    assert!(failures.is_empty(), "first-sentence truncator mismatches:\n{}", failures.join("\n"));
}

#[test]
fn first_sentence_vectors_structured_row() {
    let mut failures = Vec::new();
    for case in first_sentence_cases() {
        let name = case["name"].as_str().expect("case name must be a string");
        let input = case["input"].as_str().expect("case input must be a string");
        let expected = case["expected"].as_str().expect("case expected must be a string");
        let object = result_composer::structured_row_object(&first_sentence_row(input));
        let actual = object.get("bestSpan");
        let expected_value = if expected.is_empty() { None } else { Some(serde_json::json!(expected)) };
        if actual != expected_value.as_ref() {
            failures.push(format!("{name}: expected {expected_value:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "structured row mismatches:\n{}", failures.join("\n"));
}

#[test]
fn first_sentence_vectors_text_row() {
    let mut failures = Vec::new();
    for case in first_sentence_cases() {
        let name = case["name"].as_str().expect("case name must be a string");
        let input = case["input"].as_str().expect("case input must be a string");
        let expected = case["expected"].as_str().expect("case expected must be a string");
        let rendered = result_composer::render_s1_row(&first_sentence_row(input));
        let columns: Vec<&str> = rendered.split(" · ").collect();
        let expected_column = if expected.is_empty() { "-" } else { expected };
        if columns.len() != 6 || columns.get(2).copied() != Some(expected_column) {
            failures.push(format!("{name}: expected 6 columns and bestSpan {expected_column:?}, got {columns:?}"));
        }
    }
    assert!(failures.is_empty(), "text row mismatches:\n{}", failures.join("\n"));
}
