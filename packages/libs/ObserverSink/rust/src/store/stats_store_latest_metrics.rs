//! `StatsStore::query_latest_metrics_by_names_and_dropboxes`: the newest metric row
//! per (name, dropbox) pair.

use persistence_kit::{
    Column, OrderClause as PkOrderClause, OrderDirection, Storage, StoragePredicate, TypedValue,
};

use super::{MetricRow, StatsStore, StatsStoreSchema};

impl StatsStore {
    /// Return the single most-recent MetricRow for each (name, dropbox_id) pair.
    ///
    /// Use this instead of `query_metrics_by_names` when only the latest value per
    /// (metric, consumer) is needed: the result is at most |names| × |dropbox_ids| rows,
    /// regardless of table size.
    ///
    /// For each pair this method issues one query:
    ///   `WHERE name = ? AND dropbox_id = ? ORDER BY ts DESC LIMIT 1`
    /// The composite index `idx_metric_samples_dropbox_name_ts` on `(dropbox_id, name, ts)`
    /// is declared for this shape: both equality columns lead it, followed by `ts`.
    /// Pairs with no matching rows are skipped; result count is ≤ |names| × |dropbox_ids|.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (checked before the empty-input shortcut), or the storage error of
    /// a query.
    pub fn query_latest_metrics_by_names_and_dropboxes(
        &self,
        names: &[&str],
        dropbox_ids: &[&str],
    ) -> Result<Vec<MetricRow>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        if names.is_empty() || dropbox_ids.is_empty() {
            return Ok(vec![]);
        }
        let rs = self.storage.row_store();
        let table = StatsStoreSchema::METRIC_SAMPLES_TABLE;
        let name_col = Column {
            table: table.to_string(),
            name: StatsStoreSchema::NAME_COLUMN.to_string(),
        };
        let db_col = Column {
            table: table.to_string(),
            name: StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
        };
        let ts_col = Column {
            table: table.to_string(),
            name: StatsStoreSchema::TS_COLUMN.to_string(),
        };
        let ts_order = PkOrderClause {
            column: ts_col,
            direction: OrderDirection::Descending,
        };

        let mut results = Vec::with_capacity(names.len() * dropbox_ids.len());
        for &dropbox_id in dropbox_ids {
            for &name in names {
                // Compound predicate: `WHERE name = ? AND dropbox_id = ?`, the
                // leading columns of idx_metric_samples_dropbox_name_ts; ts DESC
                // LIMIT 1 picks the most-recent sample for that pair.
                let predicate = StoragePredicate::And(vec![
                    StoragePredicate::Eq(name_col.clone(), TypedValue::Text(name.to_string())),
                    StoragePredicate::Eq(db_col.clone(), TypedValue::Text(dropbox_id.to_string())),
                ]);
                let rows = rs.query(
                    table,
                    Some(&predicate),
                    &[ts_order.clone()],
                    Some(1),
                    None,
                )?;
                if let Some(row) = rows.into_iter().next() {
                    if let Some(metric) = MetricRow::from_storage_row(row) {
                        results.push(metric);
                    }
                }
            }
        }
        Ok(results)
    }
}
