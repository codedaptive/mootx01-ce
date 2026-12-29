//! One disqualified migration candidate and the concepts it lost.
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct V2DisqualifiedMigration {
    pub branch_id: Uuid,
    pub plan_name: String,
    pub lost_concepts: Vec<String>,
}
