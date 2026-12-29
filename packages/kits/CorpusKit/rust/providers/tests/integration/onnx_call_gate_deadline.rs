
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

use corpus_kit::encoder::EncoderError;
use corpus_kit_providers::OnnxCallBounds;
use corpus_kit_providers::deadline_test_seams::{is_dead_or_overrun, passes_through, OnnxCallGate};
use crate::deadline_contract::{CallCount, CreateRow, Latch, Stall, Timer};

#[test]
fn deadline_contract_run_deadline() {
    let timer = Arc::new(Timer::default());
    let stall = Arc::new(Stall::default());
    let gate = OnnxCallGate::new("model-a".into(), timer.bounds());
    let op = Arc::clone(&stall);
    let caller = thread::spawn(move || gate.run("prediction", move || { op.wait(); Ok(1) }));
    stall.started.wait();
    timer.end();
    let result = caller.join().unwrap();
    stall.end();
    assert_eq!(result, Err(EncoderError::DeadlineExceeded(
        "model-a: prediction did not return within 30.0 seconds".into())));
    assert_eq!(timer.values(), vec![Duration::from_secs(30)]);
}

#[test]
fn deadline_contract_dead_gate_skips_run_and_timer() {
    let timer = Arc::new(Timer::default());
    let stall = Arc::new(Stall::default());
    let gate = Arc::new(OnnxCallGate::new("model-b".into(), timer.bounds()));
    let op = Arc::clone(&stall);
    let worker_gate = Arc::clone(&gate);
    let caller = thread::spawn(move || worker_gate.run("prediction", move || { op.wait(); Ok(1) }));
    stall.started.wait();
    timer.end();
    let first = caller.join().unwrap();
    let calls = Arc::new(CallCount::default());
    let count = Arc::clone(&calls);
    let second = gate.run("next", move || { count.add(); Ok(2) });
    stall.end();
    assert!(matches!(first, Err(EncoderError::DeadlineExceeded(_))));
    assert_eq!(second, Err(EncoderError::ModelDead(
        "model-b: dead since prediction did not return within 30.0 seconds".into())));
    assert_eq!(calls.value(), 0);
    assert_eq!(timer.values(), vec![Duration::from_secs(30)]);
}

#[test]
fn deadline_contract_runtime_error_kills_model() {
    let timer = Arc::new(Timer::default());
    let gate = OnnxCallGate::new("model-c".into(), timer.bounds());
    let first = gate.run("prediction", || -> Result<i32, _> {
        Err(EncoderError::InferenceFailed("transient KernelError 73".into()))
    });
    timer.end();
    let calls = Arc::new(CallCount::default());
    let count = Arc::clone(&calls);
    let second = gate.run("next", move || { count.add(); Ok(1) });
    assert_eq!(first, Err(EncoderError::InferenceFailed("transient KernelError 73".into())));
    let error = second.unwrap_err();
    assert_eq!(error, EncoderError::ModelDead("model-c: dead since prediction threw an error".into()));
    assert!(is_dead_or_overrun(&error));
    assert!(passes_through(&error));
    assert_eq!(calls.value(), 0);
}

#[test]
fn deadline_contract_run_success() {
    let timer = Arc::new(Timer::default());
    let gate = OnnxCallGate::new("model-g".into(), timer.bounds());
    let result = gate.run("prediction", || Ok(73));
    timer.end();
    assert_eq!(result, Ok(73));
    assert_eq!(gate.dead_reason(), None);
}

#[test]
fn deadline_contract_panicking_op_is_an_op_error() {
    let gate = OnnxCallGate::new("model-p".into(), OnnxCallBounds::live());
    let result = gate.run("prediction", || -> Result<i32, EncoderError> { panic!("boom") });
    assert_eq!(result, Err(EncoderError::InferenceFailed("model-p: prediction panicked".into())));
    assert_eq!(gate.dead_reason(), Some("model-p: dead since prediction threw an error".into()));
}

#[test]
fn deadline_contract_live_timer_returns_the_answer() {
    let gate = OnnxCallGate::new("model-l".into(), OnnxCallBounds::live());
    assert_eq!(gate.run("prediction", || Ok(73)), Ok(73));
    assert_eq!(gate.dead_reason(), None);
}

#[test]
fn deadline_contract_create_session() {
    const DEAD: &str = "model-s: dead since prediction threw an error";
    let rows = [
        CreateRow { name: "answer", dead_first: false, answer: Ok(73), expected: Ok(73), op_calls: 1,
            dead_after: None, armed: vec![] },
        CreateRow { name: "load error", dead_first: false, answer: Err(EncoderError::LoadFailed("marker 91".into())),
            expected: Err(EncoderError::LoadFailed("marker 91".into())), op_calls: 1, dead_after: None, armed: vec![] },
        CreateRow { name: "engine refusal", dead_first: false, answer: Err(EncoderError::EngineRefused("marker 92".into())),
            expected: Err(EncoderError::EngineRefused("marker 92".into())), op_calls: 1, dead_after: None, armed: vec![] },
        CreateRow { name: "dead gate", dead_first: true, answer: Ok(73), expected: Err(EncoderError::ModelDead(DEAD.into())),
            op_calls: 0, dead_after: Some(DEAD), armed: vec![Duration::from_secs(30)] },
    ];
    for row in rows {
        let (arm, armings) = mpsc::channel();
        let release = Arc::new(Latch::default());
        let hold = Arc::clone(&release);
        let gate = OnnxCallGate::new("model-s".into(), OnnxCallBounds::with_fake_timer(Duration::from_secs(30),
            Arc::new(move |bound| { arm.send(bound).unwrap(); hold.wait(); })));
        if row.dead_first {
            let _ = gate.run("prediction", || -> Result<i32, _> { Err(EncoderError::InferenceFailed("marker 93".into())) });
        }
        let calls = Arc::new(CallCount::default());
        let count = Arc::clone(&calls);
        let answer = row.answer.clone();
        let result = gate.create_session("entrypoint 's' lookup", move || { count.add(); answer });
        let dead = gate.dead_reason();
        release.open();
        drop(gate);
        assert_eq!(result, row.expected, "{}", row.name);
        assert_eq!(calls.value(), row.op_calls, "{}", row.name);
        assert_eq!(dead.as_deref(), row.dead_after, "{}", row.name);
        assert_eq!(armings.iter().collect::<Vec<_>>(), row.armed, "{}", row.name);
    }
}
