#[path = "resident_tiny_engine_test_support.rs"]
mod support;
use support::engine;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::ResidentAdapterChoice;

#[test]
fn generate_refuses_unavailable_adapter() {
    for (installed, template, expected) in [(true, "missing", "no adapter for missing"), (false, "contact", "adapter contact-v1 not installed")] {
        let (mut engine, calls, _) = engine(installed);
        assert_eq!(engine.generate("a b c", template, None, None), Err(FactExtractionError::Unavailable(expected.into())));
        assert!(calls.lock().unwrap().is_empty());
    }
}

#[test]
fn generate_binds_request_and_shapes_inputs() {
    for (deadline, expected_deadline) in [(None, i64::MAX), (Some(i64::MAX - 1), i64::MAX - 1)] {
        let (mut engine, calls, _) = engine(true);
        assert_eq!(engine.generate("a b c", "contact", None, deadline).unwrap(), "{ \"x\":1}");
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert!(calls.iter().all(|call| call.adapter == ResidentAdapterChoice::Named));
        let prefill = &calls[0];
        assert_eq!(prefill.kind, "prefill");
        assert_eq!(prefill.request.adapter_id, "contact-v1");
        assert_eq!(prefill.request.rendered_input, b"a b c");
        assert_eq!(prefill.request.maximum_output_tokens, 2);
        assert_eq!(prefill.request.deadline_millis, expected_deadline);
        assert_eq!(prefill.ids, [1, 2, 3, 0]);
        assert_eq!(prefill.mask, [1, 1, 1, 0]);
        assert_eq!(prefill.position, 2);
        let decode = &calls[1];
        assert_eq!(decode.kind, "decode");
        assert_eq!(decode.request, prefill.request);
        assert_eq!(decode.ids, [5]);
        assert_eq!(decode.mask, [1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(decode.position, 3);
    }
}

#[test]
fn generate_serves_base_on_zero_path() {
    let (mut engine, calls, _) = engine(false);
    assert_eq!(engine.generate("a b c", "plain", None, None), Ok("{ \"x\":1}".into()));
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|call| call.adapter == ResidentAdapterChoice::Zero));
    assert_eq!(calls[0].kind, "prefill");
    assert_eq!(calls[0].request.adapter_id, "zero");
}

#[test]
fn generate_zero_skips_adapter_choice() {
    let (mut engine, calls, _) = engine(false);
    assert_eq!(engine.generate_zero("a b c", None, None).unwrap(), "{ \"x\":1}");
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|call| call.adapter == ResidentAdapterChoice::Zero));
    let prefill = &calls[0];
    assert_eq!(prefill.kind, "prefill");
    assert_eq!(prefill.request.adapter_id, "zero");
    assert_eq!(prefill.request.rendered_input, b"a b c");
    assert_eq!(prefill.request.maximum_output_tokens, 2);
    assert_eq!(prefill.request.deadline_millis, i64::MAX);
    assert_eq!(prefill.ids, [1, 2, 3, 0]);
    assert_eq!(prefill.mask, [1, 1, 1, 0]);
    assert_eq!(prefill.position, 2);
    let decode = &calls[1];
    assert_eq!(decode.kind, "decode");
    assert_eq!(decode.request, prefill.request);
    assert_eq!(decode.ids, [5]);
    assert_eq!(decode.mask, [1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(decode.position, 3);
}

#[test]
fn generate_rejects_prompt_past_prefill_shape() {
    let (mut engine, calls, _) = engine(true);
    assert_eq!(engine.generate("a b c d a", "contact", None, None),
        Err(FactExtractionError::NeedsSubdivision("prompt exceeds the fixed prefill shape".into())));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn generate_reuses_prefix_only_for_same_adapter() {
    let (mut engine, calls, _) = engine(true);
    for (prompt, template) in [("a b c d", "contact"), ("a b c a", "contact"), ("a b c b", "other")] {
        assert_eq!(engine.generate(prompt, template, None, None).unwrap(), "{ \"x\":1}");
    }
    assert_eq!(engine.generate_zero("a b c d", None, None).unwrap(), "{ \"x\":1}");
    assert_eq!(engine.generate_zero("a b c a", None, None).unwrap(), "{ \"x\":1}");
    assert_eq!(engine.generate("a b c b", "zero", None, None).unwrap(), "{ \"x\":1}");
    assert_eq!(engine.generate("a b c d", "other", None, None).unwrap(), "{ \"x\":1}");
    let calls = calls.lock().unwrap();
    assert_eq!(&calls.iter().map(|call| call.kind).collect::<Vec<_>>()[..6], ["prefill", "decode", "decode", "decode", "prefill", "decode"]);
    assert_eq!(&calls.iter().map(|call| call.kind).collect::<Vec<_>>()[6..], ["prefill", "decode", "decode", "decode", "prefill", "decode", "prefill", "decode"]);
    assert!(calls[6..10].iter().all(|call| call.adapter == ResidentAdapterChoice::Zero));
    assert!(calls[10..].iter().all(|call| call.adapter == ResidentAdapterChoice::Named));
    assert_eq!(calls[6].request.adapter_id, "zero");
    assert_eq!(calls[10].request.adapter_id, "zero");
    assert_eq!(calls[12].request.adapter_id, "other-v1");
    assert_eq!(calls[2].ids, [1]);
    assert_eq!(calls[2].position, 3);
    assert_eq!(calls[4].request.adapter_id, "other-v1");
    assert_ne!(calls[0].request.request_id, calls[2].request.request_id);
    assert_ne!(calls[2].request.request_id, calls[4].request.request_id);
}

#[test]
fn generate_prefills_again_after_failed_step() {
    for message in ["decode failed", "NuExtract resident step returned no logits"] {
        let (mut engine, calls, fail_decode) = engine(true);
        *fail_decode.lock().unwrap() = Some(FactExtractionError::InferenceFailed(message.into()));
        assert_eq!(engine.generate("a b c d", "contact", None, None),
            Err(FactExtractionError::InferenceFailed(message.into())), "{message}");
        assert_eq!(engine.generate("a b c a", "contact", None, None).unwrap(), "{ \"x\":1}", "{message}");
        let calls = calls.lock().unwrap();
        assert_eq!(calls.iter().map(|call| call.kind).collect::<Vec<_>>(), ["prefill", "decode", "prefill", "decode"], "{message}");
        assert_eq!(calls[2].ids, [1, 2, 3, 1], "{message}");
        assert_eq!(calls[2].request.adapter_id, "contact-v1", "{message}");
    }
}
