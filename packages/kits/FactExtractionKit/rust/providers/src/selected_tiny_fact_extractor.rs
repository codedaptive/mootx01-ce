//! Tiny extraction driven by the selector's routed entries (contract C5 v2,
//! C16 v3), with an optional judge stage that scores each parsed candidate
//! (C17). The selector routes the whole record (the source's spans); its
//! entries are taken one at a time, in send order: one Tiny call renders,
//! generates and parses one template on the entry's span.
//!
//! Every stored candidate carries two confidences, on its payload and on its
//! `FactCandidate`: `confidence`, the judge's confidence when a judge is
//! configured and the parser's fixed 0.5 otherwise, and `finder_confidence`,
//! the confidence of the entry that routed its span to its template.
//! Nothing here drops a candidate for its confidence; the estate's floor does
//! that when the source is staged (`fact_confidence_floor`).

mod below_jev_cut_reason;
mod fact_extractor_for_selected_tiny_fact_extractor;
mod grounding_text;
mod selected_tiny_fact_extractor_extract_entries;
mod selected_tiny_fact_extractor_impl;
mod selected_tiny_fact_extractor_judgment;
mod selected_tiny_fact_extractor_parse;
mod selected_tiny_fact_extractor_render;
mod shaped_fact_extractor_for_selected_tiny_fact_extractor;
mod stage;
mod stage_memo;
#[cfg(test)]
mod tests;

pub use below_jev_cut_reason::BELOW_JEV_CUT_REASON;
pub use selected_tiny_fact_extractor_impl::SelectedTinyFactExtractor;
