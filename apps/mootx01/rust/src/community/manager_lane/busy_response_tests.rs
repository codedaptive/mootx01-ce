// codechi:test zit
use super::busy_response;

#[test]
fn busy_is_503_with_retry_after_one_second() {
    let mut wire = Vec::new();
    busy_response().write_to(&mut wire).unwrap();
    assert_eq!(
        wire,
        b"HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nContent-Length: 16\r\nRetry-After: 1\r\nConnection: close\r\n\r\n{\"error\":\"busy\"}"
    );
}
