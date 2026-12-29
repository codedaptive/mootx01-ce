/// A surviving plan's rank line.
#[derive(Debug, Clone, PartialEq)]
pub struct RankedPlan {
    pub name: String,
    pub recall_overlap: f32,
    pub mean_reciprocal_rank: f32,
    pub combined_score: f32,
}
