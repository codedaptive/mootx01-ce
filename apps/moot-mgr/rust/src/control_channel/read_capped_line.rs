//! `read_capped_line`: read through the first newline under the 64 KiB cap.

use std::io::{ErrorKind, Read};

use super::max_request_bytes::MAX_REQUEST_BYTES;

/// Read through the first newline (or EOF), excluding the newline from the line.
/// Drop non-UTF-8, matching Swift; apply the transport-policy hook before each read.
pub(super) fn read_capped_line<R: Read>(
    reader: &mut R,
    mut before_read: impl FnMut(&mut R) -> Option<()>,
) -> Option<String> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    loop {
        if let Some(nl) = buffer.iter().position(|&b| b == b'\n') {
            return String::from_utf8(buffer[..nl].to_vec()).ok();
        }
        if buffer.len() > MAX_REQUEST_BYTES {
            return None;
        }
        before_read(reader)?;
        let n = match reader.read(&mut chunk) {
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            // WouldBlock and TimedOut (an expired receive timeout) and every other
            // error drop the request without dispatching a partial line or writing
            // a reply.
            Err(_) => return None,
        };
        if n == 0 {
            // Connection closed; return a nonempty UTF-8 line, or drop the request.
            return if buffer.is_empty() {
                None
            } else {
                String::from_utf8(buffer).ok()
            };
        }
        buffer.extend_from_slice(&chunk[..n]);
    }
}
