// codechi:test rit
//! Unit twins for the claim renderer and tokenizer. The tokenizer tests write
//! only a small tokenizer file in a fresh temporary directory. Tests that read
//! committed fixtures or write packages are in
//! `tests/integration/cross_encoder_judge_integration.rs`.
use fact_extraction_kit::FactJudgeCandidate;
use fact_extraction_kit_providers::cross_encoder_judge_text::claim;
use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::cross_encoder_judge::CrossEncoderTokenizer;
use serde_json::{json, Value};

#[test]
fn claim_escapes_as_python_ensure_ascii() {
    let c = FactJudgeCandidate {
        template: "event".into(), variant: None,
        fields: [("text".into(), "é“😀\u{007f}\u{0001}\t\"\\".into())].into_iter().collect(),
    };
    assert_eq!(claim(&c), r#"{"fields": {"text": "\u00e9\u201c\ud83d\ude00\u007f\u0001\t\"\\"}, "template": "event"}"#);
}

pub(super) fn minimal_tokenizer() -> Value {
    json!({
        "version": "1.0", "truncation": null, "padding": null,
        "added_tokens": [
            {"id": 0, "content": "[PAD]", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true},
            {"id": 1, "content": "[CLS]", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true},
            {"id": 2, "content": "[SEP]", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true},
            {"id": 3, "content": "[UNK]", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true}
        ],
        "normalizer": {"type": "Sequence", "normalizers": [
            {"type": "Replace", "pattern": {"Regex": "\\s{2,}|[\\n\\r\\t]"}, "content": " "},
            {"type": "NFC"},
            {"type": "Strip", "strip_left": false, "strip_right": true}
        ]},
        "pre_tokenizer": {"type": "Metaspace", "replacement": "\u{2581}", "prepend_scheme": "always", "split": true},
        "post_processor": {
            "type": "TemplateProcessing",
            "single": [
                {"SpecialToken": {"id": "[CLS]", "type_id": 0}},
                {"Sequence": {"id": "A", "type_id": 0}},
                {"SpecialToken": {"id": "[SEP]", "type_id": 0}}
            ],
            "pair": [
                {"SpecialToken": {"id": "[CLS]", "type_id": 0}},
                {"Sequence": {"id": "A", "type_id": 0}},
                {"SpecialToken": {"id": "[SEP]", "type_id": 0}},
                {"Sequence": {"id": "B", "type_id": 1}},
                {"SpecialToken": {"id": "[SEP]", "type_id": 0}}
            ],
            "special_tokens": {
                "[CLS]": {"id": "[CLS]", "ids": [1], "tokens": ["[CLS]"]},
                "[SEP]": {"id": "[SEP]", "ids": [2], "tokens": ["[SEP]"]}
            }
        },
        "decoder": {"type": "Metaspace", "replacement": "\u{2581}", "prepend_scheme": "always", "split": true},
        "model": {"type": "Unigram", "unk_id": 3, "byte_fallback": false,
            "vocab": [["[PAD]", 0.0], ["[CLS]", 0.0], ["[SEP]", 0.0], ["[UNK]", 0.0], ["\u{2581}a", -1.0]]}
    })
}

fn write_tokenizer(tokenizer: &Value) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("tokenizer.json"), serde_json::to_vec(tokenizer).unwrap()).unwrap();
    dir
}

#[test]
fn minimal_tokenizer_loads() {
    let dir = write_tokenizer(&minimal_tokenizer());
    let tokenizer = CrossEncoderTokenizer::load(&dir.path().join("tokenizer.json")).unwrap();
    assert_eq!(tokenizer.pair_ids("a", "a", 8), vec![1, 4, 2, 4, 2]);
}

#[test]
fn template_special_id_accepted() {
    let mut failures = Vec::new();
    for (special, id, expected) in [
        ("[CLS]", 0, vec![0, 4, 2, 4, 2]),
        ("[SEP]", 0, vec![1, 4, 0, 4, 0]),
        ("[CLS]", 2147483647, vec![2147483647, 4, 2, 4, 2]),
        ("[SEP]", 2147483647, vec![1, 4, 2147483647, 4, 2147483647]),
    ] {
        let mut tokenizer = minimal_tokenizer();
        tokenizer["post_processor"]["special_tokens"][special]["ids"] = json!([id]);
        let dir = write_tokenizer(&tokenizer);
        match CrossEncoderTokenizer::load(&dir.path().join("tokenizer.json")) {
            Ok(tokenizer) => {
                let actual = tokenizer.pair_ids("a", "a", 8);
                if actual != expected {
                    failures.push(format!("{special} {id}: expected {expected:?}, got {actual:?}"));
                }
            },
            Err(error) => failures.push(format!("{special} {id}: load refused: {error:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("; "));
}

#[test]
fn template_special_id_refused() {
    let mut failures = Vec::new();
    for (special, id) in [("[CLS]", -1_i64), ("[SEP]", -1), ("[CLS]", 2147483648), ("[SEP]", 2147483648)] {
        let mut tokenizer = minimal_tokenizer();
        tokenizer["post_processor"]["special_tokens"][special]["ids"] = json!([id]);
        let dir = write_tokenizer(&tokenizer);
        match CrossEncoderTokenizer::load(&dir.path().join("tokenizer.json")) {
            Err(FactExtractionError::InvalidRequest(reason)) if reason == "cross-encoder judge tokenizer is invalid" => {},
            Err(error) => failures.push(format!("{special} {id}: unexpected error {error:?}")),
            Ok(_) => failures.push(format!("{special} {id}: tokenizer accepted")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("; "));
}
