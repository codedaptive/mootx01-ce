// codechi:test zit
use super::*;
use crate::quiet_backend::Quiet;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender};
use std::sync::Barrier;
use std::time::Duration;

struct Fixed(Option<HostedPlacement>);
impl HostedSpanEncoder for Fixed {
    fn encode(&self, texts: &[String], kind: HostedTextKind) -> Result<Vec<Vec<f32>>, ModelHostError> {
        if texts.iter().any(|t| t == "refused shape") {
            return Err(ModelHostError::EngineRefused { model: "on".into(), reason: "refused on run".into() });
        }
        Ok(texts.iter().map(|t| vec![t.len() as f32, if kind == HostedTextKind::Query { 1.0 } else { 0.0 }]).collect())
    }
    fn hosted_placement(&self) -> Option<HostedPlacement> { self.0.clone() }
}

#[test]
fn a_chip_takes_one_running_and_one_waiting_request() {
    let lanes = Arc::new(ChipLanes::new());
    let (gate, wait) = sync_channel::<()>(0);
    let (report, reports) = channel::<ChipSlotCount>();
    let (l1, r1) = (Arc::clone(&lanes), report.clone());
    assert!(lanes.submit(ModelComputeUnit::NeuralEngine, move || { wait.recv().unwrap(); 1 }, move |_| r1.send(l1.free()).unwrap()));
    let (l2, r2) = (Arc::clone(&lanes), report);
    assert!(lanes.submit(ModelComputeUnit::NeuralEngine, || 2, move |_| r2.send(l2.free()).unwrap()));
    assert!(!lanes.submit(ModelComputeUnit::NeuralEngine, || 3, |_| {}));
    assert_eq!(lanes.free(), ChipSlotCount { neural_engine: 0, gpu: 2, cpu: 2 });
    assert!(lanes.submit(ModelComputeUnit::Gpu, || 4, |_| {}));
    gate.send(()).unwrap();
    // Each delivery runs after its own slot is freed, in arrival order.
    assert_eq!([reports.recv().unwrap().neural_engine, reports.recv().unwrap().neural_engine], [1, 2]);
    lanes.finish();
}

#[test]
fn a_waiting_reason_gives_its_gpu_first_value() {
    let host = ModelHost::new(ModelHostLoaders::default());
    // A model id carrying a quote round-trips: the value ends at the reason's last quote.
    host.record_failure("q\"m", &ModelHostError::EngineRefused { model: "q\"m".into(), reason: "no ANE resources".into() });
    let quoted = host.load_states().into_iter().find(|s| s.model == "q\"m").unwrap();
    assert_eq!(quoted.reason.as_deref(), Some("no ANE resources; restart mootai with --gpu-first \"q\"m\""));
    assert_eq!(quoted.gpu_first_value().as_deref(), Some("q\"m"));
    // A refusal reason that itself carries the hint: the value is read after the hint's last occurrence.
    host.record_failure("b", &ModelHostError::EngineRefused { model: "b".into(),
        reason: "x; restart mootai with --gpu-first \"a\"".into() });
    let hinted = host.load_states().into_iter().find(|s| s.model == "b").unwrap();
    assert_eq!(hinted.reason.as_deref(),
        Some("x; restart mootai with --gpu-first \"a\"; restart mootai with --gpu-first \"b\""));
    assert_eq!(hinted.gpu_first_value().as_deref(), Some("b"));
    // A model id opening with a combining mark: the search is by byte, and the value round-trips.
    host.record_failure("\u{301}m", &ModelHostError::EngineRefused { model: "\u{301}m".into(),
        reason: "no ANE resources".into() });
    let combining = host.load_states().into_iter().find(|s| s.model == "\u{301}m").unwrap();
    assert_eq!(combining.reason.as_deref(), Some("no ANE resources; restart mootai with --gpu-first \"\u{301}m\""));
    assert_eq!(combining.gpu_first_value().as_deref(), Some("\u{301}m"));
    let status = |state, reason: Option<&str>| ModelLoadStatus { model: "m".into(), state, unit: None,
        reason: reason.map(Into::into) };
    let reason = Some("no ANE resources; restart mootai with --gpu-first \"m\"");
    assert_eq!(status(ModelLoadState::Waiting, reason).gpu_first_value().as_deref(), Some("m"));
    for state in [ModelLoadState::Off, ModelLoadState::Running, ModelLoadState::RunningLower] {
        assert_eq!(status(state, reason).gpu_first_value(), None);
    }
    assert_eq!(status(ModelLoadState::Waiting, Some("no ANE resources")).gpu_first_value(), None);
    assert_eq!(status(ModelLoadState::Waiting, None).gpu_first_value(), None);
    assert_eq!(status(ModelLoadState::Waiting, Some("no ANE resources; restart mootai with --gpu-first \"\""))
        .gpu_first_value(), None);
    // No closing quote: no value.
    assert_eq!(status(ModelLoadState::Waiting, Some("no ANE resources; restart mootai with --gpu-first \"m"))
        .gpu_first_value(), None);
    // Text after the closing quote is ignored: the value ends at the reason's last quote.
    assert_eq!(status(ModelLoadState::Waiting, Some("no ANE resources; restart mootai with --gpu-first \"m\" extra"))
        .gpu_first_value().as_deref(), Some("m"));
}

#[test]
fn each_load_ends_in_one_state() {
    let mut loaders = ModelHostLoaders::default();
    loaders.span_encoders.insert("on".into(), Box::new(|_, unit| Ok(Arc::new(Fixed(Some(HostedPlacement { unit, fallback_reason: None }))))));
    loaders.span_encoders.insert("lower".into(), Box::new(|_, _| Ok(Arc::new(Fixed(Some(HostedPlacement {
        unit: ModelComputeUnit::Cpu, fallback_reason: Some("neural-engine: no".into()) }))))));
    loaders.span_encoders.insert("refused".into(), Box::new(|model, _| Err(ModelHostError::EngineRefused {
        model: model.into(), reason: "no ANE resources".into() })));
    loaders.span_encoders.insert("broken".into(), Box::new(|_, _| Err(ModelHostError::Failed("no r<rows>_l<length> entrypoint".into()))));
    let host = ModelHost::new(loaders);
    let a = || vec!["abc".to_string()];
    assert_eq!(host.encode("on", HostedTextKind::Query, &a()).unwrap(), vec![vec![3.0, 1.0]]);
    host.encode("lower", HostedTextKind::Span, &a()).unwrap();
    assert!(matches!(host.encode("refused", HostedTextKind::Span, &a()), Err(ModelHostError::EngineRefused { .. })));
    assert!(matches!(host.encode("broken", HostedTextKind::Span, &a()), Err(ModelHostError::Failed(_))));
    assert_eq!(host.encode("absent", HostedTextKind::Span, &[]), Err(ModelHostError::NotHosted("absent".into())));
    assert!(matches!(host.encode("refused", HostedTextKind::Span, &a()), Err(ModelHostError::Unavailable { .. })));
    let states: BTreeMap<_, _> = host.load_states().into_iter().map(|s| (s.model.clone(), s)).collect();
    assert_eq!(states["on"], ModelLoadStatus { model: "on".into(), state: ModelLoadState::Running,
        unit: Some(ModelComputeUnit::NeuralEngine), reason: None });
    assert_eq!(states["lower"], ModelLoadStatus { model: "lower".into(), state: ModelLoadState::RunningLower,
        unit: Some(ModelComputeUnit::Cpu), reason: Some("neural-engine: no".into()) });
    assert_eq!(states["refused"].state, ModelLoadState::Waiting);
    assert_eq!(states["refused"].unit, None);
    assert_eq!(states["refused"].reason.as_deref(), Some("no ANE resources; restart mootai with --gpu-first \"refused\""));
    assert_eq!(states["refused"].gpu_first_value().as_deref(), Some("refused"));
    assert_eq!(states["broken"].state, ModelLoadState::Off);
    assert_eq!(states["broken"].reason.as_deref(), Some("no r<rows>_l<length> entrypoint"));
    assert_eq!(states["absent"], ModelLoadStatus { model: "absent".into(), state: ModelLoadState::Off,
        unit: None, reason: Some("not hosted by this process".into()) });
    assert_eq!(host.unit_for("on", ModelComputeUnit::NeuralEngine), Some(ModelComputeUnit::NeuralEngine));
    assert_eq!(host.unit_for("lower", ModelComputeUnit::NeuralEngine), Some(ModelComputeUnit::Cpu));
    assert_eq!(host.unit_for("refused", ModelComputeUnit::NeuralEngine), None);
    assert_eq!(host.unit_for("broken", ModelComputeUnit::NeuralEngine), None);
    // The wire spelling of the reports.
    assert_eq!(serde_json::to_value(&states["refused"]).unwrap()["state"], "waiting");
    assert_eq!(serde_json::to_value(&states["lower"]).unwrap()["state"], "runningLower");
    assert_eq!(serde_json::to_value(host.lanes.free()).unwrap(), serde_json::json!({"neuralEngine": 2, "gpu": 2, "cpu": 2}));
    // A refusal on a run (a shape first used after the load) drops the model, which then waits.
    assert!(matches!(host.encode("on", HostedTextKind::Span, &["refused shape".to_string()]), Err(ModelHostError::EngineRefused { .. })));
    assert_eq!(host.unit_for("on", ModelComputeUnit::NeuralEngine), None);
    assert_eq!(host.load_states().into_iter().find(|s| s.model == "on").unwrap().state, ModelLoadState::Waiting);
}

/// The only test that sets the GPU-first set. It holds `process_policy::GPU_FIRST_TEST_LOCK`,
/// which the defaults test in `process_policy` also takes before it reads the set, and it
/// uses a model name no other test loads. It clears the set before it returns, with the lock held.
#[test]
fn a_gpu_first_model_starts_at_the_gpu_and_runs_lower() {
    let _guard = process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let started = Arc::new(Mutex::new(None));
    let seen = Arc::clone(&started);
    let mut loaders = ModelHostLoaders::default();
    loaders.span_encoders.insert("gpu-first-only".into(), Box::new(move |_, unit| {
        *seen.lock().unwrap() = Some(unit);
        Ok(Arc::new(Fixed(Some(HostedPlacement { unit, fallback_reason: None }))) as Arc<dyn HostedSpanEncoder>)
    }));
    let host = ModelHost::new(loaders);
    process_policy::set_gpu_first_models(["gpu-first-only".to_string()].into());
    host.encode("gpu-first-only", HostedTextKind::Span, &["a".to_string()]).unwrap();
    process_policy::set_gpu_first_models(Default::default());
    assert_eq!(*started.lock().unwrap(), Some(ModelComputeUnit::Gpu));
    assert_eq!(host.load_states(), vec![ModelLoadStatus { model: "gpu-first-only".into(),
        state: ModelLoadState::RunningLower, unit: Some(ModelComputeUnit::Gpu), reason: Some("started GPU-first (--gpu-first)".into()) }]);
}

#[test]
fn a_start_unit_floors_the_starting_unit_and_runs_lower() {
    use ModelComputeUnit::*;
    let _guard = process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let host = ModelHost::new(ModelHostLoaders::default());
    ModelHost::adopt_start_unit(Some(Gpu));
    let starts = [host.starting_unit("floored", NeuralEngine), host.starting_unit("floored", Gpu), host.starting_unit("floored", Cpu)];
    host.record_placement("floored-gpu", Some(HostedPlacement { unit: Gpu, fallback_reason: None }));
    host.record_placement("floored-cpu", Some(HostedPlacement { unit: Cpu, fallback_reason: Some("gpu: no device".into()) }));
    ModelHost::adopt_start_unit(None);
    assert_eq!(starts, [Gpu, Gpu, Cpu]);
    let mut states = host.load_states();
    states.sort_by(|a, b| a.model.cmp(&b.model));
    assert_eq!(states, vec![
        ModelLoadStatus { model: "floored-cpu".into(), state: ModelLoadState::RunningLower, unit: Some(Cpu), reason: Some("gpu: no device".into()) },
        ModelLoadStatus { model: "floored-gpu".into(), state: ModelLoadState::RunningLower, unit: Some(Gpu), reason: Some("started on the gpu (--start-unit)".into()) },
    ]);
}

/// The threads that race one first call in each single-load test.
const CALLERS: usize = 8;

/// How long a latch's first invocation waits for a second. The deadline only
/// times the passing path: a host that loads once never makes a second
/// invocation, so the first waits this long and then loads. No test uses it
/// to create overlap; the barrier and the latch do that.
const LATCH_DEADLINE: Duration = Duration::from_millis(500);

/// The loader latch the single-load tests share. Each loader invocation
/// counts itself with `enter`. The first invocation waits until a second
/// invocation opens the latch or `LATCH_DEADLINE` passes, whichever is first.
/// A host that guards its loads never makes a second invocation, so the count
/// stays at 1. A host that does not guard them makes the second invocation
/// within milliseconds, and the count shows it.
struct Latch {
    calls: AtomicUsize,
    // The Receiver is Send but not Sync, and a loader closure must be Sync,
    // so both endpoints sit behind a Mutex.
    open: Mutex<Sender<()>>,
    wait: Mutex<Receiver<()>>,
}

impl Latch {
    fn new() -> Self {
        let (open, wait) = channel::<()>();
        Self { calls: AtomicUsize::new(0), open: Mutex::new(open), wait: Mutex::new(wait) }
    }

    /// Count one invocation and return the count it made (1 for the first).
    fn enter(&self) -> usize {
        let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if n == 1 {
            // A message sent before this wait starts is buffered, so a second
            // invocation that lands first still opens the latch.
            let _ = self.wait.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(LATCH_DEADLINE);
        } else if n == 2 {
            let _ = self.open.lock().unwrap_or_else(|p| p.into_inner()).send(());
        }
        n
    }

    /// How many invocations have been counted.
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

fn descriptor(revision: &str) -> ModelPackageDescriptor {
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(&serde_json::json!({"packageID": "", "checkpointRevision": revision, "assets": [],
        "tokenizerHash": "", "architecture": "a", "precision": "fp16", "backendABI": "b", "adapterVersion": "v",
        "supportedTaskKinds": ["classification"], "languages": ["en"], "inputLimit": 1, "outputLimit": 0,
        "installedBytes": 0, "estimatedPeakBytes": 1}).to_string()).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    descriptor
}

/// The hosted model the concurrent first callers share; `Arc::ptr_eq` tells the instances apart.
struct Tiny;

/// A second hosted type, asked for under `Tiny`'s name by the hosted-type refusal
/// tests. Its `make` must never run: a name already hosted as `Tiny`, or joined as `Tiny`, is refused.
struct Other;

/// A trait a hosted request can name as its type, through `Box<dyn HostedTrait>`.
trait HostedTrait: Send + Sync {}
impl HostedTrait for Tiny {}

/// Eight concurrent first calls of one hosted model run `make` once, and
/// every caller gets the same instance.
#[test]
fn concurrent_first_calls_of_a_hosted_model_share_one_load() {
    let host = ModelHost::new(ModelHostLoaders::default());
    let latch = Latch::new();
    let barrier = Barrier::new(CALLERS);
    let made: Vec<Result<Arc<Tiny>, ModelHostError>> = std::thread::scope(|scope| {
        let callers: Vec<_> = (0..CALLERS).map(|_| scope.spawn(|| {
            barrier.wait();
            host.hosted_model("tiny", || { latch.enter(); Ok(Tiny) })
        })).collect();
        callers.into_iter().map(|caller| caller.join().unwrap()).collect()
    });
    assert_eq!(latch.calls(), 1, "make ran once for eight concurrent first calls");
    let hosted: Vec<Arc<Tiny>> = made.into_iter().map(|result| result.unwrap()).collect();
    assert!(hosted.iter().all(|instance| Arc::ptr_eq(instance, &hosted[0])), "every caller holds the one instance");
}

/// Eight concurrent first encodes through one span encoder run its loader
/// once, every call succeeds with the same vectors, and the model is running.
#[test]
fn concurrent_first_calls_of_a_span_encoder_share_one_load() {
    let latch = Arc::new(Latch::new());
    let loader = Arc::clone(&latch);
    let mut loaders = ModelHostLoaders::default();
    loaders.span_encoders.insert("shared".into(), Box::new(move |_: &str, unit: ModelComputeUnit|
        -> Result<Arc<dyn HostedSpanEncoder>, ModelHostError> {
        loader.enter();
        Ok(Arc::new(Fixed(Some(HostedPlacement { unit, fallback_reason: None }))) as Arc<dyn HostedSpanEncoder>)
    }));
    let host = ModelHost::new(loaders);
    let texts = vec!["abc".to_string()];
    let barrier = Barrier::new(CALLERS);
    let results: Vec<Result<Vec<Vec<f32>>, ModelHostError>> = std::thread::scope(|scope| {
        let callers: Vec<_> = (0..CALLERS).map(|_| scope.spawn(|| {
            barrier.wait();
            host.encode("shared", HostedTextKind::Query, &texts)
        })).collect();
        callers.into_iter().map(|caller| caller.join().unwrap()).collect()
    });
    assert_eq!(latch.calls(), 1, "the span encoder's loader ran once for eight concurrent first calls");
    let expected: Result<Vec<Vec<f32>>, ModelHostError> = Ok(vec![vec![3.0, 1.0]]);
    assert!(results.iter().all(|result| *result == expected), "every call succeeded with the same vectors: {results:?}");
    let state = host.load_states().into_iter().find(|s| s.model == "shared").map(|s| s.state);
    assert_eq!(state, Some(ModelLoadState::Running));
}

/// The match is on the type a value was first requested as. A value first
/// requested as `Box<dyn HostedTrait>` is served again to that type with one make, and
/// refused to its concrete type `Tiny`.
#[test]
fn a_hosted_model_matches_the_requested_trait_object_type() {
    let host = ModelHost::new(ModelHostLoaders::default());
    let makes = AtomicUsize::new(0);
    let make = || -> Result<Box<dyn HostedTrait>, ModelHostError> {
        makes.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Tiny))
    };
    let first = host.hosted_model("tiny", make).expect("tiny is hosted as Box<dyn HostedTrait>");
    let again = host.hosted_model("tiny", make).expect("the stored Box<dyn HostedTrait> is returned");
    assert_eq!(makes.load(Ordering::SeqCst), 1, "make ran once for two requests of one type");
    assert!(Arc::ptr_eq(&first, &again), "the second request gets the stored instance");
    let refusal = host.hosted_model("tiny", || {
        makes.fetch_add(1, Ordering::SeqCst);
        Ok(Tiny)
    }).err();
    assert_eq!(refusal, Some(ModelHostError::Failed("tiny: hosted as another type".into())),
        "the concrete type is refused for a value first requested as a trait object");
    assert_eq!(makes.load(Ordering::SeqCst), 1, "the refused request's make never ran");
}

#[test]
fn a_stored_hosted_model_requested_as_a_trait_object_is_refused() {
    let host = ModelHost::new(ModelHostLoaders::default());
    let first = host.hosted_model::<Tiny>("tiny", || Ok(Tiny)).expect("tiny is hosted as Tiny");
    let makes = AtomicUsize::new(0);
    let refusal = host.hosted_model::<Box<dyn HostedTrait>>("tiny", || {
        makes.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Tiny))
    }).err();
    assert_eq!(refusal, Some(ModelHostError::Failed("tiny: hosted as another type".into())));
    assert_eq!(makes.load(Ordering::SeqCst), 0, "the trait object's make never ran");
    assert!(host.load_states().iter().all(|s| s.model != "tiny"), "no state is recorded for tiny");
    let again = host.hosted_model::<Tiny>("tiny", || Ok(Tiny)).expect("the stored Tiny is returned");
    assert!(Arc::ptr_eq(&first, &again), "a later Tiny request gets the stored instance");
}

/// Once `tiny` is stored as a `Tiny`, a request for it as an `Other` is
/// refused with `Failed`, the `Other` make never runs, no state is recorded for
/// `tiny`, and a later `Tiny` request gets the stored instance.
#[test]
fn a_stored_hosted_model_refuses_another_type_and_keeps_its_instance() {
    let host = ModelHost::new(ModelHostLoaders::default());
    let first = host.hosted_model("tiny", || Ok(Tiny)).expect("tiny is hosted as Tiny");
    let other_makes = AtomicUsize::new(0);
    let refusal = host.hosted_model("tiny", || {
        other_makes.fetch_add(1, Ordering::SeqCst);
        Ok(Other)
    }).err();
    assert_eq!(refusal, Some(ModelHostError::Failed("tiny: hosted as another type".into())),
        "a stored model asked for as another type is refused");
    assert_eq!(other_makes.load(Ordering::SeqCst), 0, "the other type's make never ran");
    assert!(host.load_states().iter().all(|s| s.model != "tiny"), "no state is recorded for tiny");
    let again = host.hosted_model("tiny", || Ok(Tiny)).expect("the stored Tiny is returned");
    assert!(Arc::ptr_eq(&first, &again), "a later Tiny request gets the stored instance");
}

/// A request for `tiny` as an `Other` joins a load of `tiny` as a `Tiny`
/// that is held open. Once that load ends, the joiner is refused with `Failed`, the
/// leader gets its `Tiny`, the `Other` make never runs, no state is recorded for
/// `tiny`, and a later `Tiny` request gets the leader's instance.
#[test]
fn a_hosted_model_joiner_of_another_type_is_refused_and_the_leader_keeps_its_instance() {
    let (entered, on_entered) = channel::<()>();
    let (release, gate) = channel::<()>();
    // A Receiver is not Sync, and the leader's make is shared by reference into its thread, so the
    // Receiver sits behind a Mutex; the Sender is wrapped too, though Sync
    // does not require it.
    let (entered, gate) = (Mutex::new(entered), Mutex::new(gate));
    let host = ModelHost::new(ModelHostLoaders::default());
    let other_makes = AtomicUsize::new(0);
    let attached = || host.state().loading_hosted.get("tiny").map_or(0, Arc::strong_count);
    let (leader, refusal) = std::thread::scope(|scope| {
        let leader = scope.spawn(|| host.hosted_model("tiny", || {
            let _ = entered.lock().unwrap_or_else(|p| p.into_inner()).send(());
            let _ = gate.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
            Ok(Tiny)
        }));
        on_entered.recv_timeout(Duration::from_secs(10)).expect("the leader's make is in flight");
        // The map and the leader each hold the flight; the joiner holds one more.
        let joiner = scope.spawn(|| host.hosted_model("tiny", || {
            other_makes.fetch_add(1, Ordering::SeqCst);
            Ok(Other)
        }).err());
        await_until(|| attached() >= 3);
        release.send(()).expect("the gate is open");
        (leader.join().unwrap(), joiner.join().unwrap())
    });
    let first = leader.expect("the leader's load ends as Tiny");
    assert_eq!(refusal, Some(ModelHostError::Failed("tiny: hosted as another type".into())),
        "the joiner asked for as another type is refused");
    assert_eq!(other_makes.load(Ordering::SeqCst), 0, "the other type's make never ran");
    assert!(host.load_states().iter().all(|s| s.model != "tiny"), "no state is recorded for tiny");
    let again = host.hosted_model("tiny", || Ok(Tiny)).expect("the stored Tiny is returned");
    assert!(Arc::ptr_eq(&first, &again), "a later Tiny request gets the leader's instance");
}

/// A load of `tiny` as a `Tiny` fails with `E` while a request
/// for it as an `Other` is joined to it. The joiner gets `E`, not the type refusal,
/// because a failed load is handed to its joiners before the downcast runs; the
/// `Other` make never runs.
#[test]
fn a_hosted_model_joiner_of_another_type_gets_the_load_failure() {
    let (entered, on_entered) = channel::<()>();
    let (release, gate) = channel::<()>();
    // A Receiver is not Sync, and the leader's make is shared by reference into its thread, so the
    // Receiver sits behind a Mutex; the Sender is wrapped too, though Sync
    // does not require it.
    let (entered, gate) = (Mutex::new(entered), Mutex::new(gate));
    let host = ModelHost::new(ModelHostLoaders::default());
    let other_makes = AtomicUsize::new(0);
    let attached = || host.state().loading_hosted.get("tiny").map_or(0, Arc::strong_count);
    let failure = ModelHostError::Failed("tiny: the load failed".into());
    let (leader, joiner) = std::thread::scope(|scope| {
        let leader = scope.spawn(|| host.hosted_model::<Tiny>("tiny", || {
            let _ = entered.lock().unwrap_or_else(|p| p.into_inner()).send(());
            let _ = gate.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
            Err(failure.clone())
        }).err());
        on_entered.recv_timeout(Duration::from_secs(10)).expect("the leader's make is in flight");
        // The map and the leader each hold the flight; the joiner holds one more.
        let joiner = scope.spawn(|| host.hosted_model("tiny", || {
            other_makes.fetch_add(1, Ordering::SeqCst);
            Ok(Other)
        }).err());
        await_until(|| attached() >= 3);
        release.send(()).expect("the gate is open");
        (leader.join().unwrap(), joiner.join().unwrap())
    });
    assert_eq!(leader, Some(failure.clone()), "the leader's load fails with its error");
    assert_eq!(joiner, Some(failure), "a joiner of another type gets the load's error");
    assert_eq!(other_makes.load(Ordering::SeqCst), 0, "the other type's make never ran");
}

#[test]
fn a_failed_load_reaches_every_joined_caller_and_a_forgotten_backend_loads_again() {
    let latch = Arc::new(Latch::new());
    let loader = Arc::clone(&latch);
    let loaders = ModelHostLoaders {
        backends: Some(Box::new(move |_: &ModelPackageDescriptor, _: Option<&str>|
            -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), ModelHostError> {
            if loader.enter() == 1 {
                return Err(ModelHostError::Failed("broken".into()));
            }
            Ok((Box::new(Quiet) as Box<dyn ModelRuntimeBackend>,
                Some(HostedPlacement { unit: ModelComputeUnit::NeuralEngine, fallback_reason: None })))
        })),
        ..Default::default()
    };
    let host = ModelHost::new(loaders);
    let desc = descriptor("judge-pkg");
    let barrier = Barrier::new(CALLERS);
    let results: Vec<Result<(), ModelHostError>> = std::thread::scope(|scope| {
        let callers: Vec<_> = (0..CALLERS).map(|_| scope.spawn(|| {
            barrier.wait();
            host.load_backend(&desc, None)
        })).collect();
        callers.into_iter().map(|caller| caller.join().unwrap()).collect()
    });
    assert_eq!(latch.calls(), 1, "the backend loader ran once for eight concurrent loads of one descriptor");
    let loader_error = ModelHostError::Failed("broken".into());
    assert!(results.iter().all(|result| match result {
        Err(error) => *error == loader_error || matches!(error, ModelHostError::Unavailable { .. }),
        Ok(()) => false,
    }), "every caller got the loader's error or unavailable: {results:?}");
    let state = host.load_states().into_iter().find(|s| s.model == desc.package_id).map(|s| s.state);
    assert_eq!(state, Some(ModelLoadState::Off));
    host.unload_backend(&desc.package_id);
    host.load_backend(&desc, None).expect("a forgotten backend loads again");
    assert_eq!(latch.calls(), 2, "the forgotten backend's loader ran again");
    let state = host.load_states().into_iter().find(|s| s.model == desc.package_id).map(|s| s.state);
    assert_eq!(state, Some(ModelLoadState::Running));
}

/// Polls `ready` until it holds. The test fails after ten seconds, so a host
/// that never reaches the state awaited fails the test instead of hanging it.
fn await_until(ready: impl Fn() -> bool) {
    let started = std::time::Instant::now();
    while !ready() {
        assert!(started.elapsed() < Duration::from_secs(10), "the awaited state was never reached");
        std::thread::yield_now();
    }
}

/// A loader that panics on the leader while the joiners wait: every joiner gets
/// the panic as its failure, the model is left off, and nothing hangs.
#[test]
fn a_panicking_load_fails_every_joined_caller_and_leaves_the_model_off() {
    let (release, gate) = channel::<()>();
    // A Receiver is Send but not Sync, and a loader must be Sync, so the gate sits behind a Mutex.
    let gate = Mutex::new(gate);
    let mut loaders = ModelHostLoaders::default();
    loaders.span_encoders.insert("boom".into(), Box::new(move |_: &str, _: ModelComputeUnit|
        -> Result<Arc<dyn HostedSpanEncoder>, ModelHostError> {
        // The panic waits for the test's release, sent once every joiner has attached.
        let _ = gate.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
        panic!("the loader panics");
    }));
    let host = ModelHost::new(loaders);
    let texts = vec!["abc".to_string()];
    // The map and the leader each hold the flight, and each waiting joiner holds one more.
    let attached = || host.state().encoding.get("boom").map_or(0, Arc::strong_count);
    let (leader, joiners) = std::thread::scope(|scope| {
        let leader = scope.spawn(|| host.encode("boom", HostedTextKind::Span, &texts));
        await_until(|| host.state().encoding.contains_key("boom"));
        let joiners: Vec<_> = (1..CALLERS)
            .map(|_| scope.spawn(|| host.encode("boom", HostedTextKind::Span, &texts))).collect();
        await_until(|| attached() >= CALLERS + 1);
        release.send(()).expect("the gate is open");
        let leader = leader.join();
        let joiners: Vec<_> = joiners.into_iter().map(|joiner| joiner.join().unwrap()).collect();
        (leader, joiners)
    });
    assert!(leader.is_err(), "the leader's thread ends in the loader's panic");
    let failure = ModelHostError::Failed("boom: load panicked".into());
    assert!(joiners.iter().all(|outcome| *outcome == Err(failure.clone())),
        "every joined caller got the panic as its failure: {joiners:?}");
    let state = host.load_states().into_iter().find(|s| s.model == "boom").map(|s| s.state);
    assert_eq!(state, Some(ModelLoadState::Off));
    assert!(matches!(host.encode("boom", HostedTextKind::Span, &texts), Err(ModelHostError::Unavailable { .. })),
        "a later call finds the model off");
}

/// A backend that counts its unloads and may signal each one.
struct Counted {
    unloads: Arc<AtomicUsize>,
    signal: Option<Sender<()>>,
}
impl ModelRuntimeBackend for Counted {
    fn classify(&mut self, _: &crate::ClassificationRequest, _: &AtomicBool) -> Result<crate::RuntimeClassification, crate::RuntimeFailure> {
        Err(crate::RuntimeFailure::UnsupportedPackage)
    }
    fn generate(&mut self, _: &crate::StructuredGenerationRequest, _: &AtomicBool) -> Result<crate::RuntimeGeneration, crate::RuntimeFailure> {
        Err(crate::RuntimeFailure::UnsupportedPackage)
    }
    fn observed_memory(&self, now_millis: i64) -> crate::RuntimeMemorySample {
        crate::RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) {
        self.unloads.fetch_add(1, Ordering::SeqCst);
        if let Some(signal) = &self.signal { let _ = signal.send(()); }
    }
}

#[test]
fn unload_all_discards_a_backend_load_in_flight_and_fails_its_callers() {
    let (entered, on_entered) = channel::<()>();
    let (release, gate) = channel::<()>();
    let (other_unloaded, on_other_unloaded) = channel::<()>();
    let loads = Arc::new(AtomicUsize::new(0));
    let held_unloads = Arc::new(AtomicUsize::new(0));
    let other_unloads = Arc::new(AtomicUsize::new(0));
    let (counted_loads, counted_held, counted_other) = (Arc::clone(&loads), Arc::clone(&held_unloads), Arc::clone(&other_unloads));
    let (entered, gate, other_unloaded) = (Mutex::new(entered), Mutex::new(gate), Mutex::new(other_unloaded));
    let loaders = ModelHostLoaders {
        backends: Some(Box::new(move |descriptor: &ModelPackageDescriptor, _: Option<&str>|
            -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), ModelHostError> {
            let placement = Some(HostedPlacement { unit: ModelComputeUnit::NeuralEngine, fallback_reason: None });
            if descriptor.checkpoint_revision == "other" {
                let signal = other_unloaded.lock().unwrap_or_else(|p| p.into_inner()).clone();
                return Ok((Box::new(Counted { unloads: Arc::clone(&counted_other), signal: Some(signal) }) as Box<dyn ModelRuntimeBackend>, placement));
            }
            if counted_loads.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = entered.lock().unwrap_or_else(|p| p.into_inner()).send(());
                let _ = gate.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
            }
            Ok((Box::new(Counted { unloads: Arc::clone(&counted_held), signal: None }) as Box<dyn ModelRuntimeBackend>, placement))
        })),
        ..Default::default()
    };
    let host = ModelHost::new(loaders);
    let (other, held) = (descriptor("other"), descriptor("held"));
    host.load_backend(&other, None).expect("the stored backend loads");
    let attached = || host.state().loading_backends.get(&held.package_id).map_or(0, Arc::strong_count);
    let (leader, joiners) = std::thread::scope(|scope| {
        let leader = scope.spawn(|| host.load_backend(&held, None));
        on_entered.recv_timeout(Duration::from_secs(10)).expect("the held load entered its loader");
        let joiners: Vec<_> = (1..CALLERS).map(|_| scope.spawn(|| host.load_backend(&held, None))).collect();
        await_until(|| attached() >= CALLERS + 1);
        let unloader = scope.spawn(|| host.unload_all_within(Duration::from_secs(60)));
        on_other_unloaded.recv_timeout(Duration::from_secs(10)).expect("unload_all_within unloaded the stored backend");
        await_until(|| unloader.is_finished() || attached() >= CALLERS + 2);
        assert!(!unloader.is_finished(), "unload_all_within returned while a discarded load was in flight");
        release.send(()).expect("the gate is open");
        assert_eq!(unloader.join().unwrap(), Vec::<String>::new(), "the discarded load ended within the deadline");
        assert_eq!(held_unloads.load(Ordering::SeqCst), 1, "unload_all_within returned only after the discarded load ended");
        let leader = leader.join().unwrap();
        let joiners: Vec<_> = joiners.into_iter().map(|joiner| joiner.join().unwrap()).collect();
        (leader, joiners)
    });
    let discarded = Err(ModelHostError::Unloaded(held.package_id.clone()));
    assert_eq!(leader, discarded, "the leader of the discarded load gets Unloaded");
    assert!(joiners.iter().all(|outcome| *outcome == discarded), "every joiner gets Unloaded: {joiners:?}");
    assert!(host.with_backend(&held.package_id, |_| ()).is_none(), "the discarded load stored nothing");
    assert!(host.with_backend(&other.package_id, |_| ()).is_none(), "the stored backend was unloaded");
    assert_eq!(held_unloads.load(Ordering::SeqCst), 1, "the backend the discarded load produced was unloaded");
    assert_eq!(other_unloads.load(Ordering::SeqCst), 1, "the stored backend was unloaded once");
    assert_eq!(host.load_states(), vec![], "no state is left for an unloaded or discarded package");
    host.load_backend(&held, None).expect("a discarded package loads again");
    assert_eq!(loads.load(Ordering::SeqCst), 2, "the discarded package's loader ran again");
    let state = host.load_states().into_iter().find(|s| s.model == held.package_id).map(|s| s.state);
    assert_eq!(state, Some(ModelLoadState::Running));
}

#[test]
fn unload_backend_unloads_a_stored_backend_and_forgets_it() {
    let unloads = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&unloads);
    let loaders = ModelHostLoaders {
        backends: Some(Box::new(move |descriptor: &ModelPackageDescriptor, _: Option<&str>|
            -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), ModelHostError> {
            let backend: Box<dyn ModelRuntimeBackend> = if descriptor.checkpoint_revision == "stored" {
                Box::new(Counted { unloads: Arc::clone(&counted), signal: None })
            } else {
                Box::new(Quiet)
            };
            Ok((backend, on_engine()))
        })),
        ..Default::default()
    };
    let host = ModelHost::new(loaders);
    let (stored, other) = (descriptor("stored"), descriptor("other"));
    host.load_backend(&stored, None).expect("the package loads");
    host.load_backend(&other, None).expect("the other package loads");
    host.unload_backend(&stored.package_id);
    assert_eq!(unloads.load(Ordering::SeqCst), 1, "the stored backend was unloaded once");
    assert!(host.with_backend(&stored.package_id, |_| ()).is_none(), "the unloaded backend is no longer held");
    assert!(host.with_backend(&other.package_id, |_| ()).is_some(), "the other package's backend is still held");
    let models: Vec<_> = host.load_states().into_iter().map(|s| s.model).collect();
    assert_eq!(models, vec![other.package_id], "the unloaded package's state is forgotten");
}

/// The placement the test backend loaders report: the Neural Engine, no fallback.
fn on_engine() -> Option<HostedPlacement> {
    Some(HostedPlacement { unit: ModelComputeUnit::NeuralEngine, fallback_reason: None })
}

#[test]
fn unload_backend_discards_that_packages_load_in_flight_and_leaves_another_alone() {
    let (held_entered, on_held_entered) = channel::<()>();
    let (kept_entered, on_kept_entered) = channel::<()>();
    let (release_held, held_gate) = channel::<()>();
    let (release_kept, kept_gate) = channel::<()>();
    let held_loads = Arc::new(AtomicUsize::new(0));
    let held_unloads = Arc::new(AtomicUsize::new(0));
    let kept_unloads = Arc::new(AtomicUsize::new(0));
    let (counted_loads, counted_held, counted_kept) = (Arc::clone(&held_loads), Arc::clone(&held_unloads), Arc::clone(&kept_unloads));
    let (held_entered, kept_entered) = (Mutex::new(held_entered), Mutex::new(kept_entered));
    let (held_gate, kept_gate) = (Mutex::new(held_gate), Mutex::new(kept_gate));
    let loaders = ModelHostLoaders {
        backends: Some(Box::new(move |descriptor: &ModelPackageDescriptor, _: Option<&str>|
            -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), ModelHostError> {
            if descriptor.checkpoint_revision == "kept" {
                let _ = kept_entered.lock().unwrap_or_else(|p| p.into_inner()).send(());
                let _ = kept_gate.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
                return Ok((Box::new(Counted { unloads: Arc::clone(&counted_kept), signal: None }) as Box<dyn ModelRuntimeBackend>, on_engine()));
            }
            if counted_loads.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = held_entered.lock().unwrap_or_else(|p| p.into_inner()).send(());
                let _ = held_gate.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
            }
            Ok((Box::new(Counted { unloads: Arc::clone(&counted_held), signal: None }) as Box<dyn ModelRuntimeBackend>, on_engine()))
        })),
        ..Default::default()
    };
    let host = ModelHost::new(loaders);
    let (held, kept) = (descriptor("held"), descriptor("kept"));
    let attached = || host.state().loading_backends.get(&held.package_id).map_or(0, Arc::strong_count);
    let (leader, joiners, kept_outcome) = std::thread::scope(|scope| {
        let leader = scope.spawn(|| host.load_backend(&held, None));
        on_held_entered.recv_timeout(Duration::from_secs(10)).expect("the held load entered its loader");
        let joiners: Vec<_> = (1..CALLERS).map(|_| scope.spawn(|| host.load_backend(&held, None))).collect();
        await_until(|| attached() >= CALLERS + 1);
        let kept_loader = scope.spawn(|| host.load_backend(&kept, None));
        on_kept_entered.recv_timeout(Duration::from_secs(10)).expect("the kept load entered its loader");
        host.unload_backend(&held.package_id);
        release_held.send(()).expect("the held gate is open");
        let leader = leader.join().unwrap();
        let joiners: Vec<_> = joiners.into_iter().map(|joiner| joiner.join().unwrap()).collect();
        assert!(host.with_backend(&held.package_id, |_| ()).is_none(), "the discarded load stored nothing");
        release_kept.send(()).expect("the kept gate is open");
        (leader, joiners, kept_loader.join().unwrap())
    });
    let discarded = Err(ModelHostError::Unloaded(held.package_id.clone()));
    assert_eq!(leader, discarded, "the leader of the discarded load gets Unloaded");
    assert!(joiners.iter().all(|outcome| *outcome == discarded), "every joiner gets Unloaded: {joiners:?}");
    assert_eq!(held_unloads.load(Ordering::SeqCst), 1, "the backend the discarded load produced was unloaded");
    assert_eq!(kept_outcome, Ok(()), "the other package's load was left alone");
    assert!(host.with_backend(&kept.package_id, |_| ()).is_some(), "the other package's backend is stored");
    assert_eq!(kept_unloads.load(Ordering::SeqCst), 0, "the other package's backend was not unloaded");
    let states: Vec<_> = host.load_states().into_iter().map(|s| (s.model, s.state)).collect();
    assert_eq!(states, vec![(kept.package_id.clone(), ModelLoadState::Running)], "no state is left for the discarded package");
    host.load_backend(&held, None).expect("a discarded package loads again");
    assert_eq!(held_loads.load(Ordering::SeqCst), 2, "the discarded package's loader ran again");
    let state = host.load_states().into_iter().find(|s| s.model == held.package_id).map(|s| s.state);
    assert_eq!(state, Some(ModelLoadState::Running));
}

#[test]
fn unload_all_returns_by_its_deadline_and_reports_a_hung_load_abandoned() {
    let (entered, on_entered) = channel::<()>();
    let (release, gate) = channel::<()>();
    let loads = Arc::new(AtomicUsize::new(0));
    let unloads = Arc::new(AtomicUsize::new(0));
    let (counted_loads, counted_unloads) = (Arc::clone(&loads), Arc::clone(&unloads));
    let (entered, gate) = (Mutex::new(entered), Mutex::new(gate));
    let loaders = ModelHostLoaders {
        backends: Some(Box::new(move |_: &ModelPackageDescriptor, _: Option<&str>|
            -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), ModelHostError> {
            if counted_loads.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = entered.lock().unwrap_or_else(|p| p.into_inner()).send(());
                let _ = gate.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
            }
            Ok((Box::new(Counted { unloads: Arc::clone(&counted_unloads), signal: None }) as Box<dyn ModelRuntimeBackend>, on_engine()))
        })),
        ..Default::default()
    };
    let host = ModelHost::new(loaders);
    let hung = descriptor("hung");
    let leader = std::thread::scope(|scope| {
        let leader = scope.spawn(|| host.load_backend(&hung, None));
        on_entered.recv_timeout(Duration::from_secs(10)).expect("the hung load entered its loader");
        let abandoned = host.unload_all_within(Duration::from_millis(50));
        assert_eq!(abandoned, vec![hung.package_id.clone()], "the load still running at the deadline is reported abandoned");
        assert_eq!(unloads.load(Ordering::SeqCst), 0, "the abandoned load was still running");
        assert!(host.with_backend(&hung.package_id, |_| ()).is_none(), "nothing is stored for the abandoned load");
        release.send(()).expect("the gate is open");
        leader.join().unwrap()
    });
    assert_eq!(leader, Err(ModelHostError::Unloaded(hung.package_id.clone())), "the abandoned load's caller gets Unloaded");
    assert_eq!(unloads.load(Ordering::SeqCst), 1, "the abandoned load unloaded what it built");
    assert!(host.with_backend(&hung.package_id, |_| ()).is_none(), "the abandoned load stored nothing when it ended");
    assert_eq!(host.load_states(), vec![], "the abandoned load recorded nothing");
    host.load_backend(&hung, None).expect("an abandoned package loads again");
    assert_eq!(loads.load(Ordering::SeqCst), 2, "the abandoned package's loader ran again");
}
