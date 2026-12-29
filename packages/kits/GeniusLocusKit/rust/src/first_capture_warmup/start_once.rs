//! `start_once`: spawns the FDC load on its own named thread, once per process.

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::Ordering;

use super::phase::{COMPLETE, NOT_STARTED, PHASE, RUNNING};

/// Starts the FDC load on a named background thread, once per process.
///
/// Returns at once. The compare-exchange admits exactly one caller, so
/// concurrent first admissions spawn one load between them. If the OS refuses
/// the thread, the phase returns to not-started so a later admission retries;
/// until then the first capture loads the bundle lazily on its own thread.
///
/// If `eidetic_lib::warm` panics (the bundled artifacts failed to load), the
/// panic message has already been printed by the panic hook, and the warm-up
/// thread aborts the process.
pub(crate) fn start_once() {
    if PHASE
        .compare_exchange(NOT_STARTED, RUNNING, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("glk-first-capture-warmup".to_string())
        .spawn(|| {
            // AssertUnwindSafe: the closure shares no state with the caller;
            // on unwind the process is aborted, so nothing observes a
            // half-built bundle.
            if panic::catch_unwind(AssertUnwindSafe(eidetic_lib::warm)).is_err() {
                std::process::abort();
            }
            PHASE.store(COMPLETE, Ordering::Release);
        });
    if spawned.is_err() {
        PHASE.store(NOT_STARTED, Ordering::Release);
    }
}
