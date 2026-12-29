// fact_vectors/memories_for_fact_at.rs — the memories that state one fact, at the caller's instant.

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use super::FactMemoryMatch;

impl EstateCoordinator {
    /// The memories that state a fact: the fact's two stored halves against
    /// the span rows of every visible drawer whose bit 27 is set; one match
    /// per drawer, its best pair (the fact half and span index that produced
    /// it). Best first, ties by drawer id. `[]` when the fact is not visible
    /// or has no rows under the active model, and for `limit == 0`.
    ///
    /// The single-fact form of `memories_for_facts_at`, which it calls with
    /// one id and the same `now` (epoch milliseconds, the caller's instant);
    /// the scan and the scores are that read's.
    ///
    /// Errors: `EstateNotOpen` for a stale handle; `UnderlyingEstateFailure`
    /// when the drawer read degraded (a partial drawer set is never scored).
    pub fn memories_for_fact_at(
        &self,
        handle: &EstateHandle,
        fact_id: &str,
        limit: usize,
        now: i64,
    ) -> Result<Vec<FactMemoryMatch>, GeniusLocusKitError> {
        Ok(self.memories_for_facts_at(handle, &[fact_id], limit, now)?.remove(fact_id).unwrap_or_default())
    }
}
