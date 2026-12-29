use super::*;

impl Ord for KGConfidenceBand {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw_value().cmp(&other.raw_value())
    }
}
