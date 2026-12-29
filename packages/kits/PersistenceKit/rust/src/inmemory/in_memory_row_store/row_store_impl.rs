//! `impl RowStore for InMemoryRowStore`, kept whole: one trait impl, which Rust requires in one block.

use super::InMemoryRowStore;
use crate::error::{validate_projected_columns, validate_text_predicate_columns, StorageError, StorageResult};
use crate::inmemory::keep_columns::keep_columns;
use crate::inmemory::materialize_generated::materialize_generated;
use crate::inmemory::stored_row_key::StoredRowKey;
use crate::observer::{ChangeOrigin, StorageEvent, TableChange};
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{RowHandle, RowKey, StorageRow, TypedValue};
use std::collections::BTreeMap;

impl RowStore for InMemoryRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        self.insert_impl(table, values, ChangeOrigin::Local)
    }

    fn insert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        self.insert_impl(table, values, ChangeOrigin::SyncApply)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        self.upsert_impl(table, values, conflict_columns, ChangeOrigin::Local)
    }

    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        self.upsert_impl(table, values, conflict_columns, ChangeOrigin::SyncApply)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        // Notification payload: (key, merged_row, changed_columns).
        let mut notifications: Vec<(RowKey, BTreeMap<String, TypedValue>, std::collections::HashSet<String>)> = Vec::new();
        let (count, in_txn) = {
            let mut state = self.state.lock().unwrap();
            validate_text_predicate_columns(table, Some(predicate), |c| state.tables.get(table)?.declaration.declared_column_type(c))?;
            let t = state
                .tables
                .get_mut(table)
                .ok_or_else(|| StorageError::InvalidQuery {
                    detail: format!("update: table {} not found", table),
                })?;
            if t.declaration.append_only {
                return Err(StorageError::AppendOnlyViolation {
                    table: table.to_string(),
                });
            }
            let generated = t.declaration.generated_columns.clone();
            let mut count = 0;
            // Index path or scan (see `select`); either way the scan's order,
            // so the notifications come out in the same order.
            let matching_keys: Vec<StoredRowKey> = self
                .select(t, Some(predicate))
                .into_iter()
                .map(|(k, _)| k.clone())
                .collect();
            for k in matching_keys {
                let row = t.rows.get_mut(&k).unwrap();
                // Capture old values before mutation for changedColumns diff.
                // The pre-update row is available here without an extra read.
                let old_row = row.clone();
                for (col, v) in values.iter() {
                    row.insert(col.clone(), v.clone());
                }
                materialize_generated(&generated, row);
                let merged = row.clone();
                // The row keeps its slot but an indexed column may now hold
                // another value: move its index entries from the old values to
                // the new.
                t.column_index.remove(&k, &old_row);
                t.column_index.add(&k, &merged);
                let changed: std::collections::HashSet<String> = merged
                    .keys()
                    .filter(|col| old_row.get(*col) != merged.get(*col))
                    .cloned()
                    .collect();
                // Announce the post-update key without moving the storage slot.
                // A keyless row with no decodable row_id counts but emits nothing.
                if let Some(key) = Self::change_key(t, &merged, &k) {
                    notifications.push((key, merged, changed));
                }
                count += 1;
            }
            // Buffer notifications when inside a transaction.
            let in_txn = state.in_transaction;
            if in_txn {
                for (key, row, changed) in &notifications {
                    state.pending_row_events.push(TableChange {
                        table: table.to_string(),
                        event: StorageEvent::Update,
                        row_key: Some(*key),
                        values: Some(row.clone()),
                        hlc: None,
                        origin: ChangeOrigin::Local,
                        changed_columns: Some(changed.clone()),
                    });
                }
            }
            (count, in_txn)
        };
        if !in_txn {
            for (key, row, changed) in notifications {
                self.hub.emit(TableChange {
                    table: table.to_string(),
                    event: StorageEvent::Update,
                    row_key: Some(key),
                    values: Some(row),
                    hlc: None,
                    origin: ChangeOrigin::Local,
                    changed_columns: Some(changed),
                });
            }
        }
        Ok(count)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        self.delete_impl(table, predicate, ChangeOrigin::Local)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        self.delete_impl(table, predicate, ChangeOrigin::SyncApply)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let state = self.state.lock().unwrap();
        self.query_in(&state, table, predicate, order_by, limit, offset)
    }

    /// Projected read with the S-190 declaration check. InMemory holds typed
    /// values, so the read itself is the full-row query; the check runs first
    /// (safe identifiers, then every column named by the table declaration,
    /// generated columns included) and the rows are then cut to exactly the
    /// named keys. The check and the read run under one hold of the state lock,
    /// so a concurrent migration cannot change the table between them. A table
    /// with no declaration passes the check and the read reports it as not
    /// found, as for a full read.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if columns.is_empty() {
            return self.query(table, predicate, order_by, limit, offset);
        }
        let projected: Vec<String> = columns.iter().map(|c| c.to_string()).collect();
        let state = self.state.lock().map_err(|_| StorageError::BackendError {
            underlying: "query_projected: in-memory state lock poisoned".to_string(),
        })?;
        let declared = state
            .tables
            .get(table)
            .map(|t| t.declaration.projectable_column_names());
        validate_projected_columns(table, &projected, declared.as_ref())?;
        let rows = self.query_in(&state, table, predicate, order_by, limit, offset)?;
        Ok(rows.into_iter().map(|row| keep_columns(row, columns)).collect())
    }

    /// Lenient projected read. InMemory stores typed values, so no row can be
    /// corrupt and nothing is skipped: the result is `query_projected`'s rows
    /// with a skip count of 0. A declaration refusal fails the whole read, as in
    /// the strict path.
    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        let rows = self.query_projected(table, columns, predicate, order_by, limit, offset)?;
        Ok((rows, 0))
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        let state = self.state.lock().unwrap();
        validate_text_predicate_columns(table, predicate, |c| state.tables.get(table)?.declaration.declared_column_type(c))?;
        let t = state
            .tables
            .get(table)
            .ok_or_else(|| StorageError::InvalidQuery {
                detail: format!("count: table {} not found", table),
            })?;
        Ok(match predicate {
            Some(_) => self.select(t, predicate).len(),
            None => t.rows.len(),
        })
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &crate::GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<crate::RowGroupCount>> {
        self.count_grouped_impl(table, group_by, predicate)
    }
}
