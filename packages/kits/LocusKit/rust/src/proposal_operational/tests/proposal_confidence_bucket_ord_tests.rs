// codechi:test zut
use super::*;

#[test]
fn confidence_bucket_ordering_matches_raw_values() {
    assert!(ProposalConfidenceBucket::Null < ProposalConfidenceBucket::Low);
    assert!(ProposalConfidenceBucket::Low < ProposalConfidenceBucket::Medium);
    assert!(ProposalConfidenceBucket::Medium < ProposalConfidenceBucket::High);
    assert!(ProposalConfidenceBucket::High < ProposalConfidenceBucket::Verified);
}
