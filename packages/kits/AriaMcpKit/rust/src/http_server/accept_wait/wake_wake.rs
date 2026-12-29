//! `Wake::wake`: what a stop does to the accept wait.

#[cfg(unix)]
use std::io::Write;

use super::Wake;

#[cfg(unix)]
impl Wake {
    /// Writes one byte so a `poll` waiting on the read end returns. A
    /// failed write is ignored: a full buffer already holds a wake byte.
    // Only `HttpServerHandle::stop` calls it, which has no product caller.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))]
    pub(in crate::http_server) fn wake(&self) {
        if let Some(mut tx) = self.0.as_ref() {
            let _ = tx.write(&[1]);
        }
    }
}

#[cfg(not(unix))]
impl Wake {
    // Only `HttpServerHandle::stop` calls it, which has no product caller.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))]
    pub(in crate::http_server) fn wake(&self) {}
}
