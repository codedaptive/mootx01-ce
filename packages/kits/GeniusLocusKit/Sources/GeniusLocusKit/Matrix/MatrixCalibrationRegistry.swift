// MatrixCalibrationRegistry.swift
//
// The per-model registry of calibration curves. Per-model LLM calibration curves (cookbook §6.6);
// the curve and its decay model are described in MatrixCalibrationCurve.swift.

import Foundation

// MARK: - Curve registry

/// Per-model calibration curve registry. Keyed by stable model id
/// (e.g. "anthropic.claude-opus-4-7", "openai.gpt-4o"). The substrate
/// keeps one curve per id; cross-model calibration would mask
/// systematic per-model bias and is explicitly avoided.
public struct MatrixCalibrationRegistry: Sendable, Equatable, Codable {
    public private(set) var curves: [String: MatrixCalibrationCurve]

    /// Last-update timestamps keyed by model id.
    ///
    /// Stored as `Double` (seconds since reference date) for Codable
    /// simplicity. Used by `recordWithDecay` to compute elapsed time
    /// for the lazy decay pass. Decoded with `decodeIfPresent`; a missing
    /// key means no decay has been applied yet.
    public private(set) var updateTimestamps: [String: Double]

    public init() {
        self.curves = [:]
        self.updateTimestamps = [:]
    }

    package init(curves: [String: MatrixCalibrationCurve], updateTimestamps: [String: Double]) {
        self.curves = curves
        self.updateTimestamps = updateTimestamps
    }

    // MARK: Codable

    private enum CodingKeys: String, CodingKey {
        case curves
        case updateTimestamps
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        curves = try container.decode([String: MatrixCalibrationCurve].self, forKey: .curves)
        // A snapshot without this field decodes to no timestamps, so the first
        // write applies no decay (there is no prior history to decay).
        updateTimestamps = try container.decodeIfPresent(
            [String: Double].self,
            forKey: .updateTimestamps
        ) ?? [:]
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(curves, forKey: .curves)
        try container.encode(updateTimestamps, forKey: .updateTimestamps)
    }

    // MARK: Plain record (no decay)

    /// Record an observation against `modelID`. Creates the curve on
    /// first sight.
    public mutating func record(
        modelID: String,
        claimedConfidence: Float,
        outcome: MatrixCalibrationOutcome
    ) {
        var curve = curves[modelID] ?? MatrixCalibrationCurve()
        curve.record(claimedConfidence: claimedConfidence, outcome: outcome)
        curves[modelID] = curve
    }

    // MARK: Decay-aware record

    /// Apply 30-day-half-life decay then record one observation.
    ///
    /// Decay is computed lazily from the last recorded timestamp for
    /// `modelID` and the supplied `now`. If this is the first observation
    /// for the model, no decay is applied. After recording, `updateTimestamps`
    /// is advanced to `now` so the next call's decay window starts here.
    ///
    /// - Parameters:
    ///   - modelID: Stable model identifier.
    ///   - claimedConfidence: The model's claimed confidence, in `[0, 1)`.
    ///   - outcome: Observed result of the prediction.
    ///   - now: Current date (caller-supplied for determinism).
    ///   - halfLifeDays: Observation half-life in days (default 30 per §8).
    public mutating func recordWithDecay(
        modelID: String,
        claimedConfidence: Float,
        outcome: MatrixCalibrationOutcome,
        now: Date,
        halfLifeDays: Double = 30.0
    ) {
        var curve = curves[modelID] ?? MatrixCalibrationCurve()

        // Apply decay proportional to elapsed time since last update.
        if let lastTs = updateTimestamps[modelID] {
            let lastDate = Date(timeIntervalSinceReferenceDate: lastTs)
            let elapsedDays = now.timeIntervalSince(lastDate) / 86_400
            curve.applyDecay(elapsedDays: elapsedDays, halfLifeDays: halfLifeDays)
        }

        curve.record(claimedConfidence: claimedConfidence, outcome: outcome)
        curves[modelID] = curve
        updateTimestamps[modelID] = now.timeIntervalSinceReferenceDate
    }

    // MARK: Calibrate

    /// Calibrate one claimed confidence for one model. Unknown models
    /// pass through unchanged; the substrate cannot deflate what it
    /// has not yet observed.
    public func calibrate(
        modelID: String,
        claimedConfidence: Float
    ) -> Float {
        guard let curve = curves[modelID] else { return claimedConfidence }
        return curve.calibrate(claimedConfidence: claimedConfidence)
    }
}
