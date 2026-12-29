// MatrixCalibrationBucket.swift
//
// One bucket of a calibration curve. Per-model LLM calibration curves (cookbook §6.6);
// the curve and its decay model are described in MatrixCalibrationCurve.swift.

import Foundation

// MARK: - Bucket

/// One bucket of one calibration curve. `count` is the effective
/// (possibly decayed) number of observations; `successRate` is the
/// running mean of 1.0 for success outcomes and 0.0 for failure.
public struct MatrixCalibrationBucket: Sendable, Equatable, Codable {
    public var count: Int32
    public var successRate: Float

    public init(count: Int32 = 0, successRate: Float = 0.0) {
        self.count = count
        self.successRate = successRate
    }

    /// Apply multiplicative decay to this bucket's effective count.
    ///
    /// `factor` is `0.5^(elapsedDays / halfLifeDays)`. Applying decay
    /// reduces the influence of past observations on future running-mean
    /// updates without changing the current success rate. A count that
    /// decays to zero means no historical evidence remains for this bucket.
    public mutating func applyDecay(factor: Double) {
        let decayed = Int32(max(0, (Double(count) * factor).rounded()))
        count = decayed
        // successRate is a rate, not a sum — it does not change under decay.
        // Only the observation weight (count) shrinks.
    }
}
