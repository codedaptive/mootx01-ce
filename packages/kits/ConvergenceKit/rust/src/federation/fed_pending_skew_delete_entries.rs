use super::*;

/// Drop every held `_fed_pending_skew` record for `row_keys` of `table_name`,
/// inside the caller's transaction, and return how many entries were removed.
///
/// The skew queue holds one entry per (table, row key, HLC), so several
/// entries may drop for one key. The Rust port writes the lowercase key and
/// the Swift port the uppercase key; both spellings are matched. Duplicate
/// keys are ignored, and an empty `row_keys` returns 0 without touching
/// storage.
///
/// The deletes run through `txn`'s row store with `delete_sync`, so a rollback
/// of the caller's transaction keeps the entries. Every storage error is
/// returned unchanged.
///
/// No declaration check is made here (SPEC B-12): the caller must have enabled
/// a `FederationSyncEngine` on the same storage, which opens the Federation
/// side schema, before calling. Otherwise the storage's own error for the
/// missing table is returned.
pub fn fed_pending_skew_delete_entries(
    txn: &dyn StorageTransaction,
    table_name: &str,
    row_keys: &[Uuid],
) -> StorageResult<usize> {
    fed_side_table_delete_by_key(txn, FED_PENDING_SKEW_TABLE, table_name, row_keys)
}
