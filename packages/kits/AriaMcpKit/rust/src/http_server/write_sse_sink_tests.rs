// codechi:test rit
use std::io::{self, Write};

use serving_lib::SseSink;

use super::write_sse_sink::WriteSseSink;

struct ClosedPeer;

impl Write for ClosedPeer {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
}

#[test]
fn write_sse_sink_writes_the_head_and_heartbeat_and_reports_a_failed_write() {
    let mut open = WriteSseSink(Vec::new());
    assert!(open.write_head());
    assert!(open.send_comment("heartbeat"));
    assert!(open.send_comment("heartbeat"));
    assert_eq!(
        String::from_utf8_lossy(&open.0),
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n: heartbeat\n\n: heartbeat\n\n"
    );

    let mut closed = WriteSseSink(ClosedPeer);
    assert!(!closed.write_head());
    assert!(!closed.send_comment("heartbeat"));
}
