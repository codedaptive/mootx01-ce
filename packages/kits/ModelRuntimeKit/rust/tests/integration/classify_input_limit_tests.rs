// codechi:test zit
use model_runtime_kit::test_seams;
use model_runtime_kit::{
    ClassificationRequest, ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory,
    ModelRuntimeManager, RuntimeClassification, RuntimeFailure, RuntimeGeneration, RuntimeHostPolicy,
    RuntimeLabel, RuntimeMemorySample, RuntimeSession, StructuredGenerationRequest, now_millis,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use uuid::Uuid;

struct NoFactory;

impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor)
        -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

struct InferenceBackend {
    calls: Arc<AtomicUsize>,
}

impl ModelRuntimeBackend for InferenceBackend {
    fn classify(&mut self, request: &ClassificationRequest, _: &AtomicBool)
        -> Result<RuntimeClassification, RuntimeFailure> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(RuntimeClassification {
            request_id: request.request_id, scores: vec![], covered_labels: 0, truncated: false,
        })
    }

    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool)
        -> Result<RuntimeGeneration, RuntimeFailure> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(RuntimeGeneration {
            bytes: vec![], stop_reason: "stop".into(), input_tokens: None, output_tokens: None,
        })
    }

    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }

    fn unload(&mut self) {}
}

fn seed_session(manager: &ModelRuntimeManager, calls: &Arc<AtomicUsize>) -> RuntimeSession {
    let descriptor = ModelPackageDescriptor {
        package_id: "limit-pkg".into(), checkpoint_revision: "r1".into(), assets: vec![],
        tokenizer_hash: "t".into(), architecture: "a".into(), precision: "p".into(),
        backend_abi: "abi".into(), adapter_version: "1".into(),
        supported_task_kinds: ["classification".to_string(), "structured-generation".to_string()].into(),
        languages: ["en".to_string()].into(), input_limit: 8, output_limit: 16,
        installed_bytes: 1, estimated_peak_bytes: 1,
    };
    let backend = Box::new(InferenceBackend { calls: Arc::clone(calls) }) as Box<dyn ModelRuntimeBackend>;
    test_seams::seed_registered_session(manager, descriptor, backend)
}

fn labels(ids: &[&str]) -> Vec<RuntimeLabel> {
    ids.iter().map(|id| RuntimeLabel { id: (*id).into(), text: (*id).into() }).collect()
}

fn classification(text: &str, labels: Vec<RuntimeLabel>, limit: usize) -> ClassificationRequest {
    ClassificationRequest {
        request_id: Uuid::new_v4(), text: text.into(), labels, multi_label: false,
        task_recipe: "r".into(), limit, deadline_millis: now_millis() + 300,
    }
}

fn manager() -> ModelRuntimeManager {
    ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker, Arc::new(NoFactory), 3_600_000)
}

#[test]
fn classify_checks_text_and_labels_against_the_descriptor_before_the_backend_runs() {
    let rows: [(&str, ClassificationRequest, Result<(), RuntimeFailure>, usize); 6] = [
        ("text one byte over input_limit", classification("123456789", labels(&["a"]), 2),
            Err(RuntimeFailure::RequestLimitExceeded), 0),
        ("text exactly input_limit", classification("12345678", labels(&["a"]), 2), Ok(()), 1),
        ("no labels", classification("x", labels(&[]), 2), Err(RuntimeFailure::InferenceFailed), 0),
        ("labels over limit", classification("x", labels(&["a", "b", "c"]), 2),
            Err(RuntimeFailure::InferenceFailed), 0),
        ("limit zero", classification("x", labels(&["a"]), 0), Err(RuntimeFailure::InferenceFailed), 0),
        ("duplicate label IDs", classification("x", labels(&["a", "a"]), 2),
            Err(RuntimeFailure::InferenceFailed), 0),
    ];
    for (name, request, expected, expected_calls) in rows {
        let manager = manager();
        let calls = Arc::new(AtomicUsize::new(0));
        let session = seed_session(&manager, &calls);
        let result = manager.classify(&session, &request).map(|_| ());
        assert_eq!(result, expected, "{name}");
        assert_eq!(calls.load(Ordering::SeqCst), expected_calls, "{name}");
    }
}

#[test]
fn over_limit_input_is_refused_while_the_package_is_busy() {
    let manager = manager();
    let calls = Arc::new(AtomicUsize::new(0));
    let session = seed_session(&manager, &calls);
    test_seams::mark_busy(&manager, "limit-pkg");

    let classified = manager.classify(&session, &classification("123456789", labels(&["a"]), 2));
    assert_eq!(classified.map(|_| ()), Err(RuntimeFailure::RequestLimitExceeded), "classify");

    let generation = StructuredGenerationRequest {
        request_id: Uuid::new_v4(), rendered_input: b"123456789".to_vec(),
        maximum_output_tokens: 4, deadline_millis: now_millis() + 300,
    };
    let generated = manager.generate(&session, &generation);
    assert_eq!(generated.map(|_| ()), Err(RuntimeFailure::RequestLimitExceeded), "generate");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
