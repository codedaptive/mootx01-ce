/// One plan's benchmark outcome, stripped of estate identity so the
/// ranking is a pure function.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanOutcome {
    pub name: String,
    pub recall_overlap: f32,
    pub mean_reciprocal_rank: f32,
    /// Concepts this plan lost (dropped ∪ benchmark not-found). Non-empty
    /// disqualifies the plan (C-13).
    pub lost: Vec<String>,
}
