//! `EstateCoordinator::encode_unqueued_owed_for_status`: The unqueued-owed count as the status poll
//! reports it, given the poll's own queue depth and its `indexed` (`corpus.count()`) and `blocked`
//! (`ingest_blocked_owed`) reads.

use super::*;

impl EstateCoordinator {
    /// The unqueued-owed count as the status poll reports it, given the
    /// poll's own queue depth and its `indexed` (`corpus.count()`) and
    /// `blocked` (`ingest_blocked_owed`) reads. While the encode queue holds
    /// work (`pending + in_flight > 0`) the lane is already draining, so the
    /// extra owed count is reported as 0 without touching the drawer table,
    /// and the cache entry is dropped so the first poll after the queue
    /// empties recomputes. With an empty queue the cached count is reused
    /// while it is younger than `ENCODE_OWED_CACHE_TTL` and its indexed and
    /// blocked counts equal the poll's; otherwise it is computed again. With
    /// the queue empty, a drain that finished moved the drawers it owed to
    /// indexed or blocked, so a change in either makes the cached count
    /// stale; a drawer leaving the eligible set changes neither, and the TTL
    /// bounds that.
    #[doc(hidden)]
    pub fn encode_unqueued_owed_for_status(
        &self,
        handle: &EstateHandle,
        pending: usize,
        in_flight: usize,
        indexed: usize,
        blocked: usize,
    ) -> Result<usize, GeniusLocusKitError> {
        if pending + in_flight > 0 {
            self.encode_owed_cache.borrow_mut().remove(handle);
            return Ok(0);
        }
        if let Some(entry) = self.encode_owed_cache.borrow().get(handle) {
            // A monotonic `Instant` read for the cache TTL only: it is never
            // written or reported, so it stays a clock read under SPEC I-8.
            let young = (self.owed_clock)().saturating_duration_since(entry.computed_at)
                < ENCODE_OWED_CACHE_TTL;
            if young && entry.indexed == indexed && entry.blocked == blocked {
                return Ok(entry.value);
            }
        }
        self.encode_unqueued_owed(handle)
    }
}
