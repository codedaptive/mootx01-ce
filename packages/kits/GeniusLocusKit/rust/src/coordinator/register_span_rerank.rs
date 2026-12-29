//! `EstateCoordinator::register_span_rerank`: Register the span rerank seams for `handle` (Encoder
//! Rerank Program, contract sheet §7/§8): the query-side encoder built from the active
//! `encoder_models` row, the span-row reader (the estate's SynapseKit store), and the head size
//! (`encoder_head`, default `span_rerank::DEFAULT_ENCODER_HEAD`).

use super::*;

impl EstateCoordinator {
    /// Register the span rerank seams for `handle` (Encoder Rerank Program,
    /// contract sheet §7/§8): the query-side encoder built from the active
    /// `encoder_models` row, the span-row reader (the estate's SynapseKit
    /// store), and the head size (`encoder_head`, default
    /// `span_rerank::DEFAULT_ENCODER_HEAD`). The UnionBest lane runs the span
    /// rerank stage only while a source is registered and the span-encoder
    /// lane is live (`span_rerank_source`); the lifecycle registers one when
    /// the manifest key `embedding_provider` is `"encoder"` and the model
    /// loaded, and registers nothing when the model is unavailable, so an
    /// estate without an encoder recalls lexical-only with no error.
    /// Re-registering replaces the existing entry; `close` drops it.
    pub fn register_span_rerank(
        &mut self,
        handle: &EstateHandle,
        encoder: Arc<dyn crate::span_rerank::SpanRerankEncoding>,
        span_vectors: Arc<dyn crate::span_rerank::SpanVectorReading>,
        head: usize,
    ) {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.span_rerank_sources.insert(
            *handle,
            Arc::new(crate::span_rerank::SpanRerankSource { encoder, store: span_vectors, head: head.max(1) }),
        );
    }
}
