//! Test seam: `SqliteStorage::synchronous_level`, the live `PRAGMA
//! synchronous` of the storage's own write connection. Compiled only under
//! `cfg(test)` or the `test-support` feature; the twin of the Swift port's
//! `synchronousLevel()`, so the bulk-write durability tests read back what a
//! bracket left on the connection.

use super::{map_sql_err, SqliteStorage};
use crate::{StorageError, StorageResult};

impl SqliteStorage {
    /// The connection's `PRAGMA synchronous` level: 0 OFF, 1 NORMAL, 2 FULL,
    /// 3 EXTRA.
    pub fn synchronous_level(&self) -> StorageResult<i64> {
        let inner = self.inner.lock().map_err(|_| StorageError::BackendError {
            underlying: "synchronous_level: the connection lock is poisoned".into(),
        })?;
        inner
            .conn
            .query_row("PRAGMA synchronous", [], |r| r.get::<_, i64>(0))
            .map_err(|e| map_sql_err(e, "<synchronous>"))
    }
}
