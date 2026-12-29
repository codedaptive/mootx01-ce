use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::cross_encoder_judge_text::CROSS_ENCODER_PROMPT_FORMAT;
use fact_extraction_kit_providers::fact_judge_package::CROSS_ENCODER_ARCHITECTURE;
use fact_extraction_kit_providers::FactJudgePackage;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::support::{fixture, manifest, package, refusal, DIGEST};

#[test]
fn fixture_sha256_pins() {
    for (name, digest) in [
        ("cross_encoder_judge_v1.json", "aad5aefcc79b58c5730a34b0730716c56eae7b2c4c7b861862739bbe99c54361"),
        ("cross_encoder_tokenizer_v1.json", "6b0e712a2c1d21c1aeb78a5206d0e8cab3637d4ac0cfae40c3d7cb3d4ffa9995"),
    ] { assert_eq!(format!("{:x}", Sha256::digest(fixture(name))), digest); }
}

#[test]
fn manifest_acceptance() {
    let dir = package(&fixture("cross_encoder_tokenizer_v1.json"), manifest());
    let loaded = FactJudgePackage::load(dir.path(), DIGEST).unwrap();
    assert_eq!(loaded.architecture, "cross-encoder-judge-v1");
    assert_eq!(loaded.runtime.as_deref(), Some("onnx"));
    assert_eq!(loaded.prompt_format, "cross-encoder-nli-chunkmax-v2");
    assert_eq!(CROSS_ENCODER_ARCHITECTURE, "cross-encoder-judge-v1");
    assert_eq!(CROSS_ENCODER_PROMPT_FORMAT, "cross-encoder-nli-chunkmax-v1");
}

#[test]
fn manifest_refusals() {
    let with = |key: &str, value: Value| { let mut m = manifest(); m[key] = value; m };
    let without = |key: &str| { let mut m = manifest(); m.as_object_mut().unwrap().remove(key); m };
    let cases = [
        (with("runtime", json!("coreai")), "judge package is for the coreai runtime; this port runs onnx"),
        (without("runtime"), "judge package names no runtime"),
        (with("runtime", json!("other")), "unsupported judge runtime"),
        (with("prompt_format", json!("cross-encoder-nli-chunkmax-v1")), "judge prompt_format is not the architecture's own"),
        (without("max_tokens"), "judge package names no max_tokens"),
        (with("max_tokens", json!(0)), "judge max_tokens is outside 1...2047"),
        (with("max_tokens", json!(2048)), "judge max_tokens is outside 1...2047"),
        (with("max_tokens", json!(-1)), "judge max_tokens is outside 1...2047"),
        (with("max_tokens", json!(1.5)), "judge manifest is invalid"),
        (with("files", json!({"model":"model.onnx"})), "judge files name the wrong roles"),
        (with("files", json!({"base":"model.onnx", "tokenizer":"tokenizer.json"})), "judge files name the wrong roles"),
        (with("files", json!({"model":"missing.onnx", "tokenizer":"tokenizer.json"})), "judge files name a file files_sha256 does not pin"),
    ];
    let tokenizer = fixture("cross_encoder_tokenizer_v1.json");
    for (m, reason) in cases {
        match refusal(&tokenizer, m.clone()) {
            FactExtractionError::InvalidRequest(actual) => assert_eq!(actual, reason, "{m}"),
            other => panic!("{m}: {other:?}"),
        }
    }
}

#[test]
fn onnx_manifest_rejects_an_extra_role() {
    let mut m = manifest();
    m["files"]["config"] = json!("model.onnx");
    match refusal(&fixture("cross_encoder_tokenizer_v1.json"), m) {
        FactExtractionError::InvalidRequest(reason) => assert_eq!(reason, "judge files name the wrong roles"),
        other => panic!("{other:?}"),
    }
}
