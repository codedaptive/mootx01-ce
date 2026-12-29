use mootx01_cli::community::manager_lane::{InMemoryVerifierStore, ManagerLaneBackend, ManagerLaneGate, ManagerLaneListener, ManagerLaneRouter};
use serde_json::Value;
use serving_lib::JSONRPCResponse;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;
use tempfile::tempdir;

struct Backend;
impl ManagerLaneBackend for Backend {
    fn is_community_tool(&self, _: &str) -> bool { false }
    fn handle(&self, _: Value) -> Option<JSONRPCResponse> { None }
    fn lattice_response(&self) -> (u16, Vec<u8>) { (200, vec![]) }
    fn admin_estates_response(&self) -> (u16, Vec<u8>) { (200, vec![]) }
}

fn listener(dir: &Path) -> ManagerLaneListener {
    let gate = Arc::new(ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1,
        Arc::new(|| UNIX_EPOCH), Arc::new(|n| vec![1; n])));
    ManagerLaneListener::new(Arc::new(ManagerLaneRouter::new(gate, Arc::new(Backend))), dir)
}

#[test]
fn start_publishes_port_serves_http_and_stop_removes_port_file() {
    let dir = tempdir().unwrap();
    let listener = listener(dir.path());
    let path = dir.path().join(ManagerLaneListener::PORT_FILE_NAME);
    let port = listener.start().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("{port}\n"));
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.write_all(b"GET /api/lattice HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 401 "), "{response}");
    assert!(response.contains("token_required"));
    listener.stop();
    assert!(!path.exists());
}

#[test]
fn stop_then_start_keeps_the_new_port_file() {
    let dir = tempdir().unwrap();
    let listener = listener(dir.path());
    let path = dir.path().join(ManagerLaneListener::PORT_FILE_NAME);
    let first = listener.start().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("{first}\n"));
    listener.stop();
    assert!(!path.exists());
    let second = listener.start().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("{second}\n"));
    listener.stop();
}
