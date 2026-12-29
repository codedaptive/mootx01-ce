use super::*;

/// Drop every queued `_fed_outbox` payload for `row_keys` of `table_name`,
/// inside the caller's transaction, and return how many entries were removed.
///
/// The outbox append (`fed_outbox_append`) coalesces to at most one entry per
/// (table, row key) per stored spelling, so the drop removes that queued
/// payload. The Rust port writes the lowercase key and the Swift port the
/// uppercase key; a storage written by both ports can hold one entry per
/// spelling, and the drop removes both. Duplicate keys are ignored, and an
/// empty `row_keys` returns 0 without touching storage.
///
/// The deletes run through `txn`'s row store with `delete_sync`, so a rollback
/// of the caller's transaction keeps the entries. Every storage error is
/// returned unchanged.
///
/// No declaration check is made here (SPEC B-12): the caller must have enabled
/// a `FederationSyncEngine` on the same storage, which opens the Federation
/// side schema, before calling. Otherwise the storage's own error for the
/// missing table is returned.
pub fn fed_outbox_delete_entries(
    txn: &dyn StorageTransaction,
    table_name: &str,
    row_keys: &[Uuid],
) -> StorageResult<usize> {
    fed_side_table_delete_by_key(txn, FED_OUTBOX_TABLE, table_name, row_keys)
}
