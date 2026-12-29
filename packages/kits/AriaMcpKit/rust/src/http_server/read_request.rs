//! [`read_request`]: reads and parses one request off the socket, with the
//! header cap and the byte search only it uses.

use std::collections::HashMap;
use std::net::TcpStream;
use std::time::{Duration, Instant};

use loopback_http::HTTPRequest;
use serving_lib::host_guard_response;

use super::read_before::read_before;
use super::{content_length, head_lines, header_fields};

/// Header block cap — guards against an unbounded read from a misbehaving
/// (loopback-but-hostile) peer.
const MAX_HEADER_BYTES: usize = 64 * 1024;

/// Read one HTTP/1.1 request: request line + headers, then up to
/// Content-Length body bytes bounded by `max_body_bytes`. The Host, Origin and
/// Accept values are trimmed of SP and HTAB only (`header_fields::HeaderFields`).
/// `None` when the head is refused by `head_lines::head_lines` or its
/// Content-Length is refused by `content_length::content_length`.
pub(super) fn read_request(stream: &mut TcpStream, max_body_bytes: usize) -> Option<HTTPRequest> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut buf: Vec<u8> = Vec::new();
    let mut tmp = [0u8; 16 * 1024];

    // Read until the header terminator (CRLF CRLF).
    let header_end = loop {
        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
            break pos + 4;
        }
        if buf.len() > MAX_HEADER_BYTES {
            return None;
        }
        let n = read_before(stream, deadline, &mut tmp)?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
    };

    let header_text = std::str::from_utf8(&buf[..header_end]).ok()?;
    let (request_line, headers) = head_lines::head_lines(header_text)?;
    let method = request_line.split(' ').next()?.to_owned();

    // Extract path and query string from request target.
    // e.g. "GET /api/lattice?foo=bar HTTP/1.1" → path="/api/lattice", query="foo=bar"
    let target = request_line.split(' ').nth(1).unwrap_or("/");
    let (path, query) = if let Some(q) = target.find('?') {
        (target[..q].to_owned(), target[q + 1..].to_owned())
    } else {
        (target.to_owned(), String::new())
    };

    let content_length = content_length::content_length(&headers)?;
    let header_fields::HeaderFields {
        host,
        origin,
        accept,
    } = header_fields::HeaderFields::from_pairs(&headers);

    let headers: HashMap<String, String> = [("host", host), ("origin", origin), ("accept", accept)]
        .into_iter()
        .filter_map(|(name, value)| value.map(|value| (name.to_owned(), value)))
        .collect();
    let want = content_length.min(max_body_bytes);
    let mut body = buf.split_off(header_end);
    body.truncate(want);
    let mut request = HTTPRequest::new(method, path, query, headers, body, i64::try_from(content_length).ok()?);
    if host_guard_response(&request).is_some() {
        return Some(request);
    }
    while request.body.len() < want {
        match read_before(stream, deadline, &mut tmp) {
            Some(n) if n > 0 => request.body.extend_from_slice(&tmp[..n]),
            _ => break,
        }
    }
    request.body.truncate(want);
    Some(request)
}

/// Find the first index of `needle` in `haystack`.
fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}
