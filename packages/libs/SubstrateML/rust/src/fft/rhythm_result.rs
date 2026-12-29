// fft/rhythm_result.rs
//
// `RhythmResult`.

// ========================================================
// Rhythm analysis (cookbook § 8.10 / § 11.14)
// ========================================================

/// Result of rhythm analysis over a binary time series extracted
/// from one fingerprint bit across N AmbientSamples.
///
/// `dominant_period_seconds` is `None` when no dominant period can
/// be identified (e.g., the series is constant or all energy
/// concentrates at DC). The cookbook recommends treating None as
/// "no rhythm" rather than a default value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RhythmResult {
    pub dominant_period_seconds: Option<f64>,
    pub spectral_energy: f64,
    pub window_buckets: usize,
    pub bucket_duration_seconds: f64,
}
