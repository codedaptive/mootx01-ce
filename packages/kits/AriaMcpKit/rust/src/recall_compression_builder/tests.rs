// codechi:test zut
//! Native recall-compression builder tests over the settings fixture.
use serde_json::json;
use context_distill_lib::learned_evidence_compression::TokenScoreRequest;
use crate::test_scratch::ScratchDir;
use super::build;
use super::build_with::build_with;
use super::configured::configured;
use super::fixture_at::fixture_at;

fn fixture() -> (ScratchDir, serde_json::Value) {
    let root = ScratchDir::new("recall-profile");
    std::fs::create_dir_all(root.path()).unwrap();
    let value = fixture_at(root.path());
    (root, value)
}

#[test]
fn profiles_are_lazy_fingerprinted_and_report_their_precision() {
    let (fixture, mut value) = fixture();
    let (small,_,_) = configured(&value).unwrap();
    assert_eq!(small.architecture,"llmlingua2-mbert-onnx");
    assert_eq!(small.precision,"dynamic-int8-w8a8");
    // The charge is the measured peak of the receipt beside the ONNX model.
    assert_eq!(small.estimated_peak_bytes,600_000_000);
    assert_eq!(small.assets.len(),5);
    small.validate_assets().unwrap();
    value["model"] = json!("xlmr");
    let (large,_,_) = configured(&value).unwrap();
    assert_eq!(large.estimated_peak_bytes,600_000_000);
    assert_ne!(small.package_id,large.package_id);
    value["model"] = json!("mbert");
    std::fs::write(fixture.join("cl100k_base.tiktoken"),"changed ranks").unwrap();
    let (changed,_,_) = configured(&value).unwrap();
    assert_ne!(small.package_id,changed.package_id);
    value["precision"] = json!("w8a16");
    assert!(configured(&value).is_err());
}
#[test]
fn llmlingua_is_charged_its_measured_receipt() {
    let rows: [(&str, Option<&str>, Result<(i64, i64), &str>, bool); 7] = [
        ("absent", None, Ok((87, 87)), false),
        ("lab_only", Some(r#"{"schema_version":1,"lab_only":true}"#), Ok((123, 123)), true),
        ("schema 2", Some(r#"{"schema_version":2,"measured_peak_bytes":300000000}"#), Ok((139, 139)), true),
        ("valid", Some(r#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#), Ok((161, 300_000_000)), true),
        ("peak below installed", Some(r#"{"schema_version":1,"measured_peak_bytes":1}"#), Ok((131, 131)), true),
        ("peak past the budget", Some(r#"{"schema_version":1,"measured_peak_bytes":4611686018427387904}"#), Err("the package's peak exceeds the process budget"), true),
        ("dotted model path", Some(r#"{"schema_version":1,"measured_peak_bytes":300000000}"#), Ok((87, 87)), false),
    ];
    for (label, text, expected, joins) in rows {
        let (fixture, mut value) = fixture();
        if label == "dotted model path" {
            value["onnx_model"] = json!(fixture.path().join(".").join("model.onnx"));
        }
        let receipt = fixture.join("model.onnx.export-receipt.json");
        match text {
            Some(text) => std::fs::write(&receipt, text).unwrap(),
            None => std::fs::remove_file(&receipt).unwrap(),
        }
        let described = configured(&value);
        assert_eq!(described.as_ref().map(|(d, _, _)| (d.installed_bytes, d.estimated_peak_bytes)).map_err(|e| *e), expected, "{label}");
        let Ok((descriptor, _, _)) = described else { continue };
        let asset = descriptor.assets.iter().find(|a| a.name == "export-receipt.json");
        assert_eq!(asset.map(|a| a.path.clone()), joins.then(|| receipt.display().to_string()), "{label}: receipt asset");
    }
}
#[test]
fn requested_but_unavailable_stays_registered_for_explicit_fallback() {
    let (fixture, mut value) = fixture();
    value.as_object_mut().unwrap().remove("onnx_model");
    std::fs::write(fixture.join("config.json"),serde_json::to_vec(&json!({"recall_compression":value})).unwrap()).unwrap();
    let scorer = build(fixture.path()).expect("enabled request must remain visible");
    assert!(scorer.count_budget_tokens("test").unwrap_err().contains("missing required"));
    std::fs::write(fixture.join("config.json"),br#"{"recall_compression":{"enabled":false}}"#).unwrap();
    assert!(build(fixture.path()).is_none());
}
/// Explicit opt-in native proof through the same config loader used by the daemon.
/// It loads in this process through the test-only in-process manager, so the
/// receipt measures this process.
#[test]
#[ignore = "requires installed ONNX package and MOOT_LINGUA_SETTINGS"]
fn native_configured_profile_scores_source() {
    let directory = std::path::PathBuf::from(std::env::var_os("MOOT_LINGUA_SETTINGS").expect("settings directory"));
    let scorer = build_with(&directory, crate::process_model_runtime::in_process_manager)
        .expect("configured provider");
    let text = "Jane's birthday is in October. She does not celebrate it at work.";
    let count = scorer.count_budget_tokens(text).unwrap().expect("exact token budget");
    assert!(count > 0);
    // Wall time on purpose: this opt-in smoke test runs a real scorer whose deadline is
    // real elapsed time, so there is no dispatch instant to pass.
    let now = model_runtime_kit::now_millis();
    let request = TokenScoreRequest {block_id:"native-product-smoke".into(),text:text.into(),
        protected_spans:vec![],deadline_millis:now+120_000};
    let result = scorer.score_llmlingua(&request).unwrap().expect("native word scores");
    assert!(!result.words.is_empty());
    assert!(result.words.iter().all(|word|word.keep_score.is_finite()));
    use context_distill_lib::learned_evidence_compression::{compress, AttributedEvidenceBlock, CompressionRequest, CompressionStrategy};
    let block = AttributedEvidenceBlock::new("native-product-smoke", "1", text, "source", vec![]);
    let request = CompressionRequest::new(vec![block],CompressionStrategy::LearnedRequired,
        (count*7/10).max(1),"cl100k_base",10_000).with_retention_rate(0.7);
    let compressed = compress(&request,Some(scorer.as_ref()),now,|_|panic!("native smoke unexpectedly fell back"));
    // kgf-model-lab `shared/common/backend_receipts.py` measures LLMLingua's receipt from this
    // run.
    crate::process_model_runtime::hold_for_receipt_sampling();
    assert_eq!(compressed.strategy_applied,CompressionStrategy::LearnedRequired);
    assert!(compressed.provider_identity.is_some());
    assert!(!compressed.blocks[0].text.is_empty());
    eprintln!("native product profile={} words={} budget_tokens={} actual_tokens={} compressed={:?}",
        result.package_id,result.words.len(),count,compressed.actual_tokens,compressed.blocks[0].text);
}
#[test]
fn legacy_missing_relative_and_mismatched_assets_are_unavailable() {
    let (fixture, mut value) = fixture();
    let original = value.clone();
    value.as_object_mut().unwrap().remove("onnx_model");
    value["safetensors"] = json!(fixture.join("model.onnx"));
    assert!(configured(&value).is_err());
    value = original.clone();
    value["tokenizer_json"] = json!("relative/tokenizer.json");
    assert!(configured(&value).is_err());
    value = original;
    let config = fixture.join("model-config.json");
    std::fs::write(&config, r#"{"model_type":"xlm-roberta"}"#).unwrap();
    value["config_json"] = json!(config);
    assert!(configured(&value).is_err());
    value["model"] = json!("xlmr");
    assert!(configured(&value).is_ok());
}
