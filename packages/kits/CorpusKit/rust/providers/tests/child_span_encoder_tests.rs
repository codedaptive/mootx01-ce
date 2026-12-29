// codechi:test zut
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit, SpanEncoder};
use corpus_kit_providers::{ChildPairScorer, ChildSpanEncoder};
use corpus_kit::encoder::PairScorer;
use model_runtime_kit::mootai_child::MootAIFailure;
use model_runtime_kit::protocol::{EncodeRequest, WorkerRequest};
use model_runtime_kit::{HostedTextKind, ModelComputeUnit, ModelLoadState, RuntimeFailure};
use crate::child_encoder_fake_channel::{profile, response, spec, status, Call, FakeChannel};

#[test]
fn child_span_encoder_sends_encode() {
    for (name, unit, start_unit, kind, texts, vectors) in [
        ("query", PlacementUnit::Gpu, ModelComputeUnit::Gpu, HostedTextKind::Query, vec!["raw query"],
            vec![vec![1.0, 2.0, 3.0]]),
        ("spans", PlacementUnit::NeuralEngine, ModelComputeUnit::NeuralEngine, HostedTextKind::Span,
            vec!["one", "two"], vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]),
        ("empty", PlacementUnit::Gpu, ModelComputeUnit::Gpu, HostedTextKind::Span, vec![], vec![]),
    ] {
        let channel = Arc::new(FakeChannel::new(vec![Ok(response(Some(vectors.clone()), None, None))]));
        let encoder = ChildSpanEncoder::new(spec(), PathBuf::from("/model"), unit, channel.clone());
        assert_eq!(encoder.model_directory(), PathBuf::from("/model"), "{name}");
        assert_eq!(encoder.compute_unit(), unit, "{name}");
        let result = if kind == HostedTextKind::Query { vec![encoder.encode_query(texts[0]).unwrap()] }
            else { encoder.encode_spans(&texts).unwrap() };
        assert_eq!(result, vectors, "{name}");
        let expected = if texts.is_empty() { vec![] } else { vec![
            Call::Span(PathBuf::from("/model")),
            Call::Exchange { model: Some("m".into()), start_unit: Some(start_unit), package_id: None,
                timeout: Duration::ZERO, answers_work: false, request: WorkerRequest { encode: Some(EncodeRequest { model: "m".into(),
                    text_kind: kind, texts: texts.iter().map(|s| s.to_string()).collect() }), ..WorkerRequest::empty(7) } },
        ] };
        assert_eq!(*channel.calls.lock().unwrap(), expected, "{name}");
    }
}

#[test]
fn child_span_encoder_checks_answer_shape() {
    for (name, vectors, expected) in [
        ("missing", None, "m: mootai answered no encoding"),
        ("too few", Some(vec![vec![1.0, 2.0, 3.0]]), "m: mootai answered 1 vectors for 2 texts"),
        ("too many", Some(vec![vec![1.0, 2.0, 3.0]; 3]), "m: mootai answered 3 vectors for 2 texts"),
        ("wrong dimension", Some(vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0]]),
            "m: mootai answered a vector of 2 floats, expected 3"),
    ] {
        let channel = Arc::new(FakeChannel::new(vec![Ok(response(vectors, None, None))]));
        let encoder = ChildSpanEncoder::new(spec(), "/model".into(), PlacementUnit::Cpu, channel);
        match encoder.encode_spans(&["one", "two"]) {
            Err(EncoderError::InferenceFailed(reason)) => assert_eq!(reason, expected, "{name}"),
            other => panic!("{name}: unexpected {other:?}"),
        }
    }
}

#[test]
fn child_encoder_maps_child_failures() {
    let rows = [
        ("waiting", MootAIFailure::Answered { code: Some("waiting".into()), message: "busy".into() }, "refused", "busy"),
        ("model off", MootAIFailure::Answered { code: Some("modelOff".into()), message: "off".into() }, "unavailable", "m: off"),
        ("unavailable answer", MootAIFailure::Answered { code: Some("unavailable".into()), message: "missing".into() }, "unavailable", "m: missing"),
        ("cannot start", MootAIFailure::Unavailable("no child".into()), "unavailable", "m: no child"),
        ("previous child", MootAIFailure::PreviousChildNotExited { process_id: 42, waited_seconds: 1.0 }, "unavailable",
            "m: mootai: the previous child 42 has not exited 1.0 s after its kill"),
        ("breaker", MootAIFailure::Runtime(RuntimeFailure::UnavailableBackend), "unavailable",
            "m: the breaker of the model's mootai child is open"),
        ("other code", MootAIFailure::Answered { code: Some("broken".into()), message: "bad".into() }, "inference", "bad"),
        ("no code", MootAIFailure::Answered { code: None, message: "bad".into() }, "inference", "bad"),
        ("dead answer", MootAIFailure::Answered { code: Some("dead".into()), message: "dead model".into() }, "inference",
            "dead model"),
        ("dead child", MootAIFailure::InferenceFailed("mootai child died twice on one request: dead model".into()), "inference",
            "mootai child died twice on one request: dead model"),
        ("malformed", MootAIFailure::MalformedResponse("bad frame".into()), "inference", "bad frame"),
        ("watchdog kill", MootAIFailure::TimedOut("deadline".into()), "inference", "deadline"),
        ("runtime deadline", MootAIFailure::Runtime(RuntimeFailure::DeadlineExceeded), "inference", "deadlineExceeded"),
    ];
    for (name, failure, expected, message) in rows {
        let channel = Arc::new(FakeChannel::new(vec![Err(failure)]));
        let encoder = ChildSpanEncoder::new(spec(), "/model".into(), PlacementUnit::Cpu, channel);
        match (expected, encoder.encode_query("q")) {
            ("refused", Err(EncoderError::EngineRefused(reason))) => assert_eq!(reason, message, "{name}"),
            ("unavailable", Err(EncoderError::ModelUnavailable(reason))) => assert_eq!(reason, message, "{name}"),
            ("inference", Err(EncoderError::InferenceFailed(reason))) => assert_eq!(reason, message, "{name}"),
            (_, other) => panic!("{name}: unexpected {other:?}"),
        }
    }
}

#[test]
fn child_encoder_placement_follows_load_state() {
    use ModelComputeUnit::{Cpu, Gpu, NeuralEngine};
    use ModelLoadState::{Off, Running, RunningLower, Waiting};
    let rows = [
        ("absent", None, None),
        ("other model", Some(vec![status("other", Running, Some(Gpu), None)]), None),
        ("waiting", Some(vec![status("m", Waiting, None, Some("busy"))]), None),
        ("off", Some(vec![status("m", Off, None, Some("off"))]), None),
        ("waiting on a unit", Some(vec![status("m", Waiting, Some(Gpu), None)]), None),
        ("off on a unit", Some(vec![status("m", Off, Some(Gpu), None)]), None),
        ("engine", Some(vec![status("m", Running, Some(NeuralEngine), None)]), Some((PlacementUnit::NeuralEngine, None))),
        ("gpu", Some(vec![status("m", Running, Some(Gpu), None)]), Some((PlacementUnit::Gpu, None))),
        ("lower", Some(vec![status("m", RunningLower, Some(Cpu), Some("refused"))]), Some((PlacementUnit::Cpu, Some("refused")))),
        ("lower without reason", Some(vec![status("m", RunningLower, Some(Gpu), None)]), Some((PlacementUnit::Gpu, None))),
        ("first matching", Some(vec![status("other", Running, Some(Cpu), None), status("m", Running, Some(Gpu), None), status("m", Running, Some(Cpu), None)]), Some((PlacementUnit::Gpu, None))),
    ];
    for (name, states, expected) in rows {
        let expected = expected.map(|(unit, reason)| ComputePlacement { unit,
            fallback_reason: reason.map(str::to_owned), provider: "mootai".into() });
        for kind in ["encode", "score"] {
            let channel = Arc::new(FakeChannel::new(vec![Ok(response(Some(vec![vec![1.0, 2.0, 3.0]]), Some(vec![1.0]), states.clone())),
                Err(MootAIFailure::TimedOut("kill".into()))]));
            let encoder = ChildSpanEncoder::new(spec(), "/model".into(), PlacementUnit::Cpu, channel.clone());
            let scorer = ChildPairScorer::new(profile(), "/model".into(), PlacementUnit::Cpu, channel);
            let (placement, run): (&dyn Fn() -> Option<ComputePlacement>, &dyn Fn() -> bool) = if kind == "encode" {
                (&|| encoder.compute_placement(), &|| encoder.encode_query("q").is_ok())
            } else {
                (&|| scorer.compute_placement(), &|| scorer.score("q", &["p"]).is_ok())
            };
            assert_eq!(placement(), None, "{name} {kind}");
            assert!(run(), "{name} {kind}");
            assert_eq!(placement(), expected, "{name} {kind}");
            assert!(!run(), "{name} {kind}");
            assert_eq!(placement(), None, "{name} {kind}");
        }
    }
}
