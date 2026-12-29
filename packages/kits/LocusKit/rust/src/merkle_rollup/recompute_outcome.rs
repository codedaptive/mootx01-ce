use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecomputeOutcome {
    pub completed: bool,
    pub finished_container_ids: Vec<Uuid>,
}
