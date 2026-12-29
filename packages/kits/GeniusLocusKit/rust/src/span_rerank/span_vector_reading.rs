// SpanVectorReading: the serving-generation span rows per item, as a trait.

use std::collections::HashMap;

use super::{SpanRerankError, SpanRerankVector, StrictSpanRerankSnapshot, StrictSpanRerankVector};

/// Serving-generation span rows per item (sheet §3
/// `VectorStore::span_vectors(item_ids, model_id)`). Items with no rows under
/// the model are absent from the result.
pub trait SpanVectorReading: Send + Sync {
    /// Only the concrete Synapse adapter may attest strict source receipts.
    /// Generic readers remain eligible for tolerant rerank alone.
    fn is_strict_synapse_authority(&self) -> bool {
        false
    }

    fn span_vectors(
        &self,
        item_ids: &[String],
        model_id: &str,
    ) -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError>;

    /// Strict source rows preserve the persisted content-version field.  A
    /// generic reader has no such guarantee and must not be used by the
    /// transcript operation.
    fn strict_span_vectors(
        &self,
        _item_ids: &[String],
        _model_id: &str,
    ) -> Result<HashMap<String, Vec<StrictSpanRerankVector>>, SpanRerankError> {
        Err(SpanRerankError("strict span provenance unavailable".to_string()))
    }

    /// Strict snapshot with malformed-row and serving-generation evidence.
    /// Generic readers retain their tolerant `span_vectors` behaviour; only
    /// the concrete Synapse reader can satisfy this stricter request.
    fn strict_span_vector_snapshot(
        &self,
        _item_ids: &[String],
        _model_id: &str,
    ) -> Result<StrictSpanRerankSnapshot, SpanRerankError> {
        Err(SpanRerankError("strict span receipt unavailable".to_string()))
    }

    /// Revalidate a strict snapshot immediately before and after classifier
    /// scoring. A generic reader cannot attest the serving generation.
    fn revalidates_strict_span_vector_snapshot(
        &self,
        _snapshot: &StrictSpanRerankSnapshot,
    ) -> Result<bool, SpanRerankError> {
        Err(SpanRerankError("strict span receipt unavailable".to_string()))
    }
}
