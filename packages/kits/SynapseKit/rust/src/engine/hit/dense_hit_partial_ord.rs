//! `DenseHit`: `PartialOrd`, the total `Ord`.

use super::*;

impl PartialOrd for DenseHit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
