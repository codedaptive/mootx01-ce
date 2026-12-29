//! Shared setup for the http_control_tests files: scratch paths, started hosts, and raw HTTP and UDS exchanges.
// Over 150 lines: the one shared setup file of this test folder (small-files rule 4: one setup file per folder).

use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::os::unix::net::UnixStream;

use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

use crate::common;

pub(super) const NOW: f64 = 1_700_000_000.0;
/// A control token long enough to be honoured (>= 16 chars).
pub(super) const TOKEN: &str = "test-token-0123456789";

pub(super) fn scratch_dir() -> String {
    std::env::temp_dir()
        .join(format!("moot-mgr-rs-host-{}", uuid::Uuid::new_v4()))
        .to_string_lossy()
        .into_owned()
}

/// Build a resident host bound to an OS-assigned port (http_port = 0), with its store
/// and estates under a fresh scratch dir and its UDS control socket at
/// `common::control_socket_path`. The daemon base is unset, so the
/// host's proxies resolve the environment, then the daemon port file, then 4242.
/// A test that reaches a daemon route either gives an explicit base through
/// `started_host_with_daemon`, or, to test the environment rule, holds a
/// `serial::DaemonBase` for the whole test.
pub(super) fn started_host() -> ResidentHost {
    started_host_with_daemon(None)
}

/// As `started_host`, with `daemon_base` set on the config. `Some` routes the host's
/// daemon proxies to that base and never reads the environment; `None` leaves them on
/// the environment rule.
pub(super) fn started_host_with_daemon(daemon_base: Option<String>) -> ResidentHost {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let store = format!("{dir}/stats.sqlite");
    let socket = common::control_socket_path("hc");
    let estates = format!("{dir}/estates");
    let mut cfg = ResidentHostConfig::new(
        ManagerConfig::new(store, 7 * 24 * 60 * 60, 3600),
        0, // OS-assigned port
        TOKEN,
        socket,
        estates,
    );
    cfg.daemon_base = daemon_base;
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    host.start().expect("host must start");
    host
}

/// Issue a raw HTTP request to 127.0.0.1:port and return (status_line, body).
/// A thin view over `http_request_with_headers` for tests that ignore headers.
pub(super) fn http_request(port: u16, raw: &str) -> (String, String) {
    let (status_line, _headers, body) = http_request_with_headers(port, raw);
    (status_line, body)
}

/// Issue a raw HTTP request to 127.0.0.1:port and return
/// (status_line, headers, body). Header names are lowercased; values are trimmed.
/// Tolerates a connection reset after the response is written (the server may
/// RST rather than FIN when it drops the stream after writing the response,
/// which happens on the 503 shed path on some platforms).
pub(super) fn http_request_with_headers(
    port: u16,
    raw: &str,
) -> (String, std::collections::HashMap<String, String>, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream.write_all(raw.as_bytes()).unwrap();
    stream.flush().unwrap();
    let mut response = Vec::new();
    // Read until EOF or an error. A connection-reset-by-peer after a complete
    // response (the shed 503 path) is treated as EOF so the response is parsed.
    let mut buf = [0u8; 4096];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,            // clean EOF
            Ok(n) => response.extend_from_slice(&buf[..n]),
            Err(_) => break,           // RST or other error; parse what we have
        }
    }
    let response = String::from_utf8_lossy(&response).into_owned();
    let (head, body) = response.split_once("\r\n\r\n").unwrap_or((&response, ""));
    let mut lines = head.lines();
    let status_line = lines.next().unwrap_or("").to_string();
    let headers = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    (status_line, headers, body.to_string())
}

pub(super) fn get(port: u16, path: &str) -> (String, String) {
    http_request(
        port,
        &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"),
    )
}

/// Send one line-oriented control request to the UDS and return the JSON reply.
pub(super) fn uds_control(socket_path: &str, line: &str) -> String {
    let mut stream = UnixStream::connect(socket_path).expect("connect UDS");
    stream.write_all(line.as_bytes()).unwrap();
    stream.write_all(b"\n").unwrap();
    stream.flush().unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    reply
}

/// Send raw request bytes to the UDS and return every byte the server writes back.
/// `half_close` shuts the write side after the bytes, so the server reads EOF where
/// a newline would end the line. The 5 s read timeout turns a hung server into a
/// failure instead of a hang.
pub(super) fn uds_raw_control(socket_path: &str, bytes: &[u8], half_close: bool) -> Vec<u8> {
    let mut stream = UnixStream::connect(socket_path).expect("connect UDS");
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
    stream.write_all(bytes).expect("write raw request bytes");
    if half_close {
        stream.shutdown(Shutdown::Write).expect("half-close the write side");
    }
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).expect("read the reply until the server closes");
    reply
}

/// A started resident host with its UDS control socket, and that socket's path, for a
/// test that writes raw control bytes to the socket.
pub(super) fn started_uds_host() -> (ResidentHost, String) {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = common::control_socket_path("hc");
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket.clone(),
        format!("{dir}/estates"),
    );
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    host.start().unwrap();
    (host, socket)
}
