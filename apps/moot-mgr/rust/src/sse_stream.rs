// sse_stream.rs — SseStream: the Server-Sent-Events wire framing, written into any `std::io::Write`.
//
// This type owns the `text/event-stream` response head and the `data:` event framing; the
// caller owns the stream's source, its cadence and the connection's lifetime. Twin of
// LoopbackHTTP's SSEStream (packages/libs/LoopbackHTTP/Sources/LoopbackHTTP/SSEStream.swift).

use std::io::Write;

/// The fixed SSE response head, written once by `write_head`.
const SSE_RESPONSE_HEAD: &str =
    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n";

/// A Server-Sent-Events stream over a writer.
pub struct SseStream<W: Write> {
    out: W,
}

impl<W: Write> SseStream<W> {
    pub fn new(out: W) -> Self {
        Self { out }
    }

    /// Write the SSE response head. Call once, before any event. False when the write
    /// failed (the peer is gone); the caller stops.
    pub fn write_head(&mut self) -> bool {
        self.write_block(SSE_RESPONSE_HEAD)
    }

    /// Send one event carrying `payload`: `payload` split into lines on CRLF, LF or CR
    /// (CRLF is one break; empty segments are kept, so a trailing break yields a final
    /// empty line), each written as `data: <line>\n`, then `\n` ending the event. False
    /// when the write failed (the peer hung up); the caller stops the stream.
    pub fn send(&mut self, payload: &str) -> bool {
        let mut block = String::with_capacity(payload.len() + 8);
        for line in split_lines(payload) {
            block.push_str("data: ");
            block.push_str(line);
            block.push('\n');
        }
        block.push('\n');
        self.write_block(&block)
    }

    fn write_block(&mut self, block: &str) -> bool {
        self.out.write_all(block.as_bytes()).and_then(|()| self.out.flush()).is_ok()
    }
}

/// Split `text` on CRLF, LF and CR, CRLF counting as one break. Other Unicode line
/// separators (U+2028 among them) are not breaks, matching the Swift twin. The scan is on
/// bytes: 0x0A and 0x0D never occur inside a multi-byte UTF-8 sequence, so every slice
/// boundary is a char boundary.
fn split_lines(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b != b'\n' && b != b'\r' {
            i += 1;
            continue;
        }
        lines.push(&text[start..i]);
        if b == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            i += 1;
        }
        i += 1;
        start = i;
    }
    lines.push(&text[start..]);
    lines
}
