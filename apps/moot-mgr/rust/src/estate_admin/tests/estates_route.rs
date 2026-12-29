// codechi:test rit
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// GET /api/estates unions the daemon's admin section with the local rows (V1), and refuses
// a failing status (V2) and a redirect (V3).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateKind;
use serde_json::{json, Value};

use super::support::{scratch_dir, NOW, TOKEN};
use super::test_daemon_stub::{DaemonStub, StubResponse};
use crate::admin_payloads::EstateBackendKind;
use crate::estate_admin::EstateAdmin;
use crate::http_read_api::HttpReadApi;
use crate::manager::MootManager;
use crate::manager_config::ManagerConfig;

// The daemon base is passed through with_daemon_base; ARIA_MCP_API_BASE is
// never set, and these tests take no serial lock.

/// The daemon route the estates proxy queries.
const ADMIN_ESTATES: &str = "/api/admin/estates";

/// The daemon's `/api/admin/estates` body for one daemon-only estate with dutyState
/// "running". The UUID is the daemon row's identity in the union.
fn daemon_estate_body(uuid: &str) -> String {
    format!(
        r#"{{"hosted":[{{"estateUUID":"{uuid}","estateName":"daemon-only","kind":"GLK","backend":"SQLite","mountState":"mounted","dutyState":"running"}}]}}"#
    )
}

/// A started read API whose manager reaches one daemon base, with local estate L
/// recorded in its admin plane without opening an estate.
struct RouteHarness {
    api: Arc<HttpReadApi>,
    port: u16,
    local_uuid: String,
}

/// Start a read API on an OS-assigned loopback port. The manager reaches `daemon_base`
/// through its own field, so its daemon base does not come from the environment.
fn start_route(daemon_base: String) -> RouteHarness {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let mut manager = MootManager::with_daemon_base(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        Some(daemon_base),
    );
    // estates_payload() errors without an open store, so the route would answer 500
    // and never reach the admin section.
    manager.start().expect("scratch store must open");

    let mut admin = EstateAdmin::new(format!("{dir}/estates"), format!("{dir}/estates.identity"));
    let local_uuid = admin.host_row_for_test(
        "local-L",
        EstateKind::LocusOnly,
        EstateBackendKind::InMemory,
        None,
    );

    let api = Arc::new(HttpReadApi::new(
        Arc::new(Mutex::new(manager)),
        Arc::new(Mutex::new(admin)),
        0, // OS-assigned port
        TOKEN.to_string(),
        NOW,
    ));
    Arc::clone(&api).start().expect("read API must bind 127.0.0.1");
    let port = api.bound_port();
    RouteHarness {
        api,
        port,
        local_uuid,
    }
}

/// Issue `GET path` to the read API on 127.0.0.1:port and return (status line, body).
/// The read tolerates a reset after the response is written. A missing or empty
/// response then fails on the status assertion, which is the informative failure.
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

/// GET /api/estates, assert 200, and return the body as JSON.
fn get_estates_json(port: u16) -> Value {
    let (status, body) = get(port, "/api/estates");
    assert!(
        status.contains(" 200 "),
        "GET /api/estates must be 200, got {status:?}; body: {body}"
    );
    serde_json::from_str(body.trim()).expect("GET /api/estates body must be JSON")
}

/// The `admin.hosted` row whose estateUUID matches `uuid` ignoring ASCII case.
fn hosted_row<'a>(hosted: &'a Value, uuid: &str) -> Option<&'a Value> {
    hosted
        .as_array()?
        .iter()
        .find(|row| row["estateUUID"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(uuid)))
}

/// V2 and V3 contract: the daemon row is refused, so it is absent from admin.hosted,
/// and the local row L is still present.
fn assert_daemon_row_refused(v: &Value, daemon_uuid: &str, local_uuid: &str) {
    let hosted = &v["admin"]["hosted"];
    assert!(
        hosted_row(hosted, daemon_uuid).is_none(),
        "a refused daemon section must leave {daemon_uuid} out; admin = {}",
        v["admin"]
    );
    assert!(
        hosted_row(hosted, local_uuid).is_some(),
        "the local row L {local_uuid} must survive a refused daemon section; admin = {}",
        v["admin"]
    );
}

/// V1: a 200 daemon section unions its row beside the local row L, with dutyState.
#[test]
fn estates_route_admin_section_contains_the_daemon_hosted_estate() {
    let daemon_uuid = uuid::Uuid::new_v4().to_string();
    let stub = DaemonStub::spawn(vec![(
        ADMIN_ESTATES,
        StubResponse::json(200, &daemon_estate_body(&daemon_uuid)),
    )]);
    let route = start_route(stub.base_url());

    let v = get_estates_json(route.port);
    route.api.stop();

    assert!(
        stub.was_requested(ADMIN_ESTATES),
        "the route must query the daemon's {ADMIN_ESTATES}; the stub saw {:?}",
        stub.requested_paths()
    );
    let hosted = &v["admin"]["hosted"];
    let daemon_row = hosted_row(hosted, &daemon_uuid).unwrap_or_else(|| {
        panic!("admin.hosted must carry the daemon-hosted estate {daemon_uuid}; admin = {}", v["admin"])
    });
    assert!(
        hosted_row(hosted, &route.local_uuid).is_some(),
        "admin.hosted must keep the local row L {}; admin = {}",
        route.local_uuid,
        v["admin"]
    );
    assert_eq!(
        daemon_row["dutyState"],
        json!("running"),
        "the daemon-hosted row must carry dutyState from the daemon"
    );
}

/// V2 defends the status gate. The daemon answers 500 with a body that would decode, so
/// only the status separates a refusal from a merge.
#[test]
fn v2_failing_daemon_status_is_refused() {
    let daemon_uuid = uuid::Uuid::new_v4().to_string();
    let stub = DaemonStub::spawn(vec![(
        ADMIN_ESTATES,
        StubResponse::json(500, &daemon_estate_body(&daemon_uuid)),
    )]);
    let route = start_route(stub.base_url());

    let v = get_estates_json(route.port);
    route.api.stop();

    assert!(stub.was_requested(ADMIN_ESTATES), "the route must query the daemon");
    assert_daemon_row_refused(&v, &daemon_uuid, &route.local_uuid);
}

/// V3 defends the redirect rule. The daemon answers 302 to /redirected, and /redirected
/// serves a valid section that contains the daemon row. A proxy that follows the redirect
/// merges that row. The vector asserts only the observable answer: the row is absent.
#[test]
fn v3_daemon_redirect_is_refused() {
    let daemon_uuid = uuid::Uuid::new_v4().to_string();
    let stub = DaemonStub::spawn(vec![
        (ADMIN_ESTATES, StubResponse::redirect("/redirected")),
        (
            "/redirected",
            StubResponse::json(200, &daemon_estate_body(&daemon_uuid)),
        ),
    ]);
    let route = start_route(stub.base_url());

    let v = get_estates_json(route.port);
    route.api.stop();

    assert!(stub.was_requested(ADMIN_ESTATES), "the route must query the daemon");
    assert_daemon_row_refused(&v, &daemon_uuid, &route.local_uuid);
}
