//! Gate rules beyond T1..T13: every method, the exact body cap, and the loopback-host table.

use moot_mgr::http_read_api::is_loopback_host;

use super::support::{
    assert_no_cors, bearer, exchange, loopback_host, request, started_host, BODY_CAP, CORS_HEADER, STATUS_403, STATUS_413,
    STATUS_421,
};

// ───────────── contract rules beyond T1..T13 (same listener, same gate) ─────────

/// Every method, not only GET, passes the Host gate. The contract says "for EVERY method".
/// Each method here carries a non-loopback Host on /api/server. Only the gate can produce 421
/// for all of them: a method with no route arm would otherwise answer 404.
#[test]
fn host_gate_applies_to_every_method() {
    const METHODS: [&str; 7] = ["GET", "POST", "PUT", "DELETE", "OPTIONS", "HEAD", "PATCH"];
    let host = started_host();
    let port = host.bound_http_port();
    let mut failures = Vec::new();
    for method in METHODS {
        let raw = request(method, "/api/server", &[("Host", "evil.example.com")], b"");
        let reply = exchange(port, &raw);
        if reply.status_line != STATUS_421 {
            failures.push(format!("{method}: status {:?}", reply.status_line));
        }
        if reply.header(CORS_HEADER).is_some() {
            failures.push(format!("{method}: carries {CORS_HEADER}"));
        }
    }
    assert!(failures.is_empty(), "methods not gated by Host (expected 421): {failures:?}");
}

/// Every method, not only POST, passes the Origin gate. A loopback Host and a foreign Origin
/// are sent to /api/server for each method. Only the gate can produce 403 for all of them.
#[test]
fn origin_gate_applies_to_every_method() {
    const METHODS: [&str; 7] = ["GET", "POST", "PUT", "DELETE", "OPTIONS", "HEAD", "PATCH"];
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let mut failures = Vec::new();
    for method in METHODS {
        let raw = request(
            method,
            "/api/server",
            &[("Host", host_hdr.as_str()), ("Origin", "http://evil.example.com")],
            b"",
        );
        let reply = exchange(port, &raw);
        if reply.status_line != STATUS_403 {
            failures.push(format!("{method}: status {:?}", reply.status_line));
        }
        if reply.header(CORS_HEADER).is_some() {
            failures.push(format!("{method}: carries {CORS_HEADER}"));
        }
    }
    assert!(failures.is_empty(), "methods not gated by Origin (expected 403): {failures:?}");
}

/// The cap is "above 64 KiB -> 413", so a declared length of exactly 65536 is not refused on
/// size. The request routes to the retention verb, which refuses the spaces body on its own
/// terms. The assertion is only that the reply is not 413.
#[test]
fn declared_length_at_exactly_the_cap_is_not_refused_as_too_large() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_hdr = loopback_host(port);
    let auth = bearer();
    let body = vec![b' '; BODY_CAP];
    let declared = BODY_CAP.to_string();
    let raw = request(
        "POST",
        "/api/control/retention",
        &[
            ("Host", host_hdr.as_str()),
            ("Authorization", auth.as_str()),
            ("Content-Type", "application/json"),
            ("Content-Length", declared.as_str()),
        ],
        &body,
    );
    let reply = exchange(port, &raw);
    assert_ne!(reply.status_line, STATUS_413, "a 65536-byte declared body is at the cap, not above it");
    assert!(!reply.body_text().contains("payload_too_large"), "at-cap body must not be refused as too large");
    assert_no_cors("cap-boundary", &reply);
}

// ───────────────────────── loopback-host predicate table ────────────────────────

/// The loopback-host predicate, row by row. `None` is an absent Host header. Every row is
/// checked and every mismatch is reported together, so one run shows the whole gap.
///
/// Accepted: the absent and empty cases, the IPv4 and IPv6 literals with a valid port, the
/// case-insensitive localhost, and trimming SP/HTAB. Refused: any host name other than the three
/// loopback names, any suffix after the host other than nothing or `:` and ASCII digits, and
/// the unbracketed `::1`. That covers the suffix-spoof forms `[::1]evil`, `[::1].evil.com`,
/// `[::1].x`, `[::1]:`, `[::1]:abc`, `127.0.0.1:abc`, `localhost:` and `localhost:80x`.
#[test]
fn loopback_host_predicate_matches_contract_table() {
    let rows: &[(Option<&str>, bool)] = &[
        (None, true),
        (Some(""), true),
        (Some("   "), true),
        (Some("127.0.0.1"), true),
        (Some("127.0.0.1:8080"), true),
        (Some("localhost"), true),
        (Some("LOCALHOST"), true),
        (Some("LocalHost:9000"), true),
        (Some("[::1]"), true),
        (Some("[::1]:8080"), true),
        (Some("[::1]:65535"), true),
        (Some(" localhost:9000 "), true),
        (Some("evil.example.com"), false),
        (Some("evil.example.com:80"), false),
        (Some("192.168.1.5"), false),
        (Some("192.168.1.5:9000"), false),
        (Some("localhost.evil"), false),
        (Some("127.0.0.1.evil"), false),
        (Some("[::1]evil"), false),
        (Some("[::1].evil.com"), false),
        (Some("[::1].x"), false),
        (Some("[::1]:"), false),
        (Some("[::1]:abc"), false),
        (Some("127.0.0.1:abc"), false),
        (Some("localhost:"), false),
        (Some("localhost:80x"), false),
        (Some("::1"), false),
    ];
    let mismatches: Vec<String> = rows
        .iter()
        .filter_map(|(host, want)| {
            let got = is_loopback_host(*host);
            (got != *want).then(|| format!("{host:?}: got {got}, want {want}"))
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "{} of {} predicate rows disagree with the contract:\n{}",
        mismatches.len(),
        rows.len(),
        mismatches.join("\n")
    );
}
