// codechi:test zit
// sse_stream_tests.rs — SseStream's wire framing, written into a byte buffer. Expected bytes
// are the contract's: the head `HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n
// Cache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n`; an event is its payload split on
// CRLF, LF or CR (CRLF one break, empty segments kept), each line `data: <line>\n`, then `\n`.

use std::io::Write;

use moot_mgr::sse_stream::SseStream;

#[test]
fn sse_stream_write_head() {
    let mut buffer = Vec::new();
    assert!(SseStream::new(&mut buffer).write_head());
    assert_eq!(
        String::from_utf8(buffer).unwrap(),
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n"
    );
}

#[test]
fn sse_stream_send() {
    let rows = [
        (r#"{"kind":"capture"}"#, "data: {\"kind\":\"capture\"}\n\n"),
        ("", "data: \n\n"),
        ("a\nb", "data: a\ndata: b\n\n"),
        ("a\r\nb", "data: a\ndata: b\n\n"),
        ("a\rb", "data: a\ndata: b\n\n"),
        ("a\n\nb", "data: a\ndata: \ndata: b\n\n"),
        ("a\r\rb", "data: a\ndata: \ndata: b\n\n"),
        ("a\n", "data: a\ndata: \n\n"),
        ("\r\n", "data: \ndata: \n\n"),
        ("é\u{2028}ü", "data: é\u{2028}ü\n\n"),
    ];
    for (payload, expected) in rows {
        let mut buffer = Vec::new();
        assert!(SseStream::new(&mut buffer).send(payload), "{payload:?}");
        assert_eq!(String::from_utf8(buffer).unwrap(), expected, "{payload:?}");
    }
}

/// A writer whose peer is gone: every write fails.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::ErrorKind::BrokenPipe.into())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn sse_stream_reports_failed_write() {
    let mut stream = SseStream::new(Closed);
    assert!(!stream.write_head());
    assert!(!stream.send("x"));
}
