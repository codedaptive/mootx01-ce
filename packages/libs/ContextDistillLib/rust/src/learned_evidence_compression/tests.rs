// codechi:test zit
//! Unit tests for the learned_evidence_compression module.

use super::evidence_span::EvidenceSpan;
use super::llm_lingua_score_result::LLMLinguaScoreResult;
use super::llm_lingua_tokenizer_family::LLMLinguaTokenizerFamily;
use super::llm_lingua_word_score::LLMLinguaWordScore;
use super::token_keep_score::TokenKeepScore;
use super::token_score_result::TokenScoreResult;
use super::llmlingua_project::llmlingua_project;
use super::units::units;
use super::valid::valid;
use serde_json::{json, Value};

#[test]
fn g16_learned_whitespace_units_and_coverage() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/ContextDistillLibTests/Vectors/g16-oracle-parity.json");
    let vectors: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = vectors["sections"]["py_whitespace_tokens"].as_array().unwrap();
    assert!(!cases.is_empty());
    let mut failures = Vec::new();
    for case in cases {
        let source = case["input"].as_str().unwrap();
        let chars: Vec<char> = source.chars().collect();
        let spans = case["expected"]["spans"].as_array().unwrap();
        let expected_spans: Vec<EvidenceSpan> = spans.iter().map(|span| {
            let start = span["start"].as_u64().unwrap() as usize;
            let end = span["end"].as_u64().unwrap() as usize;
            EvidenceSpan::new(start, end, chars[..start].iter().map(|c| c.len_utf8()).sum(),
                chars[..end].iter().map(|c| c.len_utf8()).sum())
        }).collect();
        let actual: Vec<Value> = units(source).iter().map(|unit| json!({
            "start": unit.span.start_scalar, "end": unit.span.end_scalar, "text": unit.text,
        })).collect();
        if json!(actual) != case["expected"]["spans"] {
            failures.push(format!("{}: units differ: {}", case["name"], json!(actual)));
        }
        let token_scores = TokenScoreResult {
            package_id: "parity".into(), tokenizer_id: "parity".into(), recipe_id: "parity".into(),
            covered_spans: expected_spans.clone(), truncated: false,
            scores: expected_spans.iter().enumerate().map(|(token_index, span)| TokenKeepScore {
                token_index, span: span.clone(), keep_score: 1.0,
            }).collect(),
        };
        if !valid(&token_scores, source) {
            failures.push(format!("{}: token coverage rejected Python whitespace", case["name"]));
        }
        let native_scores = LLMLinguaScoreResult {
            package_id: "parity".into(), tokenizer_id: "parity".into(),
            family: LLMLinguaTokenizerFamily::WordPiece,
            words: expected_spans.iter().zip(spans).map(|(span, expected)| LLMLinguaWordScore {
                span: span.clone(), text: expected["text"].as_str().unwrap().into(),
                keep_score: 1.0, chunk_index: 0, budget_token_count: 1,
            }).collect(),
        };
        match llmlingua_project(&native_scores, source, 1.0) {
            Ok((text, retained)) if text == source && retained == expected_spans => {},
            result => failures.push(format!("{}: native coverage: {result:?}", case["name"])),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
