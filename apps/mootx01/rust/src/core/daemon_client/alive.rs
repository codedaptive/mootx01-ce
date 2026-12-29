//! Whether the daemon answers.

use std::net::TcpStream;
use std::time::Duration;

/// Whether the daemon answers on the port.
pub fn alive(port: u16) -> bool {
    TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(250),
    )
    .is_ok()
}
