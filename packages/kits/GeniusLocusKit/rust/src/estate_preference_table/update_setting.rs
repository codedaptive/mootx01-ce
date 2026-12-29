// EstatePreferenceTable::update_setting: read one setting row and write its
// replacement in one transaction.

use persistence_kit::IsolationLevel;

use super::EstatePreferenceTable;

impl EstatePreferenceTable {
    /// Read the row under `key` and write `next(stored)` in its place, in one
    /// serializable transaction, creating the table when absent; `now_ms`
    /// stamps the row. `stored` is `None` when the row is absent. When `next`
    /// refuses, its error is returned and nothing is written. No key guard:
    /// the preferred-worker store path (`store_feature_preference`) is the one
    /// caller, and it may write `feature_preference.fact-extraction`, which
    /// `set_setting` refuses. A storage failure is its `Display` text, as the
    /// setters' `EstateSettingError::Storage` is.
    pub(crate) fn update_setting(
        &self, key: &str, now_ms: i64, next: &dyn Fn(Option<String>) -> Result<String, String>,
    ) -> Result<(), String> {
        self.ensure().map_err(|e| e.to_string())?;
        let stamp = persistence_kit::timestamp::format_iso8601_whole_seconds(now_ms);
        // The refusal leaves the block through this cell, not through a
        // storage error, so a refused write is told apart from a failed one.
        let mut refused = None;
        self.storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
            refused = None;
            match next(Self::stored_value(transaction.row_store().as_ref(), key)?) {
                Ok(value) => Self::upsert_row(transaction, key, &value, &stamp),
                Err(reason) => {
                    refused = Some(reason);
                    Ok(())
                }
            }
        }).map_err(|e| e.to_string())?;
        refused.map_or(Ok(()), Err)
    }
}
