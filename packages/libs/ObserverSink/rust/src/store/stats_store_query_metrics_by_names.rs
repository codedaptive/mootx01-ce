//! `StatsStore::query_metrics_by_names`: metric rows for a set of names, optionally
//! per dropbox, capped at `MAX_METRIC_ROWS_PER_NAMED_QUERY` when a limit is given.

use persistence_kit::{
    Column, OrderClause as PkOrderClause, OrderDirection, Storage, StoragePredicate, TypedValue,
};

use super::{MetricRow, StatsStore, StatsStoreSchema};

impl StatsStore {
    /// Query metric samples matching any of the given `names`, optionally
    /// filtered by `dropbox_id`.
    ///
    /// Returns rows ordered by `ts` ascending when `limit` is `None`;
    /// descending (newest first, capped) when `limit` is supplied. A supplied
    /// limit is clamped to `MAX_METRIC_ROWS_PER_NAMED_QUERY` so the bound
    /// holds at the store even for an oversized caller value.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (checked before the empty-`names` shortcut), or the storage error
    /// of the query.
    pub fn query_metrics_by_names(
        &self,
        names: &[&str],
        dropbox_id: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<MetricRow>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        if names.is_empty() {
            return Ok(vec![]);
        }
        let rs = self.storage.row_store();
        let name_col = Column {
            table: StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
            name: StatsStoreSchema::NAME_COLUMN.to_string(),
        };
        let name_predicate = StoragePredicate::In(
            name_col,
            names.iter().map(|n| TypedValue::Text(n.to_string())).collect(),
        );
        // With a dropbox_id the predicate matches the leading column of the
        // composite idx_metric_samples_dropbox_name_ts. Name-only predicates
        // (dropbox_id None) have idx_metric_samples_name_ts; an EXPLAIN test checks
        // its plan (conformance.rs `name_only_metric_query_uses_name_index`).
        let predicate = if let Some(id) = dropbox_id {
            let db_col = Column {
                table: StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                name: StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
            };
            StoragePredicate::And(vec![
                name_predicate,
                StoragePredicate::Eq(db_col, TypedValue::Text(id.to_string())),
            ])
        } else {
            name_predicate
        };
        // A supplied `limit` means the caller wants the most-recent rows (it
        // dedups to latest-per-key downstream), so order DESCENDING and cap; this
        // bounds an otherwise unbounded read of historical rows. The clamp to
        // MAX_METRIC_ROWS_PER_NAMED_QUERY keeps the bound at the store, so an
        // oversized caller value cannot drive unbounded work. Without a limit the
        // query is ascending and unbounded.
        let limit = limit.map(|l| l.min(Self::MAX_METRIC_ROWS_PER_NAMED_QUERY));
        let direction = if limit.is_none() {
            OrderDirection::Ascending
        } else {
            OrderDirection::Descending
        };
        let order = vec![PkOrderClause {
            column: Column {
                table: StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                name: StatsStoreSchema::TS_COLUMN.to_string(),
            },
            direction,
        }];
        let rows = rs.query(
            StatsStoreSchema::METRIC_SAMPLES_TABLE,
            Some(&predicate),
            &order,
            limit,
            None,
        )?;
        Ok(rows.into_iter().filter_map(MetricRow::from_storage_row).collect())
    }
}
