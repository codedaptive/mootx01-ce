// codechi:test zit
use super::socket_pair::{read_all_utf8, socket_pair};
use loopback_http::SSEStream;
use std::net::Shutdown;
use std::os::fd::AsRawFd;

#[test]
fn comment_frames_lines() {
    let rows = [
        ("ping", ": ping\n\n"),
        ("a\nb", ": a\n: b\n\n"),
        ("a\r\nb", ": a\n: b\n\n"),
        ("", ": \n\n"),
        ("a\rb", ": a\n: b\n\n"),
        ("a\n", ": a\n: \n\n"),
        ("a\u{2028}b", ": a\u{2028}b\n\n"),
    ];
    for (text, expected) in rows {
        let (a, b) = socket_pair();
        assert!(SSEStream::new(a.as_raw_fd()).send_comment(text), "{text:?}");
        a.shutdown(Shutdown::Write).expect("shutdown");
        assert_eq!(read_all_utf8(&b), expected, "{text:?}");
    }
}
