// HammingNNTests.swift
//
// Tests for `HammingNN` (HammingNN.swift): the top-1 self-match and the
// sorted-ascending top-K contract, including k much larger than the candidate list.

import Foundation
import Testing
@testable import SubstrateKernel
import SubstrateTypes

@Suite("HammingNN")
struct HammingNNTests {

    @Test("top-1 finds the exact self-match at distance 0")
    func topOneFindsSelf() {
        let anchor = Fingerprint256(block0: 0xCAFE, block1: 0xBABE, block2: 0xDEAD, block3: 0xBEEF)
        let idSelf = UUID()
        let idOther = UUID()
        let candidates: [(UUID, Fingerprint256)] = [
            (idSelf, anchor),
            (idOther, Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)),
        ]
        let hits = HammingNN.topK(anchor: anchor, candidates: candidates, k: 1, blocks: .all)
        #expect(hits.count == 1)
        #expect(hits[0].rowID == idSelf)
        #expect(hits[0].distance == 0)
    }

    @Test("top-K returns hits sorted by ascending distance")
    func topKReturnsSortedAscending() {
        let anchor = Fingerprint256.zero
        let candidates: [(UUID, Fingerprint256)] = [
            (UUID(), Fingerprint256(block0: 0xFF, block1: 0, block2: 0, block3: 0)),    // dist 8
            (UUID(), Fingerprint256(block0: 0x1, block1: 0, block2: 0, block3: 0)),     // dist 1
            (UUID(), Fingerprint256(block0: 0x7, block1: 0, block2: 0, block3: 0)),     // dist 3
            (UUID(), Fingerprint256(block0: 0xFFFF, block1: 0, block2: 0, block3: 0)),  // dist 16
        ]
        let hits = HammingNN.topK(anchor: anchor, candidates: candidates, k: 3, blocks: .all)
        #expect(hits.count == 3)
        #expect(hits[0].distance == 1)
        #expect(hits[1].distance == 3)
        #expect(hits[2].distance == 8)
    }
}

extension HammingNNTests {
    // Pins returned hits at huge k; the helper test pins the reservation bound.
    @Test("top-K with huge k returns all candidates in distance order")
    func topKHugeKReturnsAllCandidates() {
        let id0 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1))
        let id1 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2))
        let id2 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3))
        let id3 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4))
        let candidates: [(UUID, Fingerprint256)] = [
            (id0, Fingerprint256(block0: 7, block1: 0, block2: 0, block3: 0)),
            (id1, Fingerprint256(block0: 0, block1: 1, block2: 0, block3: 0)),
            (id2, Fingerprint256(block0: 15, block1: 0, block2: 0, block3: 0)),
            (id3, Fingerprint256(block0: 0, block1: 0, block2: 3, block3: 0)),
        ]
        let hits = HammingNN.topK(anchor: .zero, candidates: candidates, k: Int.max, blocks: .all)
        #expect(hits == [
            HammingNNHit(rowID: id1, distance: 1),
            HammingNNHit(rowID: id3, distance: 2),
            HammingNNHit(rowID: id0, distance: 3),
            HammingNNHit(rowID: id2, distance: 4),
        ])
    }

    @Test
    func initialHeapCapacityIsBoundedByCandidateLowerBound() {
        #expect(HammingNN.initialHeapCapacity(k: Int.max, candidateLowerBound: 3) == 3)
        #expect(HammingNN.initialHeapCapacity(k: 2, candidateLowerBound: 10) == 2)
        #expect(HammingNN.initialHeapCapacity(k: 5, candidateLowerBound: 0) == 0)
        #expect(HammingNN.initialHeapCapacity(k: 4, candidateLowerBound: 4) == 4)
    }

    // topK sorts its heap in place and returns it, so the result's capacity is the
    // reservation. Reverting the reservation to `reserveCapacity(k)` (or passing
    // `candidateLowerBound: k`) gives capacity >= 1 << 20 here, so this fails.
    @Test("top-K reserves by candidate count, not k")
    func topKReservesByCandidateCountNotK() {
        let id0 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1))
        let id1 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2))
        let id2 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3))
        let id3 = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4))
        let candidates: [(UUID, Fingerprint256)] = [
            (id0, Fingerprint256(block0: 7, block1: 0, block2: 0, block3: 0)),
            (id1, Fingerprint256(block0: 0, block1: 1, block2: 0, block3: 0)),
            (id2, Fingerprint256(block0: 15, block1: 0, block2: 0, block3: 0)),
            (id3, Fingerprint256(block0: 0, block1: 0, block2: 3, block3: 0)),
        ]
        let k = 1 << 20
        let hits = HammingNN.topK(anchor: .zero, candidates: candidates, k: k, blocks: .all)
        #expect(hits == [
            HammingNNHit(rowID: id1, distance: 1),
            HammingNNHit(rowID: id3, distance: 2),
            HammingNNHit(rowID: id0, distance: 3),
            HammingNNHit(rowID: id2, distance: 4),
        ])
        #expect(hits.capacity < 1 << 20)
    }
}
