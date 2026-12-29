//! SqliteStorage's `fail_next_synchronous_restores` test seam.

use super::SqliteStorage;

impl SqliteStorage {
    /// Test-only: make the next `count` synchronous restores (an opted-in
    /// bulk-write bracket's close or entry rollback, or the retry of a pending
    /// one by an admission check or by `close`) fail with an injected `BackendError` before their PRAGMA runs, as
    /// the Swift seam does. Exists only under `cfg(test)` and the
    /// `test-support` feature.
    #[cfg(any(test, feature = "test-support"))]
    pub fn fail_next_synchronous_restores(&self, count: usize) {
        self.inner.lock().unwrap().fail_next_synchronous_restores = count;
    }
}
