use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

use loopback_http::HTTPRequest;

use super::read_before::read_before;

pub(super) fn drain_unread_body(stream: &mut TcpStream, request: &HTTPRequest) {
    let Ok(declared) = usize::try_from(request.content_length) else {
        return;
    };
    if declared <= request.body.len() {
        return;
    }
    let _ = stream.shutdown(Shutdown::Write);
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut scratch = [0u8; 16 * 1024];
    while let Some(1..) = read_before(stream, deadline, &mut scratch) {}
}
