import Foundation
import Testing
@testable import NeuronKit

@Suite struct DreamingPairLastSeenTests {
    @Test func stampingUnseenStampsMissingAndKeepsExisting() {
        let result = DreamingPairLastSeen.stampingUnseen(
            ["a|b": Date(timeIntervalSince1970: 100), "g|h": Date(timeIntervalSince1970: 200)],
            consolidated: ["a|b": 0.5, "c|d": 0.5], coRecallCounts: ["c|d": 1, "e|f": 1],
            at: Date(timeIntervalSince1970: 300))
        #expect(result == ["a|b": Date(timeIntervalSince1970: 100),
                           "c|d": Date(timeIntervalSince1970: 300),
                           "e|f": Date(timeIntervalSince1970: 300),
                           "g|h": Date(timeIntervalSince1970: 200)])
    }

    @Test func keysToPruneUsesStrictWindowBoundary() {
        let result = DreamingPairLastSeen.keysToPrune(
            consolidated: ["a|b": 0.3, "c|d": 0.3, "e|f": 0.3],
            coRecallCounts: ["a|b": 1, "c|d": 1, "e|f": 1],
            lastSeen: ["a|b": Date(timeIntervalSince1970: 89),
                       "c|d": Date(timeIntervalSince1970: 90),
                       "e|f": Date(timeIntervalSince1970: 91)],
            now: Date(timeIntervalSince1970: 100), window: 10,
            minConfidence: 0.7, minAttempts: 3)
        #expect(result == Set(["a|b"]))
    }

    @Test func keysToPruneRequiresBothConfidenceConditions() {
        let old = Date(timeIntervalSince1970: 80)
        let result = DreamingPairLastSeen.keysToPrune(
            consolidated: ["a|b": 0.7, "c|d": 0.9, "e|f": 0.6, "g|h": 0.6],
            coRecallCounts: ["a|b": 3, "c|d": 2, "e|f": 3, "g|h": 2],
            lastSeen: ["a|b": old, "c|d": old, "e|f": old, "g|h": old],
            now: Date(timeIntervalSince1970: 100), window: 10,
            minConfidence: 0.7, minAttempts: 3)
        #expect(result == Set(["c|d", "e|f", "g|h"]))
    }

    @Test func keysToPruneIncludesKeysInOnlyOneMap() {
        let old = Date(timeIntervalSince1970: 80)
        let result = DreamingPairLastSeen.keysToPrune(
            consolidated: ["a|b": 0.9], coRecallCounts: ["c|d": 4],
            lastSeen: ["a|b": old, "c|d": old, "e|f": old],
            now: Date(timeIntervalSince1970: 100), window: 10,
            minConfidence: 0.7, minAttempts: 3)
        #expect(result == Set(["a|b", "c|d"]))
    }

    @Test func keysToPruneTreatsNaNConfidenceAsUnconfident() {
        let result = DreamingPairLastSeen.keysToPrune(
            consolidated: ["a|b": .nan], coRecallCounts: ["a|b": 3],
            lastSeen: ["a|b": Date(timeIntervalSince1970: 80)],
            now: Date(timeIntervalSince1970: 100), window: 10,
            minConfidence: 0.7, minAttempts: 3)
        #expect(result == Set(["a|b"]))
    }
}
