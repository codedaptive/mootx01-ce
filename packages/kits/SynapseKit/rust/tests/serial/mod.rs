//! One lock for every test that changes process-wide state. In this crate that is the
//! Intellectus telemetry singleton (its enabled flag and its installed sink), which
//! synapsekit_telemetry_tests changes. Every module of the one test program
//! (tests/main.rs) shares a process, so a test that changes such state takes this lock,
//! never a private per-file one: a private lock orders only its own file's tests.
use std::sync::{Mutex, MutexGuard, OnceLock};

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold for the whole test. A test that panicked while holding it does not poison the rest.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
