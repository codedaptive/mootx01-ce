//! Full-row distillation assembler.
//!
//! Ports the intent-span branch of `candidate_rows()` from
//! `distill_plus_converter.py`, plus `project_intent_trailer` and `_combine`.
//!
//! ## Public surface
//!
//! - [`DistilledRepresentation`] — serde-serialisable output row; field names
//!   are exact oracle JSON key names (snake_case with `#[serde(rename)]`).
//! - [`ContextDistiller`] — assembler with caller-supplied reference-expansion
//!   limits; `distill()` is the entry point.
//! - [`project_intent_trailer`] — port of Python `project_intent_trailer`.
//! - [`combine`] — port of Python `_combine`.
//!
//! ## Python function mirrors
//!
//! | Rust symbol                    | Python original                        |
//! |-------------------------------|----------------------------------------|
//! | `project_intent_trailer`       | `project_intent_trailer`               |
//! | `source_occurrences`           | `_source_occurrences`                  |
//! | `combine`                      | `_combine`                             |
//! | `ContextDistiller::distill`    | intent-span branch of `candidate_rows` |
//!
//! ## No regex
//!
//! All pattern matching uses hand-written scanners mirroring Python Unicode
//! semantics. No `regex` crate. Reference-expansion limits arrive from the caller.
//!
//! ## Index unit
//!
//! Code-point (char) indices throughout.  UTF-8 byte offsets are derived
//! exactly as in Python.

mod source_occurrences;
mod trailer_grammar;
mod has_cue_before_value;
mod check_entity_context;
mod check_locative_context;
mod fullmatch;
mod project_intent_trailer;
mod combine;
mod distilled_representation;
mod render_peer_attributed_prose;
mod context_distiller;
mod context_distiller_impl;
mod context_distiller_distill_with_selection_budget;

#[cfg(test)]
mod tests;

pub use project_intent_trailer::project_intent_trailer;
pub use combine::combine;
pub use distilled_representation::DistilledRepresentation;
pub use render_peer_attributed_prose::render_peer_attributed_prose;
pub use context_distiller::ContextDistiller;
