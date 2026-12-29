//! Method and Origin guards: a method other than POST or GET is 405, an
//! unknown GET path is 404, and only a loopback Origin is admitted.

use super::support::{make_dispatcher, round_trip, round_trip_with_origin};

#[test]
fn http_non_post_non_get_returns_405() {
    // PUT (and other non-GET, non-POST methods) must be rejected with 405.
    // GET routes to the side-channel endpoints, so this test uses PUT to verify
    // the POST-only guard.
    let (status, _) = round_trip("PUT", "");
    assert_eq!(status, 405);
}

#[test]
fn http_get_unknown_path_returns_404() {
    // GET to a path that is not one of the three side-channel endpoints
    // (/api/graph, /api/lattice, /api/admin/estates) must return 404.
    // The round_trip helper requests path "/", which is not registered.
    let (status, _) = round_trip("GET", "");
    assert_eq!(status, 404);
}

#[test]
fn http_cross_origin_is_rejected() {
    let (status, _) = round_trip_with_origin(
        &make_dispatcher(),
        "POST",
        r#"{"jsonrpc":"2.0","id":9,"method":"tools/list"}"#,
        Some("http://evil.example.com"),
    );
    assert_eq!(status, 403);
}

/// Loopback-prefix spoofing: attacker registers `localhost.evil` (or
/// `127.0.0.1.evil`) as a domain DNS-resolving to 127.0.0.1. A prefix-only
/// check would allow these; the suffix-validated check rejects them.
#[test]
fn http_loopback_prefix_spoof_origin_is_rejected() {
    // Each request still gets its own socket; rejected origins never reach estate dispatch.
    let dispatcher = make_dispatcher();
    for origin in [
        "http://localhost.evil",
        "https://localhost.attacker.test",
        "http://127.0.0.1.evil",
        "http://[::1].evil",
        "http://localhost@evil.example",
    ] {
        let (status, _) = round_trip_with_origin(
            &dispatcher,
            "POST",
            r#"{"jsonrpc":"2.0","id":9,"method":"tools/list"}"#,
            Some(origin),
        );
        assert_eq!(status, 403, "spoofed origin {origin} must be rejected");
    }
}

#[test]
fn http_loopback_origin_is_allowed() {
    let (status, _) = round_trip_with_origin(
        &make_dispatcher(),
        "POST",
        r#"{"jsonrpc":"2.0","id":10,"method":"tools/list"}"#,
        Some("http://127.0.0.1:4242"),
    );
    assert_eq!(status, 200);
}
