//! `EstateCoordinator::union_best_pair_similarity`: The MMR similarity of two slots: 1.0 when both
//! sit in one container and chest-aware diversity is in force (ADR-027 D3), else the shingle
//! Jaccard over their sets, else the source-mask Jaccard when a body is unavailable.

use super::*;

impl EstateCoordinator {
    /// The MMR similarity of two slots: 1.0 when both sit in one container
    /// and chest-aware diversity is in force (ADR-027 D3), else the shingle
    /// Jaccard over their sets, else the source-mask Jaccard when a body is
    /// unavailable (the fallback rule).
    pub(super) fn union_best_pair_similarity(
        container_a: &Option<String>, container_b: &Option<String>,
        shingles_a: &Option<BTreeSet<String>>, shingles_b: &Option<BTreeSet<String>>,
        mask_a: u16, mask_b: u16,
    ) -> f32 {
        if let (Some(ca), Some(cb)) = (container_a, container_b) {
            if ca == cb {
                return 1.0;
            }
        }
        match (shingles_a, shingles_b) {
            (Some(a), Some(b)) => substrate_ml::shingle_similarity::similarity_sets(a, b),
            _ => Self::source_mask_jaccard(mask_a, mask_b),
        }
    }
}
