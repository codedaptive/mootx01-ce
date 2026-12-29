//! SQLite's deferred-checkpoint window (`Storage::with_deferred_checkpoints`).
//!
//! The outermost window raises the auto-checkpoint threshold to the caller's
//! bound (at least the default; an open bulk-write bracket keeps its own
//! bound), and its close restores the default unless a bulk-write bracket is
//! still open. The close runs however `block` ends: `Ok`, `Err`, or a panic
//! unwinding out of it.

use std::sync::PoisonError;

use super::{map_sql_err, SqliteStorage, WAL_AUTOCHECKPOINT_PAGES};
use crate::{StorageError, StorageResult};

const OP: &str = "with_deferred_checkpoints";

/// Open a deferred-checkpoint window of at least `wal_pages`, run `block`,
/// then close the window. The contract: `Storage::with_deferred_checkpoints`.
pub(super) fn with_deferred_checkpoints(
    storage: &SqliteStorage,
    wal_pages: i64,
    block: &mut dyn FnMut() -> StorageResult<()>,
) -> StorageResult<()> {
    {
        let mut inner = storage.inner.lock().map_err(|_| StorageError::BackendError {
            underlying: format!("{OP}: the connection lock is poisoned"),
        })?;
        inner.require_activated(OP)?;
        if inner.deferred_depth == 0 {
            inner.deferred_pages = wal_pages.max(WAL_AUTOCHECKPOINT_PAGES);
            // An open bulk-write bracket keeps the bound it set; its close applies this.
            if inner.bulk_depth == 0 {
                let pages = inner.deferred_pages;
                inner
                    .conn
                    .execute_batch(&format!("PRAGMA wal_autocheckpoint = {pages};"))
                    .map_err(|e| map_sql_err(e, "<wal_autocheckpoint>"))?;
            }
        }
        inner.deferred_depth += 1;
    }
    let mut unwind = Unwind { storage, armed: true };
    let result = block();
    unwind.armed = false;
    // The threshold is restored however `block` ended (on a panic, by
    // `Unwind`); on failure the restore's own error is dropped so the caller
    // sees `block`'s error.
    result.and(exit_deferred_checkpoints(storage))
}

/// Unwind guard: a panic out of `block` closes the window on the way out,
/// exactly as the normal close does, and the panic propagates. The normal
/// paths disarm it and close the window themselves.
struct Unwind<'a> {
    storage: &'a SqliteStorage,
    armed: bool,
}

impl Drop for Unwind<'_> {
    fn drop(&mut self) {
        if self.armed {
            // The close's error has no caller to reach: the panic does.
            let _ = exit_deferred_checkpoints(self.storage);
            // A panic while `block` held the lock poisoned it; the window is
            // closed, so later callers may use it.
            self.storage.inner.clear_poison();
        }
    }
}

/// Close one deferred-checkpoint window; the outermost restores the default
/// threshold unless a bulk-write bracket is still open (that bracket's close
/// restores it). No checkpoint runs, as in the Swift port's close.
///
/// It takes a poisoned lock as it is, so the unwind guard can close a window
/// whose `block` panicked while holding it.
fn exit_deferred_checkpoints(storage: &SqliteStorage) -> StorageResult<()> {
    let mut inner = storage.inner.lock().unwrap_or_else(PoisonError::into_inner);
    inner.deferred_depth -= 1;
    if inner.deferred_depth == 0 && inner.bulk_depth == 0 {
        inner
            .conn
            .execute_batch(&format!("PRAGMA wal_autocheckpoint = {WAL_AUTOCHECKPOINT_PAGES};"))
            .map_err(|e| map_sql_err(e, "<wal_autocheckpoint>"))?;
    }
    Ok(())
}
