//! `listen_unix`: validate the path, then bind, chmod 0600 and listen; with its mode and backlog.

use std::ffi::CString;
use std::io::{self, ErrorKind};

use super::uds_ops::UdsOps;

/// The mode applied to the Unix socket file before listen: owner-only (0600).
/// (Windows uses the named-pipe ACL instead — see the security-boundary header in `control_channel.rs`.)
#[cfg(unix)]
const SOCKET_MODE: libc::mode_t = 0o600;

/// Match interprocess's listener backlog so wrapping the fd changes no queue limit.
#[cfg(unix)]
const SOCKET_BACKLOG: libc::c_int = libc::SOMAXCONN;

/// Validate the pathname and bind, chmod 0600, then listen on a Unix socket.
/// The ops seam lets a test fake check this order and cleanup without a real socket.
/// After a successful bind, chmod or listen failure triggers a best-effort unlink.
/// A bind failure does not unlink again: the path may belong to someone else's socket.
#[cfg(unix)]
pub(super) fn listen_unix<O: UdsOps>(ops: &O, socket_path: &str) -> io::Result<O::Fd> {
    let path = CString::new(socket_path)
        .map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))?;
    // SAFETY: sockaddr_un contains only integer fields; all-zero is valid initialization.
    let mut addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    if path.as_bytes_with_nul().len() > addr.sun_path.len() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "Unix socket path is too long",
        ));
    }
    addr.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (slot, byte) in addr.sun_path.iter_mut().zip(path.as_bytes_with_nul()) {
        *slot = *byte as libc::c_char;
    }
    // Full sockaddr_un length includes the terminating NUL and is accepted on
    // Linux and Darwin; the unused pathname bytes remain zero.
    let len = std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t;
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        addr.sun_len = std::mem::size_of::<libc::sockaddr_un>() as u8;
    }

    ops.unlink(&path);
    let fd = ops.socket()?;
    ops.bind(&fd, &addr, len)?;
    if let Err(error) = ops.chmod(&path, SOCKET_MODE) {
        ops.unlink(&path);
        return Err(error);
    }
    if let Err(error) = ops.listen(&fd, SOCKET_BACKLOG) {
        ops.unlink(&path);
        return Err(error);
    }
    Ok(fd)
}
