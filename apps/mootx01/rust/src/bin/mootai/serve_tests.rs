// codechi:test rit
use super::*;
use model_runtime_kit::ModelHostLoaders;

use super::mootai_test_support::{production_source, serve_body};

/// The pipe loop over bytes, nothing hosted: every frame is answered
/// whole, with slots and load states, and the loop ends at the input's end.
#[test]
fn the_pipe_loop_answers_every_frame() {
    let mut input = Vec::new();
    for frame in [r#"{"protocolVersion":6,"requestId":1,"health":{}}"#, r#"{"protocolVersion":5,"requestId":2,"health":{}}"#,
                  r#"{"protocolVersion":6,"requestId":3,"encode":{"model":"arctic-embed-s-w60","textKind":"span","texts":["a"]}}"#,
                  r#"{"protocolVersion":6,"requestId":4,"health":{},"score":{"model":"m","query":"q","passages":[]}}"#] {
        let value: serde_json::Value = serde_json::from_str(frame).unwrap();
        write_frame(&mut input, &value).unwrap();
    }
    let output = Arc::new(Mutex::new(Vec::new()));
    serve(Arc::new(ModelHost::new(ModelHostLoaders::default())), std::io::Cursor::new(input), Arc::clone(&output)).unwrap();
    let bytes = output.lock().unwrap().clone();
    let mut reader = std::io::Cursor::new(bytes);
    let mut answers = std::collections::BTreeMap::new();
    while let Some(answer) = read_frame_or_eof::<WorkerResponse>(&mut reader).unwrap() { answers.insert(answer.request_id, answer); }
    assert_eq!(answers.len(), 4);
    assert!(answers.values().all(|a| a.slots.is_some() && a.load_state.is_some()));
    assert_eq!(answers[&1].error, None);
    assert_eq!(answers[&2].error.as_deref(), Some("unsupported mootai protocol 5"));
    assert_eq!(answers[&3].error_code.as_deref(), Some("modelOff"));
    assert_eq!(answers[&4].error.as_deref(), Some("mootai request must select exactly one operation"));
}

/// The loop's end unloads with the bound, never with the unbounded form.
#[test]
fn the_serve_loop_unloads_within_the_bound() {
    let body = serve_body(production_source());
    assert!(body.contains("host.unload_all_within(UNLOAD_BOUND);"), "serve must unload with UNLOAD_BOUND");
    assert!(!body.contains("unload_all()"), "serve must not call the unbounded unload_all()");
}

/// The declared bound is exactly `Duration::from_secs(n)`, and n is below the
/// parent's 5 s graceful exit.
#[test]
fn the_unload_bound_is_three_seconds_inside_the_parents_five() {
    let production = production_source();
    let declaration = "const UNLOAD_BOUND: Duration = Duration::from_secs(";
    let at = production.find(declaration).expect("UNLOAD_BOUND is declared as Duration::from_secs(n)") + declaration.len();
    let seconds: u64 = production[at..].chars().take_while(char::is_ascii_digit).collect::<String>()
        .parse().expect("a whole number of seconds");
    assert_eq!(seconds, 3);
    assert!(seconds < 5, "the parent's graceful exit is 5 s; the unload wait must end inside it");
}

#[test]
fn a_refused_classifier_load_is_answered_and_serving_continues() {
    use model_runtime_kit::{ClassificationRequest, ModelPackageDescriptor, ModelRuntimeBackend, RuntimeClassification,
        RuntimeFailure, RuntimeGeneration, RuntimeMemorySample, StructuredGenerationRequest};
    use std::sync::atomic::AtomicBool;

    struct Backend;
    impl ModelRuntimeBackend for Backend {
        fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
            Err(RuntimeFailure::InferenceFailed)
        }
        fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
            Err(RuntimeFailure::InferenceFailed)
        }
        fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
            RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
        }
        fn unload(&mut self) {}
    }

    let good = serde_json::json!({
        "packageID": "308a8e7a104c74a076a59bf87dd8df42afde1909fa018c980971a400f4c9923d",
        "checkpointRevision": "good-revision", "assets": [], "tokenizerHash": "", "architecture": "test",
        "precision": "fp32", "backendABI": "test", "adapterVersion": "1", "supportedTaskKinds": ["classification"],
        "languages": ["en"], "inputLimit": 128, "outputLimit": 0, "installedBytes": 0, "estimatedPeakBytes": 1
    });
    let mut refused = good.clone();
    refused["checkpointRevision"] = serde_json::json!("refused-revision");
    refused["supportedTaskKinds"] = serde_json::json!(["clässification"]);
    let descriptor: ModelPackageDescriptor = serde_json::from_value(refused.clone()).unwrap();
    refused["packageID"] = serde_json::json!(descriptor.derived_package_id().unwrap());

    let loaders = ModelHostLoaders {
        backends: Some(model_runtime_kit::mootai_wire::backend_loader(|_, _| Ok(Box::new(Backend)))),
        ..Default::default()
    };
    let mut input = Vec::new();
    for frame in [
        serde_json::json!({"protocolVersion": 6, "requestId": 1, "classifierLoad": {"descriptor": refused}}),
        serde_json::json!({"protocolVersion": 6, "requestId": 2, "health": {}}),
        serde_json::json!({"protocolVersion": 6, "requestId": 3, "classifierLoad": {"descriptor": good}}),
    ] {
        write_frame(&mut input, &frame).unwrap();
    }
    let output = Arc::new(Mutex::new(Vec::new()));
    assert!(serve(Arc::new(ModelHost::new(loaders)), std::io::Cursor::new(input), Arc::clone(&output)).is_ok());
    let mut reader = std::io::Cursor::new(output.lock().unwrap().clone());
    let mut answers = std::collections::BTreeMap::new();
    while let Some(answer) = read_frame_or_eof::<WorkerResponse>(&mut reader).unwrap() {
        answers.insert(answer.request_id, answer);
    }
    assert_eq!(answers.len(), 3);
    assert_eq!(answers[&1].runtime_failure.as_deref(), Some("unsupportedPackage"));
    assert_eq!(answers[&1].error.as_deref(), Some("unsupportedPackage"));
    assert_eq!(answers[&1].error_code, None);
    assert_eq!(answers[&2].error, None);
    assert_eq!(answers[&3].acknowledged_package_id.as_deref(),
        Some("308a8e7a104c74a076a59bf87dd8df42afde1909fa018c980971a400f4c9923d"));
    assert_eq!(answers[&3].error, None);
}
