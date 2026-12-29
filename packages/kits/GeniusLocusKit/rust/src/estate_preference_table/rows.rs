// EstatePreferenceTable: the closed rows' reads, writes and removal.

use std::collections::BTreeMap;

use persistence_kit::{Column, IsolationLevel, StorageError, StoragePredicate, TypedValue};

use super::{EstatePreferenceRow, EstatePreferenceTable, JevJudgeSettingError};

impl EstatePreferenceTable {
    /// Every set row, by row; empty when the table is absent. A row whose key
    /// names no [`EstatePreferenceRow`] is skipped: a quality level row
    /// (`quality_level_rows` reads those) or a later build's row.
    pub fn values(&self) -> Result<BTreeMap<EstatePreferenceRow, String>, StorageError> {
        let mut out = BTreeMap::new();
        if !self.exists()? {
            return Ok(out);
        }
        for row in self.storage.row_store().query(Self::TABLE_NAME, None, &[], None, None)? {
            let (Some(TypedValue::Text(key)), Some(TypedValue::Text(value))) = (row.get("key"), row.get("value")) else {
                continue;
            };
            if let Some(name) = EstatePreferenceRow::parse(key) {
                out.insert(name, value.clone());
            }
        }
        Ok(out)
    }

    /// One row's value, `None` when unset.
    pub fn value(&self, row: EstatePreferenceRow) -> Result<Option<String>, StorageError> {
        if !self.exists()? {
            return Ok(None);
        }
        let rows = self.storage.row_store().query(Self::TABLE_NAME, Some(&Self::key_is(row)), &[], None, None)?;
        Ok(match rows.first().and_then(|found| found.get("value")) {
            Some(TypedValue::Text(value)) => Some(value.clone()),
            _ => None,
        })
    }

    /// Set `row` to `value`, creating the table when absent. `now_ms` stamps
    /// `updated_at` (ISO8601 TEXT, UTC, whole seconds); the caller passes it.
    pub fn set(&self, row: EstatePreferenceRow, value: &str, now_ms: i64) -> Result<(), StorageError> {
        self.set_all(&[(row, value.to_string())], now_ms)
    }

    /// Set several rows in one transaction, creating the table when absent.
    /// A Jev row is refused with nothing written: only `set_jev_judge` writes
    /// those, audited.
    pub fn set_all(&self, rows: &[(EstatePreferenceRow, String)], now_ms: i64) -> Result<(), StorageError> {
        if rows.iter().any(|(row, _)| EstatePreferenceRow::JEV_ROWS.contains(row)) {
            return Err(StorageError::InvalidQuery { detail: JevJudgeSettingError::JevRowNeedsJevSetter.to_string() });
        }
        let rows: Vec<(String, String)> = rows.iter().map(|(row, value)| (row.as_str().to_string(), value.clone())).collect();
        self.write(&rows, now_ms)
    }

    /// Clear `row`; a no-op when it is unset or the table is absent. A Jev row
    /// is refused with nothing removed: `set_jev_judge` clears the key, audited.
    pub fn remove(&self, row: EstatePreferenceRow) -> Result<(), StorageError> {
        if EstatePreferenceRow::JEV_ROWS.contains(&row) {
            return Err(StorageError::InvalidQuery { detail: JevJudgeSettingError::JevRowNeedsJevSetter.to_string() });
        }
        if !self.exists()? {
            return Ok(());
        }
        self.storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
            transaction.row_store().delete(Self::TABLE_NAME, &Self::key_is(row))?;
            Ok(())
        })
    }

    pub(super) fn key_is(row: EstatePreferenceRow) -> StoragePredicate {
        StoragePredicate::Eq(Column::new(Self::TABLE_NAME, "key"), TypedValue::Text(row.as_str().to_string()))
    }
}
