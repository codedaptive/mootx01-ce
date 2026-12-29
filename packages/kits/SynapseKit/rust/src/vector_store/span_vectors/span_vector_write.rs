//! `SpanVectorWrite`: one item's complete span set.

use super::*;

/// One item's complete span set for `VectorStore::write_span_vectors_batch`.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanVectorWrite {
    pub item_id: String,
    pub model_id: String,
    pub model_version: String,
    pub spans: Vec<SpanVectorInput>,
}
