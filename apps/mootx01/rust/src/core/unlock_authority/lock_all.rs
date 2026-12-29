//! Clears every grant on the daemon.

use crate::core::daemon_client;

use super::lock_outcome::LockOutcome;
use super::post_control::post_control;

/// Call the daemon's `/api/control/lock` endpoint to clear all grants.
///
/// No identity verification is required — locking is always permitted so the
/// user can reduce their own access at will. The daemon port is
/// resolved via `daemon_client::resolved_port()` (port file → 4242).
pub fn lock_all() -> LockOutcome {
    let port = daemon_client::resolved_port();
    match post_control(port, "/api/control/lock", b"{}") {
        Ok(_) => LockOutcome::Locked,
        Err(e) => LockOutcome::DaemonError(e.to_string()),
    }
}
