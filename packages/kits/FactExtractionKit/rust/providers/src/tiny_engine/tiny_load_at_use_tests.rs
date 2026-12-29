// codechi:test rit
use std::sync::{Arc, Mutex};

use model_runtime_kit::{walk_under_rule, ModelCompiledEntry, ModelLoadState, ModelPlacements, RungFailure};
use EngineRefusalRule::FallBack;
use ModelComputeUnit::Gpu;

use super::*;

type Load = fn() -> Result<Option<String>, WalkFailure<RuntimeFailure>>;
type Attempt = fn(ModelComputeUnit) -> Result<(), RungFailure<RuntimeFailure>>;
type Queued = Vec<(String, ModelComputeUnit)>;

fn walk(attempt: Attempt) -> Result<Option<String>, WalkFailure<RuntimeFailure>> {
    let gpu_missing = |unit| if unit == Gpu { ModelCompiledEntry::Missing } else { ModelCompiledEntry::InPlace };
    walk_under_rule("nuextract", None, Gpu, &[], &ModelPlacements::default(), FallBack, || false, || {}, gpu_missing, attempt)
        .map(|(_, placement)| placement.fallback_reason)
}

#[test]
fn tiny_load_at_use_queues_the_missing_gpu_under_nuextract() {
    let lands: Load = || walk(|_| Ok(()));
    let fails: Load = || walk(|_| Err(RungFailure::Failed(RuntimeFailure::AssetMismatch)));
    let inference_fails: Load = || walk(|_| Err(RungFailure::Failed(RuntimeFailure::InferenceFailed)));
    let asset_fails: Load = || walk(|_| Err(RungFailure::Asset(RuntimeFailure::AssetMismatch)));
    let absent: Load = || walk(|_| Err(RungFailure::Absent(RuntimeFailure::UnavailableBackend)));
    let runtime_refuses: Load = || Err(WalkFailure::NoRung("runtime refused: detail".into()));
    let rows: [(&str, bool, Load, Result<Option<&str>, ModelHostError>, &[(&str, ModelComputeUnit)], &[ModelComputeUnit]); 9] = [
        ("uncaptured: the gpu is skipped as not compiled at use, nothing queued", false, lands,
            Ok(Some("gpu: compiled entry missing; not compiled at use")), &[], &[]),
        ("captured: lands below, the gpu compile queued under nuextract and run", true, lands,
            Ok(Some("gpu: compiled entry missing; compiling ahead")), &[("nuextract", Gpu)], &[Gpu]),
        ("captured, every rung below fails: waiting on the compile", true, fails,
            Err(ModelHostError::Unavailable { model: "nuextract".into(), state: ModelLoadState::Waiting,
                reason: Some("gpu: compiled entry missing; compiling ahead; cpu: assetMismatch".into()) }),
            &[("nuextract", Gpu)], &[Gpu]),
        ("captured cpu runtime failure: waiting on the compile", true, inference_fails,
            Err(ModelHostError::Unavailable { model: "nuextract".into(), state: ModelLoadState::Waiting,
                reason: Some("gpu: compiled entry missing; compiling ahead; cpu: inferenceFailed".into()) }),
            &[("nuextract", Gpu)], &[Gpu]),
        ("captured cpu asset failure: off with the asset failure, the gpu compile still queued", true, asset_fails,
            Err(ModelHostError::Failed("assetMismatch".into())), &[("nuextract", Gpu)], &[Gpu]),
        ("captured, no rung below: failed with the walk's reasons", true, absent,
            Err(ModelHostError::Failed("gpu: compiled entry missing; compiling ahead; cpu: unavailableBackend".into())),
            &[("nuextract", Gpu)], &[Gpu]),
        ("uncaptured, no rung below: failed with the walk's reasons, nothing queued", false, absent,
            Err(ModelHostError::Failed("gpu: compiled entry missing; not compiled at use; cpu: unavailableBackend".into())),
            &[], &[]),
        ("captured, the runtime does not start: failed with its status, nothing queued", true, runtime_refuses,
            Err(ModelHostError::Failed("runtime refused: detail".into())), &[], &[]),
        ("uncaptured, the runtime does not start: failed with its status, nothing queued", false, runtime_refuses,
            Err(ModelHostError::Failed("runtime refused: detail".into())), &[], &[]),
    ];
    for (name, captured, load, expected, queued, compiled) in rows {
        let queue = CompileAheadQueue::new();
        let heard: Arc<Mutex<Queued>> = Arc::default();
        let hook = Arc::clone(&heard);
        queue.on_compiled(move |model, unit, _| hook.lock().unwrap().push((model.into(), unit)));
        let ran: Arc<Mutex<Vec<ModelComputeUnit>>> = Arc::default();
        let log = Arc::clone(&ran);
        let loaded = tiny_load_at_use(captured.then_some(&queue), FallBack, load, move |_, unit| {
            log.lock().unwrap().push(unit);
            Vec::new()
        });
        queue.wait_idle();
        assert_eq!(loaded, expected.map(|reason| reason.map(String::from)), "{name}: load");
        let expected: Queued = queued.iter().map(|&(model, unit)| (model.to_string(), unit)).collect();
        assert_eq!(*heard.lock().unwrap(), expected, "{name}: jobs queued and run");
        assert_eq!(*ran.lock().unwrap(), compiled, "{name}: units the compile ran");
    }
}
