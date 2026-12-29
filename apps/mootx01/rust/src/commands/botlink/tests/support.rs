use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::Value;

use super::super::{validate_loopback_http, Transport};

// ── Stub server helpers ───────────────────────────────────────────────────

/// HTTP/1.1 minimal response wrapping a JSON body.
pub(super) fn http_ok(body: &[u8]) -> Vec<u8> {
    let mut r = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    r.extend_from_slice(body);
    r
}

/// Like stub_server_capturing but also captures each request body. Returns (port, captured_bodies).
pub(super) fn stub_server_capturing(responses: Vec<Vec<u8>>) -> (u16, Arc<Mutex<Vec<Vec<u8>>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let bodies: Arc<Mutex<Vec<Vec<u8>>>> = Arc::new(Mutex::new(Vec::new()));
    let bodies2 = bodies.clone();
    std::thread::spawn(move || {
        for resp in responses {
            if let Ok((mut conn, _)) = listener.accept() {
                // Read the full HTTP request; body follows \r\n\r\n.
                let mut raw = vec![0u8; 32768];
                let n = conn.read(&mut raw).unwrap_or(0);
                raw.truncate(n);
                // Extract body after header separator.
                let body = if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    raw[pos + 4..].to_vec()
                } else {
                    raw
                };
                bodies2.lock().unwrap().push(body);
                let _ = conn.write_all(&resp);
            }
        }
    });
    (port, bodies)
}

/// Counting stub: counts and announces each accepted connection; serves no useful response.
pub(super) fn counting_stub() -> (u16, Arc<AtomicUsize>, std::sync::mpsc::Receiver<()>) {
    let counter = Arc::new(AtomicUsize::new(0));
    let counter2 = counter.clone();
    let (sender, receiver) = std::sync::mpsc::channel();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        loop {
            if let Ok((mut conn, _)) = listener.accept() {
                counter2.fetch_add(1, Ordering::SeqCst);
                let _ = sender.send(());
                let _ = conn.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
            }
        }
    });
    (port, counter, receiver)
}

/// Build an injected transport backed by a simple function (for engine unit tests).
pub(super) fn make_transport(
    kind: &str,
    endpoint: Option<String>,
    f: impl FnMut(&[u8], Option<&Value>) -> Result<Option<Value>, String> + 'static,
) -> Transport {
    Transport {
        kind: kind.to_string(),
        endpoint,
        send: Box::new(f),
    }
}

/// Pure helper: does not touch the live daemon; exercises endpoint
/// construction with an injected resolved port.
pub(super) fn portless_endpoint_attr(url: &str, resolved: u16) -> String {
    let v = validate_loopback_http(url).expect("valid loopback url");
    let port = v.explicit_port.unwrap_or(resolved);
    v.endpoint_with_port(port)
}
