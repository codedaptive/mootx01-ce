// StrictSpanRerankVector: a stored source span with its persisted content version.

use super::SpanRerankVector;

/// A stored source span with its persisted content-version evidence.  The
/// ordinary rerank path intentionally remains tolerant; strict transcript
/// recall consumes this separate seam, which keeps the version beside the
/// vector.
#[derive(Debug, Clone, PartialEq)]
pub struct StrictSpanRerankVector {
    pub vector: SpanRerankVector,
    pub content_version: String,
}
