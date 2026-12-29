// FloatLaneCoherenceTests+TableScan.swift
//
// The float table scan breaks ties in engine order and saturates non-finite
// distances. The suite: FloatLaneCoherenceTests.swift; fixtures:
// FloatLaneCoherenceTests+Fixtures.swift.

import Testing
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension FloatLaneCoherenceTests {
    @Test("the unfiltered table-scan float search orders equal distances by content hash, then key")
    func tableScanTieBreakIsEngineOrder() async throws {
        let expected = Self.tiedEngineOrder
        for residency in [ResidencyHint.diskBacked, .ramResident] {
            let store = try await makeStore(residency)
            // Insert against the expected order so a scan-order result cannot pass.
            for id in expected.reversed() {
                let row = Self.tiedRows.first { $0.0 == id }!
                try await add(store, row.0, row.1)
            }
            let nearest = try await store.findNearestFloat(probe: [1, 0], modelID: "m", limit: 4)
            #expect(nearest.map(\.itemID) == expected, "\(residency) nearest")
            let top2 = try await store.findNearestFloat(probe: [1, 0], modelID: "m", limit: 2)
            #expect(top2.map(\.itemID) == Array(expected.prefix(2)), "\(residency) nearest top-2")
            let farthest = try await store.findFarthestFloat(probe: [1, 0], modelID: "m", limit: 4)
            #expect(farthest.map(\.itemID) == expected, "\(residency) farthest")
        }
    }

    @Test("a non-finite float distance saturates to the Int32 range, NaN to 0")
    func nonFiniteDistanceSaturates() async throws {
        let maxDistance = Int(Int32.max)
        let minDistance = Int(Int32.min)
        for residency in [ResidencyHint.ramResident, .diskBacked] {
            let store = try await makeStore(residency)
            // Finite components whose L2 difference and dot product overflow Float.
            try await add(store, "far", [-1e30, 0])

            let l2 = try await store.findNearestFloat(probe: [1e30, 0], modelID: "m", limit: 1, metric: .l2)
            #expect(l2.map(\.distance) == [maxDistance], "\(residency) +inf L2")
            let l2Far = try await store.findFarthestFloat(probe: [1e30, 0], modelID: "m", limit: 1, metric: .l2)
            #expect(l2Far.map(\.distance) == [maxDistance], "\(residency) +inf L2 farthest")
            let dot = try await store.findNearestFloat(probe: [-1e30, 0], modelID: "m", limit: 1, metric: .dot)
            #expect(dot.map(\.distance) == [minDistance], "\(residency) -inf dot")
            let nan = try await store.findNearestFloat(probe: [.nan, 0], modelID: "m", limit: 1, metric: .l2)
            #expect(nan.map(\.distance) == [0], "\(residency) NaN")
        }
    }
}
