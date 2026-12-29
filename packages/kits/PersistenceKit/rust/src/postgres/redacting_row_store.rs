use super::*;
use crate::{GroupKey, RowGroupCount};
use substrate_types::AsOfCoordinate;

pub(super) struct RedactingRowStore {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) forms: Arc<PostgresSecretForms>,
}

impl RowStore for RedactingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values).map_err(|e| e.redacted(&self.forms))
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns).map_err(|e| e.redacted(&self.forms))
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate).map_err(|e| e.redacted(&self.forms))
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate).map_err(|e| e.redacted(&self.forms))
    }

    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert_sync(table, values).map_err(|e| e.redacted(&self.forms))
    }

    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert_sync(table, values, conflict_columns).map_err(|e| e.redacted(&self.forms))
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete_sync(table, predicate).map_err(|e| e.redacted(&self.forms))
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order_by, limit, offset).map_err(|e| e.redacted(&self.forms))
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
        self.inner
            .query_projected(table, columns, predicate, order_by, limit, offset)
            .map_err(|e| e.redacted(&self.forms))
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate).map_err(|e| e.redacted(&self.forms))
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<RowGroupCount>> {
        self.inner.count_grouped(table, group_by, predicate).map_err(|e| e.redacted(&self.forms))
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
        self.inner
            .query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
            .map_err(|e| e.redacted(&self.forms))
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner
            .query_skip_corrupt(table, predicate, order_by, limit, offset)
            .map_err(|e| e.redacted(&self.forms))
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
        self.inner
            .query_as_of(table, predicate, order_by, limit, offset, as_of)
            .map_err(|e| e.redacted(&self.forms))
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
        self.inner
            .query_projected_as_of(table, columns, predicate, order_by, limit, offset, as_of)
            .map_err(|e| e.redacted(&self.forms))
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
        self.inner
            .query_skip_corrupt_as_of(table, predicate, order_by, limit, offset, as_of)
            .map_err(|e| e.redacted(&self.forms))
    }
}
