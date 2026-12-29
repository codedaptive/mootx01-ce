// fft/analyze.rs
//
// `analyze`: Analyze rhythm from a binary time series.

use super::{forward, RhythmResult};

/// Analyze rhythm from a binary time series. Input is a
/// power-of-two length slice of 0.0/1.0 values (one per
/// AmbientSample bucket, in chronological order).
///
/// `bucket_duration_seconds` is the AmbientSample bucket size
/// (30.0 for system-30-sec buckets, 300.0 for 5-min buckets).
///
/// Returns the dominant period in seconds and the total spectral
/// energy excluding DC.
pub fn analyze(series: &[f64], bucket_duration_seconds: f64) -> RhythmResult {
    let n = series.len();
    assert!(n > 0 && (n & (n - 1)) == 0,
            "rhythm series length must be a positive power of two");
    assert!(bucket_duration_seconds > 0.0,
            "bucket duration must be positive");

    let spectrum = forward(series);
    let magnitudes: Vec<f64> = spectrum.iter().map(|c| c.magnitude()).collect();

    // Search the positive-frequency half excluding DC for the
    // dominant magnitude. The Nyquist bin sits at N/2; the
    // unique positive frequencies are bins 1..=N/2.
    let half_n = n / 2;
    let mut best_bucket = 0usize;
    let mut best_mag = 0.0f64;
    for (k, &mag) in magnitudes.iter().enumerate().take(half_n + 1).skip(1) {
        if mag > best_mag {
            best_mag = mag;
            best_bucket = k;
        }
    }

    // Spectral energy excluding DC (bin 0).
    let mut energy = 0.0f64;
    for m in magnitudes.iter().skip(1) {
        energy += *m;
    }

    // Dominant period: total span (N * bucket duration) divided
    // by dominant frequency bin. If no positive bin had energy,
    // there is no dominant period.
    let dominant_period = if best_bucket == 0 || best_mag == 0.0 {
        None
    } else {
        Some((n as f64) * bucket_duration_seconds / (best_bucket as f64))
    };

    RhythmResult {
        dominant_period_seconds: dominant_period,
        spectral_energy: energy,
        window_buckets: n,
        bucket_duration_seconds,
    }
}
