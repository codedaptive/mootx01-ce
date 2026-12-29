use uuid::Uuid;

/// The hunt boundary only accepts explicit estate selection. Search tuning is
/// server policy, so callers cannot use this operation to change its bounded
/// tiered-analysis profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ContradictionHuntRequest {
    pub estate_id: Option<Uuid>,
    pub limit: Option<usize>,
}
