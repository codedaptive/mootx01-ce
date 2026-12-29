//! One lock for tests that change Intellectus's process-wide sink or enabled
//! flag. All suites in tests/main.rs share this module, so singleton mutations
//! and exact telemetry assertions cannot race between modules.
use std::sync::{Mutex, MutexGuard, OnceLock};

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold for the whole test; poison recovery lets later tests do their own setup.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
