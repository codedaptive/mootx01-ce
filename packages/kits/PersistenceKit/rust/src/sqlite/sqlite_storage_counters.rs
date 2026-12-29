//! `SqliteStorage`'s checkpoint and transaction counters and connection settings.

use super::*;

impl SqliteStorage {
    /// Checkpoints run by closed bulk-write brackets. Test seam.
    pub fn bulk_write_checkpoint_count(&self) -> usize {
        self.inner.lock().unwrap().bulk_checkpoints
    }

    /// Outermost transactions committed so far. Test seam.
    pub fn committed_transaction_count(&self) -> usize {
        self.inner.lock().unwrap().commits
    }

    /// The connection's live `wal_autocheckpoint` threshold in pages. Test seam.
    pub fn wal_autocheckpoint_pages(&self) -> StorageResult<i64> {
        let inner = self.inner.lock().unwrap();
        inner
            .conn
            .query_row("PRAGMA wal_autocheckpoint", [], |r| r.get::<_, i64>(0))
            .map_err(|e| map_sql_err(e, "<wal_autocheckpoint>"))
    }

    /// The busy timeout of this storage's own connection in milliseconds, as
    /// `PRAGMA busy_timeout` reads it (a read: it works on an admitted storage
    /// before `activate`). Test seam, compiled under `cfg(test)` or the
    /// `test-support` feature: the twin of the Swift port's
    /// `pragmaInt64("busy_timeout")`, so the bounds tests read back what each
    /// open path gave SQLite after `busy_timeout_of`.
    #[cfg(any(test, feature = "test-support"))]
    pub fn busy_timeout_millis(&self) -> StorageResult<i64> {
        let inner = self.inner.lock().map_err(|_| StorageError::BackendError {
            underlying: "busy_timeout_millis: the connection lock is poisoned".into(),
        })?;
        inner
            .conn
            .query_row("PRAGMA busy_timeout", [], |r| r.get::<_, i64>(0))
            .map_err(|e| map_sql_err(e, "<busy_timeout>"))
    }
}
