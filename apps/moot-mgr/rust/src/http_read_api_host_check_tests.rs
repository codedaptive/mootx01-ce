// codechi:test zut
//! Unit tests for `is_loopback_host`, the DNS-rebinding guard.

use super::is_loopback_host;

#[test]
fn loopback_host_accepts_ipv4_loopback() {
    assert!(is_loopback_host(Some("127.0.0.1")));
    assert!(is_loopback_host(Some("127.0.0.1:8080")));
    assert!(is_loopback_host(Some("127.0.0.1:65535")));
}

#[test]
fn loopback_host_accepts_localhost_case_insensitive() {
    assert!(is_loopback_host(Some("localhost")));
    assert!(is_loopback_host(Some("LOCALHOST")));
    assert!(is_loopback_host(Some("localhost:9000")));
    assert!(is_loopback_host(Some("LOCALHOST:4242")));
    // Surrounding SP is trimmed before the match.
    assert!(is_loopback_host(Some(" localhost:9000 ")));
}

#[test]
fn loopback_host_rejects_cross_origin() {
    assert!(!is_loopback_host(Some("evil.example.com")));
    assert!(!is_loopback_host(Some("evil.example.com:8080")));
    assert!(!is_loopback_host(Some("192.168.1.5")));
    assert!(!is_loopback_host(Some("192.168.1.5:9000")));
    // DNS-rebinding spoofs: must not match because they END with loopback tokens.
    assert!(!is_loopback_host(Some("localhost.evil")));
    assert!(!is_loopback_host(Some("127.0.0.1.evil")));
    assert!(!is_loopback_host(Some("fake-localhost")));
    assert!(!is_loopback_host(Some("not-localhost")));
    // Bracketed IPv6 with junk after the bracket, or a malformed port: the suffix
    // must be empty or `:` followed by ASCII digits.
    assert!(!is_loopback_host(Some("[::1]evil")));
    assert!(!is_loopback_host(Some("[::1].evil.com")));
    assert!(!is_loopback_host(Some("[::1].x")));
    assert!(!is_loopback_host(Some("[::1]:")));
    assert!(!is_loopback_host(Some("[::1]:abc")));
    assert!(!is_loopback_host(Some("127.0.0.1:abc")));
    assert!(!is_loopback_host(Some("localhost:")));
    assert!(!is_loopback_host(Some("localhost:80x")));
    // Unbracketed IPv6 is not a loopback Host.
    assert!(!is_loopback_host(Some("::1")));
}

/// Rust twin of Swift `HeaderOWSTrimTests.loopbackHostTrimsOnlySPAndHTAB` (S-672):
/// header whitespace is SP and HTAB only, so any other whitespace stays part of the value.
#[test]
fn loopback_host_trims_only_sp_and_htab() {
    let cases: [(&str, bool); 6] = [
        ("localhost\n", false),
        ("\u{00A0}127.0.0.1", false),
        ("[::1]\u{3000}", false),
        ("\r", false),
        ("\tlocalhost:9000 ", true),
        (" 127.0.0.1\t", true),
    ];
    for (host, allowed) in cases {
        assert_eq!(is_loopback_host(Some(host)), allowed, "host {host:?}");
    }
}
