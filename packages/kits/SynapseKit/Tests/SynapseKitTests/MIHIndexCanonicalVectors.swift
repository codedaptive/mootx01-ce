// MIHIndexCanonicalVectors.swift
//
// MIHIndex canonical spec vectors MIH-1, MIH-2 and MIH-2b. MIH-3 to MIH-5:
// MIHIndexCanonicalVectors+MultiBandAndDelete.swift. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 1: Canonical spec vectors (MIH-1..5)

@Suite("MIHIndex canonical vectors", .serialized, .scratchDirectory)
struct MIHIndexCanonicalVectors {
    // MARK: MIH-1: exact small index, k=2

    /// §1.10 MIH-1: 4-item index, m=4, probe=all-zero, k=2.
    /// id=1 at dist=0, id=4 at dist=1, id=2 at dist=3, id=3 at dist=8.
    /// Expected: [(id-1, 0), (id-4, 1)].
    @Test func mih1_exactSmallIndex_k2() async throws {
        let mih = MIHIndex(bandCount: .m4)
        // §1.10 loader: hex MSB-first → w[3]=first 16 hex chars, w[0]=last 16.
        // id=1: all-zero.
        // id=2: 0x07 in w[0] (block0) = 3 bits set, dist=3.
        // id=3: 0xFF in w[0] = 8 bits set, dist=8.
        // id=4: MSB of w[3] (block3) set = 1 bit, dist=1.
        try await mih.add(key: key("id-1"), vector: payload(b0: 0, b1: 0, b2: 0, b3: 0))
        try await mih.add(key: key("id-2"), vector: payload(b0: 7))
        try await mih.add(key: key("id-3"), vector: payload(b0: 0xFF))
        try await mih.add(key: key("id-4"), vector: payload(b0: 0, b1: 0, b2: 0, b3: 0x8000_0000_0000_0000))

        let hits = try await mih.search(
            probe: zeroPayload, metric: .hamming, k: 2, filter: nil)

        #expect(hits.count == 2)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].rawDistance == 0)
        #expect(hits[1].key.itemID == "id-4")
        #expect(hits[1].rawDistance == 1)
    }

    // MARK: MIH-2: tie-break by vecHash (content), itemID backstop

    /// §1.10 MIH-2 (SPEC B-6): add id-5 (dist=1) to the MIH-1 index.
    /// id-4 and id-5 both sit at dist=1 with DIFFERENT payload bytes, so
    /// the winner of the second slot is decided by vecHash ascending —
    /// the content-derived tie key — NOT by itemID.
    @Test func mih2_tieBreakByVecHash() async throws {
        let mih = MIHIndex(bandCount: .m4)
        let p4 = payload(b0: 0, b1: 0, b2: 0, b3: 0x8000_0000_0000_0000)
        let p5 = payload(b0: 1)  // dist=1, different content than p4
        try await mih.add(key: key("id-1"), vector: payload(b0: 0, b1: 0, b2: 0, b3: 0))
        try await mih.add(key: key("id-2"), vector: payload(b0: 7))
        try await mih.add(key: key("id-3"), vector: payload(b0: 0xFF))
        try await mih.add(key: key("id-4"), vector: p4)
        try await mih.add(key: key("id-5"), vector: p5)

        let hits = try await mih.search(
            probe: zeroPayload, metric: .hamming, k: 2, filter: nil)

        #expect(hits.count == 2)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].rawDistance == 0)
        // The content hash decides the boundary tie: smaller vecHash wins.
        let expectedWinner = fnv1a64(p4.bytes) < fnv1a64(p5.bytes) ? "id-4" : "id-5"
        #expect(hits[1].key.itemID == expectedWinner)
        #expect(hits[1].rawDistance == 1)
    }

    /// SPEC B-6 residual: two records with byte-IDENTICAL payloads tie
    /// on distance AND vecHash — only then does itemID break the tie.
    @Test func mih2b_identicalPayloadsFallToItemID() async throws {
        let mih = MIHIndex(bandCount: .m4)
        let same = payload(b0: 1)
        try await mih.add(key: key("zzz"), vector: same)
        try await mih.add(key: key("aaa"), vector: same)

        let hits = try await mih.search(
            probe: zeroPayload, metric: .hamming, k: 1, filter: nil)
        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "aaa")
    }
}
