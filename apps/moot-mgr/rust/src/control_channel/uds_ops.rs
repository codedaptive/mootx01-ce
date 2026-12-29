//! `UdsOps`: the Unix socket operations `listen_unix` sequences.

use std::ffi::CStr;
use std::io;

/// Unix socket operations separated from sequencing so a test fake can check
/// call order and failure cleanup without creating a real socket.
#[cfg(unix)]
pub(super) trait UdsOps {
    type Fd;
    fn unlink(&self, path: &CStr);
    fn socket(&self) -> io::Result<Self::Fd>;
    fn bind(&self, fd: &Self::Fd, addr: &libc::sockaddr_un, len: libc::socklen_t)
        -> io::Result<()>;
    fn chmod(&self, path: &CStr, mode: libc::mode_t) -> io::Result<()>;
    fn listen(&self, fd: &Self::Fd, backlog: libc::c_int) -> io::Result<()>;
}
