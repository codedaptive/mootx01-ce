use std::io::Write;

use serving_lib::SseSink;

use super::write_sse_sink::WriteSseSink;

impl<W: Write> SseSink for WriteSseSink<W> {
    fn write_head(&mut self) -> bool {
        self.0
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n")
            .is_ok()
    }

    fn send_comment(&mut self, text: &str) -> bool {
        self.0.write_all(format!(": {text}\n\n").as_bytes()).is_ok() && self.0.flush().is_ok()
    }
}
