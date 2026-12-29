//! Selection layer — Rust port of the intent-span atom selector from
//! `distill_plus_converter.py`.
//!
//! # What this module provides
//!
//! Given a source string and the byte length of the already-projected
//! enrichment trailer, this module selects which atoms to include in the
//! distilled output using the same greedy ranked-utility algorithm as
//! Python's `intent_span`.
//!
//! Exports: `sentence_initial`, `selection_bytes`, `overlap_permille`,
//! `render_exact`, `portable_span_offsets`, `IntentSpanResult`, and
//! `intent_span_selection` (the selection body; trailer projection and
//! `_combine` live in `distiller`).
//!
//! ## Index unit
//!
//! All `start`/`end` fields are **Unicode code-point indices** (Python `str`
//! semantics).  UTF-8 byte offsets (`start_utf8_byte`, `end_utf8_byte`) are
//! derived and stored alongside each span.
//!
//! ## No regex
//!
//! Zero use of the `regex` crate.  `sentence_initial` is a hand-written
//! backward scanner; all other pattern work delegates to `crate::atoms`
//! (which itself delegates to `crate::scanners`).
//!
//! ## Python function mirrors
//!
//! | Rust function            | Python original             |
//! |--------------------------|-----------------------------|
//! | `sentence_initial`       | `_sentence_initial`         |
//! | `selection_bytes`        | `_selection_bytes`          |
//! | `overlap_permille`       | `_overlap_permille`         |
//! | `render_exact`           | `_render_exact`             |
//! | `portable_span_offsets`  | `_portable_span_offsets`    |
//! | `intent_span_selection`  | `intent_span` (body)        |

mod intent_relevance;
mod atom_terms;
mod sentence_initial;
mod selection_bytes;
mod overlap_permille;
mod span_info;
mod render_exact;
mod portable_span_offsets;
mod intent_span_result;
mod selection_budget_fallback;
mod intent_span_selection;
mod intent_span_selection_with_peer_dialogue;
mod intent_span_selection_with_budget;

#[cfg(test)]
mod tests;

pub use sentence_initial::sentence_initial;
pub use selection_bytes::selection_bytes;
pub use overlap_permille::overlap_permille;
pub use span_info::SpanInfo;
pub use render_exact::render_exact;
pub use portable_span_offsets::portable_span_offsets;
pub use intent_span_result::IntentSpanResult;
pub use intent_span_selection::intent_span_selection;
pub use intent_span_selection_with_peer_dialogue::intent_span_selection_with_peer_dialogue;
pub use intent_span_selection_with_budget::intent_span_selection_with_budget;
