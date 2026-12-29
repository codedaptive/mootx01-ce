//! The cache's constructor and read accessors.

use super::v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;

impl V2ContradictionAnalysisCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn live_reference_count(&self) -> usize {
        self.analyses.len()
    }

    /// Read the original absolute expiry for a live reference. This never
    /// extends retention and lets the renderer expose the same hunt contract
    /// for a selected proposal result.
    pub fn expires_at_ms(&mut self, analysis_ref: &str, now_ms: i64) -> Option<i64> {
        self.evict_expired(now_ms);
        self.analyses.get(analysis_ref).map(|stored| stored.expires_at_ms)
    }
}
