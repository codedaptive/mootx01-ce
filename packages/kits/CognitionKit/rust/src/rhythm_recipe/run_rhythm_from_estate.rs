use super::{run_rhythm, RhythmOutput};

/// Estate-driven Rhythm entry point. Reads the fingerprint bit-activity series
/// through the GLK layer boundary (B-1), then runs the FFT lens.
///
/// Parameters:
/// - `bit`: fingerprint bit index in `[0, 255]`.
/// - `bucket_seconds`: width of each time bucket in seconds (≥ 1).
/// - `bucket_count`: number of buckets to read.
/// - `ending_at`: upper bound of the newest bucket (epoch seconds —
///   deterministic clock, never read system time here).
/// - `top_k`: maximum dominant periods to return.
///
/// # Errors
///
/// Returns `VerbDispatchError` for stale handles, `bit > 255`,
/// or `bucket_seconds < 1`.
pub fn run_rhythm_from_estate(
    coord: &genius_locus_kit::coordinator::EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    bit: usize,
    bucket_seconds: i64,
    bucket_count: usize,
    ending_at: i64,
    top_k: usize,
) -> Result<RhythmOutput, genius_locus_kit::coordinator::VerbDispatchError> {
    // Read the bit series through the GLK layer boundary (B-1).
    let buckets = coord.fingerprint_bit_series(handle, bit, bucket_seconds, bucket_count, ending_at)?;
    let bucket_duration_seconds = bucket_seconds as f64;
    Ok(run_rhythm(&buckets, bucket_duration_seconds, top_k))
}
