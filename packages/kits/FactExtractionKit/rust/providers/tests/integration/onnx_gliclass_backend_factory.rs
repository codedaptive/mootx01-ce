use fact_extraction_kit_providers::OnnxGliclassBackendFactory;
use model_runtime_kit::{raw_digest, ModelAsset, ModelPackageDescriptor, ModelRuntimeBackendFactory, RuntimeFailure};
use serde_json::json;
use std::path::Path;

fn descriptor(architecture: &str, assets: Vec<ModelAsset>) -> ModelPackageDescriptor {
    let installed_bytes = assets.iter().map(|asset| asset.bytes).sum();
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: "test".into(), assets,
        tokenizer_hash: String::new(), architecture: architecture.into(), precision: "fp16".into(),
        backend_abi: "onnx-gliclass-v1".into(), adapter_version: "1".into(),
        supported_task_kinds: ["classification".into()].into(), languages: ["en".into()].into(),
        input_limit: 512, output_limit: 0, installed_bytes, estimated_peak_bytes: 1,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}

fn gliclass_onnx_member(folder: &tempfile::TempDir) -> ModelAsset {
    let bytes = serde_json::to_vec(&json!({
        "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
        "labels": ["age", "name"], "max_labels": 2, "sequence_length": 8, "temperature": 1.0,
        "class_token_pooling": "first",
        "inputs": [
            {"name": "input_high", "dtype": "Float16"}, {"name": "input_mid", "dtype": "Float16"},
            {"name": "input_low", "dtype": "Float16"}, {"name": "attention_mask", "dtype": "Float16"},
            {"name": "label_pool", "dtype": "Float16"}],
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}})).unwrap();
    let path = folder.path().join("member_manifest.json");
    std::fs::write(&path, &bytes).unwrap();
    let tokenizer = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance/gliclass_tokenizer_v1.json");
    std::fs::copy(tokenizer, folder.path().join("tokenizer.json")).unwrap();
    std::fs::write(folder.path().join("model.onnx"), "").unwrap();
    ModelAsset::new("member_manifest.json", path.to_str().unwrap(), raw_digest(&bytes), bytes.len() as i64)
}

#[test]
fn onnx_gliclass_backend_factory_refuses_what_is_not_a_gliclass_onnx_member() {
    let folder = tempfile::tempdir().unwrap();
    let rows = [
        ("candle architecture", descriptor("gliclass-candle", vec![gliclass_onnx_member(&folder)])),
        ("no member manifest", descriptor("gliclass-onnx", vec![])),
    ];
    for (case, descriptor) in rows {
        assert_eq!(descriptor.validate_assets(), Ok(()), "{case}: valid package");
        assert_eq!(OnnxGliclassBackendFactory.load(&descriptor).err(), Some(RuntimeFailure::UnsupportedPackage), "{case}");
    }
}
