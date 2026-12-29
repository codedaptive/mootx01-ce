//! InMemoryRowStore key resolution: the upsert conflict hit, the storage slot and the announced key.

use super::InMemoryRowStore;
use crate::inmemory::stored_eq::stored_eq;
use crate::inmemory::stored_row_key::StoredRowKey;
use crate::inmemory::table::Table;
use crate::types::{RowKey, TypedValue};
use std::collections::BTreeMap;

impl InMemoryRowStore {
    /// The upsert conflict hit: the first row, in `StoredRowKey` order, whose
    /// every conflict column holds a value `stored_eq` to the written one (a
    /// column absent on either side never matches).
    ///
    /// The candidates come from the first conflict column, in
    /// `conflict_columns` order, that is indexed and whose written value is
    /// `Text` or `Uuid`; every row that can pass holds that value there, so
    /// the first candidate that passes is the scan's first hit. With no such
    /// column (an empty conflict list included) every row is checked.
    pub(super) fn conflict_hit(
        &self,
        table: &Table,
        values: &BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> Option<StoredRowKey> {
        let conflicts = |row: &BTreeMap<String, TypedValue>| {
            self.count_evaluation();
            conflict_columns.iter().all(|col| match (row.get(col), values.get(col)) {
                (Some(a), Some(b)) => stored_eq(a, b),
                _ => false,
            })
        };
        let probe = conflict_columns.iter().find_map(|col| {
            values.get(col).and_then(|value| table.column_index.rows_matching(col, value))
        });
        match probe {
            Some(candidates) => candidates
                .into_iter()
                .find(|k| table.rows.get(k).is_some_and(|row| conflicts(row))),
            None => table.rows.iter().find(|(_, row)| conflicts(row)).map(|(k, _)| k.clone()),
        }
    }

    /// Resolve the storage slot and its primary-key text (`StoredRowKey`).
    /// With no declared primary key, always mint a unique slot: `row_id` may be
    /// duplicated and identifies changes, not storage slots.
    ///
    /// For a single-column PK, a UUID value is the slot key; text derives a stable
    /// key via `row_key_derivation::deterministic_row_key`, with its exact spelling
    /// stored alongside it. Composite PKs and other values (an integer key
    /// included) mint a slot, so rows sharing a composite key keep distinct
    /// slots; a composite or integer-keyed row's announced key is derived from
    /// its values in `change_key`, not from the slot. Stable
    /// single-PK keys keep federation spokes' HLC-ordering gates on one identity;
    /// see `row_key_derivation.rs` for the derivation rationale.
    pub(super) fn resolve_key(table: &Table, values: &BTreeMap<String, TypedValue>) -> StoredRowKey {
        if table.declaration.primary_key.len() == 1 {
            let pk = &table.declaration.primary_key[0];
            match values.get(pk) {
                Some(TypedValue::Uuid(u)) => {
                    return StoredRowKey { row_key: *u, primary_text: Some(u.to_string().to_uppercase()) }
                }
                Some(TypedValue::Text(s)) => {
                    return StoredRowKey {
                        row_key: crate::row_key_derivation::deterministic_row_key(s),
                        primary_text: Some(s.clone()),
                    }
                }
                _ => {}
            }
        }
        StoredRowKey { row_key: uuid::Uuid::new_v4(), primary_text: None }
    }

    /// Resolve the announced key without moving the storage slot. The first
    /// declared column supplies a UUID/UUID-text key; a single TEXT key also
    /// derives other text deterministically, including after a key rewrite, and
    /// a single key declared Int derives `row_key_derivation::integer_row_key`
    /// from an integer value. A composite key whose first column holds no UUID
    /// derives `row_key_derivation::composite_row_key` from all its key columns.
    /// Any other single-column key reuses its per-row minted slot key,
    /// keeping that mint stable across insert, update and delete. Keyless rows
    /// announce only a decoded row_id; callers supply an insert/handle mint if needed.
    pub(super) fn change_key(
        table: &Table,
        values: &BTreeMap<String, TypedValue>,
        stored_key: &StoredRowKey,
    ) -> Option<RowKey> {
        let primary_key = &table.declaration.primary_key;
        let column = primary_key.first().map(String::as_str).unwrap_or("row_id");
        match values.get(column) {
            Some(TypedValue::Uuid(key)) => return Some(*key),
            Some(TypedValue::Text(text)) => {
                if let Some(key) = crate::row_key_derivation::parse_uuid_text(text) {
                    return Some(key);
                }
                if primary_key.len() == 1 {
                    return Some(crate::row_key_derivation::deterministic_row_key(text));
                }
            }
            Some(TypedValue::Int(value)) if crate::row_key_derivation::keys_by_integer(&table.declaration) => {
                return Some(crate::row_key_derivation::integer_row_key(*value));
            }
            _ => {}
        }
        match primary_key.len() {
            0 => None,
            1 => Some(stored_key.row_key),
            _ => Some(crate::row_key_derivation::composite_row_key(primary_key, values)),
        }
    }
}
