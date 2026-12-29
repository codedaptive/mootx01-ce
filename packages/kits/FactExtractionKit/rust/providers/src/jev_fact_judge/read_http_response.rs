use super::io_failure::io_failure;
use super::{JevHttpResponse, JevJudgeFailure, JEV_MAXIMUM_HEADER_BYTES, JEV_MAXIMUM_RESPONSE_BYTES};
use std::io::Read;

/// One HTTP/1.x response read from `reader`: the status line, the headers
/// (at most `JEV_MAXIMUM_HEADER_BYTES`) and the body (at most
/// `JEV_MAXIMUM_RESPONSE_BYTES`, `Oversized` past it, read no further).
/// Reading stops as soon as the headers and `Content-Length` bytes of body
/// have arrived, so a server that keeps the connection open, or closes it
/// without a TLS close notice (a read error on some platforms), still gives
/// its whole answer; without a `Content-Length` the body runs to the close. A
/// response that is not `HTTP/1.x <3 digits>`, that names any
/// `Transfer-Encoding` (a chunked body), whose `Content-Length` values
/// disagree, or whose body is longer or (at the close) shorter than its
/// `Content-Length` is `Malformed`. Separated from the socket so canned bytes
/// test it.
pub fn read_http_response(reader: &mut impl Read) -> Result<JevHttpResponse, JevJudgeFailure> {
    let limit = JEV_MAXIMUM_HEADER_BYTES + JEV_MAXIMUM_RESPONSE_BYTES;
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 8192];
    let mut head: Option<(usize, u16, Option<usize>)> = None;
    loop {
        if head.is_none() {
            if let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
                let (status, length) = parse_head(&bytes[..end])?;
                head = Some((end, status, length));
            } else if bytes.len() > JEV_MAXIMUM_HEADER_BYTES {
                return Err(JevJudgeFailure::Malformed);
            }
        }
        if let Some((end, _, Some(length))) = head {
            if length > JEV_MAXIMUM_RESPONSE_BYTES { return Err(JevJudgeFailure::Oversized); }
            if bytes.len() - (end + 4) >= length { break; }
        }
        let read = reader.read(&mut chunk).map_err(io_failure)?;
        if read == 0 { break; }
        bytes.extend_from_slice(&chunk[..read]);
        if bytes.len() > limit { return Err(JevJudgeFailure::Oversized); }
    }
    let (end, status, length) = head.ok_or(JevJudgeFailure::Malformed)?;
    let body = bytes[end + 4..].to_vec();
    if body.len() > JEV_MAXIMUM_RESPONSE_BYTES { return Err(JevJudgeFailure::Oversized); }
    if length.is_some_and(|length| length != body.len()) { return Err(JevJudgeFailure::Malformed); }
    Ok(JevHttpResponse { status, body })
}

/// The status and `Content-Length` of a response head (the bytes before the
/// blank line); `Malformed` as `read_http_response` states.
fn parse_head(head: &[u8]) -> Result<(u16, Option<usize>), JevJudgeFailure> {
    if head.len() > JEV_MAXIMUM_HEADER_BYTES { return Err(JevJudgeFailure::Malformed); }
    let head = std::str::from_utf8(head).map_err(|_| JevJudgeFailure::Malformed)?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or(JevJudgeFailure::Malformed)?;
    let mut parts = status_line.splitn(3, ' ');
    let version = parts.next().unwrap_or("");
    let code = parts.next().unwrap_or("");
    if !(version == "HTTP/1.0" || version == "HTTP/1.1") || code.len() != 3 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(JevJudgeFailure::Malformed);
    }
    let status: u16 = code.parse().map_err(|_| JevJudgeFailure::Malformed)?;
    let mut content_length: Option<usize> = None;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(JevJudgeFailure::Malformed)?;
        let name = name.trim().to_ascii_lowercase();
        if name == "transfer-encoding" { return Err(JevJudgeFailure::Malformed); }
        if name == "content-length" {
            let length = value.trim().parse::<usize>().map_err(|_| JevJudgeFailure::Malformed)?;
            if content_length.is_some_and(|seen| seen != length) { return Err(JevJudgeFailure::Malformed); }
            content_length = Some(length);
        }
    }
    Ok((status, content_length))
}
