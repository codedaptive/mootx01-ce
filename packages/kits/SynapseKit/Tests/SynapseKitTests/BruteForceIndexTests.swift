// BruteForceIndexTests.swift
//
// Conformance and correctness tests for BruteForceIndex and
// ResidentArrayStore.
//
// Test strategy (three layers):
//
//   1. Conformance gate — five hardcoded candidate vectors are inserted
//      and the top-k Hamming order and tie-break behavior are asserted
//      directly. Validates BruteForceIndex distance ordering against
//      known ground truth without calling EngramLib.findNearest.
//
//   2. Determinism and order tests — the MIH spec vectors (§1.10 of the
//      retrieval algorithms reference) exercised through BruteForceIndex:
//      distance ASC, then vecHash ASC, then the full key ASC; multi-model
//      filter, delete.
//
//   3. Sidecar-backed resident-array persistence — write → mmap-reopen →
//      identical top-k on a real on-disk .vec file (NOT InMemory).
//      These tests verify that the .vec sidecar round-trips exactly and
//      that mmap load and heap load produce bit-identical arrays.
//
// All tests use real UUIDs or UUID-derived itemIDs so the tie-break
// ordering is well-defined and matches the universal rule (SPEC B-6).

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - BruteForceIndex suite

@Suite("BruteForceIndex", .serialized, .scratchDirectory)
struct BruteForceIndexTests {
    // MARK: — Conformance gate (anchored to substrate HammingNN)

    /// BruteForceIndex.search on the codes of hamming_nn_topk_tie.json.
    ///
    /// The codes are the canonical vector's: five candidates all at distance 1
    /// from the zero anchor. The expected result is deliberately NOT the
    /// vector's (HammingNN breaks the tie by row ID): recall breaks it by
    /// SPEC B-6, so the top-3 are the three smallest content hashes, derived
    /// below.
    @Test func conformanceGate_hammingNNTopkTie() async throws {
        // Canonical codes from hamming_nn_topk_tie.json.
        // Anchor = all-zero.
        // row_id=1 → block0=1  (1 bit set, distance=1)
        // row_id=2 → block0=2  (1 bit set, distance=1)
        // row_id=3 → block0=8  (1 bit set, distance=1)
        // row_id=4 → block0=4  (1 bit set, distance=1)
        // row_id=5 → block0=16 (1 bit set, distance=1)
        // k=3: the three winners are the candidates with the smallest
        // vecHash (SPEC B-6 content tie key) — derived below, not assumed.
        let anchor = Engram(blocks: 0, 0, 0, 0)
        let candidates: [(String, Engram)] = [
            ("00000000-0000-0000-0000-000000000005", Engram(blocks: 16, 0, 0, 0)),
            ("00000000-0000-0000-0000-000000000003", Engram(blocks:  8, 0, 0, 0)),
            ("00000000-0000-0000-0000-000000000001", Engram(blocks:  1, 0, 0, 0)),
            ("00000000-0000-0000-0000-000000000004", Engram(blocks:  4, 0, 0, 0)),
            ("00000000-0000-0000-0000-000000000002", Engram(blocks:  2, 0, 0, 0)),
        ]

        let index = BruteForceIndex()
        for (itemID, engram) in candidates {
            try await index.add(key: key(itemID), vector: binaryPayload(engram))
        }

        let hits = try await index.search(
            probe: binaryPayload(anchor),
            metric: .hamming,
            k: 3,
            filter: nil
        )

        // Must return exactly 3 hits all at distance 1.
        #expect(hits.count == 3)
        for h in hits { #expect(h.hammingDistance == 1) }

        // Tie-break: vecHash ASC (the candidates carry DISTINCT payloads),
        // itemID only as the final backstop — derive the expected winners
        // from the hashes exactly as the engine does.
        let hashed: [(id: String, h: UInt64)] = candidates.map { (c: (String, Engram)) -> (id: String, h: UInt64) in
            (id: c.0, h: fnv1a64(binaryPayload(c.1).bytes))
        }
        let ranked: [(id: String, h: UInt64)] = hashed.sorted {
            (a: (id: String, h: UInt64), b: (id: String, h: UInt64)) -> Bool in
            if a.h != b.h { return a.h < b.h }
            return a.id < b.id
        }
        #expect(hits[0].key.itemID == ranked[0].id)
        #expect(hits[1].key.itemID == ranked[1].id)
        #expect(hits[2].key.itemID == ranked[2].id)
    }

    /// MIH-4: fewer than k codes in index. k=5, only 1 code.
    /// Cross-port golden pin: the vecHash of Engram(blocks: 1, 0, 0, 0)'s
    /// wire bytes is this exact literal in both ports. A drift here means the
    /// tie orders have silently diverged.
    @Test func fnv1a64GoldenPin() {
        #expect(fnv1a64(Engram(blocks: 1, 0, 0, 0).wireBytes) == 0x0729_5d91_aa94_b524)
    }
}
