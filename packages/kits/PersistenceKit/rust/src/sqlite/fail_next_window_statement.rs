//! SqliteStorage's `fail_next_window_statement` test seam.

use super::SqliteStorage;

impl SqliteStorage {
    /// Test-only (PERSISTENCEKIT_SPEC B-36): make the next index-drop window
    /// statement end the open transaction and fail inside its step, as the Swift
    /// seam does: for a window inside a transaction, SQLite rolls it back and
    /// the statement fails with its own "no such table" message (with none
    /// open, ROLLBACK fails first: "cannot rollback - no transaction is
    /// active"). Exists only under `cfg(test)` and the `test-support` feature.
    #[cfg(any(test, feature = "test-support"))]
    pub fn fail_next_window_statement(&self) {
        self.inner.lock().unwrap().fail_next_window_statement = true;
    }
}
