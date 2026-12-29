//! `EstateCoordinator::source_mask_jaccard`: Jaccard similarity between two source-lane bitsets.

use super::*;

impl EstateCoordinator {
    /// Jaccard similarity between two source-lane bitsets.
    ///
    /// The MMR similarity proxy for a pair where either candidate has no
    /// shingle set (a `Structured` / `BitmapOnly` recall, an empty body, or a
    /// candidate outside the frame-admissible pool): candidates sourced from
    /// the same lanes carry correlated signal, so penalising them raises
    /// topical diversity. Bit ordinals are the five candidate-supply lanes
    /// (see `union_best_source_masks`). Returns 0 when both
    /// masks are zero (no shared lane evidence — fully dissimilar).
    pub(super) fn source_mask_jaccard(a: u16, b: u16) -> f32 {
        let or_bits = a | b;
        if or_bits == 0 {
            return 0.0;
        }
        (a & b).count_ones() as f32 / or_bits.count_ones() as f32
    }
}
