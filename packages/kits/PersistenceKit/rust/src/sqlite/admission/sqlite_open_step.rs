use std::path::Path;

/// A point in admission where a test acts on the file system through
/// `SqliteStorage::with_open_step_hook`, so a race admission must survive
/// runs at a fixed point instead of by timing. Test seam: the type, the hook
/// and every call to it exist only under `cfg(test)` or the `test-support`
/// feature, so a release build has none of them.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SqliteOpenStep {
    /// `admit`, on every pass: the file is open and classified for the key
    /// decision. Next come the second zero-length-main / `-wal` check, the key
    /// decision, then the first SQL (`PRAGMA key`, else the shared-lock
    /// classification's `BEGIN`).
    AdmissionBeforeFirstSql,
}

/// The hook `SqliteStorage::with_open_step_hook` installs: called with the
/// step and the path of the call that reached it.
#[cfg(any(test, feature = "test-support"))]
type OpenStepHook = Box<dyn FnMut(SqliteOpenStep, &Path)>;

// One hook per thread: a test installs it on its own thread, so the calls of
// tests running at the same time on other threads never reach it.
#[cfg(any(test, feature = "test-support"))]
thread_local! {
    pub(super) static OPEN_STEP_HOOK: std::cell::RefCell<Option<OpenStepHook>> = const { std::cell::RefCell::new(None) };
}

/// Run this thread's open-step hook, if one is installed, for `step` on `path`.
/// The hook is taken out of its slot while it runs, so a hook that opens a
/// storage itself reaches no hook, and put back afterwards.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn at_open_step(step: SqliteOpenStep, path: &Path) {
    let Some(mut hook) = OPEN_STEP_HOOK.with(|slot| slot.borrow_mut().take()) else {
        return;
    };
    hook(step, path);
    OPEN_STEP_HOOK.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = Some(hook);
        }
    });
}
