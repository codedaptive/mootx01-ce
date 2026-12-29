//! Shared setup for the lattice classifier tests: the conformance vectors, the
//! shared tokenizer, a stub window scorer with fixed logits, requests and
//! package descriptors.

use lattice_lib_providers::{
    load_prompt_tokenizer, LatticeClassifierBackend, LatticeClassifierShape, LatticeClassifierWindow,
    LatticeWindowScorer,
};
use model_runtime_kit::{ClassificationRequest, ModelAsset, ModelPackageDescriptor, RuntimeFailure, RuntimeLabel};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::{atomic::AtomicBool, Arc, Mutex, OnceLock},
};

pub fn conformance() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance")
}
pub fn vector(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(conformance().join(name)).unwrap()).unwrap()
}
pub fn tokenizer() -> tokenizers::Tokenizer {
    // Parse the shared vocabulary once; each backend keeps its own tokenizer
    // clone so the vector cases do not share mutable runtime state.
    static TOKENIZER: OnceLock<tokenizers::Tokenizer> = OnceLock::new();
    TOKENIZER.get_or_init(|| load_prompt_tokenizer(&conformance().join("gliclass_tokenizer_v1.json")).unwrap()).clone()
}
pub fn strings(value: &Value) -> Vec<String> {
    serde_json::from_value(value.clone()).unwrap()
}
pub fn u32s(value: &Value) -> Vec<u32> {
    serde_json::from_value(value.clone()).unwrap()
}

/// Returns the next window's fixed logits and records every window it saw.
struct StubScorer {
    logits: Vec<Vec<f32>>,
    seen: Arc<Mutex<Vec<LatticeClassifierWindow>>>,
}
impl LatticeWindowScorer for StubScorer {
    fn logits(&mut self, window: &LatticeClassifierWindow, _: &AtomicBool) -> Result<Vec<f32>, RuntimeFailure> {
        let mut seen = self.seen.lock().unwrap();
        seen.push(window.clone());
        Ok(self.logits.get(seen.len() - 1).cloned().unwrap_or_else(|| vec![0.0; window.label_spans.len()]))
    }
}
pub fn backend(
    shape: LatticeClassifierShape,
    logits: Vec<Vec<f32>>,
) -> (LatticeClassifierBackend, Arc<Mutex<Vec<LatticeClassifierWindow>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let scorer = StubScorer { logits, seen: seen.clone() };
    (LatticeClassifierBackend::with_scorer(tokenizer(), shape, Box::new(scorer)), seen)
}
pub fn request(labels: &[String], text: &str) -> ClassificationRequest {
    ClassificationRequest {
        // Built through serde so the tests need no direct uuid dependency.
        request_id: serde_json::from_value(serde_json::json!("00000000-0000-0000-0000-000000000001")).unwrap(),
        text: text.into(),
        labels: labels
            .iter()
            .enumerate()
            .map(|(i, text)| RuntimeLabel { id: format!("l{i}"), text: text.clone() })
            .collect(),
        multi_label: true,
        task_recipe: "test".into(),
        limit: labels.len().max(1),
        deadline_millis: i64::MAX,
    }
}

/// A descriptor that passes `validate_identity` (its package id is derived),
/// with one tokenizer asset at `asset_path`.
pub fn descriptor(architecture: &str, task: &str, asset_path: &str) -> ModelPackageDescriptor {
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(),
        checkpoint_revision: "r".into(),
        assets: vec![ModelAsset::new("tokenizer.json", asset_path, "0".repeat(64), 1)],
        tokenizer_hash: String::new(),
        architecture: architecture.into(),
        precision: "fp32".into(),
        backend_abi: "onnx-gliclass-v1".into(),
        adapter_version: "1".into(),
        supported_task_kinds: [task.into()].into(),
        languages: ["en".into()].into(),
        input_limit: 65_536,
        output_limit: 0,
        installed_bytes: 1,
        estimated_peak_bytes: 1,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}
