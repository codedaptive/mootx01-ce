// codechi:test zit
// Registration, wire dispatch and child failure mapping share the same public host setup.
use model_runtime_kit::{
    mootai_child::MootAIFailure, mootai_wire,
    process_policy::{self, EngineRefusalRule},
    protocol::{MootAIPayload, WorkerRequest, WorkerResponse},
    load_registered_backend, raw_digest, BackendLoader, BackendRegistration, ClassificationRequest, ModelAsset, ModelHost, ModelHostError,
    ModelHostLoaders, ModelLoadState, ModelRuntimeBackend, MootAIOperation,
    RuntimeClassification, RuntimeFailure, RuntimeGeneration, RuntimeMemorySample, StructuredGenerationRequest,
};
use crate::descriptor_setup::descriptor;
use serde_json::json;
use std::sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Arc, Mutex};

struct Backend;
impl ModelRuntimeBackend for Backend {
    fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn observed_memory(&self, now: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now }
    }
    fn unload(&mut self) {}
}

fn request() -> WorkerRequest {
    WorkerRequest { extraction: Some(MootAIPayload::encoding(&json!({"sourceText":"Ada"})).unwrap()),
        ..WorkerRequest::empty(7) }
}

fn operation(name: &'static str, serves: bool) -> MootAIOperation {
    MootAIOperation { name: name.into(), serves: Box::new(move |_| serves), unit: Box::new(|_, _| None),
        answer: Box::new(move |request, _| WorkerResponse::raw_success(request.request_id, name.into())) }
}

#[test]
fn backend_loader_for_selects_one_match_or_catch_all() {
    for (name, matches, catch_all, expected) in [
        ("catch-all", vec![], true, Some("catch-all")),
        ("one match", vec![false, true], true, Some("registered")),
        ("none", vec![false], false, None),
        ("ambiguous", vec![true, true], true, None),
    ] {
        let mut loaders = ModelHostLoaders::default();
        if catch_all { loaders.backends = Some(Box::new(|_, _| Err(ModelHostError::Failed("catch-all".into())))); }
        for serves in matches {
            loaders.register_backend(BackendRegistration { name: "registered".into(), matches: Box::new(move |_| serves),
                load: Box::new(|_, _| Err(ModelHostError::Failed("registered".into()))) });
        }
        let actual = loaders.backend_loader_for(&descriptor()).map(|load| load(&descriptor(), None).err().unwrap());
        assert_eq!(actual, expected.map(|value| ModelHostError::Failed(value.into())), "{name}");
    }
}

#[test]
fn load_registered_backend_applies_the_one_match_rule() {
    // Each row: registrations (matches, loader fails with this name), catch-all, expected outcome
    // ("loaded" or the failure), and the calls each loader takes (registrations in order, then the catch-all).
    for (name, rows, catch_all, expected, expected_calls) in [
        ("none, no catch-all", vec![(false, None)], false, None, vec![0, 0]),
        ("none, catch-all", vec![(false, None)], true, Some(Ok("loaded")), vec![0, 1]),
        ("one match", vec![(false, None), (true, None)], false, Some(Ok("loaded")), vec![0, 1, 0]),
        ("two matches", vec![(true, None), (true, None)], true,
            Some(Err(RuntimeFailure::UnsupportedPackage)), vec![0, 0, 0]),
        ("unknown failure name", vec![(true, Some("noSuchFailure"))], false,
            Some(Err(RuntimeFailure::UnavailableBackend)), vec![1, 0]),
    ] {
        let calls: Vec<Arc<AtomicUsize>> = (0..=rows.len()).map(|_| Arc::new(AtomicUsize::new(0))).collect();
        let loader = |calls: &Arc<AtomicUsize>, failure: Option<&'static str>| -> BackendLoader {
            let calls = Arc::clone(calls);
            Box::new(move |_, _| {
                calls.fetch_add(1, Ordering::SeqCst);
                match failure {
                    Some(failure) => Err(ModelHostError::Failed(failure.into())),
                    None => Ok((Box::new(Backend), None)),
                }
            })
        };
        let registrations: Vec<BackendRegistration> = rows.iter().zip(&calls).map(|(&(matches, failure), calls)|
            BackendRegistration { name: "registered".into(), matches: Box::new(move |_| matches),
                load: loader(calls, failure) }).collect();
        let catch_all = catch_all.then(|| loader(&calls[rows.len()], None));
        let actual = load_registered_backend(&registrations, catch_all.as_ref(), &descriptor(), None)
            .map(|outcome| outcome.map(|_| "loaded"));
        assert_eq!(actual, expected, "{name}");
        assert_eq!(calls.iter().map(|calls| calls.load(Ordering::SeqCst)).collect::<Vec<_>>(), expected_calls, "{name}");
    }
}

#[test]
fn load_backend_uses_registered_loader_and_refuses_ambiguity() {
    let descriptor = descriptor();
    for (name, count, expected) in [("registered", 1, Ok(())),
        ("ambiguous", 2, Err(ModelHostError::NotHosted(descriptor.package_id.clone())))] {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut loaders = ModelHostLoaders::default();
        for _ in 0..count {
            let calls = Arc::clone(&calls);
            loaders.register_backend(BackendRegistration { name: "match".into(), matches: Box::new(|_| true),
                load: Box::new(move |_, _| { calls.fetch_add(1, Ordering::SeqCst); Ok((Box::new(Backend), None)) }) });
        }
        let host = ModelHost::new(loaders);
        assert_eq!(host.load_backend(&descriptor, None), expected, "{name}");
        assert_eq!(calls.load(Ordering::SeqCst), if count == 1 { 1 } else { 0 }, "{name}");
        if count == 2 {
            assert_eq!(host.load_states().iter().find(|s| s.model == descriptor.package_id).map(|s| s.state),
                Some(ModelLoadState::Off), "{name}");
        }
    }
}

#[test]
fn operation_for_selects_first_serving_operation() {
    for (name, rows, expected) in [
        ("first serving", vec![("skip", false), ("first", true), ("second", true)], Some("first")),
        ("none", vec![("skip", false)], None),
    ] {
        let mut loaders = ModelHostLoaders::default();
        for (label, serves) in rows { loaders.register_operation(operation(label, serves)); }
        assert_eq!(loaders.operation_for(&request()).map(|op| op.name.as_str()), expected, "{name}");
    }
}

#[test]
fn answer_dispatches_registered_operation_or_reports_model_off() {
    for (name, registered) in [("registered", true), ("none", false)] {
        let mut loaders = ModelHostLoaders::default();
        if registered { loaders.register_operation(operation("served", true)); }
        let host = ModelHost::new(loaders);
        let response = mootai_wire::answer(&request(), &host);
        if registered {
            assert_eq!(response.raw_output.as_deref(), Some("served"), "{name}");
        } else {
            assert_eq!(response.error_code.as_deref(), Some("modelOff"), "{name}");
            assert_eq!(response.error.as_deref(), Some("mootai serves no operation for this request"), "{name}");
            assert_eq!(mootai_wire::unit_for(&request(), &host), None, "{name}");
        }
    }
}

#[test]
fn backend_loader_validates_assets_before_loading() {
    let path = std::env::temp_dir().join(format!("mrk-wire-{}", uuid::Uuid::new_v4()));
    std::fs::write(&path, b"asset bytes").unwrap();
    let mut valid = descriptor();
    valid.assets = vec![ModelAsset::new("asset", path.display().to_string(), raw_digest(b"asset bytes"), 11)];
    valid.installed_bytes = 11;
    valid.package_id = valid.derived_package_id().unwrap();
    let mut invalid = valid.clone();
    invalid.assets[0].sha256 = "0".repeat(64);
    invalid.package_id = invalid.derived_package_id().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    let loader = mootai_wire::backend_loader(move |_, _| {
        seen.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Backend))
    });
    for (name, descriptor, expected_error, expected_calls) in [
        ("mismatched hash", &invalid, Some(ModelHostError::Failed("assetMismatch".into())), 0),
        ("valid hash", &valid, None, 1),
    ] {
        assert_eq!(loader(descriptor, None).err(), expected_error, "{name}");
        assert_eq!(calls.load(Ordering::SeqCst), expected_calls, "{name}");
    }
    std::fs::remove_file(path).unwrap();
}

// This integration executable has no other process-policy setters.
static REFUSAL_RULE_LOCK: Mutex<()> = Mutex::new(());
struct RestoreRule(EngineRefusalRule);
impl Drop for RestoreRule {
    fn drop(&mut self) { process_policy::set_engine_refusal_rule(self.0); }
}

#[test]
fn backend_loader_with_refusal_obeys_process_rule() {
    let _lock = REFUSAL_RULE_LOCK.lock().unwrap();
    let _restore = RestoreRule(process_policy::engine_refusal_rule());
    let loader = mootai_wire::backend_loader_with_refusal("llmlingua", |_, _| Err(RuntimeFailure::ResourceDenied));
    let descriptor = descriptor();
    for (name, rule, expected) in [
        ("wait", EngineRefusalRule::Wait, ModelHostError::EngineRefused {
            model: "llmlingua".into(), reason: mootai_wire::LOAD_STOPPED_BY_REFUSAL_RULE.into() }),
        ("default", EngineRefusalRule::FallBack, ModelHostError::Failed("resourceDenied".into())),
    ] {
        process_policy::set_engine_refusal_rule(rule);
        assert_eq!(loader(&descriptor, None).err(), Some(expected), "{name}");
    }
}

#[test]
fn answered_failure_maps_wire_codes() {
    for (code, expected) in [
        (Some("unavailable"), RuntimeFailure::UnavailableBackend),
        (Some("waiting"), RuntimeFailure::UnavailableBackend),
        (Some("modelOff"), RuntimeFailure::UnavailableBackend),
        (Some("malformedResponse"), RuntimeFailure::MalformedOutput),
        (Some("needsSubdivision"), RuntimeFailure::RequestLimitExceeded),
        (Some("timedOut"), RuntimeFailure::DeadlineExceeded),
        (Some("invalidRequest"), RuntimeFailure::InferenceFailed),
        (Some("x"), RuntimeFailure::InferenceFailed),
        (None, RuntimeFailure::InferenceFailed),
    ] {
        let failure = MootAIFailure::Answered { code: code.map(str::to_owned), message: "message".into() };
        assert_eq!(failure.runtime_failure(), expected, "{code:?}");
    }
}
