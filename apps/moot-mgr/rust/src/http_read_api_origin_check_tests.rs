// codechi:test zut
//! Unit tests for `is_origin_allowed`, the Origin-header CSRF guard.

use super::is_origin_allowed;

/// Rust twin of Swift `HTTPAuthHelperTests.originAllowList` and
/// `HTTPRequestGateTests.originPredicateRefusals`.
#[test]
fn origin_predicate_keeps_its_accept_set() {
    let cases: [(Option<&str>, bool); 12] = [
        (None, true),
        (Some(""), true),
        (Some("http://127.0.0.1:8080"), true),
        (Some("http://localhost:9000"), true),
        (Some("http://[::1]:1234"), true),
        (Some("http://evil.example.com"), false),
        (Some("http://localhost.evil"), false),
        (Some("http://127.0.0.1.evil"), false),
        (Some("http://[::1].evil"), false),
        (Some("http://localhost@evil.example"), false),
        (Some("null"), false),
        (Some("http://127.0.0.1/path"), false),
    ];
    for (origin, allowed) in cases {
        assert_eq!(is_origin_allowed(origin), allowed, "origin {origin:?}");
    }
}

/// Rust twin of Swift `HeaderOWSTrimTests.originPredicateTrimsOnlySPAndHTAB` (S-672):
/// header whitespace is SP and HTAB only, so any other whitespace stays part of the value.
#[test]
fn origin_predicate_trims_only_sp_and_htab() {
    let cases: [(&str, bool); 9] = [
        ("http://127.0.0.1:8080\n", false),
        ("\r\nhttp://localhost", false),
        ("\u{00A0}http://localhost:9000", false),
        ("http://[::1]\u{2028}", false),
        ("\u{3000}http://127.0.0.1", false),
        ("\n", false),
        (" http://localhost:9000\t", true),
        ("\thttp://127.0.0.1 ", true),
        (" \t ", true),
    ];
    for (origin, allowed) in cases {
        assert_eq!(is_origin_allowed(Some(origin)), allowed, "origin {origin:?}");
    }
}
