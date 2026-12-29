//! `read_lane_request`: the manager lane's HTTP/1.1 request reader. It reads
//! the request line, the headers and a Content-Length body, and nothing
//! more. Nothing here logs a request, a token or a body.

use super::content_length::content_length;
use super::lane_http_request::LaneHttpRequest;
use super::trim_optional_whitespace::trim_optional_whitespace;
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read};

/// The largest body read; a longer one comes back truncated and is answered 413.
const MAX_BODY_BYTES: usize = 1024 * 1024;
/// The largest header block, its CRLF CRLF terminator included.
const MAX_HEADER_BYTES: usize = 64 * 1024;
const CHUNK_BYTES: usize = 16 * 1024;
const TERMINATOR: &[u8] = b"\r\n\r\n";

/// Reads one request from `reader`. `None` when the header block is not
/// UTF-8, is over 64 KiB, ends before its terminator (end of input or a read
/// error, a read timeout included), holds a CR or LF outside a CR LF pair,
/// has a header line that starts with SP or HTAB (obs-fold), has a header
/// name that is empty or not all RFC 9110 tchars, has a Content-Length that
/// is not 1*DIGIT within i64, or one repeated with a different value, or its
/// request line has fewer than two space-separated parts. A Content-Length
/// body is read up to the declared length or `MAX_BODY_BYTES`, whichever is
/// smaller; a body that stops early or is capped comes back `truncated`. With
/// no Content-Length, or a Content-Length of 0, the body is empty.
pub(super) fn read_lane_request<R: Read>(reader: &mut R) -> Option<LaneHttpRequest> {
    let mut buffer = Vec::new();
    let header_end = loop {
        if let Some(at) = buffer.windows(TERMINATOR.len()).position(|window| window == TERMINATOR) {
            let end = at + TERMINATOR.len();
            break (end <= MAX_HEADER_BYTES).then_some(end)?;
        }
        if buffer.len() > MAX_HEADER_BYTES || !read_chunk(reader, &mut buffer) {
            return None;
        }
    };
    let head = std::str::from_utf8(&buffer[..header_end]).ok()?;
    let mut lines = head_lines(head)?.into_iter();
    let mut parts = lines.next()?.split(' ').filter(|part| !part.is_empty());
    let method = parts.next()?.to_owned();
    let target = parts.next()?;
    let path = target.split_once('?').map_or(target, |(path, _)| path).to_owned();
    let headers = parse_headers(lines)?;
    let declared = headers
        .get("content-length")
        .map(String::as_str)
        .and_then(content_length)
        .filter(|length| *length > 0);
    let mut body = buffer.split_off(header_end);
    let Some(declared) = declared else {
        return Some(LaneHttpRequest { method, path, headers, body: Vec::new(), truncated: false });
    };
    let want = declared.min(MAX_BODY_BYTES);
    while body.len() < want && read_chunk(reader, &mut body) {}
    body.truncate(want);
    let truncated = declared > body.len();
    Some(LaneHttpRequest { method, path, headers, body, truncated })
}

/// The head's lines without their CR LF; `None` when a CR or LF stands
/// outside a CR LF pair. A peer that ends lines at a bare LF or CR would see
/// a different header set than this reader does (a smuggled header), so such
/// a head is refused.
fn head_lines(head: &str) -> Option<Vec<&str>> {
    head.strip_suffix('\n')?
        .split('\n')
        .map(|piece| piece.strip_suffix('\r').filter(|line| !line.contains('\r')))
        .collect()
}

/// Header lines up to the first empty one; a line with no colon is skipped
/// and the last value of a name wins, except that every Content-Length value
/// must parse to the same length. `None` for a line that starts with SP or
/// HTAB (obs-fold), a name that is empty or holds a non-tchar byte, or a
/// Content-Length that `content_length` refuses or that differs from an
/// earlier one (`005` and `5` agree).
/// Names are not trimmed and fold ASCII A-Z only: a Unicode fold would turn
/// U+212A KELVIN SIGN into `k` and let a non-ASCII name pass for an ASCII
/// one. Values are trimmed of SP and HTAB only, HTTP's optional whitespace
/// (S-647).
fn parse_headers<'a>(lines: impl Iterator<Item = &'a str>) -> Option<BTreeMap<String, String>> {
    let mut headers = BTreeMap::<String, String>::new();
    for line in lines.take_while(|line| !line.is_empty()) {
        if line.starts_with([' ', '\t']) {
            return None;
        }
        let Some((name, value)) = line.split_once(':') else { continue };
        if name.is_empty() || !name.bytes().all(is_tchar) {
            return None;
        }
        let name = name.to_ascii_lowercase();
        let value = trim_optional_whitespace(value);
        if name == "content-length" {
            let length = content_length(value)?;
            if headers.get(&name).is_some_and(|earlier| content_length(earlier) != Some(length)) {
                return None;
            }
        }
        headers.insert(name, value.to_owned());
    }
    Some(headers)
}

/// RFC 9110 section 5.6.2 tchar: ASCII letters, digits and these marks.
fn is_tchar(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}

/// Appends up to one chunk; false at end of input or on a read error.
fn read_chunk<R: Read>(reader: &mut R, buffer: &mut Vec<u8>) -> bool {
    let mut chunk = [0_u8; CHUNK_BYTES];
    loop {
        match reader.read(&mut chunk) {
            Ok(0) => return false,
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                return true;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
}

#[cfg(test)] #[path = "read_lane_request_tests.rs"] mod tests;
