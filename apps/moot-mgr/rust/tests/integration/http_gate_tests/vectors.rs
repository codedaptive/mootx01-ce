//! End-to-end vectors T1..T13: the Host, Origin and body gates on a real listener.
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use super::support::{
    assert_no_cors, assert_refused, bearer, exchange, loopback_host, loopback_origin, request, started_host, BODY_403,
    BODY_413, BODY_421, STATUS_200, STATUS_403, STATUS_413, STATUS_421,
};

// ───────────── vectors T1..T13 (real listener, raw socket, both gates) ──────────

/// T1. A GET with a non-loopback Host is refused 421 before routing, so no route answers it.
#[test]
fn t01_get_api_server_with_evil_host_is_421() {
    let host = started_host();
    let raw = request("GET", "/api/server", &[("Host", "evil.example.com")], b"");
    let reply = exchange(host.bound_http_port(), &raw);
    assert_refused("T1", &reply, STATUS_421, BODY_421);
}

/// T2. A valid token and a loopback Origin do not excuse a non-loopback Host on a control
/// POST. The Host gate refuses 421 before routing, so the verb is not applied.
#[test]
fn t02_control_post_with_evil_host_is_421_despite_token_and_loopback_origin() {
    let host = started_host();
    let port = host.bound_http_port();
    let origin = loopback_origin(port);
    let auth = bearer();
    let raw = request(
        "POST",
        "/api/control/monitoring/on",
        &[
            ("Host", "evil.example.com"),
            ("Origin", origin.as_str()),
            ("Authorization", auth.as_str()),
            ("Content-Length", "0"),
        ],
        b"",
    );
    let reply = exchange(port, &raw);
    assert_refused("T2", &reply, STATUS_421, BODY_421);
}

/// T3. A PUT with a non-loopback Host is refused 421, not 404. The gate runs before routing,
/// and the router has no PUT arm, so without the gate the request would reach not-found.
#[test]
fn t03_put_with_evil_host_is_421_not_404() {
    let host = started_host();
    let raw = request("PUT", "/anything", &[("Host", "evil.example.com")], b"");
    let reply = exchange(host.bound_http_port(), &raw);
    assert_refused("T3", &reply, STATUS_421, BODY_421);
}

/// T4. A GET with a loopback Host and a foreign Origin is refused 403 before routing, so a
/// read is not served to a foreign origin.
#[test]
fn t04_get_api_server_with_evil_origin_is_403() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let raw = request(
        "GET",
        "/api/server",
        &[("Host", host_hdr.as_str()), ("Origin", "http://evil.example.com")],
        b"",
    );
    let reply = exchange(port, &raw);
    assert_refused("T4", &reply, STATUS_403, BODY_403);
}

/// T5. The static dashboard page is covered by the Origin gate too. A GET of `/` with a
/// foreign Origin is refused 403, the same as an API read.
#[test]
fn t05_static_root_with_evil_origin_is_403() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let raw = request(
        "GET",
        "/",
        &[("Host", host_hdr.as_str()), ("Origin", "http://evil.example.com")],
        b"",
    );
    let reply = exchange(port, &raw);
    assert_refused("T5", &reply, STATUS_403, BODY_403);
}

/// T6. A control POST with a foreign Origin is refused 403. No token is sent, so the 403 can
/// only come from the Origin check, which the gate runs before routing and before the token
/// check.
#[test]
fn t06_control_post_with_evil_origin_is_403() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let raw = request(
        "POST",
        "/api/control/monitoring/on",
        &[
            ("Host", host_hdr.as_str()),
            ("Origin", "http://evil.example.com"),
            ("Content-Length", "0"),
        ],
        b"",
    );
    let reply = exchange(port, &raw);
    assert_refused("T6", &reply, STATUS_403, BODY_403);
}

/// T7. An unknown POST path with a foreign Origin is refused 403, not 404. The Origin gate runs
/// before routing, so an unknown path does not show itself as 404 to a foreign origin.
#[test]
fn t07_unknown_post_with_evil_origin_is_403_not_404() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let raw = request(
        "POST",
        "/api/nope",
        &[
            ("Host", host_hdr.as_str()),
            ("Origin", "http://evil.example.com"),
            ("Content-Length", "0"),
        ],
        b"",
    );
    let reply = exchange(port, &raw);
    assert_refused("T7", &reply, STATUS_403, BODY_403);
}

/// T8. A bracketed-IPv6 prefix followed by junk is not a loopback Host. After `[::1]` the
/// suffix must be empty or `:` and digits, so `[::1]evil` is refused 421 before routing.
#[test]
fn t08_get_with_ipv6_prefix_spoof_host_is_421() {
    let host = started_host();
    let raw = request("GET", "/api/server", &[("Host", "[::1]evil")], b"");
    let reply = exchange(host.bound_http_port(), &raw);
    assert_refused("T8", &reply, STATUS_421, BODY_421);
}

/// T9. A declared body longer than the bytes received is refused 413, not routed. The client
/// declares 10 bytes, sends 4, then half-closes. The retention verb never runs on the short body.
#[test]
fn t09_truncated_body_is_413_not_routed() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let auth = bearer();
    let raw = request(
        "POST",
        "/api/control/retention",
        &[
            ("Host", host_hdr.as_str()),
            ("Authorization", auth.as_str()),
            ("Content-Type", "application/json"),
            ("Content-Length", "10"),
        ],
        br#"{"se"#, // 4 bytes of a 10-byte declared body
    );
    let reply = exchange(port, &raw);
    assert_refused("T9", &reply, STATUS_413, BODY_413);
}

/// T10. A declared body above the 64 KiB cap is refused 413 even when every declared byte
/// arrives. The read stops at the cap and the gate refuses on the declared length, so the
/// 70000-byte body is never routed.
///
/// Flakiness note: the server refuses on the declared length, then drains the unread body
/// (`drain_unread`) before it closes, so unread bytes do not turn the close into a reset that
/// discards the 413. The assertion stays strict: if a reset still beats the response bytes,
/// `exchange` fails this test, on purpose. Record a flake here if one is ever observed.
#[test]
fn t10_declared_body_over_64_kib_is_413_even_when_fully_sent() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let auth = bearer();
    let body = vec![b' '; 70_000];
    let raw = request(
        "POST",
        "/api/control/retention",
        &[
            ("Host", host_hdr.as_str()),
            ("Authorization", auth.as_str()),
            ("Content-Type", "application/json"),
            ("Content-Length", "70000"),
        ],
        &body,
    );
    let reply = exchange(port, &raw);
    assert_refused("T10", &reply, STATUS_413, BODY_413);
}

/// T11. Order pin: a non-loopback Host outranks both a foreign Origin and a truncated body.
/// The Host check runs before the Origin and body checks, so the reply is 421 and not 403 or 413.
#[test]
fn t11_evil_host_outranks_evil_origin_and_truncated_body() {
    let host = started_host();
    let port = host.bound_http_port();
    let auth = bearer();
    let raw = request(
        "POST",
        "/api/control/retention",
        &[
            ("Host", "evil.example.com"),
            ("Origin", "http://evil.example.com"),
            ("Authorization", auth.as_str()),
            ("Content-Length", "10"),
        ],
        br#"{"se"#,
    );
    let reply = exchange(port, &raw);
    assert_refused("T11", &reply, STATUS_421, BODY_421);
}

/// T12. Order pin: a foreign Origin outranks a truncated body. With a loopback Host, the
/// Origin check runs before the body check, so the reply is 403 and not 413. The gate applies
/// this order to every method and route, because it runs before routing.
#[test]
fn t12_evil_origin_outranks_truncated_body() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let auth = bearer();
    let raw = request(
        "POST",
        "/api/control/retention",
        &[
            ("Host", host_hdr.as_str()),
            ("Origin", "http://evil.example.com"),
            ("Authorization", auth.as_str()),
            ("Content-Length", "10"),
        ],
        br#"{"se"#,
    );
    let reply = exchange(port, &raw);
    assert_refused("T12", &reply, STATUS_403, BODY_403);
}

/// T13. The positive control: a loopback Host and a loopback Origin pass the gate and are
/// served 200. The response carries no CORS header.
#[test]
fn t13_loopback_host_and_origin_are_served_200_without_cors() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let origin = loopback_origin(port);
    let raw = request(
        "GET",
        "/api/server",
        &[("Host", host_hdr.as_str()), ("Origin", origin.as_str())],
        b"",
    );
    let reply = exchange(port, &raw);
    assert_eq!(reply.status_line, STATUS_200, "T13: status line");
    assert!(
        reply.body_text().starts_with('{'),
        "T13: body must be a JSON object, got {:?}",
        reply.body_text()
    );
    assert_no_cors("T13", &reply);
}
