use std::path::PathBuf;
use std::sync::Arc;
use model_runtime_kit::*;
use sha2::{Digest, Sha256};

use super::RuntimeFactExtractor;

/// A real manager over `factory` that admits up to `limit_bytes`, with one
/// stub package (estimated peak 1,024 bytes) whose weights sit in a fresh
/// temporary folder, returned so the test removes it. Swift twin:
/// `RuntimeFactExtractorEnvelopeTests.extractor(answering:factory:limitBytes:)`.
pub(super) fn extractor(factory: Arc<dyn ModelRuntimeBackendFactory>, limit_bytes: i64) -> (RuntimeFactExtractor, PathBuf) {
    let root = std::env::temp_dir().join(format!("envelope-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let weights = b"weights";
    std::fs::write(root.join("model.bin"), weights).unwrap();
    let asset = ModelAsset::new("model.bin", root.join("model.bin").display().to_string(),
        format!("{:x}", Sha256::digest(weights)), weights.len() as i64);
    let mut descriptor = ModelPackageDescriptor { package_id: String::new(), checkpoint_revision: "r1".into(),
        assets: vec![asset], tokenizer_hash: String::new(), architecture: "stub".into(), precision: "fp32".into(),
        backend_abi: "stub-v1".into(), adapter_version: "1".into(),
        supported_task_kinds: ["structured-generation".to_string()].into_iter().collect(),
        languages: ["en".to_string()].into_iter().collect(), input_limit: 65_536, output_limit: 1_024,
        installed_bytes: weights.len() as i64, estimated_peak_bytes: 1_024 };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let manager = Arc::new(ModelRuntimeManager::new(limit_bytes, RuntimeHostPolicy::Inline, factory, 60_000));
    let extractor = RuntimeFactExtractor::new(fact_extraction_kit::FactExtractorModelSpec { provider_id: "test".into(),
        model_id: "tiny".into(), model_version: "1".into(), schema_version: "1".into(),
        extractor_kind: fact_extraction_kit::FactExtractorKind::SpecializedModel,
        maximum_input_characters: 10_000, maximum_facts_per_source: 8 }, manager, descriptor, "owner".into(), 0);
    (extractor, root)
}

/// A factory whose load always fails, for tests that end before a backend loads.
pub(super) struct Unreachable;
impl ModelRuntimeBackendFactory for Unreachable {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}
