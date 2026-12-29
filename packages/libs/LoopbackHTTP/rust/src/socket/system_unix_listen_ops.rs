use super::sys::{self, Mode, SockaddrUn, AF_UNIX, ENAMETOOLONG, SOCKADDR_UN_LEN, SOCK_STREAM};
use super::UnixListenOps;
use std::os::unix::io::RawFd;

#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemUnixListenOps {
    path: String,
}

impl SystemUnixListenOps {
    pub fn new(path: &str) -> SystemUnixListenOps {
        SystemUnixListenOps { path: path.to_owned() }
    }
}

fn status(result: i32) -> i32 {
    if result == 0 {
        0
    } else {
        sys::errno()
    }
}

impl UnixListenOps for SystemUnixListenOps {
    fn unlink(&mut self, path: &str) {
        let c = sys::c_path(path);
        // SAFETY: `c` is a NUL-terminated string that outlives the call.
        unsafe { sys::unlink(c.as_ptr()) };
    }

    fn socket(&mut self) -> (RawFd, i32) {
        // SAFETY: socket takes only integer arguments.
        let fd = unsafe { sys::socket(i32::from(AF_UNIX), SOCK_STREAM, 0) };
        (fd, if fd >= 0 { 0 } else { sys::errno() })
    }

    fn bind(&mut self, fd: RawFd) -> i32 {
        let Some(addr) = SockaddrUn::new(sys::c_prefix(&self.path)) else {
            return ENAMETOOLONG;
        };
        // SAFETY: `addr` is a live sockaddr_un and SOCKADDR_UN_LEN is its size.
        status(unsafe { sys::bind(fd, (&addr as *const SockaddrUn).cast(), SOCKADDR_UN_LEN) })
    }

    fn chmod(&mut self, path: &str, mode: u32) -> i32 {
        let Ok(mode) = Mode::try_from(mode) else {
            return sys::EINVAL;
        };
        let c = sys::c_path(path);
        // SAFETY: `c` is a NUL-terminated string that outlives the call.
        status(unsafe { sys::chmod(c.as_ptr(), mode) })
    }

    fn listen(&mut self, fd: RawFd, backlog: i32) -> i32 {
        // SAFETY: listen takes only integer arguments.
        status(unsafe { sys::listen(fd, backlog) })
    }

    fn close(&mut self, fd: RawFd) {
        // SAFETY: close takes only an integer; the caller owns `fd`.
        unsafe { sys::close(fd) };
    }
}
