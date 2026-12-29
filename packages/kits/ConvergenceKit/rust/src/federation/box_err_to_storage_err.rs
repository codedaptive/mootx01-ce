use super::*;

/// Wrap an arbitrary boxed error — the return type of the `write_fed_*`
/// side-table helpers (`write_fed_sync_hlc`, `write_fed_tombstone_hlc`,
/// `write_fed_column_hlcs`) — as a `StorageError` so it can propagate through
/// a `Storage::transaction` closure, whose signature is constrained to
/// `FnMut(&dyn StorageTransaction) -> StorageResult<()>`.
pub(super) fn box_err_to_storage_err(e: Box<dyn std::error::Error + Send + Sync>) -> StorageError {
    StorageError::BackendError { underlying: e.to_string() }
}
