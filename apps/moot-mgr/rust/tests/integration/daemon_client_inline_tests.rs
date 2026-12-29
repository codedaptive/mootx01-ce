// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// daemon_client_inline_tests.rs — the daemon GET client (`moot_mgr::daemon_client::get`)
// against a live loopback server: 200 and non-200 answers, an unreachable port, a redirect
// that must not be followed, the 64 KiB response-head bound, and a body prefetched with the
// head.
//
// Each test binds a real TCP listener on 127.0.0.1, so they run in this group. The parse
// tests and the body-cap tests, which run the private `read_capped_response` over
// in-memory bytes, stay in src/daemon_client/tests.rs (`daemon_client::tests`). The R-190 total request deadline tests
// measure elapsed time, so they are in tests/validation/daemon_client_inline_tests.rs.

use std::io::{Read, Write};
use std::time::Duration;

use moot_mgr::daemon_client::get;

/// The client's total per-request budget (3 s), a private constant in src/daemon_client/timeout.rs
/// (`TIMEOUT`). The servers below bound their own socket waits with it.
const TIMEOUT: Duration = Duration::from_secs(3);

// ── get — live loopback echo server ───────────────────────────────────────

/// Start a minimal one-shot HTTP/1.0 server that responds to the next GET
/// with the given status line + body. Returns (listener, port).
fn one_shot_server(status: u16, body: &'static [u8]) -> (std::net::TcpListener, u16) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let listener_clone = listener.try_clone().unwrap();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener_clone.accept() {
            // Drain the request.
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let reason = if status == 200 { "OK" } else { "Service Unavailable" };
            let header = format!(
                "HTTP/1.0 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(header.as_bytes());
            let _ = s.write_all(body);
        }
    });
    (listener, port)
}

/// Serve a scripted sequence of complete raw responses, one per accepted
/// connection, and record the request-target of every request in arrival
/// order. `one_shot_server` cannot stand in here: it writes no extra headers
/// (a redirect needs `Location:`) and accepts a single connection, so it
/// cannot show whether the client went on to request the redirect target.
fn scripted_server(
    responses: Vec<&'static [u8]>,
) -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen_in_thread = std::sync::Arc::clone(&seen);
    std::thread::spawn(move || {
        for response in responses {
            let Ok((mut s, _)) = listener.accept() else {
                return;
            };
            // Record before writing the response, so the log already holds
            // this request by the time the client's read returns.
            let mut buf = [0u8; 4096];
            let n = s.read(&mut buf).unwrap_or(0);
            let target = String::from_utf8_lossy(&buf[..n])
                .split(' ')
                .nth(1)
                .unwrap_or("")
                .to_string();
            seen_in_thread.lock().unwrap().push(target);
            let _ = s.write_all(response);
        }
    });
    (port, seen)
}

#[test]
fn get_returns_body_on_200() {
    let body: &'static [u8] = br#"{"addresses":[]}"#;
    let (_listener, port) = one_shot_server(200, body);
    let result = get("127.0.0.1", port, "/api/lattice");
    assert_eq!(result.as_deref(), Some(body));
}

#[test]
fn get_returns_none_on_non_200() {
    let (_listener, port) = one_shot_server(503, b"error");
    let result = get("127.0.0.1", port, "/api/lattice");
    assert!(result.is_none(), "non-200 must degrade to None");
}

#[test]
fn get_returns_none_when_unreachable() {
    // Bind port 0, note the OS-assigned port, then drop the listener so nothing
    // accepts on it. A refused connect fails fast rather than waiting out the 3s window.
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let closed_port = l.local_addr().unwrap().port();
    drop(l); // port is now closed (no acceptor)
    let result = get("127.0.0.1", closed_port, "/api/lattice");
    assert!(result.is_none(), "closed port must degrade to None");
}

// ── get — redirect refusal ────────────────────────────────────────────────

#[test]
fn get_returns_none_on_302_and_does_not_follow_location() {
    // The redirect target answers 200 with a real body, so a client that
    // followed Location would return Some(body). get() must refuse the 302
    // outright and never send a second request.
    let redirect: &'static [u8] = b"HTTP/1.0 302 Found\r\nLocation: /api/lattice/moved\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let target: &'static [u8] =
        b"HTTP/1.0 200 OK\r\nContent-Length: 16\r\nConnection: close\r\n\r\n{\"addresses\":[]}";
    let (port, seen) = scripted_server(vec![redirect, target]);
    let result = get("127.0.0.1", port, "/api/lattice");
    assert!(
        result.is_none(),
        "302 must degrade to None, not be followed"
    );
    assert_eq!(
        *seen.lock().unwrap(),
        vec!["/api/lattice".to_string()],
        "the Location target must never be requested"
    );
}

/// Serve owned response fragments to the first accepted connection and return
/// the bound port with the server thread. Fragments are owned, not `&'static`,
/// so each fixture is freed when its test ends. Early client refusal may close
/// the socket before all bytes are written; a failed write ends the server.
fn serve_parts(parts: Vec<Vec<u8>>) -> (u16, std::thread::JoinHandle<()>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_write_timeout(Some(TIMEOUT)).unwrap();
        let mut request = [0; 4096];
        // One read takes the client's short request head; the assert checks that bytes arrived.
        let n = stream.read(&mut request).unwrap();
        assert!(n > 0, "the client sent no request head");
        for part in parts {
            if stream.write_all(&part).is_err() {
                break;
            }
        }
    });
    (port, server)
}

/// Serve `parts` and read them through `get` (the public, Option-returning API).
fn raw_response(parts: Vec<Vec<u8>>) -> Option<Vec<u8>> {
    let (port, server) = serve_parts(parts);
    let result = get("127.0.0.1", port, "/api/lattice");
    server.join().unwrap();
    result
}

fn patterned_body(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8).collect()
}

fn framed_response(body: &[u8], content_length: bool) -> Vec<u8> {
    let mut response = b"HTTP/1.0 200 OK\r\nConnection: close\r\n".to_vec();
    if content_length {
        response.extend_from_slice(format!("Content-Length: {}\r\n", body.len()).as_bytes());
    }
    response.extend_from_slice(b"\r\n");
    response.extend_from_slice(body);
    response
}

fn assert_exact_body(actual: Option<Vec<u8>>, expected: &[u8]) {
    assert!(
        actual.as_deref() == Some(expected),
        "actual {}; expected Some(body), {} bytes with byte[i] = i % 251, whole-body equality",
        actual.as_ref().map_or_else(|| "None".to_string(), |body| format!("Some(body), {} bytes", body.len())),
        expected.len()
    );
}

/// Construct a complete head whose length includes the CRLFCRLF terminator.
fn padded_head(len: usize) -> Vec<u8> {
    let mut head = b"HTTP/1.0 200 OK\r\nX-Padding: ".to_vec();
    head.resize(len - 4, b'a');
    head.extend_from_slice(b"\r\n\r\n");
    assert_eq!(head.len(), len);
    head
}

// Rust-only: no Swift twin (R-172 item 3; URLSession owns head parsing in the Swift port).
#[test]
fn get_accepts_header_at_64_kib_bound() {
    let body = patterned_body(257);
    let mut response = padded_head(65536);
    response.extend_from_slice(&body);
    assert_exact_body(raw_response(vec![response]), &body);
}

// Rust-only: no Swift twin (R-172 item 3; URLSession owns head parsing in the Swift port).
#[test]
fn get_returns_none_when_header_exceeds_64_kib_bound() {
    let mut response = padded_head(65537);
    response.extend_from_slice(&patterned_body(257));
    assert!(raw_response(vec![response]).is_none(),
        "a complete 65537-byte head exceeds the 65536-byte header guard");
}

// Rust-only: no Swift twin (R-172 item 3; URLSession owns head parsing in the Swift port).
#[test]
fn get_returns_none_when_header_is_unterminated() {
    assert_eq!(raw_response(vec![b"HTTP/1.0 200 OK\r\nX-Padding: unfinished".to_vec()]), None,
        "EOF before CRLFCRLF must be refused, not accepted as an empty body");
}

// Rust-only: no Swift twin (R-172 item 3; URLSession owns head parsing in the Swift port).
#[test]
fn get_preserves_body_prefetched_with_headers() {
    let body = patterned_body(4097);
    // A single write makes header/body prefetch possible; compare every byte.
    assert_exact_body(raw_response(vec![framed_response(&body, true)]), &body);
}

// Rust-only: no Swift twin (R-172 item 3; URLSession owns head parsing in the Swift port).
#[test]
fn get_recognizes_header_terminator_crossing_buffer_boundary() {
    let body = patterned_body(257);
    // The terminator starts at 8190, crossing an 8192-byte buffered read.
    let mut response = padded_head(8194);
    response.extend_from_slice(&body);
    let remainder = response.split_off(8192);
    assert_exact_body(raw_response(vec![response, remainder]), &body);
}
