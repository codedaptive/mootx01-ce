//! `serve`: read one request line within its deadline, dispatch it, write the reply.

use std::io::Write;
use std::time::{Duration, Instant};

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::Stream;

#[cfg(unix)]
use super::read_line::read_line;
#[cfg(windows)]
use super::read_line_with_deadline::read_line_with_deadline;
use crate::http_read_api::HttpReadApi;

/// Total read budget for the request line, measured from the start of `serve`.
/// The budget covers the request read only; the reply write has no deadline. On
/// Unix it limits how long a stalled client holds the accept thread. On Windows
/// the accept thread stops waiting at expiry; the expired read's worker outlives
/// it (see the `control_channel.rs` header).
const CONTROL_READ_DEADLINE: Duration = Duration::from_secs(2);

/// Read one request line, dispatch the verb through the shared `apply_control`,
/// write the JSON result + newline.
pub(super) fn serve(api: &HttpReadApi, stream: Stream) {
    // Called inline immediately after accept. This monotonic deadline bounds
    // the request read, not dispatch or response writes. It is transport timing,
    // not engine computation, so the pass-`now` rule does not apply.
    let deadline = Instant::now() + CONTROL_READ_DEADLINE;
    // An accepted Unix socket can inherit the listener's nonblocking flag.
    // Waiting for the client's request requires a blocking stream on both platforms.
    if stream.set_nonblocking(false).is_err() {
        return;
    }
    #[cfg(unix)]
    let mut stream = stream;
    #[cfg(unix)]
    let line = match read_line(&mut stream, deadline) {
        Some(l) => l,
        None => return,
    };
    #[cfg(windows)]
    let (line, mut stream) = match read_line_with_deadline(stream, deadline) {
        Some(request) => request,
        None => return,
    };
    // Split on the first tab: path before, optional JSON body after.
    let (path, body): (String, Vec<u8>) = match line.find('\t') {
        Some(tab) => {
            let p = line[..tab].trim().to_string();
            let b = line[tab + 1..].as_bytes().to_vec();
            (p, b)
        }
        None => (line.trim().to_string(), Vec::new()),
    };

    let response = api.apply_control(&path, &body);
    let mut out = response.json;
    out.push(b'\n');
    let _ = stream.write_all(&out);
    let _ = stream.flush();
}
