// autonomic_governor/estate_corpus_growth_probe.rs
//
// The `EstateCorpusGrowthProbe` struct.

use crate::dreaming_cycle::DreamingError;

/// Production vocabulary-growth adapter over the attached GLK Corpus engine.
/// Closures keep NeuronKit from naming CorpusKit types directly while still
/// binding the generic growth gate to the live estate registered in GLK.
pub(super) struct EstateCorpusGrowthProbe {
    pub(super) maintain_scopes: Box<dyn Fn(f64) -> Result<bool, DreamingError> + Send + Sync>,
    pub(super) vocab_anchor: Box<dyn Fn() -> Result<i64, DreamingError> + Send + Sync>,
    pub(super) reindex: Box<dyn Fn(f64) -> Result<bool, DreamingError> + Send + Sync>,
}
