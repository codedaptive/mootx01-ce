// codechi:test zit
//! Unit tests for the distiller module.

use serde_json::{json, Value};
use crate::complete_content::ReferenceExpansionLimits;
use crate::converter::ContextDistillConverter;
use crate::input::DistillationInput;
use super::context_distiller::ContextDistiller;
use super::combine::combine;
use super::fullmatch::date_re_fullmatch;
use super::project_intent_trailer::project_intent_trailer;
use super::source_occurrences::source_occurrences;

#[test]
fn g16_source_occurrences_full() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/ContextDistillLibTests/Vectors/g16-oracle-parity.json");
    let vectors: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = vectors["sections"]["source_occurrences"].as_array().unwrap();
    assert!(!cases.is_empty());
    let mut failures = Vec::new();
    for case in cases {
        let input = &case["input"];
        let source: Vec<char> = input["source"].as_str().unwrap().chars().collect();
        let actual: Vec<Value> = source_occurrences(&source, input["value"].as_str().unwrap())
            .into_iter().map(|(start, end)| json!({
                "start": start, "end": end, "text": source[start..end].iter().collect::<String>()
            })).collect();
        if json!(actual) != case["expected"] {
            failures.push(format!("{}: expected {}, got {}", case["name"], case["expected"], json!(actual)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn test_combine_both() {
    assert_eq!(combine("core", "(*[ x ]*)"),"core (*[ x ]*)");
}

#[test]
fn test_combine_no_trailer() {
    assert_eq!(combine("core", ""), "core");
}

#[test]
fn test_combine_no_core() {
    assert_eq!(combine("", "(*[ x ]*)"),"(*[ x ]*)");
}

#[test]
fn test_combine_both_empty() {
    assert_eq!(combine("", ""), "");
}

#[test]
fn test_source_occurrences_basic() {
    let chars: Vec<char> = "Hello world".chars().collect();
    let occ = source_occurrences(&chars, "world");
    assert_eq!(occ, vec![(6, 11)]);
}

#[test]
fn test_source_occurrences_case_insensitive() {
    let chars: Vec<char> = "Hello WORLD".chars().collect();
    let occ = source_occurrences(&chars, "world");
    assert_eq!(occ, vec![(6, 11)]);
}

#[test]
fn test_source_occurrences_no_mid_word() {
    // "worlds" should NOT match "world" (mid-word blocked by lookahead).
    let chars: Vec<char> = "worlds".chars().collect();
    let occ = source_occurrences(&chars, "world");
    assert!(occ.is_empty());
}

#[test]
fn test_project_intent_trailer_empty() {
    let chars: Vec<char> = "".chars().collect();
    let (proj, dict) = project_intent_trailer(&chars, "");
    assert!(proj.is_empty());
    assert_eq!(dict["accepted"], json!([]));
    assert_eq!(dict["rejected"], json!([]));
}

#[test]
fn test_project_intent_trailer_invalid_grammar() {
    let chars: Vec<char> = "hello world".chars().collect();
    let (proj, dict) = project_intent_trailer(&chars, "not-a-trailer");
    assert!(proj.is_empty());
    let rejected = dict["rejected"].as_array().unwrap();
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0]["reason"], "invalid-trailer-grammar");
}

#[test]
fn test_project_intent_trailer_opaque() {
    let source = "hello world";
    let chars: Vec<char> = source.chars().collect();
    let (proj, dict) = project_intent_trailer(&chars, "(*[ kind: general works ]*)");
    assert!(proj.is_empty());
    let rejected = dict["rejected"].as_array().unwrap();
    assert_eq!(rejected[0]["reason"], "opaque-taxonomy");
}

#[test]
fn test_project_intent_trailer_not_anchored() {
    let source = "A sunny day";
    let chars: Vec<char> = source.chars().collect();
    // "moon" does not appear in source → not-source-anchored.
    let (proj, dict) = project_intent_trailer(&chars, "(*[ entity: moon ]*)");
    assert!(proj.is_empty());
    let rejected = dict["rejected"].as_array().unwrap();
    assert_eq!(rejected[0]["reason"], "not-source-anchored");
}

#[test]
fn test_date_re_fullmatch_valid() {
    assert!(date_re_fullmatch("2024-10-01"));
    assert!(date_re_fullmatch("2024"));
    assert!(date_re_fullmatch("1/2/2024"));
}

#[test]
fn test_date_re_fullmatch_invalid() {
    assert!(!date_re_fullmatch("not-a-date"));
    assert!(!date_re_fullmatch(""));
}

#[test]
fn test_distiller_smoke() {
    let input = DistillationInput::new("Hello world. This is a test.", "");
    let distiller = ContextDistiller::new(ReferenceExpansionLimits::new(8_388_608, 64));
    let result = distiller.distill(&input, ContextDistillConverter::CompleteFormV6);
    assert!(!result.compact_core.is_empty());
    assert_eq!(result.schema_version, 1);
    assert_eq!(result.converter_version, "distill-plus-v1");
    assert_eq!(result.span_offset_unit, "unicode-code-point");
    assert_eq!(result.span_utf8_offset_unit, "byte");
}
