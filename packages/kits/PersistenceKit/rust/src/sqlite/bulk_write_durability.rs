//! The durability step of an opted-in outermost bulk-write bracket
//! (`BulkWriteOptions::RELAXED_DURABILITY`): relax `PRAGMA synchronous` on
//! the storage's own connection at entry, restore it at close, and fail
//! closed while a restore is pending.
//!
//! The contract: no write outside an open opted-in bracket runs at OFF.
//! `relax_bulk_synchronous` reads the connection's level (an integer 0-3),
//! sets OFF, saves the level and marks an opted-in bracket open; on failure
//! nothing is saved and the level is unchanged. `restore_bulk_synchronous`
//! sets the saved level back and clears it only once that succeeds. A restore
//! is pending while a level is saved and no opted-in bracket is open:
//! `retry_pending_synchronous_restore`, run by every write's admission check
//! (`Inner::require_activated`), retries it first and refuses the write with
//! `BackendError` while it keeps failing. Inside an open opted-in bracket
//! nothing retries, so its writes and nested brackets run at OFF. SQLite
//! refuses to change the level inside an open transaction ("Safety level may
//! not be changed inside a transaction"), which `map_sql_err` gives as
//! `StorageError::BackendError`; a restore never becomes pending inside one.
//! A bracket close whose restore fails skips its TRUNCATE checkpoint. While a
//! restore is pending, SQLite's checkpoint on close is off
//! (`SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`: every failed restore turns it on,
//! every successful one off), so closing or dropping the storage runs no
//! checkpoint at OFF. A restore is never pending in the admitted phase, so
//! turning it off never undoes admission's own setting.

use rusqlite::config::DbConfig;

use super::{map_sql_err, Inner};
use crate::{StorageError, StorageResult};

impl Inner {
    /// Save the connection's `synchronous` level, set it to OFF and mark an
    /// opted-in bracket open. The entry's admission check has already retried
    /// any pending restore, so the level read is the connection's own.
    pub(super) fn relax_bulk_synchronous(&mut self) -> StorageResult<()> {
        let prior = self
            .conn
            .query_row("PRAGMA synchronous", [], |r| r.get::<_, i64>(0))
            .map_err(|e| map_sql_err(e, "<synchronous>"))?;
        self.conn
            .execute_batch("PRAGMA synchronous = OFF;")
            .map_err(|e| map_sql_err(e, "<synchronous>"))?;
        self.bulk_synchronous_prior = Some(prior);
        self.relaxed_bracket_open = true;
        Ok(())
    }

    /// Undo a relaxed entry whose threshold step failed: attempt the restore
    /// (a failure stays pending, and the next admission check retries it) and
    /// mark the bracket closed.
    pub(super) fn roll_back_relaxed_entry(&mut self) {
        let _ = self.restore_bulk_synchronous();
        self.relaxed_bracket_open = false;
    }

    /// Set the saved `synchronous` level back, if one is saved, and clear it
    /// once that succeeds. A failure turns SQLite's checkpoint on close off
    /// and a success turns it back on (`set_db_config` errors are dropped).
    pub(super) fn restore_bulk_synchronous(&mut self) -> StorageResult<()> {
        let Some(prior) = self.bulk_synchronous_prior else {
            return Ok(());
        };
        let restored = self.set_synchronous_level(prior);
        let _ = self.conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, restored.is_err());
        if restored.is_ok() {
            self.bulk_synchronous_prior = None;
        }
        restored
    }

    /// `PRAGMA synchronous = <level>`. The `fail_next_synchronous_restores`
    /// test seam fails it before the PRAGMA.
    fn set_synchronous_level(&mut self, level: i64) -> StorageResult<()> {
        #[cfg(any(test, feature = "test-support"))]
        if self.fail_next_synchronous_restores > 0 {
            self.fail_next_synchronous_restores -= 1;
            return Err(StorageError::BackendError {
                underlying: "<synchronous>: injected restore failure".into(),
            });
        }
        self.conn
            .execute_batch(&format!("PRAGMA synchronous = {level};"))
            .map_err(|e| map_sql_err(e, "<synchronous>"))
    }

    /// Retry a pending restore before `step` writes; refuse `step` with
    /// `BackendError` if it fails (the level stays saved, nothing is written).
    /// Inside an open opted-in bracket, or with nothing saved, it does nothing
    /// and runs no PRAGMA.
    pub(super) fn retry_pending_synchronous_restore(&mut self, step: &str) -> StorageResult<()> {
        if self.relaxed_bracket_open {
            return Ok(());
        }
        self.restore_bulk_synchronous().map_err(|e| StorageError::BackendError {
            underlying: format!(
                "{step}: refused: the synchronous restore after a relaxed bulk-write bracket is still pending: {e}"
            ),
        })
    }

    /// The outermost close's result from its restore, its threshold and
    /// checkpoint step, and `block`'s result. With `block` Ok, the first error
    /// wins: the restore's, naming it, else the checkpoint step's. With
    /// `block` failed, a failed restore is `BackendError` naming it with
    /// `block`'s error appended; else `block`'s error, unchanged (the
    /// checkpoint step's error is dropped).
    pub(super) fn bulk_close_result(
        restored: StorageResult<()>,
        checkpointed: StorageResult<()>,
        body: StorageResult<()>,
    ) -> StorageResult<()> {
        let restore_failure = |e: StorageError| {
            format!("with_bulk_writes: the synchronous restore failed and stays pending: {e}")
        };
        match (restored, body) {
            (Ok(()), Ok(())) => checkpointed,
            (Ok(()), Err(body)) => Err(body),
            (Err(e), Ok(())) => Err(StorageError::BackendError { underlying: restore_failure(e) }),
            (Err(e), Err(body)) => Err(StorageError::BackendError {
                underlying: format!("{}; the body failed too: {body}", restore_failure(e)),
            }),
        }
    }
}
