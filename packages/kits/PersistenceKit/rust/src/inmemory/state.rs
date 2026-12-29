//! State: the whole in-memory store behind one mutex, snapshotted for rollback.

use super::table::Table;
use crate::audit_log::AuditEvent;
use crate::observer::{BlobChange, TableChange};
use std::collections::BTreeMap;

// ----- internal state -----

#[derive(Clone, Default)]
pub(super) struct State {
    pub(super) schema_version: i32,
    pub(super) kit_schema_versions: Option<BTreeMap<String, i32>>,
    pub(super) tables: BTreeMap<String, Table>,
    pub(super) blobs: BTreeMap<String, Vec<u8>>,
    pub(super) audit_events: Vec<AuditEvent>,
    /// Virtual table existence outlives its values, as SQL tables do. Kept in
    /// State so whole-state snapshots roll back first-write materialization.
    pub(super) blob_table_exists: bool,
    pub(super) audit_table_exists: bool,
    // Notification isolation: buffer notifications during
    // a transaction so rolled-back writes never reach observers.
    //
    // `in_transaction` is part of State so the snapshot taken before the
    // transaction (when `in_transaction = false`) automatically resets this
    // field on rollback — no separate cleanup needed on the error path.
    pub(super) in_transaction: bool,
    /// Row change events buffered while `in_transaction = true`. Drained and
    /// emitted to the hub on commit; discarded on rollback via snapshot restore.
    pub(super) pending_row_events: Vec<TableChange>,
    /// Blob change events buffered while `in_transaction = true`; the blob hub's
    /// counterpart of `pending_row_events`.
    pub(super) pending_blob_events: Vec<BlobChange>,
}

impl State {
    /// The version the ledger records for `kit_id`: 0 when the ledger is
    /// absent or holds no row for the kit.
    pub(super) fn kit_version(&self, kit_id: &str) -> i32 {
        self.kit_schema_versions.as_ref().and_then(|m| m.get(kit_id).copied()).unwrap_or(0)
    }

    pub(super) fn ledger_mut(&mut self) -> &mut BTreeMap<String, i32> {
        self.kit_schema_versions.get_or_insert_with(BTreeMap::new)
    }
}
