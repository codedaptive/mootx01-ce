// FloatScanTests+Distance.swift
//
// FloatScan byte-level distances against the vector formulas and the resident
// kernel. The suite: FloatScanTests.swift; fixtures: FloatScanTests+Fixtures.swift.

import Testing
import Foundation
@testable import SynapseKit

extension FloatScanTests {
    @Test func distanceFromBytesMatchesTheVectorFormulas() {
        let probe: [Float] = [1, 2, 3]
        let bytes = bytesOf([4, 5, 6])
        #expect(scanDistance(probe, bytes, .dot) == -32)
        #expect(scanDistance(probe, bytes, .l2) == Float(27).squareRoot())
        let expected: Float = 1 - Swift.max(-1, Swift.min(1,
            Float(32) / (Float(14).squareRoot() * Float(77).squareRoot())))
        #expect(scanDistance(probe, bytes, .cosine) == expected)
        // A zero candidate has an undefined cosine: maximum-distance fallback.
        #expect(scanDistance(probe, bytesOf([0, 0, 0]), .cosine) == 1)
    }

    @Test func distanceFromBytesIsBitIdenticalToTheResidentKernel() {
        // Mixed signs, exact zeros and negative zeros (the cases where a
        // different summation seed would change a sign), over a width long
        // enough to expose any reordering of the accumulation.
        var rng = HNSWBuildRNG(state: 0x1234_5678_9abc_def0)
        var shapes: [([Float], [Float])] = []
        for dim in [1, 3, 7, 64, 129] {
            let a = (0..<dim).map { _ in rng.unit() }
            let b = (0..<dim).map { _ in rng.unit() }
            shapes.append((a, b))
        }
        shapes.append(([0, -0.0, 0], [-1, 2, 3]))
        shapes.append(([0, 0], [0, 0]))
        shapes.append(([-0.0, -0.0], [1, 1]))
        shapes.append(([1, 0], [0, 1]))
        for (probe, candidate) in shapes {
            let bytes = bytesOf(candidate)
            for metric in [FloatMetric.cosine, .l2, .dot] {
                let scanned = scanDistance(probe, bytes, metric)
                let resident = metric.distance(probe: probe, candidate: candidate)
                #expect(scanned.bitPattern == resident.bitPattern,
                        "\(metric) over \(probe.count) lanes: scan \(scanned) vs resident \(resident)")
            }
        }
    }

    /// Components near 2e19 square past Float.greatestFiniteMagnitude (3.4e38),
    /// so a norm is infinite and `denom` can be NaN (infinity times a zero
    /// norm) or infinite with an infinite dot (infinity over infinity). The
    /// scan takes the resident kernel's branch for each of those, whatever
    /// that branch returns, so the two stay one function of the inputs.
    @Test func distanceFromBytesMatchesTheResidentKernelWhenTheNormOverflows() {
        let big: Float = 2e19
        let shapes: [([Float], [Float])] = [
            // An all-zero stored vector against an overflowing probe: infinity times zero.
            ([big, 0, 0], [0, 0, 0]),
            // The mirror: a zero probe against an overflowing stored vector.
            ([0, 0, 0], [big, 0, 0]),
            // Both norms infinite and the dot infinite: infinity over infinity.
            ([big, 0, 0], [big, 0, 0]),
            // An infinite denominator and a finite dot.
            ([big, big], [1, 1]),
            ([-big, big], [big, big]),
        ]
        for (probe, candidate) in shapes {
            let bytes = bytesOf(candidate)
            for metric in [FloatMetric.cosine, .l2, .dot] {
                let scanned = scanDistance(probe, bytes, metric)
                let resident = metric.distance(probe: probe, candidate: candidate)
                #expect(scanned.bitPattern == resident.bitPattern || (scanned.isNaN && resident.isNaN),
                        "\(metric) over \(probe) and \(candidate): scan \(scanned) vs resident \(resident)")
            }
        }
    }
}
