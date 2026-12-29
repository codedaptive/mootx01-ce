// carried_claim_window.rs: `CarriedClaimWindow`, one type declared once per seam-feature configuration, with the thread-local it carries; the two cfg variants are one symbol.
//! The calling thread's claim window hook, and how it is carried to the drain
//! workers' threads (see `drain_claim_gate::open_claim_window`).
use crate::DrainClaimSite;
#[cfg(feature = "test-seams")]
use std::{cell::RefCell, sync::Arc};

#[cfg(feature = "test-seams")]
type ClaimWindowHook = Arc<dyn Fn(DrainClaimSite) + Send + Sync>;

#[cfg(feature = "test-seams")]
thread_local! {
    static CLAIM_WINDOW_HOOK: RefCell<Option<ClaimWindowHook>> = const { RefCell::new(None) };
}

/// Restores the hook that was in force before its scope began, on a normal
/// exit and on a panic, so nested scopes unwind to their outer value.
#[cfg(feature = "test-seams")]
struct Restore(Option<ClaimWindowHook>);

#[cfg(feature = "test-seams")]
impl Drop for Restore {
    fn drop(&mut self) {
        CLAIM_WINDOW_HOOK.set(self.0.take());
    }
}

/// The calling thread's claim window hook, carried to another thread: the
/// mount captures it and the worker runs inside it. Without the `test-seams`
/// feature it is zero-size, `run` only calls `body` and `open` does nothing.
#[cfg(feature = "test-seams")]
pub(crate) struct CarriedClaimWindow(pub(crate) Option<ClaimWindowHook>);

#[cfg(feature = "test-seams")]
impl CarriedClaimWindow {
    /// This thread's hook, or none.
    pub(crate) fn capture() -> Self {
        Self(CLAIM_WINDOW_HOOK.with_borrow(Clone::clone))
    }

    /// Runs `body` with the carried hook installed on the current thread,
    /// restoring the thread's previous value afterwards.
    pub(crate) fn run<R>(self, body: impl FnOnce() -> R) -> R {
        let _restore = Restore(CLAIM_WINDOW_HOOK.replace(self.0));
        body()
    }

    /// Calls this thread's hook, if any, with `site`. The hook runs on a
    /// clone, outside the thread-local's borrow, so it may itself install one.
    pub(crate) fn open(site: DrainClaimSite) {
        if let Some(hook) = Self::capture().0 {
            hook(site);
        }
    }
}

/// The calling thread's claim window hook, carried to another thread: the
/// mount captures it and the worker runs inside it. Without the `test-seams`
/// feature it is zero-size, `run` only calls `body` and `open` does nothing.
#[cfg(not(feature = "test-seams"))]
pub(crate) struct CarriedClaimWindow;

#[cfg(not(feature = "test-seams"))]
impl CarriedClaimWindow {
    /// Nothing to carry in a production build.
    pub(crate) fn capture() -> Self {
        Self
    }

    /// Runs `body`.
    pub(crate) fn run<R>(self, body: impl FnOnce() -> R) -> R {
        body()
    }

    /// Does nothing: a production build has no hook.
    pub(crate) fn open(_site: DrainClaimSite) {}
}
