// ProvenanceTests+ConfidenceOrdering.swift
// Tests for Confidence ordering: Comparable in scale-gapped raw-value order.

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit
import SubstrateLib

extension ProvenanceTests {

    // MARK: - 4f. Confidence Comparable test

    @Test("Confidence is Comparable in scale-gapped raw-value order (cookbook §2.5)")
    func confidenceComparable() {
        // Cookbook v0.6 scale-gapped raws: null=0, low=16, medium=32, high=48, verified=56.
        #expect(Confidence.medium < Confidence.high)
        #expect(Confidence.verified > Confidence.low)
        #expect(Confidence.null < Confidence.low)
        #expect(Confidence.high >= Confidence.medium)
        #expect(!(Confidence.low > Confidence.medium))
        #expect(Confidence.verified > Confidence.high)
    }
}
