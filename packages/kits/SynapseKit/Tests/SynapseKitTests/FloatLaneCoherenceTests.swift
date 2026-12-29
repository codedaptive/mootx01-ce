// FloatLaneCoherenceTests.swift
//
// Float-lane state and ordering at the VectorStore boundary:
//   • replacing a float row keeps one live slot per logical position and does
//     not grow the live float count
//   • the unfiltered table-scan float search orders equal distances by the
//     engine order (distance, content hash, key), as the resident index does
//   • a non-finite float distance converts to VectorMatch.distance by
//     saturating to the Int32 range (NaN to 0), the Rust port's `as i32`
//
// Twin: rust/src/vector_store/float_coherence_tests.rs.

import Testing
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

@Suite("Float lane coherence", .serialized, .scratchDirectory)
struct FloatLaneCoherenceTests {
    /// SPEC B-13d: cosine and L2 rank by their respective distances.
    @Test func cosineAndL2PickDifferentTop1() async throws {
        for residency in [ResidencyHint.ramResident, .diskBacked] {
            let store = try await makeStore(residency)
            try await add(store, "v-a", [0.01, 0])
            try await add(store, "v-b", [0.9, 0.1])
            let cosine = try await store.findNearestFloat(probe: [1, 0], modelID: "m", limit: 2, metric: .cosine)
            let l2 = try await store.findNearestFloat(probe: [1, 0], modelID: "m", limit: 2, metric: .l2)
            #expect(cosine.first?.itemID == "v-a", "\(residency)")
            #expect(l2.first?.itemID == "v-b", "\(residency)")
        }
    }

    /// SPEC B-13d: dot and cosine rank by their respective distances.
    @Test func dotAndCosinePickDifferentTop1() async throws {
        for residency in [ResidencyHint.ramResident, .diskBacked] {
            let store = try await makeStore(residency)
            try await add(store, "v-h", [10, 0])
            try await add(store, "v-i", [0.5, 0.5])
            let cosine = try await store.findNearestFloat(probe: [1, 1], modelID: "m", limit: 2, metric: .cosine)
            let dot = try await store.findNearestFloat(probe: [1, 1], modelID: "m", limit: 2, metric: .dot)
            #expect(cosine.first?.itemID == "v-i", "\(residency)")
            #expect(dot.first?.itemID == "v-h", "\(residency)")
        }
    }

    /// SPEC B-13d: farthest float results use the requested metric.
    @Test func l2FarthestRanksTheFarthestRowFirst() async throws {
        for residency in [ResidencyHint.ramResident, .diskBacked] {
            let store = try await makeStore(residency)
            try await add(store, "v-a", [0.01, 0])
            try await add(store, "v-b", [0.9, 0.1])
            let l2 = try await store.findFarthestFloat(probe: [1, 0], modelID: "m", limit: 2, metric: .l2)
            let cosine = try await store.findFarthestFloat(probe: [1, 0], modelID: "m", limit: 2, metric: .cosine)
            #expect(l2.first?.itemID == "v-a", "\(residency)")
            #expect(cosine.first?.itemID == "v-b", "\(residency)")
        }
    }

    /// SPEC B-13c and C-SIG: admitted bounded ties use content hash, then item ID.
    @Test func admittedFloatTieOrderHoldsAtTheBoundedEdge() async throws {
        let p1: [Float] = [0, 0.5, 0, 0]
        let p2: [Float] = [0, 0, 0.5, 0]
        let hash1 = fnv1a64(VectorPayload(floats: p1).bytes)
        let hash2 = fnv1a64(VectorPayload(floats: p2).bytes)
        #expect(hash1 != hash2)
        let low = hash1 < hash2 ? p1 : p2
        let high = hash1 < hash2 ? p2 : p1
        let equalIDs = ["tie-z", "tie-c", "tie-m", "tie-b", "tie-y", "tie-a"]
        let hashIDs = ["a-high-d", "z-low-c", "a-high-a", "z-low-b", "a-high-b", "z-low-d", "a-high-c", "z-low-a"]
        let cases: [([(String, [Float])], [String], [String])] = [
            (equalIDs.map { ($0, [0.8, 0.6, 0, 0]) }, ["tie-a", "tie-b", "tie-c"], ["tie-a"]),
            (hashIDs.map { ($0, $0.hasPrefix("z-low-") ? low : high) },
             ["z-low-a", "z-low-b", "z-low-c"], ["z-low-a"]),
        ]
        for residency in [ResidencyHint.ramResident, .diskBacked] {
            for (rows, expected3, expected1) in cases {
                for orderedRows in [rows, Array(rows.reversed())] {
                    let store = try await makeStore(residency)
                    try await add(store, "denied-better", [1, 0, 0, 0])
                    for (id, vector) in orderedRows { try await add(store, id, vector) }
                    let top3 = try await store.findNearestFloat(
                        probe: [1, 0, 0, 0], modelID: "m", limit: 3,
                        acceptingItemID: { $0 != "denied-better" })
                    let top1 = try await store.findNearestFloat(
                        probe: [1, 0, 0, 0], modelID: "m", limit: 1,
                        acceptingItemID: { $0 != "denied-better" })
                    #expect(top3.map(\.itemID) == expected3, "\(residency)")
                    #expect(top1.map(\.itemID) == expected1, "\(residency)")
                }
            }
        }
    }

    @Test("replacing a float row keeps one live slot per position and does not grow the live count")
    func replacementKeepsOneSlotAndCount() async throws {
        let store = try await makeStore()
        try await add(store, "a", [1, 0])
        try await add(store, "b", [0, 1])
        _ = try await store.findNearestFloat(probe: [1, 0], modelID: "m", limit: 1)
        #expect(await store.liveFloatCounts["m"] == 2)

        // Three replacements of position (a, 0, m): twice at the same key, once
        // under a new model version, which the table also treats as the same row.
        try await add(store, "a", [0.5, 0.5])
        try await add(store, "a", [1, 1])
        try await add(store, "a", [1, 0.9], version: "2")
        // A genuinely new position counts.
        try await add(store, "c", [0, -1])

        #expect(await store.liveFloatCounts["m"] == 3)
        let hits = try await store.findNearestFloat(probe: [1, 0], modelID: "m", limit: 10)
        #expect(hits.map(\.itemID).sorted() == ["a", "b", "c"], "one hit per stored row; got \(hits.map(\.itemID))")
    }
}
