//! `impl RowStore for TapRows`: every row call logged, its hooks fired, then forwarded.

use super::*;
use persistence_kit::{GroupKey, RowGroupCount};

impl RowStore for TapRows {
    fn insert(&self, table: &str, values: Row) -> StorageResult<RowHandle> {
        self.around(Op::Insert, table, || self.inner.insert(table, values))
    }

    fn upsert(&self, table: &str, values: Row, conflict_columns: &[String]) -> StorageResult<RowHandle> {
        self.around(Op::Upsert, table, || self.inner.upsert(table, values, conflict_columns))
    }

    fn update(&self, table: &str, values: Row, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.around(Op::Update, table, || self.inner.update(table, values, predicate))
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.around(Op::Delete, table, || self.inner.delete(table, predicate))
    }

    fn insert_sync(&self, table: &str, values: Row) -> StorageResult<RowHandle> {
        self.around(Op::InsertSync, table, || self.inner.insert_sync(table, values))
    }

    fn upsert_sync(&self, table: &str, values: Row, conflict_columns: &[String]) -> StorageResult<RowHandle> {
        self.around(Op::UpsertSync, table, || self.inner.upsert_sync(table, values, conflict_columns))
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.around(Op::DeleteSync, table, || self.inner.delete_sync(table, predicate))
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.around(Op::Query, table, || self.inner.query(table, predicate, order_by, limit, offset))
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.around(Op::QueryProjected, table, || {
            self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
        })
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.around(Op::Count, table, || self.inner.count(table, predicate))
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<RowGroupCount>> {
        self.around(Op::CountGrouped, table, || self.inner.count_grouped(table, group_by, predicate))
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
        self.around(Op::QueryProjectedSkipCorrupt, table, || {
            self.inner.query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
        })
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.around(Op::QuerySkipCorrupt, table, || {
            self.inner.query_skip_corrupt(table, predicate, order_by, limit, offset)
        })
    }

    fn query_as_of(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        as_of: Option<AsOfCoordinate>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.around(Op::QueryAsOf, table, || {
            self.inner.query_as_of(table, predicate, order_by, limit, offset, as_of)
        })
    }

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
        self.around(Op::QueryProjectedAsOf, table, || {
            self.inner.query_projected_as_of(table, columns, predicate, order_by, limit, offset, as_of)
        })
    }

    fn query_skip_corrupt_as_of(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        as_of: Option<AsOfCoordinate>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.around(Op::QuerySkipCorruptAsOf, table, || {
            self.inner.query_skip_corrupt_as_of(table, predicate, order_by, limit, offset, as_of)
        })
    }
}
