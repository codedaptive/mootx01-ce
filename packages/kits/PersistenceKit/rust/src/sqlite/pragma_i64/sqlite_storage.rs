//! SqliteStorage's `pragma_i64` test seam.

use super::read_pragma;
use crate::error::{StorageError, StorageResult};
use crate::sqlite::SqliteStorage;

impl SqliteStorage {
    /// The value of `PRAGMA <name>` on this storage's own connection, column 0
    /// as `i64`. `name` must be non-empty ASCII lowercase letters and `_`;
    /// any other name, or a poisoned connection lock, is `BackendError`.
    pub fn pragma_i64(&self, name: &str) -> StorageResult<i64> {
        let inner = self.inner.lock().map_err(|_| StorageError::BackendError {
            underlying: "pragma_i64: the connection lock is poisoned".into(),
        })?;
        read_pragma(&inner.conn, name)
    }
}
