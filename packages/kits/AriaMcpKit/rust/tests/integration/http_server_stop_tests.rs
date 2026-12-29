// codechi:test rit
//! Join the real Rust HTTP accept loop, its stop handle and loopback TCP.
//! Stop joins the accept loop and closes the server's own listening socket:
//! a queued connection resets when the test's pin, the last other reference, drops.
//! The watchdog bounds a broken test; it is not a shutdown-speed assertion.
//!
//! Rust companion to Swift HTTPServerShutdownOrderingTests.swift. The Rust
//! test-support entry is http_server::test_seams (S-509), not a product stop API.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use aria_mcp::http_server::{
    bind_loopback,
    test_seams::{spawn_http_server, HttpGates, HttpServerHandle},
};
use serving_lib::ConcurrencyGate;
use aria_mcp::server::ServerConfig;

const STOP_WATCHDOG: Duration = Duration::from_secs(120);
const CLIENT_WATCHDOG: Duration = Duration::from_secs(30);

fn start_server() -> (HttpServerHandle, SocketAddr, TcpListener) {
    let listener = bind_loopback(0).expect("bind disposable loopback listener");
    let address = listener.local_addr().expect("read bound listener address");
    // Hold this socket and its port after the server closes its fd, so no other
    // listener can take the port and answer the probe.
    let pin = listener.try_clone().expect("pin the listening socket");
    let gates = HttpGates {
        normal: ConcurrencyGate::new(4, 8),
        sse: ConcurrencyGate::new(2, 0),
    };
    let server = spawn_http_server(
        listener,
        4 * 1024 * 1024,
        ServerConfig::default_inmemory(),
        None,
        // No automatic connection-count exit: only stop may end this loop.
        None,
        gates,
    )
    .expect("start real HTTP accept loop");
    (server, address, pin)
}

fn stop_and_assert_listener_closed(server: HttpServerHandle, address: SocketAddr, pin: TcpListener) {
    let reported_port = server.port();
    let (done, result) = mpsc::channel();
    let stopper = thread::spawn(move || {
        let stopped = server.stop();
        // If the watchdog expired, the receiver is gone; stop still owns cleanup.
        let _ = done.send(stopped);
    });
    let stopped = result
        .recv_timeout(STOP_WATCHDOG)
        .expect("stop must return rather than leave the accept loop waiting for a client");
    stopper.join().expect("stop worker must not panic");
    stopped.expect("stop must join the accept thread successfully");
    assert_eq!(reported_port, address.port(), "handle must identify our listener");

    let mut connection = TcpStream::connect_timeout(&address, CLIENT_WATCHDOG)
        .expect("probe must queue on the pinned listener");
    // Set before the reset can arrive: Darwin refuses setsockopt on a reset socket.
    connection
        .set_read_timeout(Some(CLIENT_WATCHDOG))
        .expect("bound probe read");
    drop(pin);
    match connection.read(&mut [0; 8]) {
        Ok(0) => {}
        Err(error)
            if matches!(error.kind(), io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted) => {}
        Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
            panic!("stop returned but the server still holds the listening socket open: {error}");
        }
        result => panic!("unexpected probe read result: {result:?}"),
    }
}

// Keep I/O fallible, without assertions, so the caller always stops its server
// before reporting a request failure. No persistent estate or provider is used.
fn complete_ping(address: SocketAddr) -> io::Result<String> {
    let mut connection = TcpStream::connect_timeout(&address, CLIENT_WATCHDOG)?;
    connection.set_read_timeout(Some(CLIENT_WATCHDOG))?;
    connection.set_write_timeout(Some(CLIENT_WATCHDOG))?;
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let request = format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(), body
    );
    connection.write_all(request.as_bytes())?;
    let mut response = String::new();
    connection.read_to_string(&mut response)?;
    Ok(response)
}

#[test]
fn stop_with_no_client_joins_accept_loop_and_closes_the_listening_socket() {
    let (server, address, pin) = start_server();
    // No connection or wake-up request is sent before stop.
    stop_and_assert_listener_closed(server, address, pin);
}

#[test]
fn stop_after_one_request_joins_accept_loop_and_closes_the_listening_socket() {
    let (server, address, pin) = start_server();
    let response = complete_ping(address);
    stop_and_assert_listener_closed(server, address, pin);

    let response = response.expect("one HTTP request must complete before stopping");
    let (headers, body) = response
        .split_once("\r\n\r\n")
        .expect("HTTP reply must include its header/body separator");
    assert_eq!(headers.lines().next(), Some("HTTP/1.1 200 OK"));
    // Literal protocol liveness reply, not an expected value from the dispatcher.
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(body).expect("decode JSON-RPC reply"),
        serde_json::json!({"jsonrpc": "2.0", "id": 1, "result": {}})
    );
}
