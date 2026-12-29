use neuron_kit::rhythm;

use super::RhythmOutput;

/// FFT over `buckets` (one bool per time bucket) and return the top-k
/// dominant periodic activity patterns.
///
/// Empty `buckets` or `top_k == 0` yields an empty period list (B-8).
pub fn run_rhythm(
    buckets: &[bool],
    bucket_duration_seconds: f64,
    top_k: usize,
) -> RhythmOutput {
    let bucket_count = buckets.len();
    let periods = rhythm(buckets, bucket_duration_seconds, top_k);
    RhythmOutput { periods, bucket_count }
}
