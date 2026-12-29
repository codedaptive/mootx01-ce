//! `DenseHit`: `Ord`, its own order.

use super::*;

impl Ord for DenseHit {
    fn cmp(&self, other: &Self) -> Ordering {
        // Primary: raw_distance ascending (smaller = closer).
        // Tiebreak: key ascending (this type's own order; see the module doc).
        self.raw_distance
            .cmp(&other.raw_distance)
            .then(self.key.cmp(&other.key))
    }
}
