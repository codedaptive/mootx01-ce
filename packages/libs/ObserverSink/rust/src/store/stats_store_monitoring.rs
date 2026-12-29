//! `StatsStore`'s monitoring flag: `is_monitoring_enabled` and `set_monitoring_enabled`.

use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

use super::{StatsStore, StatsStoreSchema};

impl StatsStore {
    // MARK: - Monitoring flag

    /// Read the current monitoring enabled state from the control table.
    ///
    /// Returns `true` if the "monitoring" row has value "1", `false` otherwise.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (never `Ok(false)`), or the storage error of the read.
    pub fn is_monitoring_enabled(&self) -> Result<bool, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let predicate = StoragePredicate::Eq(
            Column {
                table: StatsStoreSchema::CONTROL_TABLE.to_string(),
                name: StatsStoreSchema::KEY_COLUMN.to_string(),
            },
            TypedValue::Text(StatsStoreSchema::MONITORING_KEY.to_string()),
        );
        let rows = rs.query(
            StatsStoreSchema::CONTROL_TABLE,
            Some(&predicate),
            &[],
            Some(1),
            None,
        )?;
        if let Some(row) = rows.first() {
            if let Some(TypedValue::Text(v)) =
                row.values.get(StatsStoreSchema::CONTROL_VALUE_COLUMN)
            {
                return Ok(v == "1");
            }
        }
        Ok(false)
    }

    /// Set the monitoring flag.
    pub fn set_monitoring_enabled(&self, enabled: bool) -> Result<(), persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        self.upsert_control_value(StatsStoreSchema::MONITORING_SOURCE_KEY, "user")?;
        self.upsert_control_value(
            StatsStoreSchema::MONITORING_KEY,
            if enabled { "1" } else { "0" },
        )?;
        Ok(())
    }
}
