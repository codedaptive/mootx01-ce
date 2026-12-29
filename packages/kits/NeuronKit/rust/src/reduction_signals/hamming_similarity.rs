// reduction_signals/hamming_similarity.rs
//
// The `hamming_similarity` function.

/// Vector closeness from an integer Hamming distance in `0..=256`:
/// `(256 - distance) / 256`. The `noHammingDistance` sentinel (< 0) → 0.
pub fn hamming_similarity(distance: i32) -> f64 {
    if distance < 0 {
        return 0.0; // sentinel → 0
    }
    let d = distance.min(256);
    (256 - d) as f64 / 256.0
}
