// codechi:test zut
use super::LaneHttpResponse;
use std::collections::BTreeMap;

#[test]
fn writes_204_exact_bytes() {
    let response = LaneHttpResponse { status: 204, headers: BTreeMap::new(), body: vec![] };
    let mut wire = Vec::new();
    response.write_to(&mut wire).unwrap();
    assert_eq!(wire, b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
}

#[test]
fn writes_json_200_exact_bytes() {
    let response = LaneHttpResponse { status: 200, headers: BTreeMap::from([("Content-Type".into(), "application/json".into())]), body: b"{\"ok\":true}".to_vec() };
    let mut wire = Vec::new();
    response.write_to(&mut wire).unwrap();
    assert_eq!(wire, b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}");
}

#[test]
fn writes_429_with_retry_after_exact_bytes() {
    let response = LaneHttpResponse { status: 429, headers: BTreeMap::from([("Content-Type".into(), "application/json".into()), ("Retry-After".into(), "37".into())]), body: b"{\"error\":\"throttled\"}".to_vec() };
    let mut wire = Vec::new();
    response.write_to(&mut wire).unwrap();
    assert_eq!(wire, b"HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\nContent-Length: 21\r\nRetry-After: 37\r\nConnection: close\r\n\r\n{\"error\":\"throttled\"}");
}
