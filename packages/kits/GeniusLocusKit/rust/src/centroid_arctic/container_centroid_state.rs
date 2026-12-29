// centroid_arctic/container_centroid_state.rs — the container-centroid refresh marker: dirty, born empty, owed,
// and settled.

use substrate_types::hlc::HLC;

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use super::checkpoint_keys::{refresh_id, refresh_stream};

impl EstateCoordinator {
    pub fn mark_container_centroids_dirty(&self, handle: &EstateHandle,
        now_millis: i64) -> Result<(), SignalReadError> {
        let checkpoints = self.fact_checkpoints(handle)
            .map_err(signal_underlying)?;
        crate::mark_container_centroids_dirty::mark_container_centroids_dirty(&checkpoints, now_millis,
            &self.centroid_dirty_marker_rivals_for_tests)
    }

    /// An estate that holds no drawer when its substores are wired was born empty: every source it
    /// will ever hold arrives through a keyed fold (a span batch, the encode rider), so it owes no
    /// full rebuild. Writes the clean token when no token exists yet; an estate with drawers and no
    /// token (built before centroids, or upgraded) stays owed.
    pub(crate) fn note_container_centroids_born_empty(&self, handle: &EstateHandle, now_millis: i64) -> Result<(), SignalReadError> {
        let checkpoints = self.fact_checkpoints(handle)
            .map_err(signal_underlying)?;
        if checkpoints.read(&refresh_id(), &refresh_stream())
            .map_err(signal_underlying)?.is_some() { return Ok(()); }
        if self.estate_for(handle).map_err(signal_underlying)?.count_drawer_rows().map_err(signal_underlying)? > 0 { return Ok(()); }
        checkpoints.compare_and_swap(&refresh_id(), &refresh_stream(), None, b"clean",
            HLC { physical_time: now_millis, logical_count: 0, node_id: 0 })
            .map_err(signal_underlying)?;
        Ok(())
    }

    pub fn container_centroids_owed(&self, handle: &EstateHandle) -> Result<bool, SignalReadError> {
        let checkpoints = self.fact_checkpoints(handle)
            .map_err(signal_underlying)?;
        let state = checkpoints.read(&refresh_id(), &refresh_stream())
            .map_err(signal_underlying)?;
        Ok(state.as_deref() != Some(&b"clean"[..]))
    }

    pub fn settle_container_centroids(&self, handle: &EstateHandle,
        now_millis: i64) -> Result<bool, SignalReadError> {
        if self.vector_store_for(handle).is_none() {
            return Ok(false);
        }
        let checkpoints = self.fact_checkpoints(handle)
            .map_err(signal_underlying)?;
        let old = checkpoints.read(&refresh_id(), &refresh_stream())
            .map_err(signal_underlying)?;
        if old.as_deref() == Some(&b"clean"[..]) { return Ok(false); }
        self.rebuild_container_centroids(handle, now_millis / 1000, 10_000_000)?;
        checkpoints.compare_and_swap(&refresh_id(), &refresh_stream(), old.as_deref(), b"clean",
            HLC { physical_time: now_millis, logical_count: 0, node_id: 0 })
            .map_err(signal_underlying)
    }
}
