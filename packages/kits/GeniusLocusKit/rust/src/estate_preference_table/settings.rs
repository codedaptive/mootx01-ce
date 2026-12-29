// EstatePreferenceTable: the estate settings' reads and writes.

use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StorageError, StoragePredicate, TypedValue};

use super::{EstatePreferenceTable, EstateSettingError, EstateSettingKeys};

impl EstatePreferenceTable {
    /// The fact-extraction feature preference's key. Its `enabled` decides
    /// whether fact extraction runs, so `set_fact_extraction_enabled` is the one
    /// writer of that flag: `set_setting` and `set_settings` refuse the key
    /// outright, and the preferred-worker store path writes it through
    /// `update_setting`.
    pub(crate) const FACT_EXTRACTION_FEATURE_PREFERENCE: &'static str = "feature_preference.fact-extraction";

    /// One setting's value, `None` when unset, when the table is absent, or
    /// when `key` is not an estate setting (the read is guarded as the write
    /// is, so it never returns a Jev, closed or level row).
    pub fn setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        if !EstateSettingKeys::contains(key) || !self.exists()? {
            return Ok(None);
        }
        Self::stored_value(self.storage.row_store().as_ref(), key)
    }

    /// The text value of the row under `key` in `row_store`, `None` when there
    /// is no row or its value is not text. No key guard: `setting` checks the
    /// key first, and `update_setting` reads inside its own transaction.
    pub(super) fn stored_value(row_store: &dyn RowStore, key: &str) -> Result<Option<String>, StorageError> {
        let predicate = StoragePredicate::Eq(Column::new(Self::TABLE_NAME, "key"), TypedValue::Text(key.to_string()));
        let rows = row_store.query(Self::TABLE_NAME, Some(&predicate), &[], None, None)?;
        Ok(match rows.first().and_then(|found| found.get("value")) {
            Some(TypedValue::Text(value)) => Some(value.clone()),
            _ => None,
        })
    }

    /// Whether the table holds a row under `key`, whatever its value decodes to
    /// (a row sealed under another key ID, or one this posture cannot open,
    /// still counts). The upgrade fold and the seed capsules keep such a row rather than writing
    /// over it.
    pub fn holds_row(&self, key: &str) -> Result<bool, StorageError> {
        if !self.exists()? {
            return Ok(false);
        }
        let predicate = StoragePredicate::Eq(Column::new(Self::TABLE_NAME, "key"), TypedValue::Text(key.to_string()));
        Ok(!self.storage.row_store().query(Self::TABLE_NAME, Some(&predicate), &[], None, None)?.is_empty())
    }

    /// Every setting row of the family `prefix`, by key; empty when the table
    /// is absent or when `prefix` is not one of `EstateSettingKeys::PREFIXES`
    /// (so no other row family can be listed through it).
    pub fn settings(&self, prefix: &str) -> Result<BTreeMap<String, String>, StorageError> {
        let mut out = BTreeMap::new();
        if !EstateSettingKeys::PREFIXES.contains(&prefix) || !self.exists()? {
            return Ok(out);
        }
        for row in self.storage.row_store().query(Self::TABLE_NAME, None, &[], None, None)? {
            if let (Some(TypedValue::Text(key)), Some(TypedValue::Text(value))) = (row.get("key"), row.get("value")) {
                if EstateSettingKeys::contains(key) && key.starts_with(prefix) {
                    out.insert(key.clone(), value.clone());
                }
            }
        }
        Ok(out)
    }

    /// Set the setting `key` to `value`, creating the table when absent.
    /// `now_ms` stamps `updated_at`. A key outside [`EstateSettingKeys`] is
    /// refused with nothing written, and so is
    /// `feature_preference.fact-extraction`, whose `enabled` only
    /// `set_fact_extraction_enabled` writes. A storage primitive: it checks the
    /// key, not the value, and bumps no recall generation. The product writers
    /// are the coordinator verbs (`provision_preference`,
    /// `provision_fact_confidence_floor`, `provision_modes_config`, the
    /// device-execution setter); the feature-preference setters and the
    /// upgrade fold write through the internal paths instead.
    pub fn set_setting(&self, key: &str, value: &str, now_ms: i64) -> Result<(), EstateSettingError> {
        self.set_settings(&[(key.to_string(), value.to_string())], now_ms)
    }

    /// Set several settings in one transaction, creating the table when
    /// absent. Refused with nothing written: `NotASetting` for the first key
    /// outside [`EstateSettingKeys`], else `WrittenOnlyBySetter` when a row is
    /// `feature_preference.fact-extraction` (Swift checks in the same order).
    pub fn set_settings(&self, rows: &[(String, String)], now_ms: i64) -> Result<(), EstateSettingError> {
        if let Some((refused, _)) = rows.iter().find(|(key, _)| !EstateSettingKeys::contains(key)) {
            return Err(EstateSettingError::NotASetting(refused.clone()));
        }
        if rows.iter().any(|(key, _)| key == Self::FACT_EXTRACTION_FEATURE_PREFERENCE) {
            return Err(EstateSettingError::WrittenOnlyBySetter(Self::FACT_EXTRACTION_FEATURE_PREFERENCE.to_string()));
        }
        self.write(rows, now_ms).map_err(|e| EstateSettingError::Storage(e.to_string()))
    }
}
