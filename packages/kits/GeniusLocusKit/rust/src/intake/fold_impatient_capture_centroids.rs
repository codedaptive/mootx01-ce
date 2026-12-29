// intake/fold_impatient_capture_centroids.rs — the impatient capture's inline
// centroid fold, with retry on a lost commit.
use locus_kit::drawer::Drawer;

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// The impatient capture's inline centroid fold. The drawer row and its ingest are already
    /// committed, so a fenced commit lost to a concurrent fold (the Corpus drain worker folding
    /// another capture) is retried, and after the last lost attempt the drawer is left owed to
    /// the rebuild through the durable dirty marker, as `fold_committed_source_centroids` does
    /// for a committed mutation. Any other fold error is returned.
    pub(super) fn fold_impatient_capture_centroids(&self, handle: &EstateHandle,
        drawer: &Drawer) -> Result<(), crate::signal_read::SignalReadError> {
        let ids = [drawer.id.clone()];
        for attempt in 1..=Self::DERIVED_CENTROID_FOLD_ATTEMPTS {
            match self.fold_freshly_encoded_container_centroid_sources(handle, &ids, drawer.filed_at) {
                Err(crate::signal_read::SignalReadError::CentroidCommitLost)
                    if attempt < Self::DERIVED_CENTROID_FOLD_ATTEMPTS => {}
                Err(crate::signal_read::SignalReadError::CentroidCommitLost) =>
                    return self.mark_container_centroids_dirty(handle, drawer.filed_at),
                other => return other,
            }
        }
        Ok(())
    }
}
