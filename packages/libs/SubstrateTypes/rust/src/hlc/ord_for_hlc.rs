use std::cmp::Ordering;

use super::HLC;

impl Ord for HLC {
    fn cmp(&self, other: &Self) -> Ordering {
        self.physical_time.cmp(&other.physical_time)
            .then(self.logical_count.cmp(&other.logical_count))
            .then(self.node_id.cmp(&other.node_id))
    }
}
