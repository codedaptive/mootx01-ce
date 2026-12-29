// codechi:test zut
use corpus_kit::encoder::{CrossEncoderProfile, PairScorer, ProviderPairScorer};
use super::support::DeadReasonPairInference;

#[test]
fn provider_pair_scorer_forwards_dead_reason() {
    for (reason, expected) in [(None, None), (Some("m: dead since X".to_string()), Some("m: dead since X"))] {
        let scorer = ProviderPairScorer::new(
            CrossEncoderProfile::minilm_l6(), Box::new(DeadReasonPairInference(reason)), 1,
        );
        assert_eq!(scorer.dead_reason().as_deref(), expected);
    }
}
