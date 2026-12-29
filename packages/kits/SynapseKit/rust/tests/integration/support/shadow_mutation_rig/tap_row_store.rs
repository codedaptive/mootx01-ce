//! `impl RowStore for TapRows`: every row call logged, then forwarded.

use super::*;

impl RowStore for TapRows {
    fn insert(&self, table: &str, values: Row) -> StorageResult<RowHandle> {
        self.around(|| self.inner.insert(table, values))
    }

    fn upsert(&self, table: &str, values: Row, conflict_columns: &[String]) -> StorageResult<RowHandle> {
        self.around(|| self.inner.upsert(table, values, conflict_columns))
    }

    fn update(&self, table: &str, values: Row, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.around(|| self.inner.update(table, values, predicate))
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.around(|| self.inner.delete(table, predicate))
    }

    fn insert_sync(&self, table: &str, values: Row) -> StorageResult<RowHandle> {
        self.around(|| self.inner.insert_sync(table, values))
    }

    fn upsert_sync(&self, table: &str, values: Row, conflict_columns: &[String]) -> StorageResult<RowHandle> {
        self.around(|| self.inner.upsert_sync(table, values, conflict_columns))
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.around(|| self.inner.delete_sync(table, predicate))
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.around(|| self.inner.query(table, predicate, order_by, limit, offset))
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
        self.around(|| self.inner.query_projected(table, columns, predicate, order_by, limit, offset))
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.around(|| self.inner.count(table, predicate))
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
        self.around(|| self.inner.query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset))
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.around(|| self.inner.query_skip_corrupt(table, predicate, order_by, limit, offset))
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
        self.around(|| self.inner.query_as_of(table, predicate, order_by, limit, offset, as_of))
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
        self.around(|| self.inner.query_projected_as_of(table, columns, predicate, order_by, limit, offset, as_of))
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
        self.around(|| self.inner.query_skip_corrupt_as_of(table, predicate, order_by, limit, offset, as_of))
    }
}
