//! SqliteStorage's `panic_holding_connection_lock` test seam.

use std::sync::PoisonError;

use super::SqliteStorage;

impl SqliteStorage {
    /// Test-only: panic while holding this storage's connection lock, so the
    /// panic poisons it, as a Kit call that panics while it holds the
    /// connection does. Exists only under `cfg(test)` and the `test-support`
    /// feature.
    #[cfg(any(test, feature = "test-support"))]
    pub fn panic_holding_connection_lock(&self) -> ! {
        let _held = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        panic!("panic_holding_connection_lock: panicking while the connection lock is held")
    }
}
