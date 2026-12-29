//! [`bind_loopback`]: the transport's only bind.

use std::net::TcpListener;

/// Bind a TCP listener to the loopback interface only. Never `INADDR_ANY`.
pub fn bind_loopback(port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", port))
}
