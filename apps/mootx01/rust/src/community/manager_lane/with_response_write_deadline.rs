//! `ManagerLaneListener::with_response_write_deadline` and the production
//! response write deadline it replaces. with_response_write_deadline_tests.rs
//! covers the deadline each constructor sets.

use super::ManagerLaneListener;
use std::time::Duration;

/// The production response write deadline: an admitted answer must be
/// written whole within 15 seconds of the route producing it, so a client
/// that stops reading cannot hold a slot.
pub(super) const RESPONSE_WRITE_DEADLINE: Duration = Duration::from_secs(15);

impl ManagerLaneListener {
    /// This listener with `deadline` as its response write deadline. Used
    /// before `start()`: each connection's write timeout and write timer use
    /// it.
    pub fn with_response_write_deadline(mut self, deadline: Duration) -> Self {
        self.response_write_deadline = deadline;
        self
    }
}

#[cfg(test)] #[path = "with_response_write_deadline_tests.rs"] mod tests;
