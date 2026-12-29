//! Moment: temporal fingerprint signature recipe (Lens 1, Time).
//!
//! Reads the primary window's fingerprints through the GLK surface
//! (`EstateCoordinator::glk_fingerprints_captured`), OR-reduces each comparison
//! window the same way, and surfaces the MomentSignature lens to rank how closely
//! the comparison windows resemble the primary.
//! "What does this moment look like, and which other moments feel most like it?"
//!
//! Layer discipline (SPEC § 7 B-1/B-2): pure sequencing over one GLK dormant read
//! (`glk_fingerprints_captured`) and NeuronKit `moment_signature`. Read-only
//! (B-6, I-6). No write verb, `now` passed in, deterministic.

mod moment_output;
mod run_moment;

pub use moment_output::MomentOutput;
pub use neuron_kit::{moment_signature, MomentSignatureResult, WindowRank};
pub use run_moment::run_moment;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
