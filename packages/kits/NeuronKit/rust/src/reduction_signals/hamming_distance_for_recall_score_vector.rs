// reduction_signals/hamming_distance_for_recall_score_vector.rs
//
// `HammingDistance` for `RecallScoreVector`.

use genius_locus_kit::recall::RecallScoreVector;

use super::hamming_distance::HammingDistance;

impl HammingDistance for RecallScoreVector {
    fn hamming_distance(&self) -> i32 {
        // vector lane normalized as (256 - d)/256 ⇒ d = 256 - vector*256.
        // Round to the nearest integer to invert the float division exactly on
        // the conformance vectors. Clamp into the valid 0..=256 band.
        let d = (256.0 - (self.vector as f64) * 256.0).round();
        (d as i32).clamp(0, 256)
    }
}
