// The unit tests' hook and destination-open seam, fired inside a normalization run.
// Test-only: the production build carries none of it.

use std::path::Path;

/// The points inside a run at which the unit tests' hook fires. Test-only:
/// the production build carries neither the type nor the calls.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TestHookStage {
    /// The sibling exists (pre-created at 0600 on unix) and SQLite has not
    /// yet opened it.
    SiblingCreated,
    /// The destination connection is closed and the rename onto the
    /// canonical path is next.
    BeforeRename,
}

/// A hook the unit tests set to act on the sibling at a named stage, inline
/// on the thread running the normalization. Thread-local so a hook set by one
/// test never fires inside a normalization another test runs on another
/// thread. It fires inline at the stage, so the test acts while the sibling
/// exists; the sibling lives only a few milliseconds, too briefly for a
/// polling observer to catch reliably under load.
#[cfg(test)]
pub(super) type TestHook = Box<dyn FnMut(TestHookStage, &Path)>;

#[cfg(test)]
thread_local! {
    pub(super) static TEST_HOOK: std::cell::RefCell<Option<TestHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
thread_local! {
    /// Holds the current thread's test seam; it is installed only around the
    /// destination open so the source open can succeed. Each seam caches one result.
    pub(super) static DESTINATION_OPEN_SEAM: std::cell::RefCell<Option<std::sync::Arc<persistence_kit::test_support::SqliteInitializeOverride>>> = const { std::cell::RefCell::new(None) };
}

/// Runs the current thread's test hook, if one is set, for `stage`.
#[cfg(test)]
pub(super) fn fire_test_hook(stage: TestHookStage, sibling: &Path) {
    TEST_HOOK.with(|hook| {
        if let Some(hook) = hook.borrow_mut().as_mut() {
            hook(stage, sibling);
        }
    });
}
