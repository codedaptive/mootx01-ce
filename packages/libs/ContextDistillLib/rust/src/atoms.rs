//! Atom layer — Rust port of the `intent-span` atom primitives from
//! `distill_plus_converter.py`.
//!
//! # What this module provides
//!
//! The "atom layer" produces non-overlapping, exact source spans that the
//! intent-span selector uses as indivisible units.  Every atom stores its
//! code-point `[start, end)` range, kind string, optional speaker, dependency
//! chain, and hard-required flag.
//!
//! `start` / `end` are Unicode code-point indices, computed over `Vec<char>`.
//!
//! Patterns are delegated to the scanners in `crate::scanners` and
//! `crate::shape`; the `regex` crate is not used.
//!
//! ## Python function mirrors
//!
//! | Rust function          | Python original               |
//! |------------------------|-------------------------------|
//! | `physical_lines`       | `_physical_lines`             |
//! | `known_speaker`        | `_known_speaker`              |
//! | `speaker_turns`        | `_speaker_turns`              |
//! | `heading_level`        | `_heading_level`              |
//! | `is_list_line`         | `_is_list_line`               |
//! | `indent_width`         | `_indent_width`               |
//! | `append_exact_atom`    | `_append_exact_atom`          |
//! | `structured_atoms`     | `_structured_atoms`           |
//! | `reindex_atoms`        | `_reindex_atoms`              |
//! | `intent_atoms`         | `_intent_atoms`               |
//! | (see terms module)     | `_normalized_terms`           |

mod known_speaker_sets;
mod intent_atom;
mod speaker_turn;
mod physical_lines;
mod known_speaker;
mod speaker_turns;
mod peer_speaker_turns;
mod heading_level;
mod is_list_line;
mod indent_width;
mod append_exact_atom;
mod period_is_abbreviation;
mod abbreviation_shapes;
mod sentence_spans;
mod pipe_spans;
mod structured_atoms;
mod reindex_atoms;
mod substantive_turn;
mod find_document_exchange;
mod intent_relevance;
mod normalized_atom_text;
mod append_answer_subatoms;
mod answer_ids;
mod embedded_user_fact_atoms;
mod dependency_closure;
mod intent_atoms_result;
mod intent_atoms;
mod intent_atoms_with_peer_dialogue;

#[cfg(test)]
mod tests;

pub use intent_atom::IntentAtom;
pub use speaker_turn::SpeakerTurn;
pub use physical_lines::physical_lines;
pub use known_speaker::known_speaker;
pub use speaker_turns::speaker_turns;
pub use heading_level::heading_level;
pub use is_list_line::is_list_line;
pub use indent_width::indent_width;
pub use append_exact_atom::append_exact_atom;
pub use sentence_spans::sentence_spans;
pub use pipe_spans::pipe_spans;
pub use structured_atoms::structured_atoms;
pub use reindex_atoms::reindex_atoms;
pub use dependency_closure::dependency_closure;
pub use intent_atoms_result::IntentAtomsResult;
pub use intent_atoms::intent_atoms;
pub use intent_atoms_with_peer_dialogue::intent_atoms_with_peer_dialogue;
pub(crate) use normalized_atom_text::normalized_atom_text;
