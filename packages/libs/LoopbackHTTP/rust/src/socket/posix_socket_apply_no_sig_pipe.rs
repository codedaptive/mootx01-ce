#[cfg(target_vendor = "apple")]
use super::sys;
use super::POSIXSocket;
use std::os::unix::io::RawFd;

impl POSIXSocket {
    #[doc(hidden)]
    #[cfg(target_vendor = "apple")]
    pub fn apply_no_sig_pipe(fd: RawFd) -> bool {
        if sys::set_int_option(fd, sys::SO_NOSIGPIPE) == 0 {
            return true;
        }
        // SAFETY: close takes only an integer; this function owns `fd` on refusal.
        unsafe { sys::close(fd) };
        false
    }

    #[doc(hidden)]
    #[cfg(target_os = "linux")]
    pub fn apply_no_sig_pipe(_fd: RawFd) -> bool {
        true
    }
}
