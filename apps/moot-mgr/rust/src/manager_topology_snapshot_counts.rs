//! `MootManager::topology_snapshot_counts`: one estate's topology snapshot counts from the
//! stats store. Twin of Swift `MootManager+TopologySnapshotCounts.swift`.

use super::MootManager;
use crate::topology_snapshot_counts::TopologySnapshotCounts;

impl MootManager {
    /// The counts of the latest topology snapshot stored for `estate`. The governor keys
    /// snapshot rows by the uppercase hyphenated UUID, so the lookup uses the
    /// ASCII-uppercase of `estate`. `None` when the store is not open, the read fails, no
    /// snapshot exists, or the snapshot is pending or undecodable.
    pub fn topology_snapshot_counts(&self, estate: &str) -> Option<TopologySnapshotCounts> {
        let data = self
            .stats_store()
            .ok()?
            .latest_topology_snapshot(Some(&estate.to_ascii_uppercase()))
            .ok()??;
        TopologySnapshotCounts::read(data.as_bytes())
    }
}
