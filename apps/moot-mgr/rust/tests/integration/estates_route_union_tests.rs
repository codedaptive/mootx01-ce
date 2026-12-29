// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// estates_route_union_tests.rs — the read API's GET /api/lattice through a real
// HttpReadApi listener, with the ARIA daemon played by a DaemonStub (multi-estate-mount,
// Rust port, route R). The vectors are V5 and V6 of the Swift EstatesRouteUnionTests.
// The estates-union vectors V1, V2 and V3 are in-module in src/estate_admin/tests/estates_route.rs, on the
// test-only hosted-row seam. The body-size vectors V4 and V4b are not in this file.
//
// Each manager is built with MootManager::with_daemon_base, so the daemon proxy reaches
// the stub through the manager's own daemon base. ARIA_MCP_API_BASE is never set here,
// and these tests do not take the serial lock.
//
// The admin plane is built with EstateAdmin::new and hosts no estate: the lattice route
// does not read it.
//
// The response is read as serde_json::Value to inspect the wire shape directly.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::common::daemon_stub::{DaemonStub, StubResponse, LATTICE_BODY};

use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::{EstateAdmin, HttpReadApi, MootManager};

/// The fixed control token. The routes under test are unauthenticated GETs, so the
/// token only has to satisfy the constructor. It is 20 characters, above the
/// 16-character minimum that enables the control surface.
const TOKEN: &str = "test-token-0123456789";

/// A fixed wall-clock epoch for the read API's uptime projection. The value does not
/// affect the lattice route.
const NOW: f64 = 1_700_000_000.0;

/// The daemon route the lattice proxy queries.
const LATTICE: &str = "/api/lattice";

/// A fresh scratch directory under the OS temp root, unique per run.
fn scratch_dir() -> String {
    std::env::temp_dir()
        .join(format!("moot-mgr-route-{}", uuid::Uuid::new_v4()))
        .to_string_lossy()
        .into_owned()
}

/// A started read API whose manager reaches one daemon base, over an admin plane that
/// hosts no estate.
struct RouteHarness {
    api: Arc<HttpReadApi>,
    port: u16,
}

/// Start a read API on an OS-assigned loopback port. The manager reaches `daemon_base`
/// through its own field, so the process environment is never read.
fn start_route(daemon_base: String) -> RouteHarness {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let mut manager = MootManager::with_daemon_base(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        Some(daemon_base),
    );
    manager.start().expect("scratch store must open");

    let admin = EstateAdmin::new(format!("{dir}/estates"), format!("{dir}/estates.identity"));

    let api = Arc::new(HttpReadApi::new(
        Arc::new(Mutex::new(manager)),
        Arc::new(Mutex::new(admin)),
        0, // OS-assigned port
        TOKEN.to_string(),
        NOW,
    ));
    Arc::clone(&api).start().expect("read API must bind 127.0.0.1");
    let port = api.bound_port();
    RouteHarness { api, port }
}

/// Issue `GET path` to the read API on 127.0.0.1:port and return (status line, body).
/// The read tolerates a reset after the response is written, as the shed path in
/// http_control_tests/support.rs does. A missing or empty response then fails on the status
/// assertion, which is the informative failure.
fn get(port: u16, path: &str) -> (String, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect to read API");
    let raw = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream.write_all(raw.as_bytes()).expect("write request");
    stream.flush().expect("flush request");
    let mut response = Vec::new();
    let _ = stream.read_to_end(&mut response);
    let response = String::from_utf8_lossy(&response).into_owned();
    let (head, body) = response
        .split_once("\r\n\r\n")
        .map(|(h, b)| (h.to_string(), b.to_string()))
        .unwrap_or((response.clone(), String::new()));
    let status_line = head.lines().next().unwrap_or("").to_string();
    (status_line, body)
}

/// V5 defends the lattice failure shape. The daemon answers 500 with a body that would
/// decode as a valid lattice answer. The status gate refuses it, and the route answers
/// the pending shape: no addresses, pending true.
#[test]
fn v5_failing_lattice_status_answers_pending_empty() {
    let stub = DaemonStub::spawn(vec![(LATTICE, StubResponse::json(500, LATTICE_BODY))]);
    let route = start_route(stub.base_url());

    let (status, body) = get(route.port, "/api/lattice");
    route.api.stop();

    assert!(status.contains(" 200 "), "GET /api/lattice must be 200, got {status:?}");
    assert!(
        stub.was_requested(LATTICE),
        "the route must query the daemon's {LATTICE}, or the pending shape proves nothing"
    );
    let v: Value = serde_json::from_str(body.trim()).expect("GET /api/lattice body must be JSON");
    assert_eq!(
        v["addresses"],
        json!([]),
        "a failed lattice proxy must answer no addresses; body: {body}"
    );
    assert_eq!(
        v["pending"],
        json!(true),
        "a failed lattice proxy must answer pending true; body: {body}"
    );
}

/// V6 is a control. A 200 lattice body passes through: one row, code 540, count 3,
/// pending false. A status fix that over-refused successful responses would fail it.
#[test]
fn v6_successful_lattice_passes_through() {
    let stub = DaemonStub::spawn(vec![(LATTICE, StubResponse::json(200, LATTICE_BODY))]);
    let route = start_route(stub.base_url());

    let (status, body) = get(route.port, "/api/lattice");
    route.api.stop();

    assert!(status.contains(" 200 "), "GET /api/lattice must be 200, got {status:?}");
    assert!(
        stub.was_requested(LATTICE),
        "the route must query the daemon's {LATTICE}"
    );
    let v: Value = serde_json::from_str(body.trim()).expect("GET /api/lattice body must be JSON");
    assert_eq!(v["pending"], json!(false), "a successful lattice proxy must not report pending");
    assert_eq!(
        v["addresses"].as_array().map(Vec::len),
        Some(1),
        "the 200 body has one address row; body: {body}"
    );
    assert_eq!(v["addresses"][0]["code"], json!("540"));
    assert_eq!(v["addresses"][0]["count"], json!(3));
}
