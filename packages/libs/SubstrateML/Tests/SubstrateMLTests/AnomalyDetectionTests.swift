// AnomalyDetectionTests.swift
//
// Statistical anomaly scoring per cookbook § 8.13. swift-testing peer
// suite for Sources/SubstrateML/AnomalyDetection.swift.
//
// This suite asserts the behavior set the file documents: classic z-score, rolling z-score,
// the MAD-based modified z-score (robust to outliers), and the
// |z| ≥ threshold rule. Float32 comparisons use a 1e-5 tolerance.
//
// Isolation strategy:
//   rollingZScore() and rollingModifiedZScore() call Intellectus.report()
//   whenever the window is non-empty. Tests with non-empty windows use
//   GlobalTestLock.shared.withSharedLock { }, waiting while VizGraphSignalTests
//   holds it exclusive to enable monitoring and count a sink.
//   Pure-math functions (zScore, modifiedZScore, isAnomalous) and the
//   empty-window early-return path are exempt.

import Testing
@testable import SubstrateML

@Suite("AnomalyDetection")
struct AnomalyDetectionTests {

    private let tol: Float32 = 1e-5

    @Test("z-score is (value − mean) / stddev")
    func zScoreBasic() {
        #expect(abs(AnomalyDetection.zScore(value: 5, mean: 3, stddev: 2) - 1.0) < tol)
        #expect(abs(AnomalyDetection.zScore(value: 3, mean: 3, stddev: 2)) < tol)
    }

    @Test("z-score is zero when stddev is zero")
    func zScoreZeroStddev() {
        #expect(AnomalyDetection.zScore(value: 5, mean: 3, stddev: 0) == 0)
    }

    @Test("rolling z-score over an empty window is zero")
    func rollingZScoreEmptyWindow() {
        #expect(AnomalyDetection.rollingZScore(window: [], current: 5) == 0)
    }

    @Test("rolling z-score over a constant window is zero (no spread)")
    func rollingZScoreConstantWindow() async {
        // rollingZScore() calls Intellectus.report() on non-empty windows — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            #expect(AnomalyDetection.rollingZScore(window: [4, 4, 4, 4], current: 9) == 0)
        }
    }

    @Test("rolling z-score flags a value far from the window mean")
    func rollingZScoreFlagsOutlier() async {
        // rollingZScore() calls Intellectus.report() (two calls here) — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            // window mean 3, population variance 2, stddev √2 ≈ 1.4142.
            let z = AnomalyDetection.rollingZScore(window: [1, 2, 3, 4, 5], current: 3)
            #expect(abs(z) < tol)                       // the mean scores 0
            let zHigh = AnomalyDetection.rollingZScore(window: [1, 2, 3, 4, 5], current: 5)
            #expect(zHigh > 1.0)                          // (5−3)/1.414 ≈ 1.414
        }
    }

    @Test("modified z-score is zero when MAD is zero")
    func modifiedZScoreZeroMAD() {
        #expect(AnomalyDetection.modifiedZScore(value: 5, median: 3, mad: 0) == 0)
    }

    @Test("modified z-score applies the 0.6745 consistency constant")
    func modifiedZScoreConstant() {
        // 0.6745 * (5 − 3) / 1 = 1.349.
        let z = AnomalyDetection.modifiedZScore(value: 5, median: 3, mad: 1)
        #expect(abs(z - 1.349) < tol)
    }

    @Test("rolling modified z-score is zero for a flat window")
    func rollingModifiedZScoreFlat() async {
        // rollingModifiedZScore() calls Intellectus.report() on non-empty windows — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            #expect(AnomalyDetection.rollingModifiedZScore(window: [3, 3, 3, 3, 3], current: 3) == 0)
        }
    }

    @Test("rolling modified z-score takes the upper middle element for an even-length window")
    func rollingModifiedZScoreEvenWindowUsesUpperMiddle() async {
        // rollingModifiedZScore() calls Intellectus.report() on non-empty windows — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            // Window [4, 1, 3, 2] has count 4. Median and MAD index the sorted buffer at
            // count / 2 = 2 and do not average the two middle elements.
            //   sorted:       [1, 2, 3, 4]  → median = sorted[2] = 3
            //   |x − 3|:      [1, 2, 0, 1]  → sorted [0, 1, 1, 2] → MAD = sorted[2] = 1
            //   score = 0.6745 × (5 − 3) / 1
            let score = AnomalyDetection.rollingModifiedZScore(window: [4, 1, 3, 2], current: 5)
            let expected: Float32 = 0.6745 * (5 - 3) / 1
            #expect(score == expected)
            // The averaged-middle convention (median 2.5, MAD 1.0) would give 1.68625.
            #expect(abs(score - 1.68625) > tol)
        }
    }

    @Test("the |z| ≥ threshold rule fires at and above the threshold")
    func isAnomalousThreshold() {
        #expect(AnomalyDetection.isAnomalous(zScore: 3.0))           // default 3.0, inclusive
        #expect(AnomalyDetection.isAnomalous(zScore: -3.5))          // sign-independent
        #expect(AnomalyDetection.isAnomalous(zScore: 2.9) == false)
        #expect(AnomalyDetection.isAnomalous(zScore: 1.0, threshold: 0.5))
    }
}
