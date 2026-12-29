//! [`set_listener_nonblocking`]: puts the listener in non-blocking mode.

use std::net::TcpListener;

/// Sets the listener non-blocking so an accept after a readable poll never
/// blocks. On failure prints one stderr line and returns false; the loop then
/// accepts nothing.
pub(super) fn set_listener_nonblocking(listener: &TcpListener) -> bool {
    match listener.set_nonblocking(true) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("aria-mcp: HTTP listener could not be made non-blocking ({e}); connections will not be accepted");
            false
        }
    }
}
