//! `read_line_with_deadline`: the worker-thread deadline read (Windows, and the tests).

use std::io::Read;
use std::time::Instant;

use super::read_capped_line::read_capped_line;

/// Read one capped line on a worker, returning its reader within the deadline.
/// Expiry drops the result channel, not the blocked read: the worker owns the
/// pipe until the client disconnects or finishes its line, then drops it.
#[cfg(any(windows, test))]
pub(super) fn read_line_with_deadline<R: Read + Send + 'static>(
    mut reader: R,
    deadline: Instant,
) -> Option<(String, R)> {
    if deadline.saturating_duration_since(Instant::now()).is_zero() {
        return None;
    }
    let (finished, result) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("moot-mgr.ControlChannel.read".to_string())
        .spawn(move || {
            if let Some(line) = read_capped_line(&mut reader, |_| Some(())) {
                // Only `serve` dispatches. A result sent after expiry is dropped
                // with the reader because the receiving end is already gone.
                let _ = finished.send((line, reader));
            }
        })
        .ok()?;
    // Thread creation consumes the same budget as the read. A zero remaining
    // wait must drop the request even if a result is already queued.
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return None;
    }
    result.recv_timeout(remaining).ok()
}
