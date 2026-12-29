//! Reads one HTTP/1.x reply from the manager lane, with the head and the body bounded:
//! the transport's only parser, so a fake reader can drive it in unit tests.

use std::io::{BufRead, BufReader, Read};

use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_reply_cap::ManagerLaneReplyCap;
use super::manager_lane_transport_error::ManagerLaneTransportError;
use super::read_capped_line::read_capped_line;
use super::read_chunked_body::read_chunked_body;

/// The status line and headers together: 16 KiB is far above the lane's few headers.
const HEAD_LIMIT: u64 = 16_384;

/// The status line and headers, then the body: chunked when the last transfer coding is
/// `chunked`, else `Content-Length` bytes, else everything to EOF. A body over
/// `ManagerLaneReplyCap::LIMIT` is `TooLarge`, and an announced length over it is refused
/// before any body byte is read. A head over 16 KiB, a malformed head or any read error is
/// `Io`.
pub(crate) fn read_lane_reply<R: Read>(reader: R) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
    let mut reader = BufReader::new(reader);
    let mut budget = HEAD_LIMIT;
    let status = status_code(&read_capped_line(&mut reader, &mut budget)?)?;
    let mut headers = Vec::new();
    loop {
        let line = read_capped_line(&mut reader, &mut budget)?;
        if line.is_empty() {
            break;
        }
        headers.push(header(&line)?);
    }
    let mut response = ManagerLaneHttpResponse { status, headers, body: Vec::new() };
    let chunked = response
        .header("Transfer-Encoding")
        .is_some_and(|codings| codings.rsplit(',').next().is_some_and(|last| last.trim().eq_ignore_ascii_case("chunked")));
    response.body = match (chunked, response.header("Content-Length")) {
        (true, _) => read_chunked_body(&mut reader)?,
        (false, Some(length)) => read_sized_body(&mut reader, length)?,
        (false, None) => read_body_to_end(&mut reader)?,
    };
    Ok(response)
}

/// "HTTP/1.x NNN[ reason]" gives NNN.
fn status_code(line: &[u8]) -> Result<u16, ManagerLaneTransportError> {
    let text = std::str::from_utf8(line).map_err(|_| ManagerLaneTransportError::Io)?;
    let mut parts = text.splitn(3, ' ');
    let version = parts.next().unwrap_or_default();
    let code = parts.next().unwrap_or_default();
    let version_ok = version.len() == 8 && version.starts_with("HTTP/1.") && version.ends_with(|c: char| c.is_ascii_digit());
    if !version_ok || code.len() != 3 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ManagerLaneTransportError::Io);
    }
    code.parse().map_err(|_| ManagerLaneTransportError::Io)
}

/// "Name: value", the value without surrounding spaces or tabs. A name that is empty or
/// holds whitespace (an obsolete folded line included) is `Io`.
fn header(line: &[u8]) -> Result<(String, String), ManagerLaneTransportError> {
    let text = std::str::from_utf8(line).map_err(|_| ManagerLaneTransportError::Io)?;
    match text.split_once(':') {
        Some((name, value)) if !name.is_empty() && !name.contains(char::is_whitespace) => {
            Ok((name.to_owned(), value.trim_matches([' ', '\t']).to_owned()))
        }
        _ => Err(ManagerLaneTransportError::Io),
    }
}

/// Exactly `length` bytes; an announced length over the cap is `TooLarge` before any read.
fn read_sized_body<R: BufRead>(reader: &mut R, length: &str) -> Result<Vec<u8>, ManagerLaneTransportError> {
    if length.is_empty() || !length.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ManagerLaneTransportError::Io);
    }
    match length.parse::<usize>() {
        Ok(length) if length <= ManagerLaneReplyCap::LIMIT => {
            let mut body = vec![0; length];
            reader.read_exact(&mut body).map_err(|_| ManagerLaneTransportError::Io)?;
            Ok(body)
        }
        _ => Err(ManagerLaneTransportError::TooLarge),
    }
}

/// Everything to EOF; byte `LIMIT + 1` is `TooLarge`.
fn read_body_to_end<R: BufRead>(reader: &mut R) -> Result<Vec<u8>, ManagerLaneTransportError> {
    let mut body = Vec::new();
    reader.take(ManagerLaneReplyCap::LIMIT as u64 + 1).read_to_end(&mut body).map_err(|_| ManagerLaneTransportError::Io)?;
    if body.len() > ManagerLaneReplyCap::LIMIT {
        return Err(ManagerLaneTransportError::TooLarge);
    }
    Ok(body)
}
