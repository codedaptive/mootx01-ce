// codechi:test zit
use super::*;
use crate::{ModelComputeUnit, ModelHostError, ModelPackageDescriptor};

const DESCRIPTOR: &str = r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"llmlingua2-mbert-onnx","precision":"fp16","backendABI":"onnx-llmlingua2-token-scores-v2","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],"inputLimit":512,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}"#;

#[test]
fn walk_backend_loader_preserves_unnoted_no_rung_status() {
    use std::sync::Arc;
    use crate::{compile_ahead::CompileAheadQueue, WalkFailure};
    let loader = walk_backend_loader_on("llmlingua", crate::process_policy::EngineRefusalRule::FallBack, |_, _| {
        Err(WalkFailure::<String>::NoRung("ONNX Runtime is not loaded: call initialize first".to_string()))
    }, Arc::new(CompileAheadQueue::new()));
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    assert_eq!(loader(&descriptor, None).err(),
        Some(ModelHostError::Failed("ONNX Runtime is not loaded: call initialize first".into())));
}

#[test]
fn walk_backend_loader_preserves_waiting_capture() {
    use std::sync::Arc;
    use crate::compile_ahead::CompileAheadQueue;
    use crate::{ModelCompiledEntry, ModelLoadState, ModelPlacements, RungFailure};
    let loader = walk_backend_loader_on("llmlingua", crate::process_policy::EngineRefusalRule::FallBack, |_, _| {
        crate::walk_under_rule("waiting-wire", None, ModelComputeUnit::NeuralEngine, &[], &ModelPlacements::default(),
            crate::process_policy::EngineRefusalRule::FallBack, || false, || {},
            |unit| if unit == ModelComputeUnit::NeuralEngine { ModelCompiledEntry::Missing } else { ModelCompiledEntry::None },
            |_| Err::<Box<dyn crate::ModelRuntimeBackend>, _>(RungFailure::Failed("rung failed".to_string())))
            .map(|(backend, _)| backend)
    }, Arc::new(CompileAheadQueue::new()));
    let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    assert_eq!(loader(&descriptor, None).err(), Some(ModelHostError::Unavailable {
        model: "4c1e56c7bfd839f24b7f29b23bbddf29c328eaab936dba5ab1ae545462df0d07".into(),
        state: ModelLoadState::Waiting,
        reason: Some("neural-engine: compiled entry missing; compiling ahead; gpu: rung failed; cpu: rung failed".into()),
    }));
}

#[test]
fn walk_backend_loader_maps_a_refusal_by_its_own_rule() {
    use std::sync::Arc;
    use crate::compile_ahead::CompileAheadQueue;
    use crate::process_policy::EngineRefusalRule;
    use crate::{ModelCompiledEntry, ModelPlacements, RungFailure};
    let rows = [
        ("wait", EngineRefusalRule::Wait, ModelHostError::EngineRefused {
            model: "llmlingua".into(), reason: LOAD_STOPPED_BY_REFUSAL_RULE.into(),
        }),
        ("fallback", EngineRefusalRule::FallBack, ModelHostError::Failed("plan refused".into())),
    ];
    for (name, rule, expected) in rows {
        let loader = walk_backend_loader_on("llmlingua", rule, move |_, _| {
            crate::walk_under_rule("refused-wire", None, ModelComputeUnit::NeuralEngine, &[], &ModelPlacements::default(),
                EngineRefusalRule::Wait, || false, || {}, |_| ModelCompiledEntry::None,
                |unit| if unit == ModelComputeUnit::NeuralEngine {
                    Err::<Box<dyn crate::ModelRuntimeBackend>, _>(RungFailure::Refused("plan refused".to_string()))
                } else {
                    Err(RungFailure::Failed("rung failed".to_string()))
                }).map(|(backend, _)| backend)
        }, Arc::new(CompileAheadQueue::new()));
        let mut descriptor: ModelPackageDescriptor = serde_json::from_str(DESCRIPTOR).unwrap();
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        assert_eq!(loader(&descriptor, None).err(), Some(expected), "{name}");
    }
}
