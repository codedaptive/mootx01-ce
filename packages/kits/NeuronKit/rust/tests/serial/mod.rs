//! Coordinates access to the process-wide Intellectus sink and enabled flag.
//! Capture and monitoring-mutating tests hold the exclusive write lock. Its
//! capture guard restores disabled + NoOpSink on drop, including during panic
//! unwinding, before releasing the lock.
//! Emit-only tests hold `shared()` through emitting work and spawned workers'
//! completion: samples emitted under a shared guard cannot land in a capture
//! because the write lock excludes all shared guards. Emitters can still run
//! concurrently with each other. To find emitters, run
//! `rg -n 'report!|Intellectus::' src` from the Rust crate.
//! Never take the lock twice on one thread: recursive acquisition of this
//! RwLock can deadlock, including acquiring a capture while holding `shared()`.

use std::sync::{Arc, OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

use intellectus_lib::{Intellectus, NoOpSink, StatsSink};

static INTELLECTUS: OnceLock<RwLock<()>> = OnceLock::new();

/// Restores the singleton before releasing exclusive access, even on unwind.
#[must_use = "Keep the guard alive through all singleton mutations and captured work"]
pub struct CaptureGuard {
    _lock: RwLockWriteGuard<'static, ()>,
}

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        // Rust drops fields after this body, so reset while _lock is held.
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}

/// Isolates singleton mutations and restores defaults on drop, recovering from poisoning.
pub fn exclusive() -> CaptureGuard {
    CaptureGuard {
        _lock: INTELLECTUS
            .get_or_init(|| RwLock::new(()))
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()),
    }
}

/// Installs and enables the supplied sink; the returned guard restores defaults on drop.
pub fn capture<S: StatsSink + 'static>(sink: Arc<S>) -> CaptureGuard {
    let guard = exclusive();
    Intellectus::install(sink);
    Intellectus::set_enabled(true);
    guard
}

/// Keeps emit-only work out of captures without serializing other emitters.
pub fn shared() -> RwLockReadGuard<'static, ()> {
    INTELLECTUS
        .get_or_init(|| RwLock::new(()))
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
