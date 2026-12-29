// derivation_sync_storage/pending_retraction.rs — PendingRetraction, one source's failed-scan retry state.

use std::time::{Duration, Instant};

pub(super) struct PendingRetraction { pub(super) attempt: u32, pub(super) next_attempt: Instant }
impl PendingRetraction {
    pub(super) fn after_failure(attempt: u32, now: Instant) -> Self {
        let delay_ms = (50_u64 << attempt.saturating_sub(1).min(7)).min(5000);
        Self { attempt, next_attempt: now + Duration::from_millis(delay_ms) }
    }
}
