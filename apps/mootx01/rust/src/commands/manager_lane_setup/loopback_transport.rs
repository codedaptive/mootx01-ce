//! `LoopbackTransport`: the command's production `SetupTransport`, a
//! minimal HTTP/1.1 POST over a std `TcpStream` to 127.0.0.1. It sends no
//! `Origin` header (the port refuses any) and never logs what it sends or
//! receives.
//!
//! The connection itself is not unit-tested (a unit test binds no socket);
//! loopback_transport_tests.rs covers the request and reply forms.

use super::setup_transport::SetupTransport;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// The connect, each write and each read may wait 10 seconds.
const TIMEOUT: Duration = Duration::from_secs(10);
/// The setup-control port's replies are a few dozen bytes; more is not one.
const REPLY_LIMIT: u64 = 64 * 1024;

pub(super) struct LoopbackTransport;

impl SetupTransport for LoopbackTransport {
    fn post(&mut self, port: u16, path: &str, body: &[u8]) -> io::Result<(u16, Vec<u8>)> {
        let stream = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), TIMEOUT)?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        (&stream).write_all(&request(port, path, body))?;
        let mut reply = Vec::new();
        (&stream).take(REPLY_LIMIT).read_to_end(&mut reply)?;
        parse_reply(&reply).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "the reply is not HTTP"))
    }
}

/// The request's bytes: the request line, Host, Content-Type,
/// Content-Length and `Connection: close`, then `body`.
fn request(port: u16, path: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

/// The status and body of a reply: `HTTP/1.1 <status> ...`, headers, a
/// blank line, then the body up to the end of the connection.
fn parse_reply(reply: &[u8]) -> Option<(u16, Vec<u8>)> {
    let end = reply.windows(4).position(|window| window == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&reply[..end]).ok()?;
    let status = head.strip_prefix("HTTP/1.1 ")?.get(..3)?.parse().ok()?;
    Some((status, reply[end + 4..].to_vec()))
}

#[cfg(test)] #[path = "loopback_transport_tests.rs"] mod tests;
