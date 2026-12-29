// fft/magnitude_spectrum.rs
//
// `magnitude_spectrum`: Compute the magnitude spectrum of a real-input series.

use super::forward;

/// Compute the magnitude spectrum of a real-input series.
pub fn magnitude_spectrum(input: &[f64]) -> Vec<f64> {
    forward(input).iter().map(|c| c.magnitude()).collect()
}
