//! `EstateCoordinator::compute_dataset_signatures_at`: Patch the fixed dataset signatures through
//! the mounted estate, at the caller's instant.

use super::*;

impl EstateCoordinator {
    /// Patch the fixed dataset signatures through the mounted estate at the
    /// instant `now`. The caller may treat a failure as non-fatal after
    /// filing, but it cannot use a raw `Estate` to bypass the GLK handle gate.
    ///
    /// `now` is epoch milliseconds, never seconds: it stamps the handle's
    /// container fingerprint (`Estate::patch_dataset_handle_signatures_at`).
    /// This method reads no clock.
    pub fn compute_dataset_signatures_at(
        &self,
        handle: &EstateHandle,
        drawer_id: &str,
        columns: &[DatasetColumnSummary],
        column_stats: &HashMap<String, ColumnStats>,
        sampled_rows: &[StorageRow],
        now: i64,
    ) -> Result<Drawer, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        crate::dataset_signatures::compute_dataset_signatures(
            estate,
            drawer_id,
            columns,
            column_stats,
            sampled_rows,
            now,
        )
        .map_err(|error| {
            remap(
                "computeDatasetSignatures",
                &uuid_to_str(&handle.estate_uuid),
                error,
            )
            .into()
        })
    }
}
