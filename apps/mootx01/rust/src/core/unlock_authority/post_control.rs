//! One POST to a daemon control endpoint, shared by unlock and lock.

use std::io;
use std::io::Write as _;
use std::net::TcpStream;

/// POST `body` to `http://127.0.0.1:<port><path>` and return the response
/// body as raw bytes.
///
/// Uses a raw `TcpStream` (matching the existing `daemon_client::post_frame`
/// pattern) to keep the dependency surface minimal — no reqwest, no tokio.
/// The control endpoints return small JSON responses so buffering the whole
/// body in memory is safe.
pub(super) fn post_control(port: u16, path: &str, body: &[u8]) -> io::Result<Vec<u8>> {
    let addr = format!("127.0.0.1:{port}");
    let mut stream = TcpStream::connect(&addr)
        .map_err(|e| io::Error::new(e.kind(), format!("daemon not running on port {port}: {e}")))?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;

    // Hand-rolled HTTP/1.1 POST — same approach as daemon_client::post_frame.
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(request.as_bytes())?;
    stream.write_all(body)?;

    // Read the full response.
    let mut response = Vec::new();
    io::Read::read_to_end(&mut stream, &mut response)?;

    // Split status line from body (find the double-CRLF header separator).
    if let Some(sep) = find_header_end(&response) {
        // Parse status code from the first line.
        let header = String::from_utf8_lossy(&response[..sep]);
        let status = header
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);
        if status != 200 {
            let body_text = String::from_utf8_lossy(&response[sep + 4..]).to_string();
            return Err(io::Error::new(
                io::ErrorKind::Other,
                format!("daemon returned HTTP {status}: {body_text}"),
            ));
        }
        Ok(response[sep + 4..].to_vec())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, "malformed HTTP response"))
    }
}

/// Find the position of `\r\n\r\n` (the HTTP header/body separator) in `buf`.
fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

#[cfg(test)]
#[path = "post_control_tests.rs"]
mod tests;
