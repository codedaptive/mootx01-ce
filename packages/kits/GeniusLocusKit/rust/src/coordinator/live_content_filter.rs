//! `EstateCoordinator::live_content_filter`: The tombstone filter for reads of `handle`'s shared
//! VectorStore.

use super::*;

impl EstateCoordinator {
    /// The tombstone filter for reads of `handle`'s shared VectorStore.
    pub(crate) fn live_content_filter(&self, handle: &EstateHandle) -> crate::live_content_filter::LiveContentFilter {
        crate::live_content_filter::LiveContentFilter::new(self.corpus_index_states.get(handle).cloned())
    }
}
