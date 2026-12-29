//! The body of `GET /api/lane`: the cached manager-lane status, metadata only (a state, a
//! code from a fixed list, a retry delay, a timestamp). It carries no record text, no key
//! material and no token.
//!
//! The error code is filtered. Whatever answers on the lane port chooses the code in a
//! refusal it sends, and this read is unauthenticated, so only codes in `KNOWN_CODES` pass;
//! any other code is reported as `refused`. The gated `POST /api/control/lane/*` reply
//! (`LaneControlResult`) keeps the code as sent.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::lane_control_result::LaneControlResult;
use super::manager_lane_keep_alive_status::ManagerLaneKeepAliveStatus;
use crate::api_payloads::encode_sorted;
use persistence_kit::timestamp::format_iso8601_epoch_seconds;

/// moot-mgr's own lane error codes and the daemon's refusal codes (§5.6).
const KNOWN_CODES: [&str; 25] = [
    "lane_not_running", "lane_unreachable", "password_too_short", "password_not_set",
    "unauthorized", "setup_refused", "throttled", "busy", "unavailable", "bad_response",
    "weak_verifier", "daemon_not_verified", "credential_stale", "refused", "bad_request",
    "exchange_invalid", "token_required", "token_invalid", "bad_verifier", "not_in_scope",
    "forbidden_origin", "misdirected_request", "payload_too_large", "not_found",
    "method_not_allowed",
];

/// `state` is `not_checked` before the first check or verb; otherwise `state`, `error` and
/// `retryAfterSeconds` are the lane verbs' own (`LaneControlResult`), with `error` limited
/// to `KNOWN_CODES`. None fields are left out; `automatic` is always present.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LaneConnectionPayload {
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retry_after_seconds: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    checked_at: Option<String>,
    automatic: bool,
}

impl LaneConnectionPayload {
    pub(crate) fn from_status(status: &ManagerLaneKeepAliveStatus) -> Self {
        let result = status.outcome.as_ref().map(LaneControlResult::from_outcome);
        LaneConnectionPayload {
            state: result.as_ref().map_or("not_checked", |result| result.state),
            error: result
                .as_ref()
                .and_then(|result| result.error.clone())
                .map(|code| if KNOWN_CODES.contains(&code.as_str()) { code } else { "refused".to_owned() }),
            retry_after_seconds: result.and_then(|result| result.retry_after_seconds),
            checked_at: status.checked_at.map(|time| format_iso8601_epoch_seconds(epoch_seconds(time))),
            automatic: status.automatic,
        }
    }

    /// The sorted-key JSON body.
    pub(crate) fn encode(&self) -> Result<Vec<u8>, serde_json::Error> {
        encode_sorted(self)
    }

    /// The sorted-key JSON body, for tests that compare bytes.
    #[cfg(test)]
    pub(crate) fn to_json(&self) -> Vec<u8> {
        self.encode().unwrap_or_default()
    }
}

/// Seconds since the Unix epoch, negative before it.
fn epoch_seconds(time: SystemTime) -> f64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs_f64(),
        Err(before) => -before.duration().as_secs_f64(),
    }
}
