//! InMemoryRowStore::upsert_impl: the upsert write, with an explicit ChangeOrigin.

use super::InMemoryRowStore;
use crate::error::{StorageError, StorageResult};
use crate::inmemory::materialize_generated::materialize_generated;
use crate::observer::{ChangeOrigin, StorageEvent, TableChange};
use crate::types::{RowHandle, TypedValue};
use std::collections::BTreeMap;

impl InMemoryRowStore {
    pub(super) fn upsert_impl(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
        origin: ChangeOrigin,
    ) -> StorageResult<RowHandle> {
        let (key, event, emitted_values, changed_cols, in_txn, record_change) = {
            let mut state = self.state.lock().unwrap();
            let t = state
                .tables
                .get_mut(table)
                .ok_or_else(|| StorageError::InvalidQuery {
                    detail: format!("upsert: table {} not found", table),
                })?;
            let existing_key = self.conflict_hit(t, &values, conflict_columns);
            let generated = t.declaration.generated_columns.clone();
            let (key, ev, vals, changed, record_change) = if let Some(k) = existing_key {
                // A keyless hit decodes written row_id first, then the stored
                // row_id BEFORE the write, even when the write replaces it with junk.
                let announced_key = Self::change_key(t, &values, &k).or_else(|| {
                    if t.declaration.primary_key.is_empty() {
                        Self::change_key(t, t.rows.get(&k).unwrap(), &k)
                    } else {
                        None
                    }
                });
                // S-76: without either row_id, mint a fresh handle, not a change
                // or the existing slot key. The row is still updated below.
                let key = announced_key.unwrap_or_else(uuid::Uuid::new_v4);
                // Match ON CONFLICT DO NOTHING by statement shape, not equality.
                // Identical non-conflict values still execute an update.
                if values.keys().all(|column| conflict_columns.contains(column)) {
                    return Ok(RowHandle::new(table, key));
                }
                let row = t.rows.get_mut(&k).unwrap();
                // Capture old values before mutation for changedColumns diff.
                let old_row = row.clone();
                for (col, v) in values.into_iter() {
                    row.insert(col, v);
                }
                materialize_generated(&generated, row);
                let merged = row.clone();
                // The write may have rewritten an indexed column: move the
                // row's index entries from its old values to its merged ones.
                t.column_index.remove(&k, &old_row);
                t.column_index.add(&k, &merged);
                // changedColumns = columns whose value differs from the pre-upsert row.
                let changed: std::collections::HashSet<String> = merged
                    .keys()
                    .filter(|col| old_row.get(*col) != merged.get(*col))
                    .cloned()
                    .collect();
                (key, StorageEvent::Update, merged, changed, announced_key.is_some())
            } else {
                let stored_key = Self::resolve_key(t, &values);
                // A miss needs an insert change key even without a decodable row_id.
                let key = Self::change_key(t, &values, &stored_key).unwrap_or(stored_key.row_key);
                let mut stored = values;
                materialize_generated(&generated, &mut stored);
                // The conflict search matched no row, but the new row's slot may
                // still be held (the conflict columns need not be the key), and
                // the insert then replaces that row: drop its index entries first.
                if let Some(displaced) = t.rows.insert(stored_key.clone(), stored.clone()) {
                    t.column_index.remove(&stored_key, &displaced);
                }
                t.column_index.add(&stored_key, &stored);
                // changedColumns for upsert-as-insert = all stored column names.
                let changed: std::collections::HashSet<String> = stored.keys().cloned().collect();
                (key, StorageEvent::Insert, stored, changed, true)
            };
            // Buffer only keyed changes if in a transaction.
            let in_txn = state.in_transaction;
            if in_txn && record_change {
                state.pending_row_events.push(TableChange {
                    table: table.to_string(),
                    event: ev,
                    row_key: Some(key),
                    values: Some(vals.clone()),
                    hlc: None,
                    origin,
                    changed_columns: Some(changed.clone()),
                });
            }
            (key, ev, vals, changed, in_txn, record_change)
        };
        if !in_txn && record_change {
            self.hub.emit(TableChange {
                table: table.to_string(),
                event,
                row_key: Some(key),
                values: Some(emitted_values),
                hlc: None,
                origin,
                changed_columns: Some(changed_cols),
            });
        }
        Ok(RowHandle::new(table, key))
    }
}
