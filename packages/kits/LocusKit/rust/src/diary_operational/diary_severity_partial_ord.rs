use super::DiarySeverity;
use std::cmp::Ordering;

impl PartialOrd for DiarySeverity {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
