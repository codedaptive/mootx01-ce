// codechi:test zut
use super::skipping::Skipping;
use persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;

impl RowStore for Skipping<Arc<dyn RowStore>> {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.base.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        self.base.upsert(table, values, columns)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.base.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.base.delete(table, predicate)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.base.count(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.base.query(table, predicate, order, limit, offset)
    }
    fn query_projected_skip_corrupt(
        &self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>,
        order: &[OrderClause], limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        let (mut rows, skipped) = self.base.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset)?;
        let count = rows.len();
        if table == "drawers" {
            rows.retain(|row| !matches!(row.get("id"), Some(TypedValue::Text(id)) if self.ids.contains(&id.as_str())));
        }
        let total = skipped + (count - rows.len());
        Ok((rows, total))
    }
}
