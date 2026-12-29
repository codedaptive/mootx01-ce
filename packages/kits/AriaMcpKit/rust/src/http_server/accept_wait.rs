//! How the accept thread waits for a connection or the stop.
//!
//! On unix: `poll(2)` on the listener and the read end of a wake socket pair.
//! Off unix there is no `poll`, so it tries a non-blocking accept every 100 ms
//! and checks the stop flag between tries. Each item below and in
//! `accept_wait/` has one definition per platform, chosen by `cfg(unix)`.
//!
//! This file holds the module's `mod` lines and the [`AcceptWait`] type.

mod accept_wait_next_connection;
mod new;
mod wake;
mod wake_wake;

use std::net::TcpListener;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub(super) use new::new;
pub(super) use wake::Wake;

/// The accept thread's side: owns the listener and the wake pair's read end.
#[cfg(unix)]
pub(super) struct AcceptWait {
    listener: TcpListener,
    listen_nonblocking: bool,
    wake_rx: Option<UnixStream>,
    stop_flag: Arc<AtomicBool>,
}

/// The accept thread's side: owns the listener.
#[cfg(not(unix))]
pub(super) struct AcceptWait {
    listener: TcpListener,
    listen_nonblocking: bool,
    stop_flag: Arc<AtomicBool>,
}
