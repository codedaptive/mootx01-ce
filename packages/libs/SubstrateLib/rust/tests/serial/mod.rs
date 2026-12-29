//! One lock for every test that changes process-wide state: the Intellectus telemetry sink
//! and its enabled flag. Intellectus::install and Intellectus::set_enabled act on one
//! singleton, and every module in tests/main.rs shares one process, so a test that swaps
//! the sink or flips the flag must hold this lock or another module's test can see the
//! swap. Only the telemetry module takes it. The other modules emit nothing or emit with ts 0.0.
//! The default sink is NoOpSink and RecentWindowSink keeps every sample, so each locked telemetry
//! test installs TsFilteredSink, which keeps only its own sentinel ts; ts 0.0 never reaches an assertion.
//! A new module that reads telemetry or `Intellectus::is_enabled()`, or emits with a ts other than 0.0, takes this lock too.
use std::sync::{Mutex, MutexGuard, OnceLock};

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold for the whole test. A test that panicked while holding it does not poison the rest.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
