//! InMemoryRowStore::delete_impl: the delete write, with an explicit ChangeOrigin.

use super::InMemoryRowStore;
use crate::error::{validate_text_predicate_columns, StorageError, StorageResult};
use crate::inmemory::stored_row_key::StoredRowKey;
use crate::observer::{ChangeOrigin, StorageEvent, TableChange};
use crate::predicate::StoragePredicate;
use crate::types::{RowKey, TypedValue};
use std::collections::BTreeMap;

impl InMemoryRowStore {
    pub(super) fn delete_impl(
        &self,
        table: &str,
        predicate: &StoragePredicate,
        origin: ChangeOrigin,
    ) -> StorageResult<usize> {
        let mut notifications: Vec<(RowKey, BTreeMap<String, TypedValue>)> = Vec::new();
        let (count, in_txn) = {
            let mut state = self.state.lock().unwrap();
            validate_text_predicate_columns(table, Some(predicate), |c| state.tables.get(table)?.declaration.declared_column_type(c))?;
            let t = state
                .tables
                .get_mut(table)
                .ok_or_else(|| StorageError::InvalidQuery {
                    detail: format!("delete: table {} not found", table),
                })?;
            if t.declaration.append_only {
                return Err(StorageError::AppendOnlyViolation {
                    table: table.to_string(),
                });
            }
            // The matches come from `select` (index path or scan), in the
            // scan's order, so the notifications built from them do too.
            let matching: Vec<(StoredRowKey, BTreeMap<String, TypedValue>)> = self
                .select(t, Some(predicate))
                .into_iter()
                .map(|(k, row)| (k.clone(), row.clone()))
                .collect();
            for (k, row) in &matching {
                t.rows.remove(k);
                t.column_index.remove(k, row);
                // A keyless row without a decodable row_id is removed and counted
                // without a change. Composite keys still carry the full row values.
                if let Some(key) = Self::change_key(t, row, k) {
                    notifications.push((key, row.clone()));
                }
            }
            // Buffer notifications when inside a transaction.
            let in_txn = state.in_transaction;
            if in_txn {
                for (key, row) in &notifications {
                    state.pending_row_events.push(TableChange {
                        table: table.to_string(),
                        event: StorageEvent::Delete,
                        row_key: Some(*key),
                        values: Some(row.clone()),
                        hlc: None,
                        origin,
                        // changedColumns for delete = None.
                        changed_columns: None,
                    });
                }
            }
            (matching.len(), in_txn)
        };
        if !in_txn {
            for (key, row) in notifications {
                self.hub.emit(TableChange {
                    table: table.to_string(),
                    event: StorageEvent::Delete,
                    row_key: Some(key),
                    values: Some(row),
                    hlc: None,
                    origin,
                    // changedColumns for delete = None.
                    changed_columns: None,
                });
            }
        }
        Ok(count)
    }
}
