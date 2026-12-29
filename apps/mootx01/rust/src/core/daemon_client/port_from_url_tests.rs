// codechi:test zut
use super::*;

#[test]
fn url_port_parsing() {
    // Loopback variants must parse correctly.
    assert_eq!(port_from_url("http://127.0.0.1:4242"), Some(4242));
    assert_eq!(port_from_url("http://127.0.0.1:4300/"), Some(4300));
    assert_eq!(port_from_url("http://localhost:4242"), Some(4242));
    assert_eq!(port_from_url("http://[::1]:4242"), Some(4242));
    // Non-HTTP schemes must be rejected.
    assert_eq!(port_from_url("https://example.com"), None);
    assert_eq!(port_from_url("nonsense"), None);
    // Non-loopback hosts must be rejected even when the URL is otherwise valid.
    // Without this gate an attacker could point the proxy at a remote server.
    assert_eq!(port_from_url("http://evil.com:4242"), None);
    assert_eq!(port_from_url("http://192.168.1.1:4242"), None);
    assert_eq!(port_from_url("http://0.0.0.0:4242"), None);
}
