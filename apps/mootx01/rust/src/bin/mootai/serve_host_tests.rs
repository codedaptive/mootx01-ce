// codechi:test rit
use super::*;
use super::options::Options;

/// The serve host with no engine options answers an extraction `modelOff`
/// from the Tiny extraction operation, not with the wire's no-operation answer.
#[test]
fn an_extraction_without_an_engine_is_model_off() {
    let mut input = Vec::new();
    let value: serde_json::Value = serde_json::from_str(r#"{"protocolVersion":6,"requestId":1,"extraction":{}}"#).unwrap();
    write_frame(&mut input, &value).unwrap();
    let output = Arc::new(Mutex::new(Vec::new()));
    serve(Arc::new(host(&Options::default())), std::io::Cursor::new(input), Arc::clone(&output)).unwrap();
    let bytes = output.lock().unwrap().clone();
    let answer = read_frame_or_eof::<WorkerResponse>(&mut std::io::Cursor::new(bytes)).unwrap().expect("one answer");
    assert_eq!(answer.error_code.as_deref(), Some("modelOff"));
    assert_eq!(answer.error.as_deref(), Some("mootai hosts no NuExtract engine"));
}

#[test]
fn a_compile_landing_on_the_queue_clears_the_wait() {
    use model_runtime_kit::compile_ahead::{CompileAheadQueue, CompileOutcome, ModelUnitCompile, COMPILING_AHEAD_REASON};
    use model_runtime_kit::{ModelComputeUnit, ModelHostError, ModelLoadState};

    let queue = Arc::new(CompileAheadQueue::new());
    let host = super::host::host_on(&Options::default(), &queue);
    host.record_failure("compile-model", &ModelHostError::Unavailable {
        model: "compile-model".into(), state: ModelLoadState::Waiting, reason: Some(COMPILING_AHEAD_REASON.into()) });
    let waiting = host.load_states();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].state, ModelLoadState::Waiting);

    queue.enqueue("compile-model", ModelComputeUnit::NeuralEngine, Box::new(|| vec![ModelUnitCompile {
        model: "compile-model".into(), unit: ModelComputeUnit::NeuralEngine, outcome: CompileOutcome::Compiled }]));
    queue.wait_idle();

    assert!(host.load_states().is_empty());
    assert_eq!(host.unit_for("compile-model", ModelComputeUnit::NeuralEngine), Some(ModelComputeUnit::NeuralEngine));
    assert_eq!(*host.hosted_model("compile-model", || Ok::<_, ModelHostError>(42)).unwrap(), 42);
}
