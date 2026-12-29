//! [`HttpServerHandle`]: the running accept loop.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::http_server::accept_wait;

/// The running accept loop started by [`spawn_http_server`](super::spawn_http_server).
pub struct HttpServerHandle {
    // Read only by `port()`, which has no product caller.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))]
    pub(super) port: u16,
    // Read only by `stop()`, which has no product caller.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))]
    pub(super) stop_flag: Arc<AtomicBool>,
    // Read only by `stop()`, which has no product caller.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))]
    pub(super) wake: accept_wait::Wake,
    pub(super) thread: std::thread::JoinHandle<()>,
}
