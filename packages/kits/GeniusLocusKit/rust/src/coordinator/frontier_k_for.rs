//! `EstateCoordinator::frontier_k_for`: The request's frontier K: the per-call override, else the
//! Shape's, else `min(max(limit * 4, 64), 256)`; every override clamped to `[FRONTIER_K_FLOOR,
//! FRONTIER_K_CEILING]`, so no caller can request an unbounded scan.

use super::*;

impl EstateCoordinator {
    /// The request's frontier K: the per-call override, else the Shape's,
    /// else `min(max(limit * 4, 64), 256)`; every override clamped to
    /// `[FRONTIER_K_FLOOR, FRONTIER_K_CEILING]`, so no caller can request an
    /// unbounded scan.
    pub(crate) fn frontier_k_for(request: &GLKRecallRequest) -> usize {
        let computed_frontier_k = request.limit.saturating_mul(4).clamp(64, 256);
        if let Some(req_override) = request.frontier_k {
            // Per-call override wins; clamp to the engine envelope.
            req_override.clamp(RecallShape::FRONTIER_K_FLOOR, RecallShape::FRONTIER_K_CEILING)
        } else {
            request
                .recall_shape
                .as_ref()
                .map(|s| s.effective_frontier_k(computed_frontier_k))
                .unwrap_or(computed_frontier_k)
        }
    }
}
