use std::ffi::{c_char, c_void, CString};
use std::os::unix::io::RawFd;

#[cfg(target_vendor = "apple")]
pub(crate) use super::sys_darwin::*;
#[cfg(target_os = "linux")]
pub(crate) use super::sys_linux::*;

extern "C" {
    pub(crate) fn socket(domain: i32, kind: i32, protocol: i32) -> RawFd;
    pub(crate) fn setsockopt(fd: RawFd, level: i32, name: i32, value: *const c_void, len: u32) -> i32;
    pub(crate) fn bind(fd: RawFd, addr: *const c_void, len: u32) -> i32;
    pub(crate) fn listen(fd: RawFd, backlog: i32) -> i32;
    pub(crate) fn accept(fd: RawFd, addr: *mut c_void, len: *mut u32) -> RawFd;
    pub(crate) fn getsockname(fd: RawFd, addr: *mut c_void, len: *mut u32) -> i32;
    pub(crate) fn inet_pton(family: i32, src: *const c_char, dst: *mut c_void) -> i32;
    pub(crate) fn read(fd: RawFd, buf: *mut c_void, count: usize) -> isize;
    #[cfg(target_vendor = "apple")]
    pub(crate) fn write(fd: RawFd, buf: *const c_void, count: usize) -> isize;
    #[cfg(target_os = "linux")]
    pub(crate) fn send(fd: RawFd, buf: *const c_void, count: usize, flags: i32) -> isize;
    pub(crate) fn close(fd: RawFd) -> i32;
    pub(crate) fn unlink(path: *const c_char) -> i32;
    pub(crate) fn chmod(path: *const c_char, mode: Mode) -> i32;
}

pub(crate) fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

pub(crate) fn c_prefix(path: &str) -> &[u8] {
    let bytes = path.as_bytes();
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

pub(crate) fn c_path(path: &str) -> CString {
    CString::new(c_prefix(path)).unwrap_or_default()
}

pub(crate) fn set_int_option(fd: RawFd, name: i32) -> i32 {
    let one: i32 = 1;
    // SAFETY: `one` is a live i32 and the length passed is its size, 4 bytes.
    unsafe { setsockopt(fd, SOL_SOCKET, name, (&one as *const i32).cast(), 4) }
}
