// codechi:test zit
use super::super::*;

// ── Loopback guard unit cases ──────────────────────────────────────────────

#[test]
fn bl01_out_of_range_port_is_refused() {
    // Out-of-range ports must be refused, not treated as portless: :99999
    // would otherwise quietly retarget the request at the resolved daemon
    // port. Port 0 is refused because no listener can ever hold it.
    for url in [
        "http://127.0.0.1:0",
        "http://127.0.0.1:65536",
        "http://127.0.0.1:99999",
        "http://[::1]:70000",
        "http://127.0.0.1:-1",
        "http://127.0.0.1:notaport",
    ] {
        assert!(
            validate_loopback_http(url).is_none(),
            "{url} must be rejected, not silently treated as portless"
        );
    }
    // Boundary values are legal ports.
    assert_eq!(
        validate_loopback_http("http://127.0.0.1:1").unwrap().explicit_port,
        Some(1)
    );
    assert_eq!(
        validate_loopback_http("http://127.0.0.1:65535").unwrap().explicit_port,
        Some(65535)
    );
    // Absent stays portless: that is NOT an error, and the attribution path
    // depends on it.
    assert!(validate_loopback_http("http://localhost")
        .unwrap()
        .explicit_port
        .is_none());
}

#[test]
fn loopback_guard_accepts_valid_urls() {
    assert!(validate_loopback_http("http://127.0.0.1:9").is_some());
    assert!(validate_loopback_http("http://localhost:4242/x").is_some());
    assert!(validate_loopback_http("http://[::1]:4242").is_some());
    // Portless — accepted by the guard (explicit_port = None in result).
    assert!(validate_loopback_http("http://localhost").is_some());
    let portless = validate_loopback_http("http://localhost").unwrap();
    assert!(portless.explicit_port.is_none());
}

#[test]
fn loopback_guard_rejects_invalid_urls() {
    assert!(validate_loopback_http("https://127.0.0.1:4242").is_none(), "https rejected");
    assert!(validate_loopback_http("http://192.168.1.1:4242").is_none(), "LAN IP rejected");
    assert!(validate_loopback_http("http://0.0.0.0:4242").is_none(), "0.0.0.0 rejected");
    assert!(validate_loopback_http("http://evil.com:4242").is_none(), "external host rejected");
    assert!(validate_loopback_http("garbage").is_none(), "garbage rejected");
}

#[test]
fn loopback_guard_trailing_slash_stripped() {
    // Trailing slash on an explicit-port URL: path_suffix is "", endpoint
    // built with endpoint_with_port matches the slash-stripped form.
    let v = validate_loopback_http("http://127.0.0.1:4242/").unwrap();
    assert_eq!(v.endpoint_with_port(v.explicit_port.unwrap()), "http://127.0.0.1:4242");
}

#[test]
fn loopback_guard_ipv6_bracketed() {
    let v = validate_loopback_http("http://[::1]:4242").unwrap();
    assert_eq!(v.explicit_port, Some(4242));
    assert_eq!(v.endpoint_with_port(4242), "http://[::1]:4242");
}
