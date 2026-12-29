use super::ProposalConfidenceBucket;
use std::cmp::Ordering;

impl PartialOrd for ProposalConfidenceBucket {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
