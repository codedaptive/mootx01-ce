//! `LibcUdsOps`: the libc implementation of `UdsOps`.

use std::ffi::CStr;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

use super::uds_ops::UdsOps;

#[cfg(unix)]
pub(super) struct LibcUdsOps;

#[cfg(unix)]
impl UdsOps for LibcUdsOps {
    type Fd = OwnedFd;

    fn unlink(&self, path: &CStr) {
        // SAFETY: path is NUL-terminated and valid for the duration of the call.
        unsafe { libc::unlink(path.as_ptr()) };
    }

    fn socket(&self) -> io::Result<Self::Fd> {
        // SAFETY: the domain, type and protocol describe a Unix stream socket.
        let raw_fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) };
        if raw_fd == -1 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: socket returned a fresh valid fd; ownership transfers exactly once.
        let fd = unsafe { OwnedFd::from_raw_fd(raw_fd) };
        // SAFETY: fd is live. OwnedFd closes it if setting close-on-exec fails.
        if unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(fd)
    }

    fn bind(
        &self,
        fd: &Self::Fd,
        addr: &libc::sockaddr_un,
        len: libc::socklen_t,
    ) -> io::Result<()> {
        // SAFETY: fd is live and addr is an initialized sockaddr_un of length len.
        if unsafe {
            libc::bind(fd.as_raw_fd(), std::ptr::from_ref(addr).cast(), len)
        } == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn chmod(&self, path: &CStr, mode: libc::mode_t) -> io::Result<()> {
        // SAFETY: path is NUL-terminated and valid for the duration of the call.
        if unsafe { libc::chmod(path.as_ptr(), mode) } == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn listen(&self, fd: &Self::Fd, backlog: libc::c_int) -> io::Result<()> {
        // SAFETY: fd is a live socket descriptor and backlog is passed by value.
        if unsafe { libc::listen(fd.as_raw_fd(), backlog) } == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}
