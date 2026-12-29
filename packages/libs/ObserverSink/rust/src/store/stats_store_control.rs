//! `StatsStore`'s control-table upsert helper. No lifecycle guard: its caller,
//! `set_monitoring_enabled`, holds its own admission.

use std::collections::BTreeMap;

use persistence_kit::{Storage, TypedValue};

use super::{StatsStore, StatsStoreSchema};

impl StatsStore {
    /// Upsert a control-table row, replacing the value if the key already exists.
    pub(super) fn upsert_control_value(&self, key: &str, value: &str) -> Result<(), persistence_kit::StorageError> {
        let rs = self.storage.row_store();
        let mut row = BTreeMap::new();
        row.insert(StatsStoreSchema::KEY_COLUMN.to_string(), TypedValue::Text(key.to_string()));
        row.insert(StatsStoreSchema::CONTROL_VALUE_COLUMN.to_string(), TypedValue::Text(value.to_string()));
        rs.upsert(StatsStoreSchema::CONTROL_TABLE, row, &[StatsStoreSchema::KEY_COLUMN.to_string()])?;
        Ok(())
    }
}
