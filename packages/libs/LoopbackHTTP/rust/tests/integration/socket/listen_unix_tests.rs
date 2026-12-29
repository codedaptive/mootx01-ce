use super::support::{ZeroUmask, PROCESS_STATE};
use crate::wire::socket_pair::SocketPath;
use loopback_http::POSIXSocket;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};

#[test]
fn removes_stale_file_binds_owner_only_and_accepts() {
    let _lock = PROCESS_STATE.lock().unwrap();
    let path = SocketPath::new();
    std::fs::write(&path.0, b"stale").unwrap();
    assert!(std::fs::metadata(&path.0).unwrap().is_file());
    let mask = ZeroUmask::new();
    let fd = POSIXSocket::listen_unix(path.0.to_str().unwrap()).unwrap();
    drop(mask);
    // SAFETY: listen_unix returns an owned listener descriptor.
    let listener = unsafe { UnixListener::from_raw_fd(fd) };
    let metadata = std::fs::metadata(&path.0).unwrap();
    assert!(metadata.file_type().is_socket());
    assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
    let _client = UnixStream::connect(&path.0).unwrap();
    // SAFETY: accept_one returns an owned descriptor.
    let _accepted = unsafe { OwnedFd::from_raw_fd(POSIXSocket::accept_one(listener.as_raw_fd()).unwrap()) };
}
