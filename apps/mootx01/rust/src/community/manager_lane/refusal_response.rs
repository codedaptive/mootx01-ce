//! `refusal_response`: the HTTP answer for each manager lane gate refusal.

use super::lane_http_response::LaneHttpResponse;
use super::manager_lane_refusal::ManagerLaneRefusal;

/// The JSON error answer for `refusal`. A store failure reaches here as
/// `Unavailable` (503); a lockout is 429 with `Retry-After` in seconds.
pub(super) fn refusal_response(refusal: ManagerLaneRefusal) -> LaneHttpResponse {
    match refusal {
        ManagerLaneRefusal::ExchangeMalformed => LaneHttpResponse::error(400, "bad_request"),
        ManagerLaneRefusal::PasswordNotSet => LaneHttpResponse::error(401, "password_not_set"),
        ManagerLaneRefusal::ExchangeInvalid => LaneHttpResponse::error(401, "exchange_invalid"),
        ManagerLaneRefusal::ProofWrong => LaneHttpResponse::error(401, "unauthorized"),
        ManagerLaneRefusal::TokenMissing => LaneHttpResponse::error(401, "token_required"),
        ManagerLaneRefusal::TokenInvalid => LaneHttpResponse::error(401, "token_invalid"),
        ManagerLaneRefusal::NoSetupWindow | ManagerLaneRefusal::SetupCodeWrong => {
            LaneHttpResponse::error(403, "setup_refused")
        }
        ManagerLaneRefusal::VerifierMalformed => LaneHttpResponse::error(400, "bad_verifier"),
        ManagerLaneRefusal::Throttled { retry_after_seconds } => {
            let mut response = LaneHttpResponse::error(429, "throttled");
            response.headers.insert("Retry-After".into(), retry_after_seconds.to_string());
            response
        }
        ManagerLaneRefusal::Unavailable => LaneHttpResponse::error(503, "unavailable"),
    }
}

#[cfg(test)] #[path = "refusal_response_tests.rs"] mod tests;
