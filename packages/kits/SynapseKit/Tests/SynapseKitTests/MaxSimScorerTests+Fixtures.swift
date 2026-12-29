// MaxSimScorerTests+Fixtures.swift
//
// The engram builder and the naive MaxSim reference used by the MaxSimScorer tests
// (MaxSimScorerTests.swift and its +EdgeCases and +Exactness files).

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Test helpers

/// Build an Engram from an 8-bit value by placing the byte in the low
/// byte of block0. All other bits are zero.
///
/// This lets us write the §3.E test vectors using 8-bit binary literals
/// (e.g. 0b11110000) while working with real 256-bit Engrams. The Hamming
/// distance between two such Engrams equals the Hamming distance between the
/// corresponding 8-bit values — no bits outside the low byte are set, so
/// XOR only produces 1-bits in the low byte.
func e8(_ byte: UInt8) -> Engram {
    Engram(blocks: UInt64(byte), 0, 0, 0)
}

/// Naive double-loop MaxSim reference.
///
/// This is the "ground truth" for the exactness cross-check. It is
/// independent of MaxSimScorer's implementation — it calls EngramLib.distance
/// directly (not via Session) and accumulates the sum in the obvious way.
/// Used to gate that MaxSimScorer produces identical integer results.
///
/// Returns: [(itemID, score)] sorted (score DESC, itemID ASC).
func naiveMaxSim(
    queryTokens: [Engram],
    documents: [String: [Engram]],
    k: Int
) -> [(itemID: String, score: Int)] {
    guard k > 0 else { return [] }
    var results: [(itemID: String, score: Int)] = []
    // Enumerate in ascending key order so iteration is deterministic.
    for itemID in documents.keys.sorted() {
        let docTokens = documents[itemID]!
        var docScore = 0
        for q in queryTokens {
            if docTokens.isEmpty { continue }
            // min Hamming distance from q to any document token.
            let minDist = docTokens
                .map { d in EngramLib.distance(q, d) }
                .min()!
            docScore += 256 - minDist
        }
        results.append((itemID, docScore))
    }
    results.sort { a, b in
        if a.score != b.score { return a.score > b.score }
        return a.itemID < b.itemID
    }
    return Array(results.prefix(k))
}
