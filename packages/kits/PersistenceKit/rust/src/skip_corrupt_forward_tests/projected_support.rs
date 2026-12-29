//! The unselected-cell backing store and the id-only row check the projected-read tests share.

use crate::error::{StorageError, StorageResult};
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{RowHandle, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use uuid::Uuid;

/// Two rows of one table. `unreadable` has a `name` cell that does not decode;
/// `readable` decodes in full. A full read raises on the unreadable row, and so
/// does a projection that names `name` or is empty (an empty projection is a
/// full read), as the SQLite and PostgreSQL row stores do. A projection of `id`
/// alone never decodes `name`, so it returns both rows narrowed to `id`.
/// `projected_reads` counts calls to `query_projected`, so a test can tell a
/// forwarded projection from one a wrapper answered some other way.
pub(super) struct UnselectedCellStore {
    readable: Uuid,
    unreadable: Uuid,
    pub(super) projected_reads: AtomicUsize,
}

impl UnselectedCellStore {
    pub(super) fn new(readable: Uuid, unreadable: Uuid) -> Self {
        UnselectedCellStore { readable, unreadable, projected_reads: AtomicUsize::new(0) }
    }

    /// The error a read that decodes `name` on the unreadable row raises.
    fn corrupt(table: &str) -> StorageError {
        StorageError::CorruptStoredValue {
            table: table.to_string(),
            column: "name".to_string(),
            stored_text: "unreadable".to_string(),
        }
    }

    /// The keys a predicate reaches: one for a key read, both otherwise.
    fn keys_for(&self, predicate: Option<&StoragePredicate>) -> Vec<Uuid> {
        match predicate {
            Some(StoragePredicate::Eq(_, TypedValue::Uuid(key))) => {
                [self.readable, self.unreadable].into_iter().filter(|id| id == key).collect()
            }
            _ => vec![self.readable, self.unreadable],
        }
    }
}

/// The readable row in full: `id` and `name`.
fn full_row(id: Uuid) -> StorageRow {
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("name".to_string(), TypedValue::Text("ok".to_string()));
    StorageRow::new(values)
}

/// A row holding only the `id` column.
fn id_only_row(id: Uuid) -> StorageRow {
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    StorageRow::new(values)
}

impl RowStore for UnselectedCellStore {
    fn insert(&self, table: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        Ok(RowHandle::new(table, Uuid::new_v4()))
    }
    fn upsert(&self, table: &str, _: BTreeMap<String, TypedValue>, _: &[String]) -> StorageResult<RowHandle> {
        Ok(RowHandle::new(table, Uuid::new_v4()))
    }
    fn update(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &StoragePredicate) -> StorageResult<usize> {
        Ok(0)
    }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        Ok(0)
    }
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        match predicate {
            Some(StoragePredicate::Eq(_, TypedValue::Uuid(key))) if *key == self.readable => {
                Ok(vec![full_row(self.readable)])
            }
            _ => Err(Self::corrupt(table)),
        }
    }
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.projected_reads.fetch_add(1, Ordering::SeqCst);
        if columns.is_empty() || columns.contains(&"name") {
            return Err(Self::corrupt(table));
        }
        Ok(self.keys_for(predicate).into_iter().map(id_only_row).collect())
    }
    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        Ok(2)
    }
}

/// Each row holds exactly the `id` column, and the rows are the `expected` ids.
pub(super) fn assert_id_only_rows(rows: &[StorageRow], expected: &[Uuid], label: &str) {
    let mut got: Vec<Uuid> = rows
        .iter()
        .map(|row| {
            let names: Vec<&str> = row.values.keys().map(String::as_str).collect();
            assert_eq!(names, vec!["id"], "{label}: only the named column is returned");
            match row.get("id") {
                Some(TypedValue::Uuid(id)) => *id,
                other => panic!("{label}: the id reads as {other:?}"),
            }
        })
        .collect();
    got.sort();
    let mut want = expected.to_vec();
    want.sort();
    assert_eq!(got, want, "{label}: the rows");
}
