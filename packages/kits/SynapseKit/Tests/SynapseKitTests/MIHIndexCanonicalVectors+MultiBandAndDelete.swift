// MIHIndexCanonicalVectors+MultiBandAndDelete.swift
//
// MIHIndex canonical spec vectors MIH-3 (multi-band three-way tie), MIH-4 (fewer
// codes than k) and MIH-5 (delete then query). The suite: MIHIndexCanonicalVectors.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension MIHIndexCanonicalVectors {
    // MARK: MIH-3: radius forces multi-band, k=3

    /// §1.10 MIH-3: m=4, three-way tie at dist=4.
    ///
    /// id-10: 2 bits in band0 (block0) + 2 bits in band1 (block1) = dist 4.
    ///   This code distributes its 4 differing bits across two bands (2+2).
    ///   At r=4, rho=⌊4/4⌋=1. Band0 and band1 each differ by 2 > rho=1,
    ///   but band2 and band3 match exactly (rho=1 covers the match bands).
    ///   The stopping rule ensures we reach id-10 once r >= 4.
    ///
    /// id-11: 4 bits in band3 (block3) = dist 4.
    /// id-12: 4 bits in band0 (block0) = dist 4.
    /// id-13: 1 bit in band0 = dist 1.
    ///
    /// Expected: [(id-13,1)] then the two of the three dist-4 candidates
    /// with the smallest vecHash (SPEC B-6: the content hash, not the
    /// itemID, resolves the boundary tie among distinct payloads).
    @Test func mih3_multiBandThreeWayTie_k3() async throws {
        let mih = MIHIndex(bandCount: .m4)
        let candidates: [(id: String, p: VectorPayload)] = [
            ("id-10", payload(b0: 3, b1: 3, b2: 0, b3: 0)),
            ("id-11", payload(b0: 0, b1: 0, b2: 0, b3: 0x0F)),
            ("id-12", payload(b0: 0x0F)),
        ]
        for c in candidates { try await mih.add(key: key(c.id), vector: c.p) }
        try await mih.add(key: key("id-13"), vector: payload(b0: 1))

        let hits = try await mih.search(
            probe: zeroPayload, metric: .hamming, k: 3, filter: nil)

        #expect(hits.count == 3)
        #expect(hits[0].key.itemID == "id-13")
        #expect(hits[0].rawDistance == 1)
        // The two dist-4 survivors are the smallest by (vecHash, itemID).
        let hashed: [(id: String, h: UInt64)] = candidates.map {
            (c: (id: String, p: VectorPayload)) -> (id: String, h: UInt64) in
            (id: c.id, h: fnv1a64(c.p.bytes))
        }
        let ranked: [(id: String, h: UInt64)] = hashed.sorted {
            (a: (id: String, h: UInt64), b: (id: String, h: UInt64)) -> Bool in
            if a.h != b.h { return a.h < b.h }
            return a.id < b.id
        }
        #expect(hits[1].key.itemID == ranked[0].id)
        #expect(hits[1].rawDistance == 4)
        #expect(hits[2].key.itemID == ranked[1].id)
        #expect(hits[2].rawDistance == 4)
    }

    // MARK: MIH-4: fewer than k codes

    /// §1.10 MIH-4: index has only 1 code; k=5.
    /// Expected: [(id-1, 0)] — length 1.
    @Test func mih4_fewerThanKCodes() async throws {
        let mih = MIHIndex(bandCount: .m4)
        try await mih.add(key: key("id-1"), vector: payload(b0: 0))

        let hits = try await mih.search(
            probe: zeroPayload, metric: .hamming, k: 5, filter: nil)

        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].rawDistance == 0)
    }

    // MARK: MIH-5: delete then query

    /// §1.10 MIH-5: start from MIH-1 index, delete id-4, query k=2.
    /// Expected: [(id-1,0), (id-2,3)] — id-4 absent, id-2 at dist=3 is next.
    @Test func mih5_deleteThenQuery() async throws {
        let mih = MIHIndex(bandCount: .m4)
        try await mih.add(key: key("id-1"), vector: payload(b0: 0))
        try await mih.add(key: key("id-2"), vector: payload(b0: 7))
        try await mih.add(key: key("id-3"), vector: payload(b0: 0xFF))
        try await mih.add(key: key("id-4"), vector: payload(b0: 0, b1: 0, b2: 0, b3: 0x8000_0000_0000_0000))

        try await mih.remove(key: key("id-4"))

        let hits = try await mih.search(
            probe: zeroPayload, metric: .hamming, k: 2, filter: nil)

        #expect(hits.count == 2)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].rawDistance == 0)
        #expect(hits[1].key.itemID == "id-2")
        #expect(hits[1].rawDistance == 3)
    }
}
