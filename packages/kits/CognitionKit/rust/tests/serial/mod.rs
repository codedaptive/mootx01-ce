//! One lock for every integration test that changes process-wide state.
//! The modules declared in `tests/main.rs` share the Intellectus telemetry
//! sink and enabled flag, so their writers must acquire the same lock.
use std::sync::{Mutex, MutexGuard, OnceLock};

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold for the whole test; a panic must not poison subsequent tests.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
