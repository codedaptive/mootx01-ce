// require_attached_whole_content.rs: the corpus-mode guard `register_corpus`
// runs before it touches any registry. A GLK estate's corpus reads content
// from the estate's own drawers, so only an attached, whole-content engine
// may serve it.
//
// The check compares with `==` rather than matching: the passage index unit
// exists only under CorpusKit's `standalone-passages` feature, which GLK does
// not enable, so a match would not name every variant in every build.

use corpus_kit::{CorpusIndexUnitPolicy, CorpusOperatingMode};

use crate::coordinator::GeniusLocusKitError;

/// Passes exactly when `mode` is attached and `index_unit` is whole-content;
/// otherwise `CorpusModeViolation` carrying the two values given.
pub(crate) fn require_attached_whole_content(
    mode: CorpusOperatingMode,
    index_unit: CorpusIndexUnitPolicy,
) -> Result<(), GeniusLocusKitError> {
    if mode == CorpusOperatingMode::Attached && index_unit == CorpusIndexUnitPolicy::WholeContent {
        Ok(())
    } else {
        Err(GeniusLocusKitError::CorpusModeViolation { mode, index_unit })
    }
}

#[cfg(test)]
#[path = "require_attached_whole_content_tests.rs"]
mod tests;
