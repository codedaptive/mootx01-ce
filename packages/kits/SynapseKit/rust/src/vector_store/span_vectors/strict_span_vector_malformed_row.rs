//! `StrictSpanVectorMalformedRow`: one malformed span row of a strict snapshot.

/// A malformed serving-generation span row observed by a strict reader.
///
/// Generic span retrieval deliberately skips malformed rows so ordinary
/// recall remains available. Strict transcript rerank instead needs the
/// observation: it refuses the entire request rather than quietly scoring a
/// partial head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrictSpanVectorMalformedRow {
    /// The requested item id to which the damaged row belongs.
    pub item_id: String,
    /// Stored span index when it has the expected integer shape.
    pub index: Option<u32>,
}
