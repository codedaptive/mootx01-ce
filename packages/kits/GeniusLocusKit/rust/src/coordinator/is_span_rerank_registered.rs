//! `EstateCoordinator::is_span_rerank_registered`: Whether the span rerank stage is registered for
//! `handle`: the encoder loaded and the estate's VectorStore was registered, so unionBest recall
//! reranks the lexical head.

use super::*;

impl EstateCoordinator {
    /// Whether the span rerank stage is registered for `handle`: the encoder
    /// loaded and the estate's VectorStore was registered, so unionBest recall
    /// reranks the lexical head. False on an estate with no encoder, on a
    /// CorpusOnly estate (duty-side encoder only), while the span-encoder
    /// lane is dead for this open (`span_rerank_source`) and for a stale
    /// handle. The ARIA discrimination line reads it to decide whether a dark
    /// dense lane leaves the ranking lexical-only.
    pub fn is_span_rerank_registered(&self, handle: &EstateHandle) -> bool {
        self.span_rerank_source(handle).is_some()
    }
}
