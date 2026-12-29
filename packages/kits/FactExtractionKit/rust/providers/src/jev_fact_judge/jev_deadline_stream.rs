use super::step_timeout::step_timeout;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// A TCP stream whose every read and write is bounded by the time left before
/// a deadline (at most `JEV_TIMEOUT` a step): a peer that trickles bytes, in
/// the TLS handshake or the answer, is cut off at the deadline as `TimedOut`.
/// The transport hands this stream to `native-tls`, so the deadline covers
/// every phase that blocks after the connect.
#[derive(Debug)]
pub struct JevDeadlineStream {
    stream: TcpStream,
    deadline: std::time::Instant,
}

impl JevDeadlineStream {
    /// `stream`, bounded by `deadline`.
    pub fn new(stream: TcpStream, deadline: std::time::Instant) -> Self { Self { stream, deadline } }

    /// The time left, as an I/O timeout; `TimedOut` once the deadline passed.
    fn left(&self) -> std::io::Result<Duration> {
        step_timeout(self.deadline).map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))
    }
}

impl Read for JevDeadlineStream {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let left = self.left()?;
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(buffer)
    }
}

impl Write for JevDeadlineStream {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        let left = self.left()?;
        self.stream.set_write_timeout(Some(left))?;
        self.stream.write(buffer)
    }
    fn flush(&mut self) -> std::io::Result<()> { self.stream.flush() }
}
