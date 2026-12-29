// carried_claim_limit.rs: `CarriedClaimLimit`, one type declared once per seam-feature configuration, with the thread-local it carries; the two cfg variants are one symbol.
//! The calling thread's content drain claim limit override, and how it is
//! carried to the drain worker's thread (see `content_drain_claim_limit`).
#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
use std::cell::Cell;

#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
thread_local! {
    static CLAIM_LIMIT_OVERRIDE: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Restores the override that was in force before its scope began, on a
/// normal exit and on a panic, so nested scopes unwind to their outer value.
#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
struct Restore(Option<usize>);

#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
impl Drop for Restore {
    fn drop(&mut self) {
        CLAIM_LIMIT_OVERRIDE.with(|cell| cell.set(self.0));
    }
}

/// The calling thread's claim limit override, carried to another thread: the
/// mount captures it and the drain worker runs inside it. Without the seam
/// features it is zero-size and `run` only calls `body`.
#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct CarriedClaimLimit(pub(crate) Option<usize>);

#[cfg(any(feature = "test-seams", feature = "canonical-test-seams"))]
impl CarriedClaimLimit {
    /// This thread's override, or none.
    pub(crate) fn capture() -> Self {
        Self(CLAIM_LIMIT_OVERRIDE.with(Cell::get))
    }

    /// Runs `body` with the carried override installed on the current thread,
    /// restoring the thread's previous value afterwards.
    pub(crate) fn run<R>(self, body: impl FnOnce() -> R) -> R {
        let _restore = Restore(CLAIM_LIMIT_OVERRIDE.with(|cell| cell.replace(self.0)));
        body()
    }
}

/// The calling thread's claim limit override, carried to another thread: the
/// mount captures it and the drain worker runs inside it. Without the seam
/// features it is zero-size and `run` only calls `body`.
#[cfg(not(any(feature = "test-seams", feature = "canonical-test-seams")))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct CarriedClaimLimit;

#[cfg(not(any(feature = "test-seams", feature = "canonical-test-seams")))]
impl CarriedClaimLimit {
    /// Nothing to carry in a production build.
    pub(crate) fn capture() -> Self {
        Self
    }

    /// Runs `body`.
    pub(crate) fn run<R>(self, body: impl FnOnce() -> R) -> R {
        body()
    }
}
