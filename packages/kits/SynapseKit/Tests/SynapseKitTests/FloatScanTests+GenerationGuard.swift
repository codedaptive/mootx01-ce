// FloatScanTests+GenerationGuard.swift
//
// The FloatScan generation guard. The suite: FloatScanTests.swift; fixtures: FloatScanTests+Fixtures.swift.

import Testing
import Foundation
@testable import SynapseKit

extension FloatScanTests {
    @Test func generationGuardReturnsTheStableScan() async throws {
        var reads = 0
        let out = try await scanUnderStableServingGeneration(
            maxAttempts: 3,
            currentGeneration: { reads += 1; return 7 },
            scan: { generation in generation * 2 })
        #expect(out?.generation == 7)
        #expect(out?.result == 14)
        // One read before the scan, one after.
        #expect(reads == 2)
    }

    @Test func generationGuardRescansAfterAFlipAndGivesUpAfterTheBudget() async throws {
        // The generation moves once during the first scan: the second attempt is stable.
        var readings: [Int64] = [1, 2, 2, 2]
        var scans: [Int64] = []
        let settled = try await scanUnderStableServingGeneration(
            maxAttempts: 3,
            currentGeneration: { readings.removeFirst() },
            scan: { generation in scans.append(generation); return generation })
        #expect(settled?.generation == 2)
        #expect(settled?.result == 2)
        #expect(scans == [1, 2])

        // A generation that never settles exhausts the attempts.
        var n: Int64 = 0
        let exhausted = try await scanUnderStableServingGeneration(
            maxAttempts: 3,
            currentGeneration: { n += 1; return n },
            scan: { generation in generation })
        #expect(exhausted == nil)
    }
}
