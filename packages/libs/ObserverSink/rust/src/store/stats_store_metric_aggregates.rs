//! `StatsStore::query_metric_aggregates_by_dropbox`: per-dropbox row count and latest ts.

use persistence_kit::{
    Column, OrderClause as PkOrderClause, OrderDirection, Storage, StoragePredicate, TypedValue,
};

use super::{DropboxMetricAggregate, StatsStore, StatsStoreSchema};

impl StatsStore {
    /// Return per-dropbox aggregate (count + last ts ISO-8601) for the given IDs.
    ///
    /// Issues two queries per requested ID, each with a `dropbox_id = id`
    /// predicate, which matches the leading column of the composite index
    /// `(dropbox_id, name, ts)`:
    ///   1. `COUNT(*) WHERE dropbox_id = id` — no row decode.
    ///   2. `query_projected(ts) WHERE dropbox_id = id ORDER BY ts DESC LIMIT 1`
    ///      — reads only the ts column (no tags decode). `name` sits between the
    ///      leading column and `ts` in the index, so the index does not hold one
    ///      dropbox's rows in `ts` order across names.
    ///
    /// A dropbox with zero rows still appears in the output (count=0, last_ts=None).
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (checked before the empty-`dropbox_ids` shortcut), or the storage
    /// error of a count or query.
    pub fn query_metric_aggregates_by_dropbox(
        &self,
        dropbox_ids: &[&str],
    ) -> Result<Vec<DropboxMetricAggregate>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        if dropbox_ids.is_empty() {
            return Ok(vec![]);
        }
        let rs = self.storage.row_store();
        let table = StatsStoreSchema::METRIC_SAMPLES_TABLE;
        let db_col = Column {
            table: table.to_string(),
            name: StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
        };
        let ts_col = Column {
            table: table.to_string(),
            name: StatsStoreSchema::TS_COLUMN.to_string(),
        };

        let mut results = Vec::with_capacity(dropbox_ids.len());
        for &id in dropbox_ids {
            let predicate = StoragePredicate::Eq(db_col.clone(), TypedValue::Text(id.to_string()));

            // COUNT(*) WHERE dropbox_id = id — no row decode.
            let count = rs.count(table, Some(&predicate))?;

            // SELECT ts WHERE dropbox_id = id ORDER BY ts DESC LIMIT 1.
            // Reads only the ts column (no tags/name/value blob).
            let last_ts = if count > 0 {
                let order = PkOrderClause {
                    column: ts_col.clone(),
                    direction: OrderDirection::Descending,
                };
                let rows = rs.query_projected(
                    table,
                    &[StatsStoreSchema::TS_COLUMN],
                    Some(&predicate),
                    &[order],
                    Some(1),
                    None,
                )?;
                rows.first().and_then(|row| {
                    // SQLite decodes the ISO-8601 TEXT column as Timestamp(ms),
                    // or returns an error. The Text arm is defensive.
                    match row.get(StatsStoreSchema::TS_COLUMN) {
                        Some(TypedValue::Text(s)) => Some(s.clone()),
                        Some(TypedValue::Timestamp(ms)) => {
                            // Format integer milliseconds without a lossy f64 round-trip.
                            Some(persistence_kit::timestamp::format_iso8601(*ms))
                        }
                        _ => None,
                    }
                })
            } else {
                None
            };

            results.push(DropboxMetricAggregate {
                dropbox_id: id.to_string(),
                metric_count: count,
                last_metric_ts: last_ts,
            });
        }
        Ok(results)
    }
}
