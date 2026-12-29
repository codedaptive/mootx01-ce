use super::{POSIXSocket, SocketError};
use std::os::unix::io::RawFd;

impl POSIXSocket {
    pub fn listen_loopback_tcp(port: u16) -> Result<(RawFd, u16), SocketError> {
        let fd = Self::open_inet_stream()?;
        Self::bind_listen_inet(fd, port, 0x7F00_0001_u32.to_be())
    }
}
