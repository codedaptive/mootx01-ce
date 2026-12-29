// SpanRerankEncoding: the query side of a span encoder as the recall stage reads it.

use super::SpanRerankError;

/// The query side of a span encoder as the recall stage reads it (sheet §7
/// `SpanEncoder`, narrowed to the two members recall needs).
pub trait SpanRerankEncoding: Send + Sync {
    /// The active registry model id (sheet §1, e.g. `minilm-l6-v2-w60`). The
    /// span rows are read under this id, so a model swap re-keys the lookup.
    fn model_id(&self) -> &str;

    /// The registered encoder contract, when the seam can attest it.  Legacy
    /// generic seams may omit this; strict transcript recall then fails
    /// closed instead of assuming an id proves the complete contract.
    fn model_spec(&self) -> Option<corpus_kit::encoder::EncoderModelSpec> {
        None
    }

    /// Encode one query: applies the model's query prefix, pools, and
    /// L2-normalises, so a dot product against a stored span is a cosine.
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, SpanRerankError>;
}
