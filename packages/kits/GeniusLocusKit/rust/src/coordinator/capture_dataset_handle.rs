//! `EstateCoordinator::capture_dataset_handle`: Capture a typed dataset handle through the mounted
//! estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    /// Capture a typed dataset handle through the mounted estate addressed by
    /// `handle`. The common Swift/Rust contract deliberately owns only a UDC
    /// code because this Rust lower primitive cannot retain facets or QIDs.
    #[allow(clippy::too_many_arguments)]
    pub fn capture_dataset_handle(
        &self,
        handle: &EstateHandle,
        dataset_id: Uuid,
        columns: Vec<DatasetColumnSummary>,
        row_count: i64,
        source_description: &str,
        wing: Option<&str>,
        room: &str,
        added_by: &str,
        sensitivity_raw: i64,
        udc_code: &str,
        now: i64,
    ) -> Result<Drawer, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        estate
            .capture_dataset_handle(
                dataset_id, columns, row_count, source_description, wing, room,
                added_by, sensitivity_raw, udc_code, now,
            )
            .map_err(|e| remap("captureDatasetHandle", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
