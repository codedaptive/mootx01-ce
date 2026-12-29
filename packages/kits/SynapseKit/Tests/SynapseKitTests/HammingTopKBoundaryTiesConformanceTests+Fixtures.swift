// HammingTopKBoundaryTiesConformanceTests+Fixtures.swift
//
// The boundary-ties fixture loader and the ordered-list checks of
// HammingTopKBoundaryTiesConformanceTests (HammingTopKBoundaryTiesConformanceTests.swift).

import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import SynapseKit

// MARK: - Fixture

struct BoundaryTiesFixture {
    struct Candidate { let itemID: String; let engram: Engram }
    struct Expected { let itemID: String; let distance: Int; let vecHash: UInt64 }
    struct Case {
        let k: Int
        let boundaryDistance: Int
        let tieGroupSize: Int
        let expected: [Expected]
    }
    let modelID: String
    let modelVersion: String
    let probe: Engram
    let candidates: [Candidate]
    let cases: [Case]

    /// Resolves Tests/Conformance/hamming_topk_boundary_ties.json relative to
    /// this file's compile-time location:
    ///   this file → Tests/SynapseKitTests/<this file>
    ///   fixture   → Tests/Conformance/hamming_topk_boundary_ties.json
    static func url() -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()            // SynapseKitTests/
            .deletingLastPathComponent()            // Tests/
            .appendingPathComponent("Conformance")
            .appendingPathComponent("hamming_topk_boundary_ties.json")
    }

    /// The fixture writes every 64-bit block and hash as a "0x…" hex string
    /// so no JSON parser's number range is in play.
    static func hex64(_ any: Any?) throws -> UInt64 {
        let s = try #require(any as? String)
        #expect(s.hasPrefix("0x"), "fixture hex field must start with 0x: \(s)")
        return try #require(UInt64(s.dropFirst(2), radix: 16))
    }

    static func engram(_ any: Any?) throws -> Engram {
        let blocks = try #require(any as? [Any])
        #expect(blocks.count == 4)
        return Engram(blocks: try hex64(blocks[0]), try hex64(blocks[1]),
                      try hex64(blocks[2]), try hex64(blocks[3]))
    }

    static func load() throws -> BoundaryTiesFixture {
        let data = try Data(contentsOf: url())
        let root = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let candidates = try #require(root["candidates"] as? [[String: Any]]).map { c in
            Candidate(itemID: try #require(c["item_id"] as? String),
                      engram: try engram(c["blocks"]))
        }
        let cases = try #require(root["cases"] as? [[String: Any]]).map { c in
            Case(
                k: try #require(c["k"] as? Int),
                boundaryDistance: try #require(c["boundary_distance"] as? Int),
                tieGroupSize: try #require(c["tie_group_size"] as? Int),
                expected: try #require(c["expected"] as? [[String: Any]]).map { e in
                    Expected(itemID: try #require(e["item_id"] as? String),
                             distance: try #require(e["distance"] as? Int),
                             vecHash: try hex64(e["vec_hash"]))
                })
        }
        return BoundaryTiesFixture(
            modelID: try #require(root["model_id"] as? String),
            modelVersion: try #require(root["model_version"] as? String),
            probe: try engram(root["probe"]),
            candidates: candidates,
            cases: cases)
    }
}

// MARK: - Assertion helper

/// Compare an engine's ordered (itemID, distance) list against the expected
/// list; on divergence, name the first differing position with both sides so
/// the failure reads as a tie-order diagnosis, not a bare inequality.
func expectOrderedList(
    _ got: [(itemID: String, distance: Int)],
    matches expected: [BoundaryTiesFixture.Expected],
    context: String
) {
    #expect(got.count == expected.count,
            "\(context): returned \(got.count) hits, expected exactly K=\(expected.count)")
    let first = zip(got, expected).enumerated().first { _, pair in
        pair.0.itemID != pair.1.itemID || pair.0.distance != pair.1.distance
    }
    if let (pos, pair) = first {
        Issue.record(
            "\(context): first divergence at position \(pos): got \(pair.0.itemID) d=\(pair.0.distance), expected \(pair.1.itemID) d=\(pair.1.distance)")
    }
}

func recordKey(_ itemID: String, fixture: BoundaryTiesFixture) -> VectorRecordKey {
    VectorRecordKey(itemID: itemID, vectorIndex: 0,
                    modelID: fixture.modelID, modelVersion: fixture.modelVersion)
}
