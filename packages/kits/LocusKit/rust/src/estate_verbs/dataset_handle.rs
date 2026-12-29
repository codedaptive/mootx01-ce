use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Return all drawers with `content_kind() == ContentKind::Dataset` that
    /// reference `dataset_id`, in the `all_drawers` order: `eventTime`,
    /// `content`, then `id`, ascending.
    ///
    /// Performs a full-corpus scan because dataset handles are rare: every
    /// drawer is read and filtered by content kind, so the cost is linear in
    /// drawers. No targeted index exists.
    pub fn find_dataset_handles(
        &self,
        dataset_id: uuid::Uuid,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        let all = self.store.all_drawers()?;
        let handles = all
            .into_iter()
            .filter(|d| {
                if d.content_kind() != crate::drawer_operational::ContentKind::Dataset {
                    return false;
                }
                match crate::dataset_handle::DatasetHandleContent::decode(&d.content) {
                    Ok(h) => h.dataset_id == dataset_id,
                    Err(_) => false,
                }
            })
            .collect();
        Ok(handles)
    }

    /// Return the active dataset handle for `dataset_id`, or an error.
    ///
    /// - When no handle exists: returns `LocusKitError::DrawerNotFound`.
    /// - When all handles are in cluster B (Withdrawn, Superseded, etc.):
    ///   returns `LocusKitError::WithdrawnDatasetHandle`.
    /// - When an active (cluster A) handle exists: returns it.
    ///
    /// Withdrawal is a belief-state change, NOT a destructive erase. The
    /// backing dataset table is NOT dropped by this call. Use GLK `expunge`
    /// to erase both the handle and the table.
    pub fn resolve_active_dataset_handle(
        &self,
        dataset_id: uuid::Uuid,
    ) -> Result<crate::drawer::Drawer, LocusKitError> {
        // bit_field is re-exported from substrate_kernel; bitmap_ops only
        // shadows it locally and the re-export is private.
        use substrate_kernel::bit_field;
        let handles = self.find_dataset_handles(dataset_id)?;
        if handles.is_empty() {
            return Err(LocusKitError::DrawerNotFound {
                id: dataset_id.to_string(),
            });
        }
        // Search for a cluster-A (currently believed) non-tombstoned handle.
        // Bits 0–5 of adjective_bitmap encode the State raw value (cookbook §2.3).
        if let Some(active) = handles.iter().find(|d| {
            if d.tombstoned_at.is_some() {
                return false;
            }
            let state_raw = bit_field::extract_field(d.adjective_bitmap, 0, 6);
            let state = crate::adjectives::State::from_raw(state_raw);
            state.is_cluster_a()
        }) {
            return Ok(active.clone());
        }
        // All handles are withdrawn, superseded, expired, or tombstoned.
        Err(LocusKitError::WithdrawnDatasetHandle { dataset_id })
    }
}
