// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};

use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::ModelComputeUnit::{self, Cpu, Gpu, NeuralEngine};
use model_runtime_kit::compile_ahead::capturing_missing;
use model_runtime_kit::{runtime_failure_for_walk, ModelCompiledEntry, ModelPlacements, RungFailure, RuntimeFailure, WalkFailure};

use super::load_on_lattice_ladder;
use crate::lattice_rung_error::LatticeRungError;
use crate::test_support::error;

static REFUSALS_NOTED: AtomicUsize = AtomicUsize::new(0);

fn never_refused() -> bool {
    false
}

fn ignore_refusal() {}

fn count_refusal() {
    REFUSALS_NOTED.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn load_on_lattice_ladder_walks_from_the_neural_engine_to_the_cpu() {
    type Outcome = fn(ModelComputeUnit) -> Result<(), RungFailure<LatticeRungError>>;
    type Expected = Result<(ModelComputeUnit, bool), (WalkFailure<LatticeRungError>, RuntimeFailure)>;
    type Row = (&'static str, Outcome, &'static [ModelComputeUnit], Expected);
    let rows: [Row; 4] = [
        (
            "npu and gpu fail, cpu loads",
            |unit| if unit == Cpu { Ok(()) } else { Err(RungFailure::Failed(error(RuntimeFailure::AssetMismatch, "commit failed"))) },
            &[NeuralEngine, Gpu, Cpu],
            Ok((Cpu, true)),
        ),
        ("npu loads", |_| Ok(()), &[NeuralEngine], Ok((NeuralEngine, false))),
        (
            "every rung fails",
            |unit| {
                Err(if unit == Cpu {
                    RungFailure::Failed(error(RuntimeFailure::AssetMismatch, "cpu commit failed"))
                } else {
                    RungFailure::Absent(error(RuntimeFailure::UnavailableBackend, "no provider"))
                })
            },
            &[NeuralEngine, Gpu, Cpu],
            Err((WalkFailure::Failed(error(RuntimeFailure::AssetMismatch, "cpu commit failed")), RuntimeFailure::AssetMismatch)),
        ),
        (
            "onnx runtime is not loaded",
            |_| {
                Err(RungFailure::Absent(error(
                    RuntimeFailure::UnavailableBackend,
                    "ONNX Runtime is not loaded: call initialize first",
                )))
            },
            &[NeuralEngine, Gpu, Cpu],
            Err((
                WalkFailure::NoRung(
                    "neural-engine: ONNX Runtime is not loaded: call initialize first; gpu: ONNX Runtime is not loaded: call initialize first; cpu: ONNX Runtime is not loaded: call initialize first".into(),
                ),
                RuntimeFailure::UnavailableBackend,
            )),
        ),
    ];
    for (case, outcome, expected_tried, expected) in rows {
        let record = ModelPlacements::default();
        let mut tried = Vec::new();
        let loaded = load_on_lattice_ladder(&record, EngineRefusalRule::FallBack, never_refused, ignore_refusal, |_| ModelCompiledEntry::None, |unit| {
            tried.push(unit);
            outcome(unit)
        });
        assert_eq!(tried, expected_tried, "{case}: units tried");
        match (loaded, expected) {
            (Ok(((), placement)), Ok((unit, fell_back))) => {
                assert_eq!(placement.model, "gliclass classifier", "{case}");
                assert_eq!(placement.requested_unit, NeuralEngine, "{case}");
                assert_eq!(placement.unit, unit, "{case}");
                assert_eq!(placement.fallback_reason.is_some(), fell_back, "{case}");
                assert_eq!(record.all(), vec![placement], "{case}: recorded placement");
            }
            (Err(failure), Err((expected, expected_runtime))) => {
                assert_eq!(failure, expected, "{case}");
                assert_eq!(runtime_failure_for_walk(failure.clone(), |error| error.failure), expected_runtime, "{case}: runtime failure");
                assert_eq!(record.all(), vec![], "{case}: nothing recorded");
            }
            (loaded, expected) => panic!("{case}: loaded {loaded:?}, expected {expected:?}"),
        }
    }
}

#[test]
fn load_on_lattice_ladder_stops_at_an_engine_refusal_under_wait() {
    let record = ModelPlacements::default();
    let mut tried = Vec::new();
    let loaded = load_on_lattice_ladder(&record, EngineRefusalRule::Wait, never_refused, count_refusal, |_| ModelCompiledEntry::None, |unit| {
        tried.push(unit);
        Err::<(), _>(RungFailure::Refused(error(RuntimeFailure::ResourceDenied, "Failed to create MLModel")))
    });
    assert_eq!(tried, vec![NeuralEngine], "units tried");
    let failure = loaded.map(|_| ()).unwrap_err();
    assert_eq!(failure, WalkFailure::Refused("Failed to create MLModel".into()));
    assert_eq!(runtime_failure_for_walk(failure, |error| error.failure), RuntimeFailure::ResourceDenied);
    assert_eq!(record.all(), vec![], "nothing recorded");
    assert_eq!(REFUSALS_NOTED.load(Ordering::SeqCst), 1, "refusals noted");
}

#[test]
fn load_on_lattice_ladder_skips_a_rung_whose_compiled_entry_is_missing_while_capturing() {
    let record = ModelPlacements::default();
    let mut tried = Vec::new();
    let (loaded, captured) = capturing_missing(|| {
        load_on_lattice_ladder(
            &record,
            EngineRefusalRule::FallBack,
            never_refused,
            ignore_refusal,
            |unit| if unit == NeuralEngine { ModelCompiledEntry::Missing } else { ModelCompiledEntry::None },
            |unit| {
                tried.push(unit);
                Ok::<(), RungFailure<LatticeRungError>>(())
            },
        )
    });
    assert_eq!(tried, vec![Gpu], "units tried");
    let ((), placement) = loaded.unwrap();
    assert_eq!(placement.unit, Gpu);
    assert_eq!(placement.fallback_reason.as_deref(), Some("neural-engine: compiled entry missing; compiling ahead"));
    assert_eq!(captured, vec![NeuralEngine], "captured missing");
}
