// FloatRawDistanceOrderConformanceTests+Fixtures.swift
//
// The raw-distance fixture loader of FloatRawDistanceOrderConformanceTests
// (FloatRawDistanceOrderConformanceTests.swift).

import Foundation
import Testing
import PersistenceKit
@testable import SynapseKit

// MARK: - Fixture

struct FloatRawDistanceFixture {
    struct Candidate { let itemID: String; let vector: [Float] }
    struct Expected {
        let itemID: String
        let raw: Int32
        let distanceBits: UInt32
        let vectorMatchDistance: Int
    }
    struct Encoding { let note: String; let distanceBits: UInt32; let raw: Int32; let decodedBits: UInt32 }

    let modelID: String
    let modelVersion: String
    let probe: [Float]
    let candidates: [Candidate]
    let expectedNearest: [Expected]
    let expectedFarthestOrder: [String]
    let encoding: [Encoding]

    /// Resolves Tests/Conformance/float_raw_distance_order.json relative to
    /// this file's compile-time location.
    static func url() -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()            // SynapseKitTests/
            .deletingLastPathComponent()            // Tests/
            .appendingPathComponent("Conformance")
            .appendingPathComponent("float_raw_distance_order.json")
    }

    /// Floats are written as "0x…" IEEE-754 bit patterns so no JSON number
    /// parsing is in play.
    static func hex32(_ any: Any?) throws -> UInt32 {
        let s = try #require(any as? String)
        #expect(s.hasPrefix("0x"), "fixture hex field must start with 0x: \(s)")
        return try #require(UInt32(s.dropFirst(2), radix: 16))
    }

    static func floats(_ any: Any?) throws -> [Float] {
        try #require(any as? [Any]).map { Float(bitPattern: try hex32($0)) }
    }

    static func load() throws -> FloatRawDistanceFixture {
        let data = try Data(contentsOf: url())
        let root = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let search = try #require(root["search"] as? [String: Any])
        #expect(search["metric"] as? String == "dot")
        return FloatRawDistanceFixture(
            modelID: try #require(search["model_id"] as? String),
            modelVersion: try #require(search["model_version"] as? String),
            probe: try floats(search["probe_bits"]),
            candidates: try #require(search["candidates"] as? [[String: Any]]).map { c in
                Candidate(itemID: try #require(c["item_id"] as? String),
                          vector: try floats(c["vector_bits"]))
            },
            expectedNearest: try #require(search["expected_nearest"] as? [[String: Any]]).map { e in
                Expected(itemID: try #require(e["item_id"] as? String),
                         raw: Int32(try #require(e["raw"] as? Int)),
                         distanceBits: try hex32(e["distance_bits"]),
                         vectorMatchDistance: try #require(e["vector_match_distance"] as? Int))
            },
            expectedFarthestOrder: try #require(search["expected_farthest_order"] as? [String]),
            encoding: try #require(root["encoding"] as? [[String: Any]]).map { e in
                Encoding(note: try #require(e["note"] as? String),
                         distanceBits: try hex32(e["distance_bits"]),
                         raw: Int32(try #require(e["raw"] as? Int)),
                         decodedBits: try hex32(e["decoded_bits"]))
            })
    }

    func builtIndex() async -> FloatBruteForceIndex {
        let keys = candidates.map {
            VectorRecordKey(itemID: $0.itemID, modelID: modelID, modelVersion: modelVersion)
        }
        var storage = [UInt8]()
        for c in candidates { storage.append(contentsOf: VectorPayload(floats: c.vector).bytes) }
        let array = ResidentVectorArray(
            kind: .float32,
            stride: UInt32(probe.count * 4),
            count: UInt32(candidates.count),
            storage: Data(storage),
            keys: keys,
            modelPartitions: [ModelPartitionEntry(modelID: modelID, range: 0..<keys.count)],
            tombstones: [])
        let index = FloatBruteForceIndex()
        await index.build(from: array)
        return index
    }
}
