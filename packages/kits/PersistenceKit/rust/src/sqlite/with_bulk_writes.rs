//! SQLite's bulk-write bracket (`Storage::with_bulk_writes_options`).
//!
//! The outermost bracket raises the auto-checkpoint threshold for the pass,
//! and its close restores the resting threshold and runs the pass's single
//! checkpoint. Opened with `BulkWriteOptions::RELAXED_DURABILITY`, it also
//! sets `PRAGMA synchronous = OFF`, and its close restores the saved level
//! first (a failure stays pending: `bulk_write_durability`). The close runs
//! however `block` ends: `Ok`, `Err`, or a panic.

use std::sync::{MutexGuard, PoisonError};

use super::{map_sql_err, Inner, SqliteStorage};
use crate::{BulkWriteOptions, StorageError, StorageResult};

const OP: &str = "with_bulk_writes";

/// Open a bulk-write bracket with `options`, run `block`, then close the
/// bracket. The contract: `Storage::with_bulk_writes_options`.
pub(super) fn with_bulk_writes(
    storage: &SqliteStorage,
    options: BulkWriteOptions,
    block: &mut dyn FnMut() -> StorageResult<()>,
) -> StorageResult<()> {
    enter_bulk_writes(storage, options)?;
    let mut unwind = Unwind { storage, armed: true };
    let result = block();
    unwind.armed = false;
    exit_bulk_writes(storage, result)
}

/// Open one bracket: refuse an unactivated storage before any PRAGMA, set the
/// PRAGMAs on the outermost bracket only, count the depth the close reads. A
/// failed opted-in entry leaves depth and the threshold as they were and
/// restores `synchronous`; a restore that fails stays pending (the threshold's
/// error is returned) and the next write's admission check retries it.
///
/// A durable entry takes no write turn: it writes no rows. An outermost
/// opted-in entry takes one before `inner` (the close's order), as a write
/// does: SQLite refuses to change `synchronous` inside an open transaction and
/// the connection is shared. The depth is read briefly before the turn, so a
/// nested opt-in never waits, and again under `inner`: a bracket another thread
/// opened meanwhile makes this one nested, and durable. Inside the caller's own
/// transaction SQLite's refusal fails it with `BackendError`. The admission
/// check retries a pending restore first (refusing the entry if it fails), so
/// an outermost entry reads the connection's own level; a nested entry inside
/// an opted-in bracket does not retry.
fn enter_bulk_writes(storage: &SqliteStorage, options: BulkWriteOptions) -> StorageResult<()> {
    let relaxes = options.relaxes_durability && lock_inner(storage)?.bulk_depth == 0;
    let _turn = relaxes.then(|| storage.tx_coord.write_turn());
    let mut inner = lock_inner(storage)?;
    inner.require_activated(OP)?;
    if inner.bulk_depth == 0 {
        if relaxes {
            inner.relax_bulk_synchronous()?;
        }
        let pages = inner.bulk_checkpoint_pages();
        if let Err(error) = inner
            .conn
            .execute_batch(&format!("PRAGMA wal_autocheckpoint = {pages};"))
            .map_err(|e| map_sql_err(e, "<wal_autocheckpoint>"))
        {
            if relaxes {
                inner.roll_back_relaxed_entry();
            }
            return Err(error);
        }
    }
    inner.bulk_depth += 1;
    Ok(())
}

fn lock_inner(storage: &SqliteStorage) -> StorageResult<MutexGuard<'_, Inner>> {
    storage.inner.lock().map_err(|_| StorageError::BackendError {
        underlying: format!("{OP}: the connection lock is poisoned"),
    })
}

/// Unwind guard: a panic out of `block` closes the bracket on the way out,
/// so the depth, the threshold, `synchronous` and the checkpoint come out as
/// a failed `block`'s would, and the panic propagates. Without it the depth
/// stays raised on a live connection and no later bracket ever checkpoints.
/// The normal paths disarm it and close the bracket themselves.
struct Unwind<'a> {
    storage: &'a SqliteStorage,
    armed: bool,
}

impl Drop for Unwind<'_> {
    fn drop(&mut self) {
        if self.armed {
            // The close's error has no caller to reach: the panic does.
            let _ = exit_bulk_writes(self.storage, Ok(()));
            // A panic while `block` held the lock poisoned it; the bracket is
            // closed, so later callers may use it.
            self.storage.inner.clear_poison();
        }
    }
}

/// Close one bulk-write bracket and give the call's result from `body`'s. The
/// outermost marks the opted-in bracket closed, restores a saved `synchronous`
/// level first (a failure stays pending for the next admission check), then
/// always the resting auto-checkpoint threshold (the default, or a deferred
/// bracket's), then the pass's single `wal_checkpoint(TRUNCATE)` (which also
/// returns the possibly multi-gigabyte WAL file to zero bytes) only if the
/// restore succeeded, so no checkpoint runs at OFF outside the bracket. The
/// result: `Inner::bulk_close_result`.
///
/// The whole close runs inside a write turn, taken before `inner`: a close
/// while another thread's transaction is open waits for that transaction's
/// COMMIT or ROLLBACK, then runs. Taking `inner` first would deadlock, because
/// the transaction owner's block needs `inner` for its sub-stores; the depth
/// decrement sits inside the turn because the depth is storage-wide. A
/// checkpoint a reader on another connection keeps from completing reports
/// "busy" through its result row instead of failing; the next commit's
/// automatic checkpoint finishes the job. Inside the calling thread's own
/// transaction the checkpoint fails ("database table is locked").
///
/// It takes a poisoned lock as it is, so the unwind guard can close a bracket
/// whose `block` panicked holding it (a panic in `Drop` would abort).
fn exit_bulk_writes(storage: &SqliteStorage, body: StorageResult<()>) -> StorageResult<()> {
    let _turn = storage.tx_coord.write_turn();
    let mut inner = storage.inner.lock().unwrap_or_else(PoisonError::into_inner);
    inner.bulk_depth -= 1;
    if inner.bulk_depth > 0 {
        return body;
    }
    inner.relaxed_bracket_open = false;
    let restored = inner.restore_bulk_synchronous();
    let checkpoints = restored.is_ok();
    Inner::bulk_close_result(restored, checkpoint_bulk_pass(&mut inner, checkpoints), body)
}

/// Restore the resting threshold; run and count the checkpoint if `checkpoints`.
fn checkpoint_bulk_pass(inner: &mut Inner, checkpoints: bool) -> StorageResult<()> {
    let resting = inner.resting_checkpoint_pages();
    inner
        .conn
        .execute_batch(&format!("PRAGMA wal_autocheckpoint = {resting};"))
        .map_err(|e| map_sql_err(e, "<wal_autocheckpoint>"))?;
    if !checkpoints {
        return Ok(());
    }
    inner
        .conn
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .map_err(|e| map_sql_err(e, "<wal_checkpoint>"))?;
    inner.bulk_checkpoints += 1;
    Ok(())
}
