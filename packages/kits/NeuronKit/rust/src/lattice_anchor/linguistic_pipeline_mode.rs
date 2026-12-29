// lattice_anchor/linguistic_pipeline_mode.rs
//
// The `LinguisticPipelineMode` enum.

use serde::{Deserialize, Serialize};

/// The compile-time mode of the linguistic pipeline. Recorded in
/// the estate manifest so callers can audit and federate
/// accordingly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LinguisticPipelineMode {
    /// Deterministic in-tree pipeline. Cross-language
    /// conformance is gated by shared vectors.
    /// Federation-compatible.
    DeterministicReference,

    /// Apple NaturalLanguage acceleration path.
    /// Federation-disabled. This crate never produces this mode; it appears only on
    /// anchors produced by an Apple-accelerated build.
    AppleNlAccel,
}
