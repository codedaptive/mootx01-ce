// codechi:test zit
use model_runtime_kit::{
    now_millis, raw_digest, ClassificationRequest, ExternalRuntimeAllocation, ModelAsset,
    ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager,
    RuntimeClassification, RuntimeFailure, RuntimeGeneration, RuntimeHostPolicy, RuntimeLabel,
    RuntimeMemorySample, RuntimePriority, RuntimeReserveRequest, RuntimeScore, RuntimeSession,
    RuntimeStatus,
    StructuredGenerationRequest,
};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;

struct PackageFiles {
    root: PathBuf,
    tokenizer: Vec<u8>,
    weights: Vec<u8>,
}

impl PackageFiles {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("p08-runtime-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        let value = Self {
            root,
            tokenizer: b"p08 tokenizer fixture".to_vec(),
            weights: b"p08 immutable weights fixture".to_vec(),
        };
        value.write_assets();
        value
    }

    fn write_assets(&self) {
        fs::write(self.root.join("tokenizer.bin"), &self.tokenizer).unwrap();
        fs::write(self.root.join("weights.bin"), &self.weights).unwrap();
    }

    fn descriptor(&self) -> ModelPackageDescriptor {
        self.descriptor_with_tasks(&["classification"])
    }

    /// The fixture descriptor, supporting exactly `tasks` at runtime.
    fn descriptor_with_tasks(&self, tasks: &[&str]) -> ModelPackageDescriptor {
        let mut value = ModelPackageDescriptor {
            package_id: String::new(),
            checkpoint_revision: "fixture-r1".into(),
            assets: vec![
                ModelAsset::new("tokenizer.bin", self.root.join("tokenizer.bin").display().to_string(),
                    raw_digest(&self.tokenizer), self.tokenizer.len() as i64),
                ModelAsset::new("weights.bin", self.root.join("weights.bin").display().to_string(),
                    raw_digest(&self.weights), self.weights.len() as i64),
            ],
            tokenizer_hash: raw_digest(&self.tokenizer),
            architecture: "fixture-classifier".into(),
            precision: "fp32".into(),
            backend_abi: "p08-test-v1".into(),
            adapter_version: "1".into(),
            supported_task_kinds: tasks.iter().map(|task| (*task).to_owned()).collect(),
            languages: BTreeSet::from(["en".into()]),
            input_limit: 4096,
            output_limit: 64,
            installed_bytes: (self.tokenizer.len() + self.weights.len()) as i64,
            estimated_peak_bytes: 100,
        };
        value.package_id = value.derived_package_id().unwrap();
        value
    }
}

impl Drop for PackageFiles {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); }
}

#[test]
fn metadata_hash_identity_and_asset_validation_precede_backend_load() {
    let files = PackageFiles::new();
    let descriptor = files.descriptor();

    let mut path_variant = descriptor.clone();
    for asset in &mut path_variant.assets {
        asset.path = Path::new("/different/cache/root").join(&asset.name).display().to_string();
    }
    assert_eq!(path_variant.derived_package_id().unwrap(), descriptor.package_id,
        "machine-local asset paths do not alter immutable package identity");

    let mut stale_identity = descriptor.clone();
    stale_identity.assets[1].sha256 = "0".repeat(64);
    assert_eq!(stale_identity.validate_identity(), Err(RuntimeFailure::UnsupportedPackage));

    fs::write(files.root.join("weights.bin"), b"replaced weights").unwrap();
    let factory = Arc::new(ScriptedFactory::default());
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker, factory.clone(), 5_000);
    manager.register(descriptor.clone()).unwrap();
    assert!(manager.capabilities().iter().any(|cap| cap.package_id == descriptor.package_id
        && cap.task_kind == "classification" && cap.lazy_ready));
    assert_eq!(factory.load_count(), 0, "metadata discovery cannot load weights");

    let lease = manager.reserve(reserve("estate-metadata", &descriptor.package_id, 10,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    assert_eq!(manager.session(&descriptor.package_id, &lease), Err(RuntimeFailure::AssetMismatch));
    assert_eq!(factory.load_count(), 0, "asset validation must precede backend allocation");
    manager.release(&lease);
}

#[test]
fn shared_classifier_is_bounded_isolated_measured_and_released_when_idle() {
    let files = PackageFiles::new();
    let descriptor = files.descriptor();
    let trace = Arc::new(Trace::default());
    let factory = Arc::new(ScriptedFactory::new(trace.clone()));
    let manager = ModelRuntimeManager::new(250, RuntimeHostPolicy::Worker, factory.clone(), 50);
    manager.register(descriptor.clone()).unwrap();
    manager.register_external_allocation(ExternalRuntimeAllocation {
        id: "arctic".into(), owner_id: "shared-runtime".into(), estimated_peak_bytes: 60,
        observed_resident_bytes: None, observed_worker_bytes: None, sampled_at_millis: None,
        worker_included: false,
    }).unwrap();

    let first = manager.reserve(reserve("estate-a", &descriptor.package_id, 10,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    let second = manager.reserve(reserve("estate-b", &descriptor.package_id, 10,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    assert_eq!(manager.reserve(reserve("estate-c", &descriptor.package_id, 71,
        RuntimePriority::Foreground, now_millis() + 60_000)), Err(RuntimeFailure::ResourceDenied));

    let session_a = manager.session(&descriptor.package_id, &first).unwrap();
    let session_b = manager.session(&descriptor.package_id, &second).unwrap();
    assert_eq!(session_a.package_id, session_b.package_id);
    assert_eq!(factory.load_count(), 1);

    let request_a = classify("alpha", &["person", "place"], now_millis() + 60_000);
    let request_b = classify("beta", &["urgent", "routine"], now_millis() + 60_000);
    let result_a = manager.classify(&session_a, &request_a).unwrap();
    let result_b = manager.classify(&session_b, &request_b).unwrap();
    assert_eq!(result_a.request_id, request_a.request_id);
    assert_eq!(result_a.scores.iter().map(|s| s.label_id.as_str()).collect::<Vec<_>>(), ["person", "place"]);
    assert_eq!(result_b.request_id, request_b.request_id);
    assert_eq!(result_b.scores.iter().map(|s| s.label_id.as_str()).collect::<Vec<_>>(), ["urgent", "routine"]);
    assert_eq!(trace.labels(request_a.request_id), ["person", "place"]);
    assert_eq!(trace.labels(request_b.request_id), ["urgent", "routine"]);

    let status = manager.status(now_millis());
    assert_eq!(status.physical_copies, 1);
    assert_eq!(status.loaded_packages, [descriptor.package_id.clone()]);
    assert_eq!(status.reserved_bytes, 180);
    assert_eq!(status.observed_resident_bytes, Some(80));
    assert_eq!(status.observed_worker_bytes, Some(120));
    assert_eq!(status.unobserved_backends, 0, "an idle backend that reports both fields is observed");
    assert_eq!(status.external_estimated_bytes, 60);
    assert_eq!(status.external_observed_resident_bytes, None);
    assert_eq!(status.external_observed_worker_bytes, None,
        "an absent native sample remains unknown, not zero");

    let sampled_at = now_millis();
    manager.update_external_allocation(ExternalRuntimeAllocation {
        id: "arctic".into(), owner_id: "shared-runtime".into(), estimated_peak_bytes: 60,
        observed_resident_bytes: Some(80), observed_worker_bytes: Some(40),
        sampled_at_millis: Some(sampled_at), worker_included: true,
    }).unwrap();
    let sampled = manager.status(sampled_at);
    assert_eq!(sampled.reserved_bytes, 200, "included worker bytes must not be double-counted");
    assert_eq!(sampled.external_observed_resident_bytes, Some(80));
    assert_eq!(sampled.external_observed_worker_bytes, Some(40));
    assert_eq!(sampled.external_samples_at_millis, Some(sampled_at));

    manager.update_external_allocation(ExternalRuntimeAllocation {
        id: "arctic".into(), owner_id: "shared-runtime".into(), estimated_peak_bytes: 60,
        observed_resident_bytes: Some(80), observed_worker_bytes: Some(40),
        sampled_at_millis: Some(sampled_at), worker_included: false,
    }).unwrap();
    assert_eq!(manager.status(sampled_at).reserved_bytes, 240,
        "separately measured child-worker bytes count toward the process allowance");
    assert_eq!(manager.update_external_allocation(ExternalRuntimeAllocation {
        id: "arctic".into(), owner_id: "shared-runtime".into(), estimated_peak_bytes: 200,
        observed_resident_bytes: Some(80), observed_worker_bytes: Some(40),
        sampled_at_millis: Some(sampled_at), worker_included: false,
    }), Err(RuntimeFailure::ResourceDenied), "over-budget external updates must be rejected");
    let after_rejected_update = manager.status(sampled_at);
    assert_eq!(after_rejected_update.reserved_bytes, 240);
    assert_eq!(after_rejected_update.external_estimated_bytes, 60);
    assert_eq!(after_rejected_update.external_observed_resident_bytes, Some(80));
    assert_eq!(after_rejected_update.external_observed_worker_bytes, Some(40),
        "a rejected update must preserve the previous sample");

    manager.release(&first);
    manager.release(&first);
    thread::sleep(Duration::from_millis(120));
    assert_eq!(manager.status(now_millis()).physical_copies, 1,
        "the second reservation must keep the shared package loaded beyond idle");
    assert_eq!(trace.unload_count(), 0);
    manager.release(&second);
    manager.release_external_allocation("arctic");
    assert!(wait_for_idle_unload(&manager), "idle worker unloads without release_idle");
    assert_eq!(trace.unload_count(), 1);

    let reloaded_lease = manager.reserve(reserve("estate-reload", &descriptor.package_id, 1,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    let _reloaded_session = manager.session(&descriptor.package_id, &reloaded_lease).unwrap();
    thread::sleep(Duration::from_millis(120));
    assert_eq!(manager.status(now_millis()).physical_copies, 1,
        "an active reservation keeps the reloaded package resident");
    assert_eq!(trace.unload_count(), 1);
    manager.release(&reloaded_lease);
    assert!(wait_for_idle_unload(&manager), "released package should unload automatically");
    assert_eq!(trace.unload_count(), 2);
    assert!(manager.capabilities().iter().any(|cap| cap.package_id == descriptor.package_id
        && cap.configured && cap.lazy_ready));
}

#[test]
fn foreground_overtakes_background_and_cancel_deadline_are_request_scoped() {
    let files = PackageFiles::new();
    let descriptor = files.descriptor();
    let trace = Arc::new(Trace::blocked(["active", "foreground"]));
    let factory = Arc::new(ScriptedFactory::new(trace.clone()));
    let manager = Arc::new(ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Inline, factory.clone(), 5_000));
    manager.register(descriptor.clone()).unwrap();
    let active_lease = manager.reserve(reserve("estate-a", &descriptor.package_id, 1,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    let background_lease = manager.reserve(reserve("estate-b", &descriptor.package_id, 1,
        RuntimePriority::Background, now_millis() + 60_000)).unwrap();
    let foreground_lease = manager.reserve(reserve("estate-c", &descriptor.package_id, 1,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    let active_session = manager.session(&descriptor.package_id, &active_lease).unwrap();
    let background_session = manager.session(&descriptor.package_id, &background_lease).unwrap();
    let foreground_session = manager.session(&descriptor.package_id, &foreground_lease).unwrap();
    assert_eq!(factory.load_count(), 1);

    let active_request = classify("active", &["label"], now_millis() + 60_000);
    let background_request = classify("background", &["label"], now_millis() + 60_000);
    let foreground_request = classify("foreground", &["label"], now_millis() + 60_000);
    let m = manager.clone(); let session = active_session.clone(); let request = active_request.clone();
    let active_thread = thread::spawn(move || m.classify(&session, &request));
    trace.wait_until_entered("active");
    let m = manager.clone(); let session = background_session.clone(); let request = background_request.clone();
    let background_thread = thread::spawn(move || m.classify(&session, &request));
    assert!(wait_for_queue(&manager, 1));
    let m = manager.clone(); let session = foreground_session.clone(); let request = foreground_request.clone();
    let foreground_thread = thread::spawn(move || m.classify(&session, &request));
    assert!(wait_for_queue(&manager, 2));

    manager.cancel(active_request.request_id);
    assert_eq!(active_thread.join().unwrap(), Err(RuntimeFailure::Cancelled));
    trace.wait_until_entered("foreground");
    assert_eq!(trace.call_texts(), ["active", "foreground"],
        "foreground work must pass queued background work at a safe boundary");
    manager.cancel(background_request.request_id);
    trace.release("foreground");
    assert_eq!(foreground_thread.join().unwrap().unwrap().request_id, foreground_request.request_id);
    assert_eq!(background_thread.join().unwrap(), Err(RuntimeFailure::Cancelled));
    assert_eq!(trace.cancelled_ids(), [active_request.request_id]);
    assert_eq!(trace.call_texts(), ["active", "foreground"], "cancelled queued work never reaches the backend");

    let expired = classify("expired", &["label"], now_millis() - 1);
    assert_eq!(manager.classify(&foreground_session, &expired), Err(RuntimeFailure::DeadlineExceeded));
    assert_eq!(trace.call_texts(), ["active", "foreground"]);
    assert_eq!(manager.reserve(reserve("expired-owner", &descriptor.package_id, 1,
        RuntimePriority::Foreground, now_millis() - 1)), Err(RuntimeFailure::DeadlineExceeded));

    manager.release(&active_lease);
    manager.release(&background_lease);
    manager.release(&foreground_lease);
}

/// The fixture's descriptor under its own revision: a distinct package over the same files.
fn descriptor_at(files: &PackageFiles, revision: &str) -> ModelPackageDescriptor {
    let mut value = files.descriptor();
    value.checkpoint_revision = revision.into();
    value.package_id = value.derived_package_id().unwrap();
    value
}

/// Load `package` through one lease, release it, and let the clock move so
/// the next package's last use is later.
fn load_and_release(manager: &ModelRuntimeManager, package: &str) {
    let lease = manager.reserve(reserve("estate", package, 0, RuntimePriority::Background, now_millis() + 60_000)).unwrap();
    manager.session(package, &lease).unwrap();
    manager.release(&lease);
    std::thread::sleep(std::time::Duration::from_millis(5));
}

/// Admission unloads idle backends, least recently used first, only as many
/// as the request needs.
#[test]
fn a_reserve_that_does_not_fit_unloads_the_least_recently_used_idle_backend() {
    let files = PackageFiles::new();
    let [a, b, c] = ["fixture-a", "fixture-b", "fixture-c"].map(|revision| descriptor_at(&files, revision));
    let trace = Arc::new(Trace::default());
    let manager = ModelRuntimeManager::new(250, RuntimeHostPolicy::Worker, Arc::new(ScriptedFactory::new(trace.clone())), 600_000);
    for descriptor in [&a, &b, &c] { manager.register(descriptor.clone()).unwrap(); }
    load_and_release(&manager, &a.package_id);
    load_and_release(&manager, &b.package_id);
    // A and B are idle (200 charged); C's 100 is 50 over, so A, used first, is unloaded and B stays.
    let lease = manager.reserve(reserve("estate", &c.package_id, 0, RuntimePriority::Background, now_millis() + 60_000)).unwrap();
    assert_eq!(trace.unload_count(), 1);
    assert_eq!(manager.status(now_millis()).loaded_packages, vec![b.package_id.clone()]);
    manager.release(&lease);
}

/// A request no idle unload can fit is refused and unloads nothing; a leased
/// backend is never unloaded.
#[test]
fn a_reserve_no_idle_unload_can_fit_is_refused_and_unloads_nothing() {
    let files = PackageFiles::new();
    let [a, b] = ["fixture-a", "fixture-b"].map(|revision| descriptor_at(&files, revision));
    let trace = Arc::new(Trace::default());
    let manager = ModelRuntimeManager::new(250, RuntimeHostPolicy::Worker, Arc::new(ScriptedFactory::new(trace.clone())), 600_000);
    for descriptor in [&a, &b] { manager.register(descriptor.clone()).unwrap(); }
    load_and_release(&manager, &a.package_id);
    let later = now_millis() + 60_000;
    // A idle (100) + B (100) + 151 scratch is 101 over; unloading A frees only 100.
    assert_eq!(manager.reserve(reserve("estate", &b.package_id, 151, RuntimePriority::Background, later)), Err(RuntimeFailure::ResourceDenied));
    assert_eq!(trace.unload_count(), 0);
    assert_eq!(manager.status(now_millis()).loaded_packages, vec![a.package_id.clone()]);
    // A leased (100) + B (100) + 51 scratch is 1 over, and the only loaded backend is leased.
    let held = manager.reserve(reserve("estate", &a.package_id, 0, RuntimePriority::Background, later)).unwrap();
    assert_eq!(manager.reserve(reserve("estate", &b.package_id, 51, RuntimePriority::Background, later)), Err(RuntimeFailure::ResourceDenied));
    assert_eq!(trace.unload_count(), 0);
    manager.release(&held);
}

fn reserve(owner: &str, package: &str, bytes: i64, priority: RuntimePriority, deadline: i64) -> RuntimeReserveRequest {
    RuntimeReserveRequest { owner_id: owner.into(), package_id: package.into(), priority,
        request_bytes: bytes, deadline_millis: deadline }
}

fn classify(text: &str, labels: &[&str], deadline_millis: i64) -> ClassificationRequest {
    ClassificationRequest { request_id: Uuid::new_v4(), text: text.into(),
        labels: labels.iter().map(|id| RuntimeLabel { id: (*id).into(), text: (*id).into() }).collect(),
        multi_label: true, task_recipe: "p08-scripted".into(), limit: labels.len(), deadline_millis }
}

fn wait_for_idle_unload(manager: &ModelRuntimeManager) -> bool {
    let unloaded = || {
        let status = manager.status(now_millis());
        status.physical_copies == 0 && status.reserved_bytes == 0
    };
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if unloaded() { return true; }
        thread::sleep(Duration::from_millis(10));
    }
    unloaded()
}

fn wait_for_queue(manager: &ModelRuntimeManager, count: usize) -> bool {
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if manager.status(now_millis()).queued_requests >= count { return true; }
        thread::yield_now();
    }
    false
}

struct FailingLoadFactory(RuntimeFailure);
impl ModelRuntimeBackendFactory for FailingLoadFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(self.0.clone())
    }
}

fn assert_typed_load_failure_is_preserved(failure: RuntimeFailure) {
    let files = PackageFiles::new();
    let descriptor = files.descriptor();
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Inline,
        Arc::new(FailingLoadFactory(failure.clone())), 60_000);
    manager.register(descriptor.clone()).unwrap();
    let lease = manager.reserve(reserve("typed-load", &descriptor.package_id, 0,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    assert_eq!(manager.session(&descriptor.package_id, &lease).unwrap_err(), failure);
    manager.release(&lease);
}

/// A load failure reaches the caller as the typed `RuntimeFailure` the factory returned,
/// unchanged, for each failure kind listed.
#[test]
fn load_failure_preserves_typed_reason() {
    for failure in [RuntimeFailure::AssetMismatch, RuntimeFailure::UnsupportedPackage,
                    RuntimeFailure::InferenceFailed] {
        assert_typed_load_failure_is_preserved(failure);
    }
}

#[derive(Default)]
struct ScriptedFactory { loads: AtomicUsize, trace: Mutex<Option<Arc<Trace>>> }
impl ScriptedFactory {
    fn new(trace: Arc<Trace>) -> Self { Self { loads: AtomicUsize::new(0), trace: Mutex::new(Some(trace)) } }
    fn load_count(&self) -> usize { self.loads.load(Ordering::SeqCst) }
}
impl ModelRuntimeBackendFactory for ScriptedFactory {
    fn load(&self, _descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        self.loads.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(ScriptedBackend::new(self.trace.lock().unwrap().as_ref().unwrap().clone())))
    }
}

#[derive(Default)]
struct Trace { state: Mutex<TraceState>, changed: Condvar }
#[derive(Default)]
struct TraceState {
    calls: Vec<String>, entered: HashSet<String>, released: HashSet<String>, blocked: HashSet<String>,
    labels: HashMap<Uuid, Vec<String>>,
    // Classification request IDs whose backend call observed the cancel flag set.
    cancelled: Vec<Uuid>, unloads: usize,
}
impl Trace {
    fn blocked(names: [&str; 2]) -> Self {
        let value = Self::default();
        value.state.lock().unwrap().blocked.extend(names.map(str::to_owned));
        value
    }
    /// Holds the backend call whose text is `text` until `release(text)` or a cancel.
    fn block(&self, text: &str) { self.state.lock().unwrap().blocked.insert(text.to_owned()); }
    fn wait_until_entered(&self, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut state = self.state.lock().unwrap();
        while !state.entered.contains(text) && Instant::now() < deadline {
            let (next, _) = self.changed.wait_timeout(state, Duration::from_millis(10)).unwrap();
            state = next;
        }
        assert!(state.entered.contains(text), "timed out waiting for backend call {text}");
    }
    fn wait_until_released_or_cancelled(&self, text: &str, cancelled: &AtomicBool) {
        let mut state = self.state.lock().unwrap();
        while state.blocked.contains(text) && !state.released.contains(text) && !cancelled.load(Ordering::Acquire) {
            let (next, _) = self.changed.wait_timeout(state, Duration::from_millis(10)).unwrap();
            state = next;
        }
    }
    fn release(&self, text: &str) {
        self.state.lock().unwrap().released.insert(text.to_owned());
        self.changed.notify_all();
    }
    fn call_texts(&self) -> Vec<String> { self.state.lock().unwrap().calls.clone() }
    fn cancelled_ids(&self) -> Vec<Uuid> { self.state.lock().unwrap().cancelled.clone() }
    fn labels(&self, request: Uuid) -> Vec<String> { self.state.lock().unwrap().labels.get(&request).cloned().unwrap_or_default() }
    fn unload_count(&self) -> usize { self.state.lock().unwrap().unloads }
}

/// A fixture backend. `resident` and `worker` are what `observed_memory` reports (`None` is not
/// measured), `samples` counts its `observed_memory` calls, and its inference calls are gated on `trace`.
struct ScriptedBackend { trace: Arc<Trace>, resident: Option<i64>, worker: Option<i64>, samples: Arc<AtomicUsize> }
impl ScriptedBackend {
    /// The default fixture: every sample reports 80 resident and 120 worker bytes.
    fn new(trace: Arc<Trace>) -> Self {
        Self { trace, resident: Some(80), worker: Some(120), samples: Arc::new(AtomicUsize::new(0)) }
    }
}
impl ModelRuntimeBackend for ScriptedBackend {
    fn classify(&mut self, request: &ClassificationRequest, cancelled: &AtomicBool)
        -> Result<RuntimeClassification, RuntimeFailure> {
        {
            let mut state = self.trace.state.lock().unwrap();
            state.calls.push(request.text.clone());
            state.entered.insert(request.text.clone());
            state.labels.insert(request.request_id, request.labels.iter().map(|l| l.id.clone()).collect());
            self.trace.changed.notify_all();
        }
        self.trace.wait_until_released_or_cancelled(&request.text, cancelled);
        if cancelled.load(Ordering::Acquire) {
            self.trace.state.lock().unwrap().cancelled.push(request.request_id);
            return Err(RuntimeFailure::Cancelled);
        }
        Ok(RuntimeClassification { request_id: request.request_id,
            scores: request.labels.iter().map(|label| RuntimeScore { label_id: label.id.clone(), value: 0.5 }).collect(),
            covered_labels: request.labels.len(), truncated: false })
    }
    fn generate(&mut self, request: &StructuredGenerationRequest, cancelled: &AtomicBool)
        -> Result<RuntimeGeneration, RuntimeFailure> {
        // Gated on the trace like `classify`, keyed by the rendered input's text.
        let text = String::from_utf8_lossy(&request.rendered_input).into_owned();
        {
            let mut state = self.trace.state.lock().unwrap();
            state.calls.push(text.clone());
            state.entered.insert(text.clone());
            self.trace.changed.notify_all();
        }
        self.trace.wait_until_released_or_cancelled(&text, cancelled);
        if cancelled.load(Ordering::Acquire) { return Err(RuntimeFailure::Cancelled); }
        Ok(RuntimeGeneration { bytes: request.rendered_input.clone(), stop_reason: "fixture".into(), input_tokens: Some(1), output_tokens: Some(1) })
    }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        self.samples.fetch_add(1, Ordering::SeqCst);
        RuntimeMemorySample { resident_bytes: self.resident, worker_bytes: self.worker, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) { self.trace.state.lock().unwrap().unloads += 1; }
}

/// A file changed while the backend loaded fails the session (`AssetMismatch`)
/// and unloads the backend, so it is never used: the manager verifies the
/// descriptor's files again after `factory.load` returns.
#[test]
fn a_file_changed_during_the_load_fails_the_session_and_unloads_the_backend() {
    struct Backend(Arc<AtomicUsize>);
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
        fn unload(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); }
    }
    // The factory changes the weights after the manager's first check, as a
    // writer racing the load would.
    struct Changing { file: PathBuf, unloads: Arc<AtomicUsize> }
    impl ModelRuntimeBackendFactory for Changing {
        fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
            fs::write(&self.file, b"p08 immutable weights fixturE").unwrap();
            Ok(Box::new(Backend(Arc::clone(&self.unloads))))
        }
    }
    let files = PackageFiles::new();
    let descriptor = files.descriptor();
    let unloads = Arc::new(AtomicUsize::new(0));
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Inline,
        Arc::new(Changing { file: files.root.join("weights.bin"), unloads: Arc::clone(&unloads) }), 60_000);
    manager.register(descriptor.clone()).unwrap();
    let lease = manager.reserve(RuntimeReserveRequest { owner_id: "o".into(), package_id: descriptor.package_id.clone(),
        priority: RuntimePriority::Foreground, request_bytes: 0, deadline_millis: now_millis() + 60_000 }).unwrap();
    assert_eq!(manager.session(&descriptor.package_id, &lease).unwrap_err(), RuntimeFailure::AssetMismatch);
    assert_eq!(unloads.load(Ordering::SeqCst), 1);
    assert_eq!(manager.status(now_millis()).physical_copies, 0);
}

/// The fixture descriptor supporting `task` at runtime, under its own revision.
fn descriptor_for_task_at(files: &PackageFiles, revision: &str, task: &str) -> ModelPackageDescriptor {
    let mut value = files.descriptor_with_tasks(&[task]);
    value.checkpoint_revision = revision.into();
    value.package_id = value.derived_package_id().unwrap();
    value
}

fn generation(text: &str, deadline_millis: i64) -> StructuredGenerationRequest {
    StructuredGenerationRequest { request_id: Uuid::new_v4(), rendered_input: text.as_bytes().to_vec(),
        maximum_output_tokens: 8, deadline_millis }
}

/// What one package's backend does in the status tests: the memory it samples (`None` is not
/// measured), a counter of its `observed_memory` calls, and the trace its inference calls are gated on.
struct Plan { trace: Arc<Trace>, resident: Option<i64>, worker: Option<i64>, samples: Arc<AtomicUsize> }
impl Plan {
    fn new(trace: &Arc<Trace>, resident: Option<i64>, worker: Option<i64>) -> Self {
        Self { trace: trace.clone(), resident, worker, samples: Arc::new(AtomicUsize::new(0)) }
    }
}

/// Loads each package's backend from its `Plan`. A package with no plan fails to load.
struct PlannedFactory { plans: HashMap<String, Plan> }
impl ModelRuntimeBackendFactory for PlannedFactory {
    fn load(&self, descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        let plan = self.plans.get(&descriptor.package_id).ok_or(RuntimeFailure::UnsupportedPackage)?;
        Ok(Box::new(ScriptedBackend { trace: plan.trace.clone(), resident: plan.resident,
            worker: plan.worker, samples: plan.samples.clone() }))
    }
}

/// A `generate` call on its own thread, held at the trace gate for `text`. `start` arms the gate,
/// `finish` releases it and returns the call's result. Dropping the value releases the gate and
/// joins the thread, so no path out of a test, a failed assertion included, leaves a backend blocked.
struct GatedGenerate {
    trace: Arc<Trace>,
    text: String,
    thread: Option<thread::JoinHandle<Result<RuntimeGeneration, RuntimeFailure>>>,
}
impl GatedGenerate {
    fn start(manager: &Arc<ModelRuntimeManager>, session: RuntimeSession, trace: &Arc<Trace>, text: &str) -> Self {
        trace.block(text);
        let manager = manager.clone();
        let request = generation(text, now_millis() + 60_000);
        Self {
            trace: trace.clone(),
            text: text.to_owned(),
            thread: Some(thread::spawn(move || manager.generate(&session, &request))),
        }
    }
    /// Waits until the backend has entered the gated call.
    fn wait_entered(&self) { self.trace.wait_until_entered(&self.text); }
    /// Whether the call is still inside the backend.
    fn is_running(&self) -> bool { self.thread.as_ref().is_some_and(|thread| !thread.is_finished()) }
    /// Releases the gate and returns the call's result.
    fn finish(mut self) -> Result<RuntimeGeneration, RuntimeFailure> {
        self.trace.release(&self.text);
        self.thread.take().expect("the call is joined once").join().unwrap()
    }
}
impl Drop for GatedGenerate {
    fn drop(&mut self) {
        self.trace.release(&self.text);
        if let Some(thread) = self.thread.take() { let _ = thread.join(); }
    }
}

/// Runs `manager.status` on its own thread and waits up to two seconds for the answer. `None` means
/// it did not answer in time, so a status that waited on a held backend fails the test instead of
/// hanging it. The caller joins the returned thread once the gate is released.
fn status_on_thread(manager: &Arc<ModelRuntimeManager>) -> (Option<RuntimeStatus>, thread::JoinHandle<()>) {
    let (sender, receiver) = mpsc::channel();
    let manager = manager.clone();
    let handle = thread::spawn(move || { let _ = sender.send(manager.status(now_millis())); });
    (receiver.recv_timeout(Duration::from_secs(2)).ok(), handle)
}

/// Loads one idle package whose backend samples `resident` and `worker`, and returns the status
/// taken while its lease is still held.
fn status_with_one_idle_sampler(resident: Option<i64>, worker: Option<i64>) -> RuntimeStatus {
    let files = PackageFiles::new();
    let descriptor = files.descriptor();
    let trace = Arc::new(Trace::default());
    let plan = Plan::new(&trace, resident, worker);
    let factory = Arc::new(PlannedFactory { plans: HashMap::from([(descriptor.package_id.clone(), plan)]) });
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker, factory, 60_000);
    manager.register(descriptor.clone()).unwrap();
    let lease = manager.reserve(reserve("estate-idle", &descriptor.package_id, 0,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    manager.session(&descriptor.package_id, &lease).unwrap();
    let status = manager.status(now_millis());
    manager.release(&lease);
    status
}

/// The gate (settled S-164): a loaded backend held inside a serialized `generate` call must not hold
/// up `status`. The held package has no sample and is counted as unobserved, and its sampler is never
/// called. The idle package is sampled as usual.
#[test]
fn status_does_not_wait_for_a_backend_held_inside_generate() {
    let files = PackageFiles::new();
    let held = descriptor_for_task_at(&files, "held", "structured-generation");
    let idle = descriptor_at(&files, "idle");
    let trace = Arc::new(Trace::default());
    let held_plan = Plan::new(&trace, Some(5), Some(7));
    let idle_plan = Plan::new(&trace, Some(80), Some(120));
    let held_samples = held_plan.samples.clone();
    let idle_samples = idle_plan.samples.clone();
    let factory = Arc::new(PlannedFactory { plans: HashMap::from([
        (held.package_id.clone(), held_plan), (idle.package_id.clone(), idle_plan),
    ]) });
    let manager = Arc::new(ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker, factory, 60_000));
    manager.register(held.clone()).unwrap();
    manager.register(idle.clone()).unwrap();
    let held_lease = manager.reserve(reserve("estate-held", &held.package_id, 0,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    let idle_lease = manager.reserve(reserve("estate-idle", &idle.package_id, 0,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    let held_session = manager.session(&held.package_id, &held_lease).unwrap();
    manager.session(&idle.package_id, &idle_lease).unwrap();

    let call = GatedGenerate::start(&manager, held_session, &trace, "held-input");
    call.wait_entered();
    let (status, status_thread) = status_on_thread(&manager);
    let still_held = call.is_running();
    let generated = call.finish();
    status_thread.join().unwrap();

    let status = status.expect("status answers within 2s while a backend is held inside generate");
    assert!(still_held, "the held call must still be inside the backend when status answers");
    assert_eq!(status.observed_resident_bytes, Some(80), "only the idle package is sampled");
    assert_eq!(status.observed_worker_bytes, Some(120));
    assert_eq!(status.unobserved_backends, 1, "the held backend is counted as unobserved");
    assert_eq!(held_samples.load(Ordering::SeqCst), 0, "a backend inside a call is never sampled");
    assert_eq!(idle_samples.load(Ordering::SeqCst), 1);
    assert_eq!(status.physical_copies, 2, "a busy backend stays loaded");
    let mut loaded = status.loaded_packages.clone();
    loaded.sort();
    let mut expected = vec![held.package_id.clone(), idle.package_id.clone()];
    expected.sort();
    assert_eq!(loaded, expected, "both packages are loaded");
    assert_eq!(status.active_requests, 1);

    let generated = generated.expect("the held call completes once released");
    assert_eq!(generated.bytes, "held-input".as_bytes());
    let after = manager.status(now_millis());
    assert_eq!(after.unobserved_backends, 0, "no backend is held once the call returns");
    assert_eq!(after.observed_resident_bytes, Some(85), "the held package's 5 joins the idle package's 80");
    assert_eq!(after.observed_worker_bytes, Some(127), "the held package's 7 joins the idle package's 120");
    assert_eq!(held_samples.load(Ordering::SeqCst), 1);
    assert_eq!(idle_samples.load(Ordering::SeqCst), 2);
    assert_eq!(after.active_requests, 0);

    manager.release(&held_lease);
    manager.release(&idle_lease);
}

/// When every loaded backend is inside a call, the observed totals are unknown: `None`, not zero.
#[test]
fn status_with_every_loaded_backend_busy_reports_unknown_not_zero() {
    let files = PackageFiles::new();
    let held = descriptor_for_task_at(&files, "held", "structured-generation");
    let trace = Arc::new(Trace::default());
    let plan = Plan::new(&trace, Some(5), Some(7));
    let samples = plan.samples.clone();
    let factory = Arc::new(PlannedFactory { plans: HashMap::from([(held.package_id.clone(), plan)]) });
    let manager = Arc::new(ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Worker, factory, 60_000));
    manager.register(held.clone()).unwrap();
    let lease = manager.reserve(reserve("estate-held", &held.package_id, 0,
        RuntimePriority::Foreground, now_millis() + 60_000)).unwrap();
    let session = manager.session(&held.package_id, &lease).unwrap();

    let call = GatedGenerate::start(&manager, session, &trace, "held-input");
    call.wait_entered();
    let (status, status_thread) = status_on_thread(&manager);
    let still_held = call.is_running();
    let generated = call.finish();
    status_thread.join().unwrap();

    let status = status.expect("status answers within 2s while every loaded backend is busy");
    assert!(still_held, "the held call must still be inside the backend when status answers");
    assert_eq!(status.observed_resident_bytes, None, "a busy backend's bytes are unknown, not Some(0)");
    assert_eq!(status.observed_worker_bytes, None, "a busy backend's bytes are unknown, not Some(0)");
    assert_eq!(status.unobserved_backends, 1);
    assert_eq!(status.physical_copies, 1);
    assert_eq!(samples.load(Ordering::SeqCst), 0, "a busy backend is not sampled");
    assert!(generated.is_ok(), "the held call completes once released: {generated:?}");
    manager.release(&lease);
}

/// A sampler that reports neither field leaves its backend unobserved. Reporting resident bytes
/// alone is an observation, and the missing worker total stays unknown.
#[test]
fn status_counts_a_sampler_that_returns_nothing_as_unobserved() {
    let silent = status_with_one_idle_sampler(None, None);
    assert_eq!(silent.observed_resident_bytes, None);
    assert_eq!(silent.observed_worker_bytes, None);
    assert_eq!(silent.unobserved_backends, 1, "a sample with neither field is no observation");
    assert_eq!(silent.physical_copies, 1);

    let resident_only = status_with_one_idle_sampler(Some(33), None);
    assert_eq!(resident_only.observed_resident_bytes, Some(33));
    assert_eq!(resident_only.observed_worker_bytes, None, "a missing worker sample is unknown, not zero");
    assert_eq!(resident_only.unobserved_backends, 0, "one field present counts as observed");
}
