use fact_extraction_kit_providers::fact_judge_admission::admit_judge;
use fact_extraction_kit_providers::fact_judge_package::{FactJudgePackage, JUDGE_MANIFEST_NAME};
use fact_extraction_kit_providers::fact_judge_runtime;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

#[test]
fn a_judge_with_a_receipt_as_its_model_is_not_admitted() {
    use sha2::{Digest, Sha256};

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let tokenizer = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../Tests/Conformance/cross_encoder_tokenizer_v1.json")).unwrap();
    let receipt = br#"{"schema_version":1,"measured_peak_bytes":1000000000}"#;
    let files: [(&str, &[u8]); 3] = [
        ("model.onnx", b"onnx"), ("tokenizer.json", &tokenizer), ("export-receipt.json", receipt),
    ];
    let mut pins = serde_json::Map::new();
    for (name, bytes) in files {
        std::fs::write(root.join(name), bytes).unwrap();
        pins.insert(name.into(), serde_json::json!(format!("{:x}", Sha256::digest(bytes))));
    }
    let mut manifest = serde_json::json!({"schema_version": 2, "architecture": "cross-encoder-judge-v1",
        "runtime": "onnx", "prompt_format": "cross-encoder-nli-chunkmax-v2", "template_sha256": "t",
        "files": {"model": "model.onnx", "tokenizer": "tokenizer.json"}, "max_tokens": 512,
        "files_sha256": pins});
    let manifest_path = root.join(JUDGE_MANIFEST_NAME);
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let package = FactJudgePackage::load(root, "t").unwrap();
    let mut descriptor = fact_judge_runtime::descriptor(&package).unwrap();

    manifest["files"]["model"] = serde_json::json!("export-receipt.json");
    let bytes = serde_json::to_vec(&manifest).unwrap();
    std::fs::write(&manifest_path, &bytes).unwrap();
    let asset = descriptor.assets.iter_mut().find(|asset| asset.name == "judge/judge_manifest.json").unwrap();
    asset.sha256 = format!("{:x}", Sha256::digest(&bytes));
    asset.bytes = i64::try_from(bytes.len()).unwrap();
    descriptor.installed_bytes = descriptor.assets.iter().map(|asset| asset.bytes).sum();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    assert_eq!(descriptor.validate_assets(), Ok(()));
    assert_eq!(admit_judge(&descriptor, Some("t")).err(), Some(RuntimeFailure::UnsupportedPackage));
}
