// EstatePreferenceTable: the per-kind quality level rows' read and write.

use std::collections::BTreeMap;

use persistence_kit::{StorageError, TypedValue};

use super::{EstatePreferenceTable, FactQualityLevelError, FactQualityLevelSetting};

impl EstatePreferenceTable {
    /// Every set quality level row of a known kind, kind → the stored text;
    /// empty when the table is absent. A row naming an unknown kind is skipped
    /// (a later build's kind); the text is returned as stored.
    pub fn quality_level_rows(&self) -> Result<BTreeMap<String, String>, StorageError> {
        let mut out = BTreeMap::new();
        if !self.exists()? {
            return Ok(out);
        }
        for row in self.storage.row_store().query(Self::TABLE_NAME, None, &[], None, None)? {
            let (Some(TypedValue::Text(key)), Some(TypedValue::Text(value))) = (row.get("key"), row.get("value")) else {
                continue;
            };
            if let Some(kind) = key.strip_prefix(FactQualityLevelSetting::KEY_PREFIX) {
                if FactQualityLevelSetting::KINDS.contains(&kind) {
                    out.insert(kind.to_string(), value.clone());
                }
            }
        }
        Ok(out)
    }

    /// Set `kind`'s quality level to the level `level` names, creating the
    /// table when absent; `now_ms` stamps `updated_at`. A refused kind or level
    /// writes nothing.
    pub fn set_quality_level(&self, kind: &str, level: &str, now_ms: i64) -> Result<(), FactQualityLevelError> {
        if !FactQualityLevelSetting::KINDS.contains(&kind) {
            return Err(FactQualityLevelError::UnknownKind(kind.to_string()));
        }
        if FactQualityLevelSetting::level_named(level).is_none() {
            return Err(FactQualityLevelError::InvalidLevel { kind: kind.to_string(), value: level.to_string() });
        }
        self.write(&[(FactQualityLevelSetting::key(kind), level.to_string())], now_ms)
            .map_err(|error| FactQualityLevelError::Storage(error.to_string()))
    }
}
