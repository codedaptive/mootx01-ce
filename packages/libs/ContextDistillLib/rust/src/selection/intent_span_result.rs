//! `IntentSpanResult`: the result of intent-span selection.

use serde_json::{Map, Value};

/// Result of `intent_span_selection`.
pub struct IntentSpanResult {
    /// Verbatim core text assembled from selected atoms.  Matches oracle
    /// `compact_core`.
    pub compact_core: String,
    /// Span list with UTF-8 byte offsets.  Matches oracle
    /// `selected_source_spans`.
    pub selected_source_spans: Vec<Value>,
    /// Selection metadata (all fields except `trailer_projection`).  Matches
    /// oracle `selection_details` minus `trailer_projection`.
    pub selection_details: Map<String, Value>,
}
