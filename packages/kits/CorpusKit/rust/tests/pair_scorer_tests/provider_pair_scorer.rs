// codechi:test zit
// ProviderPairScorer: seam placement, span order across batches, batching, and the refused seam answers.
use std::sync::Arc;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairInference, PairScorer, ProviderPairScorer};

use super::support::*;

/// INTERFACE:4861-4864; Swift reportsTheSeamsPlacement.
#[test]
fn reports_the_seams_placement() {
    use corpus_kit::encoder::{ComputePlacement, PlacementUnit};
    struct Placed;
    impl PairInference for Placed {
        fn backend(&self) -> &str { "gpu" }
        fn logits(&self, _: &str, _: &[&str]) -> Result<Vec<f32>, EncoderError> { Ok(vec![]) }
        fn compute_placement(&self) -> Option<ComputePlacement> {
            Some(ComputePlacement::fallback(PlacementUnit::Gpu, "gpu", "busy"))
        }
    }
    let scorer = ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(Placed), 1);
    assert_eq!(scorer.compute_placement(), Some(ComputePlacement::fallback(PlacementUnit::Gpu, "gpu", "busy")));
    let plain = ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(FakePairInference::new()), 1);
    assert_eq!(plain.compute_placement(), None);
}

#[test]
fn one_logit_per_span_order_kept_across_batches_same_query() {
    let scorer =
        ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(FakePairInference::new()), 2);
    let spans = ["a", "bb", "ccc", "dddd", "eeeee"];
    assert_eq!(scorer.backend(), "fake");
    let logits = scorer.score("q", &spans).expect("score");
    assert_eq!(logits.len(), spans.len());
    let expected: Vec<f32> = spans.iter().map(|s| s.len() as f32 - 0.1).collect();
    assert_eq!(logits, expected);
}

#[test]
fn batches_are_chunked_with_the_same_query() {
    let seam = FakePairInference::new();
    let batches = Arc::clone(&seam.batches);
    let scorer = ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(seam), 2);
    scorer.score("q", &["a", "bb", "ccc", "dddd", "eeeee"]).expect("score");
    let seen = batches.lock().unwrap();
    let texts: Vec<Vec<String>> = seen.iter().map(|b| b.1.clone()).collect();
    assert_eq!(texts, vec![vec!["a", "bb"], vec!["ccc", "dddd"], vec!["eeeee"]]);
    assert!(seen.iter().all(|b| b.0 == "q"));
}

#[test]
fn empty_span_list_returns_empty_without_touching_the_seam() {
    let seam = FakePairInference { forced_count: Some(3), ..FakePairInference::new() };
    let scorer = ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(seam), 8);
    // A forced count of 3 would fail the count check if the seam were called.
    assert_eq!(scorer.score("q", &[]).expect("score"), Vec::<f32>::new());
}

#[test]
fn batch_size_below_one_acts_as_one() {
    let scorer =
        ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(FakePairInference::new()), 0);
    assert_eq!(scorer.batch_size(), 1);
}

#[test]
fn wrong_count_is_inference_failed() {
    let seam = FakePairInference { forced_count: Some(1), ..FakePairInference::new() };
    let scorer = ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(seam), 8);
    match scorer.score("q", &["a", "b"]) {
        Err(EncoderError::InferenceFailed(m)) => assert!(m.contains("1 logits for 2 pairs"), "{m}"),
        other => panic!("expected InferenceFailed, got {other:?}"),
    }
}

#[test]
fn non_finite_logit_is_inference_failed_and_names_the_pair() {
    let seam = FakePairInference { poison_index: Some(1), ..FakePairInference::new() };
    let scorer = ProviderPairScorer::new(CrossEncoderProfile::minilm_l6(), Box::new(seam), 8);
    match scorer.score("q", &["a", "b", "c"]) {
        Err(EncoderError::InferenceFailed(m)) => assert!(m.contains("non-finite logit at pair 1"), "{m}"),
        other => panic!("expected InferenceFailed, got {other:?}"),
    }
}
