// centroid_arctic/centroid_folds.rs — the coordinator's container-centroid folds: by prefix, keyed, removal,
// and the Corpus worker callback.

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use super::ContainerBuildReport;

impl EstateCoordinator {
    /// Fold after completed vector writes; member rows retain prior ancestry and value fingerprints.
    ///
    /// Reads every member row of each source by prefix to find the containers that already hold
    /// it, which a moved or re-parented drawer needs: its old containers are not derivable from its
    /// current ancestry. The cost is the batch and its memberships, never the size of a container.
    /// A batch of newly encoded sources uses `fold_freshly_encoded_container_centroid_sources`.
    pub fn fold_container_centroid_sources(&self, handle: &EstateHandle, source_ids: &[String], now_millis: i64) -> Result<(), SignalReadError> {
        self.update_lane_centroids(handle, source_ids, false, false, false, now_millis).map(|_| ())
    }
    /// Fold sources that were just encoded under their current content and placement: a new
    /// capture, a batch of newly encoded drawers, or a re-encode after `remove_container_centroid_sources`.
    /// Such a source can only sit in the containers its ancestry and lanes name now, so only those
    /// lane rows and member rows are read, by key; the cost is proportional to the batch.
    pub fn fold_freshly_encoded_container_centroid_sources(&self, handle: &EstateHandle, source_ids: &[String], now_millis: i64) -> Result<(), SignalReadError> {
        self.update_lane_centroids(handle, source_ids, false, false, true, now_millis).map(|_| ())
    }
    pub fn remove_container_centroid_sources(&self, handle: &EstateHandle, source_ids: &[String], now_millis: i64) -> Result<(), SignalReadError> {
        self.update_lane_centroids(handle, source_ids, true, false, false, now_millis).map(|_| ())
    }
    /// The three folds above share this path. A stale handle (closed or never opened) fails with
    /// `Underlying` carrying `EstateNotOpen`'s text before any resource is built, so the dirty mark below
    /// is never reached for it and no queue is mounted.
    fn update_lane_centroids(&self, handle: &EstateHandle, source_ids: &[String], removing: bool, rebuild: bool, keyed: bool, now_millis: i64) -> Result<ContainerBuildReport, SignalReadError> {
        self.estate_for(handle).map_err(signal_underlying)?;
        let resources = self.centroid_resources(handle)?;
        let result = resources.update_lane_centroids(handle, source_ids, removing, rebuild, keyed, now_millis, None, None);
        if result.is_err() { let _ = resources.mark_container_centroids_dirty(handle, now_millis); }
        result
    }
    /// A Corpus worker callback that never locks/re-enters EstateCoordinator. It folds drawers the
    /// worker just encoded, so it reads only the lane checkpoints the batch touches (keyed).
    pub fn container_centroid_fold_callback(&self, handle: &EstateHandle) -> Result<std::sync::Arc<dyn Fn(&[String], i64) -> Result<(), String> + Send + Sync>, SignalReadError> {
        let resources = self.centroid_resources(handle)?;
        let handle = *handle;
        Ok(std::sync::Arc::new(move |ids, now| {
            let result = resources.update_lane_centroids(&handle, ids, false, false, true, now, None, None);
            if result.is_err() { let _ = resources.mark_container_centroids_dirty(&handle, now); }
            result.map(|_| ()).map_err(|e| e.to_string())
        }))
    }
}
