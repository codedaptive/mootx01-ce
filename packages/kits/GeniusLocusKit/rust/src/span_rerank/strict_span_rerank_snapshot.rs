// StrictSpanRerankSnapshot: the strict-only source receipt.

use std::collections::HashMap;

use super::StrictSpanRerankVector;

/// Strict-only source receipt. It preserves malformed-row evidence and the
/// serving-generation identity that generic `span_vectors` deliberately does
/// not carry.
#[derive(Debug, Clone, PartialEq)]
pub struct StrictSpanRerankSnapshot {
    pub model_id: String,
    pub serving_generation: i64,
    pub rows: HashMap<String, Vec<StrictSpanRerankVector>>,
    pub malformed_rows: Vec<synapsekit::StrictSpanVectorMalformedRow>,
}
