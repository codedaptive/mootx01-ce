// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{OnnxRuntimeError, RungError};

use super::ladder_walk;
use ModelComputeUnit::{Cpu, Gpu, NeuralEngine};

const MODEL: &str = "corpuskit-ladder-walk-test-model";

type Outcome = Result<Result<&'static str, RungFailure<String>>, EncoderError>;

fn walk(requested: PlacementUnit, rule: EngineRefusalRule, note: fn(), outcomes: Vec<Outcome>)
    -> (Vec<ModelComputeUnit>, Result<ComputePlacement, EncoderError>) {
    let mut outcomes = outcomes.into_iter();
    let mut attempted = Vec::new();
    let result = ladder_walk(MODEL, requested, rule, || false, note, |_| ModelCompiledEntry::None,
        |unit| {
            attempted.push(unit);
            outcomes.next().expect("an outcome per attempt").map(|opened| opened.map(|name| ((), name)))
        });
    (attempted, result.map(|((), placement)| placement))
}

fn no_note() {}

fn cache_dir_cause() -> String {
    RungError::Providers(OnnxRuntimeError::CacheDirNotCreated { path: "/c".into(), message: "denied".into() }).to_string()
}

const CACHE_DIR_FALLBACK: &str = "neural-engine: model cache directory could not be created at /c: denied; \
    gpu: model cache directory could not be created at /c: denied";

#[test]
fn the_npu_rung_comes_before_the_gpu_rung() {
    let (attempted, placed) = walk(PlacementUnit::NeuralEngine, EngineRefusalRule::FallBack, no_note, vec![
        Ok(Err(RungFailure::Absent("no neural-engine provider in this library".into()))),
        Ok(Ok("cuda")),
    ]);
    assert_eq!(attempted, [NeuralEngine, Gpu]);
    assert_eq!(placed, Ok(ComputePlacement::fallback(PlacementUnit::Gpu, "cuda",
        "neural-engine: no neural-engine provider in this library")));
}

#[test]
fn the_walk_places_the_first_rung_that_opens() {
    use PlacementUnit as Requested;
    let rows: Vec<(PlacementUnit, Vec<Outcome>, Vec<ModelComputeUnit>, Result<ComputePlacement, EncoderError>)> = vec![
        (Requested::NeuralEngine, vec![Ok(Ok("coreml"))], vec![NeuralEngine],
            Ok(ComputePlacement::on(PlacementUnit::NeuralEngine, "coreml"))),
        (Requested::NeuralEngine, vec![Ok(Err(RungFailure::Failed("engine broke".into()))),
            Ok(Err(RungFailure::Failed("gpu broke".into()))), Ok(Ok("cpu"))], vec![NeuralEngine, Gpu, Cpu],
            Ok(ComputePlacement::fallback(PlacementUnit::Cpu, "cpu", "neural-engine: engine broke; gpu: gpu broke"))),
        (Requested::Gpu, vec![Ok(Err(RungFailure::Failed("gpu broke".into()))), Ok(Ok("cpu"))], vec![Gpu, Cpu],
            Ok(ComputePlacement::fallback(PlacementUnit::Cpu, "cpu", "gpu: gpu broke"))),
        (Requested::Cpu, vec![Ok(Ok("cpu"))], vec![Cpu], Ok(ComputePlacement::on(PlacementUnit::Cpu, "cpu"))),
        (Requested::NeuralEngine, vec![Err(EncoderError::ModelDead("x".into()))], vec![NeuralEngine],
            Err(EncoderError::ModelDead("x".into()))),
        (Requested::NeuralEngine, vec![Err(EncoderError::LoadFailed("x".into()))], vec![NeuralEngine],
            Err(EncoderError::LoadFailed("x".into()))),
        (Requested::NeuralEngine, vec![Ok(Err(RungFailure::Absent("no engine".into()))),
            Ok(Err(RungFailure::Absent("no gpu".into()))), Ok(Err(RungFailure::Absent("no cpu".into())))],
            vec![NeuralEngine, Gpu, Cpu],
            Err(EncoderError::ModelUnavailable("corpuskit-ladder-walk-test-model: neural-engine: no engine; gpu: no gpu; cpu: no cpu".into()))),
        (Requested::NeuralEngine, vec![Ok(Err(RungFailure::Absent(cache_dir_cause()))),
            Ok(Err(RungFailure::Absent(cache_dir_cause()))), Ok(Ok("cpu"))], vec![NeuralEngine, Gpu, Cpu],
            Ok(ComputePlacement::fallback(PlacementUnit::Cpu, "cpu", CACHE_DIR_FALLBACK))),
    ];
    for (requested, outcomes, attempts, expected) in rows {
        let (attempted, placed) = walk(requested, EngineRefusalRule::FallBack, no_note, outcomes);
        assert_eq!((&attempted, &placed), (&attempts, &expected));
    }
}

static NOTES: AtomicUsize = AtomicUsize::new(0);

fn note() {
    NOTES.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn under_wait_an_engine_refusal_ends_the_walk() {
    let (attempted, placed) = walk(PlacementUnit::NeuralEngine, EngineRefusalRule::Wait, note, vec![Ok(Err(RungFailure::Refused("busy".into())))]);
    assert_eq!(attempted, [NeuralEngine]);
    assert_eq!(placed, Err(EncoderError::EngineRefused("busy".into())));
    assert_eq!(NOTES.load(Ordering::SeqCst), 1);
}

#[test]
fn no_neural_engine_compile_in_the_request_when_its_entry_is_missing() {
    let rows: Vec<(&str, bool, Vec<Outcome>, Vec<ModelComputeUnit>, Result<ComputePlacement, EncoderError>)> = vec![
        ("gpu opens", true, vec![Ok(Ok("coreml"))], vec![Gpu],
            Ok(ComputePlacement::fallback(PlacementUnit::Gpu, "coreml",
                "neural-engine: compiled entry missing; compiling ahead"))),
        ("no rung opens", true, vec![Ok(Err(RungFailure::Absent("no gpu".into()))),
            Ok(Err(RungFailure::Absent("no cpu".into())))], vec![Gpu, Cpu],
            Err(EncoderError::ModelUnavailable("corpuskit-ladder-walk-test-model: neural-engine: compiled entry missing; compiling ahead; gpu: no gpu; cpu: no cpu".into()))),
        ("a rung failed", true, vec![Ok(Err(RungFailure::Failed("gpu broke".into()))),
            Ok(Err(RungFailure::Absent("no cpu".into())))], vec![Gpu, Cpu],
            Err(EncoderError::LoadFailed("gpu broke".into()))),
        ("gpu opens", false, vec![Ok(Ok("coreml"))], vec![Gpu],
            Ok(ComputePlacement::fallback(PlacementUnit::Gpu, "coreml",
                "neural-engine: compiled entry missing; not compiled at use"))),
        ("no rung opens", false, vec![Ok(Err(RungFailure::Absent("no gpu".into()))),
            Ok(Err(RungFailure::Absent("no cpu".into())))], vec![Gpu, Cpu],
            Err(EncoderError::ModelUnavailable("corpuskit-ladder-walk-test-model: neural-engine: compiled entry missing; not compiled at use; gpu: no gpu; cpu: no cpu".into()))),
        ("a rung failed", false, vec![Ok(Err(RungFailure::Failed("gpu broke".into()))),
            Ok(Err(RungFailure::Absent("no cpu".into())))], vec![Gpu, Cpu],
            Err(EncoderError::LoadFailed("gpu broke".into()))),
    ];
    for (name, captured, outcomes, attempts, expected) in rows {
        let mut outcomes = outcomes.into_iter();
        let mut attempted = Vec::new();
        let mut walk = || ladder_walk(MODEL, PlacementUnit::NeuralEngine, EngineRefusalRule::FallBack, || false, no_note,
            |unit| if unit == NeuralEngine { ModelCompiledEntry::Missing } else { ModelCompiledEntry::None },
            |unit| {
                attempted.push(unit);
                outcomes.next().expect("an outcome per attempt").map(|opened| opened.map(|provider| ((), provider)))
            });
        let placed = if captured {
            let (placed, missing) = model_runtime_kit::compile_ahead::capturing_missing(walk);
            assert_eq!(missing, [NeuralEngine], "{name} (captured)");
            placed
        } else {
            walk()
        };
        assert_eq!(attempted, attempts, "{name} (captured: {captured})");
        assert_eq!(placed.map(|((), placement)| placement), expected, "{name} (captured: {captured})");
    }
}

#[test]
fn a_capture_walk_attempts_unreadable_entries_and_reports_their_cause() {
    let outcomes: Vec<Outcome> = vec![Ok(Err(RungFailure::Absent(cache_dir_cause()))),
        Ok(Err(RungFailure::Absent(cache_dir_cause()))), Ok(Ok("cpu"))];
    let mut outcomes = outcomes.into_iter();
    let mut attempted = Vec::new();
    let (placed, missing) = model_runtime_kit::compile_ahead::capturing_missing(|| {
        ladder_walk(MODEL, PlacementUnit::NeuralEngine, EngineRefusalRule::FallBack, || false, no_note,
            |unit| if unit == Cpu { ModelCompiledEntry::None } else { ModelCompiledEntry::Unreadable },
            |unit| {
                attempted.push(unit);
                outcomes.next().expect("an outcome per attempt").map(|opened| opened.map(|provider| ((), provider)))
            })
    });
    assert_eq!(attempted, [NeuralEngine, Gpu, Cpu]);
    assert_eq!(missing, Vec::<ModelComputeUnit>::new());
    assert_eq!(placed.map(|((), placement)| placement),
        Ok(ComputePlacement::fallback(PlacementUnit::Cpu, "cpu", CACHE_DIR_FALLBACK)));
}
