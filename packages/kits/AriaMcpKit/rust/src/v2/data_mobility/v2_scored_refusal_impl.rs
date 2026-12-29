//! `impl V2ScoredRefusal`: the refusal's wire code and message.

use super::V2ScoredRefusal;

impl V2ScoredRefusal {
    /// The refusal's wire code.
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "invalid_scored_limit",
            _ => "invalid_scored_selection",
        }
    }

    /// The refusal's message, Swift's text byte for byte.
    pub fn message(self) -> &'static str {
        match self {
            Self::DryRunSelections => "A dry run takes no selections; send selections only with apply: true.",
            Self::DuplicateSource => "Apply may select each source once; a source was named under two results.",
            Self::InvalidSelection => "Apply requires explicit visible result and source revision selections.",
            Self::InvalidLimit => "Scorer review limit must be at most 500.",
        }
    }
}
