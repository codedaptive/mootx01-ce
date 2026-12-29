// codechi:test zit
use super::*;
use crate::compile_ahead::{CompileOutcome, ModelUnitCompile, COMPILING_AHEAD_REASON};
use crate::quiet_backend::Quiet;
use ModelComputeUnit::{Cpu, Gpu, NeuralEngine};
use ModelLoadState::{Off, Running, RunningLower, Waiting};

#[test]
fn recheck_after_compile() {
    let _guard = process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let rows = [
        ("compile waiting", Waiting, None, "compiled entry missing; compiling ahead", CompileOutcome::Compiled, false, None),
        ("refusal waiting", Waiting, None, "engine refused", CompileOutcome::Compiled, false, Some((Waiting, None, "engine refused; restart mootai with --gpu-first \"recheck-model\""))),
        ("off", Off, None, "failed", CompileOutcome::Compiled, false, Some((Off, None, "failed"))),
        ("not landed", Waiting, None, "compiled entry missing; compiling ahead", CompileOutcome::NothingToCompile, false, Some((Waiting, None, "compiled entry missing; compiling ahead"))),
        ("lower moves up", RunningLower, Some(Gpu), "engine missing", CompileOutcome::AlreadyCompiled, false, Some((RunningLower, Some(Gpu), "compiled entry in place on neural-engine; moving up between requests"))),
        ("gpu first", RunningLower, Some(Gpu), "engine missing", CompileOutcome::Compiled, true, Some((RunningLower, Some(Gpu), "engine missing"))),
        ("running", Running, Some(NeuralEngine), "", CompileOutcome::Compiled, false, Some((Running, Some(NeuralEngine), ""))),
        ("equal lower", RunningLower, Some(NeuralEngine), "other reason", CompileOutcome::Compiled, false, Some((RunningLower, Some(NeuralEngine), "other reason"))),
    ];
    for (name, state, unit, reason, outcome, gpu_first, expected) in rows {
        let host = ModelHost::new(ModelHostLoaders::default());
        process_policy::set_gpu_first_models(if gpu_first { ["recheck-model".to_string()].into() } else { Default::default() });
        if name == "refusal waiting" {
            host.record_failure("recheck-model", &ModelHostError::EngineRefused { model: "recheck-model".into(), reason: reason.into() });
        } else if state == Waiting {
            host.record_failure("recheck-model", &ModelHostError::Unavailable { model: "recheck-model".into(), state, reason: Some(reason.into()) });
        } else if state == Off {
            host.record_failure("recheck-model", &ModelHostError::Failed(reason.into()));
        } else {
            host.record_placement("recheck-model", Some(HostedPlacement { unit: unit.unwrap(), fallback_reason: (!reason.is_empty()).then(|| reason.into()) }));
        }
        host.recheck_after_compile("recheck-model", NeuralEngine, &[ModelUnitCompile { model: "recheck-model".into(), unit: NeuralEngine, outcome }], false);
        let states = host.load_states();
        match expected {
            None => {
                assert!(states.is_empty(), "{name}");
                assert_eq!(host.unit_for("recheck-model", NeuralEngine), Some(NeuralEngine), "{name}");
                assert_eq!(*host.hosted_model("recheck-model", || Ok::<_, ModelHostError>(42)).unwrap(), 42, "{name}");
            }
            Some((state, unit, reason)) => {
                assert_eq!(states.len(), 1, "{name}");
                assert_eq!((states[0].state, states[0].unit, states[0].reason.as_deref()), (state, unit, (!reason.is_empty()).then_some(reason)), "{name}");
                assert_eq!(states[0].move_up_unit(), (name == "lower moves up").then_some(NeuralEngine), "{name}");
            }
        }
        process_policy::set_gpu_first_models(Default::default());
    }
    for (compiled_model, compiled_unit) in [("other", NeuralEngine), ("recheck-model", Gpu)] {
        let host = ModelHost::new(ModelHostLoaders::default());
        host.record_failure("recheck-model", &ModelHostError::Unavailable { model: "recheck-model".into(), state: Waiting,
            reason: Some("compiled entry missing; compiling ahead".into()) });
        host.recheck_after_compile("recheck-model", NeuralEngine, &[ModelUnitCompile {
            model: compiled_model.into(), unit: compiled_unit, outcome: CompileOutcome::Compiled }], false);
        let states = host.load_states();
        assert_eq!(states.len(), 1, "{compiled_model} {compiled_unit:?}");
        assert_eq!(states[0].state, Waiting);
        assert_eq!(states[0].reason.as_deref(), Some("compiled entry missing; compiling ahead"));
    }
    assert_eq!(COMPILING_AHEAD_REASON, "compiled entry missing; compiling ahead");

    for (loaded, cleared) in [(true, true), (false, true)] {
        let host = ModelHost::new(ModelHostLoaders::default());
        let failure = ModelHostError::Unavailable { model: "m".into(), state: Waiting,
            reason: Some("neural-engine: compiled entry missing; compiling ahead; gpu: gpu broke".into()) };
        if loaded {
            assert_eq!(host.hosted_model("m", || Err::<u8, _>(failure.clone())).err(), Some(failure));
        } else {
            host.record_failure("m", &failure);
        }
        let states = host.load_states();
        assert_eq!((states.len(), states[0].state, states[0].reason.as_deref()),
            (1, Waiting, Some("neural-engine: compiled entry missing; compiling ahead; gpu: gpu broke")), "loaded {loaded}");
        host.recheck_after_compile("m", NeuralEngine, &[ModelUnitCompile { model: "m".into(), unit: NeuralEngine, outcome: CompileOutcome::Compiled }], false);
        assert_eq!(host.load_states().is_empty(), cleared, "loaded {loaded}");
    }

    for (name, initial, first_holds, first_target, second_unit, second_outcome) in [
        ("held", Gpu, true, None, Cpu, CompileOutcome::Failed("compile failed".into())),
        ("best target", Cpu, false, Some(NeuralEngine), Gpu, CompileOutcome::Compiled),
    ] {
        let host = ModelHost::new(ModelHostLoaders::default());
        host.record_placement("m", Some(HostedPlacement { unit: initial, fallback_reason: Some("engine missing".into()) }));
        host.recheck_after_compile("m", NeuralEngine, &[ModelUnitCompile { model: "m".into(), unit: NeuralEngine, outcome: CompileOutcome::Compiled }], first_holds);
        let states = host.load_states();
        assert_eq!(states.len(), 1, "{name}");
        assert_eq!(states[0].state, RunningLower, "{name}");
        assert_eq!(states[0].unit, Some(initial), "{name}");
        assert_eq!(states[0].move_up_unit(), first_target, "{name}");
        assert_eq!(states[0].reason.as_deref(), if first_holds { Some("engine missing") } else { Some("compiled entry in place on neural-engine; moving up between requests") }, "{name}");
        host.recheck_after_compile("m", second_unit, &[ModelUnitCompile { model: "m".into(), unit: second_unit, outcome: second_outcome }], false);
        let states = host.load_states();
        assert_eq!(states.len(), 1, "{name}");
        assert_eq!(states[0].state, RunningLower, "{name}");
        assert_eq!(states[0].unit, Some(initial), "{name}");
        assert_eq!(states[0].move_up_unit(), Some(NeuralEngine), "{name}");
        assert_eq!(states[0].reason.as_deref(), Some("compiled entry in place on neural-engine; moving up between requests"), "{name}");
    }
}

#[test]
fn recheck_after_compile_while_load_is_in_flight() {
    let _guard = process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    for (lower, held, worse_lands) in [(false, false, false), (true, false, false), (true, false, true), (true, true, false)] {
        let host = Arc::new(ModelHost::new(ModelHostLoaders::default()));
        let (started, ready) = std::sync::mpsc::channel();
        let (release, hold) = std::sync::mpsc::channel();
        let loading = Arc::clone(&host);
        let thread = std::thread::spawn(move || {
            loading.hosted_model("m", || {
                started.send(()).unwrap();
                hold.recv().unwrap();
                if lower {
                    loading.record_placement("m", Some(HostedPlacement { unit: Gpu, fallback_reason: Some("engine missing".into()) }));
                    Ok(42)
                } else {
                    Err(ModelHostError::Unavailable { model: "m".into(), state: Waiting, reason: Some("compiled entry missing; compiling ahead".into()) })
                }
            })
        });
        ready.recv().unwrap();
        assert!(host.load_states().is_empty());
        host.recheck_after_compile("m", NeuralEngine, &[ModelUnitCompile { model: "m".into(), unit: NeuralEngine, outcome: CompileOutcome::Compiled }], held);
        if worse_lands {
            host.recheck_after_compile("m", Cpu, &[ModelUnitCompile { model: "m".into(), unit: Cpu, outcome: CompileOutcome::Compiled }], false);
        }
        release.send(()).unwrap();
        let result = thread.join().unwrap();
        if lower {
            assert_eq!(*result.unwrap(), 42);
            let states = host.load_states();
            assert_eq!(states[0].unit, Some(Gpu));
            assert_eq!(states[0].move_up_unit(), if held { None } else { Some(NeuralEngine) });
            if held {
                assert_eq!(states[0].reason.as_deref(), Some("engine missing"));
                host.recheck_after_compile("m", Cpu, &[ModelUnitCompile { model: "m".into(), unit: Cpu, outcome: CompileOutcome::Failed("compile failed".into()) }], false);
            }
            let states = host.load_states();
            assert_eq!(states[0].move_up_unit(), Some(NeuralEngine));
            assert_eq!(states[0].reason.as_deref(), Some("compiled entry in place on neural-engine; moving up between requests"));
        } else {
            assert!(result.is_err());
            assert!(host.load_states().is_empty());
            assert_eq!(host.unit_for("m", NeuralEngine), Some(NeuralEngine));
            assert_eq!(*host.hosted_model("m", || Ok::<_, ModelHostError>(7)).unwrap(), 7);
        }
    }
}

#[test]
fn move_up_unit() {
    let rows = [
        (RunningLower, Some("compiled entry in place on neural-engine; moving up between requests"), Some(NeuralEngine)),
        (RunningLower, Some("compiled entry in place on gpu; moving up between requests"), Some(Gpu)),
        (RunningLower, Some("compiled entry in place on cpu; moving up between requests"), Some(Cpu)),
        (Running, Some("compiled entry in place on gpu; moving up between requests"), None),
        (Waiting, Some("compiled entry in place on gpu; moving up between requests"), None),
        (RunningLower, Some("compiled entry in place on gpu; moving up between requests extra"), None),
        (RunningLower, None, None),
    ];
    for (state, reason, expected) in rows {
        let status = ModelLoadStatus { model: "m".into(), state, unit: Some(Cpu), reason: reason.map(str::to_string) };
        assert_eq!(status.move_up_unit(), expected, "{state:?} {reason:?}");
    }
    for (unit, text) in [(NeuralEngine, "compiled entry in place on neural-engine; moving up between requests"),
        (Gpu, "compiled entry in place on gpu; moving up between requests"),
        (Cpu, "compiled entry in place on cpu; moving up between requests")] {
        assert_eq!(ModelLoadStatus::moving_up_reason(unit), text);
    }
}

#[test]
fn held_move_up_dropped_on_state_change() {
    let _guard = process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let lower = || Some(HostedPlacement { unit: Gpu, fallback_reason: Some("lower".into()) });
    for name in ["refusal waiting", "off", "running"] {
        let host = ModelHost::new(ModelHostLoaders::default());
        host.record_placement("m", lower());
        host.recheck_after_compile("m", NeuralEngine, &[ModelUnitCompile { model: "m".into(), unit: NeuralEngine, outcome: CompileOutcome::Compiled }], true);
        match name {
            "refusal waiting" => host.record_failure("m", &ModelHostError::EngineRefused { model: "m".into(), reason: "engine refused".into() }),
            "off" => host.record_failure("m", &ModelHostError::Failed("failed".into())),
            _ => host.record_placement("m", Some(HostedPlacement { unit: NeuralEngine, fallback_reason: None })),
        }
        host.record_placement("m", lower());
        host.recheck_after_compile("m", Cpu, &[ModelUnitCompile { model: "m".into(), unit: Cpu, outcome: CompileOutcome::Failed("compile failed".into()) }], false);
        let states = host.load_states();
        assert_eq!(states.len(), 1, "{name}");
        assert_eq!((states[0].state, states[0].unit, states[0].reason.as_deref()), (RunningLower, Some(Gpu), Some("lower")), "{name}");
        assert_eq!(states[0].move_up_unit(), None, "{name}");
    }
}

#[test]
fn landing_for_discarded_load_dropped() {
    let _guard = process_policy::GPU_FIRST_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let lower = || Some(HostedPlacement { unit: Gpu, fallback_reason: Some("lower".into()) });
    for (other_load, move_up, reason) in [
        (false, None, "lower"),
        (true, Some(NeuralEngine), "compiled entry in place on neural-engine; moving up between requests"),
    ] {
        let (entered, on_entered) = std::sync::mpsc::channel::<()>();
        let (release, gate) = std::sync::mpsc::channel::<()>();
        let (entered, gate) = (Mutex::new(entered), Mutex::new(gate));
        let loads = std::sync::atomic::AtomicUsize::new(0);
        let host = ModelHost::new(ModelHostLoaders {
            backends: Some(Box::new(move |_: &ModelPackageDescriptor, _: Option<&str>|
                -> Result<(Box<dyn ModelRuntimeBackend>, Option<HostedPlacement>), ModelHostError> {
                if loads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                    entered.lock().unwrap_or_else(|p| p.into_inner()).send(()).unwrap();
                    gate.lock().unwrap_or_else(|p| p.into_inner()).recv().unwrap();
                }
                Ok((Box::new(Quiet), lower()))
            })),
            ..Default::default()
        });
        let mut m = serde_json::from_str::<ModelPackageDescriptor>(&serde_json::json!({"packageID": "m", "checkpointRevision": "r", "assets": [],
            "tokenizerHash": "", "architecture": "a", "precision": "fp16", "backendABI": "b", "adapterVersion": "v",
            "supportedTaskKinds": ["classification"], "languages": ["en"], "inputLimit": 1, "outputLimit": 0,
            "installedBytes": 0, "estimatedPeakBytes": 1}).to_string()).unwrap();
        m.package_id = m.derived_package_id().unwrap();
        let id = m.package_id.as_str();
        std::thread::scope(|scope| {
            let (hosted_started, on_hosted_started) = std::sync::mpsc::channel::<()>();
            let (release_hosted, hosted_gate) = std::sync::mpsc::channel::<()>();
            let host = &host;
            let hosted = other_load.then(|| scope.spawn(move || host.hosted_model(id, || {
                hosted_started.send(()).unwrap();
                hosted_gate.recv().unwrap();
                host.record_placement(id, lower());
                Ok::<_, ModelHostError>(42)
            })));
            if other_load { on_hosted_started.recv().unwrap(); }
            let discarded = scope.spawn(|| host.load_backend(&m, None));
            on_entered.recv().unwrap();
            host.unload_backend(id);
            host.recheck_after_compile(id, NeuralEngine, &[ModelUnitCompile { model: id.into(), unit: NeuralEngine, outcome: CompileOutcome::Compiled }], false);
            assert!(host.state().loading_backends.contains_key(id), "{other_load}");
            release.send(()).unwrap();
            assert_eq!(discarded.join().unwrap(), Err(ModelHostError::Unloaded(id.into())), "{other_load}");
            match hosted {
                Some(hosted) => {
                    release_hosted.send(()).unwrap();
                    assert_eq!(*hosted.join().unwrap().unwrap(), 42);
                }
                None => assert_eq!(host.load_backend(&m, None), Ok(()), "{other_load}"),
            }
        });
        let states = host.load_states();
        assert_eq!(states.len(), 1, "{other_load}");
        assert_eq!((states[0].state, states[0].unit, states[0].reason.as_deref()), (RunningLower, Some(Gpu), Some(reason)), "{other_load}");
        assert_eq!(states[0].move_up_unit(), move_up, "{other_load}");
    }
}
