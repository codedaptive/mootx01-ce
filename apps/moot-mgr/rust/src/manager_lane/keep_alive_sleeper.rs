//! The keep-alive's wait between checks: a condition-variable wait in production, a
//! scripted one in tests, so no test sleeps for real.

use super::keep_alive_cancel::KeepAliveCancel;

/// Waits `seconds` for one loop. Returns true to go on checking, false to end the loop
/// (the wait was cancelled).
pub trait KeepAliveSleeper: Send + Sync {
    fn sleep(&self, seconds: u64, cancel: &KeepAliveCancel) -> bool;
}
