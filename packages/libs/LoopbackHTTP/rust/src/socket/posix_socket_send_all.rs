use super::sys;
use super::POSIXSocket;
use std::os::unix::io::RawFd;

impl POSIXSocket {
    pub fn send_all(fd: RawFd, data: &[u8]) -> bool {
        let mut remaining = data;
        while !remaining.is_empty() {
            match usize::try_from(send_some(fd, remaining)) {
                Ok(written) if written > 0 => remaining = &remaining[written..],
                _ => return false,
            }
        }
        true
    }
}

#[cfg(target_vendor = "apple")]
fn send_some(fd: RawFd, bytes: &[u8]) -> isize {
    // SAFETY: `bytes` is readable for its full length during the call.
    unsafe { sys::write(fd, bytes.as_ptr().cast(), bytes.len()) }
}

#[cfg(target_os = "linux")]
fn send_some(fd: RawFd, bytes: &[u8]) -> isize {
    // SAFETY: `bytes` is readable for its full length during the call.
    unsafe { sys::send(fd, bytes.as_ptr().cast(), bytes.len(), sys::MSG_NOSIGNAL) }
}
