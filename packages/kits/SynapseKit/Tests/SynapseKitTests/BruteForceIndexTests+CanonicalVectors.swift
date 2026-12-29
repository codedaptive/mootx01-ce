// BruteForceIndexTests+CanonicalVectors.swift
//
// BruteForceIndex on the MIH canonical vectors 1 to 4. The suite:
// BruteForceIndexTests.swift. Fixtures: SynapseKitTestSupport+IndexBruteForce.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension BruteForceIndexTests {
    // MARK: — MIH spec vectors exercised on BruteForce (oracle role)

    /// MIH-1: exact small index, k=2.
    /// Index has 4 codes; probe is all-zero; expect nearest 2 by distance.
    @Test func mih_vector1_exact_small_index_k2() async throws {
        // id=1: all zero,    dist=0
        // id=2: 3 bits set,  dist=3 (block0=0x07)
        // id=3: 8 bits set,  dist=8 (block0=0xFF)
        // id=4: 1 bit block3, dist=1 (block3=0x8000000000000000)
        let codes: [(String, Engram)] = [
            ("id-1", Engram(blocks: 0, 0, 0, 0)),
            ("id-2", Engram(blocks: 7, 0, 0, 0)),
            ("id-3", Engram(blocks: 0xFF, 0, 0, 0)),
            ("id-4", Engram(blocks: 0, 0, 0, 0x8000_0000_0000_0000)),
        ]
        let index = BruteForceIndex()
        for (itemID, e) in codes {
            try await index.add(key: key(itemID), vector: binaryPayload(e))
        }
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )
        #expect(hits.count == 2)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].hammingDistance == 0)
        #expect(hits[1].key.itemID == "id-4")
        #expect(hits[1].hammingDistance == 1)
    }

    /// MIH-2 (SPEC B-6): id-4 and id-5 both have dist=1 with DIFFERENT
    /// payloads; the smaller vecHash (content hash) wins, not the itemID.
    @Test func mih_vector2_tie_break_by_vecHash() async throws {
        let codes: [(String, Engram)] = [
            ("id-1", Engram(blocks: 0, 0, 0, 0)),
            ("id-2", Engram(blocks: 7, 0, 0, 0)),
            ("id-3", Engram(blocks: 0xFF, 0, 0, 0)),
            ("id-4", Engram(blocks: 0, 0, 0, 0x8000_0000_0000_0000)),
            ("id-5", Engram(blocks: 1, 0, 0, 0)),
        ]
        let index = BruteForceIndex()
        for (itemID, e) in codes {
            try await index.add(key: key(itemID), vector: binaryPayload(e))
        }
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )
        #expect(hits.count == 2)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].hammingDistance == 0)
        // The content hash decides the boundary tie: smaller vecHash wins.
        let h4 = fnv1a64(binaryPayload(Engram(blocks: 0, 0, 0, 0x8000_0000_0000_0000)).bytes)
        let h5 = fnv1a64(binaryPayload(Engram(blocks: 1, 0, 0, 0)).bytes)
        #expect(hits[1].key.itemID == (h4 < h5 ? "id-4" : "id-5"))
        #expect(hits[1].hammingDistance == 1)
    }

    /// MIH-3: radius forces multi-band, three-way tie at distance 4. k=3.
    @Test func mih_vector3_multiband_three_way_tie() async throws {
        // id-10: 2 bits band0 + 2 bits band1 = dist 4 from 0
        // id-11: 4 bits band3 = dist 4
        // id-12: 4 bits band0 = dist 4
        // id-13: 1 bit band0 = dist 1
        // Expect (id-13, dist=1) then the two dist-4 candidates with the
        // smallest vecHash (SPEC B-6 content tie key; itemID is only the
        // final backstop).
        let codes: [(String, Engram)] = [
            ("id-10", Engram(blocks: 0x0000_0000_0000_0003,
                             0x0000_0000_0000_0003, 0, 0)),
            ("id-11", Engram(blocks: 0, 0, 0, 0x0000_0000_0000_000F)),
            ("id-12", Engram(blocks: 0x0000_0000_0000_000F, 0, 0, 0)),
            ("id-13", Engram(blocks: 1, 0, 0, 0)),
        ]
        let index = BruteForceIndex()
        for (itemID, e) in codes {
            try await index.add(key: key(itemID), vector: binaryPayload(e))
        }
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 3,
            filter: nil
        )
        #expect(hits.count == 3)
        #expect(hits[0].key.itemID == "id-13")
        #expect(hits[0].hammingDistance == 1)
        // The two dist-4 survivors are the smallest by (vecHash, itemID).
        let distFour: ArraySlice<(String, Engram)> = codes.dropLast()  // the three dist-4 candidates
        let hashed: [(id: String, h: UInt64)] = distFour.map { (c: (String, Engram)) -> (id: String, h: UInt64) in
            (id: c.0, h: fnv1a64(binaryPayload(c.1).bytes))
        }
        let ranked: [(id: String, h: UInt64)] = hashed.sorted {
            (a: (id: String, h: UInt64), b: (id: String, h: UInt64)) -> Bool in
            if a.h != b.h { return a.h < b.h }
            return a.id < b.id
        }
        #expect(hits[1].key.itemID == ranked[0].id)
        #expect(hits[1].hammingDistance == 4)
        #expect(hits[2].key.itemID == ranked[1].id)
        #expect(hits[2].hammingDistance == 4)
    }

    @Test func mih_vector4_fewer_than_k() async throws {
        let index = BruteForceIndex()
        try await index.add(
            key: key("id-1"),
            vector: binaryPayload(Engram(blocks: 0, 0, 0, 0))
        )
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 5,
            filter: nil
        )
        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].hammingDistance == 0)
    }
}
