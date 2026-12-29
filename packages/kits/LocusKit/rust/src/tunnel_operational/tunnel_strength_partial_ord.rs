use super::TunnelStrength;
use std::cmp::Ordering;

impl PartialOrd for TunnelStrength {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
