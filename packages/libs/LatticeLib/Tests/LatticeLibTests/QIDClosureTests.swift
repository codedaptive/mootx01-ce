// QIDClosureTests.swift
//
// Tests for the pinned Q-ID taxonomic-closure surface. The
// load-bearing checks are: the transitive BFS closure over the pinned
// edge graph excludes the queried qid and is sorted numerically. Golden
// closure sizes and fnvHash16 values of the "|"-joined closures are computed
// from the pinned `QIDClosureEdges.json` embedded by both ports. Matching
// hashes provide a cross-port regression check, not proof of byte identity.

import Foundation
import Testing
@testable import LatticeLib

// Compute the low 16 bits of FNV-1a 64 locally to avoid a SubstrateTypes test dependency.
private func fnvHash16(_ s: String) -> UInt16 {
    var h: UInt64 = 0xCBF29CE484222325
    for byte in s.utf8 {
        h ^= UInt64(byte)
        h = h &* 0x100000001B3
    }
    return UInt16(truncatingIfNeeded: h)
}

@Suite("QIDClosureTests")
struct QIDClosureTests {

    // MARK: - Availability

    @Test("The pinned edge graph loads")
    func graphLoads() {
        // The artifact is bundled unconditionally via Resources; it must load.
        #expect(QIDClosure.isAvailable)
        #expect(QIDClosure.dataVersion == "1.0.0")
    }

    // MARK: - Closure shape (excludes self, numerically sorted)

    @Test("A qid is excluded from its own closure")
    func qidExcludedFromOwnClosure() {
        let anc = QIDClosure.ancestors(of: "Q146")
        #expect(!anc.contains("Q146"))
    }

    @Test("The closure is sorted numerically by the integer part of the Q-ID")
    func closureNumericallySorted() {
        let anc = QIDClosure.ancestors(of: "Q146")
        #expect(anc.count > 1)
        for i in 1..<anc.count {
            #expect(QIDClosure.qidInt(anc[i - 1]) <= QIDClosure.qidInt(anc[i]),
                    "closure not numerically sorted at index \(i): \(anc[i-1]) then \(anc[i])")
        }
    }

    // MARK: - Empty / unknown / root → []

    @Test("An empty qid resolves to an empty closure")
    func emptyQidEmpty() {
        #expect(QIDClosure.ancestors(of: "").isEmpty)
    }

    @Test("An unknown qid resolves to an empty closure")
    func unknownQidEmpty() {
        // Absent from the pinned graph → no ancestors.
        #expect(QIDClosure.ancestors(of: "Q999999999").isEmpty)
    }

    @Test("A root node with no direct edges has an empty closure")
    func rootHasEmptyClosure() {
        // Q104709533 is present in the graph with no direct P31/P279 parents.
        #expect(QIDClosure.ancestors(of: "Q104709533").isEmpty)
    }

    // MARK: - Golden cross-port pins

    @Test("Q146 closure size and hash match the cross-port golden value")
    func q146GoldenPin() {
        let anc = QIDClosure.ancestors(of: "Q146")
        // Golden values computed from the pinned QIDClosureEdges.json by BFS.
        #expect(anc.count == 518)
        #expect(anc.first == "Q336")
        // The exact representation DrawerFingerprint hashes: sorted-numeric,
        // "|"-joined, fnvHash16. Checks the cross-port golden hash.
        #expect(fnvHash16(anc.joined(separator: "|")) == 28752)
    }

    @Test("Q5 closure size and hash match the cross-port golden value")
    func q5GoldenPin() {
        let anc = QIDClosure.ancestors(of: "Q5")
        #expect(anc.count == 508)
        #expect(fnvHash16(anc.joined(separator: "|")) == 17946)
    }

    // MARK: - Determinism + memoization

    @Test("Repeated calls return identical results (memoized)")
    func memoizedStable() {
        let a = QIDClosure.ancestors(of: "Q5")
        let b = QIDClosure.ancestors(of: "Q5")
        #expect(a == b)
    }

    @Test("Distinct qids with different closures produce different hashes")
    func distinctClosuresDistinctHashes() {
        // Q146 (518 ancestors) and Q5 (508) share a common prefix but diverge,
        // so their "|"-joined closures hash differently.
        let h146 = fnvHash16(QIDClosure.ancestors(of: "Q146").joined(separator: "|"))
        let h5 = fnvHash16(QIDClosure.ancestors(of: "Q5").joined(separator: "|"))
        #expect(h146 != h5)
    }

    // MARK: - neighbors (undirected direct adjacency)

    @Test("neighbors returns direct parents AND children, excluding self")
    func neighborsBothDirections() {
        // Pinned artifact: Q1's only direct parent is Q36906466 — so Q1's
        // neighbor set contains it, and Q36906466's neighbor set contains
        // Q1 back (the reverse child edge).
        let q1 = QIDClosure.neighbors(of: "Q1")
        #expect(q1.contains("Q36906466"))
        #expect(!q1.contains("Q1"))
        let parent = QIDClosure.neighbors(of: "Q36906466")
        #expect(parent.contains("Q1"))
        #expect(!parent.contains("Q36906466"))
    }

    @Test("neighbors of empty/unknown qid is empty")
    func neighborsEmptyUnknown() {
        #expect(QIDClosure.neighbors(of: "").isEmpty)
        #expect(QIDClosure.neighbors(of: "Q999999999").isEmpty)
    }

    // MARK: - qidInt parsing

    @Test("qidInt parses the trailing integer")
    func qidIntParses() {
        #expect(QIDClosure.qidInt("Q146") == 146)
        #expect(QIDClosure.qidInt("Q1084") == 1084)
        #expect(QIDClosure.qidInt("Q5") == 5)
    }
}
