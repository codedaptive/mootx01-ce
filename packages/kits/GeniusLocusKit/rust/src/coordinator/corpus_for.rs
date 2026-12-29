//! `EstateCoordinator::corpus_for`: The `Corpus` registered for `handle`, if any (a cheap `Arc`
//! clone).

use super::*;

impl EstateCoordinator {
    /// The `Corpus` registered for `handle`, if any (a cheap `Arc` clone).
    ///
    /// Used by the Dual-Path Intake composition (`intake.rs`) to ingest a
    /// captured drawer into the estate's BM25/vector lanes, and (cross-crate,
    /// hence `pub`) by the autonomic governor to pass the corpus into
    /// `default_standing_signal_specs` so the vector-similarity signal can
    /// mine the corpus's drawer-keyed vector rows — the vector-row population
    /// production estates actually hold.
    pub fn corpus_for(&self, handle: &EstateHandle) -> Option<Arc<CorpusContentEngine>> {
        self.corpus_kits.get(handle).map(Arc::clone)
    }
}
