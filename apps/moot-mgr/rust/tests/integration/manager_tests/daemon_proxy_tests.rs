use crate::common;
use crate::common::daemon_stub::{DaemonStub, StubResponse, LATTICE_BODY};
use crate::serial;

use super::support::started_manager_with_daemon_base;

// ─────────────────────── lexicon + lattice payloads ───────────────────────

#[test]
fn lattice_payload_degrades_when_daemon_unreachable() {
    // The daemon base is a closed port, so the proxy connect fails at once and
    // lattice_payload returns the degraded state: empty addresses, pending=true.
    let m = started_manager_with_daemon_base(Some(common::closed_loopback_daemon_base()));
    let snap = m.lattice_payload();
    assert!(snap.pending, "closed daemon base must degrade to pending=true");
    assert!(snap.addresses.is_empty(), "degraded state must have empty addresses");
}

// ──────────────────────── daemon proxy parse-path tests ───────────────────
//
// Point the public proxy helpers in src/manager/ (proxy_lattice_snapshot.rs,
// proxy_admin_estates.rs) at a stub daemon or a closed port,
// so the decode and degrade paths run without a live daemon.

#[test]
fn proxy_lattice_degrades_on_closed_port() {
    let base = common::closed_loopback_daemon_base();
    let snap = moot_mgr::manager::proxy_lattice_snapshot(Some(base.as_str()));

    assert!(snap.pending, "closed port must degrade to pending=true");
    assert!(snap.addresses.is_empty(), "degraded state must have empty addresses");
}

#[test]
fn proxy_admin_estates_parse_valid_daemon_response() {
    // A stub daemon answers /api/admin/estates with one sample hosted row.
    let stub = DaemonStub::spawn(vec![(
        "/api/admin/estates",
        StubResponse::json(
            200,
            r#"{"hosted":[{"estateUUID":"dead-beef","estateName":"dead-beef","kind":"GLK","backend":"SQLite","mountState":"mounted"}]}"#,
        ),
    )]);
    let base = stub.base_url();
    let result = moot_mgr::manager::proxy_admin_estates(Some(base.as_str()));

    assert!(stub.was_requested("/api/admin/estates"), "the proxy must query /api/admin/estates");
    let payload = result.expect("valid daemon response must decode to Some");
    assert_eq!(payload.hosted.len(), 1);
    assert_eq!(payload.hosted[0].estate_uuid, "dead-beef");
    assert_eq!(payload.hosted[0].kind, "GLK");
    assert_eq!(payload.hosted[0].backend, "SQLite");
    assert_eq!(payload.hosted[0].mount_state, "mounted");
}

#[test]
fn proxy_admin_estates_returns_none_on_closed_port() {
    let base = common::closed_loopback_daemon_base();
    let result = moot_mgr::manager::proxy_admin_estates(Some(base.as_str()));

    assert!(result.is_none(), "closed port must degrade to None");
}

// ───────── daemon base given but unparseable: refused, never the environment ─────────

/// A `Some` daemon base that is not an http://host:port URL answers the degraded state
/// and does not fall back to the environment. ARIA_MCP_API_BASE points at a stub that
/// answers both routes with 200 and valid bodies, so a fall-back would return data and
/// fail the assertions. The stub must see no request at all.
#[test]
fn unparseable_daemon_base_does_not_fall_back_to_environment() {
    let stub = DaemonStub::spawn(vec![
        ("/api/admin/estates", StubResponse::json(200, r#"{"hosted":[]}"#)),
        ("/api/lattice", StubResponse::json(200, LATTICE_BODY)),
    ]);
    let _daemon = serial::DaemonBase::pointing_at(&stub.base_url());

    let admin = moot_mgr::manager::proxy_admin_estates(Some("not-a-url"));
    let lattice = moot_mgr::manager::proxy_lattice_snapshot(Some("not-a-url"));

    assert!(admin.is_none(), "an unparseable daemon base must answer None for the admin proxy");
    assert!(lattice.pending, "an unparseable daemon base must answer pending for the lattice proxy");
    assert!(lattice.addresses.is_empty(), "the degraded lattice answer has no addresses");
    assert!(
        stub.requested_paths().is_empty(),
        "no request may reach the environment's daemon; the stub saw {:?}",
        stub.requested_paths()
    );
}
