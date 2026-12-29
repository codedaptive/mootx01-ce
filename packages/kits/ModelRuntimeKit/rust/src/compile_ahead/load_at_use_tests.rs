// codechi:test zit
use std::sync::{Arc, Mutex};
use crate::process_policy::{EngineRefusalRule, GPU_FIRST_TEST_LOCK};
use crate::{walk_under_rule, ModelCompiledEntry, ModelComputeUnit, ModelPlacements, RungFailure};
use ModelCompiledEntry::{InPlace, Missing};
use ModelComputeUnit::{Gpu, NeuralEngine};
use super::{load_at_use, CompileAheadQueue, CompileOutcome, ModelUnitCompile};

type Queued = Vec<(String, ModelComputeUnit)>;

#[test]
fn load_at_use_queues_each_missing_unit_under_the_model() {
    let _guard = GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let rows: [(&str, [ModelCompiledEntry; 3], ModelComputeUnit, &[ModelComputeUnit], &[(&str, ModelComputeUnit)]); 2] = [
        ("engine entry missing: lands on the GPU, one job for the engine under the model, compiling the engine",
            [Missing, ModelCompiledEntry::None, ModelCompiledEntry::None], Gpu, &[NeuralEngine], &[("load-at-use-model", NeuralEngine)]),
        ("every entry in place: lands on the engine, nothing queued", [InPlace, InPlace, InPlace], NeuralEngine, &[], &[]),
    ];
    for (name, entries, landed, compiled, queued) in rows {
        let queue = CompileAheadQueue::new();
        let heard: Arc<Mutex<Queued>> = Arc::default();
        let hook = Arc::clone(&heard);
        queue.on_compiled(move |model, unit, _| hook.lock().unwrap().push((model.into(), unit)));
        let ran: Arc<Mutex<Queued>> = Arc::default();
        let log = Arc::clone(&ran);
        let (walked, captured) = load_at_use("load-at-use-model", &queue, || {
            walk_under_rule("walked-name", None, NeuralEngine, &[], &ModelPlacements::default(), EngineRefusalRule::FallBack,
                || false, || {}, |unit| entries[unit as usize], |_| Ok::<_, RungFailure<String>>(()))
        }, move |model, unit| {
            log.lock().unwrap().push((model.to_string(), unit));
            Vec::new()
        });
        queue.wait_idle();
        assert_eq!(walked.map(|(_, placement)| placement.unit), Ok(landed), "{name}: landed");
        assert_eq!(captured.missing, compiled, "{name}: captured missing");
        let expected: Queued = queued.iter().map(|&(model, unit)| (model.to_string(), unit)).collect();
        assert_eq!(*heard.lock().unwrap(), expected, "{name}: jobs queued and run");
        assert_eq!(*ran.lock().unwrap(), expected, "{name}: model and unit the caller's compile ran");
    }
}

#[test]
fn load_at_use_queues_a_failed_or_refused_unit_once_and_a_compiled_unit_on_every_miss() {
    let _guard = GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let rows = [
        (CompileOutcome::Failed("compile failed".into()), 1),
        (CompileOutcome::BarredByEngineRefusal, 1),
        (CompileOutcome::Compiled, 50),
    ];
    let mut results = Vec::new();
    for (outcome, expected) in rows {
        let queue = CompileAheadQueue::new();
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        for _ in 0..50 {
            let count = Arc::clone(&count);
            let outcome = outcome.clone();
            let (walked, captured) = load_at_use("load-at-use-model", &queue, || {
                walk_under_rule("walked-name", None, NeuralEngine, &[], &ModelPlacements::default(), EngineRefusalRule::FallBack,
                    || false, || {}, |unit| [Missing, ModelCompiledEntry::None, ModelCompiledEntry::None][unit as usize],
                    |_| Ok::<_, RungFailure<String>>(()))
            }, move |model, unit| {
                count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                vec![ModelUnitCompile { model: model.into(), unit, outcome: outcome.clone() }]
            });
            queue.wait_idle();
            assert_eq!(walked.map(|(_, placement)| placement.unit), Ok(Gpu), "landed");
            assert_eq!(captured.missing, [NeuralEngine], "captured missing");
        }
        results.push((outcome, count.load(std::sync::atomic::Ordering::Relaxed), expected));
    }
    assert!(results.iter().all(|(_, actual, expected)| actual == expected), "outcome, actual, expected: {results:?}");
}
