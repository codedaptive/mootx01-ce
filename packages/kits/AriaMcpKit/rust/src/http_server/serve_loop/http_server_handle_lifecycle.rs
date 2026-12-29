//! `HttpServerHandle`'s `port`, `stop` and `join`.

use std::sync::atomic::Ordering;

use super::HttpServerHandle;

impl HttpServerHandle {
    /// The port the listener is bound to.
    // No product caller; the integration group calls it through `test_seams`.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Stop the accept loop and wait for its thread to exit. Publishes the
    /// stop flag, wakes the loop's `poll` with one byte, then joins. When this
    /// returns the listener is closed; connections already accepted finish on
    /// their own threads. `Err` only when the accept thread panicked.
    // No product caller; the integration group calls it through `test_seams`.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))]
    pub fn stop(self) -> std::io::Result<()> {
        self.stop_flag.store(true, Ordering::Release);
        self.wake.wake();
        self.join()
    }

    /// Wait for the accept loop to end by itself, which it does only when its
    /// `connection_limit` is reached. `Err` only when the accept thread
    /// panicked.
    pub fn join(self) -> std::io::Result<()> {
        self.thread
            .join()
            .map_err(|_| std::io::Error::other("aria-mcp: HTTP accept thread panicked"))
    }
}
