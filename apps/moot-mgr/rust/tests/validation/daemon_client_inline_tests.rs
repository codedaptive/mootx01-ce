// daemon_client_inline_tests.rs (validation group) — the R-190 total request deadline of the
// daemon GET client (`moot_mgr::daemon_client::get`) against a live loopback server that
// trickles its answer at a 400 ms pace.
//
// Each test asserts the refusal came in under 4.5 s of wall-clock time: a measured elapsed
// threshold, so they run in this group. The other live-server tests of `get` are in
// tests/integration/daemon_client_inline_tests.rs.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use moot_mgr::daemon_client::get;

/// The client's total per-request budget (3 s), a private constant in src/daemon_client/timeout.rs
/// (`TIMEOUT`). The servers below bound their own socket waits with it.
const TIMEOUT: Duration = Duration::from_secs(3);

/// Measure only the real GET; cancellation and server joining are outside its clock.
fn paced_response(initial: &[u8], parts: Vec<Vec<u8>>, tail: &[u8]) -> (Option<Vec<u8>>, Duration) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let initial = initial.to_vec();
    let tail = tail.to_vec();
    let (cancel, cancelled) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        stream.set_write_timeout(Some(TIMEOUT)).unwrap();
        let mut request = [0; 4096];
        if stream.read(&mut request).unwrap_or(0) == 0
            || stream.write_all(&initial).is_err()
        {
            return;
        }
        for part in parts {
            // Channel wakeup cancels the required 400ms pacing immediately on refusal.
            if cancelled.recv_timeout(Duration::from_millis(400))
                != Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                || stream.write_all(&part).is_err()
            {
                return;
            }
        }
        // Peer closure on refusal is expected; std TcpStream writes suppress SIGPIPE.
        let _ = stream.write_all(&tail);
    });
    let start = std::time::Instant::now();
    let result = get("127.0.0.1", port, "/api/lattice");
    let elapsed = start.elapsed();
    let _ = cancel.send(());
    // Wake accept even if the client refused before connecting; EOF wakes its read.
    drop(TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)), TIMEOUT,
    ));
    server.join().unwrap();
    (result, elapsed)
}

fn assert_total_deadline(name: &str, result: Option<Vec<u8>>, elapsed: Duration) {
    eprintln!("{name}: result={result:?}, elapsed={elapsed:?}");
    assert!(
        result.is_none() && elapsed < Duration::from_millis(4500),
        "R-190: expected None and elapsed < 4.5s; result={result:?}, elapsed={elapsed:?}"
    );
}

/// R-190: complete header lines must not renew the total request deadline.
#[test]
fn total_deadline_refuses_header_trickle() {
    let parts = (0..12).map(|_| b"X-Trickle: a\r\n".to_vec()).collect();
    let (result, elapsed) = paced_response(
        b"HTTP/1.1 200 OK\r\n", parts, b"Connection: close\r\n\r\nok",
    );
    assert_total_deadline("total_deadline_refuses_header_trickle", result, elapsed);
}

/// R-190: close-delimited body bytes must not renew the total request deadline.
#[test]
fn total_deadline_refuses_body_trickle() {
    let parts = (b'a'..=b'l').map(|byte| vec![byte]).collect();
    let (result, elapsed) = paced_response(
        b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n", parts, b"",
    );
    assert_total_deadline("total_deadline_refuses_body_trickle", result, elapsed);
}

/// Rust-only R-190: read_until repeats syscalls within a line; Swift uses URLSession's total resource timeout.
#[test]
fn total_deadline_refuses_fragmented_header_trickle() {
    let parts = (b'a'..=b'l').map(|byte| vec![byte]).collect();
    let (result, elapsed) = paced_response(
        b"HTTP/1.1 200 OK\r\nX-Trickle: ", parts, b"\r\n\r\nok",
    );
    assert_total_deadline("total_deadline_refuses_fragmented_header_trickle", result, elapsed);
}
