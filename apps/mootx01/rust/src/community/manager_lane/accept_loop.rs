//! `accept_loop`: a lane listener's accept loop, run on its own thread.
//!
//! No unit test file: it blocks in `accept` on a live listener. The
//! integration test tests/integration/community_manager_lane/manager_lane_listener.rs
//! covers accepting a request and the stop wake; no test covers the accept
//! error paths or the backoff.

use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

/// How long the loop waits after an accept error that persists (descriptor
/// exhaustion and the like) before it accepts again.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

/// Accepts and hands each connection to `accepted` until `stop_raised` is
/// set or the listener fails. Returns true only when the listener failed.
///
/// `stop` wakes a blocked `accept` by connecting once to the listener's own
/// port, so the flag is checked after every accept, before the connection is
/// handed on: the wake connection is dropped, never served.
///
/// An accept that fails as interrupted, would-block or aborted goes round
/// at once: no connection was waiting. Any other accept error backs off for
/// `ACCEPT_BACKOFF` and accepts again: such errors (descriptor exhaustion
/// above all) usually clear, and the listener itself is still good. When the
/// listener cannot report its own address after an error, its socket is
/// broken or gone, every later accept would fail the same way, and the loop
/// ends as failed.
pub(super) fn accept_loop(listener: &TcpListener, stop_raised: &AtomicBool, mut accepted: impl FnMut(TcpStream)) -> bool {
    while !stop_raised.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _)) => {
                if stop_raised.load(Ordering::Acquire) {
                    break;
                }
                accepted(stream);
            }
            Err(error) if matches!(error.kind(), ErrorKind::Interrupted | ErrorKind::WouldBlock | ErrorKind::ConnectionAborted) => {}
            Err(_) if listener.local_addr().is_err() => return true,
            Err(_) => thread::sleep(ACCEPT_BACKOFF),
        }
    }
    false
}
