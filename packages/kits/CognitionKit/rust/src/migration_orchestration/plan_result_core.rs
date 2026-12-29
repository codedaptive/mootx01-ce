/// One plan's full per-plan result, in input order.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanResultCore {
    pub name: String,
    pub branch_id: String,
    pub recall_overlap: f32,
    pub mean_reciprocal_rank: f32,
    pub lost: Vec<String>,
}
