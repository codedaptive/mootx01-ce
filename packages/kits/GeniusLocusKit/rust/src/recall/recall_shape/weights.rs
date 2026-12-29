// RecallShape weight resolution: per-lane weights, defaults, anti-similarity
// and the frontier override.

use super::RecallShape;

impl RecallShape {
    /// The signed weight for a lane key. Returns `default_weight(lane_key)` for
    /// any key absent from `lane_weights` — `1.0` for every key except
    /// `SIGNAL_VECTOR`, whose default is `0`.
    pub fn weight(&self, lane_key: &str) -> f32 {
        self.lane_weights
            .get(lane_key)
            .copied()
            .unwrap_or_else(|| Self::default_weight(lane_key))
    }

    /// The weight a lane key carries when no shape and no provisioned default
    /// names it. `1.0` (neutral) for every key except `SIGNAL_VECTOR`, which
    /// defaults to `0`: the whole-record vector column (Hamming + dense) is out
    /// of the fused score by ruling (Encoder Rerank Program — the span rerank
    /// stage carries the semantic signal) and a shape brings it back by setting
    /// the key explicitly. The coordinator's weight resolvers and `weight` both
    /// read this, so they agree.
    pub fn default_weight(lane_key: &str) -> f32 {
        if lane_key == Self::SIGNAL_VECTOR { 0.0 } else { 1.0 }
    }

    /// The signed weight for `lane_key` from an optional shape: the shape's
    /// weight when present, `default_weight` otherwise. The one resolver every
    /// coordinator read site uses so a `None` shape and an empty shape agree.
    pub fn weight_or_default(shape: &Option<RecallShape>, lane_key: &str) -> f32 {
        match shape {
            Some(s) => s.weight(lane_key),
            None => Self::default_weight(lane_key),
        }
    }

    /// Whether the given dense lane key inverts its objective to FARTHEST
    /// (anti-similarity). Returns `false` for any key not in
    /// `anti_similar_lanes` — an empty set keeps every lane nearest (the
    /// back-compat default).
    pub fn is_anti_similar(&self, lane_key: &str) -> bool {
        self.anti_similar_lanes.contains(lane_key)
    }

    /// Resolve the effective candidate-pool depth for a computed engine default.
    /// `None` override returns the default unchanged; a set override is clamped to
    /// `[FRONTIER_K_FLOOR, FRONTIER_K_CEILING]`.
    pub fn effective_frontier_k(&self, engine_default: usize) -> usize {
        match self.frontier_k {
            None => engine_default,
            Some(o) => o.clamp(Self::FRONTIER_K_FLOOR, Self::FRONTIER_K_CEILING),
        }
    }
}
