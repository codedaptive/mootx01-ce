use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PATH: AtomicUsize = AtomicUsize::new(0);

pub(crate) struct SocketPath(pub PathBuf);

impl SocketPath {
    pub(crate) fn new() -> Self {
        Self(PathBuf::from(format!("/tmp/lbh-{}-{}.sock", std::process::id(), NEXT_PATH.fetch_add(1, Ordering::Relaxed))))
    }
}

impl Drop for SocketPath {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(target_vendor = "apple")]
pub(crate) mod apple {
    use super::SocketPath;
    use loopback_http::POSIXSocket;
    use std::io::Read;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::time::Duration;

    extern "C" {
        fn getsockopt(fd: i32, level: i32, name: i32, value: *mut i32, len: *mut u32) -> i32;
        pub(crate) fn pipe(fds: *mut i32) -> i32;
        pub(crate) fn fcntl(fd: i32, command: i32, ...) -> i32;
        pub(crate) fn write(fd: i32, data: *const u8, len: usize) -> isize;
    }

    pub(crate) fn owned(fd: RawFd) -> OwnedFd {
        // SAFETY: callers pass a newly returned, exclusively owned descriptor.
        unsafe { OwnedFd::from_raw_fd(fd) }
    }

    pub(crate) fn protected(fd: RawFd) -> bool {
        let mut value = 0;
        let mut len = 4;
        // SAFETY: value and len are valid writable storage of the declared sizes.
        let rc = unsafe { getsockopt(fd, 0xffff, 0x1022, &mut value, &mut len) };
        assert_eq!(rc, 0);
        assert_eq!(len, 4);
        value != 0
    }

    pub(crate) struct ConnectedListener {
        pub(crate) path: SocketPath,
        pub(crate) listener: UnixListener,
        pub(crate) client: UnixStream,
    }

    impl ConnectedListener {
        pub(crate) fn new() -> Self {
            let path = SocketPath::new();
            let fd = POSIXSocket::listen_unix(path.0.to_str().unwrap()).unwrap();
            // SAFETY: listen_unix returns an owned listener descriptor.
            let listener = unsafe { UnixListener::from_raw_fd(fd) };
            listener.set_nonblocking(true).unwrap();
            let client = Self::connect(&path);
            Self { path, listener, client }
        }

        pub(crate) fn connect(path: &SocketPath) -> UnixStream {
            let client = UnixStream::connect(&path.0).unwrap();
            client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            client
        }

        pub(crate) fn accept(&self) -> OwnedFd {
            owned(POSIXSocket::accept_one(self.listener.as_raw_fd()).unwrap())
        }
    }

    pub(crate) fn assert_eof(client: &mut UnixStream) {
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
    }
}
