use super::*;

impl PartialOrd for KGConfidenceBand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
