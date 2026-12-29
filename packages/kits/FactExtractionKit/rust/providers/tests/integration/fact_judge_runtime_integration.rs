use fact_extraction_kit::{FactExtractionError, FactJudgeCandidate};
use fact_extraction_kit_providers::fact_judge_package::{FactJudgePackage, JUDGE_MANIFEST_NAME, STUB_JUDGE_TABLE_NAME};
use fact_extraction_kit_providers::fact_judge_runtime::{descriptor, FactJudgeBackendRegistry, RuntimeFactJudge, INPUT_LIMIT};
use model_runtime_kit::{
    ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager, RuntimeFailure,
    RuntimeHostPolicy,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::Arc;

struct JudgeFactory(Arc<FactJudgeBackendRegistry>);
impl ModelRuntimeBackendFactory for JudgeFactory {
    fn load(&self, descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        self.0.backend(descriptor)
    }
}

fn stub_package(root: &std::path::Path, digest: &str) -> FactJudgePackage {
    std::fs::create_dir_all(root).unwrap();
    let table = br#"{"default_confidence":0.25,"entries":[{"template":"sea","fields":{},"confidence":0.75}]}"#;
    std::fs::write(root.join(STUB_JUDGE_TABLE_NAME), table).unwrap();
    let manifest = serde_json::json!({"schema_version":2,"architecture":"stub-judge-v1","prompt_format":"stub",
        "template_sha256":digest,"files_sha256":{"stub_judge_table.json":format!("{:x}", Sha256::digest(table))}});
    std::fs::write(root.join(JUDGE_MANIFEST_NAME), serde_json::to_vec(&manifest).unwrap()).unwrap();
    FactJudgePackage::load(root, digest).unwrap()
}

#[test]
fn judge_refuses_an_over_limit_request() {
    let root = std::env::temp_dir().join(format!("judge-runtime-{}", uuid::Uuid::new_v4()));
    let package = stub_package(&root, "t");
    let descriptor = descriptor(&package).unwrap();
    let registry = Arc::new(FactJudgeBackendRegistry::new());
    registry.register(package, &descriptor.package_id);
    let manager = Arc::new(ModelRuntimeManager::new(1 << 30, RuntimeHostPolicy::Inline, Arc::new(JudgeFactory(registry)), 60_000));
    let judge = RuntimeFactJudge::new(descriptor, manager, "test".into());
    let sea = FactJudgeCandidate { template: "sea".into(), variant: None, fields: BTreeMap::new() };
    let span_text = "a".repeat(INPUT_LIMIT);
    assert_eq!(judge.score(&sea, &span_text),
        Err(FactExtractionError::InferenceFailed("judge model: requestLimitExceeded".into())));
    let _ = std::fs::remove_dir_all(&root);
}
