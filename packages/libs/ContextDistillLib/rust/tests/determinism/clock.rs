// codechi:test zit
//! The compressor's clock: each scorer deadline is the caller's `now_millis` plus the
//! allowance.

use super::support::{keep_original, RecordingScorer};

use context_distill_lib::learned_evidence_compression::{
    compress, AttributedEvidenceBlock, CompressionRequest, CompressionStrategy,
    SCORER_DEADLINE_ALLOWANCE_MILLIS,
};

/// The compressor's provider deadline is the caller's `now_millis` plus the allowance.
#[test]
fn compressor_deadline_is_supplied_now_plus_allowance() {
    assert_eq!(SCORER_DEADLINE_ALLOWANCE_MILLIS, 30_000);
    let block = AttributedEvidenceBlock::new(
        "determinism-source",
        "rev-1",
        "alpha beta gamma delta epsilon zeta eta theta iota kappa",
        "determinism",
        vec![],
    );
    let request = CompressionRequest::new(
        vec![block],
        CompressionStrategy::LearnedPreferred,
        3,
        "whitespace-test-v1",
        100,
    );
    let scorer = RecordingScorer::default();
    let now_millis: i64 = 1_700_000_000_000;

    let first = compress(&request, Some(&scorer), now_millis, keep_original);
    let calls = scorer.take_calls();
    assert!(calls.iter().any(|call| call.method == "score_llmlingua"));
    assert!(calls.iter().any(|call| call.method == "score"));
    assert!(
        calls
            .iter()
            .all(|call| call.deadline_millis == now_millis + 30_000),
        "{calls:?}"
    );
    assert_eq!(first.strategy_applied, CompressionStrategy::LearnedPreferred);

    let second = compress(&request, Some(&scorer), now_millis, keep_original);
    assert_eq!(first, second);
    assert_eq!(scorer.take_calls(), calls);

    // A later clock moves the deadline with it. The value comes from the caller, not
    // from a constant baked into the compressor.
    let later_now_millis = 1_800_000_000_000;
    let later_result = compress(&request, Some(&scorer), later_now_millis, keep_original);
    let later = scorer.take_calls();
    assert!(later.iter().any(|call| call.method == "score_llmlingua"));
    assert!(later.iter().any(|call| call.method == "score"));
    assert!(
        later
            .iter()
            .all(|call| call.deadline_millis == later_now_millis + 30_000),
        "{later:?}"
    );
    assert_eq!(
        later_result.strategy_applied,
        CompressionStrategy::LearnedPreferred
    );
}
