use super::POSIXSocket;
use std::os::unix::io::RawFd;

impl POSIXSocket {
    pub fn accept_one(listen_fd: RawFd) -> Option<RawFd> {
        Self::accept_one_protected(listen_fd, Self::apply_no_sig_pipe)
    }
}
