// reduction_signals/hamming_distance.rs
//
// The `HammingDistance` trait.

/// The `hamming_distance` accessor on `RecallScoreVector`. The GLK vector lane
/// stores its score as `(256 - distance) / 256`, so the integer distance is
/// `256 - round(vector * 256)`; a hit with no vector contribution (vector == 0)
/// is the sentinel (distance 256 → similarity 0).
pub(super) trait HammingDistance {
    fn hamming_distance(&self) -> i32;
}
