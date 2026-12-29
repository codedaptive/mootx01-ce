//! `drain_unread`: discard unread request bytes before close, within its byte and time bounds.

use std::io::Read;
use std::net::{Shutdown, TcpStream};

/// Most request bytes `drain_unread` discards before a connection closes. A body over the cap
/// is never buffered, but its tail still has to be read off the socket, or the close
/// resets the connection and the peer can lose the response. The bound keeps a peer
/// that declares a huge body from holding the handler thread for long.
const DRAIN_MAX_BYTES: usize = 1024 * 1024;
/// Wall-clock bound on `drain_unread`, which applies even when the byte bound has not
/// been reached: a peer that trickles bytes cannot hold the thread past this window.
const DRAIN_WINDOW: std::time::Duration = std::time::Duration::from_secs(2);

/// Discard what the request left unread, then let the stream close. Called on every
/// connection `serve` accepts: after the response if one was written, and also when
/// `read_request` returned None and no response is sent. Shutting the write side first
/// sends the peer a FIN. Then request bytes are read and thrown away until the peer stops
/// sending, `DRAIN_MAX_BYTES` have gone, or `DRAIN_WINDOW` has elapsed. The read timeout
/// is set to the time left, so the window is a hard deadline; a zero timeout is refused by
/// the socket, so an expired window is checked before the read.
pub(super) fn drain_unread(stream: &mut TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let deadline = std::time::Instant::now() + DRAIN_WINDOW;
    let mut sink = [0u8; 8192];
    let mut discarded = 0usize;
    while discarded < DRAIN_MAX_BYTES {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
            break;
        }
        match stream.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(n) => discarded += n,
        }
    }
}
