use std::net::TcpStream;
use std::time::Instant;

/// Rearm every underlying socket operation, including buffered I/O retries,
/// with the time left until the same request deadline.
pub(super) struct DeadlineStream {
    pub(super) stream: TcpStream,
    pub(super) deadline: Instant,
}
