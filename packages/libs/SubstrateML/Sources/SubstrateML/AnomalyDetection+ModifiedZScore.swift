// AnomalyDetection+ModifiedZScore.swift
//
// The median-absolute-deviation scores of `AnomalyDetection` (AnomalyDetection.swift).

import Foundation
import IntellectusLib

extension AnomalyDetection {
    /// Modified z-score using median absolute deviation. More
    /// robust to outliers and heavy-tailed distributions than
    /// the classic mean/stddev approach. The 0.6745 constant
    /// makes the score consistent with the normal-distribution
    /// z-score (so the same threshold applies on normal data).
    public static func modifiedZScore(value: Float32,
                                      median: Float32,
                                      mad: Float32) -> Float32 {
        guard mad > 0 else { return 0 }
        return 0.6745 * (value - median) / mad
    }

    /// Rolling modified z-score. Computes the median and MAD from sorted
    /// copies of the window; the caller's array is not modified.
    ///
    /// Even-length windows: the median and the MAD both take the UPPER
    /// middle element (`sorted[count / 2]`), not the mean of the two middle
    /// elements. Pinned by
    /// AnomalyDetectionTests.rollingModifiedZScoreEvenWindowUsesUpperMiddle.
    ///
    /// VizGraph telemetry: when monitoring is enabled, emits
    /// `VizGraphSignals.anomalyFlag` with the absolute modified z-score,
    /// tagged by estate, method ("modified_z_score"), and window size.
    /// Off-path is a single atomic-bool load.
    ///
    /// - Parameters:
    ///   - window: Historical baseline sample window.
    ///   - current: Value to score against the window.
    ///   - estate: Estate identifier for VizGraph telemetry.
    ///   - ts: Caller-supplied epoch seconds for telemetry.
    public static func rollingModifiedZScore(window: [Float32],
                                             current: Float32,
                                             estate: String = "",
                                             ts: Double = 0) -> Float32 {
        guard !window.isEmpty else { return 0 }
        // Sort a mutable copy of the window ascending; the caller's array is
        // not modified.
        // Ascending order for all non-NaN inputs.
        var sortedWindow = window
        sortedWindow.sort()
        // Upper middle for even counts: sorted[count / 2] is the larger of the
        // two middle elements, not their mean. Odd counts have one middle.
        let median = sortedWindow[sortedWindow.count / 2]
        var deviations = window.map { abs($0 - median) }
        deviations.sort()
        // MAD uses the same upper-middle convention as the median above.
        let mad = deviations[deviations.count / 2]
        let score = modifiedZScore(value: current, median: median, mad: mad)

        // VizGraph emit: anomaly.flag — modified z-score computation complete.
        // Method tag distinguishes this from the classic z-score path so the
        // Topology view can apply different highlighting rules for heavy-tailed
        // distributions (where modified z-score is more reliable).
        Intellectus.report(.metric(
            name: VizGraphSignals.anomalyFlag,
            value: Double(abs(score)),
            tags: [
                "estate": estate,
                "method": "modified_z_score",
                "window_size": "\(window.count)",
            ],
            ts: ts
        ))

        return score
    }
}
