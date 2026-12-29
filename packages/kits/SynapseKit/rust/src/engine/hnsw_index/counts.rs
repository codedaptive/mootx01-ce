//! `HNSWIndex`: total and live node counts.

use super::*;

impl HNSWIndex {
    // MARK: - Observability

    /// Total node count (including tombstoned).
    pub fn total_count(&self) -> usize {
        self.nodes.len()
    }

    /// Live (non-tombstoned) node count.
    pub fn live_count(&self) -> usize {
        self.nodes.iter().filter(|n| !n.tombstoned).count()
    }
}
