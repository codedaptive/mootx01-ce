// codechi:test zit
use std::sync::{Arc, Mutex};
use model_runtime_kit::{
    compile_ahead::CompileAheadQueue, process_policy::EngineRefusalRule, HostedTextKind, ModelCompiledEntry,
    ModelComputeUnit, ModelHost, ModelHostError, ModelLoadState, RungFailure,
};
use crate::compile_ahead_support::span_encoder_loaders;

#[test]
fn engine_refusal_in_span_loader_records_waiting_without_trying_gpu() {
    let attempts = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&attempts);
    let host = ModelHost::new(span_encoder_loaders(EngineRefusalRule::Wait, |_| ModelCompiledEntry::None, move |unit| {
        recorded.lock().unwrap().push(unit);
        if unit == ModelComputeUnit::NeuralEngine {
            Err(RungFailure::Refused(ModelHostError::Failed("plan refused".into())))
        } else {
            Ok(())
        }
    }, Arc::new(CompileAheadQueue::new())));
    assert!(host.encode("encoder", HostedTextKind::Span, &["text".into()]).is_err());
    let states = host.load_states();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].model, "encoder");
    assert_eq!(states[0].state, ModelLoadState::Waiting);
    assert_eq!(states[0].unit, None);
    assert_eq!(states[0].reason.as_deref(), Some("plan refused; restart mootai with --gpu-first \"encoder\""));
    assert_eq!(*attempts.lock().unwrap(), vec![ModelComputeUnit::NeuralEngine]);
}
