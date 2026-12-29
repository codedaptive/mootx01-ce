// brain/subject_backfill_wait/subject_backfill_wait.rs — one estate's
// subject-backfill lane wait and its checks.

use std::cell::RefCell;
use std::collections::HashMap;

use super::SUBJECT_BACKFILL_WAIT_MILLIS;
use crate::handle::EstateHandle;

/// One estate's lane wait: no producer call before `until` (epoch millis),
/// and `reason` (the producer's `Unavailable` text) shows in the lane detail
/// until a sweep past the wait is not answered `Unavailable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SubjectBackfillWait {
    pub(crate) until: i64,
    pub(crate) reason: String,
}

impl SubjectBackfillWait {
    /// True while the wait recorded for `handle` holds at `now`. A wait that
    /// has ended is dropped here, so any sweep past it clears the lane's
    /// blocked reason unless its producer answers `Unavailable` again.
    pub(crate) fn holds_or_clear(
        waits: &RefCell<HashMap<EstateHandle, SubjectBackfillWait>>,
        handle: &EstateHandle,
        now: i64,
    ) -> bool {
        let mut waits = waits.borrow_mut();
        if waits.get(handle).is_some_and(|wait| now < wait.until) {
            return true;
        }
        waits.remove(handle);
        false
    }

    /// The wait an `Unavailable(reason)` answer at `now` starts.
    pub(crate) fn after_unavailable(now: i64, reason: &str) -> Self {
        Self { until: now + SUBJECT_BACKFILL_WAIT_MILLIS, reason: reason.to_string() }
    }

    /// The lane detail's suffix, in fact extraction's blocked-reason form.
    pub(crate) fn detail_suffix(&self) -> String {
        format!("; blocked reason: {}", self.reason)
    }
}
