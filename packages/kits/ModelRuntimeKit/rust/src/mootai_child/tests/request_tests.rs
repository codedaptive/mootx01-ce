// codechi:test zit
//! Requests in flight: cancellation, pacing, resends, recycles, named failures and generations.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use uuid::Uuid;
use crate::protocol::{GenerationOutput, WorkerResponse};
use crate::{now_millis, ChipSlotCount, ModelComputeUnit, ModelLoadState, ModelLoadStatus,
    ModelRuntimeBackend, RuntimeFailure, StructuredGenerationRequest};
use super::test_support::*;
use super::super::*;

/// A cancellation never ends the shared child. A request cancelled before it
/// is written fails `Cancelled` and takes no request id; the next
/// classification is request 2, answered by the same child.
#[test]
fn a_request_cancelled_before_it_is_written_leaves_the_child() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    frames(&[classified(2, 0.25)], root, "answer.bin");
    let mootai = child(r#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/answer.bin"; exec /bin/cat > /dev/null"#, root);
    let mut backend = mootai.backend(&descriptor("p"), None).unwrap();
    assert_eq!(backend.classify(&request(), &AtomicBool::new(true)).unwrap_err(), RuntimeFailure::Cancelled);
    assert_eq!(backend.classify(&request(), &never()).unwrap().scores, scores(0.25));
    assert_eq!(mootai.child_launches(), 1);
    backend.unload();
}

/// A request cancelled while the child runs it stops its caller waiting; the
/// child's answer (request 2, released after the cancellation) is dropped, and
/// the next request (3) is answered by the same child.
#[test]
fn a_request_cancelled_while_the_child_runs_it_leaves_the_child() {
    let dir = scratch();
    let root = dir.path().to_path_buf();
    frames(&[ack(1, "p")], &root, "ack.bin");
    frames(&[classified(2, 0.5)], &root, "two.bin");
    frames(&[classified(3, 0.25)], &root, "three.bin");
    let mootai = child(&format!(r#"next; /bin/cat "$0/ack.bin"; next; {HOLD}/bin/cat "$0/two.bin"; next; /bin/cat "$0/three.bin"; exec /bin/cat > /dev/null"#), &root);
    let mut backend = mootai.backend(&descriptor("p"), None).unwrap();
    let cancelled = Arc::new(AtomicBool::new(false));
    let in_flight = { let (mootai, cancelled) = (mootai.clone(), Arc::clone(&cancelled));
        std::thread::spawn(move || mootai.classify("p", &request(), &cancelled)) };
    assert!(eventually(|| root.join("held").exists()));
    cancelled.store(true, Ordering::Release);
    assert_eq!(in_flight.join().unwrap().unwrap_err(), MootAIFailure::Runtime(RuntimeFailure::Cancelled));
    std::fs::write(root.join("go"), b"").unwrap();
    assert_eq!(backend.classify(&request(), &never()).unwrap().scores, scores(0.25));
    assert_eq!(mootai.child_launches(), 1);
}

/// Requests run at once on one child, each answered by its request id: the
/// child reads two classifications (2 and 3) and answers the second first.
#[test]
fn requests_in_flight_together_are_each_answered_by_their_own_request_id() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    frames(&[classified(3, 0.75), classified(2, 0.5)], root, "answers.bin");
    let mootai = child(r#"next; /bin/cat "$0/ack.bin"; next; next; /bin/cat "$0/answers.bin"; exec /bin/cat > /dev/null"#, root);
    let _backend = mootai.backend(&descriptor("p"), None).unwrap();
    let classify = |mootai: &MootAIModelChild| { let mootai = mootai.clone(); std::thread::spawn(move || mootai.classify("p", &request(), &never())) };
    let first = classify(&mootai);
    assert!(eventually(|| mootai.requests_in_flight() == 1));
    let second = classify(&mootai);
    assert_eq!(first.join().unwrap().unwrap().scores, scores(0.5));
    assert_eq!(second.join().unwrap().unwrap().scores, scores(0.75));
    assert_eq!(mootai.child_launches(), 1);
}

/// Pull pacing: the load's answer reports the package running on the GPU with
/// one free GPU slot. The first classification takes it; the second waits,
/// unsent, until the first's answer frees the slot, then goes as request 3.
#[test]
fn a_request_waits_for_a_free_slot_on_its_models_chip() {
    let dir = scratch();
    let root = dir.path().to_path_buf();
    let slots = ChipSlotCount { neural_engine: 2, gpu: 1, cpu: 2 };
    let mut loaded = ack(1, "p");
    loaded.slots = Some(slots);
    loaded.load_state = Some(vec![ModelLoadStatus { model: "p".into(), state: ModelLoadState::Running,
        unit: Some(ModelComputeUnit::Gpu), reason: None }]);
    let mut answered = classified(2, 0.25);
    answered.slots = Some(slots);
    frames(&[loaded], &root, "ack.bin");
    frames(&[answered], &root, "two.bin");
    frames(&[classified(3, 0.25)], &root, "three.bin");
    let mootai = child(&format!(r#"next; /bin/cat "$0/ack.bin"; next; {HOLD}/bin/cat "$0/two.bin"; next; /bin/cat "$0/three.bin"; exec /bin/cat > /dev/null"#), &root);
    let _backend = mootai.backend(&descriptor("p"), None).unwrap();
    let classify = |mootai: &MootAIModelChild| { let mootai = mootai.clone(); std::thread::spawn(move || mootai.classify("p", &request(), &never())) };
    let first = classify(&mootai);
    assert!(eventually(|| root.join("held").exists()));
    let second = classify(&mootai);
    assert!(eventually(|| mootai.requests_waiting_for_slot() == 1));
    assert_eq!(mootai.requests_in_flight(), 1);
    std::fs::write(root.join("go"), b"").unwrap();
    first.join().unwrap().unwrap();
    second.join().unwrap().unwrap();
    assert_eq!(mootai.requests_in_flight(), 0);
}

/// A `noSlot` answer (the child's lane was full) is resent: the child answers
/// the classification (2) with `noSlot`, then the resend (3) with its result.
#[test]
fn a_no_slot_answer_is_resent() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    frames(&[WorkerResponse { error_code: Some("noSlot".into()), ..WorkerResponse::failure(2, "no free slot on the gpu") }],
        root, "full.bin");
    frames(&[classified(3, 0.25)], root, "three.bin");
    let mootai = child(r#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/full.bin"; next; /bin/cat "$0/three.bin"; exec /bin/cat > /dev/null"#, root);
    let mut backend = mootai.backend(&descriptor("p"), None).unwrap();
    assert_eq!(backend.classify(&request(), &never()).unwrap().scores, scores(0.25));
    assert_eq!(mootai.child_launches(), 1);
}

/// A model left waiting (the Neural Engine refused it) restarts the child with
/// that model GPU-first and resends the load: child 1 answers the load (1) as
/// waiting; child 2, started with `--gpu-first p-model`, answers the resend (2).
#[test]
fn a_waiting_answer_restarts_the_child_with_the_model_gpu_first() {
    let dir = scratch();
    let root = dir.path();
    let waiting = WorkerResponse { error_code: Some("waiting".into()), load_state: Some(vec![ModelLoadStatus {
        model: "p".into(), state: ModelLoadState::Waiting, unit: None,
        reason: Some("no ANE resources; restart mootai with --gpu-first \"p-model\"".into()) }]),
        ..WorkerResponse::failure(1, "the Neural Engine refused p") };
    frames(&[waiting], root, "waiting.bin");
    frames(&[ack(2, "p")], root, "ack.bin");
    let mootai = child(r#"echo "$@" >> "$0/arguments"; if [ "$1" = "--gpu-first" ]; then next; /bin/cat "$0/ack.bin"; exec /bin/cat > /dev/null; fi; next; /bin/cat "$0/waiting.bin"; exec /bin/cat > /dev/null"#, root);
    mootai.backend(&descriptor("p"), None).unwrap();
    assert_eq!(mootai.child_launches(), 2);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "\n--gpu-first p-model\n");
}

#[test]
fn an_identity_refusal_of_a_waiting_package_restarts_nothing() {
    let dir = scratch();
    let root = dir.path();
    let host = crate::ModelHost::new(crate::ModelHostLoaders::default());
    host.record_failure("p", &crate::ModelHostError::EngineRefused {
        model: "p".into(), reason: "no ANE resources".into() });
    let mut refused = descriptor("p");
    refused.supported_task_kinds = ["\u{212A}".into()].into();
    assert!(refused.validate_identity().is_err());
    let request = crate::protocol::WorkerRequest { protocol_version: 6,
        classifier_load: Some(crate::protocol::ClassifierLoad { descriptor: refused, judge_template_sha256: None }),
        ..crate::protocol::WorkerRequest::empty(1) };
    let response = crate::mootai_wire::decorate(crate::mootai_wire::answer(&request, &host), &host);
    assert_eq!(response.load_state.as_ref().unwrap().iter().find(|status| status.model == "p")
        .and_then(ModelLoadStatus::gpu_first_value).as_deref(), Some("p"));
    frames(&[response], root, "refused.bin");
    let mootai = child(r#"echo "$@" >> "$0/arguments"; next; /bin/cat "$0/refused.bin"; exec /bin/cat > /dev/null"#, root);
    let result = mootai.backend(&descriptor("p"), None).err();
    assert_eq!(mootai.child_launches(), 1);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "\n");
    assert_eq!(result, Some(MootAIFailure::Runtime(RuntimeFailure::UnsupportedPackage)));
}

#[test]
fn move_up_waits_for_in_flight_answers_and_returns_the_triggering_answer() {
    for error in [false, true] {
        let dir = scratch();
        let root = dir.path();
        frames(&[ack(1, "p")], root, "ack1.bin");
        let mut moving = if error { WorkerResponse::runtime_failure(2, &RuntimeFailure::ReservedMarker) } else { classified(2, 0.5) };
        moving.load_state = Some(vec![ModelLoadStatus { model: "p".into(), state: ModelLoadState::RunningLower,
            unit: Some(ModelComputeUnit::Gpu), reason: Some("compiled entry in place on neural-engine; moving up between requests".into()) }]);
        frames(&[moving], root, "two.bin");
        frames(&[classified(3, 0.75)], root, "three.bin");
        frames(&[ack(4, "p")], root, "ack4.bin");
        frames(&[classified(5, 0.25)], root, "five.bin");
        let script = format!(r#"echo "$@" >> "$0/arguments"; if [ -e "$0/started" ]; then next; /bin/cat "$0/ack4.bin"; next; /bin/cat "$0/five.bin"; exec /bin/cat > /dev/null; fi; /usr/bin/touch "$0/started"; next; /bin/cat "$0/ack1.bin"; next; next; /bin/cat "$0/two.bin"; {HOLD}/bin/cat "$0/three.bin"; exec /bin/cat > /dev/null"#);
        let mootai = child(&script, root);
        let _backend = mootai.backend(&descriptor("p"), None).unwrap();
        let classify = |child: &MootAIModelChild| { let child = child.clone(); std::thread::spawn(move || child.classify("p", &request(), &never())) };
        let first = classify(&mootai);
        assert!(eventually(|| mootai.requests_in_flight() == 1));
        let second = classify(&mootai);
        assert!(eventually(|| root.join("held").exists()));
        let answer = first.join().unwrap();
        if error { assert_eq!(answer.unwrap_err(), MootAIFailure::Runtime(RuntimeFailure::ReservedMarker)); }
        else { assert_eq!(answer.unwrap().scores, scores(0.5)); }
        assert_eq!(mootai.child_launches(), 1, "must not restart while a request is in flight");
        std::fs::write(root.join("go"), b"").unwrap();
        assert_eq!(second.join().unwrap().unwrap().scores, scores(0.75));
        assert_eq!(mootai.classify("p", &request(), &never()).unwrap().scores, scores(0.25));
        assert_eq!(mootai.child_launches(), 2);
        assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "\n\n");
    }
}

#[test]
fn move_up_to_engine_does_not_restart_gpu_first_child() {
    let dir = scratch();
    let root = dir.path();
    let waiting = WorkerResponse { error_code: Some("waiting".into()), load_state: Some(vec![ModelLoadStatus {
        model: "p".into(), state: ModelLoadState::Waiting, unit: None,
        reason: Some("no ANE resources; restart mootai with --gpu-first \"p-model\"".into()) }]),
        ..WorkerResponse::failure(1, "refused") };
    frames(&[waiting], root, "waiting.bin");
    frames(&[ack(2, "p")], root, "ack.bin");
    let mut moving = classified(3, 0.5);
    moving.load_state = Some(vec![ModelLoadStatus { model: "p".into(), state: ModelLoadState::RunningLower,
        unit: Some(ModelComputeUnit::Gpu), reason: Some("compiled entry in place on neural-engine; moving up between requests".into()) }]);
    frames(&[moving], root, "three.bin");
    frames(&[classified(4, 0.25)], root, "four.bin");
    let mootai = child(r#"echo "$@" >> "$0/arguments"; if [ "$1" = "--gpu-first" ]; then next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/three.bin"; next; /bin/cat "$0/four.bin"; exec /bin/cat > /dev/null; fi; next; /bin/cat "$0/waiting.bin"; exec /bin/cat > /dev/null"#, root);
    let mut backend = mootai.backend(&descriptor("p"), None).unwrap();
    assert_eq!(backend.classify(&request(), &never()).unwrap().scores, scores(0.5));
    assert_eq!(backend.classify(&request(), &never()).unwrap().scores, scores(0.25));
    assert_eq!(mootai.child_launches(), 2);
    assert_eq!(std::fs::read_to_string(root.join("arguments")).unwrap(), "\n--gpu-first p-model\n");
}

/// The request-count recycle: with `maximum_requests` 2, the load (1) and the
/// first classification (2) end the first child; the next classification
/// starts a fresh one, which loads the package again (3) and answers (4).
#[test]
fn a_child_is_recycled_after_its_maximum_answers() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack1.bin");
    frames(&[classified(2, 0.25)], root, "two.bin");
    frames(&[ack(3, "p")], root, "ack3.bin");
    frames(&[classified(4, 0.25)], root, "four.bin");
    let mootai = child_with(r#"if [ -e "$0/started" ]; then next; /bin/cat "$0/ack3.bin"; next; /bin/cat "$0/four.bin"; exec /bin/cat > /dev/null; fi; /usr/bin/touch "$0/started"; next; /bin/cat "$0/ack1.bin"; next; /bin/cat "$0/two.bin"; exec /bin/cat > /dev/null"#,
        root, MootAIChildLimits::new(0, 2), None, None);
    let mut backend = mootai.backend(&descriptor("p"), None).unwrap();
    backend.classify(&request(), &never()).unwrap();
    assert_eq!(mootai.child_launches(), 1);
    backend.classify(&request(), &never()).unwrap();
    assert_eq!(mootai.child_launches(), 2);
}

/// A child's refusal named on the wire reaches the caller as that
/// `RuntimeFailure`, so the finders map a reserved marker exactly as they do
/// in process, and the child stays.
#[test]
fn a_runtime_failure_the_child_names_reaches_the_caller_and_keeps_the_child() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    frames(&[WorkerResponse::runtime_failure(2, &RuntimeFailure::ReservedMarker)], root, "failure.bin");
    let mootai = child(r#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/failure.bin"; exec /bin/cat > /dev/null"#, root);
    let mut backend = mootai.backend(&descriptor("p"), None).unwrap();
    assert_eq!(backend.classify(&request(), &never()).unwrap_err(), RuntimeFailure::ReservedMarker);
    assert_eq!(mootai.child_launches(), 1);
    backend.unload();
}

/// LLMLingua's token scores run in the child as a `generate`: the child
/// answers the load (1) and the generation (2); a rendered input that is not
/// UTF-8 is refused before anything is written.
#[test]
fn a_generation_crosses_the_child_and_back_as_the_backends_own_output() {
    let dir = scratch();
    let root = dir.path();
    frames(&[ack(1, "p")], root, "ack.bin");
    frames(&[WorkerResponse::generation(2, GenerationOutput { text: r#"{"scores":[0.5]}"#.into(),
        stop_reason: "token-scores".into(), input_tokens: Some(2), output_tokens: None })], root, "generation.bin");
    let mootai = child(r#"next; /bin/cat "$0/ack.bin"; next; /bin/cat "$0/generation.bin"; exec /bin/cat > /dev/null"#, root);
    let mut backend = mootai.backend(&descriptor("p"), None).unwrap();
    let generate = |input: &[u8]| StructuredGenerationRequest { request_id: Uuid::new_v4(), rendered_input: input.to_vec(),
        maximum_output_tokens: 4, deadline_millis: now_millis() + 20_000 };
    let output = backend.generate(&generate(br#"{"ids":[1]}"#), &never()).unwrap();
    assert_eq!((output.bytes.as_slice(), output.stop_reason.as_str()), (&br#"{"scores":[0.5]}"#[..], "token-scores"));
    assert_eq!((output.input_tokens, output.output_tokens), (Some(2), None));
    assert_eq!(backend.generate(&generate(&[0xff]), &never()).unwrap_err(), RuntimeFailure::InferenceFailed);
    assert_eq!(mootai.child_launches(), 1);
    backend.unload();
}
