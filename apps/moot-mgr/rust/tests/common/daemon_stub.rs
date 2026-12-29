// daemon_stub.rs — a loopback stand-in for the ARIA daemon's read endpoints.
//
// Tests give the stub's base URL to the host or manager as its daemon base, so the
// daemon proxy reaches the stub without any test setting ARIA_MCP_API_BASE.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// The `/api/lattice` answer a healthy daemon gives: one code, 540, with count 3.
pub const LATTICE_BODY: &str = r#"{"addresses":[{"code":"540","count":3}]}"#;

/// One canned answer from a `DaemonStub`.
#[derive(Clone, Debug)]
pub struct StubResponse {
    status: u16,
    body: Vec<u8>,
    location: Option<String>,
}

impl StubResponse {
    /// A response with the given status and a JSON body.
    pub fn json(status: u16, body: &str) -> Self {
        Self {
            status,
            body: body.as_bytes().to_vec(),
            location: None,
        }
    }

    /// A 302 Found answer that points at `location`, with no body.
    // Only the lib's unit tests call it (src/estate_admin/tests.rs includes this file through
    // `#[path]`); the integration program (tests/integration/main.rs) compiles it unused.
    #[allow(dead_code)]
    pub fn redirect(location: &str) -> Self {
        Self {
            status: 302,
            body: Vec::new(),
            location: Some(location.to_string()),
        }
    }

    /// The answer for a request target with no canned route.
    fn not_found() -> Self {
        Self {
            status: 404,
            body: Vec::new(),
            location: None,
        }
    }

    /// The HTTP/1.0 response bytes. `Connection: close` ends the body at EOF, which is
    /// how the daemon proxy reads it, so the stub closes the connection after writing.
    fn to_bytes(&self) -> Vec<u8> {
        let reason = match self.status {
            200 => "OK",
            302 => "Found",
            404 => "Not Found",
            500 => "Internal Server Error",
            _ => "Status",
        };
        let location = self
            .location
            .as_deref()
            .map(|target| format!("Location: {target}\r\n"))
            .unwrap_or_default();
        let head = format!(
            "HTTP/1.0 {} {reason}\r\nContent-Length: {}\r\n{location}Connection: close\r\n\r\n",
            self.status,
            self.body.len()
        );
        let mut bytes = head.into_bytes();
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

/// A loopback stand-in for the ARIA daemon. It answers each connection by the request
/// target of its request line and records every connection it accepts, in arrival
/// order. A target with no canned route gets 404. The serving thread runs until the
/// process exits and is not joined, so a test that never reaches the stub fails on its
/// assertion instead of blocking in accept().
pub struct DaemonStub {
    port: u16,
    requested: Arc<Mutex<Vec<String>>>,
}

impl DaemonStub {
    /// Start a stub on a fresh loopback port that serves `routes`, matched by exact
    /// request target.
    pub fn spawn(routes: Vec<(&'static str, StubResponse)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind daemon stub");
        let port = listener.local_addr().expect("daemon stub address").port();
        let requested: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let requested_in_thread = Arc::clone(&requested);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let path = request_target(&buf[..n]);
                // Record before answering: the proxy waits for the answer, so the test
                // thread sees this entry once the route has returned.
                requested_in_thread.lock().unwrap().push(path.clone());
                let answer = routes
                    .iter()
                    .find(|(route, _)| *route == path.as_str())
                    .map_or_else(StubResponse::not_found, |(_, response)| response.clone());
                let _ = stream.write_all(&answer.to_bytes());
            }
        });
        Self { port, requested }
    }

    /// The base URL to give a host or manager as its daemon base, `http://127.0.0.1:<port>`.
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Every request target the stub has received, in arrival order. A connection that
    /// sent no request line is recorded as an empty target.
    pub fn requested_paths(&self) -> Vec<String> {
        self.requested.lock().unwrap().clone()
    }

    /// Whether any connection asked for exactly `path`.
    pub fn was_requested(&self, path: &str) -> bool {
        self.requested
            .lock()
            .unwrap()
            .iter()
            .any(|target| target.as_str() == path)
    }
}

/// The request target of the first request line: `GET /api/lattice HTTP/1.0` gives
/// `/api/lattice`. Empty when the bytes hold no request line.
fn request_target(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .unwrap_or("")
        .to_string()
}
