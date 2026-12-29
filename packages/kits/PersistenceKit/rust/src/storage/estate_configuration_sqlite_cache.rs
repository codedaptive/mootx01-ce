//! EstateConfiguration's SQLite cache-size and temp-store builders.

use super::{EstateConfiguration, SqliteTempStore};

impl EstateConfiguration {
    /// This configuration with `pages_or_kib` as the SQLite page-cache size
    /// (see `sqlite_cache_size`): positive is pages, negative is KiB.
    pub fn with_sqlite_cache_size(mut self, pages_or_kib: i64) -> Self {
        self.sqlite_cache_size = Some(pages_or_kib);
        self
    }

    /// This configuration with `temp_store` as the SQLite temporary store
    /// (see `sqlite_temp_store`).
    pub fn with_sqlite_temp_store(mut self, temp_store: SqliteTempStore) -> Self {
        self.sqlite_temp_store = temp_store;
        self
    }
}
