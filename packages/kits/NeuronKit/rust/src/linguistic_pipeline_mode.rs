// linguistic_pipeline_mode.rs
//
// The `linguistic_pipeline_mode` function.

use crate::lattice_anchor::LinguisticPipelineMode;

/// The compile-time mode of the linguistic pipeline. This crate always uses
/// the deterministic reference; the Apple NaturalLanguage acceleration path
/// is not implemented in this crate.
pub const fn linguistic_pipeline_mode() -> LinguisticPipelineMode {
    LinguisticPipelineMode::DeterministicReference
}
