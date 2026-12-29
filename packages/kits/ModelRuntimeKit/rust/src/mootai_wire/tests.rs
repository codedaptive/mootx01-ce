// codechi:test zit
use super::*;
use crate::process_policy::LLMLINGUA_LOAD_LABEL;
use crate::protocol::WorkerRequest;
use crate::quiet_backend::Quiet;
use crate::{ChipSlotCount, ModelComputeUnit, ModelHost, ModelHostError, ModelHostLoaders, ModelPackageDescriptor,
    RuntimeFailure};

const DESCRIPTOR: &str = r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"llmlingua2-mbert-onnx","precision":"fp16","backendABI":"onnx-llmlingua2-token-scores-v2","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],"inputLimit":512,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}"#;

fn request(json: serde_json::Value) -> WorkerRequest { serde_json::from_str(&json.to_string()).unwrap() }

#[test]
fn answer_marks_failed_dead_encoder_and_scorer() {
    use std::sync::Arc;
    use crate::{HostedPairScorer, HostedPlacement, HostedSpanEncoder, HostedTextKind};

    struct Failing(bool);
    impl HostedSpanEncoder for Failing {
        fn encode(&self, _: &[String], _: HostedTextKind) -> Result<Vec<Vec<f32>>, ModelHostError> {
            Err(ModelHostError::Failed("model failed".into()))
        }
        fn hosted_placement(&self) -> Option<HostedPlacement> { None }
        fn is_dead(&self) -> bool { self.0 }
    }
    impl HostedPairScorer for Failing {
        fn score(&self, _: &str, _: &[String]) -> Result<Vec<f32>, ModelHostError> {
            Err(ModelHostError::Failed("model failed".into()))
        }
        fn hosted_placement(&self) -> Option<HostedPlacement> { None }
        fn is_dead(&self) -> bool { self.0 }
    }
    for (scorer, dead) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut loaders = ModelHostLoaders::default();
        if scorer {
            loaders.pair_scorers.insert("m".into(), Box::new(move |_, _| Ok(Arc::new(Failing(dead)))));
        } else {
            loaders.span_encoders.insert("m".into(), Box::new(move |_, _| Ok(Arc::new(Failing(dead)))));
        }
        let host = ModelHost::new(loaders);
        let operation = if scorer {
            serde_json::json!({"score": {"model": "m", "query": "q", "passages": ["p"]}})
        } else {
            serde_json::json!({"encode": {"model": "m", "textKind": "span", "texts": ["p"]}})
        };
        let mut json = serde_json::json!({"protocolVersion": 6, "requestId": 1});
        json.as_object_mut().unwrap().extend(operation.as_object().unwrap().clone());
        let response = answer(&request(json), &host);
        assert_eq!(response.error.as_deref(), Some("model failed"), "scorer={scorer} dead={dead}");
        assert_eq!(response.error_code.as_deref() == Some("dead"), dead, "scorer={scorer} dead={dead}");
    }
}

/// Swift twin: `MootAIWireTests.answersOverAnEmptyHost`.
#[test]
fn answers_over_an_empty_host() {
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(backend_loader(|_, _| Err(RuntimeFailure::UnsupportedPackage))), ..Default::default() });
    let health = request(serde_json::json!({"protocolVersion": 6, "requestId": 1, "health": {}}));
    assert_eq!(unit_for(&health, &host), None);
    let healthy = decorate(answer(&health, &host), &host);
    assert_eq!((healthy.error.clone(), healthy.slots, healthy.load_state.clone()),
        (None, Some(ChipSlotCount { neural_engine: 2, gpu: 2, cpu: 2 }), Some(vec![])));
    let old = request(serde_json::json!({"protocolVersion": 5, "requestId": 2, "health": {}}));
    assert_eq!(answer(&old, &host).error.as_deref(), Some("unsupported mootai protocol 5"));
    let encode = request(serde_json::json!({"protocolVersion": 6, "requestId": 3,
        "encode": {"model": "arctic-embed-s-w60", "textKind": "span", "texts": ["a"]}}));
    assert_eq!(unit_for(&encode, &host), Some(ModelComputeUnit::NeuralEngine));
    assert_eq!(answer(&encode, &host).error_code.as_deref(), Some("modelOff"));
    assert_eq!(unit_for(&encode, &host), None);
    let classify = request(serde_json::json!({"protocolVersion": 6, "requestId": 4, "classify": {"packageId": "p",
        "text": "t", "labels": [], "multiLabel": false, "taskRecipe": "r", "limit": 1, "deadlineUnixMilliseconds": 0}}));
    assert_eq!(answer(&classify, &host).runtime_failure.as_deref(), Some("unsupportedPackage"));
    // No operation is registered, so the shaped prompt is off and records no model.
    let shaped = request(serde_json::json!({"protocolVersion": 6, "requestId": 5, "shapedPrompt": {"prompt": "p",
        "maximumInputTokens": 1, "maximumChunks": 1, "maximumFacts": 1}}));
    assert_eq!(answer(&shaped, &host).error_code.as_deref(), Some("modelOff"));
    assert_eq!(no_slot(&encode, ModelComputeUnit::Gpu).error_code.as_deref(), Some("noSlot"));
    let states: Vec<String> = decorate(healthy, &host).load_state.unwrap().into_iter()
        .map(|s| format!("{} {}", s.model, serde_json::to_value(s.state).unwrap().as_str().unwrap())).collect();
    assert_eq!(states, ["arctic-embed-s-w60 off"]);
}

#[test]
fn the_backend_loader_maps_the_rule_stop_to_waiting() {
    let _guard = crate::process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(backend_loader_with_refusal(LLMLINGUA_LOAD_LABEL, |descriptor, _| {
            match descriptor.checkpoint_revision.as_str() {
                "denied" => Err(RuntimeFailure::ResourceDenied),
                _ => Err(RuntimeFailure::AssetMismatch),
            }
        })), ..Default::default() });
    let descriptor = |revision: &str| -> ModelPackageDescriptor {
        let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
        descriptor.checkpoint_revision = revision.into();
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        descriptor
    };
    let load = |d: &ModelPackageDescriptor| request(serde_json::json!({"protocolVersion": 6, "requestId": 7,
        "classifierLoad": {"descriptor": serde_json::to_value(d).unwrap()}}));
    let denied = answer(&load(&descriptor("denied")), &host);
    assert_eq!((denied.runtime_failure.as_deref(), denied.error_code.as_deref()), (Some("resourceDenied"), Some("modelOff")));
    let broken = answer(&load(&descriptor("broken")), &host);
    assert_eq!((broken.runtime_failure.as_deref(), broken.error_code.as_deref()), (Some("assetMismatch"), Some("modelOff")));
    let waiting = ModelHost::new(ModelHostLoaders::default());
    waiting.record_failure("p", &ModelHostError::EngineRefused { model: LLMLINGUA_LOAD_LABEL.into(),
        reason: LOAD_STOPPED_BY_REFUSAL_RULE.into() });
    assert_eq!(waiting.load_states()[0].reason.as_deref(),
        Some(format!("{LOAD_STOPPED_BY_REFUSAL_RULE}; restart mootai with --gpu-first \"llmlingua\"").as_str()));
}

/// Swift twin: `MootAIWireTests.backendLoaderReturnsPlacementOnReload`.
/// Three loads of one model record GPU, then CPU, then CPU again: the second
/// catches a loader that keeps its first answer, the third one that reports
/// only a placement differing from the model's previous one.
#[test]
fn backend_loader_returns_placement_on_reload() {
    let loads = std::sync::atomic::AtomicUsize::new(0);
    let loader = backend_loader(move |_, _| {
        let (unit, reason) = match loads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
            0 => (ModelComputeUnit::Gpu, "neuralEngine: refused"),
            _ => (ModelComputeUnit::Cpu, "neuralEngine: refused again"),
        };
        crate::ModelPlacements::shared().record(crate::ModelPlacement {
            model: "own-load-reload".into(), requested_unit: ModelComputeUnit::NeuralEngine,
            unit, fallback_reason: Some(reason.into()),
        });
        Ok(Box::new(Quiet))
    });
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let placements: Vec<_> = (0..3).map(|_| loader(&descriptor, None).unwrap().1).collect();
    assert_eq!(placements, [
        Some(crate::HostedPlacement { unit: ModelComputeUnit::Gpu, fallback_reason: Some("neuralEngine: refused".into()) }),
        Some(crate::HostedPlacement { unit: ModelComputeUnit::Cpu,
            fallback_reason: Some("neuralEngine: refused again".into()) }),
        Some(crate::HostedPlacement { unit: ModelComputeUnit::Cpu,
            fallback_reason: Some("neuralEngine: refused again".into()) }),
    ]);
}

/// Swift twin: `MootAIWireTests.backendLoaderReturnsOwnConcurrentPlacement`.
#[test]
fn backend_loader_returns_own_concurrent_placement() {
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let make_loader = |model: &'static str, unit, reason: &'static str| {
        let barrier = barrier.clone();
        backend_loader(move |_, _| {
            barrier.wait();
            crate::ModelPlacements::shared().record(crate::ModelPlacement {
                model: model.into(), requested_unit: ModelComputeUnit::NeuralEngine,
                unit, fallback_reason: Some(reason.into()),
            });
            barrier.wait();
            Ok(Box::new(Quiet))
        })
    };
    let load_a = make_loader("own-load-concurrent-a", ModelComputeUnit::Gpu, "neuralEngine: refused a");
    let load_b = make_loader("own-load-concurrent-b", ModelComputeUnit::Cpu, "neuralEngine: refused b");
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let other = descriptor.clone();
    let a = std::thread::spawn(move || load_a(&descriptor, None).unwrap().1);
    let b = std::thread::spawn(move || load_b(&other, None).unwrap().1);
    let (a, b) = (a.join().unwrap(), b.join().unwrap());
    assert_eq!(a, Some(crate::HostedPlacement {
        unit: ModelComputeUnit::Gpu, fallback_reason: Some("neuralEngine: refused a".into()),
    }));
    assert_eq!(b, Some(crate::HostedPlacement {
        unit: ModelComputeUnit::Cpu, fallback_reason: Some("neuralEngine: refused b".into()),
    }));
}

/// An unload takes no slot (MODELRUNTIMEKIT_SPEC § The mootai child): with
/// its package loaded, a classify runs on the package's chip and an unload of
/// it has none, so it is answered at once.
#[test]
fn an_unload_takes_no_slot() {
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(backend_loader(|_, _| Ok(Box::new(Quiet)))), ..Default::default() });
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let id = descriptor.package_id.clone();
    let loaded = answer(&request(serde_json::json!({"protocolVersion": 6, "requestId": 1,
        "classifierLoad": {"descriptor": serde_json::to_value(&descriptor).unwrap()}})), &host);
    assert_eq!(loaded.acknowledged_package_id.as_deref(), Some(id.as_str()));
    let classify = request(serde_json::json!({"protocolVersion": 6, "requestId": 2, "classify": {"packageId": id,
        "text": "t", "labels": [], "multiLabel": false, "taskRecipe": "r", "limit": 1, "deadlineUnixMilliseconds": 0}}));
    assert!(unit_for(&classify, &host).is_some());
    let unload = request(serde_json::json!({"protocolVersion": 6, "requestId": 3, "classifierUnload": {"packageId": id}}));
    assert_eq!(unit_for(&unload, &host), None);
}

/// A package no registered loader serves, with no catch-all, is refused as
/// the child refuses it: `unsupportedPackage`, and off.
#[test]
fn a_package_no_loader_serves_is_unsupported() {
    let host = ModelHost::new(ModelHostLoaders::default());
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let refused = answer(&request(serde_json::json!({"protocolVersion": 6, "requestId": 1,
        "classifierLoad": {"descriptor": serde_json::to_value(&descriptor).unwrap()}})), &host);
    assert_eq!((refused.runtime_failure.as_deref(), refused.error_code.as_deref()),
        (Some("unsupportedPackage"), Some("modelOff")));
}

#[test]
fn a_fresh_classifier_load_refused_on_identity_is_recorded_off() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(Box::new(move |_, _| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok((Box::new(Quiet), None))
        })), ..Default::default()
    });
    let descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    let response = answer(&request(serde_json::json!({"protocolVersion": 6, "requestId": 1,
        "classifierLoad": {"descriptor": descriptor}})), &host);
    assert_eq!((response.runtime_failure.as_deref(), response.error_code.as_deref()),
        (Some("unsupportedPackage"), None));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(host.load_states().iter().find(|status| status.model == "p").map(|status| status.state),
        Some(crate::ModelLoadState::Off));
}

/// A load error named by no `RuntimeFailure` carries no typed reason, so it
/// reaches the parent as `unavailableBackend` (MODELRUNTIMEKIT_SPEC § The compute ladder).
#[test]
fn a_load_failure_with_an_unknown_name_is_unavailable_backend() {
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(Box::new(|_, _| Err(ModelHostError::Failed("noSuchFailure".into())))), ..Default::default() });
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let refused = answer(&request(serde_json::json!({"protocolVersion": 6, "requestId": 1,
        "classifierLoad": {"descriptor": serde_json::to_value(&descriptor).unwrap()}})), &host);
    assert_eq!(refused.runtime_failure.as_deref(), Some("unavailableBackend"));
}

#[test]
fn backend_loader_with_refusal_queues_skipped_units() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use crate::compile_ahead::CompileAheadQueue;
    use crate::{ModelCompiledEntry, ModelPlacements, RungFailure};
    let tried = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&tried);
    let compiled = Arc::new(AtomicBool::new(false));
    let loader = backend_loader_with_refusal(LLMLINGUA_LOAD_LABEL, move |_, _| {
        crate::walk_under_rule("refusal-compile-ahead", None, ModelComputeUnit::NeuralEngine, &[],
            &ModelPlacements::default(), crate::process_policy::EngineRefusalRule::FallBack, || false, || {},
            |unit| match unit {
                ModelComputeUnit::NeuralEngine if compiled.load(Ordering::SeqCst) => ModelCompiledEntry::InPlace,
                ModelComputeUnit::NeuralEngine => ModelCompiledEntry::Missing,
                _ => ModelCompiledEntry::None,
            },
            |unit| {
                log.lock().unwrap().push(unit);
                compiled.store(unit == ModelComputeUnit::NeuralEngine, Ordering::SeqCst);
                Ok::<_, RungFailure<RuntimeFailure>>(Box::new(Quiet) as Box<dyn crate::ModelRuntimeBackend>)
            }).map_err(|failure| crate::runtime_failure_for_walk(failure, |error| error)).map(|(backend, _)| backend)
    });
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    assert_eq!(loader(&descriptor, None).unwrap().1, Some(crate::HostedPlacement { unit: ModelComputeUnit::Gpu,
        fallback_reason: Some("neural-engine: compiled entry missing; compiling ahead".into()) }));
    CompileAheadQueue::shared().wait_idle();
    assert_eq!(*tried.lock().unwrap(), [ModelComputeUnit::Gpu, ModelComputeUnit::NeuralEngine]);
}

#[test]
fn backend_loader_maps_a_no_rung_walk_to_its_reasons() {
    use std::sync::Arc;
    use crate::compile_ahead::CompileAheadQueue;
    use crate::{ModelCompiledEntry, ModelPlacements, RungFailure};
    let loader = backend_loader_on(|_, _| {
        crate::walk_under_rule("no-rung-wire", None, ModelComputeUnit::NeuralEngine, &[], &ModelPlacements::default(),
            crate::process_policy::EngineRefusalRule::FallBack, || false, || {}, |_| ModelCompiledEntry::None,
            |unit| Err::<Box<dyn crate::ModelRuntimeBackend>, _>(RungFailure::Absent(format!("no {} provider", unit.as_str()))))
            .map_err(|failure| crate::runtime_failure_for_walk(failure, |_| RuntimeFailure::InferenceFailed)).map(|(backend, _)| backend)
    }, Arc::new(CompileAheadQueue::new()));
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    assert_eq!(loader(&descriptor, None).err(),
        Some(ModelHostError::Failed("neural-engine: no neural-engine provider; gpu: no gpu provider; cpu: no cpu provider".into())));
}

