//! The span rerank stage of the UnionBest recall path (Encoder Rerank Program,
//! contract sheet §8).
//!
//! A retrieval-trained sentence encoder reranks the HEAD of the lexical (BM25)
//! candidate list by the best cosine between the query vector and the item's
//! stored int8 span vectors; the reranked head is fused back into the lexical
//! order with reciprocal-rank fusion. The stage reads two seams the estate
//! lifecycle registers per estate (`EstateCoordinator::register_span_rerank`):
//! the query-side encoder and the span-vector rows. Neither is owned here —
//! the encoder is CorpusKit's `SpanEncoder` (sheet §7), the rows are
//! SynapseKit's `vectors_v6` span rows (sheet §3) — so the coordinator types
//! them as traits and the lifecycle supplies the implementations.

mod default_encoder_head;
mod dot_query;
mod lexical_depth;
mod score;
mod span_rerank_encoding;
mod span_rerank_error;
mod span_rerank_hit;
mod span_rerank_input;
mod span_rerank_source;
mod span_rerank_vector;
mod span_vector_reading;
mod strict_span_rerank_snapshot;
mod strict_span_rerank_vector;

pub use default_encoder_head::DEFAULT_ENCODER_HEAD;
pub use dot_query::dot_query;
pub use lexical_depth::LEXICAL_DEPTH;
pub use score::score;
pub use span_rerank_encoding::SpanRerankEncoding;
pub use span_rerank_error::SpanRerankError;
pub use span_rerank_hit::SpanRerankHit;
pub use span_rerank_input::SpanRerankInput;
pub use span_rerank_source::SpanRerankSource;
pub use span_rerank_vector::SpanRerankVector;
pub use span_vector_reading::SpanVectorReading;
pub use strict_span_rerank_snapshot::StrictSpanRerankSnapshot;
pub use strict_span_rerank_vector::StrictSpanRerankVector;

// MARK: - Activation seams
//
// What puts the stage live when an estate's `embedding_provider` is
// `"encoder"` (contract sheet §7/§8): the CorpusKit `SpanEncoder` becomes the
// query seam, the estate's SynapseKit `VectorStore` becomes the span-row
// reader, and the LocusKit `encoder_models` row becomes the CorpusKit spec the
// factory loads. `EstateCoordinator::activate_span_encoder` composes them.

mod encoder_spec_from_row;
mod span_encoder_query_seam;
mod synapse_span_vector_reader;

pub use encoder_spec_from_row::encoder_spec_from_row;
pub use span_encoder_query_seam::SpanEncoderQuerySeam;
pub use synapse_span_vector_reader::SynapseSpanVectorReader;

#[cfg(test)]
mod span_rerank_tests;
