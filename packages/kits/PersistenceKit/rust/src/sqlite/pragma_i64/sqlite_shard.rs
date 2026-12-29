//! SqliteShard's `pragma_i64` test seam.

use super::read_pragma;
use crate::error::StorageResult;
use crate::sqlite::SqliteShard;

impl SqliteShard {
    /// The value of `PRAGMA <name>` on this shard's connection, column 0 as
    /// `i64`. `name` must be non-empty ASCII lowercase letters and `_`; any
    /// other name is `BackendError`.
    pub fn pragma_i64(&self, name: &str) -> StorageResult<i64> {
        read_pragma(&self.conn, name)
    }
}
