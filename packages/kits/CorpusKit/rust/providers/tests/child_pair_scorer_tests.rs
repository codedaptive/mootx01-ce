// codechi:test zut
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use corpus_kit::encoder::{EncoderError, PairScorer, PlacementUnit};
use corpus_kit_providers::ChildPairScorer;
use model_runtime_kit::protocol::{ScoreRequest, WorkerRequest};
use model_runtime_kit::ModelComputeUnit;
use crate::child_encoder_fake_channel::{profile, response, Call, FakeChannel};

#[test]
fn child_pair_scorer_sends_score() {
    for (name, unit, start_unit, spans, scores) in [
        ("two passages", PlacementUnit::Gpu, ModelComputeUnit::Gpu, vec!["first", "second"], vec![0.75, -0.5]),
        ("cpu lane", PlacementUnit::Cpu, ModelComputeUnit::Cpu, vec!["only"], vec![0.25]),
        ("empty", PlacementUnit::Gpu, ModelComputeUnit::Gpu, vec![], vec![]),
    ] {
        let channel = Arc::new(FakeChannel::new(vec![Ok(response(None, Some(scores.clone()), None))]));
        let scorer = ChildPairScorer::new(profile(), "/model".into(), unit, channel.clone());
        assert_eq!(scorer.backend(), "mootai", "{name}");
        assert_eq!(scorer.score("raw query", &spans).unwrap(), scores, "{name}");
        let expected = if spans.is_empty() { vec![] } else { vec![
            Call::Pair(PathBuf::from("/model")),
            Call::Exchange { model: Some("m".into()), start_unit: Some(start_unit), package_id: None,
                timeout: Duration::ZERO, answers_work: false, request: WorkerRequest { score: Some(ScoreRequest {
                    model: "m".into(), query: "raw query".into(),
                    passages: spans.iter().map(|s| s.to_string()).collect() }), ..WorkerRequest::empty(7) } },
        ] };
        assert_eq!(*channel.calls.lock().unwrap(), expected, "{name}");
    }
}

#[test]
fn child_pair_scorer_checks_answer_shape() {
    for (name, scores, expected) in [
        ("missing", None, "m: mootai answered no scoring"),
        ("too few", Some(vec![0.5]), "m: mootai answered 1 scores for 2 passages"),
        ("too many", Some(vec![0.5, 0.1, 0.2]), "m: mootai answered 3 scores for 2 passages"),
        ("nan", Some(vec![0.5, f32::NAN]), "m: mootai answered a non-finite score"),
        ("positive infinity", Some(vec![f32::INFINITY, 0.5]), "m: mootai answered a non-finite score"),
        ("negative infinity", Some(vec![0.5, f32::NEG_INFINITY]), "m: mootai answered a non-finite score"),
    ] {
        let channel = Arc::new(FakeChannel::new(vec![Ok(response(None, scores, None))]));
        let scorer = ChildPairScorer::new(profile(), "/model".into(), PlacementUnit::Cpu, channel);
        match scorer.score("q", &["a", "b"]) {
            Err(EncoderError::InferenceFailed(reason)) => assert_eq!(reason, expected, "{name}"),
            other => panic!("{name}: unexpected {other:?}"),
        }
    }
}
