//! The ranking of one qualified migration candidate.
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2MigrationRanking {
    pub branch_id: Uuid,
    pub plan_name: String,
    pub combined_score: f64,
    pub recall_overlap: f64,
    pub mean_reciprocal_rank: f64,
}
