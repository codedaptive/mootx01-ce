// benchmark_scoring/benchmark_score.rs
//
// The `BenchmarkScore` struct.

/// The scored metrics — the `BenchmarkReport` fields that are a pure
/// function of the recall results (everything except `branch_id` and
/// `evaluated_at`, supplied by the caller).
#[derive(Debug, Clone, PartialEq)]
pub struct BenchmarkScore {
    pub query_count: usize,
    pub recall_overlap: f32,
    pub recall_precision: f32,
    pub mean_reciprocal_rank: f32,
    pub not_found_in_branch: Vec<String>,
    pub new_in_branch: Vec<String>,
}
