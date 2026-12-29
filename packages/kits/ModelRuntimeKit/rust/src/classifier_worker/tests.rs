// codechi:test zit
use std::collections::BTreeMap;
use std::io::Cursor;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use super::*;
use crate::protocol::{read_frame, runtime_failure_name, runtime_failure_named, write_frame, ClassifierLabel,
    ClassifierLoad, ClassifierOutput, ClassifierRequest, ClassifierScore, ClassifierUnload, GenerateRequest,
    GenerationOutput, MootAIPayload, WorkerRequest, WorkerResponse};
use crate::{ClassificationRequest, ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend, RuntimeClassification,
    RuntimeFailure, RuntimeGeneration, RuntimeMemorySample, RuntimeScore, StructuredGenerationRequest};

// The golden frames Swift's `ClassifierWireGolden` holds, byte for byte.
const DESCRIPTOR: &str = r#"{"packageID":"p","checkpointRevision":"r","assets":[{"name":"member_manifest.json","path":"/m/member_manifest.json","sha256":"0000000000000000000000000000000000000000000000000000000000000000","bytes":2}],"tokenizerHash":"","architecture":"arctic-finder-member-coreai","precision":"fp16","backendABI":"arctic-finder-member-v1","adapterVersion":"kgf-finders-selected-tiny-v2","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":65536,"outputLimit":0,"installedBytes":2,"estimatedPeakBytes":100}"#;
const CLASSIFY: &str = r#"{"protocolVersion":6,"requestId":8,"classify":{"packageId":"p","text":"Ada wrote","labels":[{"id":"born","text":"born in"}],"multiLabel":true,"taskRecipe":"kgf-finders-v2","limit":1,"deadlineUnixMilliseconds":1790000000000}}"#;
const UNLOAD: &str = r#"{"protocolVersion":6,"requestId":9,"classifierUnload":{"packageId":"p"}}"#;
const CLASSIFICATION: &str = r#"{"protocolVersion":6,"requestId":8,"classification":{"scores":[{"labelId":"born","value":0.8125}],"coveredLabels":1,"truncated":false}}"#;
const ACKNOWLEDGEMENT: &str = r#"{"protocolVersion":6,"requestId":9,"acknowledgedPackageId":"p"}"#;
const FAILURE: &str = r#"{"protocolVersion":6,"requestId":8,"error":"reservedMarker","runtimeFailure":"reservedMarker"}"#;
const GENERATE: &str = r#"{"protocolVersion":6,"requestId":10,"generate":{"packageId":"p","renderedInput":"{\"ids\":[101,7]}","maximumOutputTokens":512,"deadlineUnixMilliseconds":1790000000000}}"#;
const GENERATION: &str = r#"{"protocolVersion":6,"requestId":10,"generation":{"text":"{\"scores\":[0.5]}","stopReason":"token-scores","inputTokens":2,"outputTokens":2}}"#;
const GENERATION_WITHOUT_COUNTS: &str = r#"{"protocolVersion":6,"requestId":10,"generation":{"text":"x","stopReason":"s"}}"#;

/// A judge-less load: `judgeTemplateSha256` is omitted, never null.
fn load_frame_without_judge() -> String {
    format!(r#"{{"protocolVersion":6,"requestId":7,"classifierLoad":{{"descriptor":{DESCRIPTOR}}}}}"#)
}

fn load_frame() -> String {
    format!(r#"{{"protocolVersion":6,"requestId":7,"classifierLoad":{{"descriptor":{DESCRIPTOR},"judgeTemplateSha256":"abc"}}}}"#)
}

fn json(text: &str) -> serde_json::Value { serde_json::from_str(text).unwrap() }

/// Swift twin: `classifierFramesMatchTheGoldenJSON`.
#[test]
fn golden_frames_decode_in_both_ports() {
    let load: WorkerRequest = serde_json::from_str(&load_frame()).unwrap();
    assert_eq!((load.protocol_version, load.request_id, load.operation_count()), (6, 7, 1));
    let sent = load.classifier_load.clone().unwrap();
    assert_eq!(sent.judge_template_sha256.as_deref(), Some("abc"));
    assert_eq!(sent.descriptor, serde_json::from_str::<ModelPackageDescriptor>(DESCRIPTOR).unwrap());
    assert_eq!(serde_json::from_str::<WorkerRequest>(&serde_json::to_string(&load).unwrap()).unwrap(), load);
    let judgeless: WorkerRequest = serde_json::from_str(&load_frame_without_judge()).unwrap();
    assert_eq!(judgeless.classifier_load.as_ref().unwrap().judge_template_sha256, None);
    assert_eq!(serde_json::to_value(&judgeless).unwrap(), json(&load_frame_without_judge()));
    let classify: WorkerRequest = serde_json::from_str(CLASSIFY).unwrap();
    assert_eq!(classify.classify, Some(ClassifierRequest { package_id: "p".into(), text: "Ada wrote".into(),
        labels: vec![ClassifierLabel { id: "born".into(), text: "born in".into() }], multi_label: true,
        task_recipe: "kgf-finders-v2".into(), limit: 1, deadline_unix_milliseconds: 1_790_000_000_000 }));
    assert_eq!(serde_json::to_value(&classify).unwrap(), json(CLASSIFY));
    let unload: WorkerRequest = serde_json::from_str(UNLOAD).unwrap();
    assert_eq!(unload.classifier_unload, Some(ClassifierUnload { package_id: "p".into() }));
    assert_eq!(serde_json::to_value(&unload).unwrap(), json(UNLOAD));
    let classification: WorkerResponse = serde_json::from_str(CLASSIFICATION).unwrap();
    assert_eq!(classification.classification, Some(ClassifierOutput {
        scores: vec![ClassifierScore { label_id: "born".into(), value: 0.8125 }], covered_labels: 1, truncated: false }));
    assert_eq!(serde_json::to_value(&classification).unwrap(), json(CLASSIFICATION));
    assert_eq!(serde_json::to_value(WorkerResponse::acknowledgement(9, "p")).unwrap(), json(ACKNOWLEDGEMENT));
    assert_eq!(serde_json::to_value(WorkerResponse::runtime_failure(8, &RuntimeFailure::ReservedMarker)).unwrap(), json(FAILURE));
    let generate: WorkerRequest = serde_json::from_str(GENERATE).unwrap();
    assert_eq!(generate.generate, Some(GenerateRequest { package_id: "p".into(), rendered_input: r#"{"ids":[101,7]}"#.into(),
        maximum_output_tokens: 512, deadline_unix_milliseconds: 1_790_000_000_000 }));
    assert!(generate.operation_count() == 1 && generate.is_classifier_operation());
    assert_eq!(serde_json::to_value(&generate).unwrap(), json(GENERATE));
    let generation: WorkerResponse = serde_json::from_str(GENERATION).unwrap();
    assert_eq!(generation.generation, Some(GenerationOutput { text: r#"{"scores":[0.5]}"#.into(),
        stop_reason: "token-scores".into(), input_tokens: Some(2), output_tokens: Some(2) }));
    assert_eq!(serde_json::to_value(&generation).unwrap(), json(GENERATION));
    assert_eq!(serde_json::to_value(WorkerResponse::generation(10, GenerationOutput { text: "x".into(),
        stop_reason: "s".into(), input_tokens: None, output_tokens: None })).unwrap(), json(GENERATION_WITHOUT_COUNTS));
}

/// The classifier worker refuses `mootai`'s operations in Swift's words
/// (`theClassifierWorkerRefusesModelOperations` in `CoreAIClassifierWorkerTests`).
#[test]
fn the_classifier_worker_refuses_model_operations() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../Tests/Conformance/worker_protocol_v6.json")).unwrap();
    for row in fixture["classifierRefusals"].as_array().unwrap() {
        let request: WorkerRequest = serde_json::from_value(row["frame"].clone()).unwrap();
        let mut loader = |_: &ModelPackageDescriptor, _: Option<&str>| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
            Err(RuntimeFailure::UnsupportedPackage)
        };
        let response = answer_classifier(&request, &mut BTreeMap::new(), &mut loader);
        assert_eq!(response.error.as_deref(), row["error"].as_str());
    }
}

/// Swift twin: `everyRuntimeFailureHasAWireName`.
#[test]
fn every_runtime_failure_has_a_wire_name() {
    use RuntimeFailure::*;
    let all = [UnsupportedPackage, AssetMismatch, UnavailableBackend, ResourceDenied, Cancelled, DeadlineExceeded,
        InferenceFailed, RequestLimitExceeded, MalformedOutput, ReservedMarker];
    assert_eq!(all.iter().map(runtime_failure_name).collect::<Vec<_>>(), ["unsupportedPackage", "assetMismatch",
        "unavailableBackend", "resourceDenied", "cancelled", "deadlineExceeded", "inferenceFailed",
        "requestLimitExceeded", "malformedOutput", "reservedMarker"]);
    for failure in &all { assert_eq!(runtime_failure_named(runtime_failure_name(failure)).as_ref(), Some(failure)); }
    assert_eq!(runtime_failure_named("outOfMemory"), None);
}

/// A backend that answers each label `value`, or refuses with `failure`.
struct Scripted { value: f64, failure: Option<RuntimeFailure>, unloaded: Arc<Mutex<bool>> }
impl ModelRuntimeBackend for Scripted {
    fn classify(&mut self, request: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        if let Some(failure) = &self.failure { return Err(failure.clone()); }
        Ok(RuntimeClassification { request_id: request.request_id,
            scores: request.labels.iter().map(|label| RuntimeScore { label_id: label.id.clone(), value: self.value }).collect(),
            covered_labels: request.labels.len(), truncated: false })
    }
    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) { *self.unloaded.lock().unwrap() = true; }
}

fn descriptor(package_id: &str) -> ModelPackageDescriptor {
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.checkpoint_revision = package_id.into();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}

fn classify(request_id: u64, package_id: &str) -> WorkerRequest {
    WorkerRequest { classify: Some(ClassifierRequest { package_id: package_id.into(), text: "Ada wrote".into(),
        labels: vec![ClassifierLabel { id: "a".into(), text: "A".into() }, ClassifierLabel { id: "b".into(), text: "B".into() }],
        multi_label: true, task_recipe: "r".into(), limit: 2,
        deadline_unix_milliseconds: crate::now_millis() + 60_000 }), ..WorkerRequest::empty(request_id) }
}

fn load(request_id: u64, package_id: &str, template: Option<&str>) -> WorkerRequest {
    WorkerRequest { classifier_load: Some(ClassifierLoad { descriptor: descriptor(package_id),
        judge_template_sha256: template.map(Into::into) }), ..WorkerRequest::empty(request_id) }
}

/// Swift twin: `classifierLoopServesItsOperations`.
#[test]
fn the_classifier_loop_serves_its_operations() {
    let unloaded = Arc::new(Mutex::new(false));
    let loads = Arc::new(Mutex::new(Vec::<String>::new()));
    let good = descriptor("good").package_id;
    let refusing = descriptor("refusing").package_id;
    let (seen, flag, good_id) = (loads.clone(), unloaded.clone(), good.clone());
    let mut loader = move |descriptor: &ModelPackageDescriptor, template: Option<&str>| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        seen.lock().unwrap().push(format!("{}:{}", descriptor.package_id, template.unwrap_or("-")));
        Ok(Box::new(if descriptor.package_id == good_id {
            Scripted { value: 0.8125, failure: None, unloaded: flag.clone() }
        } else {
            Scripted { value: 0.0, failure: Some(RuntimeFailure::ReservedMarker), unloaded: Arc::new(Mutex::new(false)) }
        }))
    };
    let mut backends = BTreeMap::new();
    let mut ask = |request: WorkerRequest| answer_classifier(&request, &mut backends, &mut loader);
    assert_eq!(ask(classify(1, &good)).runtime_failure.as_deref(), Some("unsupportedPackage"));
    assert_eq!(ask(load(2, "good", Some("lib"))), WorkerResponse::acknowledgement(2, &good));
    assert_eq!(ask(load(3, "good", Some("lib"))).acknowledged_package_id.as_deref(), Some(good.as_str()));
    let answered = ask(classify(4, &good));
    assert_eq!((answered.error.as_deref(), answered.request_id), (None, 4));
    assert_eq!(answered.classification, Some(ClassifierOutput { scores: vec![
        ClassifierScore { label_id: "a".into(), value: 0.8125 }, ClassifierScore { label_id: "b".into(), value: 0.8125 }],
        covered_labels: 2, truncated: false }));
    ask(load(5, "refusing", None));
    let refused = ask(classify(6, &refusing));
    assert_eq!(refused.runtime_failure.as_deref(), Some("reservedMarker"));
    assert!(refused.classification.is_none() && refused.error.is_some());
    assert_eq!(ask(WorkerRequest { classifier_unload: Some(ClassifierUnload { package_id: good.clone() }), ..WorkerRequest::empty(7) }),
        WorkerResponse::acknowledgement(7, &good));
    assert!(*unloaded.lock().unwrap());
    assert_eq!(ask(classify(8, &good)).runtime_failure.as_deref(), Some("unsupportedPackage"));
    // A shaped prompt as the fact chain encodes it; the loop serves none.
    let shaped = MootAIPayload::encoding(&serde_json::json!({"prompt": "p", "maximumInputTokens": 1,
        "maximumChunks": 1, "maximumFacts": 1})).unwrap();
    assert_eq!(ask(WorkerRequest { shaped_prompt: Some(shaped.clone()), ..WorkerRequest::empty(9) }).error.as_deref(),
        Some("the classifier worker serves no extraction or shaped prompt"));
    assert_eq!(ask(WorkerRequest { shaped_prompt: Some(shaped),
        classifier_unload: Some(ClassifierUnload { package_id: "x".into() }), ..WorkerRequest::empty(10) }).error.as_deref(),
        Some("classifier worker request must select exactly one operation"));
    assert_eq!(ask(WorkerRequest { protocol_version: 3, classifier_unload: Some(ClassifierUnload { package_id: "x".into() }),
        ..WorkerRequest::empty(11) }).error.as_deref(), Some("unsupported classifier worker protocol 3"));
    assert_eq!(*loads.lock().unwrap(), [format!("{good}:lib"), format!("{refusing}:-")]);
}

#[test]
fn the_classifier_worker_refuses_an_invalid_identity_before_loaded_acknowledgement() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let mut underived = descriptor("underived");
    underived.package_id = "p".into();
    let mut zero_limit = descriptor("zero");
    zero_limit.input_limit = 0;
    zero_limit.package_id = zero_limit.derived_package_id().unwrap();
    let mut already_loaded = descriptor("loaded");
    already_loaded.input_limit = 0;
    for (descriptor, loaded) in [(underived, false), (zero_limit, false), (already_loaded, true)] {
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = calls.clone();
        let mut loader = move |_: &ModelPackageDescriptor, _: Option<&str>| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(crate::quiet_backend::Quiet))
        };
        let id = descriptor.package_id.clone();
        let mut backends: BTreeMap<String, Box<dyn ModelRuntimeBackend>> = BTreeMap::new();
        if loaded { backends.insert(id.clone(), Box::new(crate::quiet_backend::Quiet)); }
        let request = WorkerRequest { classifier_load: Some(ClassifierLoad { descriptor, judge_template_sha256: None }),
            ..WorkerRequest::empty(42) };
        assert_eq!(answer_classifier(&request, &mut backends, &mut loader),
            WorkerResponse::runtime_failure(42, &RuntimeFailure::UnsupportedPackage), "{id}");
        assert_eq!(calls.load(Ordering::SeqCst), 0, "{id}");
        assert_eq!(backends.contains_key(&id), loaded, "{id}");
    }
}

/// The loop over framed bytes: each request's answer, in order, and every
/// loaded backend unloaded at EOF.
#[test]
fn the_classifier_loop_serves_frames_and_unloads_at_eof() {
    let unloaded = Arc::new(Mutex::new(false));
    let flag = unloaded.clone();
    let mut loader = move |_: &ModelPackageDescriptor, _: Option<&str>| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Ok(Box::new(Scripted { value: 0.25, failure: None, unloaded: flag.clone() }))
    };
    let id = descriptor("p").package_id;
    let mut input = Vec::new();
    write_frame(&mut input, &load(1, "p", None)).unwrap();
    write_frame(&mut input, &classify(2, &id)).unwrap();
    let mut output = Vec::new();
    serve_classifier(&mut Cursor::new(input), &mut output, &mut loader, &ModelPlacements::default()).unwrap();
    let mut answers = Cursor::new(output);
    assert_eq!(read_frame::<WorkerResponse>(&mut answers).unwrap(), WorkerResponse::acknowledgement(1, &id));
    let classified: WorkerResponse = read_frame(&mut answers).unwrap();
    assert_eq!(classified.classification.unwrap().scores.len(), 2);
    assert!(*unloaded.lock().unwrap());
}

/// A backend that answers each generation `output`, or its rendered input.
struct Echo { output: Option<Vec<u8>> }
impl ModelRuntimeBackend for Echo {
    fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn generate(&mut self, request: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Ok(RuntimeGeneration { bytes: self.output.clone().unwrap_or_else(|| request.rendered_input.clone()),
            stop_reason: "token-scores".into(), input_tokens: Some(3), output_tokens: None })
    }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) {}
}

/// Swift twin: `classifierLoopServesGenerations`.
#[test]
fn the_classifier_loop_serves_generations() {
    let mut loader = |_: &ModelPackageDescriptor, _: Option<&str>| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    };
    let mut backends: BTreeMap<String, Box<dyn ModelRuntimeBackend>> = BTreeMap::new();
    backends.insert("lingua".into(), Box::new(Echo { output: None }));
    backends.insert("broken".into(), Box::new(Echo { output: Some(vec![0xff, 0xfe]) }));
    let generate = |request_id, package_id: &str| WorkerRequest { generate: Some(GenerateRequest {
        package_id: package_id.into(), rendered_input: r#"{"ids":[1]}"#.into(), maximum_output_tokens: 4,
        deadline_unix_milliseconds: crate::now_millis() + 60_000 }), ..WorkerRequest::empty(request_id) };
    let answered = answer_classifier(&generate(1, "lingua"), &mut backends, &mut loader);
    assert_eq!(answered.generation, Some(GenerationOutput { text: r#"{"ids":[1]}"#.into(), stop_reason: "token-scores".into(),
        input_tokens: Some(3), output_tokens: None }));
    assert_eq!(answer_classifier(&generate(2, "absent"), &mut backends, &mut loader).runtime_failure.as_deref(),
        Some("unsupportedPackage"));
    let refused = answer_classifier(&generate(3, "broken"), &mut backends, &mut loader);
    assert_eq!(refused.runtime_failure.as_deref(), Some("malformedOutput"));
    assert!(refused.generation.is_none());
}
