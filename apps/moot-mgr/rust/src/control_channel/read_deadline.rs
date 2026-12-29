//! `ReadDeadline`: the two stream controls `read_line` bounds each read with.

use std::time::Duration;

/// The two stream controls `read_line` uses to bound each read. A trait, so the
/// tests can refuse either control without a real socket.
#[cfg(unix)]
pub(super) trait ReadDeadline {
    /// Arm the receive timeout with `remaining`.
    fn rearm(&self, remaining: Duration) -> std::io::Result<()>;
    /// Switch the stream to nonblocking reads.
    fn make_nonblocking(&self) -> std::io::Result<()>;
}
