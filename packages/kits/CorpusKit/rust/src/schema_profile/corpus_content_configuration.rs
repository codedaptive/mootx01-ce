// corpus_content_configuration.rs: `CorpusContentConfiguration`, the validated (mode, index-unit) pair.

use super::{CorpusIndexUnitPolicy, CorpusOperatingMode};
use crate::error::CorpusKitError;

/// Validated (mode, index-unit) configuration: the constructor-time gate
/// that rejects invalid combinations before anything is written. Every engine indexes
/// one composition: the content plus its `ssc_facts` supplement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorpusContentConfiguration {
    mode: CorpusOperatingMode,
    index_unit: CorpusIndexUnitPolicy,
}

impl CorpusContentConfiguration {
    pub fn new(
        mode: CorpusOperatingMode,
        index_unit: CorpusIndexUnitPolicy,
    ) -> Result<Self, CorpusKitError> {
        #[cfg(feature = "standalone-passages")]
        match (mode, index_unit) {
            (
                CorpusOperatingMode::Attached,
                CorpusIndexUnitPolicy::TokenWindows { .. },
            ) => {
                return Err(CorpusKitError::AttachedModeViolation(
                    "attached mode indexes whole Drawers only — passage configuration \
                     is standalone-only and must be rejected before writing"
                        .into(),
                ));
            }
            (_, CorpusIndexUnitPolicy::TokenWindows { window_tokens, .. })
                if window_tokens == 0 =>
            {
                return Err(CorpusKitError::InvalidConfiguration(
                    "passage windows require a positive token window, got 0".into(),
                ));
            }
            (
                _,
                CorpusIndexUnitPolicy::TokenWindows {
                    window_tokens,
                    overlap_tokens,
                },
            ) if overlap_tokens >= window_tokens => {
                return Err(CorpusKitError::InvalidConfiguration(format!(
                    "passage overlap must be smaller than the window \
                     (window={window_tokens}, overlap={overlap_tokens})"
                )));
            }
            _ => {}
        }
        Ok(CorpusContentConfiguration { mode, index_unit })
    }

    pub fn mode(&self) -> CorpusOperatingMode {
        self.mode
    }

    pub fn index_unit(&self) -> CorpusIndexUnitPolicy {
        self.index_unit
    }

    /// Whether canonical-content mutation (put/remove) is permitted through
    /// CorpusKit. False in attached mode.
    pub fn allows_content_mutation(&self) -> bool {
        self.mode == CorpusOperatingMode::Standalone
    }
}
