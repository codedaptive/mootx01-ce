//! [`accept_blocking`]: one accept, handed back in blocking mode.

use std::net::{TcpListener, TcpStream};

/// Accepts one connection from the listener and puts it back in blocking
/// mode. `None` when no connection came out of this accept: nothing pending
/// (`WouldBlock`), a signal (`Interrupted`), an accept error (logged), or a
/// connection whose blocking mode could not be restored (dropped).
pub(super) fn accept_blocking(listener: &TcpListener) -> Option<TcpStream> {
    match listener.accept() {
        // Darwin's accept(2) gives the connection the listener's O_NONBLOCK;
        // the worker's reads and writes expect a blocking socket.
        Ok((stream, _)) => stream.set_nonblocking(false).ok().map(|()| stream),
        Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted) => None,
        Err(e) => {
            // Failed accepts do not count toward connection_limit.
            eprintln!("aria-mcp: accept error: {e}");
            None
        }
    }
}
