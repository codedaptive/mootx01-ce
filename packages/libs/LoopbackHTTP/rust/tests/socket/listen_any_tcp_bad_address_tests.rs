// codechi:test zit
use loopback_http::{POSIXSocket, SocketError};
use std::os::fd::{FromRawFd, OwnedFd};

#[test]
fn rejects_unparseable_address() {
    let result = POSIXSocket::listen_any_tcp(0, "not-an-address");
    // SAFETY: a returned descriptor is owned by this test and closed once on drop.
    let _listener = result.clone().map(|(fd, _)| unsafe { OwnedFd::from_raw_fd(fd) });
    assert_eq!(result, Err(SocketError::Syscall("inet_pton".into(), 22)));
}
