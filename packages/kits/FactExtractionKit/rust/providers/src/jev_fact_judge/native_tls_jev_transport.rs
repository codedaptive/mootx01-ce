use super::{JevJudgeFailure, JEV_HOST, JEV_TIMEOUT};
use std::net::ToSocketAddrs;

/// The product's Jev transport: a hand-built HTTPS client over the
/// `native-tls` crate already in the tree (no new
/// crate). Narrow on purpose: the one fixed host and path, one request per
/// connection, HTTP/1.0 with `Connection: close` (so no chunked body is
/// asked for, and one that arrives is refused), the name lookup bounded at
/// 10 s on a helper thread (std's lookup has no timeout of its own; a lookup
/// that outlives it finishes on that thread and is dropped), each resolved
/// address tried in turn, the connect, every read and write (the TLS
/// handshake included, through `JevDeadlineStream`) at 10 s a step and never
/// past the whole request's 30 s deadline, the header and body caps,
/// reading stopped once `Content-Length` bytes arrived, certificate and
/// hostname checks at the `native-tls` defaults (the platform's trust store),
/// and no redirect is followed (a 3xx is returned and read as `Redirect`). The
/// key is written into the request and nowhere else.
pub struct NativeTlsJevTransport;

impl NativeTlsJevTransport {
    /// The resolved addresses of the fixed host, or `Timeout` past `JEV_TIMEOUT`.
    pub(super) fn resolve() -> Result<Vec<std::net::SocketAddr>, JevJudgeFailure> {
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send((JEV_HOST, 443).to_socket_addrs().map(|addresses| addresses.collect::<Vec<_>>()));
        });
        match receiver.recv_timeout(JEV_TIMEOUT) {
            Ok(Ok(addresses)) if !addresses.is_empty() => Ok(addresses),
            Ok(_) => Err(JevJudgeFailure::Offline),
            Err(_) => Err(JevJudgeFailure::Timeout),
        }
    }
}
