use genius_locus_kit::runtime_lattice_scorer::RuntimeLatticeScorer;
use lattice_lib::lattice_scoring::{label_set, LatticeScoreRequest, LatticeScorer};
use model_runtime_kit::{ClassificationRequest, ModelPackageDescriptor, ModelRuntimeBackend,
    ModelRuntimeBackendFactory, ModelRuntimeManager, RuntimeClassification, RuntimeFailure,
    RuntimeGeneration, RuntimeHostPolicy, RuntimeLabel, RuntimeMemorySample, RuntimeScore,
    StructuredGenerationRequest};
use std::sync::{atomic::AtomicBool, Arc, Mutex};

struct RecordingBackend(Arc<Mutex<Vec<RuntimeLabel>>>);

impl ModelRuntimeBackend for RecordingBackend {
    fn classify(&mut self, request: &ClassificationRequest, _: &AtomicBool)
        -> Result<RuntimeClassification, RuntimeFailure> {
        self.0.lock().unwrap().extend(request.labels.clone());
        Ok(RuntimeClassification { request_id: request.request_id,
            scores: request.labels.iter().map(|label| RuntimeScore {
                label_id: label.id.clone(), value: 0.5 }).collect(),
            covered_labels: request.labels.len(), truncated: false })
    }
    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool)
        -> Result<RuntimeGeneration, RuntimeFailure> { Err(RuntimeFailure::InferenceFailed) }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) {}
}

struct RecordingFactory(Arc<Mutex<Vec<RuntimeLabel>>>);
impl ModelRuntimeBackendFactory for RecordingFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Ok(Box::new(RecordingBackend(Arc::clone(&self.0))))
    }
}

#[test]
fn sends_catalog_descriptive_text_for_every_label() {
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: "test".into(), assets: vec![],
        tokenizer_hash: String::new(), architecture: "test".into(), precision: "fp32".into(),
        backend_abi: "test".into(), adapter_version: "1".into(),
        supported_task_kinds: ["classification".into()].into(), languages: ["en".into()].into(),
        input_limit: 4096, output_limit: 0, installed_bytes: 0, estimated_peak_bytes: 1,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let manager = Arc::new(ModelRuntimeManager::new(1000, RuntimeHostPolicy::Inline,
        Arc::new(RecordingFactory(Arc::clone(&recorded))), 3_600_000));
    let scorer = RuntimeLatticeScorer::new(manager, descriptor, "gliclass-candle-fdc-topics-v2",
        "filing", "test", "test", 14);
    let catalog = label_set(1, "en").unwrap();
    let request = LatticeScoreRequest::new("revision", "science text", "500", catalog.clone(), 10, 14);
    scorer.score(&request).unwrap();
    let labels = recorded.lock().unwrap();
    let science = labels.iter().find(|label| label.id == "fdc:500").unwrap();
    let catalog_science = catalog.labels.iter().find(|label| label.label_id == "fdc:500").unwrap();
    assert_eq!(catalog_science.descriptive_text, "Science + Natural history");
    assert_eq!(science.text, "Science + Natural history");
    assert_eq!(labels.len(), catalog.labels.len());
    for label in &catalog.labels {
        assert_eq!(labels.iter().find(|sent| sent.id == label.label_id).unwrap().text,
            label.descriptive_text, "{}", label.label_id);
    }
}
