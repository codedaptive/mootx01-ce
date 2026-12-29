use std::io::{self, BufRead, BufReader, Read};
use std::time::Duration;

use super::proxy_get_error::ProxyGetError;

/// Inclusive bound on the response head, counting the status line through the
/// CRLFCRLF terminator. This stack-specific heap guard is separate from the
/// cross-port body-byte contract. Larger or unterminated heads are refused.
const MAX_PROXY_HEADER_BYTES: u64 = 64 * 1024;
/// Read one HTTP response from `reader` and return its body.
///
/// The head is bounded by `MAX_PROXY_HEADER_BYTES` and must carry status 200;
/// the EOF-terminated body must stay strictly below `cap`. Before every read and
/// once after EOF it calls `remaining`, the time left in the request budget, and
/// stops with its error. `get_capped` calls this on its socket with
/// `remaining_timeout` on the request deadline; the unit tests call it on
/// in-memory bytes with a fixed budget, so they never read the clock.
pub(super) fn read_capped_response<R: Read>(
    reader: R,
    cap: u64,
    remaining: impl Fn() -> io::Result<Duration>,
) -> Result<Vec<u8>, ProxyGetError> {
    // Bound even a single unterminated header line. Keep the same BufReader for
    // the body so any bytes prefetched past the terminator are preserved.
    let mut reader = BufReader::new(reader);
    let mut head = Vec::new();
    {
        let mut limited_head = reader.by_ref().take(MAX_PROXY_HEADER_BYTES);
        loop {
            remaining()?;
            if limited_head.read_until(b'\n', &mut head)? == 0 {
                return Err(ProxyGetError::MalformedHead);
            }
            if head.ends_with(b"\r\n\r\n") {
                break;
            }
            if limited_head.limit() == 0 {
                return Err(ProxyGetError::HeadTooLarge);
            }
        }
    }

    let head = String::from_utf8_lossy(&head);

    // Only accept 200 OK.
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse().ok())
        .ok_or(ProxyGetError::MalformedHead)?;
    if status != 200 {
        return Err(ProxyGetError::Status(status));
    }

    // Bound only body bytes by the supplied cap. Reaching it is ResponseTooLarge;
    // only EOF strictly below it returns the whole body, including prefetched bytes.
    let mut body = Vec::new();
    let mut limited_body = reader.take(cap);
    let mut chunk = [0; 8192];
    loop {
        remaining()?;
        let count = match limited_body.read(&mut chunk) {
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
        };
        body.extend_from_slice(&chunk[..count]);
        if body.len() as u64 >= cap {
            return Err(ProxyGetError::ResponseTooLarge);
        }
        if count == 0 {
            break;
        }
    }
    remaining()?;
    Ok(body)
}
