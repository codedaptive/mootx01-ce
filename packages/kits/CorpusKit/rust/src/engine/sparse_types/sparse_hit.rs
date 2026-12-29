// sparse_hit.rs: `SparseHit`, the consumer-facing normalised sparse score.

/// Consumer-facing sparse hit: item ID + normalised impact score.
///
/// `impact` is an `f32` here (post-normalisation, for presentation
/// to fusion or to the caller). The raw integer lives in
/// `ImpactPosting` on the critical path.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseHit {
    pub item_id: String,
    pub impact: f32,
}

impl SparseHit {
    pub fn new(item_id: impl Into<String>, impact: f32) -> Self {
        SparseHit {
            item_id: item_id.into(),
            impact,
        }
    }
}
