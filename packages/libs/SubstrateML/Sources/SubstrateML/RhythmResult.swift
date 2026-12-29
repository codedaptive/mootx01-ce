// RhythmResult.swift
//
// Part of the FFT and rhythm analysis primitive; the overview is in FFT.swift.

import Foundation
import SubstrateTypes

// MARK: - Rhythm analysis (cookbook § 8.10 / § 11.14)

/// Result of rhythm analysis over a binary time series extracted
/// from one fingerprint bit across N AmbientSamples.
///
/// `dominantPeriodSeconds` is `nil` when no dominant period can
/// be identified (e.g., the series is constant or all energy
/// concentrates at DC). The cookbook recommends treating a nil
/// dominant period as "no rhythm" rather than a default value.
public struct RhythmResult: Sendable, Hashable {
    public let dominantPeriodSeconds: Double?
    public let spectralEnergy: Double
    public let windowBuckets: Int
    public let bucketDurationSeconds: Double

    public init(dominantPeriodSeconds: Double?,
                spectralEnergy: Double,
                windowBuckets: Int,
                bucketDurationSeconds: Double) {
        self.dominantPeriodSeconds = dominantPeriodSeconds
        self.spectralEnergy = spectralEnergy
        self.windowBuckets = windowBuckets
        self.bucketDurationSeconds = bucketDurationSeconds
    }
}
