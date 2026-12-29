//! `VectorRecordKey`: `PartialOrd`, the total `Ord`.

use super::VectorRecordKey;
use std::cmp::Ordering;

impl PartialOrd for VectorRecordKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
