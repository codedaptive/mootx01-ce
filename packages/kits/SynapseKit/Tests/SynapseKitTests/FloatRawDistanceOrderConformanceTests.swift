// FloatRawDistanceOrderConformanceTests.swift
//
// Shared conformance vector for the float lane's DenseHit.rawDistance:
// Tests/Conformance/float_raw_distance_order.json (Rust reads the same file
// in rust/tests/float_raw_distance_order_tests/).
//
// A float lane stores its Float distance in rawDistance in order-preserving
// integer form (SPEC B-13f): the bit pattern for a non-negative value, the bit
// pattern with its non-sign bits flipped for a negative value, and -0.0 as
// +0.0. Integer order then equals float order, and the encoding is lossless.
// The fixture's dot-metric search holds negative, zero and near-tied distances
// (0.5 and 0.5 + 2^-20 differ by about 1e-6), each exact in Float whatever the
// summation order, so both ports must report the same order, the same raw
// values and the same decoded distances.
//
// It also pins the VectorMatch.distance the store reports for those hits: the
// decoded distance × 10 000, rounded, on the resident-index path and the
// table-scan path alike.

import Foundation
import Testing
import PersistenceKit
@testable import SynapseKit

// MARK: - Suite

@Suite("Float rawDistance order conformance", .scratchDirectory)
struct FloatRawDistanceOrderConformanceTests {
    private static let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test("encoder and decoder match the fixture value by value, in float order")
    func encodingTableRoundTripsAndOrders() throws {
        let fx = try FloatRawDistanceFixture.load()
        var previous: Int32?
        for e in fx.encoding {
            let distance = Float(bitPattern: e.distanceBits)
            #expect(DenseHit.encodeFloatDistance(distance) == e.raw, "\(e.note): encode")
            #expect(DenseHit.decodeFloatDistance(e.raw).bitPattern == e.decodedBits, "\(e.note): decode")
            if let p = previous {
                #expect(p <= e.raw, "\(e.note): raw order must follow float order (\(p) then \(e.raw))")
            }
            previous = e.raw
        }
        // The Jaccard initialiser uses the same encoding.
        let jaccard = DenseHit(key: VectorRecordKey(itemID: "j", modelID: "m", modelVersion: "1"),
                               jaccardDistance: 0.25)
        #expect(jaccard.rawDistance == DenseHit.encodeFloatDistance(0.25))
        #expect(jaccard.jaccardDistance == 0.25)
    }

    @Test("nearest dot search orders negative, zero and near-tied distances; rawDistance is lossless and ordered")
    func nearestDotOrdersSignedNearTiedDistances() async throws {
        let fx = try FloatRawDistanceFixture.load()
        let index = await fx.builtIndex()
        let hits = try await index.search(
            probe: VectorPayload(floats: fx.probe), metric: .float(.dot),
            k: fx.candidates.count, filter: nil)

        let expectedIDs = fx.expectedNearest.map(\.itemID)
        #expect(hits.map(\.key.itemID) == expectedIDs, "nearest order")
        for (hit, e) in zip(hits, fx.expectedNearest) {
            #expect(hit.rawDistance == e.raw, "\(e.itemID): rawDistance")
            #expect(hit.floatDistance?.bitPattern == e.distanceBits, "\(e.itemID): decoded distance")
        }
        for (a, b) in zip(hits, hits.dropFirst()) {
            #expect(a.rawDistance < b.rawDistance,
                    "rawDistance must be strictly ascending: \(a.key.itemID) \(a.rawDistance) then \(b.key.itemID) \(b.rawDistance)")
        }
        // Sorting on rawDistance alone reproduces the engine's order.
        let resorted = hits.sorted { $0.rawDistance < $1.rawDistance }
        #expect(resorted.map(\.key.itemID) == expectedIDs, "rawDistance order must agree with the engine order")
    }

    @Test("farthest dot search is the exact reverse with rawDistance strictly descending")
    func farthestDotOrdersSignedNearTiedDistances() async throws {
        let fx = try FloatRawDistanceFixture.load()
        let index = await fx.builtIndex()
        let hits = try await index.searchFarthest(
            probe: VectorPayload(floats: fx.probe), metric: .float(.dot),
            k: fx.candidates.count, filter: nil)
        #expect(hits.map(\.key.itemID) == fx.expectedFarthestOrder, "farthest order")
        for (a, b) in zip(hits, hits.dropFirst()) {
            #expect(a.rawDistance > b.rawDistance,
                    "farthest rawDistance must be strictly descending: \(a.rawDistance) then \(b.rawDistance)")
        }
    }

    @Test("store VectorMatch.distance is the rounded decoded distance on the index and scan paths")
    func storeVectorMatchDistanceIsRoundedDecodedDistance() async throws {
        let fx = try FloatRawDistanceFixture.load()
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)
        for c in fx.candidates {
            try await store.addPayload(
                itemID: c.itemID, vectorIndex: 0, payload: VectorPayload(floats: c.vector),
                modelID: fx.modelID, modelVersion: fx.modelVersion, filedAt: Self.now)
        }
        let n = fx.candidates.count
        let want = fx.expectedNearest.map { "\($0.itemID)=\($0.vectorMatchDistance)" }

        let nearest = try await store.findNearestFloat(
            probe: fx.probe, modelID: fx.modelID, limit: n, metric: .dot)
        #expect(nearest.map { "\($0.itemID)=\($0.distance)" } == want, "findNearestFloat (resident index)")

        let scanned = try await store.findNearestFloat(
            probe: fx.probe, modelID: fx.modelID, limit: n, metric: .dot,
            acceptingItemID: { _ in true })
        #expect(scanned.map { "\($0.itemID)=\($0.distance)" } == want, "findNearestFloat (table scan)")

        let farthest = try await store.findFarthestFloat(
            probe: fx.probe, modelID: fx.modelID, limit: n, metric: .dot)
        #expect(farthest.map { "\($0.itemID)=\($0.distance)" } == Array(want.reversed()),
                "findFarthestFloat (resident index)")
    }
}
