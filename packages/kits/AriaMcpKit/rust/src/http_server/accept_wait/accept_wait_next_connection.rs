//! `AcceptWait::next_connection`: the wait itself.
//!
//! On unix it calls `poll(2)`. `poll` is declared here by hand because the
//! crate takes no `libc` dependency; it is this transport's only FFI call and
//! its only `unsafe`, needed because there is no safe std API that waits on a
//! listener and a wake socket at once.

#[cfg(unix)]
use std::os::fd::AsRawFd;
#[cfg(unix)]
use std::os::raw::{c_int, c_short};
use std::net::TcpStream;
use std::sync::atomic::Ordering;
#[cfg(not(unix))]
use std::time::Duration;

use super::AcceptWait;
use crate::http_server::accept_blocking::accept_blocking;

// `nfds_t`: unsigned long on Linux, unsigned int on Darwin and the BSDs.
#[cfg(all(unix, any(target_os = "linux", target_os = "android")))]
type NfdsT = std::os::raw::c_ulong;
#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
type NfdsT = std::os::raw::c_uint;

#[cfg(unix)]
const POLLIN: c_short = 0x1;
/// Poll timeout (ms) when there is no wake pair: the loop sees the stop
/// flag within one timeout.
#[cfg(unix)]
const NO_WAKE_TIMEOUT_MS: c_int = 100;

/// `struct pollfd`.
#[cfg(unix)]
#[repr(C)]
struct PollFd {
    fd: c_int,
    events: c_short,
    revents: c_short,
}

#[cfg(unix)]
extern "C" {
    fn poll(fds: *mut PollFd, nfds: NfdsT, timeout: c_int) -> c_int;
}

/// Pause between accept tries; bounds how long the loop takes to see the
/// stop flag.
#[cfg(not(unix))]
const RETRY_INTERVAL: Duration = Duration::from_millis(100);

#[cfg(unix)]
impl AcceptWait {
    /// Waits for the next connection and returns it in blocking mode;
    /// `None` once the stop flag is set. `poll` ignores a negative fd: the
    /// listener is left out when it is not non-blocking, the wake end
    /// when there is no pair.
    pub(in crate::http_server) fn next_connection(&mut self) -> Option<TcpStream> {
        let listen_fd = if self.listen_nonblocking { self.listener.as_raw_fd() } else { -1 };
        let wake_fd = self.wake_rx.as_ref().map_or(-1, |rx| rx.as_raw_fd());
        let timeout = if self.wake_rx.is_some() { -1 } else { NO_WAKE_TIMEOUT_MS };
        let mut fds = [
            PollFd { fd: listen_fd, events: POLLIN, revents: 0 },
            PollFd { fd: wake_fd, events: POLLIN, revents: 0 },
        ];
        loop {
            if self.stop_flag.load(Ordering::Acquire) {
                return None;
            }
            // SAFETY: `fds` is a live, exclusively borrowed array of
            // `fds.len()` `#[repr(C)]` pollfd records; `poll` writes only
            // their `revents` fields. Both fds stay open while `self` lives.
            let ready = unsafe { poll(fds.as_mut_ptr(), fds.len() as NfdsT, timeout) };
            if self.stop_flag.load(Ordering::Acquire) {
                return None;
            }
            // A failed poll (EINTR included), a timeout, or only the wake
            // end ready goes back to the top.
            if ready <= 0 || fds[0].revents == 0 {
                continue;
            }
            if let Some(stream) = accept_blocking(&self.listener) {
                return Some(stream);
            }
        }
    }
}

#[cfg(not(unix))]
impl AcceptWait {
    /// Waits for the next connection and returns it in blocking mode;
    /// `None` once the stop flag is set.
    pub(in crate::http_server) fn next_connection(&mut self) -> Option<TcpStream> {
        loop {
            if self.stop_flag.load(Ordering::Acquire) {
                return None;
            }
            if self.listen_nonblocking {
                if let Some(stream) = accept_blocking(&self.listener) {
                    return Some(stream);
                }
            }
            std::thread::sleep(RETRY_INTERVAL);
        }
    }
}
