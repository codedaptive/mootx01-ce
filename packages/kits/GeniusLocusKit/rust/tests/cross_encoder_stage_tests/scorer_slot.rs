// codechi:test zit
// Closing an estate drops its pair-scorer slot.

use super::support::{empty_estate, FakePairScorer};

#[test]
fn close_drops_the_scorer_slot() {
    let (mut coord, h) = empty_estate();
    let (scorer, _) = FakePairScorer::new("none", false);
    coord.register_pair_scorer(&h, scorer);
    assert!(coord.is_pair_scorer_registered(&h));
    coord.close(&h).unwrap();
    assert!(!coord.is_pair_scorer_registered(&h));
}
