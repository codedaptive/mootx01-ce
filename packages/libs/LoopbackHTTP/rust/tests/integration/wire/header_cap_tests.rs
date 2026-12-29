use loopback_http::{HTTPRequest, POSIXSocket};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

#[test]
fn over_cap_without_terminator_rejected_without_reading_further() {
    let (a, b) = UnixStream::pair().expect("socketpair");
    let prefix = "GET /no-terminator HTTP/1.1\r\nX-Pad: ";
    let partial = format!("{prefix}{}", "p".repeat(65 - prefix.len()));
    assert_eq!(partial.len(), 65);
    assert!(POSIXSocket::send_all(a.as_raw_fd(), partial.as_bytes()));
    b.set_read_timeout(Some(Duration::from_secs(3))).expect("read timeout");

    let start = Instant::now();
    let req = HTTPRequest::read(b.as_raw_fd(), 64, HTTPRequest::DEFAULT_MAX_BODY_BYTES);
    let elapsed = start.elapsed();

    assert_eq!(req, None);
    assert!(elapsed < Duration::from_secs(1), "the rejection must not wait for more bytes (took {elapsed:?})");
}
