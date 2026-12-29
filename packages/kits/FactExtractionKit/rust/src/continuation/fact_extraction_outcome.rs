use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FactExtractionOutcome {
    Pending,
    Partial,
    Completed,
    CompletedEmpty,
    NotApplicable,
    NeedsSubdivision,
    Rejected,
    RetryScheduled,
    BlockedProvider,
    FilteredNegative,
}

impl FactExtractionOutcome {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::CompletedEmpty | Self::NotApplicable | Self::Rejected | Self::FilteredNegative
        )
    }
}
