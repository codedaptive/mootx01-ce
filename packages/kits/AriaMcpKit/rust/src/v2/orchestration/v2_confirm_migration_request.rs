use uuid::Uuid;

/// A confirmation request. With a `winner_branch_id` it promotes that branch and
/// discards the listed ones. Without one it is a discard-only release of the
/// listed disqualified candidates, which is how a run's retained branches are
/// freed before the next run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ConfirmMigrationRequest {
    pub winner_branch_id: Option<Uuid>,
    pub discard_branch_ids: Vec<Uuid>,
    pub estate_id: Option<Uuid>,
}
