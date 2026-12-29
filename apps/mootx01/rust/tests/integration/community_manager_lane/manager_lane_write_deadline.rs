//! A live listener, SCRAM client and stalled sockets are needed to test slot release.
//! The client and the small-window sockets are in write_deadline_client.rs.

use crate::write_deadline_client::{probe, session_token, small_window_connection, wait_for_all_slots};
use mootx01_cli::community::manager_lane::{
    InMemoryVerifierStore, ManagerLaneBackend, ManagerLaneGate, ManagerLaneListener, ManagerLaneRouter,
};
use serde_json::Value;
use serving_lib::JSONRPCResponse;
use std::io::{ErrorKind, Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};
use tempfile::tempdir;

const BODY_SIZE: usize = 8 * 1024 * 1024;

struct Backend(AtomicUsize);
impl ManagerLaneBackend for Backend {
    fn is_community_tool(&self, _: &str) -> bool { false }
    fn handle(&self, _: Value) -> Option<JSONRPCResponse> { None }
    fn lattice_response(&self) -> (u16, Vec<u8>) {
        let body = vec![b'x'; BODY_SIZE];
        self.0.fetch_add(1, Ordering::SeqCst);
        (200, body)
    }
    fn admin_estates_response(&self) -> (u16, Vec<u8>) { (200, vec![]) }
}

struct StopListener(ManagerLaneListener);
impl Drop for StopListener {
    fn drop(&mut self) { self.0.stop(); }
}

#[test]
fn stalled_reader_loses_its_connection_and_slot() {
    const DEADLINE: Duration = Duration::from_secs(2);
    let dir = tempdir().unwrap();
    let gate = Arc::new(ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1,
        Arc::new(|| UNIX_EPOCH), Arc::new(|n| vec![1; n])));
    let token = session_token(&gate);
    let backend = Arc::new(Backend(AtomicUsize::new(0)));
    let listener = StopListener(ManagerLaneListener::new(
        Arc::new(ManagerLaneRouter::new(gate, backend.clone())), dir.path())
        .with_response_write_deadline(DEADLINE));
    let port = listener.0.start().unwrap();
    let request = format!("GET /api/lattice HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\n\r\n");
    let mut stalled = Vec::new();
    for _ in 0..16 {
        let mut stream = small_window_connection(port);
        stream.write_all(request.as_bytes()).unwrap();
        stalled.push(stream);
    }
    let sent_at = Instant::now();
    let guard = sent_at + DEADLINE + Duration::from_secs(10);
    while backend.0.load(Ordering::SeqCst) < 16 && Instant::now() < sent_at + Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(backend.0.load(Ordering::SeqCst), 16, "all answers must be ready");
    assert!(probe(port).starts_with("HTTP/1.1 503 "), "the 17th connection must be busy");
    // Wait for the write deadline before polling for an available slot.
    std::thread::sleep(DEADLINE);
    let mut response = probe(port);
    while response.starts_with("HTTP/1.1 503 ") && Instant::now() < guard {
        std::thread::sleep(Duration::from_millis(100));
        response = probe(port);
    }
    assert!(response.starts_with("HTTP/1.1 401 ") && response.contains("token_required"),
        "fresh connection was not served after the deadline: {response:?}");
    assert!(wait_for_all_slots(port), "stalled connections never released their slots");
    // Once every stalled connection's slot is released, writing has stopped; only kernel-buffered data remains.
    // macOS caps send buffers at 4 MiB and the client window is 4 KiB, below the 8 MiB answer.
    for mut stream in stalled {
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut bytes = Vec::new();
        if let Err(error) = stream.read_to_end(&mut bytes) {
            assert!(matches!(error.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe),
                "stalled connection did not close: {error}");
        }
        let header_end = bytes.windows(4).position(|part| part == b"\r\n\r\n").map_or(0, |index| index + 4);
        assert!(bytes.len() < header_end + BODY_SIZE, "stalled connection received the full answer");
    }
}
