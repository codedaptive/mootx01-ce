use std::collections::BTreeMap;

use persistence_kit::{Column, IsolationLevel, StorageError, StoragePredicate, StorageTransaction, TypedValue};

use super::{EstatePreferenceRow, EstatePreferenceTable, JevJudgeSettingError};

impl EstatePreferenceTable {
    pub const SETTINGS_IMPORTED_KEY: &'static str = "preferences.settings_imported";

    pub fn settings_imported(&self) -> Result<bool, StorageError> {
        if !self.exists()? {
            return Ok(false);
        }
        let key = StoragePredicate::Eq(Column::new(Self::TABLE_NAME, "key"), TypedValue::Text(Self::SETTINGS_IMPORTED_KEY.into()));
        Ok(!self.storage.row_store().query(Self::TABLE_NAME, Some(&key), &[], None, None)?.is_empty())
    }

    pub fn mark_settings_imported(&self, now_ms: i64) -> Result<(), StorageError> {
        self.write(&[(Self::SETTINGS_IMPORTED_KEY.to_string(), "1".to_string())], now_ms)
    }

    pub fn require_current_format(&self) -> Result<(), crate::estate_format::EstateFormatError> {
        crate::estate_format::EstateFormatStore::require_current_on(self.storage.as_ref())
    }

    pub fn write(&self, rows: &[(String, String)], now_ms: i64) -> Result<(), StorageError> {
        if rows.iter().any(|(key, _)| EstatePreferenceRow::JEV_ROWS.iter().any(|row| row.as_str() == key)) {
            return Err(StorageError::InvalidQuery { detail: JevJudgeSettingError::JevRowNeedsJevSetter.to_string() });
        }
        self.ensure()?;
        let stamp = persistence_kit::timestamp::format_iso8601_whole_seconds(now_ms);
        self.storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
            for (key, value) in rows {
                Self::upsert_row(transaction, key, value, &stamp)?;
            }
            Ok(())
        })
    }

    /// Upsert one row by key inside `transaction`, stamped `stamp`.
    pub(super) fn upsert_row(transaction: &dyn StorageTransaction, key: &str, value: &str, stamp: &str) -> Result<(), StorageError> {
        transaction.row_store().upsert(
            Self::TABLE_NAME,
            BTreeMap::from([
                ("key".to_string(), TypedValue::Text(key.to_string())),
                ("value".to_string(), TypedValue::Text(value.to_string())),
                ("updated_at".to_string(), TypedValue::Text(stamp.to_string())),
            ]),
            &["key".to_string()],
        )?;
        Ok(())
    }
}
