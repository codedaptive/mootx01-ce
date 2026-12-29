// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use model_runtime_kit::{
    compile_ahead::{self, CompileAheadQueue, CompileOutcome, ModelUnitCompile},
    host_error_for_walk, mootai_wire, process_policy::EngineRefusalRule, walk_under_rule, ClassificationRequest, ModelCompiledEntry, ModelComputeUnit,
    ModelHost, ModelHostLoaders, ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend,
    RuntimeClassification, RuntimeFailure, RuntimeGeneration, RuntimeMemorySample, RungFailure,
    StructuredGenerationRequest, HostedPairScorer, HostedPlacement, HostedTextKind, ModelHostError, ModelLoadState,
};
use crate::compile_ahead_support::span_encoder_loaders;

struct CompileAheadBackend;

impl ModelRuntimeBackend for CompileAheadBackend {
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

fn descriptor() -> ModelPackageDescriptor {
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: "r".into(), assets: vec![],
        tokenizer_hash: String::new(), architecture: "fixture-classifier".into(), precision: "fp32".into(),
        backend_abi: "test-v1".into(), adapter_version: "1".into(),
        supported_task_kinds: ["classification".to_string()].into(), languages: ["en".to_string()].into(),
        input_limit: 4096, output_limit: 64, installed_bytes: 0, estimated_peak_bytes: 100,
    };
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}

fn loaders(root: &Path, queue: Arc<CompileAheadQueue>) -> ModelHostLoaders {
    let root: PathBuf = root.into();
    let backend = mootai_wire::backend_loader_on(move |descriptor, _| {
        let (backend, _) = walk_under_rule(
            &descriptor.package_id, None, ModelComputeUnit::NeuralEngine, &[], &ModelPlacements::default(),
            EngineRefusalRule::FallBack, || false, || {},
            |unit| if unit != ModelComputeUnit::NeuralEngine { ModelCompiledEntry::None }
                else if root.join(unit.as_str()).is_dir() { ModelCompiledEntry::InPlace }
                else { ModelCompiledEntry::Missing },
            |unit| {
                std::fs::create_dir_all(root.join(unit.as_str())).map_err(|_| RungFailure::Failed(RuntimeFailure::InferenceFailed))?;
                Ok(Box::new(CompileAheadBackend) as Box<dyn ModelRuntimeBackend>)
            },
        ).map_err(|failure| model_runtime_kit::runtime_failure_for_walk(failure, |error| error))?;
        Ok(backend)
    }, queue);
    ModelHostLoaders { backends: Some(backend), ..Default::default() }
}

#[test]
fn all_absent_walk_records_reasons_and_returns_unavailable_backend() {
    let descriptor = descriptor();
    let loader = mootai_wire::backend_loader_on(|descriptor, _| {
        walk_under_rule(
            &descriptor.package_id, None, ModelComputeUnit::NeuralEngine, &[], &ModelPlacements::default(),
            EngineRefusalRule::FallBack, || false, || {}, |_| ModelCompiledEntry::None,
            |unit| Err::<Box<dyn ModelRuntimeBackend>, _>(RungFailure::Absent(match unit {
                ModelComputeUnit::NeuralEngine => "no neural-engine provider in this library",
                ModelComputeUnit::Gpu => "no gpu provider in this library",
                ModelComputeUnit::Cpu => "no cpu provider in this library",
            })),
        ).map(|(backend, _)| backend)
            .map_err(|failure| model_runtime_kit::runtime_failure_for_walk(failure, |_| RuntimeFailure::InferenceFailed))
    }, Arc::new(CompileAheadQueue::new()));
    let reasons = "neural-engine: no neural-engine provider in this library; gpu: no gpu provider in this library; cpu: no cpu provider in this library";
    assert!(matches!(loader(&descriptor, None), Err(ModelHostError::Failed(reason)) if reason == reasons));
    let host = ModelHost::new(ModelHostLoaders { backends: Some(loader), ..Default::default() });
    let request: model_runtime_kit::protocol::WorkerRequest = serde_json::from_str(&serde_json::json!({
        "protocolVersion": 6, "requestId": 1, "classifierLoad": { "descriptor": &descriptor }
    }).to_string()).unwrap();
    let response = mootai_wire::answer(&request, &host);
    assert_eq!(response.runtime_failure.as_deref(), Some("unavailableBackend"));
    let states = host.load_states();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].model, descriptor.package_id);
    assert_eq!(states[0].state, ModelLoadState::Off);
    assert_eq!(states[0].reason.as_deref(), Some(reasons));
}

#[test]
fn install_compile_is_reused_by_the_host() {
    let root = tempfile::tempdir().unwrap();
    let descriptor = descriptor();
    let queue = Arc::new(CompileAheadQueue::new());
    let loaders = loaders(root.path(), Arc::clone(&queue));
    let compile = || compile_ahead::compile(&descriptor, &loaders, &[ModelComputeUnit::NeuralEngine], None, |_, _| {});
    assert_eq!(compile(), vec![ModelUnitCompile { model: descriptor.package_id.clone(), unit: ModelComputeUnit::NeuralEngine, outcome: CompileOutcome::Compiled }]);
    assert!(root.path().join("neural-engine").is_dir());
    assert_eq!(compile(), vec![ModelUnitCompile { model: descriptor.package_id.clone(), unit: ModelComputeUnit::NeuralEngine, outcome: CompileOutcome::AlreadyCompiled }]);
    let host = ModelHost::new(loaders);
    host.load_backend(&descriptor, None).unwrap();
    let status = host.load_states().remove(0);
    assert_eq!(status.unit, Some(ModelComputeUnit::NeuralEngine));
    assert_eq!(status.reason, None);
    queue.wait_idle();
}

#[test]
fn lower_load_queues_compilation_for_fresh_host() {
    let root = tempfile::tempdir().unwrap();
    let descriptor = descriptor();
    let queue = Arc::new(CompileAheadQueue::new());
    let host = ModelHost::new(loaders(root.path(), Arc::clone(&queue)));
    host.load_backend(&descriptor, None).unwrap();
    let lower = host.load_states().remove(0);
    assert_eq!(lower.unit, Some(ModelComputeUnit::Gpu));
    assert_eq!(lower.reason.as_deref(), Some("neural-engine: compiled entry missing; compiling ahead"));
    queue.wait_idle();
    assert!(root.path().join("neural-engine").is_dir());
    let fresh = ModelHost::new(loaders(root.path(), Arc::clone(&queue)));
    fresh.load_backend(&descriptor, None).unwrap();
    let resumed = fresh.load_states().remove(0);
    assert_eq!(resumed.unit, Some(ModelComputeUnit::NeuralEngine));
    assert_eq!(resumed.reason, None);
    queue.wait_idle();
}

struct CompileAheadScorer(HostedPlacement);

impl HostedPairScorer for CompileAheadScorer {
    fn score(&self, _: &str, passages: &[String]) -> Result<Vec<f32>, ModelHostError> {
        Ok(passages.iter().map(|_| 1.0).collect())
    }
    fn hosted_placement(&self) -> Option<HostedPlacement> { Some(self.0.clone()) }
}

fn make_rung(path: &Path, unit: ModelComputeUnit) -> Result<(), RungFailure<ModelHostError>> {
    std::fs::create_dir_all(path.join(unit.as_str())).map_err(|e| RungFailure::Failed(ModelHostError::Failed(e.to_string())))
}

fn encoder_loaders(root: &Path, queue: Arc<CompileAheadQueue>) -> ModelHostLoaders {
    let (entries, rungs) = (root.to_path_buf(), root.to_path_buf());
    span_encoder_loaders(EngineRefusalRule::FallBack,
        move |unit| if unit != ModelComputeUnit::NeuralEngine { ModelCompiledEntry::None }
            else if entries.join(unit.as_str()).is_dir() { ModelCompiledEntry::InPlace }
            else { ModelCompiledEntry::Missing },
        move |unit| make_rung(&rungs, unit), queue)
}

#[test]
fn encoder_lower_load_queues_compile_by_model_id_for_fresh_host() {
    let root = tempfile::tempdir().unwrap();
    let queue = Arc::new(CompileAheadQueue::new());
    let host = ModelHost::new(encoder_loaders(root.path(), Arc::clone(&queue)));
    host.encode("encoder", HostedTextKind::Span, &["text".into()]).unwrap();
    let lower = host.load_states().remove(0);
    assert_eq!(lower.unit, Some(ModelComputeUnit::Gpu));
    assert_eq!(lower.reason.as_deref(), Some("neural-engine: compiled entry missing; compiling ahead"));
    queue.wait_idle();
    assert!(root.path().join("neural-engine").is_dir());
    let fresh = ModelHost::new(encoder_loaders(root.path(), Arc::clone(&queue)));
    fresh.encode("encoder", HostedTextKind::Span, &["text".into()]).unwrap();
    let resumed = fresh.load_states().remove(0);
    assert_eq!(resumed.unit, Some(ModelComputeUnit::NeuralEngine));
    assert_eq!(resumed.reason, None);
    assert_eq!(compile_ahead::compile_model("encoder", fresh.loaders(), &[ModelComputeUnit::NeuralEngine], |_, _| {}),
        vec![ModelUnitCompile { model: "encoder".into(), unit: ModelComputeUnit::NeuralEngine, outcome: CompileOutcome::AlreadyCompiled }]);
    queue.wait_idle();
}

#[test]
fn model_whose_every_unit_waits_on_compile_ahead_is_recorded_waiting() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().to_path_buf();
    let queue = Arc::new(CompileAheadQueue::new());
    let (release, hold) = std::sync::mpsc::channel();
    queue.enqueue("hold", ModelComputeUnit::Cpu, Box::new(move || { hold.recv().unwrap(); Vec::new() }));
    let loader = mootai_wire::pair_scorer_loader_on(move |model, preferred| {
        let (_, placement) = walk_under_rule(
            model, None, preferred, &[], &ModelPlacements::default(),
            EngineRefusalRule::FallBack, || false, || {},
            |unit| if path.join(unit.as_str()).is_dir() { ModelCompiledEntry::InPlace } else { ModelCompiledEntry::Missing },
            |unit| make_rung(&path, unit),
        ).map_err(|failure| host_error_for_walk(failure, |reason| ModelHostError::EngineRefused { model: model.into(), reason }))?;
        Ok(Arc::new(CompileAheadScorer(HostedPlacement { unit: placement.unit, fallback_reason: placement.fallback_reason })) as Arc<dyn HostedPairScorer>)
    }, Arc::clone(&queue));
    let mut loaders = ModelHostLoaders::default();
    loaders.pair_scorers.insert("scorer".into(), loader);
    let host = ModelHost::new(loaders);
    host.recheck_after_compiles_on(&queue);
    assert!(matches!(host.score("scorer", "q", &["p".into()]), Err(ModelHostError::Unavailable {
        model, state: ModelLoadState::Waiting, reason: Some(reason),
    }) if model == "scorer" && reason == "compiled entry missing; compiling ahead"));
    let status = host.load_states().remove(0);
    assert_eq!(status.state, ModelLoadState::Waiting);
    assert_eq!(status.reason.as_deref(), Some("compiled entry missing; compiling ahead"));
    release.send(()).unwrap();
    queue.wait_idle();
    assert!(root.path().join("neural-engine").is_dir());
    assert!(host.load_states().is_empty());
    assert_eq!(host.score("scorer", "q", &["p".into()]).unwrap(), vec![1.0]);
    let status = host.load_states().remove(0);
    assert_eq!(status.state, ModelLoadState::Running);
    assert_eq!(status.unit, Some(ModelComputeUnit::NeuralEngine));
}

#[test]
fn move_up_waits_for_the_queue() {
    use ModelComputeUnit::{Cpu, Gpu, NeuralEngine};
    let queue = Arc::new(CompileAheadQueue::new());
    let host = Arc::new(ModelHost::new(ModelHostLoaders::default()));
    host.recheck_after_compiles_on(&queue);
    host.record_placement("queue-move-up", Some(HostedPlacement { unit: Gpu, fallback_reason: Some("engine missing".into()) }));
    let (release, hold) = std::sync::mpsc::channel();
    queue.enqueue("queue-move-up", NeuralEngine, Box::new(move || {
        hold.recv().unwrap();
        vec![ModelUnitCompile { model: "queue-move-up".into(), unit: NeuralEngine, outcome: CompileOutcome::Compiled }]
    }));
    let (observed, receive) = std::sync::mpsc::channel();
    let observing_host = Arc::clone(&host);
    queue.enqueue("queue-move-up", Cpu, Box::new(move || {
        observed.send(observing_host.load_states()[0].move_up_unit()).unwrap();
        vec![ModelUnitCompile { model: "queue-move-up".into(), unit: Cpu, outcome: CompileOutcome::Failed("compile failed".into()) }]
    }));
    release.send(()).unwrap();
    queue.wait_idle();
    assert_eq!(receive.recv().unwrap(), None);
    let states = host.load_states();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].state, ModelLoadState::RunningLower);
    assert_eq!(states[0].unit, Some(Gpu));
    assert_eq!(states[0].move_up_unit(), Some(NeuralEngine));
}

#[test]
fn new_does_not_subscribe() {
    let queue = CompileAheadQueue::shared();
    let host = ModelHost::new(ModelHostLoaders::default());
    let model = "new-does-not-subscribe-amendment-three";
    host.record_failure(model, &ModelHostError::Unavailable {
        model: model.into(), state: ModelLoadState::Waiting, reason: Some("compiled entry missing; compiling ahead".into()),
    });
    queue.enqueue(model, ModelComputeUnit::NeuralEngine, Box::new(move || vec![ModelUnitCompile {
        model: model.into(), unit: ModelComputeUnit::NeuralEngine, outcome: CompileOutcome::Compiled,
    }]));
    queue.wait_idle();
    let states = host.load_states();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].state, ModelLoadState::Waiting);
    assert_eq!(states[0].reason.as_deref(), Some("compiled entry missing; compiling ahead"));
    host.recheck_after_compiles_on(&queue);
    queue.enqueue(model, ModelComputeUnit::NeuralEngine, Box::new(move || vec![ModelUnitCompile {
        model: model.into(), unit: ModelComputeUnit::NeuralEngine, outcome: CompileOutcome::Compiled,
    }]));
    queue.wait_idle();
    assert!(host.load_states().is_empty());
}
