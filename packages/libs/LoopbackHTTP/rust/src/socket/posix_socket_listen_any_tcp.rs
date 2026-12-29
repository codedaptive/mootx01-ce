use super::sys::{self, AF_INET, EINVAL};
use super::{POSIXSocket, SocketError};
use std::ffi::CString;
use std::os::unix::io::RawFd;

impl POSIXSocket {
    pub fn listen_any_tcp(port: u16, bind_address: &str) -> Result<(RawFd, u16), SocketError> {
        let fd = Self::open_inet_stream()?;
        let Some(addr) = parse_ipv4(bind_address) else {
            // SAFETY: close takes only an integer; this function owns `fd`.
            unsafe { sys::close(fd) };
            return Err(SocketError::Syscall("inet_pton".into(), EINVAL));
        };
        Self::bind_listen_inet(fd, port, addr)
    }
}

fn parse_ipv4(text: &str) -> Option<u32> {
    let c = CString::new(text).ok()?;
    let mut addr: u32 = 0;
    // SAFETY: `c` is NUL-terminated and `addr` is 4 writable bytes, the size of in_addr.
    let parsed = unsafe { sys::inet_pton(i32::from(AF_INET), c.as_ptr(), (&mut addr as *mut u32).cast()) };
    (parsed == 1).then_some(addr)
}
