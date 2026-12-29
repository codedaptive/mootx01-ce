// codechi:test zit
use super::socket_pair::{read_all_utf8, socket_pair};
use loopback_http::SSEStream;
use std::os::fd::AsRawFd;

#[test]
fn sse_framing() {
    let (a, b) = socket_pair();
    let sse = SSEStream::new(a.as_raw_fd());
    assert!(sse.write_head());
    assert!(sse.send(r#"{"e":1}"#));
    drop(a);

    let wire = read_all_utf8(&b);
    assert!(wire.contains("Content-Type: text/event-stream\r\n"), "{wire}");
    assert!(wire.contains("Cache-Control: no-cache\r\n"), "{wire}");
    assert!(wire.contains("Connection: keep-alive\r\n"), "{wire}");
    assert!(wire.ends_with("data: {\"e\":1}\n\n"), "{wire}");
}
