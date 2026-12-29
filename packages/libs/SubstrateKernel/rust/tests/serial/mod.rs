//! One lock for every test that sets or reads the process-wide Intellectus telemetry sink
//! or its enabled flag. `PortableKernel::for_current_platform()` is the only emitter, and
//! `Intellectus::install` replaces the installed sink, so holding this one lock for the
//! whole test is enough. Every module of tests/main.rs runs in one process, so all of them
//! share this lock.
//!
//! A test that panicked while holding the lock does not poison the rest. A panic skips the
//! restore at the end of a test, so it can leave the gate enabled or a capturing sink
//! installed. Each test therefore sets the enabled flag, and installs its own sink where it
//! counts samples, before it asserts.
use std::sync::{Mutex, MutexGuard, OnceLock};

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Holds the shared telemetry lock until the guard is dropped.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
