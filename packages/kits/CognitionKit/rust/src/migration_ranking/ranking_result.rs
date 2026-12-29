use super::{DisqualifiedCore, RankedPlan};

/// The ranking outcome.
#[derive(Debug, Clone, PartialEq)]
pub struct RankingResult {
    pub rankings: Vec<RankedPlan>,
    pub disqualified: Vec<DisqualifiedCore>,
    pub winner: Option<String>,
}
