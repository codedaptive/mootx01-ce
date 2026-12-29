//! RowStore trait: typed row I/O.
//! Over 150 lines on purpose: one trait whose default methods are its body, which cannot leave the trait.

use crate::error::{StorageError, StorageResult};
use crate::predicate::{OrderClause, StoragePredicate};
use crate::types::{RowHandle, StorageRow, TypedValue};
use crate::{GroupKey, RowGroupCount};
use std::collections::BTreeMap;
use substrate_types::AsOfCoordinate;

pub trait RowStore: Send + Sync {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>)
        -> StorageResult<RowHandle>;

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle>;

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize>;

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize>;

    // ----------------------------------------------------------------
    // Sync-tagged write paths (I-10)
    //
    // These methods stamp the emitted `TableChange` with
    // `ChangeOrigin::SyncApply`, which ConvergenceKit's outbound observer
    // uses to suppress inbound-apply writes (echo suppression). Using the
    // origin at emit time is race-free — unlike a global `pulling` flag
    // that can be cleared before the observer worker processes the event.
    //
    // `apply_record` uses these variants for every application-table write.
    // Federation metadata table writes (`_fed_sync_meta`, `_fed_outbox`,
    // etc.) use the plain variants since those tables are not observed by
    // the outbox worker.
    //
    // The `InMemoryRowStore` backend overrides all three to produce
    // `ChangeOrigin::SyncApply` events. Other backends (SQLite, Caching)
    // inherit the default, which falls back to the plain write path — they
    // emit `ChangeOrigin::Local`. SQLite and Caching are production backends
    // where echo suppression for inbound-apply writes is handled at the
    // SQLite transaction level (writes inside the apply transaction are
    // committed before any observer fires). Override those backends when
    // observer-based echo suppression is required in production.
    // ----------------------------------------------------------------

    /// Insert a row, stamping the emitted `TableChange` with `SyncApply`.
    /// Default delegates to `insert` — backends that emit origin-stamped
    /// events (e.g. `InMemoryRowStore`) override this.
    fn insert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.insert(table, values)
    }

    /// Upsert a row, stamping the emitted `TableChange` with `SyncApply`.
    /// Default delegates to `upsert` — backends that emit origin-stamped
    /// events override this.
    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.upsert(table, values, conflict_columns)
    }

    /// Delete rows matching `predicate`, stamping the emitted `TableChange`
    /// with `SyncApply`. Default delegates to `delete` — backends that emit
    /// origin-stamped events override this.
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.delete(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>>;

    /// Column-projected query: identical to [`query`](Self::query) but only the
    /// columns named in `columns` appear in each returned [`StorageRow`].
    ///
    /// This is the storage-layer hook for the recall no-blob path: a
    /// `.structured` recall projects away the `content` column so the decoded
    /// drawer carries `content == ""` (LocusKit spec § 7.3) without paying the
    /// blob I/O.
    ///
    /// The default delegates to [`query`](Self::query) and then keeps only the
    /// columns named in `columns`. It does no declaration check: a name no row
    /// carries is simply absent from the result, so the default is not the S-190
    /// contract. Every backend (SQLite, PostgreSQL, InMemory) overrides this and
    /// refuses a projected column the table's declaration does not name, with
    /// `StorageError::UndeclaredColumn`, through
    /// [`validate_projected_columns`](crate::error::validate_projected_columns).
    /// The default also reads and decodes the full row, so an undecodable cell in
    /// an unselected column aborts the read with the error `query` raises.
    /// Backends that can push the projection into the engine (SQLite, PostgreSQL:
    /// `SELECT col1, col2, …`) read only the named columns, so an omitted column
    /// is never read off disk or decoded and an undecodable unselected cell never
    /// aborts a strict projected read; the wrapping row stores forward the call
    /// to the backend unchanged. An empty `columns` slice is treated as "no
    /// projection" and returns full rows, matching `query`.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = self.query(table, predicate, order_by, limit, offset)?;
        if columns.is_empty() {
            return Ok(rows);
        }
        Ok(rows
            .into_iter()
            .map(|row| {
                let mut kept: BTreeMap<String, TypedValue> = BTreeMap::new();
                for &c in columns {
                    if let Some(v) = row.get(c) {
                        kept.insert(c.to_string(), v.clone());
                    }
                }
                StorageRow::new(kept)
            })
            .collect())
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize>;

    fn count_grouped(
        &self,
        _table: &str,
        _group_by: &GroupKey,
        _predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<RowGroupCount>> {
        Err(StorageError::FeatureGated {
            feature: "countGrouped".to_string(),
        })
    }

    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        match self.query_projected(table, columns, predicate, order_by, limit, offset) {
            Ok(rows) => Ok((rows, 0)),
            Err(crate::error::StorageError::CorruptStoredValue { table, column, .. }) => {
                crate::default_skip_summary::emit_default_skip_summary(&table, &column, None);
                Ok((vec![], 1))
            }
            Err(other) => Err(other),
        }
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        match self.query(table, predicate, order_by, limit, offset) {
            Ok(rows) => Ok((rows, 0)),
            Err(crate::error::StorageError::CorruptStoredValue { table, column, .. }) => {
                crate::default_skip_summary::emit_default_skip_summary(&table, &column, None);
                Ok((vec![], 1))
            }
            Err(other) => Err(other),
        }
    }

    // ----------------------------------------------------------------
    // As-of temporal query
    // ----------------------------------------------------------------

    /// Temporal query: returns rows visible at the given `AsOfCoordinate`.
    ///
    /// - `None` or `Present`: delegates to [`query`](Self::query) — the
    ///   current live state.
    /// - `AsOf(hlc)`: returns rows whose HLC validity range includes the
    ///   given HLC. **Currently gated off**: returns `StorageError::FeatureGated` until
    ///   lineage-wide expunge and the erasure overlay have both merged.
    ///
    /// The filter logic (when ungated): a row with `created_hlc` and optional
    /// `tombstoned_hlc` is visible at HLC T when
    /// `created_hlc <= T AND (tombstoned_hlc IS NULL OR tombstoned_hlc > T)`.
    fn query_as_of(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        as_of: Option<AsOfCoordinate>,
    ) -> StorageResult<Vec<StorageRow>> {
        match as_of {
            None | Some(AsOfCoordinate::Present) => {
                self.query(table, predicate, order_by, limit, offset)
            }
            Some(AsOfCoordinate::AsOf(_)) => {
                Err(crate::error::StorageError::FeatureGated {
                    feature: "asOfQuery".to_owned(),
                })
            }
        }
    }

    /// Temporal projected query: as-of variant of [`query_projected`](Self::query_projected).
    /// Same gating behavior as [`query_as_of`](Self::query_as_of).
    fn query_projected_as_of(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        as_of: Option<AsOfCoordinate>,
    ) -> StorageResult<Vec<StorageRow>> {
        match as_of {
            None | Some(AsOfCoordinate::Present) => {
                self.query_projected(table, columns, predicate, order_by, limit, offset)
            }
            Some(AsOfCoordinate::AsOf(_)) => {
                Err(crate::error::StorageError::FeatureGated {
                    feature: "asOfQuery".to_owned(),
                })
            }
        }
    }

    /// Temporal skip-corrupt query: as-of variant of
    /// [`query_skip_corrupt`](Self::query_skip_corrupt).
    /// Same gating behavior as [`query_as_of`](Self::query_as_of).
    fn query_skip_corrupt_as_of(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        as_of: Option<AsOfCoordinate>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        match as_of {
            None | Some(AsOfCoordinate::Present) => {
                self.query_skip_corrupt(table, predicate, order_by, limit, offset)
            }
            Some(AsOfCoordinate::AsOf(_)) => {
                Err(crate::error::StorageError::FeatureGated {
                    feature: "asOfQuery".to_owned(),
                })
            }
        }
    }
}
