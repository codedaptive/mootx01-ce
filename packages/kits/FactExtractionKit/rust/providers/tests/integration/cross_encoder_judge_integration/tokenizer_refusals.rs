use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::FactJudgePackage;
use serde_json::{json, Value};

use super::support::{fixture, manifest, package, refusal, DIGEST};

#[test]
fn invalid_tokenizer_refused() {
    let mut changed: Value = serde_json::from_slice(&fixture("cross_encoder_tokenizer_v1.json")).unwrap();
    changed["normalizer"] = json!({"type":"NFC"});
    for bytes in [br#"{"model":{"type":"BPE","vocab":{},"merges":[]}}"#.to_vec(), serde_json::to_vec(&changed).unwrap()] {
        match refusal(&bytes, manifest()) {
            FactExtractionError::InvalidRequest(reason) => assert_eq!(reason, "cross-encoder judge tokenizer is invalid"),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn added_token_conflicts_refused() {
    let original: Value = serde_json::from_slice(&fixture("cross_encoder_tokenizer_v1.json")).unwrap();
    let mut failures = Vec::new();
    for (name, id, content) in [
        ("duplicate id", 0, "[X]"),
        ("duplicate content", 128001, "[PAD]"),
        ("empty content", 128001, ""),
        ("negative id", -1, "[X]"),
    ] {
        let mut changed = original.clone();
        let mut token = changed["added_tokens"][0].clone();
        token["id"] = json!(id);
        token["content"] = json!(content);
        changed["added_tokens"].as_array_mut().unwrap().push(token);
        let dir = package(&serde_json::to_vec(&changed).unwrap(), manifest());
        match FactJudgePackage::load(dir.path(), DIGEST) {
            Err(FactExtractionError::InvalidRequest(reason)) if reason == "cross-encoder judge tokenizer is invalid" => {},
            Err(error) => failures.push(format!("{name}: unexpected error {error:?}")),
            Ok(_) => failures.push(format!("{name}: package accepted")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("; "));
}

#[test]
fn tokenizer_shape_refusals() {
    let original: Value = serde_json::from_slice(&fixture("cross_encoder_tokenizer_v1.json")).unwrap();
    let mut failures = Vec::new();
    for name in [
        "byte fallback", "unk id at vocab count", "metaspace prepend", "metaspace split number",
        "extra strip key", "reversed pair", "two cls ids", "missing pad", "empty vocab piece", "three-element vocab entry",
    ] {
        let mut changed = original.clone();
        match name {
            "byte fallback" => changed["model"]["byte_fallback"] = json!(true),
            "unk id at vocab count" => changed["model"]["unk_id"] = json!(original["model"]["vocab"].as_array().unwrap().len()),
            "metaspace prepend" => changed["pre_tokenizer"]["pretokenizers"][0]["prepend_scheme"] = json!("first"),
            "metaspace split number" => changed["pre_tokenizer"]["pretokenizers"][0]["split"] = json!(1),
            "extra strip key" => changed["normalizer"]["normalizers"][2]["extra"] = json!(true),
            "reversed pair" => changed["post_processor"]["pair"].as_array_mut().unwrap().swap(1, 3),
            "two cls ids" => changed["post_processor"]["special_tokens"]["[CLS]"]["ids"].as_array_mut().unwrap().push(json!(7)),
            "missing pad" => changed["added_tokens"].as_array_mut().unwrap().retain(|token| token["content"] != "[PAD]"),
            "empty vocab piece" => changed["model"]["vocab"][4][0] = json!(""),
            "three-element vocab entry" => changed["model"]["vocab"][4].as_array_mut().unwrap().push(json!(0)),
            _ => unreachable!(),
        }
        let dir = package(&serde_json::to_vec(&changed).unwrap(), manifest());
        match FactJudgePackage::load(dir.path(), DIGEST) {
            Err(FactExtractionError::InvalidRequest(reason)) if reason == "cross-encoder judge tokenizer is invalid" => {},
            Err(error) => failures.push(format!("{name}: unexpected error {error:?}")),
            Ok(_) => failures.push(format!("{name}: package accepted")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("; "));
}
