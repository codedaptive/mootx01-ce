//! [`write_http_response`]: the response writer for routed requests.

use std::io::Write;
use std::net::TcpStream;

/// Write an HTTP/1.1 response. `Content-Type: application/json` is sent only when
/// there is a body (matching the Swift transport's empty-202 shape); 405 carries
/// `Allow: POST`.
pub(super) fn write_http_response(stream: &mut TcpStream, status: u16, body: &[u8]) {
    let reason = match status {
        200 => "OK",
        202 => "Accepted",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        421 => "Misdirected Request",
        _ => "OK",
    };
    let mut head = format!("HTTP/1.1 {status} {reason}\r\n");
    if !body.is_empty() {
        head.push_str("Content-Type: application/json\r\n");
    }
    head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    if status == 405 {
        head.push_str("Allow: POST\r\n");
    }
    head.push_str("Connection: close\r\n\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}
