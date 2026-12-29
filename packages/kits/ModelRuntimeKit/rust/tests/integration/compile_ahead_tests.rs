// codechi:test zit
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc, Mutex};
use model_runtime_kit::compile_ahead::{self, CompileAheadQueue, CompileOutcome, ModelUnitCompile};
use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::{
    host_error_for_walk, mootai_wire, runtime_failure_for_walk, walk_under_rule, ClassificationRequest, HostedPlacement, ModelCompiledEntry, ModelComputeUnit,
    ModelHostError, ModelHostLoaders, ModelLoadState, ModelPlacements, ModelRuntimeBackend,
    RuntimeClassification, RuntimeFailure, RuntimeGeneration, RuntimeMemorySample, RungFailure, StructuredGenerationRequest,
    HostedPairScorer, HostedPlacement as Placement, HostedSpanEncoder, HostedTextKind,
};
use crate::descriptor_setup::descriptor;
use ModelCompiledEntry::{InPlace, Missing};
use ModelComputeUnit::{Cpu, Gpu, NeuralEngine};

const ENGINE_ONLY: [ModelCompiledEntry; 3] = [Missing, ModelCompiledEntry::None, ModelCompiledEntry::None];
const ALL_MISSING: [ModelCompiledEntry; 3] = [Missing, Missing, Missing];
const ENGINE_IN_PLACE: [ModelCompiledEntry; 3] = [InPlace, ModelCompiledEntry::None, ModelCompiledEntry::None];

#[derive(Default)]
struct Stand {
    events: Vec<String>,
    failures: usize,
    cleared: bool,
}

struct Script {
    preferred: ModelComputeUnit,
    entries: [ModelCompiledEntry; 3],
    failures: usize,
    failure: RuntimeFailure,
    clears: bool,
}

struct Logged(Arc<Mutex<Stand>>);

impl ModelRuntimeBackend for Logged {
    fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        Err(RuntimeFailure::InferenceFailed)
    }
    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::InferenceFailed)
    }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) {
        self.0.lock().unwrap().events.push("unload".into());
    }
}

fn entry(script: &Script, stand: &Mutex<Stand>, unit: ModelComputeUnit) -> ModelCompiledEntry {
    if stand.lock().unwrap().cleared { Missing } else { script.entries[unit as usize] }
}

fn attempt(script: &Script, stand: &Arc<Mutex<Stand>>, unit: ModelComputeUnit)
    -> Result<Box<dyn ModelRuntimeBackend>, RungFailure<RuntimeFailure>> {
    let mut state = stand.lock().unwrap();
    state.events.push(format!("load {}", unit.as_str()));
    if state.failures == 0 { return Ok(Box::new(Logged(Arc::clone(stand)))); }
    state.failures -= 1;
    state.cleared = script.clears;
    Err(RungFailure::Failed(script.failure.clone()))
}

fn loaders(script: Script, queue: Arc<CompileAheadQueue>) -> (ModelHostLoaders, Arc<Mutex<Stand>>) {
    let stand = Arc::new(Mutex::new(Stand { failures: script.failures, ..Stand::default() }));
    let inner = Arc::clone(&stand);
    let backend = mootai_wire::backend_loader_on(move |_, _| {
        eprintln!("XPC_ERROR_CONNECTION_INTERRUPTED; FAILED removing Code=4; Error executing query: 51");
        walk_under_rule("ladder-model", None, script.preferred, &[], &ModelPlacements::default(),
            EngineRefusalRule::FallBack, || false, || {}, |unit| entry(&script, &inner, unit), |unit| attempt(&script, &inner, unit))
            .map_err(|failure| runtime_failure_for_walk(failure, |error| error)).map(|(backend, _)| backend)
    }, queue);
    (ModelHostLoaders { backends: Some(backend), ..Default::default() }, stand)
}

fn script(preferred: ModelComputeUnit, entries: [ModelCompiledEntry; 3], failures: usize, clears: bool) -> Script {
    Script { preferred, entries, failures, failure: RuntimeFailure::InferenceFailed, clears }
}

#[test]
fn walk_under_rule_reads_compiled_entries() {
    let rows: [(&str, bool, [ModelCompiledEntry; 3], Option<(ModelComputeUnit, Option<&str>)>, &[ModelComputeUnit], &[ModelComputeUnit]); 5] = [
        ("entry in place: tried", true, ENGINE_IN_PLACE, Some((NeuralEngine, None)), &[NeuralEngine], &[]),
        ("entry missing outside a scope: skipped", false, ENGINE_ONLY, Some((Gpu, Some("neural-engine: compiled entry missing; not compiled at use"))), &[Gpu], &[]),
        ("entry missing in a scope: skipped and noted", true, ENGINE_ONLY,
         Some((Gpu, Some("neural-engine: compiled entry missing; compiling ahead"))), &[Gpu], &[NeuralEngine]),
        ("no entry kept: tried", true, [ModelCompiledEntry::None; 3], Some((NeuralEngine, None)), &[NeuralEngine], &[]),
        ("every entry missing: none attempted", true, ALL_MISSING, None, &[], &[NeuralEngine, Gpu, Cpu]),
    ];
    for (name, scoped, entries, landed, tried, noted) in rows {
        let placements = ModelPlacements::default();
        let tried_units = Mutex::new(Vec::new());
        let load = || walk_under_rule("m", None, NeuralEngine, &[], &placements,
            EngineRefusalRule::FallBack, || false, || {}, |unit| entries[unit as usize],
            |unit| { tried_units.lock().unwrap().push(unit); Ok::<_, RungFailure<RuntimeFailure>>(()) })
            .map_err(|failure| runtime_failure_for_walk(failure, |error| error));
        let (loaded, missing) = if scoped { compile_ahead::capturing_missing(load) } else { (load(), vec![]) };
        let landed_on = loaded.as_ref().ok().map(|(_, placement)| (placement.unit, placement.fallback_reason.as_deref()));
        assert_eq!(landed_on, landed, "{name}: placement");
        assert_eq!(tried_units.into_inner().unwrap(), tried, "{name}: rungs tried");
        assert_eq!(missing, noted, "{name}: units noted");
        assert_eq!(placements.all().len(), tried.len(), "{name}: placements recorded");
    }
}

#[test]
fn compile_reports_each_unit() {
    let rows: Vec<(&str, Script, &[ModelComputeUnit], Vec<CompileOutcome>, &[&str])> = vec![
        ("missing: compiled, announced before its load", script(NeuralEngine, ENGINE_ONLY, 0, false), &[NeuralEngine],
         vec![CompileOutcome::Compiled], &["announce ladder-model neural-engine", "load neural-engine", "unload"]),
        ("in place and loads: already compiled, one load", script(NeuralEngine, ENGINE_IN_PLACE, 0, false),
         &[NeuralEngine], vec![CompileOutcome::AlreadyCompiled], &["load neural-engine", "unload"]),
        ("no entry kept: nothing to compile", script(NeuralEngine, ENGINE_IN_PLACE, 0, false), &[Cpu],
         vec![CompileOutcome::NothingToCompile], &[]),
        ("unit above the ladder: nothing to compile", script(Gpu, ALL_MISSING, 0, false), &[NeuralEngine],
         vec![CompileOutcome::NothingToCompile], &[]),
        ("in place, load fails, entry cleared: compiled on a second load", script(NeuralEngine, ENGINE_IN_PLACE, 1, true),
         &[NeuralEngine], vec![CompileOutcome::Compiled],
         &["load neural-engine", "announce ladder-model neural-engine", "load neural-engine", "unload"]),
        ("in place, load fails, entry still in place: failed", script(NeuralEngine, ENGINE_IN_PLACE, 1, false),
         &[NeuralEngine], vec![CompileOutcome::Failed("inferenceFailed".into())], &["load neural-engine"]),
        ("a refusal fails the unit", Script { failure: RuntimeFailure::ResourceDenied, ..script(NeuralEngine, ENGINE_ONLY, 1, false) },
         &[NeuralEngine], vec![CompileOutcome::Failed("resourceDenied".into())], &["announce ladder-model neural-engine", "load neural-engine"]),
    ];
    let descriptor = descriptor();
    for (name, script, units, outcomes, events) in rows {
        let (loaders, stand) = loaders(script, Arc::new(CompileAheadQueue::new()));
        let log = Arc::clone(&stand);
        let compiled = compile_ahead::compile(&descriptor, &loaders, units, None,
            move |model, unit| log.lock().unwrap().events.push(format!("announce {model} {}", unit.as_str())));
        let expected: Vec<_> = units.iter().zip(outcomes).map(|(&unit, outcome)|
            ModelUnitCompile { model: descriptor.package_id.clone(), unit, outcome }).collect();
        assert_eq!(compiled, expected, "{name}: outcomes");
        assert_eq!(stand.lock().unwrap().events, events, "{name}: announces, loads and unloads");
    }
    assert_eq!(compile_ahead::compile(&descriptor, &ModelHostLoaders::default(), &[NeuralEngine, Cpu], None, |_, _| {}),
        [NeuralEngine, Cpu].map(|unit| ModelUnitCompile { model: descriptor.package_id.clone(), unit,
            outcome: CompileOutcome::Failed("not hosted".into()) }), "no loader: not hosted");
}

#[test]
fn compile_ahead_queue_runs_each_job_once_in_order() {
    let queue = CompileAheadQueue::new();
    queue.wait_idle();
    let ran = Arc::new(Mutex::new(Vec::new()));
    let (release, hold) = mpsc::channel::<()>();
    let job = |key: &'static str, hold: Option<mpsc::Receiver<()>>| {
        let ran = Arc::clone(&ran);
        Box::new(move || { if let Some(hold) = hold { hold.recv().unwrap(); } ran.lock().unwrap().push(key); Vec::new() })
    };
    queue.enqueue("m", NeuralEngine, job("m@neural-engine", Some(hold)));
    queue.enqueue("m", NeuralEngine, job("duplicate", None));
    queue.enqueue("m", Gpu, job("m@gpu", None));
    queue.enqueue("n", NeuralEngine, job("n@neural-engine", None));
    queue.enqueue("m", Gpu, job("duplicate", None));
    assert_eq!(queue.queued(), ["m@neural-engine", "m@gpu", "n@neural-engine"]);
    release.send(()).unwrap();
    queue.wait_idle();
    assert_eq!(queue.queued(), Vec::<String>::new());
    queue.enqueue("m", NeuralEngine, job("m@neural-engine again", None));
    queue.wait_idle();
    assert_eq!(*ran.lock().unwrap(), ["m@neural-engine", "m@gpu", "n@neural-engine", "m@neural-engine again"]);
}

#[test]
fn compile_ahead_queue_survives_a_panicking_job() {
    let queue = CompileAheadQueue::new();
    let ran = Arc::new(Mutex::new(Vec::new()));
    let job = |key: &'static str| {
        let ran = Arc::clone(&ran);
        Box::new(move || { ran.lock().unwrap().push(key); Vec::new() })
    };
    let (release, hold) = mpsc::channel::<()>();
    queue.enqueue("m", NeuralEngine, Box::new(move || { hold.recv().unwrap(); panic!("held job panics") }));
    queue.enqueue("m", Gpu, job("m@gpu"));
    assert_eq!(queue.queued(), ["m@neural-engine", "m@gpu"]);
    release.send(()).unwrap();
    queue.wait_idle();
    assert_eq!(queue.queued(), Vec::<String>::new(), "a job waiting behind a panic: queue drained");
    assert_eq!(*ran.lock().unwrap(), ["m@gpu"], "a job waiting behind a panic: it ran");
    queue.enqueue("n", NeuralEngine, Box::new(|| panic!("lone job panics")));
    queue.wait_idle();
    assert_eq!(queue.queued(), Vec::<String>::new(), "a lone panic: queue idle");
    queue.enqueue("n", NeuralEngine, job("n@neural-engine"));
    queue.wait_idle();
    assert_eq!(*ran.lock().unwrap(), ["m@gpu", "n@neural-engine"], "a lone panic: the same key runs again");
}

#[test]
fn backend_loader_on_enqueues_skipped_units() {
    let descriptor = descriptor();
    let key = |unit: ModelComputeUnit| format!("{}@{}", descriptor.package_id, unit.as_str());
    let rows: [(&str, [ModelCompiledEntry; 3], Result<HostedPlacement, ModelHostError>, Vec<String>); 3] = [
        ("engine entry missing: lands lower, engine queued", ENGINE_ONLY, Ok(HostedPlacement { unit: Gpu,
            fallback_reason: Some("neural-engine: compiled entry missing; compiling ahead".into()) }),
         vec!["hold@cpu".into(), key(NeuralEngine)]),
        ("entry in place: nothing queued", ENGINE_IN_PLACE, Ok(HostedPlacement { unit: NeuralEngine, fallback_reason: None }),
         vec!["hold@cpu".into()]),
        ("every entry missing: waiting, all queued", ALL_MISSING,
         Err(ModelHostError::Unavailable { model: descriptor.package_id.clone(), state: ModelLoadState::Waiting,
             reason: Some("compiled entry missing; compiling ahead".into()) }),
         vec!["hold@cpu".into(), key(NeuralEngine), key(Gpu), key(Cpu)]),
    ];
    for (name, entries, landed, queued) in rows {
        let queue = Arc::new(CompileAheadQueue::new());
        let (release, hold) = mpsc::channel::<()>();
        queue.enqueue("hold", Cpu, Box::new(move || { hold.recv().unwrap(); Vec::new() }));
        let (loaders, _) = loaders(script(NeuralEngine, entries, 0, false), Arc::clone(&queue));
        let loaded = loaders.backends.as_ref().unwrap()(&descriptor, None).map(|(_, placement)| placement.unwrap());
        assert_eq!(loaded.map_err(|error| error.to_string()), landed.map_err(|error| error.to_string()), "{name}: load");
        assert_eq!(queue.queued(), queued, "{name}: queued");
        release.send(()).unwrap();
        queue.wait_idle();
    }
}

#[test]
fn compile_bars_the_gpu_after_an_engine_refusal() {
    let rows: [(&str, ModelHostError, ModelComputeUnit, Vec<CompileOutcome>, &[&str]); 3] = [
        ("engine refused: gpu on the ladder barred and never loaded, cpu compiled",
         ModelHostError::EngineRefused { model: "m".into(), reason: "no ANE".into() }, NeuralEngine,
         vec![CompileOutcome::Failed("m: the Neural Engine refused it: no ANE".into()), CompileOutcome::BarredByEngineRefusal,
              CompileOutcome::Compiled], &["load neural-engine", "load cpu", "unload"]),
        ("engine failed without a refusal: gpu compiled", ModelHostError::Failed("boom".into()), NeuralEngine,
         vec![CompileOutcome::Failed("boom".into()), CompileOutcome::Compiled, CompileOutcome::Compiled],
         &["load neural-engine", "load gpu", "unload", "load cpu", "unload"]),
        ("engine refused: gpu off the ladder has nothing to compile",
         ModelHostError::EngineRefused { model: "m".into(), reason: "no ANE".into() }, Cpu,
         vec![CompileOutcome::Failed("m: the Neural Engine refused it: no ANE".into()), CompileOutcome::NothingToCompile,
              CompileOutcome::Compiled], &["load neural-engine", "load cpu", "unload"]),
    ];
    let descriptor = descriptor();
    for (name, failure, start, outcomes, events) in rows {
        let stand = Arc::new(Mutex::new(Stand::default()));
        let inner = Arc::clone(&stand);
        let loaders = ModelHostLoaders { backends: Some(Box::new(move |descriptor, _| {
            let unit = compile_ahead::pinned_unit().unwrap();
            if unit == NeuralEngine {
                inner.lock().unwrap().events.push("load neural-engine".into());
                return Err(failure.clone());
            }
            let model = &descriptor.package_id;
            walk_under_rule(model, None, start, &[], &ModelPlacements::default(),
                EngineRefusalRule::FallBack, || false, || {}, |_| Missing, |unit| {
                    inner.lock().unwrap().events.push(format!("load {}", unit.as_str()));
                    Ok::<Box<dyn ModelRuntimeBackend>, RungFailure<ModelHostError>>(Box::new(Logged(Arc::clone(&inner))))
                })
                .map(|(backend, _)| (backend, None))
                .map_err(|failure| host_error_for_walk(failure, |reason| ModelHostError::EngineRefused { model: model.into(), reason }))
        })), ..Default::default() };
        let units = [NeuralEngine, Gpu, Cpu];
        let expected: Vec<_> = units.iter().zip(outcomes).map(|(&unit, outcome)|
            ModelUnitCompile { model: descriptor.package_id.clone(), unit, outcome }).collect();
        assert_eq!(compile_ahead::compile(&descriptor, &loaders, &units, None, |_, _| {}), expected, "{name}: outcomes");
        assert_eq!(stand.lock().unwrap().events, events, "{name}: loads");
    }
}

struct Hosted;

impl HostedSpanEncoder for Hosted {
    fn encode(&self, _: &[String], _: HostedTextKind) -> Result<Vec<Vec<f32>>, ModelHostError> { Ok(vec![]) }
    fn hosted_placement(&self) -> Option<Placement> { None }
}

impl HostedPairScorer for Hosted {
    fn score(&self, _: &str, _: &[String]) -> Result<Vec<f32>, ModelHostError> { Ok(vec![]) }
    fn hosted_placement(&self) -> Option<Placement> { None }
}

fn on_ladder(model: &str, entry: ModelCompiledEntry) -> Result<Arc<Hosted>, ModelHostError> {
    walk_under_rule(model, None, NeuralEngine, &[Gpu, Cpu], &ModelPlacements::default(),
        EngineRefusalRule::FallBack, || false, || {}, |_| entry,
        |_| Ok::<_, RungFailure<ModelHostError>>(Arc::new(Hosted)))
        .map(|(hosted, _)| hosted)
        .map_err(|failure| host_error_for_walk(failure, |reason| ModelHostError::EngineRefused { model: model.into(), reason }))
}

#[test]
fn compile_model_compiles_by_model_id() {
    let rows: [(&str, bool, bool, ModelCompiledEntry, CompileOutcome); 6] = [
        ("span encoder missing: compiled", true, false, Missing, CompileOutcome::Compiled),
        ("span encoder in place: already compiled", true, false, InPlace, CompileOutcome::AlreadyCompiled),
        ("pair scorer missing: compiled", false, true, Missing, CompileOutcome::Compiled),
        ("pair scorer in place: already compiled", false, true, InPlace, CompileOutcome::AlreadyCompiled),
        ("id in neither: not hosted", false, false, Missing, CompileOutcome::Failed("not hosted".into())),
        ("id in both: not hosted", true, true, Missing, CompileOutcome::Failed("not hosted".into())),
    ];
    for (name, span, pair, entry, outcome) in rows {
        let mut loaders = ModelHostLoaders::default();
        if span {
            loaders.span_encoders.insert("enc".into(), Box::new(move |model, _| on_ladder(model, entry)
                .map(|hosted| hosted as Arc<dyn HostedSpanEncoder>)));
        }
        if pair {
            loaders.pair_scorers.insert("enc".into(), Box::new(move |model, _| on_ladder(model, entry)
                .map(|hosted| hosted as Arc<dyn HostedPairScorer>)));
        }
        assert_eq!(compile_ahead::compile_model("enc", &loaders, &[NeuralEngine], |_, _| {}),
            [ModelUnitCompile { model: "enc".into(), unit: NeuralEngine, outcome }], "{name}");
    }
}
