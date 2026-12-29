// codechi:test rit
use super::manager_lane_credential::ManagerLaneCredential;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_keys::ManagerLaneKeys;
use super::manager_lane_wire::ManagerLaneWire;

fn response(status: u16, body: &[u8], headers: Vec<(String, String)>) -> ManagerLaneHttpResponse {
    ManagerLaneHttpResponse { status, headers, body: body.to_vec() }
}

#[test]
fn requests_have_expected_bodies_and_no_origin() {
    let credential = ManagerLaneCredential { salt: vec![7; 16], iterations: 600_000, keys: ManagerLaneKeys { client_key: [1; 32], stored_key: [2; 32], server_key: [3; 32] } };
    let requests = [
        (ManagerLaneWire::setup_request(12345, "setup-code", &credential), "/manager/setup", serde_json::json!({"code":"setup-code","salt":"BwcHBwcHBwcHBwcHBwcHBw==","iterations":600000,"storedKey":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=","serverKey":"AwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwM="})),
        (ManagerLaneWire::start_request(12345, "n,,n=,r=nonce"), "/manager/auth/start", serde_json::json!({"clientFirst":"n,,n=,r=nonce"})),
        (ManagerLaneWire::finish_request(12345, "exchange", "proof"), "/manager/auth/finish", serde_json::json!({"exchange":"exchange","clientFinal":"proof"})),
        (ManagerLaneWire::ping_request(12345, "token"), "/mcp", serde_json::json!({"jsonrpc":"2.0","id":1,"method":"ping"})),
    ];
    for (request, path, body) in requests {
        assert_eq!(request.port, 12345);
        assert_eq!(request.path, path);
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&request.body).unwrap(), body);
        let header = |name: &str| request.headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str());
        assert_eq!(header("Content-Type"), Some("application/json"));
        assert_eq!(header("Connection"), Some("close"));
        assert_eq!(header("Origin"), None);
        assert_eq!(header("Authorization"), if path == "/mcp" { Some("Bearer token") } else { None });
    }
}

#[test]
fn response_parsers_validate_success_bodies() {
    assert_eq!(ManagerLaneWire::check_setup(&response(204, b"", vec![])), Ok(()));
    assert_eq!(ManagerLaneWire::parse_start(&response(200, br#"{"exchange":"e","serverFirst":"s"}"#, vec![])), Ok(("e".into(), "s".into())));
    assert_eq!(ManagerLaneWire::parse_finish(&response(200, br#"{"serverFinal":"v","token":"t","expiresIn":1800}"#, vec![])), Ok(("v".into(), "t".into())));
    assert_eq!(ManagerLaneWire::check_ping(&response(200, br#"{"jsonrpc":"2.0","result":{}}"#, vec![])), Ok(()));
    assert_eq!(ManagerLaneWire::parse_start(&response(200, br#"{"exchange":"e"}"#, vec![])), Err(ManagerLaneError::BadResponse));
    assert_eq!(ManagerLaneWire::parse_finish(&response(200, b"{}", vec![])), Err(ManagerLaneError::BadResponse));
    assert_eq!(ManagerLaneWire::check_ping(&response(200, b"{}", vec![])), Err(ManagerLaneError::BadResponse));
}

#[test]
fn refusal_maps_status_code_and_retry_after() {
    for (status, body, header, expected) in [
        (401, br#"{"error":"unauthorized"}"#.as_slice(), None, ManagerLaneError::PasswordWrong),
        (401, br#"{"error":"password_not_set"}"#.as_slice(), None, ManagerLaneError::PasswordNotSet),
        (403, br#"{"error":"setup_refused"}"#.as_slice(), None, ManagerLaneError::SetupRefused),
        (429, br#"{"error":"throttled"}"#.as_slice(), Some("30"), ManagerLaneError::Throttled { retry_after_seconds: Some(30) }),
        (503, br#"{"error":"busy"}"#.as_slice(), Some("1"), ManagerLaneError::Busy { retry_after_seconds: Some(1) }),
        (503, br#"{"error":"busy"}"#.as_slice(), Some("tomorrow"), ManagerLaneError::Busy { retry_after_seconds: None }),
        (503, br#"{"error":"unavailable"}"#.as_slice(), None, ManagerLaneError::Unavailable),
        (400, br#"{"error":"bad_request"}"#.as_slice(), None, ManagerLaneError::Refused { status: 400, code: Some("bad_request".into()) }),
        (500, b"not json".as_slice(), None, ManagerLaneError::BadResponse),
    ] {
        let headers = header.map(|h| vec![("rEtRy-AfTeR".into(), h.into())]).unwrap_or_default();
        assert_eq!(ManagerLaneWire::refusal(&response(status, body, headers)), expected);
    }
}
