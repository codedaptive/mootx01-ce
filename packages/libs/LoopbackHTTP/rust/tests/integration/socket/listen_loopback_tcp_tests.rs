use loopback_http::POSIXSocket;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

#[test]
fn binds_loopback_address_and_accepts() {
    let (fd, port) = POSIXSocket::listen_loopback_tcp(0).unwrap();
    // SAFETY: listen_loopback_tcp returns an owned descriptor.
    let listener = unsafe { TcpListener::from_raw_fd(fd) };
    assert_ne!(port, 0);
    assert_eq!(listener.local_addr().unwrap(), SocketAddr::from(([127, 0, 0, 1], port)));
    let _client = TcpStream::connect(SocketAddr::from(([127, 0, 0, 1], port))).unwrap();
    // SAFETY: accept_one returns an owned descriptor.
    let _accepted = unsafe { OwnedFd::from_raw_fd(POSIXSocket::accept_one(listener.as_raw_fd()).unwrap()) };
}
