//! The manager lane's refusal table (MOOTX01_CLI_INTERFACE §5.6): `ManagerLaneWire::refusal`.

use serde::Deserialize;

use super::decode_json_object::decode_json_object;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_wire::ManagerLaneWire;

#[derive(Deserialize)]
struct ErrorReply {
    error: Option<String>,
}

impl ManagerLaneWire {
    /// Map a non-success answer on its status and JSON `error` code. A body that is not a
    /// JSON object, or whose `error` is not a string, is `BadResponse`.
    pub(crate) fn refusal(response: &ManagerLaneHttpResponse) -> ManagerLaneError {
        let Some(reply) = decode_json_object::<ErrorReply>(&response.body) else {
            return ManagerLaneError::BadResponse;
        };
        match (response.status, reply.error.as_deref()) {
            (401, Some("unauthorized")) => ManagerLaneError::PasswordWrong,
            (401, Some("password_not_set")) => ManagerLaneError::PasswordNotSet,
            (403, Some("setup_refused")) => ManagerLaneError::SetupRefused,
            (429, Some("throttled")) => ManagerLaneError::Throttled { retry_after_seconds: retry_after(response) },
            (503, Some("busy")) => ManagerLaneError::Busy { retry_after_seconds: retry_after(response) },
            (503, Some("unavailable")) => ManagerLaneError::Unavailable,
            (status, _) => ManagerLaneError::Refused { status, code: reply.error },
        }
    }
}

/// Retry-After as whole seconds, read as Swift's `Int(_:)` reads it; an HTTP-date or
/// anything else is None.
fn retry_after(response: &ManagerLaneHttpResponse) -> Option<i64> {
    response.header("Retry-After")?.parse().ok()
}
