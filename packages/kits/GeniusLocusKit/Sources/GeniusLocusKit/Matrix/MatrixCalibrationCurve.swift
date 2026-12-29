// MatrixCalibrationCurve.swift
//
// Per-model LLM calibration curves (cookbook §6.6).
//
// A calibration curve maps a model's claimed confidence into its
// empirical success rate. A proposal carrying claimed 0.8 from a
// model whose 0.8 bucket has historically resolved at 0.6 is deflated
// to 0.6 for downstream decision-making.
//
// Twenty equal-width buckets cover [0.0, 1.0). Each bucket holds a
// rolling success rate updated incrementally on every observed
// outcome. The curve is keyed by model identifier and ships with the
// matrix tier so consumers can correct overconfidence on the fly.
//
// Decay (math treatise §8):
//   Observations lose influence over time via a 30-day half-life.
//   Decay is lazy — applied at write time, not on a schedule.
//   The multiplicative factor `0.5^(elapsed / halfLife)` is applied
//   to each bucket's `count`, reducing the weight of old observations
//   without changing the bucket's current success rate. On the next
//   `record` call the decayed count participates in the running mean
//   at its reduced weight. A model that was last updated 30 days ago
//   loses half its historic influence before the new outcome lands.

import Foundation
import SubstrateML

// MARK: - Curve

/// Calibration curve for one model. Twenty buckets cover the unit
/// interval; each bucket tracks count and rolling success rate.
public struct MatrixCalibrationCurve: Sendable, Equatable, Codable {

    /// Number of buckets per cookbook §6.6: 20 buckets of 0.05 width.
    public static let bucketCount: Int = 20

    public private(set) var buckets: [MatrixCalibrationBucket]

    public init() {
        self.buckets = Array(
            repeating: MatrixCalibrationBucket(),
            count: Self.bucketCount
        )
    }

    package init(buckets: [MatrixCalibrationBucket]) {
        precondition(buckets.count == Self.bucketCount)
        self.buckets = buckets
    }

    /// Record one observation. Confidence is clamped to `[0, 1)` so
    /// the bucket index always lands in range.
    public mutating func record(
        claimedConfidence: Float,
        outcome: MatrixCalibrationOutcome
    ) {
        let clamped = max(0.0, min(0.99999, claimedConfidence))
        let idx = min(
            Self.bucketCount - 1,
            Int(clamped * Float(Self.bucketCount))
        )
        var bucket = buckets[idx]
        let oldCount = Float(bucket.count)
        bucket.count &+= 1
        let outcomeBit: Float = (outcome == .success) ? 1.0 : 0.0
        // Running mean: new_mean = old_mean * (n-1)/n + outcome / n.
        bucket.successRate =
            (bucket.successRate * oldCount + outcomeBit) / Float(bucket.count)
        buckets[idx] = bucket
    }

    /// Deflate (or inflate) a claimed confidence to the empirical
    /// success rate of its bucket. Buckets with zero observations
    /// pass the claimed value through unchanged — there is no
    /// evidence to override the model's claim.
    public func calibrate(claimedConfidence: Float) -> Float {
        let clamped = max(0.0, min(0.99999, claimedConfidence))
        let idx = min(
            Self.bucketCount - 1,
            Int(clamped * Float(Self.bucketCount))
        )
        let bucket = buckets[idx]
        return bucket.count > 0 ? bucket.successRate : claimedConfidence
    }

    /// Apply multiplicative decay to all buckets.
    ///
    /// `elapsedDays` is the time since the last update. `halfLifeDays`
    /// is 30 per math treatise §8. Decay is skipped for sub-day intervals
    /// to avoid floating-point noise on rapid successive calls. The factor
    /// comes from `SubstrateML.MatrixDecay.decayFactor`; days convert to
    /// seconds here because that function works in seconds.
    public mutating func applyDecay(
        elapsedDays: Double,
        halfLifeDays: Double = 30.0
    ) {
        guard elapsedDays >= 1.0 else { return }
        let factor = MatrixDecay.decayFactor(
            elapsedSeconds: elapsedDays * 86_400,
            halfLifeSeconds: halfLifeDays * 86_400
        )
        for i in 0..<buckets.count {
            buckets[i].applyDecay(factor: factor)
        }
    }
}
