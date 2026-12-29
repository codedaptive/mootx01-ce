//! One process-wide lock for integration tests that mutate shared state.
//!
//! Ordinary store operations remain parallel; telemetry assertions filter by
//! estate so emissions from those operations cannot satisfy another test.

use std::sync::{Mutex, MutexGuard};

static PROCESS_STATE: Mutex<()> = Mutex::new(());

/// Hold for the whole test that changes a singleton or process-wide fixture.
/// Recover a poisoned guard so a failed test does not suppress later tests.
pub(crate) fn global_lock() -> MutexGuard<'static, ()> {
    PROCESS_STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
