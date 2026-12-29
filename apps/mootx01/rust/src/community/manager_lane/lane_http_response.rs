//! `LaneHttpResponse`: one HTTP answer from the manager lane, and its wire
//! form. Nothing here logs a response.

use std::collections::BTreeMap;
use std::io::{self, Write};

/// A status, headers and a body. It derives no `Debug`: a body can carry an
/// issued session token.
pub struct LaneHttpResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl LaneHttpResponse {
    /// A status with no headers and no body (202, 204).
    pub(super) fn empty(status: u16) -> Self {
        Self { status, headers: BTreeMap::new(), body: Vec::new() }
    }

    /// A JSON answer: `Content-Type: application/json` and `body`.
    pub(super) fn json(status: u16, body: Vec<u8>) -> Self {
        Self { status, headers: BTreeMap::from([("Content-Type".into(), "application/json".into())]), body }
    }

    /// The JSON error answer every refusal uses: `{"error":"<code>"}`.
    pub(super) fn error(status: u16, code: &str) -> Self {
        Self::json(status, format!("{{\"error\":\"{code}\"}}").into_bytes())
    }

    /// Writes the status line, the headers and the body as one buffer.
    /// `Content-Length` is computed from the body and replaces a header of
    /// that name in any letter case. The header order: a header spelled
    /// exactly `Content-Type`, then `Content-Length`, then the others sorted
    /// by name, then `Connection: close`, always, even after a caller's own
    /// `Connection` header.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        let mut head = format!("HTTP/1.1 {} {}\r\n", self.status, reason(self.status));
        if let Some(content_type) = self.headers.get("Content-Type") {
            head.push_str(&format!("Content-Type: {content_type}\r\n"));
        }
        head.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
        for (name, value) in &self.headers {
            if name != "Content-Type" && !name.eq_ignore_ascii_case("content-length") {
                head.push_str(&format!("{name}: {value}\r\n"));
            }
        }
        head.push_str("Connection: close\r\n\r\n");
        let mut wire = head.into_bytes();
        wire.extend_from_slice(&self.body);
        writer.write_all(&wire)?;
        writer.flush()
    }
}

/// The standard reason phrase; "Unknown" for a status outside this list, so
/// an unlisted status never reads as success.
fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        421 => "Misdirected Request",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Unknown",
    }
}

#[cfg(test)] #[path = "lane_http_response_tests.rs"] mod tests;
