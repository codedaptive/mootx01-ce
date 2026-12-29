//! Read endpoints: JSON replies, the estates admin section, the daemon-proxied routes and sorted keys.

use moot_mgr::resident_host::ResidentHost;

use super::support::{get, started_host, started_host_with_daemon};
use crate::common::daemon_stub::{DaemonStub, StubResponse, LATTICE_BODY};
use crate::{common, serial};

// ───────────────────────────── read endpoints ──────────────────────────────

#[test]
fn read_endpoints_return_json() {
    // The daemon base is a closed port, so /api/estates proxies to nothing.
    let mut host = started_host_with_daemon(Some(common::closed_loopback_daemon_base()));
    let port = host.bound_http_port();
    for path in ["/api/server", "/api/estates", "/api/config", "/api/events", "/api/graph", "/api/topology/estates"] {
        let (status, body) = get(port, path);
        assert!(status.contains("200"), "{path} → {status}");
        assert!(body.starts_with('{'), "{path} body is JSON object");
    }
    host.stop();
}

#[test]
fn estates_endpoint_merges_host_admin_section() {
    // The daemon base is a closed port, so the daemon section contributes no rows.
    let mut host = started_host_with_daemon(Some(common::closed_loopback_daemon_base()));
    let port = host.bound_http_port();
    // HttpReadApi unions the local EstateAdmin payload with the daemon section.
    // With nothing locally provisioned the admin section is still present, so this
    // checks the envelope. Daemon rows are covered by estates_route_union_tests.rs.
    let (status, body) = get(port, "/api/estates");
    assert!(status.contains("200"));
    assert!(body.contains("\"admin\""));
    assert!(body.contains("\"hosted\""));
    host.stop();
}

/// The daemon routes the host's two proxied read routes query, answered 200.
fn proxied_routes() -> Vec<(&'static str, StubResponse)> {
    vec![
        ("/api/admin/estates", StubResponse::json(200, r#"{"hosted":[]}"#)),
        ("/api/lattice", StubResponse::json(200, LATTICE_BODY)),
    ]
}

/// GET /api/estates and GET /api/lattice on `host`; assert both answer 200 and both
/// reached `stub`. Stops the host.
fn assert_proxied_routes_reach(host: &mut ResidentHost, stub: &DaemonStub) {
    let port = host.bound_http_port();
    let (estates_status, _) = get(port, "/api/estates");
    let (lattice_status, _) = get(port, "/api/lattice");
    host.stop();

    // The status code is the second token of "HTTP/1.1 <code> <reason>". `contains("200")`
    // would also accept "2000" or a "200" inside the reason phrase, so compare the token.
    assert_eq!(
        estates_status.split_whitespace().nth(1),
        Some("200"),
        "/api/estates → {estates_status}"
    );
    assert_eq!(
        lattice_status.split_whitespace().nth(1),
        Some("200"),
        "/api/lattice → {lattice_status}"
    );
    assert!(
        stub.was_requested("/api/admin/estates"),
        "GET /api/estates must query the daemon base; daemon saw {:?}",
        stub.requested_paths()
    );
    assert!(
        stub.was_requested("/api/lattice"),
        "GET /api/lattice must query the daemon base; daemon saw {:?}",
        stub.requested_paths()
    );
}

/// The daemon_base None rule: the host reads its daemon base from the environment.
/// `DaemonBase` points ARIA_MCP_API_BASE at the stub under the serial lock, and the
/// host is built with no daemon base. The stub is the only daemon that can answer.
///
/// Rust-only: this test has no Swift twin. Rust resolves the base per call
/// (env, then daemon.port, then the default; src/daemon_client/resolved_addr.rs:12-24). Swift resolves
/// ARIA_MCP_API_BASE once at manager init (MootManager.swift:139-144), and the Swift
/// suite does not mutate process environment (EstatesRouteUnionTests.swift:15). That
/// difference is BUG-3, so the pair cannot share a name.
#[test]
fn proxied_routes_reach_environment_daemon_base() {
    let stub = DaemonStub::spawn(proxied_routes());
    let _daemon = serial::DaemonBase::pointing_at(&stub.base_url());
    let mut host = started_host();
    assert_proxied_routes_reach(&mut host, &stub);
}

/// The daemon_base Some rule, field-based: the host's config names the stub, so its
/// proxies reach the stub without ARIA_MCP_API_BASE. This test takes no serial lock.
/// Swift twin: `proxiedRoutesReachDaemonBaseField` (EstatesRouteUnionTests.swift).
#[test]
fn proxied_routes_reach_daemon_base_field() {
    let stub = DaemonStub::spawn(proxied_routes());
    let mut host = started_host_with_daemon(Some(stub.base_url()));
    assert_proxied_routes_reach(&mut host, &stub);
}

#[test]
fn json_keys_are_sorted() {
    let mut host = started_host();
    let port = host.bound_http_port();
    let (_s, body) = get(port, "/api/config");
    // sorted-keys output: monitoringEnabled < retentionCutoff < retentionSeconds < topologyDefaultView.
    let mon = body.find("monitoringEnabled").unwrap();
    let cut = body.find("retentionCutoff").unwrap();
    let secs = body.find("retentionSeconds").unwrap();
    let view = body.find("topologyDefaultView").unwrap();
    assert!(mon < cut && cut < secs && secs < view, "object keys must be lexicographically sorted");
    host.stop();
}
