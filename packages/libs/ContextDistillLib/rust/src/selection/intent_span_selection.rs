//! `intent_span_selection`: intent-span selection with no byte budget.

use super::intent_span_result::IntentSpanResult;
use super::intent_span_selection_with_peer_dialogue::intent_span_selection_with_peer_dialogue;

/// Select atoms and build the intent-span core and span list.
///
/// Body of Python `intent_span(source, trailer)`, excluding `project_intent_trailer` and `_combine`.
///
/// # Parameters
///
/// - `source`: the raw source text.
/// - `applied_trailer_bytes`: the UTF-8 byte length of the already-projected
///   enrichment trailer (`applied_enrichment_trailer` in the oracle).  This
///   value is subtracted from the core budget, mirroring Python
///   `len(projected_trailer.encode("utf-8"))`.
///
/// # Returns
///
/// An `IntentSpanResult` with `compact_core`, `selected_source_spans`, and
/// `selection_details` (without `trailer_projection`).
pub fn intent_span_selection(source: &str, applied_trailer_bytes: usize) -> IntentSpanResult {
    intent_span_selection_with_peer_dialogue(source, applied_trailer_bytes, false)
}
