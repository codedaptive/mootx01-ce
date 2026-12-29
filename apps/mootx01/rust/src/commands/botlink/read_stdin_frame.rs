use super::{Outcome, MAX_STDIN_FRAME_BYTES};

/// Read one `rpc` frame from stdin under a hard byte cap.
///
/// `read_to_string` grows without limit, so a large or never-terminating
/// producer on the other end of the pipe exhausts local memory. Reading
/// through `Read::take` bounds the allocation; one extra byte is then
/// probed to distinguish "exactly at the cap" from "over the cap", so an
/// oversized frame is refused with a usage error (exit 64) instead of
/// being silently truncated into a malformed frame.
pub(super) fn read_stdin_frame() -> Result<String, Outcome> {
    use std::io::Read;
    let stdin = std::io::stdin();
    let mut handle = stdin.lock();
    let mut buf = Vec::with_capacity(8192);
    handle
        .by_ref()
        .take(MAX_STDIN_FRAME_BYTES as u64)
        .read_to_end(&mut buf)
        .map_err(|e| Outcome::failure(&format!("cannot read rpc frame from stdin: {e}")))?;

    if buf.len() == MAX_STDIN_FRAME_BYTES {
        // Cap reached exactly: peek one more byte. Anything there means the
        // producer had more to send, so the frame is over the limit.
        let mut probe = [0u8; 1];
        match handle.read(&mut probe) {
            Ok(0) => {}
            Ok(_) => {
                return Err(Outcome::usage_error(&format!(
                    "rpc frame from stdin exceeds the {MAX_STDIN_FRAME_BYTES} byte limit"
                )));
            }
            Err(e) => {
                return Err(Outcome::failure(&format!(
                    "cannot read rpc frame from stdin: {e}"
                )));
            }
        }
    }

    let text = String::from_utf8(buf)
        .map_err(|_| Outcome::usage_error("rpc frame from stdin is not valid UTF-8"))?;
    Ok(text.trim().to_string())
}
