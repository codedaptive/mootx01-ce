// FFT.swift
// This file is over 150 lines because of the algorithm's notes: its header, property and performance notes.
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
// IEEE-754 Double output. It is the only FFT in the port: NeuronKit's
// rhythm lens calls `FFT.forward` directly.
//
// CONSTITUTIONAL: FFT input length must be a power of two. The
// cookbook's typical window (1024 samples) satisfies this. For
// non-power-of-two windows, the caller pads with zeros to the
// next power of two; the reference implements only power-of-two lengths;
// Bluestein's algorithm for arbitrary sizes is not implemented.

import Foundation
import SubstrateTypes

// MARK: - FFT

public enum FFT {

    /// Cooley-Tukey radix-2 decimation-in-time forward FFT.
    /// Input length must be a power of two. Output length equals
    /// input length.
    ///
    /// For real input, the spectrum is conjugate-symmetric:
    /// `spectrum[N - k] = conjugate(spectrum[k])`. The caller
    /// reads only `spectrum[0..N/2]` for the unique frequencies.
    ///
    /// Algorithm:
    ///   1. Bit-reversal permutation of the input.
    ///   2. log₂(N) butterfly stages, each combining N/2 pairs
    ///      with twiddle factors `exp(-2πi k / m)` for stage size m.
    ///
    /// Cost: O(N log N) operations, O(N) memory.
    public static func forward(real input: [Double]) -> [Complex] {
        let n = input.count
        precondition(n > 0 && (n & (n - 1)) == 0,
                     "FFT input length must be a positive power of two")

        // Step 1: bit-reverse permutation into a complex buffer.
        var buffer = [Complex](repeating: .zero, count: n)
        let bits = log2Floor(n)
        for i in 0..<n {
            let j = bitReverse(i, width: bits)
            buffer[j] = Complex(real: input[i], imag: 0)
        }

        // Step 2: butterfly stages. Stage `s` has half-size m/2
        // where m = 2^(s+1), s in 0..<bits.
        var m = 2
        while m <= n {
            let halfM = m / 2
            // Principal twiddle for this stage: exp(-2πi / m).
            let theta = -2.0 * Double.pi / Double(m)
            let wMReal = Foundation.cos(theta)
            let wMImag = Foundation.sin(theta)

            var k = 0
            while k < n {
                // Reset twiddle to w^0 = 1+0i at the start of each
                // group of `m` elements.
                var wReal = 1.0
                var wImag = 0.0
                for j in 0..<halfM {
                    let evenIdx = k + j
                    let oddIdx = k + j + halfM
                    // t = w * buffer[oddIdx]
                    let oddVal = buffer[oddIdx]
                    let tReal = wReal * oddVal.real - wImag * oddVal.imag
                    let tImag = wReal * oddVal.imag + wImag * oddVal.real
                    let evenVal = buffer[evenIdx]
                    buffer[evenIdx] = Complex(
                        real: evenVal.real + tReal,
                        imag: evenVal.imag + tImag
                    )
                    buffer[oddIdx] = Complex(
                        real: evenVal.real - tReal,
                        imag: evenVal.imag - tImag
                    )
                    // Advance twiddle: w *= wM
                    let newWReal = wReal * wMReal - wImag * wMImag
                    let newWImag = wReal * wMImag + wImag * wMReal
                    wReal = newWReal
                    wImag = newWImag
                }
                k += m
            }
            m *= 2
        }

        return buffer
    }

    /// Compute the magnitude spectrum of a real-input series.
    /// Returns `[magnitude(spectrum[k]) for k in 0..N]`.
    public static func magnitudeSpectrum(real input: [Double]) -> [Double] {
        return forward(real: input).map { $0.magnitude }
    }

    // MARK: - Helpers

    @usableFromInline
    static func bitReverse(_ x: Int, width: Int) -> Int {
        var v = x
        var r = 0
        for _ in 0..<width {
            r = (r << 1) | (v & 1)
            v >>= 1
        }
        return r
    }

    @usableFromInline
    static func log2Floor(_ x: Int) -> Int {
        precondition(x > 0, "log2Floor undefined for non-positive")
        var v = x
        var r = 0
        while v > 1 {
            v >>= 1
            r += 1
        }
        return r
    }
}

// MARK: - Properties (informally verified)
//
//   linearity:      FFT(α·x + β·y) = α·FFT(x) + β·FFT(y)
//   conjugate sym:  real input ⇒ spectrum[N-k] = conj(spectrum[k])
//   Parseval:       sum(|x[n]|²) = (1/N) · sum(|X[k]|²)
//   pure DC input:  forward([1, 1, 1, 1]) yields [4, 0, 0, 0]
//                   (spectrum bin 0 = sum; all others zero)
//   pure tone:      a sine wave at bin k produces magnitude peak
//                   at bin k AND bin N-k (mirror); the rhythm
//                   analyzer reads the lower-half peak only.
//
// MARK: - Performance budget
//
// Cookbook § 8.10: O(N log N), ~10 µs at N=1024 on Apple Silicon.
// The scalar FFT's N=1024 cost is not measured in this zone; the cookbook
// estimate is about 10 µs (estimate only). This scalar
// path is the only implementation; neither port has an accelerated one.
// Conformance is bit-identical output, not wall-clock parity.
