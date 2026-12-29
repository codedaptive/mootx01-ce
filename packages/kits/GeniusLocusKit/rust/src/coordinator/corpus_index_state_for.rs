//! `EstateCoordinator::corpus_index_state_for`: The CorpusKit index state registered for `handle`,
//! if any (a cheap `Arc` clone out of `corpus_index_states`).

use super::*;

impl EstateCoordinator {
    /// The CorpusKit index state registered for `handle`, if any (a cheap
    /// `Arc` clone out of `corpus_index_states`).
    ///
    /// Cross-crate (hence `pub`), it lets the autonomic governor's
    /// `register_default_standing_signals` pass it, beside `corpus_for`, into
    /// `default_standing_signal_specs` so the vector-similarity signal drops
    /// CorpusKit-tombstoned drawers from its probes and neighbours. In-crate,
    /// it is the same state `live_content_filter` reads. The Swift port keeps
    /// the index state inside the kit and has no counterpart accessor.
    pub fn corpus_index_state_for(&self, handle: &EstateHandle) -> Option<Arc<corpus_kit::CorpusIndexStateStore>> {
        self.corpus_index_states.get(handle).map(Arc::clone)
    }
}
