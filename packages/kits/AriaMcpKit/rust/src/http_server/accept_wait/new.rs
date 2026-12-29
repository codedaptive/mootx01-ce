//! [`new`]: builds the two sides of the accept wait over a listener.

use std::net::TcpListener;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::{AcceptWait, Wake};
use crate::http_server::set_listener_nonblocking::set_listener_nonblocking;

#[cfg(unix)]
pub(in crate::http_server) fn new(listener: TcpListener, stop_flag: Arc<AtomicBool>) -> (AcceptWait, Wake) {
    let listen_nonblocking = set_listener_nonblocking(&listener);
    let (wake_rx, wake_tx) = match UnixStream::pair() {
        Ok((rx, tx)) => {
            // Non-blocking so a stop never blocks on a full buffer. As in
            // the Swift port, a failure here is ignored: one byte into an
            // empty pair does not block.
            let _ = tx.set_nonblocking(true);
            (Some(rx), Some(tx))
        }
        Err(_) => (None, None),
    };
    (AcceptWait { listener, listen_nonblocking, wake_rx, stop_flag }, Wake(wake_tx))
}

#[cfg(not(unix))]
pub(in crate::http_server) fn new(listener: TcpListener, stop_flag: Arc<AtomicBool>) -> (AcceptWait, Wake) {
    let listen_nonblocking = set_listener_nonblocking(&listener);
    (AcceptWait { listener, listen_nonblocking, stop_flag }, Wake)
}
