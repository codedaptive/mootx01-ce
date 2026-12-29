// codechi:test zit
use super::socket_pair::{read_all_utf8, socket_pair};
use loopback_http::SSEStream;
use std::net::Shutdown;
use std::os::fd::AsRawFd;

#[test]
fn send_frames_lines() {
    let rows = [
        ("a", "data: a\n\n"),
        ("a\nb", "data: a\ndata: b\n\n"),
        ("a\r\nb", "data: a\ndata: b\n\n"),
        ("a\rb", "data: a\ndata: b\n\n"),
        ("a\n", "data: a\ndata: \n\n"),
        ("", "data: \n\n"),
        ("a\u{2028}b", "data: a\u{2028}b\n\n"),
    ];
    for (payload, expected) in rows {
        let (a, b) = socket_pair();
        assert!(SSEStream::new(a.as_raw_fd()).send(payload), "{payload:?}");
        a.shutdown(Shutdown::Write).expect("shutdown");
        assert_eq!(read_all_utf8(&b), expected, "{payload:?}");
    }
}
