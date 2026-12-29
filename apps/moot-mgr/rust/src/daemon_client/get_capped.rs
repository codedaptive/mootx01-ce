use std::io::Write;
use std::net::TcpStream;
use std::time::Instant;

use super::deadline_stream::DeadlineStream;
use super::proxy_get_error::ProxyGetError;
use super::read_capped_response::read_capped_response;
use super::remaining_timeout::remaining_timeout;
use super::timeout::TIMEOUT;

/// Issue the daemon GET with an exclusive body-byte `cap` and typed failures.
///
/// Its only caller is `get`, at `MAX_PROXY_RESPONSE_BYTES`. `Connection: close`
/// frames the body by EOF, without parsing Content-Length. The response head
/// has its separate `MAX_PROXY_HEADER_BYTES` bound and all I/O shares the
/// original `TIMEOUT`.
/// Reaching `cap` returns `ResponseTooLarge`, never `Timeout` or a partial body.
pub(crate) fn get_capped(
    host: &str,
    port: u16,
    path: &str,
    cap: u64,
) -> Result<Vec<u8>, ProxyGetError> {
    let deadline = Instant::now() + TIMEOUT;
    let addr = format!("{host}:{port}");
    let socket_addr: std::net::SocketAddr = addr.parse().map_err(|_| ProxyGetError::InvalidAddress)?;

    let stream = TcpStream::connect_timeout(&socket_addr, remaining_timeout(deadline)?)?;
    let mut stream = DeadlineStream { stream, deadline };

    // HTTP/1.0 GET — simplest framing: the server closes the connection after
    // the response body, so we read to EOF and get exactly the full body with
    // no chunked-transfer complexity.
    let request = format!(
        "GET {path} HTTP/1.0\r\nHost: {host}:{port}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes())?;
    stream.flush()?;

    read_capped_response(stream, cap, || remaining_timeout(deadline))
}
