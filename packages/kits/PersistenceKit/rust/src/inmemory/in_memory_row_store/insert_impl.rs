//! InMemoryRowStore::insert_impl: the insert write, with an explicit ChangeOrigin.

use super::InMemoryRowStore;
use crate::error::{StorageError, StorageResult};
use crate::inmemory::materialize_generated::materialize_generated;
use crate::observer::{ChangeOrigin, StorageEvent, TableChange};
use crate::types::{RowHandle, TypedValue};
use std::collections::BTreeMap;

impl InMemoryRowStore {
    // ----------------------------------------------------------------
    // Private helpers — write with explicit ChangeOrigin
    //
    // `insert`, `upsert`, and `delete` delegate to `insert_impl` (here),
    // `upsert_impl` (upsert_impl.rs) and `delete_impl` (delete_impl.rs) with
    // Local; the `_sync` trait overrides delegate to them with SyncApply so that
    // ConvergenceKit's outbox observer can suppress inbound-apply writes
    // via `change.origin == ChangeOrigin::SyncApply` (I-10, WC2).
    // ----------------------------------------------------------------

    pub(super) fn insert_impl(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        origin: ChangeOrigin,
    ) -> StorageResult<RowHandle> {
        let (key, stored, changed, in_txn) = {
            let mut state = self.state.lock().unwrap();
            let t = state
                .tables
                .get_mut(table)
                .ok_or_else(|| StorageError::InvalidQuery {
                    detail: format!("insert: table {} not found", table),
                })?;
            let stored_key = Self::resolve_key(t, &values);
            if t.rows.contains_key(&stored_key) {
                return Err(StorageError::DuplicateKey {
                    table: table.to_string(),
                    key: stored_key.row_key.to_string(),
                });
            }
            // Insert needs a change key even when a keyless row_id cannot decode.
            let key = Self::change_key(t, &values, &stored_key).unwrap_or(stored_key.row_key);
            let generated = t.declaration.generated_columns.clone();
            let mut stored = values;
            materialize_generated(&generated, &mut stored);
            // The duplicate check above guarantees this slot is empty, so the
            // insert displaces no row whose index entries would need dropping.
            t.column_index.add(&stored_key, &stored);
            t.rows.insert(stored_key, stored.clone());
            // changedColumns for insert = all stored column names.
            let changed: std::collections::HashSet<String> = stored.keys().cloned().collect();
            // Buffer notification if in a transaction.
            let in_txn = state.in_transaction;
            if in_txn {
                state.pending_row_events.push(TableChange {
                    table: table.to_string(),
                    event: StorageEvent::Insert,
                    row_key: Some(key),
                    values: Some(stored.clone()),
                    hlc: None,
                    origin,
                    changed_columns: Some(changed.clone()),
                });
            }
            (key, stored, changed, in_txn)
        };
        if !in_txn {
            self.hub.emit(TableChange {
                table: table.to_string(),
                event: StorageEvent::Insert,
                row_key: Some(key),
                values: Some(stored),
                hlc: None,
                origin,
                changed_columns: Some(changed),
            });
        }
        Ok(RowHandle::new(table, key))
    }
}
