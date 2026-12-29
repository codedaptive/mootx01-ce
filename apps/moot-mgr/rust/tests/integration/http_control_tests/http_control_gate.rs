//! The HTTP control gate: the bearer token and the Origin check.

use super::support::{get, http_request, started_host, TOKEN};

// ───────────────────────── HTTP control gate (CSRF + token) ─────────────────

#[test]
fn http_control_requires_token() {
    let mut host = started_host();
    let port = host.bound_http_port();
    // No Authorization header → 401.
    let raw = "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let (status, _b) = http_request(port, raw);
    assert!(status.contains("401"), "missing token must be 401, got {status}");
    host.stop();
}

#[test]
fn http_control_rejects_cross_origin() {
    let mut host = started_host();
    let port = host.bound_http_port();
    // Cross-origin Origin → 403, BEFORE the token is even examined.
    let raw = format!(
        "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: https://evil.example\r\nAuthorization: Bearer {TOKEN}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    let (status, _b) = http_request(port, &raw);
    assert!(status.contains("403"), "cross-origin must be 403, got {status}");
    host.stop();
}

/// Loopback-prefix spoofing: `localhost.evil` DNS-resolves to 127.0.0.1 and the
/// page sends its own origin. A prefix-only check would allow this; the
/// suffix-validated check rejects it before the token is examined.
#[test]
fn http_control_rejects_loopback_prefix_spoof_origin() {
    let mut host = started_host();
    let port = host.bound_http_port();
    let raw = format!(
        "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://localhost.evil\r\nAuthorization: Bearer {TOKEN}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    let (status, _b) = http_request(port, &raw);
    assert!(status.contains("403"), "spoofed loopback origin must be 403, got {status}");
    host.stop();
}

#[test]
fn http_control_with_token_sets_monitoring() {
    let mut host = started_host();
    let port = host.bound_http_port();
    let raw = format!(
        "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {TOKEN}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    let (status, body) = http_request(port, &raw);
    assert!(status.contains("200"), "valid token must be 200, got {status}");
    assert!(body.contains("\"ok\":true"));
    // The flag is ON, visible on the read surface.
    let (_s, config) = get(port, "/api/config");
    assert!(config.contains("\"monitoringEnabled\":true"));
    host.stop();
}
