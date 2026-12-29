// codechi:test zut
use super::refusal_response;
use super::super::manager_lane_refusal::ManagerLaneRefusal as R;

#[test]
fn refusal_maps_to_wire_error() {
    for (refusal, status, code, retry) in [
        (R::ExchangeMalformed, 400, "bad_request", None),
        (R::PasswordNotSet, 401, "password_not_set", None),
        (R::ExchangeInvalid, 401, "exchange_invalid", None),
        (R::ProofWrong, 401, "unauthorized", None),
        (R::TokenMissing, 401, "token_required", None),
        (R::TokenInvalid, 401, "token_invalid", None),
        (R::NoSetupWindow, 403, "setup_refused", None),
        (R::SetupCodeWrong, 403, "setup_refused", None),
        (R::VerifierMalformed, 400, "bad_verifier", None),
        (R::Throttled { retry_after_seconds: 37 }, 429, "throttled", Some("37")),
        (R::Unavailable, 503, "unavailable", None),
    ] {
        let response = refusal_response(refusal);
        assert_eq!(response.status, status);
        assert_eq!(response.body, format!("{{\"error\":\"{code}\"}}").as_bytes());
        assert_eq!(response.headers.get("Content-Type").map(String::as_str), Some("application/json"));
        assert_eq!(response.headers.get("Retry-After").map(String::as_str), retry);
    }
}
