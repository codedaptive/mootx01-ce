use super::TunnelStrength;
use std::cmp::Ordering;

impl Ord for TunnelStrength {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw_value().cmp(&other.raw_value())
    }
}
