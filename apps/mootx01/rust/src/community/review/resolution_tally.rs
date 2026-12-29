//! `ResolutionTally`: what the expunge walk over a duplicate group's older
//! drawers did, and the answer it gives.

use serde_json::{json, Value};

use super::action_outcome::action_outcome;
use super::envelope::envelope;

/// What the expunge walk over a group's older drawers did.
#[derive(Default)]
pub(super) struct ResolutionTally {
    pub(super) erased: usize,
    pub(super) kept_ids: Vec<String>,
    pub(super) skipped: usize,
    pub(super) ever_accepted_kept: bool,
}

impl ResolutionTally {
    /// With no older drawer tombstoned the group stays open: ever-accepted when
    /// any was kept for S-3 (the reason the owner can act on), else above-unlock.
    pub(super) fn refusal(&self) -> Option<&'static str> {
        match (self.erased, self.ever_accepted_kept) {
            (0, true) => Some("ever-accepted"),
            (0, false) => Some("above-unlock"),
            _ => None,
        }
    }

    /// Any kept or skipped record makes the resolution partial.
    pub(super) fn outcome(self) -> Value {
        if self.kept_ids.is_empty() && self.skipped == 0 {
            return action_outcome("applied", None);
        }
        envelope(json!({"outcome": "partiallyApplied", "keptMemoryIDs": self.kept_ids, "skippedCount": self.skipped}))
    }
}

#[cfg(test)] #[path = "resolution_tally_tests.rs"] mod tests;
