//! `StatsStore`'s retention: `delete_metrics_before`, `delete_events_before` and the
//! `retention_cutoff` control-row write they share.

use std::collections::BTreeMap;

use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

use super::epoch_to_iso8601::epoch_to_iso8601;
use super::retention_ceiling_second_floor::retention_ceiling_second_floor;
use super::{StatsStore, StatsStoreSchema};

impl StatsStore {
    // MARK: - Retention

    /// Delete metric samples with `ts` strictly before `cutoff_epoch_secs`
    /// or anywhere in the timestamp clamp's ceiling second.
    ///
    /// The cutoff is caller-supplied (no clock read inside the engine).
    /// `_now_epoch_secs` has no effect: this method does not read it. The
    /// parameter is kept so the signature matches the Swift port's
    /// `deleteMetricsBefore(cutoff:now:)`.
    /// Also updates the "retention_cutoff" control row.
    ///
    /// Returns the number of rows deleted, including ceiling-second rows.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (nothing is deleted), or the storage error of the delete or of the
    /// cutoff upsert.
    pub fn delete_metrics_before(
        &self,
        cutoff_epoch_secs: f64,
        _now_epoch_secs: f64,
    ) -> Result<usize, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        // Delete rows before the cutoff or in the entire clamp ceiling second.
        // Stored timestamps are fixed-width ISO-8601 UTC TEXT, so SQLite's
        // lexicographic comparisons preserve time order without a CAST. The
        // ceiling floor includes every fraction without selecting the second below.
        let cutoff_iso = epoch_to_iso8601(cutoff_epoch_secs);
        let ts_column = Column {
            table: StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
            name: StatsStoreSchema::TS_COLUMN.to_string(),
        };
        let predicate = StoragePredicate::Or(vec![
            StoragePredicate::Lt(ts_column.clone(), TypedValue::Text(cutoff_iso.clone())),
            StoragePredicate::Gte(ts_column, TypedValue::Text(retention_ceiling_second_floor())),
        ]);
        let deleted = rs.delete(StatsStoreSchema::METRIC_SAMPLES_TABLE, &predicate)?;
        self.record_retention_cutoff(&cutoff_iso)?;
        Ok(deleted)
    }

    /// Delete event samples with `ts` strictly before `cutoff_epoch_secs`
    /// or anywhere in the timestamp clamp's ceiling second.
    ///
    /// Same semantics as `delete_metrics_before`: the returned count includes
    /// ceiling-second rows, the "retention_cutoff" control row is updated, and
    /// `_now_epoch_secs` has no effect: this method does not read it.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (nothing is deleted), or the storage error of the delete or of the
    /// cutoff upsert.
    pub fn delete_events_before(
        &self,
        cutoff_epoch_secs: f64,
        _now_epoch_secs: f64,
    ) -> Result<usize, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let cutoff_iso = epoch_to_iso8601(cutoff_epoch_secs);
        let ts_column = Column {
            table: StatsStoreSchema::EVENT_SAMPLES_TABLE.to_string(),
            name: StatsStoreSchema::TS_COLUMN.to_string(),
        };
        let predicate = StoragePredicate::Or(vec![
            StoragePredicate::Lt(ts_column.clone(), TypedValue::Text(cutoff_iso.clone())),
            StoragePredicate::Gte(ts_column, TypedValue::Text(retention_ceiling_second_floor())),
        ]);
        let deleted = rs.delete(StatsStoreSchema::EVENT_SAMPLES_TABLE, &predicate)?;
        self.record_retention_cutoff(&cutoff_iso)?;
        Ok(deleted)
    }

    // MARK: - Internal helpers

    fn record_retention_cutoff(&self, cutoff_iso: &str) -> Result<(), persistence_kit::StorageError> {
        let rs = self.storage.row_store();
        let mut row = BTreeMap::new();
        row.insert(
            StatsStoreSchema::KEY_COLUMN.to_string(),
            TypedValue::Text(StatsStoreSchema::RETENTION_CUTOFF_KEY.to_string()),
        );
        row.insert(
            StatsStoreSchema::CONTROL_VALUE_COLUMN.to_string(),
            TypedValue::Text(cutoff_iso.to_string()),
        );
        rs.upsert(
            StatsStoreSchema::CONTROL_TABLE,
            row,
            &[StatsStoreSchema::KEY_COLUMN.to_string()],
        )?;
        Ok(())
    }
}
