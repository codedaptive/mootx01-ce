//! Contract rows for the bearer token, UDS verb refusals and the lexicon route.

use super::support::{http_request, http_request_with_headers, started_host, started_uds_host, uds_control};

/// A wrong full-length bearer token is refused (MOOT_MGR_SPEC:1179-1184).
#[test]
fn http_control_rejects_a_wrong_token() {
    let mut host = started_host();
    let raw = "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer wrong-token-012345678\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let (status, _) = http_request(host.bound_http_port(), raw);
    assert_eq!(status.split_whitespace().nth(1), Some("401"));
    host.stop();
}

/// A short presented bearer token is refused (MOOT_MGR_SPEC:1179-1184).
#[test]
fn http_control_rejects_a_short_presented_token() {
    let mut host = started_host();
    let raw = "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer short\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let (status, _) = http_request(host.bound_http_port(), raw);
    assert_eq!(status.split_whitespace().nth(1), Some("401"));
    host.stop();
}

/// Non-positive retention values are refused over UDS (MOOT_MGR_SPEC:1200).
#[test]
fn uds_retention_verb_rejects_non_positive_seconds() {
    let (mut host, socket) = started_uds_host();
    for seconds in [0, -5] {
        let reply = uds_control(&socket, &format!("/api/control/retention\t{{\"seconds\":{seconds}}}"));
        let value: serde_json::Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(value["ok"], false);
        assert_eq!(value["detail"], "invalid retention seconds");
    }
    host.stop();
}

/// Malformed admin JSON returns a parse-error detail over UDS (MOOT_MGR_SPEC:1206).
#[test]
fn malformed_admin_body_over_uds_names_the_parse_error() {
    let (mut host, socket) = started_uds_host();
    let reply = uds_control(&socket, "/api/control/estate/provision\t{");
    let value: serde_json::Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(value["ok"], false);
    assert!(value["detail"].as_str().unwrap().starts_with("malformed admin request body: "));
    host.stop();
}

/// An unknown lifecycle target returns its exact detail over UDS (MOOT_MGR_INTERFACE:411-413).
#[test]
fn lifecycle_unknown_estate_detail_text() {
    let (mut host, socket) = started_uds_host();
    let uuid = uuid::Uuid::new_v4().to_string();
    let reply = uds_control(&socket, &format!("/api/control/estate/quiesce\t{{\"estateUUID\":\"{uuid}\"}}"));
    let value: serde_json::Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(value["ok"], false);
    assert_eq!(value["detail"], format!("unknown estate '{uuid}'"));
    host.stop();
}

/// The lexicon response has vocabulary arrays and sorted acceptance lists (MOOT_MGR_SPEC:868).
#[test]
fn lexicon_endpoint_serves_sorted_acceptance() {
    let mut host = started_host();
    let (status, headers, body) = http_request_with_headers(host.bound_http_port(), "GET /api/lexicon HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    assert_eq!(status.split_whitespace().nth(1), Some("200"));
    assert!(headers.get("content-type").unwrap().starts_with("application/json"));
    let value: serde_json::Value = serde_json::from_str(&body).unwrap();
    for key in ["nouns", "verbs", "adjectives"] {
        assert!(value[key].is_array(), "{key} must be an array");
    }
    let acceptance = value["acceptance"].as_object().unwrap();
    // At least one list must hold two or more verbs, or the sort check proves nothing.
    assert!(
        acceptance.values().any(|verbs| verbs.as_array().is_some_and(|l| l.len() >= 2)),
        "some noun must accept two or more verbs for the order to be checked"
    );
    for (noun, verbs) in acceptance {
        let list = verbs.as_array().unwrap();
        let strings: Vec<&str> = list.iter().map(|v| v.as_str().unwrap()).collect();
        assert!(strings.windows(2).all(|pair| pair[0] <= pair[1]), "unsorted acceptance for {noun}");
    }
    host.stop();
}
