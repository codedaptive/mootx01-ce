//! Inherent impl of `ConflictOutcomeKind`: its stable spelling.

use super::ConflictOutcomeKind;

impl ConflictOutcomeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidInput => "invalid_input",
            Self::Irrelevant => "irrelevant",
            Self::Agreement => "agreement",
            Self::CompatiblePlurality => "compatible_plurality",
            Self::HistoricalSuccession => "historical_succession",
            Self::ProvenContradiction => "proven_contradiction",
            Self::CandidateReview => "candidate_review",
        }
    }
}
