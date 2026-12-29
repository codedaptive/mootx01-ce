// codechi:test zut
use super::support::*;

// ── Portless --http endpoint attribution ─────────────────────────────

#[test]
fn f2_portless_endpoint_attribution() {
    // Portless URLs carry the resolved port in the endpoint.
    assert_eq!(portless_endpoint_attr("http://localhost/", 4242), "http://localhost:4242");
    assert_eq!(portless_endpoint_attr("http://[::1]/", 4242), "http://[::1]:4242");
    // Portless with a non-root path: resolved port inserted, trailing slash stripped.
    assert_eq!(portless_endpoint_attr("http://[::1]/x/", 4242), "http://[::1]:4242/x");
    // Explicit-port URL: endpoint is the URL as given minus trailing slash,
    // regardless of the injected resolved port (explicit port wins).
    assert_eq!(portless_endpoint_attr("http://127.0.0.1:9/", 9999), "http://127.0.0.1:9");
}
