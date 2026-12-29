use super::ProposalConfidenceBucket;
use std::cmp::Ordering;

impl Ord for ProposalConfidenceBucket {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw_value().cmp(&other.raw_value())
    }
}
