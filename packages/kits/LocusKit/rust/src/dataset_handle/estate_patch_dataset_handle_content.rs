use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Overwrite the `content` column of a dataset handle drawer with a new
    /// JSON string at the caller's instant `now` (epoch milliseconds).
    ///
    /// Used by `patch_dataset_handle_signatures_at` to persist table and
    /// column signatures into the stored `DatasetHandleContent` JSON without
    /// re-running `capture_dataset_handle`.
    ///
    /// Writes through `DrawerStore::update_dataset_content`: one serializable
    /// source transaction that clears the content-derived bits and columns in
    /// the same UPDATE, with `now` passed to the source-mutation observer. No
    /// audit event is appended; no supersession cascade fires. Signature
    /// computation is a deterministic annotation — writing the same content
    /// twice produces the same JSON, so the operation is idempotent.
    ///
    /// - Returns `()` on success.
    /// - Errors:
    ///   - `LocusKitError::DrawerNotFound` when `drawer_id` does not exist
    ///     (update affected zero rows).
    ///   - `LocusKitError::DatabaseUnavailable` from a store without the write.
    ///   - `LocusKitError::Storage` carrying the `StorageError` from the
    ///     transaction.
    pub fn patch_dataset_handle_content(
        &self,
        drawer_id: &str,
        content: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        if self.store.update_dataset_content(drawer_id, content, now)? == 0 {
            return Err(LocusKitError::DrawerNotFound {
                id: drawer_id.to_string(),
            });
        }
        Ok(())
    }
}
