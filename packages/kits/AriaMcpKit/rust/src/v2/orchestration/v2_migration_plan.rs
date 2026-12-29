//! One candidate plan of a migration run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2MigrationPlan {
    pub name: String,
    pub room: String,
    pub lattice_code: String,
    pub embedding_model_id: String,
    pub sensitivity: Option<String>,
}
