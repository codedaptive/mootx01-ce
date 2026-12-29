//! Shared harness for the request-gate vectors and the integration files that import it through `crate::http_gate_tests`: started hosts, raw requests and exchanges, and the reply checks.
// Over 150 lines: the one shared setup file of this test folder (small-files rule 4: one setup file per folder).

use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::ops::{Deref, DerefMut};
use std::time::Duration;

use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

use crate::common;

const NOW: f64 = 1_700_000_000.0;
/// A control token long enough to be honoured (>= 16 chars).
pub(crate) const TOKEN: &str = "test-token-0123456789";

/// How long one socket read may block before the test gives up on the server. The
/// server's own read timeout is 30 s; a vector that stalls should fail well before it.
const READ_TIMEOUT: Duration = Duration::from_secs(10);

/// The request-body cap: 64 KiB, exactly 65536 bytes. Written as a literal so a
/// wrong cap value fails at the byte boundary the contract names.
pub(super) const BODY_CAP: usize = 65_536;

pub(crate) const STATUS_200: &str = "HTTP/1.1 200 OK";
pub(super) const STATUS_403: &str = "HTTP/1.1 403 Forbidden";
pub(crate) const BODY_403: &str = r#"{"error":"forbidden_origin"}"#;
pub(super) const STATUS_413: &str = "HTTP/1.1 413 Payload Too Large";
pub(super) const BODY_413: &str = r#"{"error":"payload_too_large"}"#;
pub(super) const STATUS_421: &str = "HTTP/1.1 421 Misdirected Request";
pub(crate) const BODY_421: &str = r#"{"error":"misdirected_request"}"#;

/// The header name that must never appear on any response (contract rule 3).
pub(super) const CORS_HEADER: &str = "access-control-allow-origin";

fn scratch_dir() -> String {
    std::env::temp_dir()
        .join(format!("moot-mgr-rs-gate-{}", uuid::Uuid::new_v4()))
        .to_string_lossy()
        .into_owned()
}

/// A started resident host, stopped on drop. The drop matters: an assertion that
/// panics before a trailing `stop()` would otherwise leave its listener running.
pub(crate) struct Running(ResidentHost);

impl Deref for Running {
    type Target = ResidentHost;
    fn deref(&self) -> &ResidentHost {
        &self.0
    }
}

impl DerefMut for Running {
    fn deref_mut(&mut self) -> &mut ResidentHost {
        &mut self.0
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.stop();
    }
}

/// Build a resident host bound to an OS-assigned port (http_port = 0), with its store and
/// estates under a fresh scratch dir and its UDS control socket at
/// `common::control_socket_path`, and start it.
pub(crate) fn started_host() -> Running {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 7 * 24 * 60 * 60, 3600),
        0, // OS-assigned port
        TOKEN,
        common::control_socket_path("hg"),
        format!("{dir}/estates"),
    );
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    host.start().expect("host must start");
    Running(host)
}

/// One raw HTTP/1.1 request. Headers are written exactly as given, in order; the caller
/// owns Host, Origin and Content-Length so each vector controls them. `Connection: close`
/// is appended so the server ends its response with EOF.
pub(crate) fn request(method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let mut head = format!("{method} {path} HTTP/1.1\r\n");
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("Connection: close\r\n\r\n");
    let mut raw = head.into_bytes();
    raw.extend_from_slice(body);
    raw
}

/// The Authorization header value for the valid control token.
pub(crate) fn bearer() -> String {
    format!("Bearer {TOKEN}")
}

/// A loopback Host header value naming the bound port, as a browser on this host sends it.
pub(crate) fn loopback_host(port: u16) -> String {
    format!("127.0.0.1:{port}")
}

/// A loopback Origin value naming the bound port, as the dashboard page sends it.
pub(super) fn loopback_origin(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

/// One response read off the raw socket. Header names are stored lower-cased.
pub(crate) struct Reply {
    pub(crate) status_line: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Reply {
    /// The value of the first header named `name` (case-insensitive), if any.
    pub(super) fn header(&self, name: &str) -> Option<&str> {
        let wanted = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(n, _)| *n == wanted)
            .map(|(_, v)| v.as_str())
    }

    pub(crate) fn body_text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Write `raw` to the listener, half-close, and read the response to EOF.
///
/// The half-close is what lets a short body (T9, T11, T12) read as truncated: the server
/// sees EOF inside the declared body instead of waiting out its 30 s read timeout.
///
/// A write error is ignored on purpose. T10 is refused on its declared length, so the server
/// answers before the body is fully written. It then drains the rest, but a drain bound can
/// still close the socket first, and the write fails. The verdict comes from the response
/// bytes the read collects, not from the write.
///
/// A read error before any response byte fails the test: it means the server dropped
/// the connection without answering. A read error after response bytes arrived keeps
/// those bytes, and `parse` then checks the response is complete.
pub(crate) fn exchange(port: u16, raw: &[u8]) -> Reply {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect to the loopback listener");
    stream.set_read_timeout(Some(READ_TIMEOUT)).expect("set read timeout");
    let _ = stream.write_all(raw);
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Write);

    let mut bytes = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => bytes.extend_from_slice(&chunk[..n]),
            Err(e) => {
                assert!(
                    !bytes.is_empty(),
                    "connection failed before any response byte: {e} (kind {:?})",
                    e.kind()
                );
                break;
            }
        }
    }
    parse(&bytes)
}

/// Split a raw response into status line, headers and body, and check the body is as
/// long as its Content-Length says. A short body means the response is cut off.
fn parse(bytes: &[u8]) -> Reply {
    let split = find_subsequence(bytes, b"\r\n\r\n").unwrap_or_else(|| {
        panic!(
            "response has no header block end; got {} bytes: {:?}",
            bytes.len(),
            String::from_utf8_lossy(bytes)
        )
    });
    let head = String::from_utf8_lossy(&bytes[..split]).into_owned();
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or("").to_string();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();
    let body = bytes[split + 4..].to_vec();
    if let Some((_, declared)) = headers.iter().find(|(n, _)| n == "content-length") {
        let declared: usize = declared.parse().expect("numeric Content-Length in response");
        assert_eq!(body.len(), declared, "response body is incomplete");
    }
    Reply { status_line, headers, body }
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

/// Assert no response carries Access-Control-Allow-Origin. The gate never adds CORS
/// headers (contract rule 3), so the header must be absent on every refusal and on
/// every success.
pub(crate) fn assert_no_cors(what: &str, reply: &Reply) {
    assert!(
        reply.header(CORS_HEADER).is_none(),
        "{what}: response must not carry {CORS_HEADER}, got {:?}",
        reply.header(CORS_HEADER)
    );
}

/// Assert an exact status line (code AND reason phrase), an exact body, and no CORS header.
pub(super) fn assert_refused(what: &str, reply: &Reply, status_line: &str, body: &str) {
    assert_eq!(reply.status_line, status_line, "{what}: status line");
    assert_eq!(reply.body_text(), body, "{what}: body");
    assert_no_cors(what, reply);
}

/// How the server's side of a raw exchange ended, as the client observed it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The server closed the connection cleanly (EOF).
    Eof,
    /// The server reset the connection after the request was written.
    Reset,
    /// Neither a byte nor a close arrived before READ_TIMEOUT: a hang, not a drop.
    Timeout,
    /// Any other read error, kept for the failure message.
    Other(String),
}

/// The bytes one raw exchange returned, and how the connection ended.
pub(crate) struct RawExchange {
    pub(crate) bytes: Vec<u8>,
    pub(crate) ending: Ending,
}

/// Write `raw` in full, half-close, and collect every byte the server sends until it ends
/// the connection. The write must succeed: a request the client could not send proves nothing
/// about the server. A read that waits out READ_TIMEOUT is `Ending::Timeout`, never a close,
/// so a server that hangs cannot pass a vector that expects the connection to end.
pub(crate) fn raw_exchange(port: u16, raw: &[u8]) -> RawExchange {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect to the loopback listener");
    stream.set_read_timeout(Some(READ_TIMEOUT)).expect("set read timeout");
    stream.write_all(raw).expect("the raw request must be written in full");
    stream.flush().expect("flush the raw request");
    // The half-close lets the server's drain finish at once. A failure here means the server
    // already closed, which the read below reports, so the result is not checked.
    let _ = stream.shutdown(Shutdown::Write);

    let mut bytes = Vec::new();
    let mut chunk = [0u8; 4096];
    let ending = loop {
        match stream.read(&mut chunk) {
            Ok(0) => break Ending::Eof,
            Ok(n) => bytes.extend_from_slice(&chunk[..n]),
            Err(e) => {
                break match e.kind() {
                    ErrorKind::ConnectionReset
                    | ErrorKind::ConnectionAborted
                    | ErrorKind::BrokenPipe => Ending::Reset,
                    ErrorKind::WouldBlock | ErrorKind::TimedOut => Ending::Timeout,
                    _ => Ending::Other(e.to_string()),
                }
            }
        }
    };
    RawExchange { bytes, ending }
}

/// Assert each head gets zero response bytes and EOF or reset, and the next valid request is served.
pub(crate) fn assert_heads_get_no_response(port: u16, rows: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for &(id, raw) in rows {
        let observed = raw_exchange(port, raw.as_bytes());
        if !observed.bytes.is_empty() || !matches!(observed.ending, Ending::Eof | Ending::Reset) {
            failures.push(format!(
                "{id}: expected no response and EOF/reset; got {:?}, {:?}",
                String::from_utf8_lossy(&observed.bytes), observed.ending
            ));
        }
        let host_header = loopback_host(port);
        let next = request("GET", "/api/server", &[("Host", &host_header)], b"");
        let reply = exchange(port, &next);
        if reply.status_line != "HTTP/1.1 200 OK" {
            failures.push(format!("{id}: next valid request got {}", reply.status_line));
        }
    }
    assert!(failures.is_empty(), "request-head rows:\n{}", failures.join("\n"));
}
