//! `VectorMatch`: `Ord`, a local comparator.

use super::VectorMatch;

impl Ord for VectorMatch {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Primary: distance ascending. Tiebreak: item_id ascending. This is
        // a local comparator, not the store's result order: `find_nearest`
        // returns matches in the engines' (distance, vec_hash, key) order
        // (SPEC B-6), which can differ from item_id order on ties.
        self.distance
            .cmp(&other.distance)
            .then(self.item_id.cmp(&other.item_id))
    }
}
