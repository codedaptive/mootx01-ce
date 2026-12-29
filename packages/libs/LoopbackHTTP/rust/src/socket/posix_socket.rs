use super::sys::{self, SockaddrIn, AF_INET, SOCKADDR_IN_LEN, SOCK_STREAM, SO_REUSEADDR};
use super::SocketError;
use std::os::unix::io::RawFd;

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct POSIXSocket;

impl POSIXSocket {
    pub(crate) fn open_inet_stream() -> Result<RawFd, SocketError> {
        // SAFETY: socket takes only integer arguments.
        let fd = unsafe { sys::socket(i32::from(AF_INET), SOCK_STREAM, 0) };
        if fd < 0 {
            return Err(SocketError::Syscall("socket".into(), sys::errno()));
        }
        sys::set_int_option(fd, SO_REUSEADDR);
        Ok(fd)
    }

    pub(crate) fn bind_listen_inet(fd: RawFd, port: u16, addr_network_order: u32) -> Result<(RawFd, u16), SocketError> {
        let addr = SockaddrIn::new(port, addr_network_order);
        // SAFETY: `addr` is a live sockaddr_in and SOCKADDR_IN_LEN is its size.
        if unsafe { sys::bind(fd, (&addr as *const SockaddrIn).cast(), SOCKADDR_IN_LEN) } != 0 {
            return Err(Self::close_with(fd, "bind"));
        }
        // SAFETY: listen takes only integer arguments.
        if unsafe { sys::listen(fd, 16) } != 0 {
            return Err(Self::close_with(fd, "listen"));
        }
        let mut bound = SockaddrIn::new(0, 0);
        let mut len = SOCKADDR_IN_LEN;
        // SAFETY: `bound` is writable sockaddr_in storage of `len` bytes.
        unsafe { sys::getsockname(fd, (&mut bound as *mut SockaddrIn).cast(), &mut len) };
        Ok((fd, bound.port()))
    }

    fn close_with(fd: RawFd, call: &str) -> SocketError {
        let errno = sys::errno();
        // SAFETY: close takes only an integer; this function owns `fd`.
        unsafe { sys::close(fd) };
        SocketError::Syscall(call.into(), errno)
    }
}
