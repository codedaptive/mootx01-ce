use std::sync::{Mutex, MutexGuard};

/// Guards EstateCatalog's configuration override: its thread-local value and
/// process-wide fallback. Integration tests that install an override or open an
/// estate in-process that reads configuration must hold this lock for that span.
pub static CONFIGURATION_LOCK: Mutex<()> = Mutex::new(());

/// Acquire configuration isolation even when a test panicked while holding it.
pub fn lock_configuration() -> MutexGuard<'static, ()> {
    CONFIGURATION_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
