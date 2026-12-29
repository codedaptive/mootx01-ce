use crate::{HTTPReadOutcome, HTTPRequest, POSIXSocket};
use std::os::unix::io::RawFd;

const RECV_CHUNK_BYTES: usize = 16 * 1024;
const HEAD_TERMINATOR: &[u8] = b"\r\n\r\n";

impl HTTPRequest {
    pub fn read_outcome(fd: RawFd, max_header_bytes: usize, max_body_bytes: usize) -> HTTPReadOutcome {
        let mut buffer = Vec::new();
        loop {
            if let Some(start) = buffer.windows(HEAD_TERMINATOR.len()).position(|w| w == HEAD_TERMINATOR) {
                let header_end = start + HEAD_TERMINATOR.len();
                if header_end > max_header_bytes {
                    return HTTPReadOutcome::Closed;
                }
                return parse_buffered(&buffer, header_end, fd, max_body_bytes);
            }
            if buffer.len() > max_header_bytes {
                return HTTPReadOutcome::Closed;
            }
            match POSIXSocket::recv(fd, RECV_CHUNK_BYTES) {
                Some(chunk) if !chunk.is_empty() => buffer.extend_from_slice(&chunk),
                _ => return HTTPReadOutcome::Closed,
            }
        }
    }
}

fn parse_buffered(buffer: &[u8], header_end: usize, fd: RawFd, max_body_bytes: usize) -> HTTPReadOutcome {
    let head = match HTTPRequest::parse_head(&buffer[..header_end]) {
        HTTPReadOutcome::Request(head) => head,
        other => return other,
    };
    let mut body = Vec::new();
    if head.content_length > 0 {
        body = buffer[header_end..].to_vec();
        let want = usize::try_from(head.content_length).map_or(max_body_bytes, |declared| declared.min(max_body_bytes));
        while body.len() < want {
            match POSIXSocket::recv(fd, RECV_CHUNK_BYTES) {
                Some(chunk) if !chunk.is_empty() => body.extend_from_slice(&chunk),
                _ => break,
            }
        }
        body.truncate(want);
    }
    HTTPReadOutcome::Request(HTTPRequest { body, ..head })
}
