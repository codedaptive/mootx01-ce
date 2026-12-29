//! `read_line`: the Unix deadline read, re-arming the receive timeout before each read.

use std::io::Read;
use std::time::Instant;

use super::read_capped_line::read_capped_line;
use super::read_deadline::ReadDeadline;

/// Read a capped line; before each read, re-arm the receive timeout with the
/// remaining total deadline, so trickled bytes cannot restart it.
///
/// A refused re-arm does not drop the request by itself. Darwin refuses it
/// (EINVAL) on a socket closed in both directions, as it is once the client has
/// fully closed, even while the complete line is still buffered. The stream then
/// switches to nonblocking reads: the buffered bytes and EOF are read at once,
/// and a read that would wait fails with WouldBlock, which drops the request.
/// So whatever made the re-arm fail, no read can wait past the deadline. A
/// stream that cannot be made nonblocking is dropped.
#[cfg(unix)]
pub(super) fn read_line<S: Read + ReadDeadline>(stream: &mut S, deadline: Instant) -> Option<String> {
    read_capped_line(stream, |stream| {
        let remaining = deadline.saturating_duration_since(Instant::now());
        // A zero receive timeout is InvalidInput, not an immediate timeout.
        if remaining.is_zero() {
            return None;
        }
        // A refused re-arm reads only what is already there (see the doc above).
        if stream.rearm(remaining).is_err() {
            stream.make_nonblocking().ok()?;
        }
        Some(())
    })
}
