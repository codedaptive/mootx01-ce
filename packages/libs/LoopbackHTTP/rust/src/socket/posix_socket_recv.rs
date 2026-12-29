use super::sys;
use super::POSIXSocket;
use std::os::unix::io::RawFd;

impl POSIXSocket {
    pub fn recv(fd: RawFd, max: usize) -> Option<Vec<u8>> {
        let mut buf = vec![0u8; max];
        // SAFETY: `buf` is `max` writable bytes that outlive the call.
        let n = unsafe { sys::read(fd, buf.as_mut_ptr().cast(), max) };
        let n = usize::try_from(n).ok()?;
        buf.truncate(n);
        Some(buf)
    }
}
