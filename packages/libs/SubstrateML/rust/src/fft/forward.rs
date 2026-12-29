// fft/forward.rs
//
// `forward`.

use std::f64::consts::PI;

use super::bit_reverse::bit_reverse;
use super::log2_floor::log2_floor;
use super::Complex;

// ========================================================
// FFT
// ========================================================

/// Cooley-Tukey radix-2 decimation-in-time forward FFT. Input
/// length must be a power of two. Output length equals input
/// length.
///
/// For real input, the spectrum is conjugate-symmetric:
/// `spectrum[N - k] = conjugate(spectrum[k])`. The caller reads
/// only `spectrum[0..N/2]` for the unique frequencies.
///
/// Algorithm:
///   1. Bit-reversal permutation of the input.
///   2. log₂(N) butterfly stages, each combining N/2 pairs with
///      twiddle factors `exp(-2πi k / m)` for stage size m.
///
/// Cost: O(N log N) operations, O(N) memory.
pub fn forward(input: &[f64]) -> Vec<Complex> {
    let n = input.len();
    assert!(n > 0 && (n & (n - 1)) == 0,
            "FFT input length must be a positive power of two");

    // Step 1: bit-reverse permutation into a complex buffer.
    let bits = log2_floor(n);
    let mut buffer = vec![Complex::ZERO; n];
    for (i, &sample) in input.iter().enumerate() {
        let j = bit_reverse(i, bits);
        buffer[j] = Complex::new(sample, 0.0);
    }

    // Step 2: butterfly stages. Stage `s` has half-size m/2 where
    // m = 2^(s+1), s in 0..bits.
    let mut m = 2usize;
    while m <= n {
        let half_m = m / 2;
        // Principal twiddle for this stage: exp(-2πi / m).
        let theta = -2.0 * PI / (m as f64);
        let w_m_real = theta.cos();
        let w_m_imag = theta.sin();

        let mut k = 0usize;
        while k < n {
            // Reset twiddle to w^0 = 1+0i at the start of each
            // group of `m` elements.
            let mut w_real = 1.0f64;
            let mut w_imag = 0.0f64;
            for j in 0..half_m {
                let even_idx = k + j;
                let odd_idx = k + j + half_m;
                // t = w * buffer[odd_idx]
                let odd_val = buffer[odd_idx];
                let t_real = w_real * odd_val.real - w_imag * odd_val.imag;
                let t_imag = w_real * odd_val.imag + w_imag * odd_val.real;
                let even_val = buffer[even_idx];
                buffer[even_idx] = Complex::new(
                    even_val.real + t_real,
                    even_val.imag + t_imag,
                );
                buffer[odd_idx] = Complex::new(
                    even_val.real - t_real,
                    even_val.imag - t_imag,
                );
                // Advance twiddle: w *= w_m
                let new_w_real = w_real * w_m_real - w_imag * w_m_imag;
                let new_w_imag = w_real * w_m_imag + w_imag * w_m_real;
                w_real = new_w_real;
                w_imag = new_w_imag;
            }
            k += m;
        }
        m *= 2;
    }

    buffer
}
