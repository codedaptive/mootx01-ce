// tournament_live/disqualification_reason.rs
//
// The `DisqualificationReason` enum.

/// Why a branch was excluded from ranking.
#[derive(Debug, Clone, PartialEq)]
pub enum DisqualificationReason {
    /// The branch's benchmark found at least one missing concept (C-13).
    SilentLoss { not_found_count: usize },
}
