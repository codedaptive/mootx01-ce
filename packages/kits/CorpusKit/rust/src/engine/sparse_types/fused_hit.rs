// fused_hit.rs: `FusedHit`, the result carrier after cross-lane fusion.

use std::collections::HashMap;

use super::LaneTag;

/// Fused hit produced by cross-lane fusion (RRF or learned combiner).
///
/// `fused_score` is the combined score; `per_lane` carries the
/// individual lane contributions for explainability and ablation.
/// Lanes absent from `per_lane` contributed a score of zero.
///
/// The `per_lane` map uses `LaneTag` as key so the fusion layer can
/// index directly without string matching.
#[derive(Debug, Clone, PartialEq)]
pub struct FusedHit {
    pub item_id: String,
    pub fused_score: f32,
    /// Per-lane score breakdown. Empty map means all lanes contributed
    /// through the fused_score but the breakdown was not requested.
    pub per_lane: HashMap<LaneTag, f32>,
}

impl FusedHit {
    /// Construct with an empty per-lane breakdown.
    pub fn new(item_id: impl Into<String>, fused_score: f32) -> Self {
        FusedHit {
            item_id: item_id.into(),
            fused_score,
            per_lane: HashMap::new(),
        }
    }

    /// Construct with an explicit per-lane breakdown.
    pub fn with_lanes(
        item_id: impl Into<String>,
        fused_score: f32,
        per_lane: HashMap<LaneTag, f32>,
    ) -> Self {
        FusedHit {
            item_id: item_id.into(),
            fused_score,
            per_lane,
        }
    }
}
