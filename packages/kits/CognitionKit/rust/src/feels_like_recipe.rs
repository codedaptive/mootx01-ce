//! FeelsLike / AboutThis / FromThen: the partial-cue recall recipe (Lens 7,
//! Associative). One anchor memory, three recalls depending on which
//! fingerprint block is matched: memories that FEEL structurally like it,
//! that are ABOUT the same concept, or that are FROM the same period. The cue
//! is one drawer; the lens is which facet you match on.
//!
//! Sequencing: recall via the coordinator, compute each drawer's 4-block
//! fingerprint with LocusKit's `EstateFingerprintFamilies`, and rank with
//! NeuronKit `partial_recall`. String drawer ids are mapped to `RowId(index)`
//! for the ranking and mapped back on the way out. Read-only.

mod cue_match;
mod cue_mode;
mod run_partial_cue_recall;

pub use cue_match::CueMatch;
pub use cue_mode::CueMode;
pub use run_partial_cue_recall::run_partial_cue_recall;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
