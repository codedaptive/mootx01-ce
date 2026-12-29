//! One process-wide lock guards the Intellectus sink and its enabled flag.
//! Tests that change either, and tests that can emit into an enabled sink, hold
//! this guard for the whole test to isolate capturing sinks across test modules.

use std::sync::{Mutex, MutexGuard, OnceLock};

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold for the whole test; recover the guard after a test panics so others can run.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
