//! One lock for tests that read or change the process-wide ARIA_MCP_API_BASE.
//! Hold it for the whole test, including proxy requests on HTTP worker threads.
//! Readers must lock too: an environment-based request can reach another test's
//! stub, changing its request log and receiving its response.
//!
//! A manager or host built with no daemon base (`daemon_base: None`) reaches the
//! daemon through `daemon_client::resolved_addr()`: ARIA_MCP_API_BASE first, then
//! the port in `daemon.port`, then 127.0.0.1:4242, which a live daemon on the test
//! machine may hold. Only two kinds of test take a `DaemonBase`: the test of that
//! environment rule, and the no-fallback test, which points the environment at a
//! stub that must see no request. Tests that give an explicit base through
//! `daemon_base` or `with_daemon_base` do not read the daemon environment, so they
//! do not take this lock.
use std::ffi::OsString;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The environment variable `daemon_client::resolved_addr()` reads first.
const DAEMON_BASE_VAR: &str = "ARIA_MCP_API_BASE";

static GLOBAL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Hold for the whole test; recover the guard if another test panicked with it held.
pub fn global_lock() -> MutexGuard<'static, ()> {
    match GLOBAL_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Holds the global lock and points ARIA_MCP_API_BASE at one base URL until dropped.
/// Drop restores the previous value of ARIA_MCP_API_BASE, or removes it when there was
/// none. Restoration runs on panic too, so a failing test cannot leak its stub base.
pub struct DaemonBase {
    _lock: MutexGuard<'static, ()>,
    previous: Option<OsString>,
}

impl DaemonBase {
    /// Point ARIA_MCP_API_BASE at `base`, for example the address of a stub daemon.
    /// A host or manager built with no daemon base reads this value.
    pub fn pointing_at(base: &str) -> Self {
        let lock = global_lock();
        let previous = std::env::var_os(DAEMON_BASE_VAR);
        std::env::set_var(DAEMON_BASE_VAR, base);
        Self {
            _lock: lock,
            previous,
        }
    }
}

impl Drop for DaemonBase {
    fn drop(&mut self) {
        // Runs before `_lock` is released, so no other test sees the restored value early.
        match self.previous.take() {
            Some(value) => std::env::set_var(DAEMON_BASE_VAR, value),
            None => std::env::remove_var(DAEMON_BASE_VAR),
        }
    }
}
