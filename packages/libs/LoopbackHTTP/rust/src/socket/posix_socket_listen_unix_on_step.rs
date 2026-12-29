use super::{POSIXSocket, SocketError, SystemUnixListenOps, UnixListenStep};
use std::os::unix::io::RawFd;

impl POSIXSocket {
    pub fn listen_unix_on_step(path: &str, on_step: impl FnMut(UnixListenStep)) -> Result<RawFd, SocketError> {
        Self::listen_unix_with_ops(path, &mut SystemUnixListenOps::new(path), on_step)
    }
}
