//! The unwind guard of an index-drop window.

use super::super::SqliteStorage;
use super::close_windows;
use crate::IndexDeclaration;

/// Unwind guard: holds the windows opened so far, and a panic out of an
/// `open_window` step or out of `block` closes them on the way out, as the
/// failure close does (every name attempted, counts lowered, the last
/// window's names recreated), and the panic propagates. Without it the counts
/// stay raised and the indices stay dropped on a live connection, so no later
/// window recreates them. It is armed before the first window opens; the
/// normal paths take the list back with `disarm` and close it themselves.
pub(super) struct Unwind<'a> {
    storage: &'a SqliteStorage,
    pub(super) opened: Vec<&'a IndexDeclaration>,
    armed: bool,
}

impl<'a> Unwind<'a> {
    pub(super) fn arm(storage: &'a SqliteStorage) -> Self {
        Unwind { storage, opened: Vec::new(), armed: true }
    }

    /// Stop guarding and hand back the opened windows for the normal close.
    pub(super) fn disarm(mut self) -> Vec<&'a IndexDeclaration> {
        self.armed = false;
        std::mem::take(&mut self.opened)
    }
}

impl Drop for Unwind<'_> {
    fn drop(&mut self) {
        if self.armed {
            // The close's error has no caller to reach: the panic does.
            let _ = close_windows(self.storage, &self.opened);
            // A panic while the lock was held poisoned it; the windows are
            // closed, so later callers may use it.
            self.storage.inner.clear_poison();
        }
    }
}
