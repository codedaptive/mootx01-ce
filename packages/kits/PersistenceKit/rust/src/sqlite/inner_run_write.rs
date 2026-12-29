//! `Inner`'s write wrapper, open-transaction check, disk-full seams and change recording.

use super::*;

impl Inner {
    /// Refuse a write before activation, then run it with the autocommit check
    /// around it (PERSISTENCEKIT_SPEC B-2c). Row, blob, audit, dataset and schema
    /// writers call this with the connection lock held, after their write turn.
    ///
    /// Inside an open transaction: one that already ended underneath its block
    /// refuses the write. When the write fails and the connection is now in
    /// autocommit mode, SQLite rolled the whole transaction back with the
    /// failed statement; the transaction is marked ended and the write fails
    /// with `TransactionEnded` instead of the raw error, so a block that
    /// catches it still cannot commit anything after it. Outside a transaction
    /// the write runs unchanged.
    pub(super) fn run_write<R>(&mut self, write: impl FnOnce(&mut Inner) -> StorageResult<R>) -> StorageResult<R> {
        self.require_activated("write")?;
        if self.tx_depth > 0 {
            self.ensure_open("write")?;
        }
        let result = self.fail_if_disk_full_injected().and_then(|()| write(self));
        result.map_err(|error| {
            if self.tx_depth > 0 && self.conn.is_autocommit() {
                self.ended = true;
                StorageError::TransactionEnded {
                    detail: format!(
                        "the transaction ended underneath its block after a failed statement: {error}"
                    ),
                }
            } else {
                error
            }
        })
    }

    /// Fail with `TransactionEnded` when the open transaction is gone: marked
    /// ended by an earlier failed write, or found in autocommit mode now (a
    /// statement inside the block failed, SQLite rolled the transaction back,
    /// and the block caught the error). `step` names what is refused.
    pub(super) fn ensure_open(&mut self, step: &str) -> StorageResult<()> {
        if self.ended || self.conn.is_autocommit() {
            self.ended = true;
            return Err(StorageError::TransactionEnded {
                detail: format!(
                    "{step} refused: the transaction ended underneath its block after a failed statement"
                ),
            });
        }
        Ok(())
    }

    /// The write-count disk-full seam's trigger: count this write and, when it
    /// is the chosen one, fail it as a full disk does (`injected_disk_full`).
    /// A no-op outside `cfg(test)` and the `test-support` feature.
    fn fail_if_disk_full_injected(&mut self) -> StorageResult<()> {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(remaining) = self.disk_full_at_write {
            if remaining > 1 {
                self.disk_full_at_write = Some(remaining - 1);
            } else {
                self.disk_full_at_write = None;
                return Err(self.injected_disk_full());
            }
        }
        Ok(())
    }

    /// The pre-read disk-full seam's trigger, called by an upsert with conflict
    /// columns and by an observed update just before their pre-read: when armed, clear the flag
    /// and fail as a full disk does (`injected_disk_full`). A no-op outside
    /// `cfg(test)` and the `test-support` feature.
    pub(super) fn fail_if_disk_full_injected_at_pre_read(&mut self) -> StorageResult<()> {
        #[cfg(any(test, feature = "test-support"))]
        if std::mem::take(&mut self.disk_full_at_pre_read) {
            return Err(self.injected_disk_full());
        }
        Ok(())
    }

    /// Behave as SQLite does when a statement hits a full disk: roll the open
    /// transaction back and return SQLITE_FULL, so `run_write` maps it to
    /// `TransactionEnded` inside a transaction. The ROLLBACK's own result is
    /// ignored: the seam's error is the one the write reports.
    #[cfg(any(test, feature = "test-support"))]
    fn injected_disk_full(&mut self) -> StorageError {
        if !self.conn.is_autocommit() {
            let _ = self.conn.execute_batch("ROLLBACK");
        }
        map_sql_err(
            rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_FULL),
                Some("database or disk is full (injected)".into()),
            ),
            "<write>",
        )
    }

    /// Report a row or blob change: buffered while a transaction is open,
    /// delivered immediately otherwise. Called with the connection lock held,
    /// after a successful write; delivery is a non-blocking channel send.
    pub(super) fn record(&mut self, change: PendingNotification) {
        if self.tx_depth > 0 {
            self.pending_changes.push(change);
        } else {
            self.observers.emit_notification(change);
        }
    }
}
