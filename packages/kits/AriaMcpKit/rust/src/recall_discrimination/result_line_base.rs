//! `result_line_base`: the per-level discrimination wording both result-line functions share.

use super::DiscriminationLevel;

pub(super) fn result_line_base(level: DiscriminationLevel) -> &'static str {
    match level {
        DiscriminationLevel::Single => "discrimination: n/a — single/zero results.",
        DiscriminationLevel::High => "discrimination: high — clear top result.",
        DiscriminationLevel::Medium => "discrimination: medium — partial separation.",
        // For small estates the semantic/associative modes (conceptual shaped-recall,
        // partial_cue) produce narrower relative score gaps — low discrimination is
        // expected here, not an error. Direct the AI toward lexical/precise modes
        // for precision retrieval.
        DiscriminationLevel::Low => {
            "discrimination: low — top results are within epsilon; treat as effectively unranked. \
             Prefer moot_recall_precise / moot_memory_search (ordering: byRelevanceDesc) for \
             precision, or widen the query."
        }
        // The query carried distinctive tokens (numbers or capitalised words)
        // that are reliable identity markers — yet zero candidates matched any of
        // them. Returning a ranked list here would be fabrication. Direct the AI
        // to try a different query or confirm the content exists.
        DiscriminationLevel::NotFound => {
            "discrimination: not_found — query contains distinctive tokens but no stored memory \
             matches them. The content may not exist in this estate. \
             Try moot_memory_search to confirm, or rephrase the query."
        }
    }
}
