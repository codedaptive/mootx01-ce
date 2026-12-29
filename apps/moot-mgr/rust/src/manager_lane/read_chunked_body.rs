//! Decodes a `Transfer-Encoding: chunked` lane reply body (RFC 9112 §7.1), with the reply
//! cap on the decoded bytes.

use std::io::BufRead;

use super::manager_lane_reply_cap::ManagerLaneReplyCap;
use super::manager_lane_transport_error::ManagerLaneTransportError;
use super::read_capped_line::read_capped_line;

/// Bytes allowed for one chunk-size line, and for the whole trailer section: a size line is
/// a few hex digits and optional extensions, and the lane sends no trailers, so 1 KiB is
/// far above any real one while keeping a hostile peer from streaming an endless line.
const FRAMING_LINE_LIMIT: u64 = 1_024;

/// The decoded body. A chunk that would take the body past `ManagerLaneReplyCap::LIMIT` is
/// `TooLarge` before any of its bytes is read; malformed framing or an early EOF is `Io`.
pub(super) fn read_chunked_body<R: BufRead>(reader: &mut R) -> Result<Vec<u8>, ManagerLaneTransportError> {
    let mut body = Vec::new();
    loop {
        let mut line_budget = FRAMING_LINE_LIMIT;
        let size = chunk_size(&read_capped_line(reader, &mut line_budget)?)?;
        if size == 0 {
            break;
        }
        if size > ManagerLaneReplyCap::LIMIT - body.len() {
            return Err(ManagerLaneTransportError::TooLarge);
        }
        let start = body.len();
        body.resize(start + size, 0);
        reader.read_exact(&mut body[start..]).map_err(|_| ManagerLaneTransportError::Io)?;
        if !read_capped_line(reader, &mut 2)?.is_empty() {
            return Err(ManagerLaneTransportError::Io);
        }
    }
    let mut trailer_budget = FRAMING_LINE_LIMIT;
    while !read_capped_line(reader, &mut trailer_budget)?.is_empty() {}
    Ok(body)
}

/// The hex size before any `;` extension. Anything but hex digits, or a size that does not
/// fit usize, is `Io`.
fn chunk_size(line: &[u8]) -> Result<usize, ManagerLaneTransportError> {
    let digits = line.split(|byte| *byte == b';').next().unwrap_or_default();
    let digits = std::str::from_utf8(digits).map_err(|_| ManagerLaneTransportError::Io)?.trim_matches([' ', '\t']);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ManagerLaneTransportError::Io);
    }
    usize::from_str_radix(digits, 16).map_err(|_| ManagerLaneTransportError::Io)
}
