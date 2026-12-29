//! The result of one manager-lane check, automatic or a user's lane verb (S-572 item 1,
//! S-573): the outcome, plus what the keep-alive policy needs to keep a listener that has
//! not proved itself to one proof.

use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

/// One check's outcome, the step that failed, and whether the daemon had proved itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerLaneCheck {
    pub outcome: ManagerLaneOutcome,
    /// The step whose request was being sent or answered when the check failed. None on
    /// success, and when no lane step was reached (no credential, no port, a short password,
    /// or a failed setup request).
    pub failed_step: Option<ManagerLaneStep>,
    /// True when the session token the check used came from an exchange whose server
    /// signature checked: when connected, and on any ping.
    pub server_verified: bool,
}

impl ManagerLaneCheck {
    /// A check from the last step the client reported before it answered: that step failed
    /// only when the outcome is a failure, and the daemon had proved itself only when the
    /// last step was the ping, which the client reports only with a verified token in hand.
    pub fn from_last_step(outcome: ManagerLaneOutcome, last_step: Option<ManagerLaneStep>) -> Self {
        let failed_step = if matches!(outcome, ManagerLaneOutcome::Failed(_)) { last_step } else { None };
        ManagerLaneCheck { outcome, failed_step, server_verified: last_step == Some(ManagerLaneStep::Ping) }
    }
}
