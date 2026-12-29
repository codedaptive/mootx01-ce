//! `StatsStore`'s sample writes: `insert_metric` and `insert_event`.

use std::collections::BTreeMap;

use persistence_kit::{Storage, TypedValue};
use uuid::Uuid;

use super::encode_tags_json::encode_tags_json;
use super::epoch_to_iso8601::epoch_to_iso8601;
use super::{StatsStore, StatsStoreSchema};

impl StatsStore {
    // MARK: - Write: metric samples

    /// Insert one metric observation.
    ///
    /// `ts` (epoch seconds f64) is encoded as ISO-8601 TEXT at this boundary.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (nothing is written), or the storage error of the insert.
    pub fn insert_metric(
        &self,
        name: &str,
        value: f64,
        tags: &BTreeMap<String, String>,
        ts: f64,
        dropbox_id: &str,
    ) -> Result<(), persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let mut row = BTreeMap::new();
        row.insert("row_id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
        row.insert(
            StatsStoreSchema::NAME_COLUMN.to_string(),
            TypedValue::Text(name.to_string()),
        );
        row.insert(
            StatsStoreSchema::VALUE_COLUMN.to_string(),
            TypedValue::Float(value),
        );
        row.insert(
            StatsStoreSchema::TAGS_COLUMN.to_string(),
            TypedValue::Text(encode_tags_json(tags)),
        );
        // Epoch-seconds ts is encoded as ISO-8601 TEXT with millisecond precision
        // (schema invariant), which keeps sub-second ordering intact.
        row.insert(
            StatsStoreSchema::TS_COLUMN.to_string(),
            TypedValue::Text(epoch_to_iso8601(ts)),
        );
        row.insert(
            StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
            TypedValue::Text(dropbox_id.to_string()),
        );
        rs.insert(StatsStoreSchema::METRIC_SAMPLES_TABLE, row)?;
        Ok(())
    }

    // MARK: - Write: event samples

    /// Insert one topology event.
    ///
    /// `kind` is the EventKind raw string ("capture" or "think").
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (nothing is written), or the storage error of the insert.
    pub fn insert_event(
        &self,
        kind: &str,
        noun_type: i64,
        row_id: &str,
        estate: &str,
        ts: f64,
        dropbox_id: &str,
    ) -> Result<(), persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let mut row = BTreeMap::new();
        row.insert("row_id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
        row.insert(
            StatsStoreSchema::KIND_COLUMN.to_string(),
            TypedValue::Text(kind.to_string()),
        );
        row.insert(
            StatsStoreSchema::NOUN_TYPE_COLUMN.to_string(),
            TypedValue::Int(noun_type),
        );
        row.insert(
            StatsStoreSchema::ROW_ID_COLUMN.to_string(),
            TypedValue::Text(row_id.to_string()),
        );
        row.insert(
            StatsStoreSchema::ESTATE_COLUMN.to_string(),
            TypedValue::Text(estate.to_string()),
        );
        row.insert(
            StatsStoreSchema::TS_COLUMN.to_string(),
            TypedValue::Text(epoch_to_iso8601(ts)),
        );
        row.insert(
            StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
            TypedValue::Text(dropbox_id.to_string()),
        );
        rs.insert(StatsStoreSchema::EVENT_SAMPLES_TABLE, row)?;
        Ok(())
    }
}
