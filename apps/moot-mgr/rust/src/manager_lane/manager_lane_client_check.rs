//! The lane verbs as checks (S-572 item 1, S-573): each runs under the lane mutex
//! (`on_lane`) and reports the last step it reached, so the keep-alive policy can tell a
//! failure before the daemon proved itself from one after, for the automatic check and the
//! user's verbs alike.

use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_client::ManagerLaneClient;

impl ManagerLaneClient {
    /// The automatic check: one `status`, with the step it failed at. It takes no ticket and
    /// sends nothing while the stop latch holds and a credential is held (`on_lane`). `status` reports `Ping` only
    /// with a token from a verified exchange in hand, so a check that reached the ping is
    /// server-verified.
    pub fn check(&self) -> ManagerLaneCheck {
        self.on_lane(None, |reached| self.status_reporting(reached))
    }

    /// The user's status verb: one `status` as `check`, but as a user verb, with a ticket;
    /// it always runs.
    pub fn user_check(&self) -> ManagerLaneCheck {
        let ticket = self.begin_user_verb();
        self.on_lane(Some(ticket), |reached| self.status_reporting(reached))
    }

    /// One `set_up`, as a user verb, with the lane step it failed at; the setup request
    /// itself is not a lane step.
    pub fn set_up_check(&self, code: &str, password: &str) -> ManagerLaneCheck {
        let ticket = self.begin_user_verb();
        self.on_lane(Some(ticket), |reached| self.set_up_reporting(code, password, reached))
    }

    /// One `connect`, as a user verb, with the step it failed at.
    pub fn connect_check(&self, password: &str) -> ManagerLaneCheck {
        let ticket = self.begin_user_verb();
        self.on_lane(Some(ticket), |reached| self.connect_reporting(password, reached))
    }
}
