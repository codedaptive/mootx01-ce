//! The benchmark report of one migration candidate branch.
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2BenchmarkReport {
    pub branch_id: Uuid,
    pub query_count: u64,
    pub recall_overlap: f64,
    pub recall_precision: f64,
    pub mean_reciprocal_rank: f64,
    pub not_found_in_branch: Vec<String>,
    pub new_in_branch: Vec<String>,
    pub evaluated_at: String,
}
