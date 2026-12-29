// RhythmAnalysis.swift
//
// Part of the FFT and rhythm analysis primitive; the overview is in FFT.swift.

import Foundation
import SubstrateTypes

public enum RhythmAnalysis {

    /// Analyze rhythm from a binary time series. Input is a
    /// power-of-two length array of 0.0/1.0 values (one per
    /// AmbientSample bucket, in chronological order).
    ///
    /// `bucketDurationSeconds` is the AmbientSample bucket size
    /// (30.0 for system-30-sec buckets, 300.0 for 5-min buckets).
    ///
    /// Returns the dominant period in seconds and the total
    /// spectral energy excluding DC.
    public static func analyze(series: [Double],
                                bucketDurationSeconds: Double) -> RhythmResult {
        let n = series.count
        precondition(n > 0 && (n & (n - 1)) == 0,
                     "rhythm series length must be a positive power of two")
        precondition(bucketDurationSeconds > 0,
                     "bucket duration must be positive")

        let spectrum = FFT.forward(real: series)
        let magnitudes = spectrum.map { $0.magnitude }

        // Search the positive-frequency half excluding DC for the
        // dominant magnitude. The Nyquist bin sits at N/2; the
        // unique positive frequencies are bins 1..N/2 inclusive.
        let halfN = n / 2
        var bestBucket = 0
        var bestMag = 0.0
        for k in 1...halfN {
            if magnitudes[k] > bestMag {
                bestMag = magnitudes[k]
                bestBucket = k
            }
        }

        // Spectral energy excluding DC (bin 0).
        var energy = 0.0
        for k in 1..<n {
            energy += magnitudes[k]
        }

        // Dominant period: total span (N * bucket duration) divided
        // by dominant frequency bin. If no positive bin had energy,
        // there is no dominant period.
        let dominantPeriod: Double?
        if bestBucket == 0 || bestMag == 0.0 {
            dominantPeriod = nil
        } else {
            dominantPeriod = (Double(n) * bucketDurationSeconds) / Double(bestBucket)
        }

        return RhythmResult(
            dominantPeriodSeconds: dominantPeriod,
            spectralEnergy: energy,
            windowBuckets: n,
            bucketDurationSeconds: bucketDurationSeconds
        )
    }

    /// Extract the binary series for a given fingerprint bit
    /// position across an ordered list of AmbientSample
    /// fingerprints, then analyze. Convenience wrapper around
    /// `analyze(series:bucketDurationSeconds:)`.
    public static func analyze(fingerprints: [Fingerprint256],
                                block: Int,
                                bitPosition: Int,
                                bucketDurationSeconds: Double) -> RhythmResult {
        precondition((0..<4).contains(block),
                     "block must be 0..3")
        precondition((0..<64).contains(bitPosition),
                     "bit position within block must be 0..63")
        let absoluteBit = block * 64 + bitPosition
        let series = fingerprints.map { $0.bit(at: absoluteBit) ? 1.0 : 0.0 }
        return analyze(series: series,
                       bucketDurationSeconds: bucketDurationSeconds)
    }
}
