//! The row store a shadow mutation body receives: every call is a gated
//! session operation, and writes to SynapseKit's own tables are refused
//! so they go through the store's participants.

use super::ShadowSession;
use persistence_kit::{
    GroupKey, OrderClause, RowGroupCount, RowHandle, RowStore, StoragePredicate, StorageResult,
    StorageRow, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(super) struct ShadowMutationRows {
    pub(super) session: Arc<ShadowSession>,
}

impl RowStore for ShadowMutationRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        let _operation = self.session.enter()?;
        self.session.check_write(table)?;
        self.session.rows.insert(table, values)
    }

    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflict_columns: &[String]) -> StorageResult<RowHandle> {
        let _operation = self.session.enter()?;
        self.session.check_write(table)?;
        self.session.rows.upsert(table, values, conflict_columns)
    }

    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        let _operation = self.session.enter()?;
        self.session.check_write(table)?;
        self.session.rows.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        let _operation = self.session.enter()?;
        self.session.check_write(table)?;
        self.session.rows.delete(table, predicate)
    }

    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        let _operation = self.session.enter()?;
        self.session.check_write(table)?;
        self.session.rows.insert_sync(table, values)
    }

    fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflict_columns: &[String]) -> StorageResult<RowHandle> {
        let _operation = self.session.enter()?;
        self.session.check_write(table)?;
        self.session.rows.upsert_sync(table, values, conflict_columns)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        let _operation = self.session.enter()?;
        self.session.check_write(table)?;
        self.session.rows.delete_sync(table, predicate)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        let _operation = self.session.enter()?;
        self.session.rows.count(table, predicate)
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<RowGroupCount>> {
        let _operation = self.session.enter()?;
        self.session.rows.count_grouped(table, group_by, predicate)
    }

    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order_by: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        let _operation = self.session.enter()?;
        self.session.rows.query(table, predicate, order_by, limit, offset)
    }

    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order_by: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        let _operation = self.session.enter()?;
        self.session.rows.query_projected(table, columns, predicate, order_by, limit, offset)
    }

    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order_by: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        let _operation = self.session.enter()?;
        self.session.rows.query_skip_corrupt(table, predicate, order_by, limit, offset)
    }

    fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order_by: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        let _operation = self.session.enter()?;
        self.session.rows.query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }

    // Temporal defaults reject historical coordinates without I/O and route
    // present reads through the gated forwards above.
}
