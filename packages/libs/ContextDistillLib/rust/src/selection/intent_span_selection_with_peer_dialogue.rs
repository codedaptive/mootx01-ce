//! `intent_span_selection_with_peer_dialogue`: selection with the optional v23 peer lane.

use super::intent_span_result::IntentSpanResult;
use super::intent_span_selection_with_budget::intent_span_selection_with_budget;

/// Select intent-span atoms, optionally enabling the additive v23 peer lane.
pub fn intent_span_selection_with_peer_dialogue(
    source: &str,
    applied_trailer_bytes: usize,
    peer_dialogue: bool,
) -> IntentSpanResult {
    intent_span_selection_with_budget(source, applied_trailer_bytes, peer_dialogue, false)
}
