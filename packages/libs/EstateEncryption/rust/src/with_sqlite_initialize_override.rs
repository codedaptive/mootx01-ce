//! Runs a body with a SQLite initialization override installed on the current thread.

use crate::{SQLITE_INITIALIZE_OVERRIDE, SqliteInitializeOverride};

/// Runs `body` with `seam` as the current thread's override. `sqlite_open_v2` still reads
/// the production record first, then uses the seam's result in its place for the refusal
/// decision only; the production record itself is never replaced. A drop guard restores
/// the previous override on return or panic, including nested calls. Spawned threads
/// do not inherit the override. The initialiser runs under its mutex and must not open
/// a connection through the same seam.
#[cfg(any(test, feature = "test-init-seam"))]
pub fn with_sqlite_initialize_override<T>(
    seam: std::sync::Arc<SqliteInitializeOverride>,
    body: impl FnOnce() -> T,
) -> T {
    struct Restore(Option<std::sync::Arc<SqliteInitializeOverride>>);

    impl Drop for Restore {
        fn drop(&mut self) {
            let previous = self.0.take();
            SQLITE_INITIALIZE_OVERRIDE.with(|cell| *cell.borrow_mut() = previous);
        }
    }

    let previous = SQLITE_INITIALIZE_OVERRIDE.with(|cell| cell.replace(Some(seam)));
    let _restore = Restore(previous);
    body()
}
