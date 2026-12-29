//! `send_shed_response`: the 503 written when the connection cap is reached.

use std::io::Write;
use std::net::TcpStream;

/// Write an HTTP 503 Service Unavailable response to the stream and close.
/// Called on the accept thread when the connection cap is reached, before any
/// request parsing or auth check.
///
/// The explicit `shutdown(Write)` after flushing ensures the kernel sends a
/// FIN rather than a RST, so clients receive a clean EOF and can parse the
/// response body before the connection closes.
pub(super) fn send_shed_response(stream: &mut TcpStream) {
    let body = br#"{"error":"service_unavailable","retry_after":1}"#;
    let head = format!(
        "HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nRetry-After: 1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
    let _ = stream.shutdown(std::net::Shutdown::Write);
}
