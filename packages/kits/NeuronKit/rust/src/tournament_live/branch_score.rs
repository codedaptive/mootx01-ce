// tournament_live/branch_score.rs
//
// The `BranchScore` struct.

use crate::benchmark_live::BenchmarkReport;

/// A ranked survivor: the branch id, its benchmark report, and the combined
/// score (`recall_overlap * mean_reciprocal_rank`).
#[derive(Debug, Clone, PartialEq)]
pub struct BranchScore {
    pub branch_id: String,
    pub report: BenchmarkReport,
    pub combined_score: f32,
}
