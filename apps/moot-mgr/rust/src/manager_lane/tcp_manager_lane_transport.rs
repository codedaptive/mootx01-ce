//! The production manager-lane transport: the lane client's only network code.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use super::manager_lane_http_request::ManagerLaneHttpRequest;
use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_transport::ManagerLaneTransport;
use super::manager_lane_transport_error::ManagerLaneTransportError;
use super::read_lane_reply::read_lane_reply;

/// One request's whole budget, connect, write and read together: the Swift transport's 3 s
/// request and resource timeouts.
const BUDGET: Duration = Duration::from_secs(3);

/// A POST over a fresh TCP connection to 127.0.0.1:<port>, within `BUDGET`. It adds no
/// `Origin` header and follows no redirect: a 3xx comes back as the response. The reply is
/// read by `read_lane_reply`, so its body is capped; any I/O error or timeout is `Io`.
pub struct TcpManagerLaneTransport;

impl ManagerLaneTransport for TcpManagerLaneTransport {
    fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
        let deadline = Instant::now() + BUDGET;
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, request.port));
        let stream = TcpStream::connect_timeout(&address, BUDGET).map_err(|_| ManagerLaneTransportError::Io)?;
        let mut stream = DeadlineStream { stream, deadline };
        stream.write_all(&request_bytes(request)).map_err(|_| ManagerLaneTransportError::Io)?;
        read_lane_reply(stream)
    }
}

/// "POST <path> HTTP/1.1", Host, Content-Length, the request's own headers, then the body.
fn request_bytes(request: &ManagerLaneHttpRequest) -> Vec<u8> {
    let mut head = format!(
        "POST {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Length: {}\r\n",
        request.path,
        request.port,
        request.body.len()
    );
    for (name, value) in &request.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    let mut bytes = head.into_bytes();
    bytes.extend_from_slice(&request.body);
    bytes
}

/// The stream with each read and write timeout re-armed on the time left before
/// `deadline`, so the whole exchange ends within the budget however the peer paces it.
struct DeadlineStream {
    stream: TcpStream,
    deadline: Instant,
}

impl DeadlineStream {
    /// The time left; none left is a timeout (a zero timeout would mean "wait forever").
    fn time_left(&self) -> io::Result<Duration> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }
}

impl Read for DeadlineStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.stream.set_read_timeout(Some(self.time_left()?))?;
        self.stream.read(buffer)
    }
}

impl Write for DeadlineStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.stream.set_write_timeout(Some(self.time_left()?))?;
        self.stream.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
