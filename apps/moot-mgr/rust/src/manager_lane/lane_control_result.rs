//! The reply of a `/api/control/lane/*` verb (MOOT_MGR_SPEC §14).

use serde::Serialize;

use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;

/// `state` is `connected`, `needs_password` or `refused`; `ok` is true for the first two.
/// `error` is the `ManagerLaneError` code, and `retryAfterSeconds` the daemon's Retry-After
/// when it throttled or was busy; each is left out when absent.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LaneControlResult {
    pub(crate) ok: bool,
    pub(crate) state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) retry_after_seconds: Option<i64>,
}

impl LaneControlResult {
    /// A lane verb whose body is not the verb's JSON object.
    pub(crate) fn invalid_request() -> Self {
        LaneControlResult { ok: false, state: "refused", error: Some("invalid_request".to_owned()), retry_after_seconds: None }
    }

    pub(crate) fn from_outcome(outcome: &ManagerLaneOutcome) -> Self {
        match outcome {
            ManagerLaneOutcome::Connected => LaneControlResult { ok: true, state: "connected", error: None, retry_after_seconds: None },
            ManagerLaneOutcome::NeedsPassword => {
                LaneControlResult { ok: true, state: "needs_password", error: None, retry_after_seconds: None }
            }
            ManagerLaneOutcome::Failed(error) => LaneControlResult {
                ok: false,
                state: "refused",
                error: Some(error.code().to_owned()),
                retry_after_seconds: match error {
                    ManagerLaneError::Throttled { retry_after_seconds } | ManagerLaneError::Busy { retry_after_seconds } => *retry_after_seconds,
                    _ => None,
                },
            },
        }
    }
}
