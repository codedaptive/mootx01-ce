//! The fixtures for the tests of this folder: a Tiny runtime over a fixed descriptor.
use fact_extraction_kit::{FactExtractorKind, FactExtractorModelSpec};
use fact_extraction_kit_providers::{OnnxTinyPackage, RuntimeFactExtractor};
use model_runtime_kit::{ModelAsset, ModelPackageDescriptor};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(super) fn tiny_runtime() -> Arc<RuntimeFactExtractor> {
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(),
        checkpoint_revision: "tiny-revision".into(),
        assets: OnnxTinyPackage::FILE_NAMES.iter()
            .map(|name| ModelAsset::new(*name, format!("/fixture/{name}"), "0".repeat(64), 1)).collect(),
        tokenizer_hash: "0".repeat(64),
        architecture: OnnxTinyPackage::ARCHITECTURE.into(),
        precision: "onnx".into(),
        backend_abi: OnnxTinyPackage::BACKEND_ABI.into(),
        adapter_version: "fixture".into(),
        supported_task_kinds: ["structured-generation".into()].into(),
        languages: ["en".into()].into(),
        input_limit: 1024,
        output_limit: 1024,
        installed_bytes: 1,
        estimated_peak_bytes: 1,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let spec = FactExtractorModelSpec {
        provider_id: "fixture".into(),
        model_id: "tiny".into(),
        model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 12_000,
        maximum_facts_per_source: 64,
    };
    Arc::new(RuntimeFactExtractor::new(spec, super::super::manager(), descriptor, "fixture".into(), 0))
}

pub(super) fn onnx_gliclass_package(root: &Path) -> PathBuf {
    let (dir, _) = super::test_package(root);
    let member = dir.join("factoid_gliclass");
    std::fs::write(member.join("model.onnx"), b"").unwrap();
    std::fs::write(member.join("model.onnx.data"), b"onnx weights").unwrap();
    let manifest = serde_json::json!({
        "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
        "class_token_pooling": "average", "labels": ["age"], "max_labels": 1, "sequence_length": 1088, "temperature": 1.44,
        "inputs": [
            {"name": "input_high", "dtype": "Float16"}, {"name": "input_mid", "dtype": "Float16"},
            {"name": "input_low", "dtype": "Float16"}, {"name": "attention_mask", "dtype": "Float16"},
            {"name": "label_pool", "dtype": "Float16"}],
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}});
    std::fs::write(member.join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    dir
}

pub(super) const WORD_PIECE_JSON: &str = concat!(
    r#"{"version":"1.0","truncation":null,"padding":null,"added_tokens":[],"normalizer":null,"#,
    r#""pre_tokenizer":null,"post_processor":null,"decoder":null,"model":{"type":"WordPiece","unk_token":"[UNK]","#,
    r###""continuing_subword_prefix":"##","max_input_chars_per_word":100,"vocab":{"[UNK]":0,"<pad>":1}}}"###
);
