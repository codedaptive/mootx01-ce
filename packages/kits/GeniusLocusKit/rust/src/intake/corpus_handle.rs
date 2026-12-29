// intake/corpus_handle.rs — the estate's registered corpus handle.
use std::sync::Arc;

use corpus_kit::CorpusContentEngine;

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// The estate's registered `Corpus` — the semantic lane handle (BM25 + vector),
    /// or `None` for a locus-only estate. Exposed for the import cycle's tail-end
    /// full-corpus basis retrain (`run_reindex_responsive`), which calls
    /// `Corpus::reindex` on the shared `Arc` OUTSIDE the coordinator lock so the
    /// long full re-embed does not block other verbs while it runs. A thin public
    /// wrapper over the crate-internal `corpus_for`.
    pub fn corpus_handle(&self, handle: &EstateHandle) -> Option<Arc<CorpusContentEngine>> {
        self.corpus_for(handle)
    }
}
