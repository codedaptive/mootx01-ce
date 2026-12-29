use std::fmt;

use super::GateLivenessFailure;

impl fmt::Display for GateLivenessFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the HTTP concurrency gate stayed full with no request completing for {:?} \
             (bound {:?}, max_concurrent {}, max_queued {})",
            self.stalled_for, self.bound, self.max_concurrent, self.max_queued
        )
    }
}
