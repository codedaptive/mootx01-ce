// SynapseKitTestSupport+IndexMIH.swift
//
// Fixtures shared by the MIHIndex conformance suites (MIHIndexCanonicalVectors,
// MIHBruteForceGateCanonical, MIHFuzzGate, MIHBuildFromTests, MIHFilterTests,
// MIHErrorTests, MIHPersistenceTests, CumulativeChooseTests,
// MIHEnumerationBudgetGuardTests, MIHBruteForceBulkBuildConformanceTests,
// MIHIndexSameItemIDTests, MIHIndexHeapCapacityTests; one file each).
//
// Test strategy (four layers):
//
//   1. Canonical spec vectors (MIH-1..5) — run through MIHIndex and assert
//      the exact ordered (itemID, dist) results specified in §1.10 of the
//      retrieval algorithms reference.
//
//   2. MIH == BruteForce gate on canonical vectors — run the same inputs
//      through BruteForceIndex and assert bit-for-bit identical output.
//      BruteForceIndex is always the oracle; if they disagree, MIH is wrong.
//
//   3. Randomised fuzz cross-check — many seeds, varied n/k values, all
//      four m values {4,8,16,32}. For each configuration:
//        - build both MIHIndex and BruteForceIndex from the same random codes,
//        - run the same random probe,
//        - assert the output is bit-for-bit identical (same hits, same order,
//          same distances, same itemIDs).
//      This gates the exactness claim itself; the fixed vectors only pin
//      corner cases (ties, radius expansion, deletes).
//
//   4. Sidecar-backed resident-array persistence — build MIHIndex, persist
//      state to a real on-disk .vec file via ResidentArrayStore, reopen,
//      rebuild MIHIndex from the loaded array, assert identical results.
//      Tests run on a real .vec sidecar, NOT InMemory.
//
// All tests use the canonical tie-break (SPEC B-6): vecHash
// (content hash) ASC, with the full key (itemID first) only as the final
// backstop.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Test helpers

/// Build a VectorPayload from 4 u64 blocks (canonical §0.1 layout).
func payload(b0: UInt64, b1: UInt64 = 0, b2: UInt64 = 0, b3: UInt64 = 0) -> VectorPayload {
    VectorPayload(engram: Engram(blocks: b0, b1, b2, b3))
}

/// Zero payload (all blocks zero).
let zeroPayload = VectorPayload(engram: Engram(blocks: 0, 0, 0, 0))

/// Simple deterministic pseudo-random u64 (xorshift64 seeded).
func xorshift64(_ state: inout UInt64) -> UInt64 {
    state ^= state << 13
    state ^= state >> 7
    state ^= state << 17
    return state
}

/// Generate `count` distinct random VectorPayload/VectorRecordKey pairs
/// using the given seed.
func randomPayloads(
    count: Int,
    seed: UInt64,
    modelID: String = "model-a",
    modelVersion: String = "1"
) -> [(key: VectorRecordKey, payload: VectorPayload)] {
    var state = seed
    return (0..<count).map { i in
        let b0 = xorshift64(&state)
        let b1 = xorshift64(&state)
        let b2 = xorshift64(&state)
        let b3 = xorshift64(&state)
        let itemID = "item-\(String(format: "%08d", i))"
        return (
            key: VectorRecordKey(itemID: itemID, vectorIndex: 0,
                                 modelID: modelID, modelVersion: modelVersion),
            payload: VectorPayload(engram: Engram(blocks: b0, b1, b2, b3))
        )
    }
}

/// Assert that two DenseHit arrays are identical (same count, same order,
/// same distances, same keys). This is the conformance gate.
func assertHitsIdentical(
    _ mih: [DenseHit],
    _ brute: [DenseHit],
    context: String,
    sourceLocation: Testing.SourceLocation = #_sourceLocation
) {
    #expect(mih.count == brute.count,
            "\(context): count mismatch mih=\(mih.count) brute=\(brute.count)",
            sourceLocation: sourceLocation)
    let n = min(mih.count, brute.count)
    for i in 0..<n {
        #expect(mih[i].key.itemID == brute[i].key.itemID,
                "\(context) hit[\(i)]: itemID mih=\(mih[i].key.itemID) brute=\(brute[i].key.itemID)",
                sourceLocation: sourceLocation)
        #expect(mih[i].rawDistance == brute[i].rawDistance,
                "\(context) hit[\(i)]: dist mih=\(mih[i].rawDistance) brute=\(brute[i].rawDistance)",
                sourceLocation: sourceLocation)
    }
}
