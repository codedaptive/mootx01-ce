//! `StatsStore`'s whole-table reads: `query_metrics`, `query_events` and `count_metrics`.

use persistence_kit::{
    Column, OrderClause as PkOrderClause, OrderDirection, Storage, StoragePredicate, TypedValue,
};

use super::{EventRow, MetricRow, StatsStore, StatsStoreSchema};

impl StatsStore {
    // MARK: - Read

    /// Query metric samples, optionally filtering by dropbox.
    ///
    /// Returns rows ordered by `ts` ascending.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened, or the storage error of the query.
    pub fn query_metrics(
        &self,
        dropbox_id: Option<&str>,
    ) -> Result<Vec<MetricRow>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let predicate = dropbox_id.map(|id| {
            StoragePredicate::Eq(
                Column {
                    table: StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                    name: StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
                },
                TypedValue::Text(id.to_string()),
            )
        });
        let order = vec![PkOrderClause {
            column: Column {
                table: StatsStoreSchema::METRIC_SAMPLES_TABLE.to_string(),
                name: StatsStoreSchema::TS_COLUMN.to_string(),
            },
            direction: OrderDirection::Ascending,
        }];
        let rows = rs.query(
            StatsStoreSchema::METRIC_SAMPLES_TABLE,
            predicate.as_ref(),
            &order,
            None,
            None,
        )?;
        Ok(rows.into_iter().filter_map(MetricRow::from_storage_row).collect())
    }

    /// Query event samples, optionally filtering by dropbox.
    ///
    /// Returns rows ordered by `ts` ascending.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened, or the storage error of the query.
    pub fn query_events(
        &self,
        dropbox_id: Option<&str>,
    ) -> Result<Vec<EventRow>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let predicate = dropbox_id.map(|id| {
            StoragePredicate::Eq(
                Column {
                    table: StatsStoreSchema::EVENT_SAMPLES_TABLE.to_string(),
                    name: StatsStoreSchema::DROPBOX_ID_COLUMN.to_string(),
                },
                TypedValue::Text(id.to_string()),
            )
        });
        let order = vec![PkOrderClause {
            column: Column {
                table: StatsStoreSchema::EVENT_SAMPLES_TABLE.to_string(),
                name: StatsStoreSchema::TS_COLUMN.to_string(),
            },
            direction: OrderDirection::Ascending,
        }];
        let rows = rs.query(
            StatsStoreSchema::EVENT_SAMPLES_TABLE,
            predicate.as_ref(),
            &order,
            None,
            None,
        )?;
        Ok(rows.into_iter().filter_map(EventRow::from_storage_row).collect())
    }

    /// Count total metric rows without reading their content.
    ///
    /// Delegates to `RowStore::count(table, predicate)` — maps to SQL `COUNT(*)`
    /// with no row decoding.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened, or the storage error of the count.
    pub fn count_metrics(&self) -> Result<usize, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        rs.count(StatsStoreSchema::METRIC_SAMPLES_TABLE, None)
    }
}
