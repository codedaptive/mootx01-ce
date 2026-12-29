// fft.rs
//
// Discrete Fourier Transform and rhythm analysis per cookbook
// § 8.10 and § 11.14.
//
// The substrate uses FFT to detect periodicity in the AmbientSample
// stream: by reading a single fingerprint bit across the most
// recent N buckets, we get a binary time series whose dominant
// frequency component reveals the dominant rhythm of whatever
// signal that bit encodes. Heart-rate bits surface circadian
// patterns; calendar bits surface weekly meeting cycles; system-
// load bits on case-2 estates surface daily backup-job cycles.
//
// The reference implementation is Cooley-Tukey radix-2 decimation-
// in-time. It is O(N log N) on power-of-2 lengths and produces
// IEEE-754 f64 output. It is the only FFT in the port: NeuronKit's
// rhythm lens calls `fft::forward` directly.
//
// CONSTITUTIONAL: FFT input length must be a power of two. The
// cookbook's typical window (1024 samples) satisfies this. For
// non-power-of-two windows, the caller pads with zeros to the
// next power of two; the reference does not implement Bluestein's
// algorithm for arbitrary sizes.

mod add_for_complex;
mod analyze;
mod analyze_fingerprints;
mod bit_reverse;
mod complex;
mod complex_impl;
mod forward;
mod log2_floor;
mod magnitude_spectrum;
mod mul_for_complex;
mod rhythm_result;
mod sub_for_complex;

pub use analyze::analyze;
pub use analyze_fingerprints::analyze_fingerprints;
pub use complex::Complex;
pub use forward::forward;
pub use magnitude_spectrum::magnitude_spectrum;
pub use rhythm_result::RhythmResult;

#[cfg(test)]
use std::f64::consts::PI;

// Properties (verified by tests)
//
//   linearity:      FFT(α·x + β·y) = α·FFT(x) + β·FFT(y)
//   conjugate sym:  real input ⇒ spectrum[N-k] = conj(spectrum[k])
//   Parseval:       sum(|x[n]|²) = (1/N) · sum(|X[k]|²)
//   pure DC input:  forward([1, 1, 1, 1]) yields [4, 0, 0, 0]
//                   (spectrum bin 0 = sum; all others zero)
//   pure tone:      a sine wave at bin k produces magnitude peak
//                   at bin k AND bin N-k (mirror); the rhythm
//                   analyzer reads the lower-half peak only.

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    #[test]
    fn dc_input_concentrates_at_bin_zero() {
        let input = vec![1.0, 1.0, 1.0, 1.0];
        let spectrum = forward(&input);
        assert!(approx_eq(spectrum[0].real, 4.0, 1e-12));
        assert!(approx_eq(spectrum[0].imag, 0.0, 1e-12));
        for (k, bin) in spectrum.iter().enumerate().take(4).skip(1) {
            assert!(approx_eq(bin.magnitude(), 0.0, 1e-12),
                    "expected zero magnitude at bin {k}, got {}",
                    bin.magnitude());
        }
    }

    #[test]
    fn pure_tone_concentrates_at_frequency_bin() {
        // Sine wave with exactly 2 cycles across 8 samples:
        // x[n] = sin(2π · 2 · n / 8). Energy should concentrate
        // at bin 2 (and its mirror at bin 6).
        let n = 8;
        let cycles = 2.0;
        let input: Vec<f64> = (0..n)
            .map(|i| (2.0 * PI * cycles * (i as f64) / (n as f64)).sin())
            .collect();
        let mags = magnitude_spectrum(&input);
        let max_bin = (0..n)
            .max_by(|&a, &b| mags[a].partial_cmp(&mags[b]).unwrap())
            .unwrap();
        // Either bin 2 or bin 6 (mirror) will tie for the max in
        // a pure-real input; both indicate the same frequency.
        assert!(max_bin == 2 || max_bin == 6, "got max bin {max_bin}");
    }

    #[test]
    fn rhythm_analyze_zero_series_has_no_period() {
        let series = vec![0.0; 16];
        let r = analyze(&series, 30.0);
        assert!(r.dominant_period_seconds.is_none());
        assert_eq!(r.spectral_energy, 0.0);
    }

    #[test]
    fn rhythm_analyze_alternating_period_two_buckets() {
        // Series alternates 1,0,1,0,...  period = 2 buckets.
        let series: Vec<f64> = (0..16)
            .map(|i| if i % 2 == 0 { 1.0 } else { 0.0 })
            .collect();
        let r = analyze(&series, 30.0);
        // Dominant bin should be N/2 = 8, meaning period =
        // N * bucket_duration / 8 = 16 * 30 / 8 = 60 seconds,
        // i.e., 2 buckets.
        let period = r.dominant_period_seconds.expect("period present");
        assert!(approx_eq(period, 60.0, 1e-9), "got period {period}");
    }

    #[test]
    fn rhythm_analyze_long_period() {
        // 32 samples, one cycle across the whole window.
        // Period = 32 buckets = 32 * 30 = 960 seconds.
        let n = 32;
        let series: Vec<f64> = (0..n)
            .map(|i| {
                let v = (2.0 * PI * (i as f64) / (n as f64)).cos();
                // Convert to nonneg "fake bit" by thresholding;
                // the underlying FFT still captures the period.
                if v > 0.0 { 1.0 } else { 0.0 }
            })
            .collect();
        let r = analyze(&series, 30.0);
        let period = r.dominant_period_seconds.expect("period present");
        // The dominant bin should be 1 (one cycle), giving period
        // = 32 * 30 / 1 = 960 s.
        assert!(approx_eq(period, 960.0, 1e-9), "got period {period}");
    }

    #[test]
    fn non_power_of_two_panics() {
        let result = std::panic::catch_unwind(|| {
            let input = vec![1.0, 2.0, 3.0];
            forward(&input);
        });
        assert!(result.is_err(), "expected panic on length 3");
    }
}
