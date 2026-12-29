// fft/analyze_fingerprints.rs
//
// `analyze_fingerprints`: Extract the binary series for a given fingerprint bit position across an
// ordered slice of AmbientSample fingerprints, then analyze.

use substrate_types::fingerprint256::Fingerprint256;

use super::{analyze, RhythmResult};

/// Extract the binary series for a given fingerprint bit position
/// across an ordered slice of AmbientSample fingerprints, then
/// analyze. Convenience wrapper around `analyze`.
pub fn analyze_fingerprints(
    fingerprints: &[Fingerprint256],
    block: usize,
    bit_position: usize,
    bucket_duration_seconds: f64,
) -> RhythmResult {
    assert!(block < 4, "block must be 0..3");
    assert!(bit_position < 64, "bit position within block must be 0..63");
    let absolute_bit = block * 64 + bit_position;
    let series: Vec<f64> = fingerprints
        .iter()
        .map(|fp| if fp.bit(absolute_bit) { 1.0 } else { 0.0 })
        .collect();
    analyze(&series, bucket_duration_seconds)
}
