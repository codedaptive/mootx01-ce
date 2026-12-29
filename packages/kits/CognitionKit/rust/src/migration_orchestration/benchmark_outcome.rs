/// The recall-fidelity outcome a substrate returns for one branch.
/// `not_found` is keyed by minted (corpus) id.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchmarkOutcome {
    pub recall_overlap: f32,
    pub mean_reciprocal_rank: f32,
    pub not_found: Vec<String>,
}
