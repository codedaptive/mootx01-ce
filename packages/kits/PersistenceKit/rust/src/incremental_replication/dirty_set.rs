//! DirtySet: the thread-safe accumulator of row, table and unresolvable dirt.

mod drain;

use super::DirtyKey;
use crate::observer::{StorageEvent, TableChange};
use crate::schema::SchemaDeclaration;
use crate::types::TypedValue;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

// MARK: - DirtySet

/// Thread-safe accumulator for dirty (table, pk) pairs.
///
/// Populated by the observer-consumer thread via `accumulate`; drained
/// before each sync run via `drain`.
pub struct DirtySet {
    entries: Mutex<BTreeSet<DirtyKey>>,
    /// Tables with an observed change whose row could not be identified.
    /// See `DirtyDrain::rescan_tables`.
    rescan_tables: Mutex<BTreeSet<String>>,
    /// Tables with an observed change that can be neither identified nor
    /// reconciled. See `DirtyDrain::unresolvable_tables`.
    unresolvable_tables: Mutex<BTreeSet<String>>,
    /// Primary-key column names per table, from the schema at session start.
    primary_keys: BTreeMap<String, Vec<String>>,
}

impl DirtySet {
    pub fn new(schema: &SchemaDeclaration) -> Self {
        let primary_keys = schema
            .tables
            .iter()
            .map(|t| (t.name.clone(), t.primary_key.clone()))
            .collect();
        DirtySet {
            entries: Mutex::new(BTreeSet::new()),
            rescan_tables: Mutex::new(BTreeSet::new()),
            unresolvable_tables: Mutex::new(BTreeSet::new()),
            primary_keys,
        }
    }

    /// Record a change for replication.
    ///
    /// BINDING INVARIANT: a change this method observes is never treated as no
    /// change. It resolves to one of three outcomes, and the two fallbacks are
    /// the reason updates and deletes reach the replica at all:
    ///
    /// 1. **Row dirt.** The change carried every primary-key column, so the
    ///    exact row is recorded. Inserts, updates, and deletes all add the same
    ///    DirtyKey — there is no tombstone sentinel type. At sync time the
    ///    re-scan determines intent: absent in the source means delete at the
    ///    destination, present means upsert.
    /// 2. **Table dirt.** `values` is `None` or missing a primary-key column,
    ///    or an update has unknown changed columns or names a primary-key column
    ///    among them (ASCII case-insensitively). A post-update key alone cannot
    ///    identify the former row. Reconcile the whole table to remove that row
    ///    at the destination as well as upserting the current row. Deletes and
    ///    undecodable update rows also take this path, so tombstoning, withdrawal
    ///    and erasure propagate even without a nameable row.
    /// 3. **Unresolvable.** The table declares no primary key, so there is no
    ///    column set to reconcile source against destination on. Recorded as
    ///    unresolvable, which holds the audit watermark back for the cycle
    ///    rather than letting it advance past work that was not done.
    ///
    /// A change for a table absent from this session's schema is still ignored:
    /// that table is not ours to replicate, which is a scope judgement, not a
    /// failure to resolve.
    pub fn accumulate(&self, change: &TableChange) {
        let pk_cols = match self.primary_keys.get(&change.table) {
            Some(cols) => cols,
            None => return, // not our table to replicate
        };
        if pk_cols.is_empty() {
            // No declared primary key: neither naming nor reconciliation is
            // possible. Surface it rather than swallowing it.
            self.unresolvable_tables
                .lock()
                .unwrap()
                .insert(change.table.clone());
            return;
        }
        // Only a known-stable update key permits row dirt: values carry the
        // post-update identity, which cannot reconcile a former primary key.
        let values = match &change.values {
            Some(v) if change.event != StorageEvent::Update
                || change.changed_columns.as_ref().is_some_and(|columns| {
                    !columns.iter().any(|column| pk_cols.iter().any(|pk| pk.eq_ignore_ascii_case(column)))
                }) => v,
            _ => {
                self.rescan_tables
                    .lock()
                    .unwrap()
                    .insert(change.table.clone());
                return;
            }
        };
        let mut pk_values: BTreeMap<String, TypedValue> = BTreeMap::new();
        for col in pk_cols {
            match values.get(col) {
                Some(v) => {
                    pk_values.insert(col.clone(), v.clone());
                }
                None => {
                    // Values present but not carrying the full key — same
                    // remedy as no values at all: the row is unnameable, the
                    // table is not.
                    self.rescan_tables
                        .lock()
                        .unwrap()
                        .insert(change.table.clone());
                    return;
                }
            }
        }
        let key = DirtyKey::new(change.table.clone(), pk_values);
        self.entries.lock().unwrap().insert(key);
    }
}
