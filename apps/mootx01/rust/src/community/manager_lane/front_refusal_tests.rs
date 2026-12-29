// codechi:test zit
use super::front_refusal;
use super::super::lane_http_request::LaneHttpRequest;
use std::collections::BTreeMap;

fn request(headers: &[(&str, &str)], truncated: bool) -> LaneHttpRequest {
    LaneHttpRequest {
        method: "POST".into(),
        path: "/any".into(),
        headers: headers.iter().map(|(name, value)| ((*name).into(), (*value).into())).collect::<BTreeMap<_, _>>(),
        body: Vec::new(),
        truncated,
    }
}

fn refusal(request: &LaneHttpRequest) -> Option<(u16, String)> {
    front_refusal(request).map(|response| (response.status, String::from_utf8(response.body).unwrap()))
}

#[test]
fn origin_is_refused_first() {
    let req = request(&[("origin", "https://example.test"), ("host", "evil.example")], true);
    assert_eq!(refusal(&req), Some((403, r#"{"error":"forbidden_origin"}"#.into())));
}

#[test]
fn non_loopback_host_is_refused_before_truncation() {
    let req = request(&[("host", "evil.example")], true);
    assert_eq!(refusal(&req), Some((421, r#"{"error":"misdirected_request"}"#.into())));
}

#[test]
fn truncated_body_is_413() {
    assert_eq!(refusal(&request(&[("host", "127.0.0.1:4242")], true)), Some((413, r#"{"error":"payload_too_large"}"#.into())));
}

#[test]
fn loopback_or_absent_host_untruncated_passes() {
    assert_eq!(refusal(&request(&[("host", "localhost")], false)), None);
    assert_eq!(refusal(&request(&[], false)), None);
}
