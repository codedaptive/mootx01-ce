//! Shared lock for integration tests that build LatticeLib's FDC bundle or
//! access its global word-class table. These tests share a process, including
//! its SHARED_NOVEL_CACHE.
use std::sync::{Mutex, MutexGuard, OnceLock};

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold for the whole test. Recover a poisoned lock so later tests can still run.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
