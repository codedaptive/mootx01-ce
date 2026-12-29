//! `EstateCoordinator::file_dataset`: File the backend dataset and its typed handle through one
//! narrow GLK coordination seam.

use super::*;

impl EstateCoordinator {
    /// File the backend dataset and its typed handle through one narrow GLK
    /// coordination seam. If append or capture fails, drop the table so an
    /// orphaned raw dataset cannot survive without its belief-layer handle.
    #[allow(clippy::too_many_arguments)]
    pub fn file_dataset(
        &self,
        handle: &EstateHandle,
        dataset_id: Uuid,
        schema: &DatasetSchema,
        rows: &[BTreeMap<String, TypedValue>],
        columns: Vec<DatasetColumnSummary>,
        source_description: &str,
        wing: Option<&str>,
        room: &str,
        added_by: &str,
        sensitivity_raw: i64,
        udc_code: &str,
        now: i64,
    ) -> Result<Drawer, DatasetFilingError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        // Validate the mounted handle before looking up storage or issuing DDL.
        // A quiesced/stale handle must not create a raw table that lacks a
        // belief-layer dataset drawer.
        self.estate_for_verb(handle)
            .map_err(|error| DatasetFilingError::HandleFailed(error.to_string()))?;
        let storage = self.storages.get(handle).cloned().ok_or_else(|| {
            DatasetFilingError::StorageUnavailable(format!(
                "estate {} is not open", uuid_to_str(&handle.estate_uuid)
            ))
        })?;
        let dataset_store = storage.dataset_store().map_err(|error| {
            DatasetFilingError::StorageUnavailable(error.to_string())
        })?;

        dataset_store.create_dataset(dataset_id, schema, &[]).map_err(|error| {
            DatasetFilingError::CreateFailed(error.to_string())
        })?;
        if !rows.is_empty() {
            if let Err(error) = dataset_store.append_rows(dataset_id, rows) {
                let _ = dataset_store.drop_dataset(dataset_id);
                return Err(DatasetFilingError::AppendFailed(error.to_string()));
            }
        }

        let row_count = match i64::try_from(rows.len()) {
            Ok(row_count) => row_count,
            Err(_) => {
                let _ = dataset_store.drop_dataset(dataset_id);
                return Err(DatasetFilingError::HandleFailed(
                    "dataset row count exceeds i64".to_string(),
                ));
            }
        };
        match self.capture_dataset_handle(
            handle, dataset_id, columns, row_count,
            source_description, wing, room, added_by, sensitivity_raw, udc_code, now,
        ) {
            Ok(drawer) => Ok(drawer),
            Err(error) => {
                let _ = dataset_store.drop_dataset(dataset_id);
                Err(DatasetFilingError::HandleFailed(error.to_string()))
            }
        }
    }
}
