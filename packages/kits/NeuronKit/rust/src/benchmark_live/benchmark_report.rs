// benchmark_live/benchmark_report.rs
//
// The `BenchmarkReport` struct.

/// Recall-fidelity report for a branch measured against an origin corpus
/// (spec B-7).
/// `not_found_in_branch` is the zero-tolerance migration-loss signal
/// (conformance C-13): any non-empty value disqualifies the branch from
/// tournament ranking downstream.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchmarkReport {
    /// The branch this report scores (its `BranchId` as a string).
    pub branch_id: String,
    pub query_count: usize,
    pub recall_overlap: f32,
    pub recall_precision: f32,
    pub mean_reciprocal_rank: f32,
    /// Concept ids in the corpus but absent from branch recall. MUST be
    /// empty for a conforming migration (C-13). Sorted (from the scorer).
    pub not_found_in_branch: Vec<String>,
    /// Concept ids found in branch recall but not in the corpus. Sorted.
    pub new_in_branch: Vec<String>,
    /// Caller-supplied evaluation instant (never a system clock — the fleet
    /// determinism rule; `now` is a parameter).
    pub evaluated_at: i64,
}
