//! `VectorMatch`: `PartialOrd`, the total `Ord`.

use super::VectorMatch;

impl PartialOrd for VectorMatch {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
