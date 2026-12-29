use super::sys;
use super::POSIXSocket;
use std::os::unix::io::RawFd;
use std::ptr;

impl POSIXSocket {
    #[doc(hidden)]
    pub fn accept_one_protected(listen_fd: RawFd, mut protect: impl FnMut(RawFd) -> bool) -> Option<RawFd> {
        loop {
            // SAFETY: null address and length pointers are allowed by accept.
            let cfd = unsafe { sys::accept(listen_fd, ptr::null_mut(), ptr::null_mut()) };
            if cfd < 0 {
                return None;
            }
            if protect(cfd) {
                return Some(cfd);
            }
        }
    }
}
