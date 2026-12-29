// codechi:test rit
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// `/api/control/estate/destroy` is an unknown control verb through `apply_control`, the UDS
// control channel and the gated HTTP listener; the named estate stays hosted.

#[cfg(unix)]
use std::io::{Read, Write};
#[cfg(unix)]
use std::net::TcpStream;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateKind;

use super::support::{scratch_dir, NOW, TOKEN};
use crate::admin_payloads::EstateBackendKind;
#[cfg(unix)]
use crate::control_socket_path::control_socket_path;
use crate::estate_admin::EstateAdmin;
use crate::http_read_api::HttpReadApi;
use crate::manager::MootManager;
use crate::manager_config::ManagerConfig;
#[cfg(unix)]
use crate::resident_host::{ResidentHost, ResidentHostConfig};

// moot-mgr does not remove estates (R-13 (MOOT_MGR_SPEC §16, Estate removal);
// see BUG-16 (docs/reference/MOOT_MGR_INTERFACE.md)).
// `/api/control/estate/destroy` falls to the default arm
// of `HttpReadApi::apply_control`, and the named estate stays hosted with its
// mount state unchanged.

type SharedAdmin = Arc<Mutex<EstateAdmin>>;

/// An `HttpReadApi` over a scratch manager and admin engine, with no listener
/// bound: `apply_control` is the dispatch both gated surfaces route through.
fn scratch_api() -> (HttpReadApi, SharedAdmin) {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let manager = Arc::new(Mutex::new(MootManager::new(ManagerConfig::new(
        format!("{dir}/stats.sqlite"),
        100_000,
        3600,
    ))));
    let admin = Arc::new(Mutex::new(EstateAdmin::new(
        format!("{dir}/estates"),
        format!("{dir}/estates.identity"),
    )));
    let api = HttpReadApi::new(manager, Arc::clone(&admin), 0, TOKEN.to_string(), NOW);
    (api, admin)
}

/// A lifecycle-shaped body carrying a `confirmName` key, which
/// `EstateLifecycleRequest` does not model.
fn lifecycle_body_with_confirm(uuid: &str, typed_name: &str) -> String {
    format!(r#"{{"confirmName":"{typed_name}","estateUUID":"{uuid}"}}"#)
}

/// The mount state the admin engine reports for `uuid`, or None when not hosted.
fn hosted_mount_state(admin: &SharedAdmin, uuid: &str) -> Option<String> {
    admin
        .lock()
        .unwrap()
        .payload()
        .hosted
        .into_iter()
        .find(|e| e.estate_uuid == uuid)
        .map(|e| e.mount_state)
}

#[test]
fn estate_destroy_is_an_unknown_control_verb() {
    let (api, admin) = scratch_api();
    let uuid = admin.lock().unwrap().host_row_for_test(
        "Kept",
        EstateKind::LocusOnly,
        EstateBackendKind::InMemory,
        None,
    );
    // The body names the hosted row AND its exact name, so only the absence of
    // the verb can produce a refusal.
    let resp = api.apply_control(
        "/api/control/estate/destroy",
        lifecycle_body_with_confirm(&uuid, "Kept").as_bytes(),
    );
    let v: serde_json::Value = serde_json::from_slice(&resp.json).unwrap();
    assert_eq!(
        v,
        serde_json::json!({"ok": false, "detail": "unknown control verb"}),
        "estate/destroy reply"
    );
    assert!(!resp.ok);
    assert_eq!(hosted_mount_state(&admin, &uuid).as_deref(), Some("mounted"));
}

/// Issue a raw HTTP request to 127.0.0.1:port and return (status_line, body).
/// A thin view over `http_request_with_headers` for tests that ignore headers.
#[cfg(unix)]
fn http_request(port: u16, raw: &str) -> (String, String) {
    let (status_line, _headers, body) = http_request_with_headers(port, raw);
    (status_line, body)
}

/// Issue a raw HTTP request to 127.0.0.1:port and return
/// (status_line, headers, body). Header names are lowercased; values are trimmed.
/// Tolerates a connection reset after the response is written (the server may
/// RST rather than FIN when it drops the stream after writing the response,
/// which happens on the 503 shed path on some platforms).
#[cfg(unix)]
fn http_request_with_headers(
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

/// Send one line-oriented control request to the UDS and return the JSON reply.
#[cfg(unix)]
fn uds_control(socket_path: &str, line: &str) -> String {
    let mut stream = UnixStream::connect(socket_path).expect("connect UDS");
    stream.write_all(line.as_bytes()).unwrap();
    stream.write_all(b"\n").unwrap();
    stream.flush().unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    reply
}

/// Make the first install key for `cfg`'s estates directory. Creates the
/// directory and the backup beside it. Key custody is reached through
/// PersistenceKit's re-exports (`load_install_key` / `create_install_key`),
/// never the estate-encryption crate directly.
#[cfg(unix)]
fn seed_install_key(cfg: &ResidentHostConfig) {
    let estates = std::path::Path::new(&cfg.estates_directory);
    std::fs::create_dir_all(estates).expect("estates directory");
    let backup = cfg
        .install_key_backup
        .as_ref()
        .expect("memberwise configs name their own backup folder");
    persistence_kit::create_install_key(estates, backup).expect("first install key");
}

#[cfg(unix)]
#[test]
fn estate_destroy_over_uds_is_an_unknown_control_verb() {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = control_socket_path("destroy");
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket.clone(),
        format!("{dir}/estates"),
    );
    seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    host.start().unwrap();

    let uuid = host.admin_handle().lock().unwrap().host_row_for_test(
        "KeptUDS",
        EstateKind::LocusOnly,
        EstateBackendKind::InMemory,
        None,
    );

    let reply = uds_control(
        &socket,
        &format!("/api/control/estate/destroy\t{}", lifecycle_body_with_confirm(&uuid, "KeptUDS")),
    );
    let v: serde_json::Value = serde_json::from_str(reply.trim()).unwrap();
    assert_eq!(
        v,
        serde_json::json!({"ok": false, "detail": "unknown control verb"}),
        "estate/destroy reply over UDS"
    );
    assert_eq!(hosted_mount_state(&host.admin_handle(), &uuid).as_deref(), Some("mounted"));
    host.stop();
}

/// The real TCP listener, past both gates: a valid bearer token and a loopback
/// Origin, so a 401 or 403 cannot satisfy the assertion. Only the absence of the
/// verb produces the 400 `unknown control verb`.
#[cfg(unix)]
#[test]
fn estate_destroy_over_http_is_an_unknown_control_verb() {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = control_socket_path("destroy");
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket.clone(),
        format!("{dir}/estates"),
    );
    seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    host.start().unwrap();
    let port = host.bound_http_port();

    let uuid = host.admin_handle().lock().unwrap().host_row_for_test(
        "KeptHTTP",
        EstateKind::LocusOnly,
        EstateBackendKind::InMemory,
        None,
    );

    // The body names the hosted row AND its exact name, so only the absence of
    // the verb can produce a refusal.
    let destroy_body = lifecycle_body_with_confirm(&uuid, "KeptHTTP");
    let raw = format!(
        "POST /api/control/estate/destroy HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://127.0.0.1:{port}\r\nAuthorization: Bearer {TOKEN}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{destroy_body}",
        destroy_body.len()
    );
    let (status, resp_body) = http_request(port, &raw);
    assert!(status.contains(" 400 "), "estate/destroy over HTTP must be 400, got {status}");
    let v: serde_json::Value = serde_json::from_str(resp_body.trim()).unwrap();
    assert_eq!(
        v,
        serde_json::json!({"ok": false, "detail": "unknown control verb"}),
        "estate/destroy reply over HTTP"
    );
    assert_eq!(hosted_mount_state(&host.admin_handle(), &uuid).as_deref(), Some("mounted"));
    host.stop();
}
