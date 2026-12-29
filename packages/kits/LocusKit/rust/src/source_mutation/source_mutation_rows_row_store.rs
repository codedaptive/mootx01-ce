use super::source_mutation_rows::SourceMutationRows;
use persistence_kit::error::StorageResult;
use persistence_kit::{GroupKey, OrderClause, RowGroupCount, RowHandle, RowStore, StoragePredicate, StorageRow, TypedValue};
use std::collections::BTreeMap;

impl RowStore for SourceMutationRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        let id = values.get("id").cloned();
        let result = self.base.insert(table, values)?;
        if table == "drawers" { self.notify(None, self.row(id.as_ref())?.as_ref())?; }
        Ok(result)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> {
        let id = values.get("id").cloned();
        let before = if table == "drawers" { self.row(id.as_ref())? } else { None };
        let result = self.base.upsert(table, values, conflicts)?;
        if table == "drawers" { self.notify(before.as_ref(), self.row(id.as_ref())?.as_ref())?; }
        Ok(result)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        if table != "drawers" || !["content", "parent_node_id", "adjectiveBitmap", "tombstonedAt"].iter().any(|k| values.contains_key(*k)) { return self.base.update(table, values, predicate); }
        let before = self.base.query(table, Some(predicate), &[], None, None)?;
        let result = self.base.update(table, values, predicate)?;
        for row in &before { self.notify(Some(row), self.row(row.get("id"))?.as_ref())?; }
        Ok(result)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        let before = if table == "drawers" { self.base.query(table, Some(predicate), &[], None, None)? } else { vec![] };
        let result = self.base.delete(table, predicate)?;
        for row in &before { self.notify(Some(row), None)?; }
        Ok(result)
    }
    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        let id = values.get("id").cloned();
        let result = self.base.insert_sync(table, values)?;
        if table == "drawers" { self.notify(None, self.row(id.as_ref())?.as_ref())?; }
        Ok(result)
    }
    fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> {
        let id = values.get("id").cloned();
        let before = if table == "drawers" { self.row(id.as_ref())? } else { None };
        let result = self.base.upsert_sync(table, values, conflicts)?;
        if table == "drawers" { self.notify(before.as_ref(), self.row(id.as_ref())?.as_ref())?; }
        Ok(result)
    }
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        let before = if table == "drawers" { self.base.query(table, Some(predicate), &[], None, None)? } else { vec![] };
        let result = self.base.delete_sync(table, predicate)?;
        for row in &before { self.notify(Some(row), None)?; }
        Ok(result)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.base.query(table, predicate, order, limit, offset) }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> { self.base.count(table, predicate) }
    fn count_grouped(&self, table: &str, group_by: &GroupKey, predicate: Option<&StoragePredicate>) -> StorageResult<Vec<RowGroupCount>> { self.base.count_grouped(table, group_by, predicate) }
    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.base.query_projected(table, columns, predicate, order, limit, offset) }
    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_skip_corrupt(table, predicate, order, limit, offset) }
    fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset) }
    fn query_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.base.query_as_of(table, predicate, order, limit, offset, as_of) }
    fn query_projected_as_of(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.base.query_projected_as_of(table, columns, predicate, order, limit, offset, as_of) }
    fn query_skip_corrupt_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_skip_corrupt_as_of(table, predicate, order, limit, offset, as_of) }
}
