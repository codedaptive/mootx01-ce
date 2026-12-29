// codechi:test zit
use loopback_http::{POSIXSocket, SocketError};
use std::os::fd::{FromRawFd, OwnedFd};

#[test]
fn rejects_oversized_unix_path() {
    let path = format!("/tmp/lbh-{}-{}", std::process::id(), "x".repeat(200));
    assert!(path.len() >= 200);
    let result = POSIXSocket::listen_unix(&path);
    // SAFETY: a returned descriptor is owned by this test and closed once on drop.
    let _listener = result.clone().map(|fd| unsafe { OwnedFd::from_raw_fd(fd) });
    assert_eq!(result, Err(SocketError::PathTooLong));
}
