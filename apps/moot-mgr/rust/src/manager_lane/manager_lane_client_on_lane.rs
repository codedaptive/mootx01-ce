//! The manager-lane client's lane mutex, user tickets and stop latch (Perkins F-A, Orc
//! #30168). Every check and user verb runs its lane requests under the lane mutex, so no two
//! exchanges ever overlap; the ticket and the latch implement the rule that after an
//! unverified `finish` failure no automatic check sends a request until a user verb has
//! started after that failure. Lock order: the lane mutex outside, the state lock inside.

use std::sync::atomic::Ordering;
use std::sync::PoisonError;

use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_client::ManagerLaneClient;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;
use super::manager_lane_stop_latch::StopLatch;

impl ManagerLaneClient {
    /// How many user verbs have begun, each counted when it is invoked, before it waits for
    /// the lane, so a caller can order against them.
    pub fn user_verbs_begun(&self) -> u64 {
        self.user_tickets.load(Ordering::SeqCst)
    }

    /// Count one more user verb and return its ticket number.
    pub(super) fn begin_user_verb(&self) -> u64 {
        self.user_tickets.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Run one action under the lane mutex and return it as a check. A user verb (`ticket`
    /// given) always runs, and first clears a latch set before its ticket was issued. The
    /// automatic check (no ticket) sends nothing while a latch holds and a credential is
    /// held, and answers the latched failure as an unverified `finish` failure, so the
    /// keep-alive stops; with no credential it runs, since a status then sends nothing. Any
    /// action that ends in an unverified `finish` failure sets the latch.
    pub(super) fn on_lane(
        &self,
        ticket: Option<u64>,
        action: impl FnOnce(&mut dyn FnMut(ManagerLaneStep)) -> ManagerLaneOutcome,
    ) -> ManagerLaneCheck {
        let mut latch = self.lane.lock().unwrap_or_else(PoisonError::into_inner);
        match (ticket, latch.as_ref()) {
            (Some(ticket), Some(set)) if ticket > set.begun => *latch = None,
            (None, Some(set)) if self.lock().credential.is_some() => {
                return ManagerLaneCheck { outcome: set.outcome.clone(), failed_step: Some(ManagerLaneStep::Finish), server_verified: false };
            }
            _ => {}
        }
        let mut last = None;
        let check = ManagerLaneCheck::from_last_step(action(&mut |step| last = Some(step)), last);
        if check.failed_step == Some(ManagerLaneStep::Finish) && !check.server_verified {
            *latch = Some(StopLatch { begun: self.user_verbs_begun(), outcome: check.outcome.clone() });
        }
        check
    }
}
