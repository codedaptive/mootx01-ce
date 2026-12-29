// codechi:test rit
use corpus_kit::{CorpusIndexUnitPolicy, CorpusOperatingMode};

use crate::coordinator::GeniusLocusKitError;

#[test]
fn standalone_is_refused() {
    assert_eq!(
        super::require_attached_whole_content(
            CorpusOperatingMode::Standalone,
            CorpusIndexUnitPolicy::WholeContent,
        ),
        Err(GeniusLocusKitError::CorpusModeViolation {
            mode: CorpusOperatingMode::Standalone,
            index_unit: CorpusIndexUnitPolicy::WholeContent,
        }),
    );
}

#[test]
fn attached_whole_content_passes() {
    assert_eq!(
        super::require_attached_whole_content(
            CorpusOperatingMode::Attached,
            CorpusIndexUnitPolicy::WholeContent,
        ),
        Ok(()),
    );
}
