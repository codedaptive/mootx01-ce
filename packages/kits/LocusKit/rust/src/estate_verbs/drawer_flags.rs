use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Set or clear bit 26 (`IS_ANOMALOUS`) on one drawer's
    /// `operational_bitmap`. Estate-level pass-through over
    /// `DrawerStore::set_anomalous_flag` — the write seam for
    /// GeniusLocusKit's room-cohesion anomaly sweep (`anomaly_flag_sweep`).
    ///
    /// A DERIVED SIGNAL write: no audit event, no supersession cascade,
    /// no lifecycle or lineage field touched. `now` is the caller's instant,
    /// passed to the store's source transaction for its derived rows (bit 26
    /// itself carries no timestamp). Returns 0 when the drawer is not found or
    /// the bit is already in the requested state; 1 on success.
    pub fn set_anomalous_flag(
        &self,
        drawer_id: &str,
        anomalous: bool,
        now: i64,
    ) -> Result<usize, LocusKitError> {
        self.store.set_anomalous_flag(drawer_id, anomalous, now)
    }

    // ── Content-derived columns and the span index bit ──

    /// Write (or clear) one drawer's SSC facts. Estate-level pass-through
    /// over `DrawerStore::set_ssc_facts` — the seam the enrichment stage writes
    /// through after the drawer write, at the caller's instant `now` (epoch
    /// milliseconds), passed to the store's source transaction.
    pub fn set_ssc_facts_at(&self, drawer_id: &str, facts: Option<&str>, now: i64) -> Result<usize, LocusKitError> {
        self.store.set_ssc_facts(drawer_id, facts, now)
    }

    /// Set bit 27 (`SPAN_INDEXED`) on one drawer after the span-encode duty
    /// wrote its span rows, at the caller's instant `now` (epoch
    /// milliseconds). Pass-through over `DrawerStore::set_span_indexed_at`.
    pub fn set_span_indexed_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError> {
        self.store.set_span_indexed_at(drawer_id, now)
    }
}
