// HNSWIndexTests+HoldsLiveVector.swift
//
// HNSWIndex.holdsLiveVector: which (itemID, vector) pairs count as already in the graph.

import Testing
@testable import SynapseKit

extension HNSWIndexTests {
    /// One row: the vectors inserted in order for item "a", whether "a" is then
    /// tombstoned, the pair asked about, and the answer.
    struct HoldsLiveVectorCase: Sendable, CustomTestStringConvertible {
        let testDescription: String
        var inserts: [[Float]] = [[1, 0, 0.5]]
        var tombstone = false
        var itemID = "a"
        let vector: [Float]
        let expected: Bool
    }

    static let holdsLiveVectorCases: [HoldsLiveVectorCase] = [
        .init(testDescription: "same item, same bits", vector: [1, 0, 0.5], expected: true),
        .init(testDescription: "same item, different vector", vector: [0, 1, 0.5], expected: false),
        .init(testDescription: "0.0 stored, -0.0 asked", vector: [1, -0.0, 0.5], expected: false),
        .init(testDescription: "absent item", itemID: "b", vector: [1, 0, 0.5], expected: false),
        .init(testDescription: "tombstoned item", tombstone: true, vector: [1, 0, 0.5], expected: false),
        .init(testDescription: "re-inserted item, new vector",
              inserts: [[1, 0, 0.5], [0, 1, 0.5]], vector: [0, 1, 0.5], expected: true),
        .init(testDescription: "re-inserted item, old vector",
              inserts: [[1, 0, 0.5], [0, 1, 0.5]], vector: [1, 0, 0.5], expected: false),
        .init(testDescription: "wrong length", vector: [1, 0], expected: false),
        .init(testDescription: "longer vector", vector: [1, 0, 0.5, 0], expected: false),
    ]

    @Test("holdsLiveVector answers true only for a live node with the same bits",
          arguments: holdsLiveVectorCases)
    func holdsLiveVector(_ row: HoldsLiveVectorCase) async {
        let idx = HNSWIndex()
        // Another item's node comes first, so "a" is never at vector offset 0.
        await idx.insert(itemID: "other", modelID: Self.modelID, vector: [0, 0, 1])
        for vector in row.inserts {
            await idx.insert(itemID: "a", modelID: Self.modelID, vector: vector)
        }
        if row.tombstone { await idx.tombstone(itemID: "a") }

        #expect(await idx.holdsLiveVector(itemID: row.itemID, vector: row.vector) == row.expected)
    }
}
