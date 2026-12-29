use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use model_runtime_kit::mootai_wire::{answer, backend_loader};
use model_runtime_kit::protocol::{WorkerRequest, WorkerResponse};
use model_runtime_kit::{ClassificationRequest, ModelHost, ModelHostLoaders, ModelPackageDescriptor,
    ModelRuntimeBackend, RuntimeClassification, RuntimeFailure, RuntimeGeneration, RuntimeMemorySample, RuntimeScore,
    StructuredGenerationRequest};

pub(crate) struct Scoring;

impl ModelRuntimeBackend for Scoring {
    fn classify(&mut self, request: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        Ok(RuntimeClassification { request_id: request.request_id, covered_labels: 1, truncated: false,
            scores: vec![RuntimeScore { label_id: "l".into(), value: 0.5 }] })
    }
    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) {}
}

pub(crate) fn scoring_host() -> ModelHost {
    ModelHost::new(ModelHostLoaders {
        backends: Some(backend_loader(|_, _| Ok(Box::new(Scoring)))), ..Default::default() })
}

pub(crate) fn counting_host() -> (ModelHost, Arc<Mutex<BTreeMap<String, usize>>>) {
    let loads = Arc::new(Mutex::new(BTreeMap::new()));
    let counted = Arc::clone(&loads);
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(Box::new(move |descriptor, _| {
            *counted.lock().unwrap().entry(descriptor.package_id.clone()).or_insert(0) += 1;
            Ok((Box::new(Scoring), None))
        })), ..Default::default() });
    (host, loads)
}

fn request(json: serde_json::Value) -> WorkerRequest { serde_json::from_str(&json.to_string()).unwrap() }

pub(crate) fn descriptor(task_kinds: &[&str]) -> ModelPackageDescriptor { descriptor_in(task_kinds, &["en"]) }

pub(crate) fn descriptor_in(task_kinds: &[&str], languages: &[&str]) -> ModelPackageDescriptor {
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(&serde_json::json!({"packageID": "p",
        "checkpointRevision": "r", "assets": [], "tokenizerHash": "", "architecture": "a", "precision": "fp16",
        "backendABI": "b", "adapterVersion": "a", "supportedTaskKinds": task_kinds, "languages": languages,
        "inputLimit": 512, "outputLimit": 0, "installedBytes": 0, "estimatedPeakBytes": 1}).to_string()).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}

pub(crate) fn load(id: u64, descriptor: &ModelPackageDescriptor) -> WorkerRequest {
    request(serde_json::json!({"protocolVersion": 6, "requestId": id,
        "classifierLoad": {"descriptor": serde_json::to_value(descriptor).unwrap()}}))
}

pub(crate) fn classify(id: u64, package_id: &str) -> WorkerRequest {
    request(serde_json::json!({"protocolVersion": 6, "requestId": id, "classify": {
        "packageId": package_id, "text": "t", "labels": [{"id": "l", "text": "label"}], "multiLabel": false,
        "taskRecipe": "r", "limit": 1, "deadlineUnixMilliseconds": 0}}))
}

pub(crate) fn refused_as(package_id: &str) -> ModelPackageDescriptor {
    let refused = ModelPackageDescriptor { package_id: package_id.into(), ..descriptor(&["\u{212A}", "K"]) };
    assert!(refused.validate_identity().is_err());
    refused
}

pub(crate) fn join_a_held_load(valid: &ModelPackageDescriptor) -> (WorkerResponse, WorkerResponse, ModelHost) {
    let limit = Duration::from_secs(10);
    let (entered, on_entered) = mpsc::channel();
    let (release, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let loads = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&loads);
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(backend_loader(move |_, _| {
            counted.fetch_add(1, Ordering::SeqCst);
            entered.send(()).unwrap();
            gate.lock().unwrap().recv_timeout(limit * 3).expect("the test releases the load");
            Ok(Box::new(Scoring))
        })), ..Default::default() });
    let refused = refused_as(&valid.package_id);
    let (led, answered, states_while_held) = std::thread::scope(|scope| {
        let leader = scope.spawn(|| answer(&load(1, valid), &host));
        on_entered.recv_timeout(limit).expect("the valid load entered its loader");
        let (send_answer, receive_answer) = mpsc::channel();
        let (host, refused) = (&host, &refused);
        let joiner = scope.spawn(move || {
            send_answer.send(answer(&load(2, refused), host)).unwrap();
        });
        let answered = receive_answer.recv_timeout(limit);
        let states_while_held = host.load_states();
        release.send(()).unwrap();
        let led = leader.join().unwrap();
        joiner.join().unwrap();
        (led, answered, states_while_held)
    });
    assert!(answered.is_ok(), "the refused load must answer while the valid load is held");
    assert!(states_while_held.iter().all(|state| state.model != valid.package_id));
    assert_eq!(loads.load(Ordering::SeqCst), 1);
    (led, answered.unwrap(), host)
}
