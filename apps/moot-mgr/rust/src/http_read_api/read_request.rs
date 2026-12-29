//! `read_request`: parse one request (head and capped body), with its header and body caps.

use std::io::Read;
use std::net::TcpStream;

use super::http_request::HttpRequest;
use super::{has_malformed_head_line, is_token, parse_content_length, trim_ows};

/// Header block cap — guards against an unbounded read from a misbehaving
/// (loopback-but-hostile) peer. Matches the ARIA_MCP Rust default.
const MAX_HEADER_BYTES: usize = 64 * 1024;
/// Request body cap, shared by every route. 64 KiB matches the Swift LoopbackHTTP
/// default, so both ports refuse the same bodies. A declared Content-Length above
/// this is refused 413 by `request_gate`, and the read never goes past the cap.
const MAX_BODY_BYTES: usize = 64 * 1024;

// ───────────────────────── minimal HTTP transport ──────────────────────────

/// Read and parse one HTTP request from the stream (headers + optional body).
/// Returns `None` on a malformed or oversized header block, or when the peer
/// closes or errors before the header block ends. Malformed includes, in the head
/// (the bytes before the first CRLFCRLF): a bare CR or LF in any line, a header
/// line starting with SP or HTAB (obs-fold), an empty field name, SP or HTAB
/// between the field name and the colon, and a field name (the text before the
/// first colon, exactly as written) that is not an RFC 9110 token; and, in the
/// headers, a Content-Length value that is not valid (`parse_content_length`) or a
/// Content-Length repeated with a differing value (RFC 9112 section 6.3; equal
/// values such as 5 and 005 are accepted). `serve` writes no response to a `None`
/// and closes the connection, as moot-mgr Swift does when LoopbackHTTP's read
/// returns nil. A header line with no colon is ignored. A body that stops short of its
/// declared length is not `None`: the request comes back with
/// `is_body_truncated()` true, and `request_gate` refuses it 413. Hand-rolled to
/// keep the host zero-dependency (mirrors the ARIA_MCP Rust transport's minimal
/// parser).
pub(super) fn read_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 8192];
    // Read until we have the full header block (CRLFCRLF) or hit the cap.
    let header_end = loop {
        if let Some(pos) = find_subsequence(&buf, b"\r\n\r\n") {
            break pos;
        }
        if buf.len() > MAX_HEADER_BYTES {
            return None;
        }
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            // Connection closed before a full header block.
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
    };

    // Reject malformed UTF-8 anywhere in the head before routing or applying control verbs.
    let head = String::from_utf8(buf[..header_end].to_vec()).ok()?;
    if has_malformed_head_line(&head) {
        return None;
    }
    let mut lines = head.split("\r\n");
    let request_line = lines.next()?;
    // SP is the only separator: a TAB, VT, FF or U+00A0 is part of the token beside it.
    // LoopbackHTTP splits by Unicode scalar too, so an SP before a combining scalar separates.
    let mut parts = request_line.split(' ').filter(|p| !p.is_empty());
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };

    let mut bearer_token = None;
    let mut accept = None;
    let mut origin = None;
    let mut host = None;
    let mut content_length: Option<usize> = None;
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            if !is_token(name) {
                return None;
            }
            // Value OWS is SP and HTAB only (S-672), as in Swift's LoopbackHTTP.
            let value = trim_ows(value);
            // A non-ASCII name (U+212A included) has already ended the read above; the match folds ASCII A-Z only.
            match name.to_ascii_lowercase().as_str() {
                "authorization" => {
                    // The auth scheme is case-insensitive (RFC 9110 §11.1), as in Swift's
                    // bearerToken. `get(..7)` is None when the value is under 7 bytes or byte 7 is not a char boundary.
                    if value.get(..7).is_some_and(|scheme| scheme.eq_ignore_ascii_case("bearer ")) {
                        bearer_token = Some(trim_ows(&value[7..]).to_string());
                    }
                }
                "accept" => accept = Some(value.to_string()),
                "origin" => origin = Some(value.to_string()),
                // Host header: checked by request_gate on every request.
                "host" => host = Some(value.to_string()),
                "content-length" => {
                    let length = parse_content_length(value)?;
                    if content_length.is_some_and(|earlier| earlier != length) {
                        return None;
                    }
                    content_length = Some(length);
                }
                _ => {}
            }
        }
    }

    // Read at most min(declared, cap) body bytes. Bytes already buffered after the
    // header block count first. A peer that closes, times out or errors before the
    // body is complete ends the read like EOF: the body stays short, and
    // `is_body_truncated` reports it. The read never goes past the cap, so an
    // over-cap declaration is refused without buffering the excess.
    let content_length = content_length.unwrap_or(0);
    let want = content_length.min(MAX_BODY_BYTES);
    let mut body: Vec<u8> = buf[header_end + 4..].to_vec();
    body.truncate(want);
    while body.len() < want {
        let room = (want - body.len()).min(chunk.len());
        match stream.read(&mut chunk[..room]) {
            Ok(0) | Err(_) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
        }
    }

    Some(HttpRequest {
        method,
        path,
        query,
        bearer_token,
        accept,
        origin,
        host,
        content_length,
        body,
    })
}

/// Find the first index of `needle` in `haystack`, or `None`.
fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
