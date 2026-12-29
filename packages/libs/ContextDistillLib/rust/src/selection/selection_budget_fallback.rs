//! The selection atom cap and the result returned when the cap is exceeded.

use serde_json::json;
use super::intent_span_result::IntentSpanResult;

// Recall-only admission cap: measured long documents have 110–371 atoms in Swift
// and 110–626 in Rust (the difference is open known gap G-1, SPEC § 10). The cap
// leaves about fourfold and 2.4-fold headroom respectively. At or below it, the
// unchanged whole-document selection recipe applies; above it, recall falls back.
pub(super) const SELECTION_MAX_ATOMS: usize = 1500;

pub(super) fn selection_budget_fallback(source: &str, atom_count: usize) -> IntentSpanResult {
    IntentSpanResult {
        compact_core: source.to_owned(),
        selected_source_spans: vec![json!({
            "start": 0, "end": source.chars().count(),
            "start_utf8_byte": 0, "end_utf8_byte": source.len(),
            "kind": "complete-source-budget-fallback",
        })],
        selection_details: json!({
            "mode": "resource-budget", "exact_source_spans": true,
            "unsupported_shapes": ["atom-budget"], "compression_skipped": true,
            "unsafe_to_distill": true, "atom_count": atom_count, "atom_limit": SELECTION_MAX_ATOMS,
        }).as_object().unwrap().clone(),
    }
}
