//! `VectorRecordKey`: `Ord`, lexicographic over its four fields.

use super::VectorRecordKey;
use std::cmp::Ordering;

impl Ord for VectorRecordKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.item_id
            .cmp(&other.item_id)
            .then(self.vector_index.cmp(&other.vector_index))
            .then(self.model_id.cmp(&other.model_id))
            .then(self.model_version.cmp(&other.model_version))
    }
}
