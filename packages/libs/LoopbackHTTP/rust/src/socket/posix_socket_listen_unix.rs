use super::{POSIXSocket, SocketError};
use std::os::unix::io::RawFd;

impl POSIXSocket {
    pub fn listen_unix(path: &str) -> Result<RawFd, SocketError> {
        Self::listen_unix_on_step(path, |_| {})
    }
}
