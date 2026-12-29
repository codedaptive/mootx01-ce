// ComposedRecallTests+Wire.swift
//
// ComposedRecallTests: the shared wire configuration decodes, round-trips, and
// refuses undecodable configurations.

import Foundation
import Testing
@testable import CognitionKit

extension ComposedRecallTests {

    @Test("the wire configuration decodes to the same value in both ports and round-trips")
    func wireDecodes() throws {
        let wire = try Cases.load().wire
        let anchor = "0c000000-0000-4000-8000-000000000001"
        let expected = ComposedRecallConfig(
            query: "trail running",
            gather: [
                .chain(anchorIDs: [anchor], kinds: [.parent], direction: .incoming, depth: 1),
                .search(door: "recall_shaped", query: "running", limit: 7),
                .search(door: "memory_search", query: nil, limit: 5),
            ],
            combine: .feed,
            sequence: ComposedSequence(
                key: .chainPosition(kind: .respondsTo), split: .chainBreak(kind: .respondsTo),
                unitOrder: .firstTime, newestFirst: false),
            select: ComposedSelect(
                score: [.bm25, .span, .fact], aggregate: .mean,
                thresholds: [
                    .floor(signal: .bm25, value: 1.5), .topN(signal: .span, n: 3),
                    .topBand(signal: .fact, fraction: 0.5), .timeWindow(seconds: 86_400), .lastUnits(k: 2),
                ],
                revisions: false, pick: .change),
            limit: 2, unitBudgetChars: 4_000)
        #expect(wire == expected)
        let again = try JSONDecoder().decode(ComposedRecallConfig.self, from: JSONEncoder().encode(wire))
        #expect(again == wire)
    }

    @Test("an unknown operator, a missing slot or an unknown direction does not decode")
    func undecodableConfigurations() throws {
        let configurations = try Cases.undecodable()
        #expect(configurations.count == 4)
        for data in configurations {
            #expect(throws: DecodingError.self) {
                _ = try JSONDecoder().decode(ComposedRecallConfig.self, from: data)
            }
        }
    }
}
