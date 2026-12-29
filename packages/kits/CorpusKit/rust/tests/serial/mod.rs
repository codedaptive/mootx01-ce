//! One lock for the tests that touch process-wide state: the Intellectus telemetry sink and
//! its enabled flag, and environment variables. Every test file is a module of one test
//! program (the unit program, tests/main.rs, or the integration program, which includes this
//! file by `#[path]`), so the files of one program share a process and must share the lock.
//! It has two modes:
//!
//! - Exclusive, for a test that changes that state: `telemetry_lock()` for one that installs
//!   a sink or turns monitoring on, `global_lock()` for one that sets an environment
//!   variable. No other holder of either mode runs beside it.
//! - Shared (`shared_lock()`), for a test that only calls code that emits (`report!`): the
//!   legacy `Corpus` ingest and recall, `BundleStore::insert`, `hybrid_recall::recall` and
//!   the float-lane reads of `Corpus` and of the content engine (`corpus.float_lane.*`).
//!   Shared holders run beside each other; none runs while an exclusive test has a
//!   capturing sink installed, so none adds to its counts. Monitoring is off by default and
//!   every exclusive test leaves it off, so a shared holder never sets it.
//!
//! A test that neither changes that state nor reaches an emitter takes no lock.
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use intellectus_lib::{Intellectus, NoOpSink};

static GLOBAL_LOCK: RwLock<()> = RwLock::new(());

/// The exclusive mode. Hold it for the whole test. A test that panicked while holding it
/// does not poison the rest.
pub fn global_lock() -> RwLockWriteGuard<'static, ()> {
    GLOBAL_LOCK.write().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The shared mode. Hold it for the whole test.
pub fn shared_lock() -> RwLockReadGuard<'static, ()> {
    GLOBAL_LOCK.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The exclusive mode for a test that installs a sink or turns monitoring on. Dropping it
/// turns monitoring off and installs the no-op sink before the lock is released, so the
/// next holder starts from the defaults whether the test passed or panicked.
pub struct TelemetryLock {
    _exclusive: RwLockWriteGuard<'static, ()>,
}

/// Take the exclusive mode for a telemetry test. Hold the value for the whole test.
pub fn telemetry_lock() -> TelemetryLock {
    TelemetryLock { _exclusive: global_lock() }
}

impl Drop for TelemetryLock {
    fn drop(&mut self) {
        // Runs before the field drops, so the restore happens while the lock is held.
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}
