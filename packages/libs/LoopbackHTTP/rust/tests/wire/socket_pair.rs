use loopback_http::{HTTPReadOutcome, HTTPRequest, POSIXSocket};
use std::net::Shutdown;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::Duration;

pub(crate) const INVALID_UTF8_HEAD: &[u8] = b"GET / HTTP/1.1\r\nX: \xFF\r\n\r\n";

pub(crate) fn socket_pair() -> (UnixStream, UnixStream) {
    UnixStream::pair().expect("socketpair")
}

pub(crate) fn read_all_utf8(stream: &UnixStream) -> String {
    let mut out = Vec::new();
    while let Some(chunk) = POSIXSocket::recv(stream.as_raw_fd(), 4096) {
        if chunk.is_empty() {
            break;
        }
        out.extend_from_slice(&chunk);
    }
    String::from_utf8(out).unwrap_or_default()
}

pub(crate) fn send_and_shut(a: &UnixStream, raw: &[u8]) {
    if !raw.is_empty() {
        assert!(POSIXSocket::send_all(a.as_raw_fd(), raw));
    }
    a.shutdown(Shutdown::Write).expect("shutdown");
}

pub(crate) fn read_outcome(raw: &[u8], max_header_bytes: usize) -> HTTPReadOutcome {
    let (a, b) = socket_pair();
    send_and_shut(&a, raw);
    HTTPRequest::read_outcome(b.as_raw_fd(), max_header_bytes, HTTPRequest::DEFAULT_MAX_BODY_BYTES)
}

pub(crate) fn outcome_label(outcome: &HTTPReadOutcome) -> String {
    match outcome {
        HTTPReadOutcome::Request(_) => "request".into(),
        HTTPReadOutcome::Refused { status } => format!("refused({status})"),
        HTTPReadOutcome::Closed => "closed".into(),
    }
}

pub(crate) fn read_request(raw: &[u8]) -> Option<HTTPRequest> {
    let (a, b) = socket_pair();
    let timeout = Some(Duration::from_secs(2));
    a.set_write_timeout(timeout).expect("write timeout");
    b.set_read_timeout(timeout).expect("read timeout");
    let raw = raw.to_vec();
    let writer = thread::spawn(move || {
        send_and_shut(&a, &raw);
        a
    });
    let request = HTTPRequest::read(b.as_raw_fd(), HTTPRequest::DEFAULT_MAX_HEADER_BYTES, HTTPRequest::DEFAULT_MAX_BODY_BYTES);
    drop(writer.join().expect("writer"));
    request
}
